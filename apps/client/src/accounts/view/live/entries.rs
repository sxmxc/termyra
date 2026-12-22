use super::*;
use crate::accounts::selection::ATTRS;
use gameplay::battle::{effect, popup::explain, reason};
use protocol::{
    inspection::*,
    play::{Aim, Condition, Effect, Skill},
};

pub(in crate::accounts) struct Entry {
    pub cells: Vec<String>,
    pub summary: String,
    pub source: String,
    pub body: String,
    pub note: String,
}
impl Entry {
    fn new<const N: usize>(
        cells: [&str; N],
        summary: impl Into<String>,
        source: impl Into<String>,
        body: impl Into<String>,
        note: impl Into<String>,
    ) -> Self {
        Self {
            cells: cells.map(str::to_owned).into(),
            summary: summary.into(),
            source: source.into(),
            body: body.into(),
            note: note.into(),
        }
    }
}
impl Live {
    pub(in crate::accounts) fn entries(&self) -> Vec<Entry> {
        let d = &self.data;
        let mut rows = match self.tab {
            1 => attributes(d),
            2 => skills(d, self.all),
            3 => d.combat.as_ref().map(abilities).unwrap_or_default(),
            4 => equipment(d),
            5 => traits(d),
            6 => self.advancement(),
            _ => d
                .combat
                .as_ref()
                .map(|c| overview(d, c))
                .unwrap_or_default(),
        };
        if rows.is_empty() {
            rows.push(Entry::new(
                ["No records"],
                "No saved details",
                "",
                &d.name,
                "",
            ))
        }
        rows
    }
}
fn armor(d: &Report, c: &Statistics) -> Entry {
    let mut base = format!("10 base {:+} DEX", d.attributes[1].2);
    let mut body = "Unarmored. Dexterity modifies your defense.".to_owned();
    let mut shield = None;
    for item in &d.items {
        match &item.3 {
            Some(Gear::Armor(kind, n, dex)) => {
                base = format!("{n} base {dex:+} DEX");
                body = format!(
                    "{} / {kind} armor. {}",
                    item.0,
                    match kind.as_str() {
                        "Medium" => "Dexterity adds at most two.",
                        "Heavy" => "Dexterity does not apply.",
                        _ => "Full Dexterity modifier.",
                    }
                )
            }
            Some(Gear::Shield(n)) => shield = Some(format!("{n:+} {}", item.0)),
            _ => {}
        }
    }
    if let Some(s) = shield {
        base += &format!(" {s}")
    } else {
        body += " No shield equipped."
    }
    base += &adjustment(c.adjustments[0]);
    Entry::new(
        ["Armor class", &c.ac.to_string(), "Defense"],
        base,
        format!("Armor class {}", c.ac),
        body,
        "Incoming attacks compare their roll against your armor class.",
    )
}
fn adjustment(n: i16) -> String {
    if n == 0 {
        String::new()
    } else {
        format!(" / gear and training {n:+}")
    }
}
fn condition(c: &Statistics) -> String {
    c.condition
        .as_ref()
        .map_or_else(String::new, |(name, n, _)| format!(" / {name} {n:+}"))
}
fn weapon(d: &Report, c: &Statistics) -> Entry {
    let item = d
        .items
        .iter()
        .find(|i| matches!(i.3, Some(Gear::Weapon(_))));
    let name = item.map_or("Unarmed", |i| &i.0);
    let style = item
        .and_then(|i| match &i.3 {
            Some(Gear::Weapon(s)) => Some(s.as_str()),
            _ => None,
        })
        .unwrap_or("Melee");
    let stat = ATTRS[c.weapon_stat as usize];
    let a = c.actions.iter().find(|a| a.0.skill == Skill::Weapon);
    let element = a
        .and_then(|v| v.0.element)
        .map_or("Physical".into(), |e| format!("{e:?}"));
    let damage = a
        .and_then(|v| v.1.as_ref())
        .map_or(String::new(), |(dice, m, [lo, hi])| {
            format!("{dice} {m:+} damage ({lo} to {hi}).")
        });
    let choice = if style == "Finesse" {
        format!(
            "Finesse uses the higher of STR {:+} and DEX {:+}.",
            d.attributes[0].2, d.attributes[1].2
        )
    } else {
        format!("{style} uses {stat}.")
    };
    Entry::new(
        [
            &format!("{name} attack"),
            &format!("{:+}", c.attack),
            &element,
        ],
        format!("{element} / {style}"),
        format!(
            "Attack {:+} / Proficiency {:+}{}{}",
            c.attack,
            c.proficiency,
            if c.formation != 0 {
                format!(" / Rear melee {:+}", c.formation)
            } else {
                String::new()
            },
            condition(c)
        ),
        format!(
            "{damage} {stat} {:+}{}",
            d.attributes[c.weapon_stat as usize].2,
            adjustment(c.adjustments[1])
        ),
        choice,
    )
}
pub(super) use gameplay::battle::duration;
fn overview(d: &Report, c: &Statistics) -> Vec<Entry> {
    let stat = ATTRS[c.ability_stat as usize];
    let mut rows = vec![
        armor(d, c),
        Entry::new(
            ["Initiative", &format!("{:+}", c.initiative), "DEX"],
            format!(
                "d20 {:+} DEX {:+} traits",
                d.attributes[1].2,
                i32::from(c.initiative) - i32::from(d.attributes[1].2)
            ),
            "Turn order",
            "Roll at contact to determine when you act.",
            "Opening this sheet never advances initiative.",
        ),
        weapon(d, c),
        Entry::new(
            ["Class attack", &format!("{:+}", c.ability_attack), stat],
            format!(
                "{} {:+} / proficiency {:+}{}",
                stat,
                d.attributes[c.ability_stat as usize].2,
                c.proficiency,
                condition(c)
            ),
            &c.menu,
            format!(
                "Class attacks that require a hit roll{}",
                adjustment(c.adjustments[2])
            ),
            "Inspect Abilities for costs, targets and effects.",
        ),
        Entry::new(
            [
                "Proficiency",
                &format!("{:+}", c.proficiency),
                &format!("Level {}", d.level),
            ],
            format!("Level {} / {:+}", d.level, c.proficiency),
            &d.class,
            "Adds to attack rolls and trained saves. See Skills for each training bonus.",
            format!("Play release {}", c.release),
        ),
    ];
    if c.effects.is_empty() && c.health.is_none() {
        rows.push(Entry::new(
            ["Conditions", "None", ""],
            "No active conditions",
            "Combat",
            "No temporary effects on you.",
            "",
        ))
    }
    let wounds = format!(
        "Hardcore companions die at settlement with {} or more wounds.",
        c.fatal_wounds
    );
    for &(e, n) in &c.effects {
        let amount = duration(e, n);
        rows.push(Entry::new(
            [&format!("{e:?}"), &n.to_string(), "Condition"],
            amount,
            &d.name,
            explain(e),
            match e {
                Condition::Wounds => wounds.as_str(),
                Condition::Exhaustion => "Escape exhausts the active company.",
                Condition::Downed => {
                    "Three successful death saves stabilize. Three failures mean defeat."
                }
                _ => "Temporary combat effect.",
            },
        ))
    }
    rows.rotate_right(c.effects.len());
    if let Some((name, n, text)) = &c.condition {
        rows.insert(
            0,
            Entry::new(
                [name.as_str(), "Persistent", "Condition"],
                format!("Attack rolls {n:+}"),
                &d.name,
                text,
                "Until treated",
            ),
        );
    }
    rows.push(Entry::new(
        ["Passive perception", &c.passive.to_string(), "Notice"],
        "10 + Perception",
        &d.name,
        "The best conscious scout checks for traps on entry.",
        "Active check bonuses do not apply.",
    ));
    rows.push(Entry::new(
        ["Status", &format!("Lv {}", d.level), "Identity"],
        format!("{} / {}", d.name, d.pronouns.as_deref().unwrap_or("")),
        format!("{} / {} / {}", d.race, d.class, d.background),
        format!(
            "HP {}/{} / {} {}/{} / {} XP",
            c.hp,
            c.max_hp,
            gameplay::resource(&c.resource),
            c.points,
            c.capacity,
            c.xp
        ),
        format!(
            "{} / {} saved gold / {}. {}",
            c.dungeon
                .as_ref()
                .map_or_else(|| c.location.clone(), |d| format!("{d} / {}", c.location)),
            c.gold,
            crate::accounts::view::tonics(c.tonics),
            journey(c)
        ),
    ));
    rows
}
pub(super) fn journey(c: &Statistics) -> String {
    c.carried.map_or_else(
        || "".into(),
        |g| {
            format!(
                "{} / {g} g carried",
                if c.fighting { "Combat" } else { "Expedition" }
            )
        },
    )
}
const STATS: [&str; 6] = [
    "Strength",
    "Dexterity",
    "Constitution",
    "Intelligence",
    "Wisdom",
    "Charisma",
];
fn attributes(d: &Report) -> Vec<Entry> {
    d.attributes
        .iter()
        .enumerate()
        .map(|(i, Score(base, total, m, save, bonus, trained))| {
            let skills = d
                .skills
                .iter()
                .filter(|s| s.2 as usize == i)
                .map(|s| s.1.as_str())
                .collect::<Vec<_>>();
            let mut uses = skills.join(", ");
            if i == 2 {
                uses.push_str("Maximum health")
            }
            if i == 1 {
                uses.push_str(" / initiative")
            }
            if let Some(c) = &d.combat {
                if c.ability_stat as usize == i {
                    uses += &format!(" / {}", c.menu)
                }
                if c.weapon_stat as usize == i {
                    uses += " / weapon"
                }
            }
            if let Some(c) = &d.combat
                && c.effects.iter().any(|(e, _)| *e == Condition::Wounds)
            {
                uses += &format!(
                    " / Wounds {:+} to saves",
                    i32::from(*save)
                        - i32::from(*m)
                        - if *trained {
                            i32::from(c.proficiency)
                        } else {
                            0
                        }
                );
            }
            let save = format!("{save:+}");
            Entry::new(
                [STATS[i], &total.to_string(), &format!("{m:+}"), &save],
                format!(
                    "{base} base +{bonus} chosen {:+} advancement",
                    i16::from(*total) - i16::from(*base) - i16::from(*bonus)
                ),
                format!(
                    "Score {total} / Save {save} / {}",
                    if *trained { "Trained" } else { "Untrained" }
                ),
                uses,
                if *trained {
                    format!(
                        "{} save training adds {:+}.",
                        d.class,
                        d.combat.as_ref().map_or(0, |c| c.proficiency)
                    )
                } else {
                    "No save training bonus.".into()
                },
            )
        })
        .collect()
}
fn skills(d: &Report, all: bool) -> Vec<Entry> {
    d.skills
        .iter()
        .enumerate()
        .filter(|(_, s)| all || s.5.is_some())
        .map(
            |(n, Training(key, name, index, bonus, total, source, chosen, rank))| {
                let (_, path, gear) = d
                    .boosts
                    .iter()
                    .find(|s| usize::from(s.0) == n)
                    .copied()
                    .unwrap_or_default();
                let training = i32::from(*bonus) - i32::from(path) - i32::from(gear);
                let penalty = i32::from(*total)
                    - i32::from(*bonus)
                    - i32::from(d.attributes[*index as usize].2);
                let mut parts = format!(
                    "{} {:+} training +{training}",
                    ATTRS[*index as usize], d.attributes[*index as usize].2
                );
                if path > 0 {
                    parts.push_str(&format!(" path +{path}"))
                }
                if gear > 0 {
                    parts.push_str(&format!(" gear +{gear}"))
                }
                if penalty != 0 {
                    parts.push_str(&format!(" fatigue {penalty:+}"))
                }
                let i = *index as usize;
                let grant = source.as_deref().unwrap_or("Untrained");
                use protocol::inspection::TrainingRank as R;
                let label = match rank {
                    R::Master => "Master",
                    R::Expert => "Expert",
                    R::Trained if *chosen => "Trained · chosen",
                    R::Trained => "Trained",
                    R::Untrained => "Untrained",
                };
                let origin = match grant {
                    "Class" => &d.class,
                    "Race" => &d.race,
                    "Background" => &d.background,
                    _ => "",
                };
                let usage = match key.as_str() {
                    "investigation" => {
                        "Investigate objects. Examine an object first to improve your chances."
                    }
                    "perception" => "Notice hazards and search for hidden details.",
                    "athletics" => "Force obstacles or move heavy objects.",
                    "sleight_of_hand" => "Pick locks or disarm traps.",
                    "religion" => "Recognize rites and customs.",
                    "engineering" => "Understand how mechanisms work.",
                    "history" => "Recognize historical details.",
                    "nature" => "Identify natural hazards.",
                    "arcana" => "Understand magical effects.",
                    "medicine" => "Tend injuries.",
                    "survival" => "Work in hazardous terrain.",
                    "performance" => "Use rhythm and song.",
                    "acrobatics" => "Balance and cross gaps.",
                    "stealth" => "Avoid drawing attention.",
                    "insight" => "Read motives.",
                    "animal_handling" => "Calm animals.",
                    "persuasion" => "Win cooperation.",
                    "deception" => "Bluff or disguise.",
                    "intimidation" => "Apply pressure.",
                    _ => "Relevant training helps with field checks.",
                };
                Entry::new(
                    [name, ATTRS[i], &format!("{total:+}"), label],
                    format!("{parts} = {total:+}"),
                    format!(
                        "{origin} {grant} {}",
                        d.combat
                            .as_ref()
                            .and_then(|c| c.situational.iter().find(|(i, _)| usize::from(*i) == n))
                            .map_or_else(String::new, |(_, v)| format!(
                                " / active checks {v:+} origin & traits"
                            ))
                    ),
                    usage,
                    STATS[i],
                )
            },
        )
        .collect()
}
fn recovery(c: &Statistics) -> String {
    if c.recovery > 0 {
        return format!(
            "Recover {} {} after {}.",
            c.recovery,
            c.resource,
            if matches!(c.resource.as_str(), "Rage" | "Conviction") {
                "a free main attack or Defend"
            } else {
                "a main action"
            }
        );
    }
    match c.resource.as_str() {
        "Inspiration" => "Recover 1 Inspiration per enemy channel you interrupt on hit.",
        "PactCharges" if c.reclaimed => "Cursed kill recovery already used this battle.",
        "PactCharges" => "Your curse restores one missing charge on a direct kill once per battle. Allies can land the blow.",
        _ => "Rest in town to refill your resource.",
    }
    .into()
}
fn abilities(c: &Statistics) -> Vec<Entry> {
    let mut rows = vec![];
    for Technique(a, damage) in &c.actions {
        if !matches!(a.skill, Skill::Ability(_)) {
            continue;
        }
        let target = match a.aim {
            Aim::One => "One enemy",
            Aim::Pair => "Two foes",
            Aim::All => "All foes",
            Aim::SelfOnly => "Self",
        };
        let cost = if a.cost == 0 {
            "Free".into()
        } else {
            format!(
                "{} {}",
                a.cost,
                if c.resource == "PactCharges" {
                    "Pact"
                } else {
                    "pts"
                }
            )
        };
        let turn = if a.quick { "Quick" } else { "Main" };
        let state = if !c.fighting && a.reason.is_none() {
            "Affordable"
        } else {
            reason(a)
        };
        let kind = a.element.map_or_else(
            || {
                if a.effect == Effect::None {
                    "Healing".to_owned()
                } else {
                    format!("{:?}", a.effect)
                }
            },
            |e| format!("{e:?}"),
        );
        let mut body = String::new();
        if let Some((dice, m, [lo, hi])) = damage {
            body = format!(
                "{dice} {m:+} damage ({lo} to {hi}). {} attack {:+}. ",
                ATTRS[c.ability_stat as usize], c.ability_attack
            )
        }
        if a.heal > 0 {
            body += &format!("Heal up to {} HP. ", a.heal)
        }
        if matches!(
            a.effect,
            Effect::Root | Effect::Entangle | Effect::Expose | Effect::Weaken
        ) {
            body += "On hit. "
        }
        let detail = effect(a.effect, a.strength, a.regrowth_hp);
        body += match a.effect {
            Effect::Curse => {
                "Curse one foe for 2 of its turns. Hits deal +1. Moving the curse removes the previous one. Soul Leech heals 5 on a cursed hit."
            }
            Effect::Leech => "Heal 3 HP on hit, or 5 against a cursed foe.",
            Effect::Interrupt => "On hit, interrupt a channeled intent.",
            Effect::Mark => "The next hit deals +2.",

            Effect::Veil => "Hinder the next incoming attack.",

            _ => &detail,
        };
        rows.push(Entry::new(
            [&a.name, &cost, turn, state],
            format!("{kind} / {target} / {cost}"),
            format!(
                "{turn} action / {state} / {} {}/{}",
                gameplay::resource(&c.resource),
                c.points,
                c.capacity
            ),
            body,
            a.rider.map_or_else(
                || format!("Combat only. {}", recovery(c)),
                gameplay::battle::rider,
            ),
        ));
    }
    rows
}
fn equipment(d: &Report) -> Vec<Entry> {
    d.items
        .iter()
        .map(|item| {
            let (kind, state) = match item.3 {
                Some(Gear::Weapon(_)) => ("Weapon", "Equipped"),
                Some(Gear::Armor(..)) => ("Armor", "Equipped"),
                Some(Gear::Shield(_)) => ("Shield", "Equipped"),
                Some(Gear::Key) => ("Key", "Carried"),
                Some(Gear::Tonic(..)) => ("Tonic", "Packed"),
                Some(Gear::Accessory) => ("Accessory", "Equipped"),
                None => ("Possession", "Carried"),
            };
            let mut entry = match (&item.3, &d.combat) {
                (Some(Gear::Weapon(_)), Some(c)) => weapon(d, c),
                (Some(Gear::Armor(..) | Gear::Shield(_)), Some(c)) => armor(d, c),
                (Some(Gear::Key), _) => Entry::new(
                    [""],
                    "Expedition key",
                    "Carried",
                    "Use with a matching lock.",
                    "",
                ),
                (Some(Gear::Tonic(n, count)), _) => Entry::new(
                    [""],
                    "Consumable",
                    "Packed",
                    format!("{count} packed. {n}"),
                    "Select a recipient in Inventory.",
                ),
                _ => Entry::new(
                    [""],
                    kind,
                    state,
                    "Owned. Inspect in inventory for properties.",
                    "",
                ),
            };
            entry.cells = vec![item.0.clone(), kind.into(), state.into()];
            entry.note += &format!(" From {}.", item.1);
            if !item.2.is_empty() {
                entry.note += &format!(" Requires {}.", item.2.join(", "))
            }
            entry
        })
        .collect()
}
fn traits(d: &Report) -> Vec<Entry> {
    let mut entries = vec![];
    if let Some(k) = &d.knowledge {
        entries.push(Entry::new(
            [k, "Knowledge", "Known"],
            &d.background,
            "Starting knowledge",
            "See field training for applicable checks.",
            "",
        ))
    }
    for (name, origin) in &d.pending {
        entries.push(Entry::new(
            [name, origin, "Field"],
            origin,
            "Origin specialty",
            "Applies to active checks as lead. Luck rerolls only field checks.",
            "Origin +2 applies once. Matching field training can uncover proof in conversation.",
        ))
    }
    for (name, benefit, drawback) in &d.traits {
        entries.push(Entry::new(
            [name, "Chosen", "Field"],
            "Chosen trait",
            "Trade-off",
            format!("Benefit {benefit}"),
            format!("Drawback {drawback}"),
        ))
    }
    if let Some(c) = &d.combat {
        entries.push(Entry::new(
            [&c.menu, &d.class, "Active"],
            format!("{} / {}", d.class, gameplay::resource(&c.resource)),
            "Class training",
            "Grants the actions listed in Abilities.",
            recovery(c),
        ));
        entries.push(Entry::new(
            ["Recovery", &d.class, "Conditional"],
            gameplay::resource(&c.resource),
            "Class resource",
            recovery(c),
            "",
        ))
    }
    entries
}

