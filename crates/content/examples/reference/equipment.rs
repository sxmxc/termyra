use super::*;
use engine::{
    adventure::{Slot, Stock, forge::Effect},
    combat::{Equipment, Trigger},
};

fn slot(s: Slot) -> String {
    match s {
        Slot::Main => "Main hand".into(),
        Slot::Off => "Off hand".into(),
        Slot::Second => "Second ring".into(),
        _ => format!("{s:?}"),
    }
}
impl Catalogue<'_> {
    fn property(&self, e: &Effect, unique: bool) -> Result<String> {
        use Effect::*;
        let n = self.b.forge.modifier_strength;
        let trigger = |t: &Trigger, v| match t {
            Trigger::BreakMark => format!("Single hit consuming Mark deals +{v} damage"),
            Trigger::Brace => format!("Defend grants Ward {v}"),
            Trigger::Rescue => format!("Healing another ally grants them Ward {v}"),
            Trigger::Disrupt => format!("Class resource on a single-target interrupt +{v}"),
        };
        Ok(match e {
            Edge => format!("+{n} weapon power"),
            Spell => format!("+{n} magic"),
            Guard => format!("+{n} AC"),
            Heavy => format!("−{n} magic"),
            Frail => format!("−{n} AC"),
            Skill(id) => format!(
                "{} {}",
                if unique { "+2" } else { "+1 or +2" },
                self.reference("skills", id)?
            ),
            Hunt(id) => format!(
                "+{} weapon damage against {}",
                self.b.forge.bane_damage,
                self.reference("enemies", id)?
            ),
            On(t, v) => trigger(t, v),
            Class(id, t, v) => format!("{} · {}", self.reference("classes", id)?, trigger(t, v)),
            Path(id, t, v) => format!("{} · {}", self.path_name(id)?, trigger(t, v)),
        })
    }
    pub fn equipment(&self, p: &mut Pages) -> Result {
        let b = self.b;
        let f = &b.forge;
        for g in &b.goods {
            let mut t = table();
            let listing = b.market.listings.iter().find(|l| l.item == g.id);
            let tonic = b.tonics.iter().find(|a| a.id == g.id);
            let group = match b.gear.iter().find(|v| v.id == g.id) {
                Some(gear) => match gear.effect {
                    Equipment::Weapon { style, die } => {
                        line(
                            &mut t,
                            "Weapon",
                            format!(
                                "{style:?} · d{} {:?}",
                                die as u8,
                                gear.element.ok_or("missing weapon element")?
                            ),
                        );
                        "Weapons"
                    }
                    Equipment::Shield(n) => {
                        line(&mut t, "Shield", format!("+{n} AC"));
                        "Shields"
                    }
                    Equipment::Light(n) => armor(&mut t, "Light", n),
                    Equipment::Medium(n) => armor(&mut t, "Medium", n),
                    Equipment::Heavy(n) => armor(&mut t, "Heavy", n),
                },
                None if tonic.is_some() => "Consumables",
                None if g.slot.is_some() => "Accessories and implements",
                None if g.skill.is_some() => "Tools",
                None if listing.is_some_and(|l| l.stock == Stock::Valuable) => "Valuables",
                None => "Possessions",
            };
            line(&mut t, "Weight", g.weight);
            if let Some(s) = g.slot {
                line(
                    &mut t,
                    "Slot",
                    if g.two { "Two hands".into() } else { slot(s) },
                )
            }
            line(&mut t, "Quality", &g.quality);
            line(
                &mut t,
                "Requires",
                self.links("proficiencies", &g.requires)?,
            );
            for (label, v) in [
                ("Weapon power", g.power),
                ("Magic", g.magic),
                ("Armor class", g.defense),
            ] {
                if v != 0 {
                    line(&mut t, label, format!("{v:+}"))
                }
            }
            if let Some(k) = &g.skill {
                line(
                    &mut t,
                    if g.slot.is_some() {
                        "+1 equipped"
                    } else {
                        "+1 carried"
                    },
                    self.reference("skills", k)?,
                )
            }
            line(
                &mut t,
                &format!("+{} damage against", f.bane_damage),
                self.links("enemies", &g.bane)?,
            );
            if let Some(a) = tonic {
                if a.healing > 0 {
                    line(&mut t, "Healing", format!("Up to {} HP", a.healing));
                }
                if a.restore > 0 {
                    line(
                        &mut t,
                        "Class resource",
                        format!("Up to {} points", a.restore),
                    );
                }
                if let Some(key) = a.treats {
                    let condition = b
                        .guide
                        .conditions
                        .iter()
                        .find(|v| v.id == key)
                        .ok_or("missing condition")?;
                    line(&mut t, "Treatment", link("conditions", &condition.name));
                }
            }
            if let Some(l) = listing {
                if l.stock == Stock::Valuable {
                    line(&mut t, "Trade", "Sell to the merchant");
                } else {
                    line(
                        &mut t,
                        "Base price",
                        format!(
                            "{} gold{}",
                            l.price,
                            if l.stock == Stock::Special {
                                " · limited stock"
                            } else {
                                ""
                            }
                        ),
                    )
                }
                if let Some(v) = b.market.sale(&g.id) {
                    line(&mut t, "Base resale", format!("{v} gold"))
                }
            }
            if f.materials.iter().any(|m| m.bases.contains(&g.id)) {
                line(&mut t, "Variants", link("forge", "Materials and modifiers"))
            }
            p.entry(
                &format!("equipment/{}", g.id),
                &g.name,
                group,
                if tonic.is_some() {format!("Use a quick action to [drink in combat](/termyra/playing/recovery/#treat-a-member).\n{t}")}else{format!("{}\n{t}", g.description)},
            )?;
        }
        let mut forge = String::from(
            "Inspect a find to see all its properties. The short name shows only one modifier. [Compare items for a wearer](/termyra/playing/equipment/).\n\n## Rarity\n\nCommon items have no rolled modifiers. Uncommon, Rare, Epic and Legendary pieces carry one through four respectively. Legendary gear also carries the Keeper’s bane. Unique pieces have fixed combinations.\n\n## Materials\n\n| Material | Weight change | Added value | Bases |\n|---|---|---|---|\n",
        );
        for m in &f.materials {
            forge.push_str(&format!(
                "| {} | {:+} | {} | {} |\n",
                m.name,
                m.weight,
                m.value,
                self.links("equipment", &m.bases)?
            ))
        }
        forge.push_str("\n## Modifiers\n\nConditional effects start at Rare. A class or path requirement affects only that property. The strongest of each kind applies once per action. Skill bonuses use the highest value. Penalties add together.\n\n| Modifier | Slots or required bases | Benefit |\n|---|---|---|\n");
        for m in &f.modifiers {
            forge.push_str(&format!(
                "| {} | {} | {} |\n",
                m.name,
                if m.bases.is_empty() {
                    join(m.slots.iter().copied().map(slot))
                } else {
                    self.links("equipment", &m.bases)?
                },
                self.property(&m.effect, false)?
            ))
        }
        forge.push_str(
            "\n## Unique equipment\n\n| Name | Base | Family | Properties |\n|---|---|---|---|\n",
        );
        for r in &f.relics {
            forge.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                r.name,
                self.reference("equipment", &r.base)?,
                self.reference("families", &r.family)?,
                join(
                    r.effects
                        .iter()
                        .map(|e| self.property(e, true))
                        .collect::<Result<Vec<_>>>()?
                )
            ))
        }
        p.page("forge", "Generated equipment", &forge)?;
        let mut conditions = String::from(
            "Use `effects` in exploration or **C** in combat. Rest treats the whole roster. [Recovery and Hardcore](/termyra/playing/recovery/)\n",
        );
        for c in &b.guide.conditions {
            let remedies = self.links(
                "equipment",
                b.tonics
                    .iter()
                    .filter(|v| v.treats == Some(c.id))
                    .map(|v| &v.id),
            )?;
            conditions.push_str(&format!(
                "\n## {}\n\n{} Attack rolls {:+} until treated. {}\n",
                c.name, c.description, c.attack, remedies
            ));
        }
        let a = &b.progression;
        conditions.push_str(&format!("\n## Combat effects\n\nBurn costs {} HP after each of {} main actions. Regrowth restores {} HP at the start of each affected turn. [Protection and control](/termyra/playing/combat/#combat-effects) end with the encounter.\n\nOn Hardcore, {} untreated wounds kill a companion at settlement.",a.burn_hp,a.burn_turns,a.regrowth_hp,a.fatal_wounds));
        p.page("conditions", "Conditions and effects", &conditions)
    }
}

fn armor(body: &mut String, grade: &str, ac: impl std::fmt::Display) -> &'static str {
    line(body, "Armor", format!("{grade} · base AC {ac}"));
    "Armor"
}
