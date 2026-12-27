//! Draft indices are resolved only against this process's pinned release.
use Category::*;
use game_rules::{
    ATTRIBUTES,
    content::Definitions,
    creation::{Build, Invalid},
};
use protocol::{
    creation::*,
    roster::{CharacterError as Fault, CharacterReply as Reply},
};
type Result<T> = std::result::Result<T, Fault>;

pub(super) fn invalid(e: Invalid) -> Fault {
    match e {
        Invalid::Name(_) => Fault::InvalidName,
        Invalid::Pronouns => Fault::InvalidPronouns,
        Invalid::Allocation(_) => Fault::OverBudget,
        Invalid::Skills => Fault::InvalidSkill,
        Invalid::Conflict | Invalid::Traits => Fault::Conflict,
        _ => Fault::Invalid,
    }
}
macro_rules! label {
    ($items:expr,$id:expr) => {
        $items
            .iter()
            .find(|x| x.id == $id)
            .ok_or(Fault::Unavailable)?
            .display_name
            .clone()
    };
}
fn context(
    d: &Definitions,
    b: Option<&Build>,
    c: Category,
    i: usize,
    slot: u16,
    book: Option<&game_rules::adventure::Book>,
) -> Result<Option<Context>> {
    let skills = |ids: &[String]| -> Result<Vec<String>> {
        ids.iter().map(|id| Ok(label!(d.skills, *id))).collect()
    };
    Ok(Some(match c {
        Race => {
            let r = &d.races[i];
            Context::Race {
                lore: r.lore.clone(),
                training: skills(&r.trained_skills)?,
                extra: r.additional_trained_skill_choices,
            }
        }
        Class => {
            let c = &d.classes[i];
            let book = book.ok_or(Fault::Unavailable)?;
            let discipline = book
                .classes
                .iter()
                .find(|class| class.id == c.id)
                .ok_or(Fault::Unavailable)?;
            let signature = discipline.skills.first().ok_or(Fault::Unavailable)?;
            Context::Class {
                class_id: c.id.clone(),
                ability: Some(protocol::creation::StartingAbility {
                    name: signature.name.clone(),
                    resource: discipline.resource.clone(),
                    cost: signature.cost,
                    damage: signature.damage.clone().ok_or(Fault::Unavailable)?,
                    healing: signature.healing,
                }),
                training: skills(&c.trained_skills)?,
                options: skills(&c.skill_options)?,
                proficiencies: c
                    .equipment_proficiencies
                    .iter()
                    .map(|id| Ok(label!(d.proficiencies, *id)))
                    .collect::<Result<_>>()?,
                packages: c
                    .starting_packages
                    .iter()
                    .map(|id| Ok(label!(d.packages, *id)))
                    .collect::<Result<_>>()?,
                recommended: c
                    .recommended_attributes
                    .allocation()
                    .starting()
                    .map_err(|_| Fault::Unavailable)?,
                specialization_level: book.progression.path_levels[0],
            }
        }
        Background => {
            let bg = &d.backgrounds[i];
            Context::Background {
                training: skills(&bg.trained_skills)?,
                possessions: bg
                    .starting_possessions
                    .iter()
                    .map(|id| Ok(label!(d.items, *id)))
                    .collect::<Result<_>>()?,
            }
        }
        Trait => Context::Trait {
            conflicts: d
                .traits
                .iter()
                .filter(|other| {
                    d.traits[i].conflicts.contains(&other.id)
                        || other.conflicts.contains(&d.traits[i].id)
                })
                .map(|other| other.display_name.clone())
                .collect(),
        },
        Skill | Purchase => {
            let next = edit(
                d,
                b.ok_or(Fault::Invalid)?,
                c,
                i.try_into().map_err(|_| Fault::Invalid)?,
                slot,
            )?;
            let valid = d.resolve(&next).is_ok();
            if c == Skill {
                Context::Skill { eligible: valid }
            } else {
                Context::Purchase { affordable: valid }
            }
        }
        _ => return Ok(None),
    }))
}
pub(super) fn options(
    d: &Definitions,
    build: Option<&Build>,
    category: Category,
    offset: u16,
    request: u32,
    slot: Option<u16>,
    book: Option<&game_rules::adventure::Book>,
) -> Result<Reply> {
    let mut choices = vec![];
    for i in usize::from(offset).. {
        let (name, description, effects) = match category {
            Race => {
                let Some(r) = d.races.get(i) else { break };
                (
                    r.display_name.clone(),
                    r.description.clone(),
                    r.pending_capabilities.clone(),
                )
            }
            Class => {
                let Some(c) = d.classes.get(i) else { break };
                let mut specs = vec![];
                for id in &c.specializations {
                    specs.push(label!(d.specializations, *id))
                }
                (c.display_name.clone(), c.description.clone(), specs)
            }
            Background => {
                let Some(b) = d.backgrounds.get(i) else { break };
                (
                    b.display_name.clone(),
                    b.lore.clone(),
                    vec![b.pending_capability.clone(), b.starting_knowledge.clone()],
                )
            }
            Trait => {
                let Some(t) = d.traits.get(i) else { break };
                (
                    t.display_name.clone(),
                    t.pending_benefit.clone(),
                    vec![t.pending_drawback.clone()],
                )
            }
            Package => {
                let b = build.ok_or(Fault::Invalid)?;
                let class = d
                    .classes
                    .iter()
                    .find(|c| c.id == b.class)
                    .ok_or(Fault::Invalid)?;
                let Some(id) = class.starting_packages.get(i) else {
                    break;
                };
                let p = d
                    .packages
                    .iter()
                    .find(|p| p.id == *id)
                    .ok_or(Fault::Invalid)?;
                let mut items = vec![];
                for id in &p.items {
                    items.push(label!(d.items, *id))
                }
                (p.display_name.clone(), class.display_name.clone(), items)
            }
            Skill => {
                let Some(skill) = d.skills.get(i) else { break };
                (
                    skill.display_name.clone(),
                    format!("{:?}", skill.attribute),
                    vec![],
                )
            }
            Purchase => {
                let Some(cost) = game_rules::PURCHASE_COSTS.get(i).copied() else {
                    break;
                };
                ((i + 8).to_string(), cost.to_string(), vec![])
            }
            PlusOne | PlusTwo => {
                let Some(a) = ATTRIBUTES.get(i) else { break };
                (
                    format!("{a:?}"),
                    if category == PlusOne { "+1" } else { "+2" }.into(),
                    vec![],
                )
            }
        };
        let choice = Choice {
            context: match slot {
                Some(s) => context(d, build, category, i, s, book)?,
                None => None,
            },
            index: u16::try_from(i).map_err(|_| Fault::Invalid)?,
            name,
            description,
            effects,
        };
        if !choice.valid() {
            return Err(Fault::Unavailable);
        }
        if choices.len() == 8 {
            return Ok(Reply::Options {
                request,
                choices,
                more: true,
            });
        }
        choices.push(choice);
    }
    Ok(Reply::Options {
        request,
        choices,
        more: false,
    })
}
pub(super) fn edit(
    d: &Definitions,
    b: &Build,
    category: Category,
    index: u16,
    slot: u16,
) -> Result<Build> {
    let mut next = b.clone();
    let i = usize::from(index);
    let slot = usize::from(slot);
    match category {
        Race | Class => return Err(Fault::Invalid),
        Background => {
            let id = &d.backgrounds.get(i).ok_or(Fault::Invalid)?.id;
            return d.revise(b, &b.race, &b.class, id).map_err(invalid);
        }
        Package => {
            let class = d
                .classes
                .iter()
                .find(|c| c.id == b.class)
                .ok_or(Fault::Invalid)?;
            next.package = class
                .starting_packages
                .get(i)
                .ok_or(Fault::Invalid)?
                .clone()
        }
        Trait => {
            let id = &d.traits.get(i).ok_or(Fault::Invalid)?.id;
            if next.traits.contains(id) {
                next.traits.retain(|t| t != id)
            } else {
                next.traits.push(id.clone())
            }
        }
        Skill => {
            let id = &d.skills.get(i).ok_or(Fault::Invalid)?.id;
            if slot >= next.skills.len() {
                return Err(Fault::Invalid);
            }
            if let Some(other) = next.skills.iter().position(|s| s == id) {
                next.skills.swap(slot, other)
            } else {
                next.skills[slot] = id.clone()
            }
        }
        Purchase => {
            if index > 7 {
                return Err(Fault::Invalid);
            }
            *next
                .allocation
                .purchased
                .get_mut(slot)
                .ok_or(Fault::Invalid)? = 8 + index as u8
        }
        PlusOne | PlusTwo => {
            let a = *ATTRIBUTES.get(i).ok_or(Fault::Invalid)?;
            let allocation = &mut next.allocation;
            let (chosen, other) = if category == PlusOne {
                (&mut allocation.plus_one, &mut allocation.plus_two)
            } else {
                (&mut allocation.plus_two, &mut allocation.plus_one)
            };
            if *other == a {
                *other = *chosen
            }
            *chosen = a
        }
    }
    Ok(next)
}
pub(super) fn preview(d: &Definitions, b: &Build) -> Result<Preview> {
    let (actor, grants) = d.resolve(b).map_err(invalid)?;
    profile(d, b, &actor, &grants, &[])
}
pub(super) fn profile(
    d: &Definitions,
    b: &Build,
    actor: &game_rules::creation::Actor,
    grants: &[game_rules::creation::Grant],
    inventory: &[String],
) -> Result<Preview> {
    use game_rules::creation::Source;
    if b.allocation.starting().map_err(|_| Fault::Unavailable)? != actor.attributes {
        return Err(Fault::Unavailable);
    }
    let mut training = vec![];
    let mut equipment = vec![];
    let mut possessions = vec![];
    for t in &actor.training {
        let skill = d
            .skills
            .iter()
            .find(|s| s.id == t.skill)
            .ok_or(Fault::Unavailable)?;
        training.push(Lesson {
            skill: skill.display_name.clone(),
            attribute: format!("{:?}", skill.attribute),
            chosen: t.selected,
            source: match t.source {
                Source::Class => Origin::Class,
                Source::Background => Origin::Background,
                Source::Race => Origin::Race,
            },
        });
    }
    for g in grants {
        let item = label!(d.items, g.item);
        if g.source == Source::Class {
            equipment.push(item)
        } else {
            possessions.push(item)
        }
    }
    let mut tradeoffs = vec![];
    for id in &b.traits {
        let t = d
            .traits
            .iter()
            .find(|t| t.id == *id)
            .ok_or(Fault::Unavailable)?;
        tradeoffs.push(Tradeoff {
            name: t.display_name.clone(),
            benefit: t.pending_benefit.clone(),
            drawback: t.pending_drawback.clone(),
        })
    }
    let details = Breakdown {
        training,
        equipment,
        possessions,
        tradeoffs,
        knowledge: d
            .backgrounds
            .iter()
            .find(|x| x.id == b.background)
            .ok_or(Fault::Unavailable)?
            .starting_knowledge
            .clone(),
        inventory: inventory
            .iter()
            .map(|id| Ok(label!(d.items, *id)))
            .collect::<Result<_>>()?,
    };
    let mut skills = vec![];
    let mut choices = vec![];
    let mut traits = vec![];
    let mut items = vec![];
    let mut proficiencies = vec![];
    let mut pending = d
        .races
        .iter()
        .find(|r| r.id == b.race)
        .ok_or(Fault::Invalid)?
        .pending_capabilities
        .clone();
    pending.push(
        d.backgrounds
            .iter()
            .find(|r| r.id == b.background)
            .ok_or(Fault::Invalid)?
            .pending_capability
            .clone(),
    );
    for t in &actor.training {
        let name = label!(d.skills, t.skill);
        if t.selected {
            choices.push(name.clone())
        }
        skills.push(name)
    }
    for id in &b.traits {
        traits.push(label!(d.traits, *id))
    }
    for grant in grants {
        items.push(label!(d.items, grant.item))
    }
    for id in &actor.equipment_proficiencies {
        proficiencies.push(label!(d.proficiencies, *id))
    }
    Ok(Preview {
        class_id: b.class.clone(),
        details: Some(Box::new(details)),
        race: label!(d.races, b.race),
        class: label!(d.classes, b.class),
        background: label!(d.backgrounds, b.background),
        package: label!(d.packages, b.package),
        attributes: actor.attributes,
        bonuses: std::array::from_fn(|i| actor.attributes[i] - b.allocation.purchased[i]),
        modifiers: actor.attributes.map(game_rules::modifier),
        costs: b
            .allocation
            .purchased
            .map(|v| game_rules::PURCHASE_COSTS[usize::from(v - 8)]),
        purchased: b.allocation.purchased,
        remaining: b.allocation.remaining().map_err(|_| Fault::Invalid)?,
        skills,
        choices,
        traits,
        items,
        proficiencies,
        pending,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn creation_reports_the_pinned_path_level() {
        let content = game_content::load("../../content").unwrap();
        let d = content.data();
        let mut book = game_content::load_play("../../content", d).unwrap();
        book.progression.path_levels[0] = 6;
        assert!(matches!(
            context(d, None, Class, 0, 0, Some(&book)),
            Ok(Some(Context::Class {
                specialization_level: 6,
                ..
            }))
        ));
    }
    #[test]
    fn catalog_and_editor_match_engine() {
        let content = game_content::load("../../content").unwrap();
        let d = content.data();
        let book = game_content::load_play("../../content", d).unwrap();
        for race in &d.races {
            for class in &d.classes {
                let base = d.recommend(&race.id, &class.id, None).unwrap();
                for category in [
                    Race, Class, Background, Skill, Package, Trait, Purchase, PlusOne, PlusTwo,
                ] {
                    let mut offset = 0;
                    loop {
                        let page = options(
                            d,
                            Some(&base),
                            category,
                            offset,
                            u32::MAX,
                            Some(0),
                            Some(&book),
                        )
                        .unwrap();
                        assert!(
                            serde_json::to_vec(&page).unwrap().len()
                                <= protocol::MAX_SERVER_MESSAGE_BYTES
                        );
                        let Reply::Options { choices, more, .. } = page else {
                            panic!("expected choices")
                        };
                        for choice in &choices {
                            assert_eq!(choice.index, offset);
                            offset += 1;
                            if matches!(category, Race | Class | Skill | Purchase) {
                                continue;
                            }
                            let changed = edit(d, &base, category, choice.index, 0).unwrap();
                            let build = Box::new(preview(d, &changed).unwrap());
                            assert!(build.valid());
                            assert!(
                                serde_json::to_vec(&Reply::Preview {
                                    request: u32::MAX,
                                    build
                                })
                                .unwrap()
                                .len()
                                    <= protocol::MAX_SERVER_MESSAGE_BYTES
                            )
                        }
                        if !more {
                            break;
                        }
                    }
                    assert!(offset > 0);
                }
                let original = preview(d, &base).unwrap();
                let info = original.details.unwrap();
                assert_eq!(
                    [info.equipment, info.possessions].concat().len(),
                    original.items.len()
                );
                if class.display_name == "Mage" && original.package.ends_with("Ash Staff") {
                    assert_eq!(
                        original
                            .items
                            .iter()
                            .filter(|s| s.as_str() == "Ash Staff")
                            .count(),
                        1
                    );
                }
                let low = edit(d, &base, Purchase, 0, 0).unwrap();
                assert_eq!(preview(d, &low).unwrap().purchased[0], 8);
                for bg in &d.backgrounds {
                    let revised = d.revise(&low, &race.id, &class.id, &bg.id).unwrap();
                    assert_eq!(low.allocation.purchased, revised.allocation.purchased);
                    assert_eq!(low.package, revised.package);
                    assert!(d.resolve(&revised).is_ok());
                }
                assert!(edit(d, &base, Purchase, 8, 0).is_err());
                let id = d
                    .skills
                    .iter()
                    .position(|s| s.id == base.skills[0])
                    .unwrap();
                assert_eq!(edit(d, &base, Skill, id as u16, 0).unwrap(), base);
                assert_eq!(
                    preview(d, &base).unwrap().purchased,
                    base.allocation.purchased
                );
            }
        }
    }
}
