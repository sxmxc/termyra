use super::*;

fn receipt_details(receipt: &protocol::inventory::Settlement, t: &Theme) -> Option<Line<'static>> {
    let mut details = Vec::new();
    if receipt.bounty > 0 {
        details.push(format!("{} g reward", receipt.bounty));
    }
    match receipt.keys {
        0 => {}
        1 => details.push("1 key expired".into()),
        count => details.push(format!("{count} keys expired")),
    }
    (!details.is_empty()).then(|| Line::styled(details.join(" / "), t.warning))
}

pub(super) fn dialog(form: &Form, f: &mut Frame<'_>, t: &Theme, u: &Pack, p: &Play, d: Dialog) {
    use Dialog::*;
    use protocol::{inventory::Trade, play::PlayState};
    let b = &u.data;
    let owner = p.player.as_str();
    let item = u.selected();
    let name = item.map_or("", |x| x.name.as_str());
    let slot = item
        .and_then(|x| x.worn.or(x.slot))
        .map_or(0, |s| if s == 7 && u.second { 8 } else { s as usize });
    let current_item = b
        .shop
        .as_ref()
        .map_or_else(
            || u.worn(slot).map(|x| x.name.as_str()),
            |shop| {
                shop.equipped
                    .iter()
                    .find(|(i, _)| usize::from(*i) == slot)
                    .map(|(_, name)| name.as_str())
            },
        )
        .unwrap_or("Empty");
    let (title, width, height) = match d {
        Exchange(kind) => (format!("{kind:?}?").to_uppercase(), 76, 23),
        Actions => (name.to_uppercase(), 52, 14),
        Inspect => (format!("INSPECT / {}", name.to_uppercase()), 64, 18),
        Compare => (format!("COMPARE / {}", SLOTS[slot].to_uppercase()), 84, 19),
        Take => ("TAKE ITEMS?".into(), 56, 13),
        Drop => ("DROP ITEMS?".into(), 56, 14),
        Use => ("USE ITEM?".into(), 56, 14),
        Full => ("PACK FULL".into(), 56, 13),
        Choose => ("WHICH ITEM?".into(), 52, 13),
        Extract => ("RETURN TO THE TAVERN?".into(), 70, 18),
        Journal => ("FIELD JOURNAL".into(), 74, 20),
        Receipt => (
            if b.receipt.as_ref().is_some_and(|r| r.abandoned) {
                "ABANDONED"
            } else if b.receipt.as_ref().is_some_and(|r| r.lost) {
                "RECOVERED"
            } else {
                "EXTRACTED"
            }
            .into(),
            70,
            18,
        ),
    };
    let area = modal(
        f,
        f.area(),
        t,
        width.min(f.area().width.saturating_sub(4)),
        height,
    );
    let a = panel(f, area, t, &title, true);
    let [_, content, rule, footer] =
        Layout::vertical([Length(1), Fill(1), Length(1), Length(1)]).areas(a);
    let w = a.width;
    let mut lines = vec![];
    let mut action = "Back";
    let mut options = Vec::new();
    if let Exchange(kind) = d
        && let Some(shop) = &b.shop
    {
        let unit = match kind {
            Trade::Expand => shop.upgrade.unwrap_or(0),
            Trade::Deposit | Trade::Favorite => 0,
            _ => item.and_then(|r| r.quote.as_ref()).map_or(0, |q| q.unit),
        };
        let owner = b
            .member
            .as_ref()
            .map_or(p.player.as_str(), |(_, name)| name.as_str());
        lines.push(Line::styled(
            format!("{} / {}’s pack", shop.name, p.player),
            t.title,
        ));
        lines.push(t.divider(w.into()));
        if kind == Trade::Expand {
            lines.push(Line::styled(
                format!("Add ten slots to {} for {} g", shop.slots, unit),
                t.ink,
            ));
        } else {
            lines.push(Line::styled(name, t.title));
            if matches!(kind, Trade::Buy | Trade::Buyback)
                && let Some(r) = item.filter(|r| r.slot.is_some())
            {
                lines.push(Line::styled(
                    format!(
                        "Compare for {owner} · {} · {} now: {current_item}",
                        fitting(r),
                        SLOTS[slot]
                    ),
                    t.warning,
                ));
                lines.push(Line::styled(
                    format!("Purchase goes to {}’s pack.", p.player),
                    t.muted,
                ));
            }
            if kind == Trade::Favorite {
                lines.push(Line::styled(
                    if item
                        .and_then(|r| r.quote.as_ref())
                        .is_some_and(|q| q.favorite)
                    {
                        "Remove protection?"
                    } else {
                        "Protect from sale, deposit and drop?"
                    },
                    t.warning,
                ));
            } else {
                lines.push(pair("Quantity  [Left / Right]", u.quantity, w, t, t.ink));
                lines.push(pair("Unit price", format!("{unit} g"), w, t, t.ink));
                lines.push(pair(
                    "Total",
                    format!("{} g", u32::from(unit) * u32::from(u.quantity)),
                    w,
                    t,
                    t.warning,
                ));
                if kind == Trade::Sell {
                    lines.push(Line::styled(
                        if item.is_some_and(|r| r.quality == "Rare") {
                            "Rare item! Only the last ten sales are kept."
                        } else {
                            "Only the last ten sales are kept."
                        },
                        t.warning,
                    ))
                }
            }
        }
        match u.exchange(kind) {
            Ok((_, gold, load)) => {
                lines.push(pair(
                    "Gold",
                    format!("{} > {gold}", b.gold),
                    w,
                    t,
                    t.warning,
                ));
                lines.push(pair(
                    "Your load",
                    format!("{} > {load} / {}", b.load, b.capacity),
                    w,
                    t,
                    t.ink,
                ));
                if let Some(r) = item.filter(|_| matches!(kind, Trade::Buy | Trade::Buyback)) {
                    if !r.properties.is_empty() {
                        lines.push(Line::styled(r.properties.clone(), t.magic));
                    }
                    if let Some(v) = r.proposed.as_ref() {
                        let old = &b.current;
                        lines.push(Line::styled(format!("If equipped by {owner}"), t.title));
                        for (label, before, after) in [
                            ("Armor class", old.ac, v.ac),
                            ("Attack", old.attack, v.attack),
                            ("Ability", old.ability, v.ability),
                        ] {
                            if before != after {
                                lines.push(pair(
                                    label,
                                    format!(
                                        "{before:>3} → {after:>3}  ({:+})",
                                        i32::from(after) - i32::from(before)
                                    ),
                                    w,
                                    t,
                                    if after > before { t.success } else { t.danger },
                                ));
                            }
                        }
                        for (skill, before, after) in &v.changes {
                            lines.push(pair(
                                skill,
                                format!("{before:>3} → {after:>3}"),
                                w,
                                t,
                                if after > before { t.success } else { t.danger },
                            ));
                        }
                        if v.off != old.off {
                            lines.push(Line::styled(
                                format!("Off hand   {} → {}", old.off, v.off),
                                t.warning,
                            ));
                        }
                    }
                    if kind == Trade::Buy {
                        lines.push(Line::styled(
                            "Forged stock refreshes on return after a completed quest, victory or new discovery.",
                            t.muted,
                        ));
                    }
                }
                action = "Confirm"
            }
            Err(reason) => lines.push(Line::styled(reason, t.danger)),
        }
    } else if d == Journal {
        if b.archived > 0 {
            lines.push(Line::styled(
                "[Left / Right] Previous itemized receipts",
                t.title,
            ));
        }
        if let Some((n, page)) = &u.archive {
            lines.push(Line::styled(
                format!(
                    "{} · Receipt {} of {}",
                    if *n == 0 && b.receipt.is_none() {
                        "Latest"
                    } else {
                        "Prior"
                    },
                    n + 1,
                    b.archived
                ),
                t.title,
            ));
            lines.extend(page.journal.iter().map(|s| Line::styled(s, t.ink)));
            if let Some(r) = &page.receipt {
                lines.extend(receipt_details(r, t));
                lines.push(Line::styled(
                    if r.lost { "LOST" } else { "SECURED" },
                    if r.lost { t.danger } else { t.success },
                ));
            }
            if page.rows.is_empty() {
                lines.push(Line::styled("No items.", t.muted));
            }
            for r in &page.rows {
                lines.push(Line::styled(format!("{} x{}", r.name, r.quantity), t.ink));
            }
        } else {
            if let PlayState::Expedition { exploration, .. } = &p.scene.state {
                lines.push(Line::styled("ACTIVE EXPEDITION", t.title));
                lines.push(Line::styled(&exploration.objective, t.success));
            }
            for entry in &b.journal {
                lines.push(Line::styled(entry, t.ink));
                lines.push(Line::default())
            }
            if lines.is_empty() {
                lines.push(Line::styled("No expeditions yet.", t.muted))
            }
            if let Some(r) = &b.receipt {
                lines.push(Line::styled("LATEST RECEIPT", t.title));
                lines.extend(receipt_details(r, t));
                for row in b.rows.iter().filter(|row| row.receipt) {
                    lines.push(Line::styled(
                        format!(
                            "{}   {} x{}",
                            if r.lost { "Lost" } else { "Secured" },
                            row.name,
                            row.risk
                        ),
                        if r.lost { t.warning } else { t.success },
                    ));
                }
            }
            if matches!(p.scene.state, PlayState::Tavern(_)) {
                lines.push(t.divider(w.into()));
                lines.push(Line::styled(
                    format!(
                        "{}   HP {}/{}   Load {}/{}",
                        p.scene.location, p.scene.hp, p.scene.max_hp, b.load, b.capacity
                    ),
                    t.title,
                ));
                lines.push(Line::styled(
                    if !p.scene.ailments.is_empty() || p.scene.hp < p.scene.max_hp {
                        "Rest before the next departure."
                    } else if b.load >= b.capacity {
                        "Store or sell surplus before leaving."
                    } else {
                        "Review destinations at the board."
                    },
                    t.ink,
                ));
            }
        }
    } else if matches!(d, Extract | Receipt) {
        for issue in &p.scene.ailments {
            lines.push(Line::styled(issue, t.warning));
        }
        if d == Extract
            && let PlayState::Expedition { exploration, .. } = &p.scene.state
        {
            lines.push(Line::styled(&exploration.dungeon, t.ink));
            lines.push(Line::styled(&exploration.objective, t.title));
            lines.push(Line::styled(
                expedition_xp(
                    p.scene.earned,
                    exploration.completion_xp,
                    exploration.bonus_xp,
                ),
                t.ink,
            ));
        }
        let receipt = b.receipt.as_ref().filter(|_| d == Receipt);
        let lost = receipt.is_some_and(|r| r.lost);
        if d == Receipt
            && let Some(summary) = b.journal.first()
        {
            lines.push(Line::styled(summary, t.ink));
        }
        let gold = receipt.map_or(b.carried.unwrap_or(0), |r| r.gold);
        let bounty = receipt.map_or(b.bounty, |r| r.bounty);
        let finds = b
            .rows
            .iter()
            .filter(|r| {
                if d == Receipt {
                    r.receipt
                } else {
                    r.risk > 0 && !r.loose
                }
            })
            .map(|r| format!("{} x{}", r.name, r.risk))
            .collect::<Vec<_>>();
        lines.extend([
            Line::styled(&p.scene.location, t.title),
            Line::styled(
                if d == Receipt {
                    if lost {
                        "Field supplies forfeited"
                    } else {
                        "EXPEDITION ENDED"
                    }
                } else if matches!(&p.scene.state, PlayState::Expedition { exploration, .. } if exploration.withdrawal && !exploration.explore) {
                    "Return before finishing the quest?"
                } else {
                    "Return home with your finds?"
                },
                if lost || d == Extract { t.warning } else { t.success },
            ),
            pair(
                "Expedition gold",
                format!(
                    "{gold} g {}",
                    if lost {
                        "lost"
                    } else if d == Extract {
                        "to secure"
                    } else {
                        "secured"
                    }
                ),
                w,
                t,
                t.warning,
            ),
            pair("Saved gold", b.gold, w, t, t.ink),
            pair(
                if d == Extract {
                    "XP on return"
                } else {
                    "XP secured"
                },
                b.xp,
                w,
                t,
                t.success,
            ),
        ]);
        if bounty > 0 {
            lines.push(pair("Quest reward", format!("{bounty} g"), w, t, t.ink));
        }
        lines.extend([
            t.divider(w.into()),
            Line::styled(
                format!(
                    "{} / {}",
                    if lost {
                        "LOST"
                    } else if d == Receipt {
                        "SECURED"
                    } else {
                        "RETURN WITH"
                    },
                    stack_count(finds.len()).to_uppercase()
                ),
                if lost { t.danger } else { t.success },
            ),
            Line::styled(finds.join(", "), t.ink),
            Line::default(),
            Line::styled(
                if lost {
                    "Lost gear leaves its slots empty."
                } else {
                    "Equipped items keep their slots."
                },
                t.muted,
            ),
        ]);
        if d == Extract {
            if matches!(&p.scene.state, PlayState::Expedition { exploration, .. } if !exploration.keys.is_empty())
            {
                lines.push(Line::styled("Expedition keys expire on return.", t.title));
            }
        } else {
            lines.push(Line::styled(
                if p.scene.next.is_some_and(|goal| {
                    p.scene
                        .xp
                        .parse::<u64>()
                        .is_ok_and(|xp| xp >= u64::from(goal))
                }) {
                    "Training ready / Company > Level up"
                } else {
                    "Review the journal or prepare at the tavern."
                },
                t.title,
            ));
        }
        action = if d == Extract && b.exit {
            "Extract"
        } else {
            "Open pack"
        };
    } else if d == Choose {
        lines.push(Line::styled(format!("> {}", u.pending), t.title));
        for (n, i) in u
            .matches
            .iter()
            .enumerate()
            .skip(u.choice.saturating_sub(4))
            .take(6)
        {
            let r = &b.rows[*i];
            options.push((lines.len(), n, r.name.as_str()));
            lines.push(Line::styled(
                format!(
                    "{} {}. {} / {}",
                    if u.choice == n { ">" } else { " " },
                    n + 1,
                    r.name,
                    if r.loose { "Loose" } else { state(r) }
                ),
                if u.choice == n {
                    t.selected
                } else {
                    t.panel.fg(t.ink)
                },
            ))
        }
        action = "Select"
    } else if let Some(r) = item {
        match d {
            Actions => {
                lines.extend([
                    Line::styled(format!("{} / {}", r.quality, state(r)), t.title),
                    Line::default(),
                ]);
                for (n, (label, kind)) in u.actions().iter().enumerate() {
                    options.push((lines.len(), n, *label));
                    let locked = b.combat && matches!(kind, Drop | Compare) && *label != "Compare"
                        || *kind == Use && r.quick_use && b.spent;
                    lines.push(Line::styled(
                        format!(
                            "{} {label:<16}{}",
                            if n == u.choice { ">" } else { " " },
                            if locked { "Locked" } else { "" }
                        ),
                        if n == u.choice {
                            t.selected
                        } else {
                            t.panel.fg(t.ink)
                        },
                    ))
                }
                lines.extend([
                    Line::default(),
                    Line::styled(
                        if b.combat {
                            match (r.treatments.is_empty(), r.quick_use) {
                                (true, _) => "Gear locked during combat.",
                                (false, true) => "Gear locked. Use costs one quick action.",
                                (false, false) => "Gear locked. Use costs one main action.",
                            }
                            .into()
                        } else {
                            risk(r)
                        },
                        t.warning,
                    ),
                ]);
                action = "Select"
            }
            Inspect => {
                lines.extend([
                    Line::styled(
                        format!(
                            "{} / {} / {} wt each",
                            r.quality,
                            ["Item", "Equipment", "Consumable", "Material", "Quest"]
                                [r.category as usize],
                            r.weight
                        ),
                        t.title,
                    ),
                    t.divider(w.into()),
                    Line::styled(&*r.description, t.ink),
                    Line::styled(&*r.properties, t.title),
                    Line::default(),
                    pair("Quantity", r.quantity, w, t, t.ink),
                    pair(
                        "Training",
                        if r.requirement.is_empty() {
                            "None"
                        } else {
                            &r.requirement
                        },
                        w,
                        t,
                        t.ink,
                    ),
                    pair(
                        "Slot",
                        r.worn.or(r.slot).map_or("--", |s| SLOTS[s as usize]),
                        w,
                        t,
                        t.ink,
                    ),
                    Line::default(),
                    Line::styled(risk(r), t.warning),
                ]);
                if let Some(s) = &r.proposed
                    && r.slot == Some(0)
                    && r.worn.is_none()
                {
                    lines.push(pair(
                        "Your damage",
                        format!("{} / {}", formula(s), s.element),
                        w,
                        t,
                        t.ink,
                    ))
                }
                action = "Close"
            }
            Compare => {
                let who = b
                    .member
                    .as_ref()
                    .map_or(p.player.as_str(), |(_, name)| name.as_str());
                lines.push(Line::styled(
                    format!(
                        "Wearer: {who} · {} · Replaces: {current_item}{}",
                        SLOTS[slot],
                        if r.two && r.worn.is_none() && b.current.off != "Empty" {
                            format!(" and {} (both hands)", b.current.off)
                        } else {
                            String::new()
                        }
                    ),
                    t.title,
                ));
                if let Some((_, name)) = &b.member {
                    use protocol::inventory::Custody;
                    let source = match r.custody {
                        Some(Custody::Personal) => format!("{name}’s personal kit"),
                        Some(Custody::Loan) => format!("Loan from {owner}"),
                        Some(Custody::Pack) => format!("Loan from {owner}’s pack"),
                        None => format!("Purchase goes to {owner}’s pack"),
                    };
                    lines.push(Line::styled(source, t.title));
                    if b.shop.is_none() {
                        for n in [Some(slot), (r.two && r.worn.is_none()).then_some(1)]
                            .into_iter()
                            .flatten()
                        {
                            if let Some(old) = u.worn(n) {
                                let dest = if old.custody == Some(Custody::Loan) {
                                    format!("{owner}’s pack")
                                } else {
                                    format!("{name}’s personal kit")
                                };
                                lines.push(Line::styled(format!("{} → {dest}", old.name), t.ink))
                            }
                        }
                    }
                    let [load, capacity] = b
                        .shop
                        .as_ref()
                        .and_then(|s| s.fitting)
                        .unwrap_or([b.load, b.capacity]);
                    let next = r
                        .recipient_load
                        .map_or_else(|| "unavailable".into(), |v| v.to_string());
                    lines.push(Line::styled(
                        format!("{name} / Load {load} > {next} of {capacity}"),
                        t.title,
                    ))
                }
                let current = &b.current;
                let next = if u.second {
                    r.second.as_ref()
                } else {
                    r.proposed.as_ref()
                };
                let col = |s: &Stats| {
                    [
                        format!("{:+}", s.attack),
                        formula(s),
                        range(s),
                        s.element.clone(),
                        s.ac.to_string(),
                        s.off.clone(),
                        format!("{:+}", s.ability),
                    ]
                };
                let before = col(current);
                let after = next
                    .map(col)
                    .unwrap_or_else(|| std::array::from_fn(|_| "--".into()));
                let compact = w < 52;
                let cw = usize::from(w).saturating_sub(16 + 7) / 2;
                let line = |key: &str, a: &str, b: &str, delta: i32| {
                    let mut spans =
                        if compact || key.width() >= 16 || a.width() >= cw || b.width() >= cw {
                            vec![
                                Span::styled(format!("{key}  "), t.muted),
                                Span::styled(format!("{a} > "), t.ink),
                                Span::styled(b.to_owned(), t.title),
                            ]
                        } else {
                            vec![
                                Span::styled(sheet::fit(key, 16), t.muted),
                                Span::styled(sheet::fit(a, cw), t.ink),
                                Span::styled(sheet::fit(b, cw), t.title),
                            ]
                        };
                    if delta != 0 {
                        spans.push(Span::styled(
                            format!(" {delta:+}"),
                            if delta > 0 { t.success } else { t.danger },
                        ));
                    }
                    Line::from(spans)
                };
                lines.push(Line::styled(
                    format!("{} / {}", r.quality, r.description),
                    t.ink,
                ));
                if next.is_none() {
                    lines.push(Line::styled(
                        if r.requirement.is_empty() || slot == 1 {
                            "Incompatible with the current loadout.".into()
                        } else {
                            format!("Requires {} training.", r.requirement)
                        },
                        t.danger,
                    ));
                }
                lines.push(if compact {
                    Line::styled("CURRENT > PROPOSED", t.title)
                } else {
                    line("", "CURRENT", "PROPOSED", 0)
                });
                let proposed = if r.worn.is_some() { "Empty" } else { name };
                if compact {
                    lines.push(Line::styled(format!("Current: {current_item}"), t.ink));
                    lines.push(Line::styled(format!("Proposed: {proposed}"), t.title));
                } else {
                    lines.push(line("Item", current_item, proposed, 0));
                }
                lines.push(t.divider(w.into()));
                let mut unchanged = Vec::new();
                for (j, key) in [
                    "Attack",
                    "Damage",
                    "Normal hit",
                    "Damage type",
                    "Armor class",
                    "Off hand",
                    "Ability",
                ]
                .iter()
                .enumerate()
                {
                    let delta = next.map_or(0, |v| match j {
                        0 => i32::from(v.attack) - i32::from(current.attack),
                        4 => i32::from(v.ac) - i32::from(current.ac),
                        6 => i32::from(v.ability) - i32::from(current.ability),
                        _ => 0,
                    });
                    let row = line(key, &before[j], &after[j], delta);
                    if compact && before[j] == after[j] {
                        unchanged.push(row);
                    } else {
                        lines.push(row)
                    }
                }
                if let Some(v) = next {
                    for (skill, old, new) in &v.changes {
                        lines.push(line(
                            skill,
                            &format!("{old:+}"),
                            &format!("{new:+}"),
                            i32::from(*new) - i32::from(*old),
                        ));
                    }
                    for (j, skill) in ["Athletics", "Stealth", "Perception"].iter().enumerate() {
                        let delta = i32::from(v.skills[j]) - i32::from(current.skills[j]);
                        if delta != 0 {
                            lines.push(line(
                                skill,
                                &format!("{:+}", current.skills[j]),
                                &format!("{:+}", v.skills[j]),
                                delta,
                            ));
                        }
                    }
                }
                lines.extend(unchanged);
                lines.push(t.divider(w.into()));
                if next.is_some() {
                    lines.push(if r.two && r.worn.is_none() && current.off != "Empty" {
                        Line::styled(
                            format!("Two hands. {} is unequipped.", current.off),
                            t.title,
                        )
                    } else if r.slot == Some(7) && r.worn.is_none() {
                        Line::styled("Left / Right selects Ring I or II.", t.title)
                    } else {
                        Line::styled(
                            if r.properties.is_empty() {
                                &*r.description
                            } else {
                                &*r.properties
                            },
                            t.title,
                        )
                    });
                }
                lines.push(Line::styled(
                    if b.combat {
                        "Equipment locked during combat.".into()
                    } else {
                        risk(r)
                    },
                    t.warning,
                ));
                if next.is_some() && !b.combat && !r.loose && b.shop.is_none() {
                    action = if r.worn.is_some() {
                        "Unequip"
                    } else if r.custody == Some(protocol::inventory::Custody::Pack) {
                        "Lend and equip"
                    } else {
                        "Equip"
                    }
                }
            }
            Take | Drop | Full | Use => {
                let weight = u16::from(r.weight) * u16::from(u.quantity);
                lines.extend([
                    Line::styled(name, t.title),
                    t.divider(w.into()),
                    Line::default(),
                ]);
                if d == Full {
                    lines.extend([
                        pair(
                            "Current load",
                            format!("{} / {}", b.load, b.capacity),
                            w,
                            t,
                            t.ink,
                        ),
                        pair("Added weight", format!("+{weight}"), w, t, t.warning),
                        pair("Over capacity", u.over(), w, t, t.danger),
                        Line::default(),
                        Line::styled("Item left in the room.", t.muted),
                    ]);
                    action = "Open pack"
                } else if d == Use {
                    let Some(target) = r.treatments.get(u.choice) else {
                        return;
                    };
                    lines.push(pair(
                        if r.treatments.len() > 1 {
                            "Recipient [←/→]"
                        } else {
                            "Recipient"
                        },
                        &target.name,
                        w,
                        t,
                        t.title,
                    ));
                    lines.push(pair(
                        "Health",
                        format!("{} > {}", target.hp, target.after),
                        w,
                        t,
                        t.success,
                    ));
                    if let Some(name) = &target.cure {
                        lines.push(Line::styled(format!("Cures {name}"), t.success));
                    }
                    if target.points > 0 {
                        lines.push(pair(
                            &target.resource,
                            format!("+{}", target.points),
                            w,
                            t,
                            t.magic,
                        ));
                    }
                    lines.push(pair(
                        "Remaining",
                        format!("{} > {}", r.quantity, r.quantity - 1),
                        w,
                        t,
                        t.ink,
                    ));
                    lines.push(Line::styled(
                        if b.spent && r.quick_use {
                            "Quick action spent."
                        } else if target.hp == 0 {
                            "Cannot revive."
                        } else if !target.useful() {
                            "No benefit for this recipient."
                        } else if r.quick_use {
                            "Self / One quick action."
                        } else if b.combat {
                            "Self / One main action."
                        } else if r.risk > 0 {
                            "Use one from the stack at risk."
                        } else {
                            "Use one from the secured stack."
                        },
                        t.title,
                    ));
                    if (!r.quick_use || !b.spent) && target.useful() {
                        action = "Use"
                    }
                } else {
                    lines.extend([
                        pair(
                            "Quantity",
                            format!("[-]  {} / {}  [+]", u.quantity, r.quantity),
                            w,
                            t,
                            t.title,
                        ),
                        pair(
                            "New load",
                            format!(
                                "{} / {}",
                                if d == Take {
                                    b.load + weight
                                } else {
                                    b.load.saturating_sub(weight)
                                },
                                b.capacity
                            ),
                            w,
                            t,
                            t.ink,
                        ),
                        Line::default(),
                        Line::styled("Left / Right changes quantity.", t.muted),
                        Line::styled(
                            if b.combat {
                                "Locked during combat."
                            } else if d == Take {
                                "Loose items stay here until taken."
                            } else {
                                "Left behind on extraction."
                            },
                            t.warning,
                        ),
                    ]);
                    if !b.combat {
                        action = if d == Take { "Take" } else { "Drop" }
                    }
                }
            }
            _ => {}
        }
    }
    let options = options
        .into_iter()
        .map(|(row, i, label)| {
            let y = Paragraph::new(lines[..row].to_vec())
                .wrap(Wrap { trim: false })
                .line_count(content.width);
            (y, i, label)
        })
        .collect::<Vec<_>>();
    let body = Paragraph::new(lines).wrap(Wrap { trim: false });
    let height = body.line_count(content.width);
    let offset = u
        .scroll
        .get()
        .min(height.saturating_sub(content.height as usize));
    u.scroll.set(offset);
    for (row, i, label) in options {
        if let Some(y) = row
            .checked_sub(offset)
            .filter(|y| *y < usize::from(content.height))
        {
            form.region(
                Rect::new(content.x, content.y + y as u16, content.width, 1),
                i,
                label,
            )
        }
    }
    f.render_widget(body.scroll((offset as u16, 0)), content);
    if height > content.height as usize {
        f.render_widget(Line::styled("[PgUp/Dn]", t.title).right_aligned(), rule)
    }
    if height <= content.height as usize {
        f.render_widget(t.divider(w.into()), rule);
    }
    f.render_widget(
        pair(&format!("[Enter] {action}"), "[Esc] Back", w, t, t.title),
        footer,
    )
}
