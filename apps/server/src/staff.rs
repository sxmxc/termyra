//! Realm staff share one authorization and mutation path. Operator access is
//! available only through a separate local process with the installation DB.
use super::*;
use protocol::social::{REASONS, Role};
use sqlx::PgConnection;

#[derive(Default)]
pub(super) struct Session {
    elevation: Option<(String, Instant)>,
}
impl Session {
    pub async fn login(
        &mut self,
        app: &App,
        passwords: &credentials::Passwords,
        owner: i64,
        password: String,
    ) -> Result<String> {
        self.elevation = None;
        ensure!(credentials::valid_password(&password), "invalid");
        let (generation,hash):(String,String)=sqlx::query_as("UPDATE realm_staff SET next_attempt=clock_timestamp()+interval '5 seconds'
 WHERE realm=$1 AND owner=$2 AND role='administrator' AND verifier IS NOT NULL AND (next_attempt IS NULL OR next_attempt<=clock_timestamp())
 RETURNING generation::text,verifier").bind(&app.realm.realm).bind(owner).fetch_one(&app.pool).await?;
        let verified = passwords.check(password, Some(hash)).await.is_ok();
        sqlx::query("INSERT INTO realm_actions(realm,operator,origin,operation,reason) VALUES($1,$2,'client','elevation',$3)").bind(&app.realm.realm).bind(owner).bind(if verified{"accepted"}else{"denied"}).execute(&app.pool).await?;
        ensure!(verified, "denied");
        self.elevation = Some((generation, Instant::now()));
        Ok("Administrator access active for 15 minutes of administrative inactivity.".into())
    }
}

pub(super) async fn role(db: &mut PgConnection, realm: &str, owner: i64) -> Result<Role> {
    let role: Option<String> =
        sqlx::query_scalar("SELECT role FROM realm_staff WHERE realm=$1 AND owner=$2")
            .bind(realm)
            .bind(owner)
            .fetch_optional(db)
            .await?;
    Ok(match role.as_deref() {
        Some("administrator") => Role::Administrator,
        Some("moderator") => Role::Moderator,
        _ => Role::Player,
    })
}

fn duration(raw: &str) -> Result<Option<i32>> {
    if matches!(raw, "indefinite" | "permanent") {
        return Ok(None);
    }
    let (n, unit) = raw
        .split_at_checked(raw.len().saturating_sub(1))
        .ok_or_else(|| anyhow::anyhow!("duration"))?;
    let n = n.parse::<i32>()?;
    let seconds = n
        .checked_mul(match unit {
            "s" => 1,
            "m" => 60,
            "h" => 3600,
            "d" => 86400,
            _ => 0,
        })
        .unwrap_or_default();
    ensure!((1..=315360000).contains(&seconds), "duration");
    Ok(Some(seconds))
}
fn arg(raw: &str) -> Result<(&str, &str)> {
    let raw = raw.trim();
    if let Some(quoted) = raw.strip_prefix('"') {
        let (target, rest) = quoted
            .split_once('"')
            .ok_or_else(|| anyhow::anyhow!("name"))?;
        Ok((target, rest.trim()))
    } else {
        Ok(raw.split_once(' ').unwrap_or((raw, "")))
    }
}
pub(super) async fn cleanup(pool: &PgPool, realm: &str) -> Result<()> {
    sqlx::query(
        "DELETE FROM social_reports WHERE realm=$1 AND closed_at < now()-interval '90 days'",
    )
    .bind(realm)
    .execute(pool)
    .await?;
    sqlx::query(
        "DELETE FROM realm_actions WHERE realm=$1 AND concluded < now()-interval '90 days'",
    )
    .bind(realm)
    .execute(pool)
    .await?;
    Ok(())
}
pub(super) async fn restriction(
    app: &App,
    owner: i64,
    include_silence: bool,
) -> Result<Option<String>> {
    let row: Option<(String,String,Option<String>)>=sqlx::query_as(
        "SELECT operation,reason,concluded::text FROM realm_actions WHERE realm=$1 AND subject=$2 AND (operation='ban' OR ($3 AND operation='silence'))
         AND (concluded IS NULL OR concluded>clock_timestamp()) ORDER BY operation,id DESC LIMIT 1"
    ).bind(&app.realm.realm).bind(owner).bind(include_silence).fetch_optional(&app.pool).await?;
    Ok(row.map(|(operation, reason, end)| {
        format!(
            "{operation} · {reason} · Until {}{}",
            end.as_deref().unwrap_or("lifted"),
            support()
        )
    }))
}

fn support() -> String {
    env::var("SUPPORT_CONTACT")
        .ok()
        .filter(|s| protocol::social::safe(s))
        .map(|s| format!(" · Support {s}"))
        .unwrap_or_default()
}

pub(super) async fn admitted(app: &App, owner: i64, username: &str) -> Result<bool> {
    let realm = &app.realm.realm;
    let denied:bool=sqlx::query_scalar("SELECT EXISTS(SELECT FROM realm_maintenance WHERE realm=$1 AND (draining OR shutdown_at IS NOT NULL OR stopped)) OR EXISTS(SELECT FROM realm_actions WHERE realm=$1 AND subject=$2 AND operation='ban' AND (concluded IS NULL OR concluded>clock_timestamp()))").bind(realm).bind(owner).fetch_one(&app.pool).await?;
    if !denied {
        sqlx::query("INSERT INTO realm_identities VALUES($1,$2,$3) ON CONFLICT(realm,owner) DO UPDATE SET username=excluded.username WHERE realm_identities.username<>excluded.username").bind(realm).bind(owner).bind(username).execute(&app.pool).await?;
    }
    Ok(!denied)
}

pub(super) async fn execute(
    pool: &PgPool,
    realm: &str,
    actor: Option<i64>,
    session: &mut Session,
    line: &str,
) -> Result<String> {
    ensure!(protocol::social::safe(line), "invalid command");
    let (op, rest) = arg(line.trim_start_matches('/'))?;
    if actor.is_some() && op == "admin" && rest == "logout" {
        session.elevation = None;
        return Ok("Administrator access ended.".into());
    }
    let (op, rest) = if op == "admin" && rest == "status" {
        ("status", "")
    } else if op == "shutdown" && rest == "cancel" {
        ("shutdown-cancel", "")
    } else {
        (op, rest)
    };
    let mut tx = pool.begin().await?;
    // Serialize rare operator decisions, independently of gameplay transactions.
    sqlx::query("INSERT INTO realm_maintenance(realm) VALUES ($1) ON CONFLICT DO NOTHING")
        .bind(realm)
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT realm FROM realm_maintenance WHERE realm=$1 FOR UPDATE")
        .bind(realm)
        .fetch_one(&mut *tx)
        .await?;
    let elevated = if let Some(owner) = actor {
        let (level, generation): (String, String) = sqlx::query_as(
            "SELECT role,generation::text FROM realm_staff WHERE realm=$1 AND owner=$2 FOR SHARE",
        )
        .bind(realm)
        .bind(owner)
        .fetch_one(&mut *tx)
        .await?;
        level == "administrator"
            && session.elevation.as_ref().is_some_and(|(g, last)| {
                *g == generation && last.elapsed() < Duration::from_secs(900)
            })
    } else {
        true
    };
    let operational = matches!(
        op,
        "status" | "announce" | "shutdown" | "shutdown-cancel" | "kick" | "drain" | "enable"
    );
    ensure!(!operational || elevated, "elevation required");
    let mut subject = None;
    let mut username = None;
    let mut seconds = None;
    let mut reason = "";
    let mut report = None;
    let mut admin_used = operational;
    let mut output = String::new();
    match op {
        "reports" | "report" => {
            let id = if op == "report" {
                Some(rest.parse::<i64>()?)
            } else {
                None
            };
            let rows:Vec<(i64,String,i16,String,Option<String>,String)>=sqlx::query_as("SELECT id,identity_snapshot->>'username',reason,explanation,CASE WHEN $2::bigint IS NOT NULL AND evidence IS NOT NULL THEN concat('Verified · ',to_timestamp((evidence->>'sent')::bigint)::text, E'\\n',evidence->'message'->>'body') END,coalesce(disposition,'open') FROM social_reports WHERE realm=$1 AND (($2 IS NULL AND closed_at IS NULL) OR id=$2) ORDER BY id LIMIT 50").bind(realm).bind(id).fetch_all(&mut *tx).await?;
            report = id;
            for (n, user, index, text, proof, status) in rows {
                output.push_str(&format!(
                    "#{n}  @{user}  {status}  {}  {text}\n",
                    REASONS[index as usize]
                ));
                if id.is_some() {
                    output.push_str(&proof.unwrap_or_else(|| "No verified evidence.".into()));
                }
            }
            if output.is_empty() {
                output = "No matching reports.".into();
            }
        }
        "restrictions" | "history" => {
            let rows:Vec<(String,String,String,String,String)>=sqlx::query_as("SELECT operation,coalesce(username,'-'),reason,issued::text,coalesce(concluded::text,'indefinite') FROM realm_actions WHERE realm=$1 AND ($2 OR (operation IN ('silence','ban') AND (concluded IS NULL OR concluded>clock_timestamp()))) ORDER BY id DESC LIMIT 50").bind(realm).bind(op=="history").fetch_all(&mut *tx).await?;
            for (action, user, note, issued, end) in rows {
                output.push_str(&format!("{action} @{user} · {issued} to {end} · {note}\n"));
            }
            if output.is_empty() {
                output = "No matching actions.".into();
            }
        }
        "resolve" | "dismiss" => {
            let (id, note) = arg(rest)?;
            ensure!(!note.is_empty(), "reason");
            reason = note;
            report = Some(id.parse::<i64>()?);
            subject=Some(sqlx::query_scalar::<_,i64>("UPDATE social_reports SET closed_at=clock_timestamp(),disposition=$3 WHERE realm=$1 AND id=$2 AND closed_at IS NULL RETURNING subject").bind(realm).bind(report).bind(if op=="resolve"{"resolved"}else{"dismissed"}).fetch_one(&mut *tx).await?);
        }
        "ban" | "silence" | "warn" | "unban" | "unsilence" | "kick" => {
            let (target, tail) = arg(rest)?;
            let (id, name): (i64, String) = if let Some(number) = target.strip_prefix('#') {
                report = Some(number.parse::<i64>()?);
                sqlx::query_as("SELECT subject,identity_snapshot->>'username' FROM social_reports WHERE realm=$1 AND id=$2").bind(realm).bind(report).fetch_one(&mut *tx).await?
            } else if let Some(user) = target.strip_prefix('@') {
                sqlx::query_as("SELECT owner,username FROM realm_identities WHERE realm=$1 AND lower(username)=lower($2)").bind(realm).bind(user).fetch_one(&mut *tx).await?
            } else {
                sqlx::query_as("SELECT i.owner,i.username FROM characters c JOIN realm_identities i USING(realm,owner) WHERE c.realm=$1 AND c.holds_name AND c.name_key=lower($2)").bind(realm).bind(target).fetch_one(&mut *tx).await?
            };
            ensure!(Some(id) != actor, "self");
            let rank = role(&mut tx, realm, id).await?;
            if rank != Role::Player {
                ensure!(
                    actor.is_none() || elevated && rank == Role::Moderator,
                    "protected"
                );
                admin_used = true;
            }
            subject = Some(id);
            username = Some(name);
            reason = if matches!(op, "ban" | "silence") {
                let (d, note) = arg(tail)?;
                seconds = duration(d)?;
                note
            } else {
                tail
            };
            ensure!(!reason.trim().is_empty() || op.starts_with("un"), "reason");
            if matches!(op, "ban" | "silence" | "unban" | "unsilence") {
                let changed=sqlx::query("UPDATE realm_actions SET concluded=clock_timestamp() WHERE realm=$1 AND subject=$2 AND operation=$3 AND (concluded IS NULL OR concluded>clock_timestamp())").bind(realm).bind(id).bind(op.trim_start_matches("un")).execute(&mut *tx).await?;
                ensure!(
                    !op.starts_with("un") || changed.rows_affected() > 0,
                    "no active restriction"
                );
            }
        }
        "announce" => {
            ensure!(!rest.is_empty(), "message");
            reason = rest;
        }
        "status" => {
            let (drain, stop): (bool, Option<String>) = sqlx::query_as(
                "SELECT draining,shutdown_at::text FROM realm_maintenance WHERE realm=$1",
            )
            .bind(realm)
            .fetch_one(&mut *tx)
            .await?;
            output = format!(
                "{} · {} · Shutdown {} · {}",
                realm,
                if drain || stop.is_some() {
                    "Draining"
                } else {
                    "Enabled"
                },
                stop.as_deref().unwrap_or("none"),
                env!("APP_BUILD")
            );
        }
        "drain" | "enable" => {
            sqlx::query("UPDATE realm_maintenance SET draining=$2 WHERE realm=$1 AND NOT stopped")
                .bind(realm)
                .bind(op == "drain")
                .execute(&mut *tx)
                .await?;
        }
        "shutdown" => {
            let (d, note) = arg(rest)?;
            seconds = duration(d)?;
            ensure!(seconds.is_some() && !note.is_empty(), "deadline");
            reason = note;
            sqlx::query("UPDATE realm_maintenance SET shutdown_at=clock_timestamp()+make_interval(secs=>$2::int),reason=$3 WHERE realm=$1 AND shutdown_at IS NULL AND NOT stopped RETURNING realm").bind(realm).bind(seconds).bind(note).fetch_one(&mut *tx).await?;
        }
        "shutdown-cancel" => {
            sqlx::query("UPDATE realm_maintenance SET shutdown_at=NULL,reason=NULL WHERE realm=$1 AND shutdown_at>clock_timestamp() AND NOT stopped RETURNING realm").bind(realm).fetch_one(&mut *tx).await?;
        }
        _ => anyhow::bail!("unknown operation"),
    }
    sqlx::query("INSERT INTO realm_actions(realm,operator,origin,operation,subject,username,reason,report,duration_seconds,concluded)
 VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,CASE WHEN $4 IN ('silence','ban') AND $9::int IS NULL THEN NULL ELSE clock_timestamp()+make_interval(secs=>coalesce($9::int,0)) END)")
 .bind(realm).bind(actor).bind(if actor.is_some(){"client"}else{"installation"}).bind(op).bind(subject).bind(username).bind(reason).bind(report).bind(seconds).execute(&mut *tx).await?;
    tx.commit().await?;
    if admin_used && let Some((_, last)) = &mut session.elevation {
        *last = Instant::now();
    }
    if output.is_empty() {
        output = format!("{op} completed.");
    }
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn durations() {
        assert_eq!(duration("7d").unwrap(), Some(604800));
        for s in ["-1m", "0s", "12", "999999999d", "12q"] {
            assert!(duration(s).is_err());
        }
    }
}

#[derive(Clone)]
pub(super) struct Notice {
    pub subject: Option<i64>,
    pub text: Option<String>,
    pub close: bool,
}

pub(super) async fn monitor(app: &App, a: &entry::Authority) -> Result<()> {
    let realm = &app.realm.realm;
    let pool = &app.pool;
    let mut seen: i64 =
        sqlx::query_scalar("SELECT coalesce(max(id),0) FROM realm_actions WHERE realm=$1")
            .bind(realm)
            .fetch_one(pool)
            .await?;
    let mut prior = None;
    let mut maintenance = tokio::time::interval(Duration::from_secs(3600));
    let mut tick = tokio::time::interval(Duration::from_secs(1));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    loop {
        tokio::select! {
        _=maintenance.tick()=>{cleanup(pool,realm).await?;continue;}
        _=tick.tick()=>{}
        }
        type Update = (i64, String, Option<i64>, String, Option<String>);
        let rows:Vec<Update>=sqlx::query_as("SELECT id,operation,subject,reason,concluded::text FROM realm_actions WHERE realm=$1 AND id>$2 AND operation IN ('grant','revoke','warn','silence','unsilence','ban','kick','announce','shutdown-cancel','drain','enable') ORDER BY id LIMIT 128").bind(realm).bind(seen).fetch_all(pool).await?;
        for (id, op, subject, note, end) in rows {
            seen = id;
            if matches!(op.as_str(), "grant" | "revoke")
                && let Some(owner) = subject
            {
                let mut db = pool.acquire().await?;
                a.hub.update_role(owner, role(&mut db, realm, owner).await?);
                continue;
            }
            let until = if matches!(op.as_str(), "silence" | "ban") {
                format!(" · Until {}", end.as_deref().unwrap_or("lifted"))
            } else {
                String::new()
            };
            let contact = if subject.is_some() {
                support()
            } else {
                String::new()
            };
            let _ = a.updates.send(Notice {
                subject,
                text: Some(format!("{op} · {note}{until}{contact}")),
                close: matches!(op.as_str(), "kick" | "ban"),
            });
        }
        let state:Option<(bool,Option<i64>,Option<String>)>=sqlx::query_as("SELECT stopped,ceil(extract(epoch FROM shutdown_at-clock_timestamp()))::bigint,reason FROM realm_maintenance WHERE realm=$1").bind(realm).fetch_optional(pool).await?;
        if let Some((stopped, remaining, reason)) = state {
            if stopped {
                return Ok(());
            }
            if let Some(n) = remaining {
                if n <= 0 {
                    let changed=sqlx::query("UPDATE realm_maintenance SET stopped=true WHERE realm=$1 AND shutdown_at<=clock_timestamp()").bind(realm).execute(pool).await?;
                    if changed.rows_affected() > 0 {
                        return Ok(());
                    }
                } else if prior.is_none()
                    || [900, 300, 60, 10]
                        .iter()
                        .any(|&t| n <= t && prior.is_some_and(|p| p > t))
                {
                    let _ = a.updates.send(Notice {
                        subject: None,
                        text: Some(format!(
                            "Maintenance in {n}s · {}",
                            reason.unwrap_or_default()
                        )),
                        close: false,
                    });
                }
            }
            prior = remaining;
        }
    }
}

/// The operator process receives one private, bounded stdin document. Never
/// forward this input or a database error containing values to diagnostics.
pub(super) async fn operator(pool: &PgPool, realm: &str) -> Result<()> {
    use std::io::Read;
    let mut data = String::new();
    std::io::stdin().take(4097).read_to_string(&mut data)?;
    ensure!(data.len() <= 4096, "operator input");
    operate(pool, realm, serde_json::from_str(&data)?).await
}
async fn operate(pool: &PgPool, realm: &str, input: serde_json::Value) -> Result<()> {
    ensure!(input["realm"] == realm, "wrong realm");
    let op = input["operation"].as_str().unwrap_or_default();
    if op == "cleanup" {
        cleanup(pool, realm).await?;
        return Ok(());
    }
    if op == "roles" {
        let rows: Vec<(String, String)> = sqlx::query_as(
            "SELECT username,role FROM realm_staff WHERE realm=$1 ORDER BY username",
        )
        .bind(realm)
        .fetch_all(pool)
        .await?;
        for (user, role) in rows {
            println!("@{user}  {role}");
        }
        return Ok(());
    }
    if !matches!(op, "grant" | "revoke" | "admin-password") {
        println!(
            "{}",
            execute(pool, realm, None, &mut Session::default(), op).await?
        );
        return Ok(());
    }
    let owner = input["owner"].as_str().unwrap_or_default().parse::<i64>()?;
    let name = input["name"].as_str().unwrap_or_default();
    ensure!(
        owner > 0 && protocol::social::public_username(name),
        "identity"
    );
    let mut tx = pool.begin().await?;
    sqlx::query("INSERT INTO realm_maintenance(realm) VALUES($1) ON CONFLICT DO NOTHING")
        .bind(realm)
        .execute(&mut *tx)
        .await?;
    sqlx::query("SELECT realm FROM realm_maintenance WHERE realm=$1 FOR UPDATE")
        .bind(realm)
        .fetch_one(&mut *tx)
        .await?;
    let rank = input["rank"].as_str().unwrap_or_default();
    if op == "admin-password" {
        let secret = input["credential"].as_str().unwrap_or_default();
        ensure!(credentials::valid_password(secret), "invalid credential");
        let hash = credentials::Passwords::new()
            .await?
            .create(secret.to_owned())
            .await
            .map_err(|_| anyhow::anyhow!("hashing unavailable"))?;
        sqlx::query("UPDATE realm_staff SET verifier=$3,generation=gen_random_uuid(),next_attempt=NULL WHERE realm=$1 AND owner=$2 AND role='administrator' RETURNING owner").bind(realm).bind(owner).bind(hash).fetch_one(&mut *tx).await?;
    } else {
        ensure!(
            matches!(rank, "moderator" | "administrator"),
            "unknown role"
        );
        if op == "grant" {
            sqlx::query("INSERT INTO realm_staff(realm,owner,username,role) VALUES($1,$2,$3,$4) ON CONFLICT(realm,owner) DO UPDATE SET role=excluded.role,generation=gen_random_uuid(),verifier=NULL WHERE realm_staff.role<>excluded.role").bind(realm).bind(owner).bind(name).bind(rank).execute(&mut *tx).await?;
        } else {
            sqlx::query(
                "DELETE FROM realm_staff WHERE realm=$1 AND owner=$2 AND role=$3 RETURNING owner",
            )
            .bind(realm)
            .bind(owner)
            .bind(rank)
            .fetch_one(&mut *tx)
            .await?;
        }
    }
    sqlx::query("INSERT INTO realm_actions(realm,subject,username,origin,operation,reason) VALUES($1,$2,$3,'installation',$4,$5)").bind(realm).bind(owner).bind(name).bind(op).bind(rank).execute(&mut *tx).await?;
    tx.commit().await?;
    println!("{op} completed for @{name}.");
    Ok(())
}

#[sqlx::test(migrations = "../../migrations")]
async fn realm_staff_boundaries(pool: PgPool) -> Result<()> {
    let cfg = Realm::parse(include_bytes!("../../../config/realms/normal.json"))?;
    cfg.register(&pool).await?;
    let app = App::new(pool.clone(), cfg, vec![]);
    let realm = &app.realm.realm;
    for (owner, name) in [(1, "Alice"), (2, "Bram"), (3, "Charles"), (4, "Dora")] {
        assert!(admitted(&app, owner, name).await?);
    }
    use serde_json::json;
    let grant = |owner: &str, name: &str, rank: &str| json!({"realm":realm,"operation":"grant","owner":owner,"name":name,"rank":rank});
    for request in [
        grant("1", "Alice", "moderator"),
        grant("2", "Bram", "administrator"),
        grant("4", "Dora", "moderator"),
    ] {
        operate(&pool, realm, request).await?;
    }
    let other = Realm::parse(include_bytes!("../../../config/realms/hardcore.json"))?;
    other.register(&pool).await?;
    let mut db = pool.acquire().await?;
    assert!(matches!(
        role(&mut db, &other.realm, 2).await?,
        Role::Player
    ));
    drop(db);
    assert!(
        operate(&pool, &other.realm, grant("2", "Bram", "administrator"))
            .await
            .is_err()
    );
    let workers = credentials::Passwords::new().await?;
    let secret = credentials::token().unwrap();
    let rotate = |password: &str| json!({"realm":realm,"operation":"admin-password","owner":"2","name":"Bram","credential":password});
    operate(&pool, realm, rotate(&secret)).await?;
    let mut session = Session::default();
    assert!(
        session
            .login(&app, &workers, 1, secret.clone())
            .await
            .is_err()
    );
    assert!(
        session
            .login(&app, &workers, 2, credentials::token().unwrap())
            .await
            .is_err()
    );
    assert!(
        session
            .login(&app, &workers, 2, secret.clone())
            .await
            .is_err()
    );
    sqlx::query("UPDATE realm_staff SET next_attempt=NULL WHERE realm=$1 AND owner=2")
        .bind(realm)
        .execute(&pool)
        .await?;
    session.login(&app, &workers, 2, secret.clone()).await?;
    execute(&pool, realm, Some(2), &mut session, "admin status").await?;
    execute(&pool, realm, Some(2), &mut session, "admin logout").await?;
    assert!(
        !sqlx::query_scalar::<_, bool>("SELECT EXISTS(SELECT FROM realm_actions WHERE reason=$1)")
            .bind(secret)
            .fetch_one(&pool)
            .await?
    );
    for (owner, line) in [
        (1, "ban @Alice 1h self"),
        (1, "warn @Dora staff"),
        (1, "warn @Bram staff"),
        (1, "drain"),
        (2, "admin status"),
        (3, "reports"),
        (1, "ban @Charles 0s bad"),
    ] {
        assert!(
            execute(&pool, realm, Some(owner), &mut session, line)
                .await
                .is_err(),
            "{line}"
        );
    }
    let generation: String =
        sqlx::query_scalar("SELECT generation::text FROM realm_staff WHERE realm=$1 AND owner=2")
            .bind(realm)
            .fetch_one(&pool)
            .await?;
    session.elevation = Some((
        generation.clone(),
        Instant::now() - Duration::from_secs(901),
    ));
    assert!(
        execute(&pool, realm, Some(2), &mut session, "admin status")
            .await
            .is_err()
    );
    session.elevation = Some((generation, Instant::now()));
    for line in [
        "warn @Alice Conduct",
        "drain",
        "shutdown 1h Maintenance",
        "admin status",
        "shutdown cancel",
    ] {
        execute(&pool, realm, Some(2), &mut session, line).await?;
    }
    assert!(!admitted(&app, 3, "Charles").await?);
    execute(&pool, realm, Some(2), &mut session, "enable").await?;
    operate(&pool, realm, rotate(&credentials::token().unwrap())).await?;
    assert!(
        execute(&pool, realm, Some(2), &mut session, "announce maintenance")
            .await
            .is_err()
    );
    assert!(admitted(&app, 3, "Charles").await?);
    for line in [
        "silence @Charles indefinite Abuse",
        "restrictions",
        "unsilence @Charles",
        "ban @Charles 24h Abuse",
    ] {
        execute(&pool, realm, Some(1), &mut session, line).await?;
    }
    assert!(!admitted(&app, 3, "Charles").await?);
    assert!(
        restriction(&app, 3, false)
            .await?
            .is_some_and(|s| s.contains("Abuse") && s.contains("Until"))
    );
    assert!(restriction(&app, 1, true).await?.is_none());
    execute(&pool, realm, Some(1), &mut session, "unban @Charles").await?;
    assert!(admitted(&app, 3, "Charles").await?);
    sqlx::query("INSERT INTO social_reports(realm,reporter,subject,identity_snapshot,reason,explanation) VALUES($1,4,3,'{\"username\":\"Charles\"}',1,'a report')").bind(realm).execute(&pool).await?;
    for line in [
        "reports",
        "report 1",
        "warn #1 Conduct",
        "resolve 1 Action taken",
    ] {
        execute(&pool, realm, Some(1), &mut session, line).await?;
    }
    assert!(
        execute(
            &pool,
            realm,
            Some(1),
            &mut session,
            "dismiss 1 Another decision"
        )
        .await
        .is_err()
    );
    let mut revoke = grant("1", "Alice", "moderator");
    revoke["operation"] = json!("revoke");
    operate(&pool, realm, revoke).await?;
    assert!(
        execute(&pool, realm, Some(1), &mut session, "reports")
            .await
            .is_err()
    );
    sqlx::query("UPDATE social_reports SET closed_at=now()-interval '91 days'")
        .execute(&pool)
        .await?;
    cleanup(&pool, realm).await?;
    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT count(*) FROM social_reports")
            .fetch_one(&pool)
            .await?,
        0
    );
    Ok(())
}
