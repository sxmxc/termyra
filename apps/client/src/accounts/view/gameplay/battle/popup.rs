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
            return history::show(f, area, t, b, player, ui);
        }
        let s = &self.scene;
        let vitals = format!(
            "HP {}/{}    {} {}/{}    Tonics {}",
            s.hp,
            s.max_hp,
            resource(&s.resource),
            s.points,
            s.capacity,
            s.tonics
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
            if !rolls.is_empty() {
                lines.push(format!("Rolls vs 10    {rolls}"))
            }
            lines.push(String::new());
            lines
        };
        let (title, lines) = match ui.popup {
            Some(Contact) => (
                self.scene.location.to_uppercase(),
                vec![
                    format!("Hostiles blocking your path: {}", b.foes.len()),
                    b.records
                        .iter()
                        .find_map(|r| match r {
                            Record(_, 0, _, Fact::Initiative(n)) => {
                                Some(format!("Your initiative {n}"))
                            }
                            _ => None,
                        })
                        .unwrap_or_default(),
                    b.foes
                        .iter()
                        .map(|v| format!("{} {}", short(b, v.id), v.initiative))
                        .collect::<Vec<_>>()
                        .join("  "),
                    "Your turn. Choose your action.".into(),
                ],
            ),
            Some(Inspect) => (
                format!("INSPECT / {}", foe.name),
                vec![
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
                let mut lines = vec![];
                let acting = b.order.first().map_or("You", |&id| name(b, id));
                for (who, list) in std::iter::once((acting, &b.effects))
                    .chain(b.conditions.iter().map(|(id, e)| (name(b, *id), e)))
                    .chain(b.foes.iter().map(|v| (v.name.as_str(), &v.effects)))
                {
                    for &(e, n) in list {
                        lines.push(format!("{who} / {e:?} {n}  {}", explain(e)))
                    }
                }
                if lines.is_empty() {
                    lines.push("No active conditions.".into())
                }
                ("CONDITIONS".into(), lines)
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
                        choices.push(effect(a.effect).into());
                        (a.name.to_uppercase(), choices)
                    }
                    Skill::Defend => (
                        "DEFEND".into(),
                        vec![
                            "Incoming attacks have disadvantage.".into(),
                            "Block telegraphed heavy strikes.".into(),
                            "".into(),
                            "Until next turn  /  Main action".into(),
                        ],
                    ),
                    Skill::Flee => {
                        let (exit, m, dc, p) = &b.escape;
                        (
                            format!("FLEE TO {}", exit.to_uppercase()),
                            vec![
                                format!("DEX {m:+}  /  DC {dc}  /  {p}% success"),
                                "Failure spends your main action.".into(),
                                "".into(),
                                "Keep loot. The expedition continues.".into(),
                            ],
                        )
                    }
                    _ => (
                        a.name.to_uppercase(),
                        vec![
                            "Target   Self".into(),
                            preview(a, foe),
                            effect(a.effect).into(),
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
                    let lead = name(b, 1);
                    lines.push(format!("{lead} defeated  /  {}", s.location));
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
                    lines.push(format!("Safe in {}", s.location));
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
                        if !b.boss || exploration.terms.is_some() {
                            lines.push(exploration.objective.clone());
                        }
                    }
                }
                lines.push(String::new());
                lines.push(
                    if r == BattleResult::Escaped {
                        "Injuries retained. Expedition continues."
                    } else if b.boss {
                        "Collect loose loot before typing return."
                    } else {
                        "Explore or type look to inspect the room."
                    }
                    .into(),
                );
                (
                    if b.boss && r == BattleResult::Victory {
                        "BOSS VICTORY".into()
                    } else {
                        format!("{r:?}").to_uppercase()
                    },
                    lines,
                )
            }
            Some(Defeat) => {
                let mut lines = saves();
                lines.extend(s.log.clone());
                if matches!(s.state, PlayState::Memorial) {
                    lines.push("The company is archived with its founder.".into());
                    lines.push("No revival. The active character slot is free.".into());
                    lines.push("Return to the roster to visit the memorial.".into());
                } else {
                    lines.push(format!("{}  /  {vitals}", s.location));
                    lines.push("Field loot lost. Secured belongings kept.".into());
                    lines.push("Rest at the inn before the next contract.".into());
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
        f.render_widget(body, inner)
    }
}
pub(in crate::accounts::view) fn explain(c: Condition) -> &'static str {
    use Condition::*;
    match c {
        Guard => "Block heavy blows until next turn",
        Ward => "Absorb damage until next turn",
        Counter => "Retaliate on first melee hit",
        Weaken | Veil => "Next attack at disadvantage",
        Expose => "-2 AC on next attack",
        Root => "Cancel next charge",
        Mark => "+2 on next hit",
        Burn => "Lose 1 HP each turn",
        Slow => "Last next round",
        Curse => "+1 on hits",
        Regrowth => "Recover 2 HP per turn",
        Armor => "AC bonus until next action",
    }
}
