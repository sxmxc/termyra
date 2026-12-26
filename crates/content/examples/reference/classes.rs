use super::*;
use engine::combat::{Aim, CombatSkill, Discipline, Effect, GainOn, Hero, Rider};

fn action(s: &CombatSkill) -> String {
    use Effect::*;
    let target = match s.aim {
        Aim::One => "one foe",
        Aim::All => "all foes",
        Aim::Pair => "two living foes",
        Aim::SelfOnly if matches!(s.effect, Ward | Cleanse | Sanctuary | Regrowth) => {
            "self or ally"
        }
        Aim::SelfOnly => "self",
    };
    format!("{} · {target}", if s.quick { "Quick" } else { "Main" })
}
fn result(s: &CombatSkill, regen: u8) -> String {
    use Effect::*;
    let mut parts = Vec::new();
    if let Some(d) = &s.damage {
        parts.push(format!("{d} damage"))
    }
    if s.healing > 0 {
        parts.push(format!("heal up to {} HP", s.healing))
    }
    let n = s.strength;
    match s.effect {
        None => (),
        Iron => parts.push(format!("Ward {n} and Counter")),
        Ward | Sanctuary => parts.push(format!("Ward {n}")),
        Regrowth => parts.push(format!("restore {regen} HP for {n} turns")),
        Entangle => parts.push("Root and Weaken".into()),
        Leech => parts.push("on hit regain 3 HP, or 5 against a cursed foe".into()),
        Cleanse => parts.push("remove Burn".into()),
        Interrupt => parts.push("interrupt a channel on hit".into()),
        other => parts.push(format!("{other:?}")),
    }
    parts.join(" · ")
}
fn benefit(r: Rider) -> String {
    use Rider::*;
    match r {
        Aegis(n) => format!("Ward {n} for the party"),
        Ambush(n) => format!("+{n} damage in round one or against foes at half HP or less"),
        Attune(n) => format!("+{n} damage before elemental weakness"),
        Bind => "Curse survivors on hit".into(),
        Bulwark => "Guard yourself and ward the party".into(),
        Cadence => "Add positive weapon power to damage or guard on parry".into(),
        Chorus => "Give the party two turns of Regrowth".into(),
        Decoy => "Veil the party".into(),
        Dread => "Slow survivors on hit".into(),
        Feint => "Veil yourself".into(),
        Fury(n) => format!("+{n} damage at half HP or less"),
        MarkOnHit => "Mark survivors on hit".into(),
        Parry => "Counter the next hit".into(),
        Pilfer => "Recover a point on interrupt against a surviving foe".into(),
        Quarry(n) => format!("+{n} damage against marked foes. Mark survivors on hit"),
        Reap(n) => format!("+{n} damage against foes at half HP or less"),
        Remnants(n) => format!("+{n} damage after a foe falls in this encounter"),
        Sacrifice => "Spend up to 3 HP, keeping at least 1".into(),
        Shift => "Bear guards, Wolf counters".into(),
        Snipe(n) => format!("+{n} damage from behind a living front rank"),
        Storm(n) => format!("+{n} damage against slowed foes"),
        Study => "Reveal weakness before rolling".into(),
    }
}
impl Catalogue<'_> {
    pub fn classes(&self, p: &mut Pages) -> Result {
        let (b, d) = (self.b, self.d);
        let g = &b.progression;
        let [first, second, fork, cap] = g.path_levels;
        let mut xp = format!(
            "Victory earns {} XP and a qualifying discovery earns {} XP. Completion adds XP according to threat.\n\n| Threat | Completion XP |\n|---|---:|\n{}\n\nThe first retraining is free for each member. Later changes cost {} gold per applied level. [Plan an advancement](/termyra/playing/characters/#level-up).\n\n## Cumulative experience\n\nCheck your [class](/termyra/reference/classes/) for additional training at the same level.\n\n| Level | XP | Proficiency | Highlight |\n|---:|---:|---:|---|\n",
            g.encounter,
            g.discovery,
            ["Low", "Standard", "Hard", "Deadly", "Dire", "Mythic"]
                .into_iter()
                .zip(g.completion.iter())
                .map(|(name, xp)| format!("| {name} | {xp} |"))
                .collect::<Vec<_>>()
                .join("\n"),
            g.retraining_per_level
        );
        for threshold in g.thresholds() {
            let l = g.earned(threshold.into());
            let improvement = if l == 1 {
                "Creation".into()
            } else {
                g.opportunities(l - 1, l)
            };
            xp.push_str(&format!(
                "| {l} | {threshold} | +{} | {improvement} |\n",
                engine::resolution::proficiency(l).ok_or("invalid level")?
            ));
        }
        p.page("advancement", "Advancement", &xp)?;
        let mut comparison = String::from(
            "## Starting techniques\n\nChoose a class to see its training, equipment and specializations. Numbers in parentheses show the cost of each technique.\n\n| Class | After rest | Techniques |\n|---|---|---|\n",
        );
        for c in &d.classes {
            let id = &c.id;
            let a = b
                .classes
                .iter()
                .find(|a| a.id == *id)
                .ok_or("missing discipline")?;
            let school = g
                .schools
                .iter()
                .find(|s| s.id == *id)
                .ok_or("missing school")?;
            let build = d
                .recommend(&d.races[0].id, id, None)
                .map_err(|e| format!("{e:?}"))?;
            let (actor, grants) = d.resolve(&build).map_err(|e| format!("{e:?}"))?;
            let h =
                Hero::initialize(&actor, &grants, 1, a, &b.gear).map_err(|e| format!("{e:?}"))?;
            let resource = &a.resource;
            let cost = |n: u8| format!("{resource} × {n}");
            let class = self.reference("classes", id)?;
            let spec = |key: &str| format!("specializations/{id}/{key}");
            let ability = |s: &CombatSkill| format!("abilities/{id}/skill-{}", s.id);
            let mut t = table();
            if let Some(story) = b.campaigns.iter().find(|v| {
                v.when
                    .all
                    .contains(&engine::adventure::quest::Fact::Class(id.clone()))
            }) {
                line(
                    &mut t,
                    "Personal campaign",
                    format!("[{}](/termyra/quests/{id}/)", story.title),
                );
            }
            line(&mut t, "Rules", link("rules", "Rolls and training"));
            line(&mut t, "Primary attribute", format!("{:?}", a.attribute));
            line(&mut t, "Hit die", format!("d{}", a.hit_die as u8));
            line(&mut t, "Saves", join(a.saves.map(|v| format!("{v:?}"))));
            let points = format!("{}/{} {resource}", h.rest_points(a), h.capacity(a));
            line(&mut t, "After rest", &points);
            if let Some(gain) = a.gain {
                let event = match gain.on {
                    GainOn::MainAction {
                        free_only,
                        exclude_flee,
                    } => {
                        format!(
                            "after a {}main action{}",
                            if free_only { "free " } else { "" },
                            if exclude_flee { " except fleeing" } else { "" }
                        )
                    }
                    GainOn::Interrupt => "for each interruption".into(),
                    GainOn::Defeat {
                        required_condition,
                        applied_by_recipient,
                    } => match required_condition {
                        Some(condition) if applied_by_recipient => {
                            format!("when a foe falls under your {condition:?}")
                        }
                        Some(condition) => {
                            format!("when you defeat a foe affected by {condition:?}")
                        }
                        None => "when you defeat a foe".into(),
                    },
                };
                line(
                    &mut t,
                    "Recovery",
                    format!(
                        "{} {event}{}",
                        cost(gain.amount),
                        if gain.once_per_battle {
                            " (once per battle)"
                        } else {
                            ""
                        }
                    ),
                );
            }
            if a.reset_after_battle {
                line(&mut t, "After battle", "Remaining points expire");
            }
            line(&mut t, "Training", self.links("skills", &c.trained_skills)?);
            line(
                &mut t,
                "Choose one",
                self.links("skills", &c.skill_options)?,
            );
            line(
                &mut t,
                "Proficiencies",
                self.links("proficiencies", &c.equipment_proficiencies)?,
            );
            line(
                &mut t,
                "Recommended background",
                self.reference("backgrounds", &build.background)?,
            );
            line(
                &mut t,
                "Recommended scores",
                join(
                    ["STR", "DEX", "CON", "INT", "WIS", "CHA"]
                        .into_iter()
                        .zip(actor.attributes)
                        .map(|(name, n)| format!("{name} {n}")),
                ),
            );
            t.push_str("\n## Starting equipment\n\n| Kit | Items |\n|---|---|\n");
            for kit in d
                .packages
                .iter()
                .filter(|k| c.starting_packages.contains(&k.id))
            {
                line(
                    &mut t,
                    &kit.display_name,
                    self.links("equipment", &kit.items)?,
                );
            }
            let signature = format!("abilities/{id}/signature");
            let mut starting = vec![format!("{} ({})", link(&signature, &a.ability), a.cost)];
            let mut basic = table();
            line(&mut basic, "Class", &class);
            line(
                &mut basic,
                "Main action",
                format!("One foe · {}", cost(a.cost)),
            );
            line(
                &mut basic,
                "Damage",
                format!("{} {:?}", a.damage, a.element.ok_or("missing element")?),
            );
            if a.healing > 0 {
                line(&mut basic, "Healing", format!("Up to {} HP", a.healing))
            }
            p.indexed_entry(
                &signature,
                &a.ability,
                &c.display_name,
                basic,
                format!("1 | {} | Main · one foe", cost(a.cost)),
            )?;
            t.push_str(&format!(
                "\n## {}\n\n| Level | Technique | {resource} |\n|---:|---|---:|\n| 1 | {} | {} |\n",
                a.menu,
                link(&signature, &a.ability),
                a.cost
            ));
            let mut skills = a.skills.iter().collect::<Vec<_>>();
            skills.sort_by_key(|s| s.unlock.unwrap_or(1));
            for s in skills {
                let l = s.unlock.unwrap_or(1);
                let mut info = table();
                line(&mut info, "Class", format!("{class} · Level {l}"));
                if let Some(key) = &s.path {
                    line(&mut info, "Path", link(&spec(key), self.path_name(key)?));
                } else {
                    if l == 1 {
                        starting.push(format!("{} ({})", link(&ability(s), &s.name), s.cost));
                    }
                    t.push_str(&format!(
                        "| {l} | {} | {} |\n",
                        link(&ability(s), &s.name),
                        s.cost
                    ))
                }
                if let Some(element) = s.element {
                    line(&mut info, "Damage type", format!("{element:?}"))
                }
                if let Some(r) = g.rider(s, l) {
                    line(&mut info, "Path benefit", benefit(r));
                    if let Some(v) = g.rider(s, cap).filter(|v| *v != r) {
                        line(&mut info, "Capstone", benefit(v))
                    }
                }
                let target = action(s);
                line(&mut info, "Action", &target);
                line(&mut info, "Cost", cost(s.cost));
                line(&mut info, "Result", result(s, g.regrowth_hp));
                if !s.mastery.is_empty() {
                    info.push_str(
                        "\n## Mastery\n\n| Improvement | Base | With mastery |\n|---|---|---|\n",
                    );
                }
                for upgrade in &s.mastery {
                    use engine::combat::Improvement::*;
                    let u = s.improved(upgrade).ok_or("invalid mastery")?;
                    let compare = |skill: &CombatSkill| match upgrade {
                        Efficient => cost(skill.cost),
                        Damage(_) => format!("{} damage", skill.damage.as_deref().unwrap_or("—")),
                        Healing(_) if skill.healing == 0 => "None".into(),
                        Healing(_) => format!("Up to {} HP", skill.healing),
                        Strength(_) | Control(_) => result(skill, g.regrowth_hp),
                        Pair(_) | Focus(_) => format!(
                            "{} · {} damage",
                            action(skill),
                            skill.damage.as_deref().unwrap_or("—")
                        ),
                    };
                    let label = match upgrade {
                        Efficient => "Lower cost",
                        Damage(_) => "Damage",
                        Healing(_) => "Healing",
                        Strength(_) => "Strength",
                        Control(_) => "Change effect",
                        Pair(_) => "Split attack",
                        Focus(_) => "Focus attack",
                    };
                    info.push_str(&format!("| {label} | {} | {} |\n", compare(s), compare(&u)));
                }
                info.push_str("\n[Effects](/termyra/reference/conditions/) · [Attack rolls](/termyra/reference/rules/#attacks-and-healing)");
                p.indexed_entry(
                    &ability(s),
                    &s.name,
                    &c.display_name,
                    info,
                    format!("{l} | {} | {target}", cost(s.cost)),
                )?;
            }
            t.push_str(&format!(
                "\n## Advancement\n\nClass training at levels {} grants {} each time. [Compare XP thresholds](/termyra/reference/advancement/).\n\n| Level | Maximum {resource} |\n|---:|---:|\n",
                join(g.training_levels),
                school.feature.label()
            ));
            for &(l, _) in &a.growth {
                t.push_str(&format!(
                    "| {l} | {} |\n",
                    Discipline::capacity_at(a.capacity, &a.growth, l)
                ))
            }
            t.push_str(&format!("\n## Specializations\n\n| Path at level {first} | Specialty | Focus |\n|---|---|---|\n"));
            for path in &school.paths {
                let name = self.path_name(&path.id)?;
                let specialty = self.reference("skills", &path.skill)?;
                let summary = format!("{specialty} | {}", path.description);
                t.push_str(&format!(
                    "| {} | {summary} |\n",
                    link(&spec(&path.id), name)
                ));
                let mut details = table();
                line(&mut details, "Class", &class);
                line(
                    &mut details,
                    "Specialty",
                    format!("{specialty} at levels {first} and {fork}"),
                );
                for (l, e) in [
                    (first, path.first.label().to_string()),
                    (second, path.late.label().into()),
                    (fork, path.directions.map(|v| v.label()).join(" or ")),
                    (
                        cap,
                        match path.capstone {
                            [a, b] if a == b => format!("{} twice", a.label()),
                            [a, b] => format!("{} and {}", a.label(), b.label()),
                        },
                    ),
                ] {
                    line(&mut details, &format!("Level {l}"), e)
                }
                for s in a
                    .skills
                    .iter()
                    .filter(|s| s.path.as_ref() == Some(&path.id))
                {
                    line(
                        &mut details,
                        &format!("Level {} technique", s.unlock.unwrap_or(1)),
                        link(&ability(s), &s.name),
                    )
                }
                p.indexed_entry(
                    &spec(&path.id),
                    name,
                    &c.display_name,
                    format!("{}\n{details}", path.description),
                    summary,
                )?;
            }
            comparison.push_str(&format!("| {class} | {points} | {} |\n", join(starting)));
            p.page(
                &format!("classes/{id}"),
                &c.display_name,
                &format!(
                    "[Compare classes](/termyra/reference/classes/)\n\n{}\n{t}",
                    c.description
                ),
            )?;
        }
        p.page("classes", "Classes", &comparison)
    }
    pub fn path_name(&self, id: &str) -> Result<&str> {
        Ok(&self
            .d
            .specializations
            .iter()
            .find(|v| v.id == id)
            .ok_or("unknown path")?
            .display_name)
    }
}
