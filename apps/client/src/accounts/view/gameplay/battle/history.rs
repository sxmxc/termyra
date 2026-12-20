//! Bounded combat records and compact feedback share authoritative facts.
use super::*;
pub(super) fn result(
    b: &Combat,
    player: &str,
    t: &Theme,
    Record(round, id, to, event): Record,
) -> Line<'static> {
    let who = if id == 0 { player } else { name(b, id) };
    let target = if to == 0 { player } else { name(b, to) };
    use Fact::*;
    let (s, c) = match event {
        Empowered => (format!("{who} queues Crush for {target}"), t.warning),
        Save(d) => (
            format!(
                "Death save {d} vs 10 / {}",
                if d >= 10 { "Success" } else { "Failure" }
            ),
            if d >= 10 { t.success } else { t.danger },
        ),
        Initiative(n) => (format!("{who} rolls initiative {n}"), t.muted),
        Used(Skill::Ability(n))
            if let Some((_, _, label)) =
                b.casts.iter().find(|(actor, i, _)| *actor == id && *i == n) =>
        {
            (format!("{who} uses {label}"), t.title)
        }
        Used(Skill::Aid) => (format!("{who} attempts a rescue"), t.title),
        Used(Skill::Drink(index)) => {
            let item = b
                .consumed
                .iter()
                .find(|(i, _)| *i == index)
                .map_or("tonic", |(_, name)| name.as_str());
            (format!("{who} drank {item}"), t.title)
        }
        Used(skill) => (
            format!(
                "{who} uses {}",
                b.actions
                    .iter()
                    .find(|a| a.skill == skill)
                    .map(|a| a.name.as_str())
                    .unwrap_or("an action")
            ),
            t.title,
        ),
        Hit(_, _, _, _, 0) => (
            format!(
                "{who} > {target} / 0 HP / {}",
                if to == 0 || b.party.iter().any(|m| m.0 == to) {
                    "Ward absorbed hit"
                } else {
                    "Immune"
                }
            ),
            t.magic,
        ),
        Hit(d, m, ac, crit, n) => (
            format!(
                "{who} > {target}  {}  {d} {m:+} vs AC {ac}   -{n} HP",
                if crit { "CRITICAL" } else { "hit" }
            ),
            if to == 0 || b.party.iter().any(|m| m.0 == to) {
                t.danger
            } else {
                t.success
            },
        ),
        Miss(d, m, ac) => (
            format!("{who} > {target}  miss  {d} {m:+} vs AC {ac}"),
            t.muted,
        ),
        Block => (
            format!("{target} Guard blocks {who} / heavy strike"),
            t.success,
        ),
        Absorb(n) => (format!("{target} Ward absorbs {n} damage"), t.magic),
        Trait(el, v) => (format!("{target} / {v:?} to {el:?}"), t.warning),
        Heal(n) if id == to => (format!("{target} +{n} HP"), t.success),
        Heal(n) => (format!("{who} heals {target} +{n} HP"), t.success),
        Points(n) => (
            format!(
                "{who} {} {} points",
                if n < 0 { "spend" } else { "recover" },
                n.unsigned_abs()
            ),
            t.magic,
        ),
        Applied(e, n) => (
            format!("{who} > {target} / {e:?} · {}", duration(e, n)),
            t.magic,
        ),
        Expired(e) => (format!("{target} / {e:?} ends"), t.muted),
        Intent(i) => (format!("{who} / {i:?}"), t.warning),
        Interrupted => (format!("{target} interrupted"), t.title),
        Fizzle => (format!("{who} / action fizzles"), t.muted),
        Summon => (format!("{who} summons {target}"), t.warning),
        Defeated => (format!("{who} falls"), t.success),
        Escape(d, m, dc, ok) => (
            format!(
                "Flee {d} {m:+} vs DC {dc} / {}",
                if ok { "escaped" } else { "failed" }
            ),
            t.warning,
        ),
        Damage(n) => (format!("{target} -{n} HP"), t.danger),
        Ready => (
            if b.party.is_empty() {
                "Your turn.   Main ready".into()
            } else {
                format!("{who} ready")
            },
            t.success,
        ),
    };
    Line::from(vec![
        Span::styled(format!(" {round:02}  "), t.muted),
        Span::styled(s, c),
    ])
}
pub(super) fn initiative(b: &Combat, width: usize) -> String {
    let build = |compact: bool| {
        let actor = |id: &u16| {
            if *id == 0 && b.party.is_empty() {
                "You".into()
            } else if compact {
                let label = short(b, *id);
                if let Some((base, number)) = label.split_once('#') {
                    format!("{}#{number}", base.chars().next().unwrap_or('?'))
                } else {
                    label.chars().take(3).collect()
                }
            } else {
                short(b, *id)
            }
        };
        let now = b
            .order
            .iter()
            .enumerate()
            .map(|(i, id)| {
                if i == 0 {
                    format!("[{}]", actor(id))
                } else {
                    actor(id)
                }
            })
            .collect::<Vec<_>>()
            .join(">");
        let next = b
            .next
            .iter()
            .map(|id| {
                format!(
                    "{}{}",
                    actor(id),
                    if b.delayed.contains(id) { "*" } else { "" }
                )
            })
            .collect::<Vec<_>>()
            .join(">");
        format!("ORDER  {now}  | R{}  {next}", b.round.saturating_add(1))
    };
    let line = build(false);
    if line.width() > width {
        build(true)
    } else {
        line
    }
}
/// Preserve each initiating action when several hits share a turn.
/// Expanded history keeps every roll in its original order.
pub(super) fn compact(
    b: &Combat,
    player: &str,
    t: &Theme,
    height: usize,
    width: usize,
) -> Vec<Line<'static>> {
    let mut groups: Vec<String> = vec![];
    let mut source = None;
    for &rec in &b.records {
        let Record(round, actor, target, fact) = rec;
        if matches!(fact, Fact::Initiative(_)) {
            continue;
        }
        let label = |id| {
            if id == 0 {
                player.to_owned()
            } else {
                short(b, id)
            }
        };
        let who = label(actor);
        let to = label(target);
        let starts = matches!(
            fact,
            Fact::Intent(_) | Fact::Used(_) | Fact::Ready | Fact::Save(_)
        );
        // A bounded log may begin mid-action. Never attribute a later strike
        // to the last visible action from another actor or round.
        let separate =
            matches!(fact, Fact::Hit(..) | Fact::Miss(..)) && source != Some((round, actor));
        if starts || separate || groups.is_empty() {
            groups.push(if separate { who.clone() } else { String::new() });
            source = Some((round, actor));
        }
        let Some(group) = groups.last_mut() else {
            continue;
        };
        let part = match fact {
            Fact::Hit(_, _, _, crit, hp) => format!("{to} -{hp}{}", if crit { "!" } else { "" }),
            Fact::Miss(..) => format!("miss vs {to}"),
            Fact::Heal(hp) => format!("{to} +{hp} HP"),
            Fact::Points(n) => format!("{n:+} pts"),
            Fact::Block => format!("{to} Guard blocks"),
            Fact::Summon => format!("summons {to}"),
            Fact::Defeated
                if group
                    .rsplit(" · ")
                    .next()
                    .is_some_and(|s| s.starts_with(&format!("{who} -"))) =>
            {
                group.push_str(" falls");
                continue;
            }
            Fact::Defeated => format!("{who} falls"),
            Fact::Intent(i) => format!("{who} {i:?}"),
            Fact::Ready => format!("{who} ready"),
            _ => result(b, player, t, rec)
                .spans
                .into_iter()
                .skip(1)
                .map(|s| s.content.into_owned())
                .collect(),
        };
        if !group.is_empty() {
            group.push_str(" · ")
        }
        group.push_str(&part);
    }
    let start = groups.len().saturating_sub(height);
    groups
        .into_iter()
        .skip(start)
        .map(|mut s| {
            if s.width() > width {
                while s.width() + 9 > width && !s.is_empty() {
                    s.pop();
                }
                s.push_str("… [L] log");
            }
            Line::styled(s, t.ink)
        })
        .collect()
}
pub(super) fn feedback(b: &Combat, count: usize, width: usize) -> String {
    let mut notes = vec![];
    let mut round = None;
    for &Record(r, actor, target, fact) in &b.records[b.records.len().saturating_sub(count)..] {
        if round.replace(r).is_some_and(|old| old != r) {
            notes.push(format!("R{r}"))
        }
        let who = short(b, target);
        notes.push(match fact {
            Fact::Points(n) => format!("{n:+} pts"),
            Fact::Hit(_, _, _, _, 0) => format!("{who} 0"),
            Fact::Hit(_, _, _, crit, n) => format!(
                "{}>{who} {}-{n}",
                short(b, actor),
                if crit { "CRIT " } else { "" }
            ),
            Fact::Heal(n) => format!("{who} +{n}"),
            Fact::Miss(..) => format!("{} miss", short(b, actor)),
            Fact::Trait(_, aff) => format!("{aff:?}"),
            Fact::Block => "Blocked".into(),
            Fact::Absorb(n) => format!("Ward blocks {n}"),
            Fact::Summon => format!("+{who}"),
            Fact::Defeated => format!("{who} falls"),
            Fact::Interrupted => format!("{who} stopped"),
            Fact::Applied(c, _) => format!("{who} {c:?}"),
            Fact::Expired(c) => format!("{c:?} ends"),
            Fact::Damage(n) => format!("{who} -{n}"),
            Fact::Empowered => format!("{who} empowered"),
            Fact::Fizzle => format!("{} fizzles", short(b, actor)),
            _ => continue,
        });
    }
    let full = notes.join("  ");
    if full.width() <= width {
        return full;
    }
    let mut line = String::new();
    for note in notes {
        if line.width() + note.width() + 10 > width {
            break;
        }
        line.push_str(&note);
        line.push_str("  ");
    }
    line + "[L] More"
}
pub(super) fn show(
    f: &mut Frame<'_>,
    area: Rect,
    t: &Theme,
    b: &Combat,
    player: &str,
    ui: &crate::accounts::play::battle::BattleUi,
) {
    let r = modal(f, area, t, 96, area.height.saturating_sub(3));
    let unread = if ui.unread > 0 {
        format!(" / {} new", ui.unread)
    } else {
        String::new()
    };
    let inner = panel(
        f,
        r,
        t,
        &format!(
            "HISTORY / Round {}{unread}{}",
            b.round,
            if ui.offset > 0 {
                format!(" / {} newer", ui.offset)
            } else {
                String::new()
            }
        ),
        true,
    );
    let end = b.records.len().saturating_sub(ui.offset);
    let mut lines = vec![];
    for (i, &rec) in b.records[..end].iter().enumerate() {
        if i == 0 || b.records[i - 1].0 != rec.0 {
            lines.push(Line::styled(format!("  Round {}", rec.0), t.title));
        }
        lines.push(result(b, player, t, rec))
    }
    let body = Paragraph::new(lines).wrap(Wrap { trim: false });
    let scroll = body
        .line_count(inner.width)
        .saturating_sub(inner.height.into());
    f.render_widget(body.scroll((scroll as u16, 0)), inner);
    scrollbar(
        f,
        inner,
        b.records.len(),
        end.saturating_sub(inner.height.into()),
        t,
    );
}
