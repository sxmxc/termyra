//! Bounded combat records and compact feedback share authoritative facts.
use super::*;
pub(super) fn result(
    b: &Combat,
    player: &str,
    t: &Theme,
    resource: &str,
    Record(_, id, to, event): Record,
) -> Line<'static> {
    let who = if id == 0 { player } else { name(b, id) };
    let target = if to == 0 { player } else { name(b, to) };
    let resource = pool(b, id, resource);
    use Fact::*;
    let roll = |lead: String, d, m: i16, defense: &str, target: i16, outcome: String, color| {
        Line::from(vec![
            Span::styled(lead, t.ink),
            die(t, d),
            Span::styled(
                format!(
                    " {m:+} = {} vs {defense} {target}  ",
                    i32::from(d) + i32::from(m)
                ),
                t.ink,
            ),
            Span::styled(outcome, color),
        ])
    };
    let (s, c) = match event {
        Empowered => (format!("{who} queues Crush for {target}"), t.warning),
        Save(d) => {
            return Line::from(vec![
                Span::styled(format!("{who} · Death save "), t.ink),
                die(t, d),
                Span::styled(
                    if d >= 10 {
                        " vs DC 10  Success"
                    } else {
                        " vs DC 10  Failure"
                    },
                    t.ink,
                ),
            ]);
        }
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
            (format!("{who} drinks {item}"), t.title)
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
        Hit(d, m, ac, crit, n) => {
            let ally = to == 0 || b.party.iter().any(|m| m.0 == to);
            let hit = if crit { "CRITICAL HIT" } else { "HIT" };
            let effect = match (n, ally) {
                (0, true) => "0 HP · Ward absorbed hit".into(),
                (0, false) => "0 HP · Immune".into(),
                _ => format!("-{n} HP"),
            };
            return roll(
                format!("{who} → {target} "),
                d,
                m,
                "AC",
                ac,
                format!("{hit}  {effect}"),
                if ally { t.danger } else { t.success },
            );
        }
        Miss(d, m, ac) => {
            return roll(
                format!("{who} → {target} "),
                d,
                m,
                "AC",
                ac,
                "MISS".into(),
                t.muted,
            );
        }
        Block => (format!("{target} blocks {who}’s heavy strike."), t.success),
        Absorb(n) => (format!("{target}’s Ward absorbs {n} damage."), t.magic),
        Trait(el, v) => (
            format!(
                "{target} {} {el:?} damage.",
                match v {
                    Affinity::Weak => "is weak to",
                    Affinity::Resist => "resists",
                    Affinity::Immune => "is immune to",
                }
            ),
            t.warning,
        ),
        Heal(n) if id == to => (format!("{target} +{n} HP"), t.success),
        Heal(n) => (format!("{who} heals {target} +{n} HP"), t.success),
        Points(n) => (
            format!(
                "{who} {} {} {resource}",
                if n < 0 { "spends" } else { "recovers" },
                n.unsigned_abs()
            ),
            t.magic,
        ),
        Applied(e, n) => (
            format!("{target} gains {e:?} · {}", duration(e, n)),
            t.magic,
        ),
        Expired(e) => (format!("{target} loses {e:?}"), t.muted),
        Intent(i) => (format!("{who} prepares {i:?}"), t.warning),
        Interrupted => (format!("{target} interrupted"), t.title),
        Gear(trigger, n) => {
            use protocol::play::Trigger::*;
            let effect = match trigger {
                BreakMark => "marked damage",
                Brace => "Ward from defending",
                Rescue => "Ward from healing",
                Disrupt => "resource",
            };
            (
                if id == to {
                    format!("{who} / gear +{n} {effect}")
                } else {
                    format!("{who} grants {target} +{n} {effect}")
                },
                t.title,
            )
        }
        Fizzle => (format!("{who} / action fizzles"), t.muted),
        Summon => (format!("{who} summons {target}"), t.warning),
        Defeated => (format!("{who} falls"), t.success),
        Escape(d, m, dc, ok) => {
            return roll(
                format!("{who} · Flee "),
                d,
                m,
                "DC",
                dc,
                if ok { "escaped" } else { "failed" }.into(),
                t.warning,
            );
        }
        Damage(n) => (format!("{target} -{n} HP"), t.danger),
        Ready => (
            if b.party.is_empty() {
                "Your turn.   Main ready".into()
            } else {
                format!("{who}’s turn")
            },
            t.success,
        ),
    };
    Line::styled(s, c)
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
        let compact = build(true);
        if compact.width() > width {
            let (now, next) = compact.split_once("  | ").unwrap_or((&compact, ""));
            if now.width() + next.width() < width {
                format!("{now} {next}")
            } else {
                now.trim_start_matches("ORDER  ").to_owned()
            }
        } else {
            compact
        }
    } else {
        line
    }
}
fn pool<'a>(b: &'a Combat, id: u16, fallback: &'a str) -> &'a str {
    b.party
        .iter()
        .find(|m| m.0 == id)
        .map_or(fallback, |m| &m.7)
}
pub(super) fn compact(
    b: &Combat,
    player: &str,
    pool_name: &str,
    settings: settings::Settings,
    t: &Theme,
    height: usize,
    width: usize,
) -> Vec<Line<'static>> {
    let mut lines: Vec<Line<'static>> = vec![];
    for (i, &r) in b.records.iter().enumerate() {
        let Record(_, actor, to, fact) = r;
        let label = |id| if id == 0 { player } else { name(b, id) };
        let previous = i.checked_sub(1).and_then(|j| b.records.get(j));
        if previous.is_some_and(|v| v.0 != r.0) {
            lines.push(Line::styled(format!("Round {}", r.0), t.title));
        }
        let text = match fact {
            Fact::Initiative(_) | Fact::Points(0) | Fact::Heal(0) | Fact::Damage(0) => continue,
            Fact::Applied(..) if previous == Some(&r) => continue,
            Fact::Points(n)
                if n < 0
                    && previous.is_some_and(|v| v.1 == actor && matches!(v.3, Fact::Used(_)))
                    && let Some(line) = lines.last_mut() =>
            {
                line.spans.push(Span::styled(
                    format!(" ({n} {})", pool(b, actor, pool_name)),
                    t.magic,
                ));
                continue;
            }
            Fact::Applied(Condition::Ward, n) => format!("{} gains {n} Ward.", label(to)),
            Fact::Applied(c, _) if settings.combat_detail == settings::Detail::Compact => {
                format!("{} gains {c:?}.", label(to))
            }
            Fact::Miss(..) | Fact::Hit(..) if settings.detailed_rolls => {
                lines.push(result(b, player, t, pool_name, r));
                continue;
            }
            Fact::Save(n) if !settings.detailed_rolls => format!(
                "{} {} a death save.",
                label(actor),
                if n >= 10 { "passes" } else { "fails" }
            ),
            Fact::Escape(_, _, _, ok) if !settings.detailed_rolls => format!(
                "{} {}",
                label(actor),
                if ok { "escapes." } else { "fails to escape." }
            ),
            Fact::Miss(..) => format!("{} misses {}.", label(actor), label(to)),
            Fact::Hit(_, _, _, crit, n) => format!(
                "{} hits {} for {n} HP{}",
                label(actor),
                label(to),
                if crit { " (critical)" } else { "" }
            ),
            Fact::Ready => format!("{}’s turn.", label(actor)),
            _ => {
                lines.push(result(b, player, t, pool_name, r));
                continue;
            }
        };
        lines.push(Line::styled(text, t.ink));
    }
    // Keep a complete newest line visible even when a narrow grid wraps it.
    let mut used = 0;
    let mut start = lines.len();
    for line in lines.iter().rev() {
        used += line.width().div_ceil(width.max(1));
        if used > height && start < lines.len() {
            break;
        }
        start -= 1;
    }
    lines.drain(..start);
    lines
}
pub(super) fn show(
    f: &mut Frame<'_>,
    area: Rect,
    t: &Theme,
    b: &Combat,
    player: &str,
    play: &Play,
) {
    let ui = &play.battle;
    let extra = if ui.previous.is_none() {
        play.scene.log.as_slice()
    } else {
        &[]
    };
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
    let count = b.records.len() + extra.len();
    let end = count.saturating_sub(ui.offset);
    let mut lines = vec![];
    for (i, &rec) in b.records[..end.min(b.records.len())].iter().enumerate() {
        if i == 0 || b.records[i - 1].0 != rec.0 {
            lines.push(Line::styled(format!("  Round {}", rec.0), t.title));
        }
        lines.push(result(b, player, t, &play.scene.resource, rec))
    }
    lines.extend(
        extra
            .iter()
            .take(end.saturating_sub(b.records.len()))
            .map(|s| Line::styled(s.as_str(), t.warning)),
    );
    let body = Paragraph::new(lines).wrap(Wrap { trim: false });
    let scroll = body
        .line_count(inner.width)
        .saturating_sub(inner.height.into());
    f.render_widget(body.scroll((scroll as u16, 0)), inner);
    scrollbar(f, inner, count, end.saturating_sub(inner.height.into()), t);
}
