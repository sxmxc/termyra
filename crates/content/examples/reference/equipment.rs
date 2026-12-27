use super::*;
use game_rules::{
    adventure::{Slot, Stock, Timing, forge::Effect},
    combat::{Equipment, Trigger},
};

fn route(category: &str, name: &str) -> String {
    format!("{category}/{}", name.to_lowercase().replace(' ', "-"))
}
pub(super) fn relic_link(r: &game_rules::adventure::Relic) -> String {
    link(&route("unique", &r.name), &r.name)
}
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
            let usage = g.usage.as_ref();
            let mut properties = Vec::new();
            let group = match b.gear.iter().find(|v| v.id == g.id) {
                Some(gear) => match gear.effect {
                    Equipment::Weapon { style, die } => {
                        let weapon = format!(
                            "{style:?} · d{} {:?}",
                            die as u8,
                            gear.element.ok_or("missing weapon element")?
                        );
                        line(&mut t, "Weapon", &weapon);
                        properties.push(weapon);
                        "Weapons"
                    }
                    Equipment::Shield(n) => {
                        let shield = format!("+{n} AC");
                        line(&mut t, "Shield", &shield);
                        properties.push(shield);
                        "Shields"
                    }
                    Equipment::Light(n) => armor(&mut t, &mut properties, "Light", n),
                    Equipment::Medium(n) => armor(&mut t, &mut properties, "Medium", n),
                    Equipment::Heavy(n) => armor(&mut t, &mut properties, "Heavy", n),
                },
                None if usage.is_some() => "Consumables",
                None if b.adventures.iter().any(|a| {
                    a.rooms
                        .iter()
                        .any(|r| r.unique.is_some() && r.item.as_ref() == Some(&g.id))
                }) =>
                {
                    "Quest items"
                }
                None if g.slot.is_some() => "Accessories and implements",
                None if g.skill.is_some() => "Tools",
                None if listing.is_some_and(|l| l.stock == Stock::Valuable) => "Valuables",
                None => "Possessions",
            };
            line(&mut t, "Category", group);
            let mut sources = String::new();
            for kit in self.d.packages.iter().filter(|k| k.items.contains(&g.id)) {
                line(
                    &mut sources,
                    &format!("Starting kit · {}", kit.display_name),
                    self.links(
                        "classes",
                        self.d
                            .classes
                            .iter()
                            .filter(|c| c.starting_packages.contains(&kit.id))
                            .map(|c| &c.id),
                    )?,
                );
            }
            let backgrounds = self.links(
                "backgrounds",
                self.d
                    .backgrounds
                    .iter()
                    .filter(|a| a.starting_possessions.contains(&g.id))
                    .map(|a| &a.id),
            )?;
            line(&mut sources, "Background", &backgrounds);
            if b.treasures.iter().any(|table| {
                game_rules::adventure::Forge::consignment_bases(b, table)
                    .any(|base| base.id == g.id)
            }) {
                line(
                    &mut sources,
                    "[Orla’s rotating stock](/termyra/playing/equipment/#merchant-and-storage)",
                    "Possible forged piece after completion",
                );
            }
            line(
                &mut sources,
                "Possible loot",
                self.links(
                    "families",
                    b.treasures
                        .iter()
                        .filter(|a| {
                            [&a.common, &a.uncommon, &a.rare, &a.advanced, &a.stock]
                                .iter()
                                .any(|pool| pool.contains(&g.id))
                        })
                        .map(|a| &a.id),
                )?,
            );
            line(
                &mut sources,
                "Same slot and training",
                self.links(
                    "equipment",
                    b.goods
                        .iter()
                        .filter(|other| {
                            other.id != g.id
                                && g.slot.is_some()
                                && g.slot == other.slot
                                && !g.requires.is_empty()
                                && g.requires == other.requires
                        })
                        .map(|a| &a.id),
                )?,
            );
            line(
                &mut sources,
                "Unique form",
                join(f.relics.iter().filter(|r| r.base == g.id).map(relic_link)),
            );
            line(&mut t, "Weight", g.weight);
            if let Some(s) = g.slot {
                line(
                    &mut t,
                    "Slot",
                    if g.two { "Two hands".into() } else { slot(s) },
                )
            }
            line(&mut t, "Quality", &g.quality);
            let requires = self.links("proficiencies", &g.requires)?;
            line(&mut t, "Requires", &requires);
            if !requires.is_empty() {
                properties.push(format!("Requires {requires}"));
            }
            for (label, v) in [
                ("Weapon power", g.power),
                ("Magic", g.magic),
                ("Armor class", g.defense),
            ] {
                if v != 0 {
                    line(&mut t, label, format!("{v:+}"));
                    properties.push(format!("{label} {v:+}"));
                }
            }
            if let Some(k) = &g.skill {
                let skill = self.reference("skills", k)?;
                properties.push(format!("+1 {skill}"));
                line(
                    &mut t,
                    if g.slot.is_some() {
                        "+1 equipped"
                    } else {
                        "+1 carried"
                    },
                    skill,
                )
            }
            line(
                &mut t,
                &format!("+{} damage against", f.bane_damage),
                self.links("enemies", &g.bane)?,
            );
            if let Some(a) = usage {
                line(
                    &mut t,
                    "In combat",
                    match a.combat {
                        Some(Timing::Quick) => "Quick action",
                        Some(Timing::Main) => "Main action",
                        None => "Unavailable",
                    },
                );
                if a.healing > 0 {
                    properties.push(format!("Up to {} HP", a.healing));
                    line(&mut t, "Healing", format!("Up to {} HP", a.healing));
                }
                if a.restore > 0 {
                    properties.push(format!("Up to {} class points", a.restore));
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
                    properties.push(format!("Treats {}", condition.name));
                    line(&mut t, "Treatment", link("conditions", &condition.name));
                }
            }
            let resale = b.market.sale(&g.id);
            if let Some(l) = listing {
                if l.stock == Stock::Valuable {
                    line(&mut t, "Trade", "Sell to the merchant");
                } else {
                    line(
                        &mut t,
                        "[Orla Reed](/termyra/characters/orla/) · base price",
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
                if let Some(v) = resale {
                    line(&mut t, "Base resale", format!("{v} gold"))
                }
            }
            if f.materials.iter().any(|m| m.bases.contains(&g.id)) {
                line(
                    &mut t,
                    "Materials",
                    join(
                        f.materials
                            .iter()
                            .filter(|m| m.bases.contains(&g.id))
                            .map(|m| link(&route("materials", &m.name), &m.name)),
                    ),
                )
            }
            let introduction = if usage.is_some() {
                "Outside combat, [give a dose](/termyra/playing/recovery/#treat-a-member) to a conscious deployed member. In battle the acting member can use items marked for combat. At least one benefit must apply. Check the preview for the actual gain."
            } else {
                &g.description
            };
            if !sources.is_empty() {
                t.push_str(
                    "\n## Sources and related gear\n\n| Source or link | Details |\n|---|---|\n",
                );
                t.push_str(&sources);
            }
            if properties.is_empty() && !backgrounds.is_empty() {
                properties.push(format!("From {backgrounds}"));
            }
            if properties.is_empty() {
                properties.push(g.slot.map(slot).unwrap_or_else(|| g.description.clone()));
            }
            p.indexed_entry(
                &format!("equipment/{}", g.id),
                &g.name,
                group,
                format!("{introduction}\n{t}"),
                format!(
                    "{} | {} | {}",
                    join(properties),
                    g.weight,
                    resale.map_or_else(|| "—".into(), |v| v.to_string())
                ),
            )?;
        }
        let mut forge = String::from(
            "Inspect a find to see all its properties. The short name shows only one modifier. [Compare items for a wearer](/termyra/playing/equipment/).\n\n## Rarity\n\nCommon items have no rolled modifiers. Uncommon, Rare, Epic and Legendary pieces carry one through four respectively. Unique pieces have fixed combinations.\n\n## Materials\n\n| Material | Weight change | Added value | Bases |\n|---|---:|---:|---|\n",
        );
        for m in &f.materials {
            let path = route("materials", &m.name);
            let mut details = table();
            line(&mut details, "Weight change", format!("{:+}", m.weight));
            line(&mut details, "Added value", m.value);
            line(
                &mut details,
                "Compatible bases",
                self.links("equipment", &m.bases)?,
            );
            p.entry(&path,&m.name,"",format!("The finished piece weighs at least one unit. Compare [materials and modifiers](/termyra/reference/forge/).\n{details}"))?;
            forge.push_str(&format!(
                "| {} | {:+} | {} | {} |\n",
                link(&path, &m.name),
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
            let mut details = table();
            line(
                &mut details,
                "Family",
                self.reference("families", &r.family)?,
            );
            line(
                &mut details,
                "Base equipment",
                self.reference("equipment", &r.base)?,
            );
            let base = b.good(&r.base).map_err(|_| "missing relic base")?;
            if let Some(position) = base.slot {
                line(
                    &mut details,
                    "Slot",
                    if base.two {
                        "Two hands".into()
                    } else {
                        slot(position)
                    },
                );
            }
            line(
                &mut details,
                "Requires",
                self.links("proficiencies", &base.requires)?,
            );
            for effect in &r.effects {
                line(&mut details, "Property", self.property(effect, true)?);
            }
            let title = format!("{} (unique)", r.name);
            p.entry(&route("unique",&r.name),&title,"",format!("Look for this form among rare finds and quest rewards. Its material can still change weight and resale value. [Compare unique finds](/termyra/reference/forge/#unique-equipment).\n{details}"))?;
            forge.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                relic_link(r),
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
        p.page("forge", "Materials and modifiers", &forge)?;
        let mut conditions = String::from(
            "Use `effects` in exploration or <kbd>C</kbd> in combat. Rest treats the whole roster. [Recovery and Hardcore](/termyra/playing/recovery/)\n",
        );
        for c in &b.guide.conditions {
            let remedies = self.links(
                "equipment",
                b.goods
                    .iter()
                    .filter(|v| v.usage.as_ref().is_some_and(|u| u.treats == Some(c.id)))
                    .map(|v| &v.id),
            )?;
            conditions.push_str(&format!(
                "\n## {}\n\n{}\n\n| Attack until treated | Remedy |\n|---:|---|\n| {:+} | {} |\n",
                c.name, c.description, c.attack, remedies
            ));
        }
        let a = &b.progression;
        conditions.push_str(&format!("\n## Combat effects\n\n| Effect | Timing |\n|---|---|\n| Burn | Lose {} HP after each of {} main actions. |\n| Regrowth | Restore {} HP at the start of each affected turn. |\n\n[Protection and control](/termyra/playing/combat/#combat-effects) end with the encounter.\n\n:::caution[Hardcore]\n{} untreated wounds kill a companion at settlement.\n:::",a.burn_hp,a.burn_turns,a.regrowth_hp,a.fatal_wounds));
        p.page("conditions", "Conditions and effects", &conditions)
    }
}

fn armor(
    body: &mut String,
    properties: &mut Vec<String>,
    grade: &str,
    ac: impl std::fmt::Display,
) -> &'static str {
    let armor = format!("{grade} · base AC {ac}");
    line(body, "Armor", &armor);
    properties.push(armor);
    "Armor"
}
