use super::*;
impl Play {
    pub(super) fn popup(
        &self,
        f: &mut Frame<'_>,
        area: Rect,
        t: &Theme,
        b: &Combat,
        foe: &Opponent,
        player: &str,
    ) {
        use Popup::*;
        let ui = &self.battle;
        if ui.popup == Some(History) {
            return history::show(f, area, t, b, player, self);
        }
        let s = &self.scene;
        let vitals = format!(
            "HP {}/{}    {} {}/{}    Supplies {}",
            s.hp, s.max_hp, s.resource, s.points, s.capacity, s.supplies
        );
        let saves = || {
            let [fail, pass] = b.saves.unwrap_or_default();
            let rolls = b
                .records
                .iter()
                .filter_map(|r| {
                    if let Fact::Save(d) = r.3 {
                        Some(d.to_string())
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>()
                .join("  ");
            let mut lines = vec![format!("Successes {pass}/3    Failures {fail}/3")];
            if self.settings.detailed_rolls && !rolls.is_empty() {
                lines.push(format!("Rolls vs 10    {rolls}"))
            }
            lines.push(String::new());
            lines
        };
        let (title, lines) = match ui.popup {
            Some(Inspect) => (
                format!("INSPECT / {}", foe.name),
                vec![
                    format!("Lv {}  {:?}  {:?}", foe.level, foe.rank, foe.role),
                    match foe.variant {
                        Some(Variant::Armored) => format!("Armored · +{} AC included", foe.armored),
                        Some(Variant::Frenzied) => format!(
                            "Frenzied · +{} damage at {}% HP or less",
                            foe.frenzy, foe.frenzy_percent
                        ),
                        None => String::new(),
                    },
                    format!(
                        "HP {}/{}     AC {}    Initiative {}",
                        foe.hp, foe.max, foe.ac, foe.initiative
                    ),
                    intent(b, foe),
                    if b.delayed.contains(&foe.id) {
                        "* Delayed to last next round".into()
                    } else {
                        format!(
                            "Next round   {}",
                            b.next
                                .iter()
                                .map(|&id| short(b, id))
                                .collect::<Vec<_>>()
                                .join(" > ")
                        )
                    },
                    conditions(&foe.effects),
                    if foe.known.is_empty() {
                        "Traits unknown".into()
                    } else {
                        foe.known
                            .iter()
                            .map(|(e, a)| format!("{a:?} to {e:?}"))
                            .collect::<Vec<_>>()
                            .join(", ")
                    },
                ],
            ),
            Some(Conditions) => {
                let mut lines = s.ailments.clone();
                let acting = b
                    .order
                    .first()
                    .filter(|_| b.saves.is_none())
                    .map_or("You", |&id| name(b, id));
                for (who, list) in std::iter::once((acting, &b.effects))
                    .chain(b.conditions.iter().map(|(id, e)| (name(b, *id), e)))
                    .chain(b.foes.iter().map(|v| (v.name.as_str(), &v.effects)))
                {
                    for &(e, n) in list {
                        lines.push(format!(
                            "{who} / {e:?} · {} · {}",
                            duration(e, n),
                            explain(e)
                        ))
                    }
                }
                if lines.is_empty() {
                    lines.push("No active conditions.".into())
                }
                ("CONDITIONS · Up/Down".into(), lines)
            }
            Some(Confirm) => {
                let Some(a) = ui.choice(b) else { return };
                match a.skill {
                    _ if a.reason.is_some() => (
                        "UNAVAILABLE".into(),
                        vec![reason(a).into(), "[Esc] Back".into()],
                    ),
                    _ if !b.recipients(a.skill).is_empty() => {
                        let mut choices = vec![format!(
                            "{}  /  {}  /  Up or Down",
                            cost(a),
                            if a.quick { "Quick" } else { "Main" }
                        )];
                        for (n, (id, heal)) in b.recipients(a.skill).iter().enumerate() {
                            if let Some(m) = b.party.iter().find(|m| m.0 == *id) {
                                choices.push(format!(
                                    "{} {}  {}/{} HP  +{heal}",
                                    if ui.ally == n { ">" } else { " " },
                                    m.1,
                                    m.4,
                                    m.5
                                ))
                            }
                        }
                        choices.push(effect(a.effect, a.strength, a.regrowth_hp));
                        (a.name.to_uppercase(), choices)
                    }
                    Skill::Defend => (
                        "DEFEND".into(),
                        vec![
                            "Incoming attacks have disadvantage.".into(),
                            "Block telegraphed heavy strikes.".into(),
                            "".into(),
                            "Until next turn after a foe acts / Main action".into(),
                        ],
                    ),
                    Skill::Flee => {
                        let (exit, m, dc, p) = &b.escape;
                        let mut lines = vec![
                            format!("DEX {m:+}  /  DC {dc}  /  {p}% success"),
                            "Failure spends your main action.".into(),
                            "Escape keeps your finds but causes exhaustion.".into(),
                        ];
                        if b.retreats.is_empty() {
                            lines.push(format!("Retreat to {exit}"))
                        } else {
                            if b.retreats.len() > 1 {
                                lines.push("[Up/Down] Choose an exit".into())
                            }
                            for (i, (heading, name)) in b.retreats.iter().enumerate() {
                                lines.push(format!(
                                    "{} {heading:?} · {name}",
                                    if i == ui.retreat { ">" } else { " " }
                                ))
                            }
                        }
                        ("FLEE".into(), lines)
                    }
                    _ => (
                        a.name.to_uppercase(),
                        vec![
                            "Target   Self".into(),
                            preview(a, foe, &self.scene.resource),
                            a.item_effect
                                .clone()
                                .unwrap_or_else(|| effect(a.effect, a.strength, a.regrowth_hp)),
                        ],
                    ),
                }
            }
            Some(Lost) => (
                "CONTROL LOST".into(),
                vec![
                    "This session cannot submit the turn.".into(),
                    "Return to roster and reselect.".into(),
                    "No action will be replayed.".into(),
                ],
            ),
            Some(Result(r)) => {
                let mut lines = vec![];
                if r == BattleResult::Victory {
                    if b.foes.len() == 1 {
                        lines.push(format!(
                            "{} defeated ({}/{})  /  {}",
                            foe.name, foe.hp, foe.max, s.location
                        ));
                    } else {
                        lines.push(format!("Group defeated  /  {}", s.location));
                        lines.push(
                            b.foes
                                .iter()
                                .map(|f| format!("{} ({}/{})", f.name, f.hp, f.max))
                                .collect::<Vec<_>>()
                                .join(", "),
                        );
                    }
                    lines.push(String::new());
                } else {
                    if let Some((d, m, dc)) = b.records.iter().rev().find_map(|r| match r.3 {
                        Fact::Escape(d, m, dc, true) => Some((d, m, dc)),
                        _ => None,
                    }) {
                        lines.push(format!(
                            "Escape  {d} {m:+} = {} vs DC {dc} / Success",
                            d + m
                        ));
                    }
                    lines.push(format!("Retreated to {}", s.location));
                }
                lines.push(vitals);
                if let PlayState::Expedition {
                    exploration,
                    choices,
                    ..
                } = &s.state
                {
                    lines.push(format!(
                        "Carried    {} gold / unsettled",
                        exploration.carried
                    ));
                    for m in exploration.party.iter().skip(1) {
                        lines.push(format!("{}  {}/{} HP  {} points", m.1, m.4, m.5, m.6))
                    }
                    if r == BattleResult::Victory {
                        lines.push(format!("+{} XP pending / [I] Inspect room cache", s.earned));
                        if let Some(item) = choices.iter().find(|c| c.action == Move::Take) {
                            lines.push(match item.label.strip_prefix("Take ") {
                                Some(name) => format!("Loose here: {name}"),
                                None => item.label.clone(),
                            })
                        }
                        lines.push(exploration.objective.clone());
                    }
                }
                lines.push(String::new());
                lines.push(
                    if r == BattleResult::Escaped {
                        "Injuries retained. Expedition continues."
                    } else {
                        "Explore or type look to inspect the room."
                    }
                    .into(),
                );
                (format!("{r:?}").to_uppercase(), lines)
            }
            Some(Defeat) => {
                let mut lines = saves();
                lines.extend(s.log.clone());
                if matches!(s.state, PlayState::Memorial) {
                    lines.push("The company is archived with the player.".into());
                    lines.push("No revival. The active character slot is free.".into());
                    lines.push("Return to the roster to visit the memorial.".into());
                } else {
                    lines.push(format!("{}  /  {vitals}", s.location));
                    lines.push("Field loot lost. Secured belongings kept.".into());
                    lines.push("Choose Rest upstairs at the tavern before departing again.".into());
                }
                (
                    if matches!(s.state, PlayState::Memorial) {
                        "PERMANENT DEATH"
                    } else {
                        "RECOVERY"
                    }
                    .into(),
                    lines,
                )
            }
            None if b.saves.is_some() => {
                let mut lines = saves();
                lines.push("Three successes stabilize you.".into());
                lines.push(
                    if b.hardcore {
                        "Three failures mean permanent death."
                    } else {
                        "Three failures mean revival at the tavern."
                    }
                    .into(),
                );
                lines.push("Expedition spoils will be lost.".into());
                ("DOWNED".into(), lines)
            }
            _ => return,
        };
        let outcome = matches!(ui.popup, Some(Defeat | Result(_))) || b.saves.is_some();
        let width = if outcome || ui.popup == Some(Conditions) {
            60
        } else {
            50
        };
        let mut body = Paragraph::new(
            lines
                .into_iter()
                .enumerate()
                .map(|(i, line)| {
                    let color = if line.starts_with("Loose")
                        || line.contains("lost.")
                        || line.contains("permanent death")
                        || line.starts_with("No revival")
                    {
                        t.warning
                    } else if i == 0 {
                        t.title
                    } else {
                        t.ink
                    };
                    Line::styled(line, color)
                })
                .collect::<Vec<_>>(),
        )
        .wrap(Wrap { trim: true });
        let rows = body.line_count(area.width.min(width).saturating_sub(4)) as u16;
        let padding = u16::from(area.height >= rows + 5);
        let r = modal(f, area, t, width, rows + 2 + padding * 2);
        let inner = panel(f, r, t, &title, true);
        if padding > 0 {
            body = body.block(Block::default().padding(ratatui::widgets::Padding::vertical(1)))
        }
        if ui.popup == Some(Conditions) {
            let rows = body.line_count(inner.width) as u16;
            let offset = ui
                .condition_scroll
                .get()
                .min(rows.saturating_sub(inner.height));
            ui.condition_scroll.set(offset);
            body = body.scroll((offset, 0));
        }
        f.render_widget(body, inner)
    }
}
pub(in crate::accounts::view) fn explain(c: Condition) -> &'static str {
    use Condition::*;
    match c {
        Guard => "Disadvantage and heavy block",
        Ward => "Until spent or next turn after a foe acts",
        Counter => "Return 2 on first surviving hit before next turn after a foe acts",
        Weaken => "Disadvantage",
        Veil => "Incoming disadvantage",
        Expose => "-2 AC",
        Root => "Cancel Crush or Surface",
        Mark => "+2 damage",
        Burn => "Lose HP after each main action. Cleanse removes it",
        Slow => "Act last in the delayed round",
        Curse => "+1 damage per hit",
        Regrowth => "Heal at start of each turn",
        Armor => "AC bonus until next action",
        Exhaustion => "Skill checks -1 until you rest at the tavern",
        Wounds => "Saves -1 each (max -2). Rest at the tavern",
        Downed => "Cannot act. Rescue while allies stand, otherwise death saves",
    }
}