impl Live {
    fn advancement(&self) -> Vec<Entry> {
        let Some(party) = &self.party else {
            return vec![];
        };
        let Some(g) = party.growth() else {
            return vec![];
        };
        let xp = self.data.combat.as_ref().map_or(0, |c| c.xp);
        let progress = format!(
            "{} · {xp} / {} XP",
            self.data.name,
            g.next.map_or("cap".into(), |n| n.to_string())
        );
        let Some(a) = &self.data.advancement else {
            return vec![Entry::new(
                [
                    g.path.as_deref().unwrap_or(&self.data.class),
                    &g.level.to_string(),
                    "—",
                ],
                progress,
                "",
                if party.ui.field {
                    "Advance at the Tin Bell."
                } else if g.next.is_none() {
                    "Level cap reached."
                } else {
                    "No earned development to review."
                },
                "",
            )];
        };
        a.steps
            .iter()
            .map(|s| {
                let index = usize::from(a.plan.picks[usize::from(s.level - 2)]);
                let label = s
                    .options
                    .get(index)
                    .or_else(|| s.gains.first())
                    .map_or("Training", String::as_str);
                let mut detail = format!("Max HP {} → {}", s.hp[0], s.hp[1]);
                if s.proficiency[0] != s.proficiency[1] {
                    detail.push_str(&format!(
                        " · Proficiency +{} → +{}",
                        s.proficiency[0], s.proficiency[1]
                    ))
                }
                if s.capacity[0] != s.capacity[1] {
                    detail.push_str(&format!(
                        " · Capacity {} → {}",
                        s.capacity[0], s.capacity[1]
                    ))
                }
                for gain in &s.gains {
                    detail.push_str(&format!(" · {gain}"))
                }
                let mut note = if s.options.is_empty() {
                    String::new()
                } else {
                    format!(
                        "{} / {} · {}{}",
                        index + 1,
                        s.options.len(),
                        if index == 0 { "Default · " } else { "" },
                        label
                    )
                };
                for (j, technique) in s.techniques.iter().enumerate() {
                    let target = if s.options.is_empty() {
                        &mut detail
                    } else {
                        &mut note
                    };
                    let title = if s.mastery {
                        if j == 0 {
                            "Current".into()
                        } else {
                            "After mastery".into()
                        }
                    } else {
                        format!("Lv {} {}", technique.level, technique.name)
                    };
                    target.push_str(&format!(" · {title} · {}", technique_details(technique)));
                }
                Entry::new(
                    [label, &s.level.to_string(), &s.hp[1].to_string()],
                    &progress,
                    format!("Level {} → {}", s.level - 1, s.level),
                    detail,
                    note,
                )
            })
            .collect()
    }
}

fn technique_details(t: &protocol::company::TechniquePreview) -> String {
    let target = match t.aim {
        Aim::One => "one foe",
        Aim::Pair => "two living foes required",
        Aim::All => "all foes",
        Aim::SelfOnly
            if matches!(
                t.effect,
                Effect::Ward | Effect::Sanctuary | Effect::Regrowth | Effect::Cleanse
            ) =>
        {
            "self or ally"
        }
        Aim::SelfOnly => "self",
    };
    let mut text = format!(
        "{} {} · {} · {target}",
        t.cost,
        t.resource,
        if t.quick { "quick" } else { "main" }
    );
    if let Some((dice, kind)) = &t.damage {
        text.push_str(&format!(
            " · {dice} {:+} {kind:?} before target effects",
            t.damage_modifier
        ))
    }
    if t.healing > 0 {
        text.push_str(&format!(" · heal {} HP", t.healing))
    }
    if t.effect != Effect::None {
        text.push_str(&format!(
            " · {:?} — {}",
            t.effect,
            effect(t.effect, t.strength, t.regrowth_hp)
        ))
    }
    if let Some(r) = t.rider {
        text.push_str(&format!(" · {}", gameplay::battle::rider(r)))
    }
    text
}
