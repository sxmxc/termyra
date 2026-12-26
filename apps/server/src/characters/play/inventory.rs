use super::*;
use engine::combat::InventoryAction::{Equip, Remove};
use protocol::inventory::*;

impl Session<'_> {
    pub async fn bag(
        &self,
        w: &World,
        id: CharacterId,
        revision: &str,
        offset: u16,
        market: bool,
    ) -> Result<Bag, Error> {
        let g = self.private_state(w, id, revision).await?;
        bag(&g, &w.book, revision, usize::from(offset), market)
    }
    /// Read only the requested receipt from a private snapshot. The page
    /// never supplies a replacement inventory or an actionable item key.
    pub async fn receipt(
        &self,
        w: &World,
        id: CharacterId,
        revision: &str,
        offset: u16,
        index: u8,
    ) -> Result<Bag, Error> {
        let g = self.private_state(w, id, revision).await?;
        let receipt = g
            .record
            .previous
            .get(usize::from(index))
            .ok_or(Error::Unavailable)?;
        project_page(
            &g,
            &w.book,
            revision,
            usize::from(offset),
            false,
            None,
            Some(receipt),
        )
    }
    pub async fn member_bag(
        &self,
        w: &World,
        id: CharacterId,
        revision: &str,
        offset: u16,
        key: u64,
        market: bool,
    ) -> Result<Bag, Error> {
        let g = self.private_state(w, id, revision).await?;
        let member = g
            .company
            .as_ref()
            .filter(|team| team.company.founder() == id && g.can_outfit(key))
            .and_then(|team| team.members.iter().find(|m| m.key() == key))
            .ok_or(Error::Unavailable)?;
        project_bag(
            &g,
            &w.book,
            revision,
            usize::from(offset),
            market,
            Some(member),
        )
    }
    async fn private_state(
        &self,
        w: &World,
        id: CharacterId,
        revision: &str,
    ) -> Result<Game, Error> {
        if self.roster.store.realm != w.realm || character_id(self.id)? != id {
            return Err(Error::Unavailable);
        }
        let mut tx = self.roster.store.pool.begin().await?;
        self.lock(&mut tx).await?;
        let (rev,state,release):(i64,String,Vec<u8>)=sqlx::query_as("SELECT revision,state::text,release FROM play_states WHERE realm=$1 AND owner=$2 AND character_id=$3").bind(&w.realm).bind(self.roster.owner).bind(self.id).fetch_one(&mut *tx).await?;
        if rev.to_string() != revision {
            return Err(Error::RequestConflict);
        }
        tx.commit().await?;
        w.resume(&state, &release)
    }
}
fn stats(book: &Book, h: &Hero, off: String, current: &Hero) -> Stats {
    use engine::combat::Trigger::*;
    let changes = current
        .skills
        .keys()
        .chain(h.skills.keys())
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .filter(|k| !matches!(k.as_str(), "athletics" | "stealth" | "perception"))
        .filter_map(|k| {
            let before = current.skills.get(k).copied().unwrap_or_default();
            let after = h.skills.get(k).copied().unwrap_or_default();
            (before != after).then(|| (k.replace('_', " "), before, after))
        })
        .chain(
            [
                (BreakMark, "Mark damage"),
                (Brace, "Defend Ward"),
                (Rescue, "Ally Ward"),
                (Disrupt, "Interrupt gain"),
            ]
            .into_iter()
            .filter_map(|(kind, label)| {
                let old = i16::from(current.trigger(kind));
                let new = i16::from(h.trigger(kind));
                (old != new).then(|| (label.into(), old, new))
            }),
        )
        .chain(
            book.classes
                .iter()
                .find(|c| c.id == h.class)
                .into_iter()
                .flat_map(|c| &c.skills)
                .filter(|s| h.mastery.contains_key(&s.id))
                .filter_map(|s| {
                    let ability = s.effective(h).ok()?;
                    ability.damage.as_ref()?;
                    let power = |hero: &Hero| {
                        engine::encounter::damage_power(ability.aim, hero.ability_modifier)
                    };
                    let (before, after) = (power(current), power(h));
                    (before != after).then(|| (format!("{} power", ability.name), before, after))
                }),
        )
        .collect();
    Stats {
        changes,
        attack: h.attack_bonus(),
        ac: h.ac,
        die: h.weapon as u8,
        bonus: h.weapon_modifier,
        range: h.weapon_damage(),
        skills: ["athletics", "stealth", "perception"]
            .map(|k| h.skills.get(k).copied().unwrap_or_default()),
        ability: h.ability_bonus(),
        off,
        element: h
            .element
            .map_or_else(|| "Bludgeoning".into(), |e| format!("{e:?}")),
    }
}
pub fn bag(g: &Game, b: &Book, revision: &str, offset: usize, market: bool) -> Result<Bag, Error> {
    project_bag(g, b, revision, offset, market, None)
}
pub fn project_bag(
    g: &Game,
    b: &Book,
    revision: &str,
    offset: usize,
    market: bool,
    member: Option<&Member>,
) -> Result<Bag, Error> {
    project_page(g, b, revision, offset, market, member, None)
}
fn project_page(
    g: &Game,
    b: &Book,
    revision: &str,
    offset: usize,
    market: bool,
    member: Option<&Member>,
    history: Option<&Receipt>,
) -> Result<Bag, Error> {
    let founder = &g.inventory;
    let acting = g.acting_companion();
    let recipient = member.or(acting);
    let kit = recipient.map_or(founder, |m| &m.kit);
    let i = if market { founder } else { kit };
    let hero = recipient.map_or(&g.hero, |m| &m.hero);
    let merchant = if market {
        if !matches!(g.context, Context::Home) {
            return Err(Error::Unavailable);
        }
        Some(&b.market)
    } else {
        None
    };
    let run = match &g.context {
        Context::Dungeon(r) => Some(r),
        _ => None,
    };
    let off = kit
        .worn(Slot::Off)
        .and_then(|s| b.good(&s.item).ok().map(|d| s.title(d)))
        .unwrap_or_else(|| "Empty".into());
    let mut rows = vec![];
    let mut index = 0;
    let mut add = |s: &Stack, receipt: bool, source: Option<(Trade, u16)>| -> Result<(), Error> {
        index += 1;
        if index <= offset || index > offset + PAGE {
            return Ok(());
        }
        let d = b.good(&s.item).map_err(|_| Error::Unavailable)?;
        let tonic = b.tonics.iter().position(|t| t.id == s.item);
        let removing = s.worn.is_some();
        let loan = |m: &Member, second| {
            if source.is_some() {
                g.loan_fitting(b, m.key(), s, second)
            } else if market && removing {
                Err(engine::combat::Error::Unavailable)
            } else {
                g.outfit_preview(b, m.key(), s.key, (!removing).then_some(second))
            }
        };
        let fit = |op, second| {
            if let Some(m) = recipient {
                loan(m, second).map(|v| v.0)
            } else if source.is_some() {
                g.fitting(b, s, second)
            } else {
                g.comparison(b, op)
            }
        };
        let proposed = d.slot.filter(|_| !receipt).and_then(|slot| {
            let op = if removing {
                Remove(s.key)
            } else {
                Equip(s.key, false)
            };
            let hand = if slot == Slot::Off {
                if removing { "Empty".into() } else { s.title(d) }
            } else if d.two && !removing {
                "Two hands".into()
            } else {
                off.clone()
            };
            fit(op, false).ok().map(|h| stats(b, &h, hand, hero))
        });
        let risk = if s.found {
            s.count
        } else if s.room.is_none() && tonic.is_some() {
            g.pack
                .iter()
                .skip(g.secured())
                .filter(|id| **id == s.item)
                .count() as u8
        } else {
            0
        };
        rows.push(Row {
            custody: member.filter(|_| !market && !receipt).map(|_| {
                use protocol::inventory::Custody;
                if tonic.is_some() {
                    Custody::Pack
                } else if s.key >= TONIC_KEY {
                    Custody::Personal
                } else if s.worn.is_some() {
                    Custody::Loan
                } else {
                    Custody::Pack
                }
            }),
            recipient_load: member.and_then(|m| loan(m, false).ok().map(|v| v.1)),
            quote: merchant.map(|m| {
                let (kind, unit) = source.unwrap_or_else(|| (Trade::Sell, s.sale(m).unwrap_or(0)));
                Quote {
                    kind,
                    unit,
                    deposit_limit: if i.account.storage.len() < i.account.slots() {
                        s.count
                    } else {
                        i.account
                            .storage
                            .iter()
                            .filter(|v| {
                                s.unique.is_none() && v.unique.is_none() && v.item == s.item
                            })
                            .fold(0u8, |n, v| {
                                n.saturating_add(d.stack.max(1).saturating_sub(v.count))
                            })
                            .min(s.count)
                    },
                    favorite: source.is_none() && i.account.favorites.contains(&s.key),
                }
            }),
            key: if history.is_some() { 0 } else { s.key },
            name: s.title(d),
            description: if s.unique.is_some() {
                format!("Unique · {}", d.description)
            } else if let Some(r) = &s.roll {
                format!(
                    "{} / Sell for {} gold",
                    r.details(d, hero, b),
                    s.sale(&b.market).unwrap_or(0)
                )
            } else {
                d.description.clone()
            },
            properties: properties(b, d),
            quality: if let Some(r) = &s.roll {
                r.quality.clone()
            } else if d.quality.is_empty() {
                "Common".into()
            } else {
                d.quality.clone()
            },
            weight: s.weight(b).map_err(|_| Error::Unavailable)?,
            quantity: s.count,
            risk,
            loose: s.room.is_some(),
            worn: s.worn.map(|x| x as u8),
            slot: d.slot.map(|x| x as u8),
            two: d.two,
            category: if tonic.is_some() {
                2
            } else if d.slot.is_some() {
                1
            } else {
                3
            },
            requirement: d.requires.join(", "),
            proposed,
            second: if d.slot == Some(Slot::Ring) && !removing && !receipt {
                fit(Equip(s.key, true), true)
                    .ok()
                    .map(|h| stats(b, &h, off.clone(), hero))
            } else {
                None
            },
            tonic: tonic.map(|n| n as u8),
            treatments: if let Some(n) = tonic
                && !market
                && !receipt
                && s.room.is_none()
            {
                let tonic = &b.tonics[n];
                let project = |id, name: String, h: &Hero| -> Result<Treatment, Error> {
                    let class = b
                        .classes
                        .iter()
                        .find(|c| c.id == h.class)
                        .ok_or(Error::Unavailable)?;
                    let result = tonic.outcome(h, class);
                    Ok(Treatment {
                        id,
                        name,
                        hp: h.hp,
                        after: h.hp + i16::from(result.hp),
                        cure: h
                            .health
                            .active(b)
                            .filter(|_| result.cure)
                            .map(|c| c.name.clone()),
                        points: result.points,
                        resource: class.resource.clone(),
                    })
                };
                let mut options = vec![project(
                    None,
                    acting.map_or_else(|| "Player".into(), |m| m.name.clone()),
                    acting.map_or(&g.hero, |m| &m.hero),
                )?];
                if run.is_none_or(|r| r.encounter.is_none())
                    && let Some(team) = &g.company
                {
                    for m in team.active() {
                        options.push(project(Some(m.key()), m.name.clone(), &m.hero)?);
                    }
                }
                options
            } else {
                vec![]
            },
            receipt,
        });
        Ok(())
    };
    if history.is_none() {
        for s in &i.stacks {
            if s.room.is_none()
                || run.is_some_and(|r| s.room == Some(r.position) && r.encounter.is_none())
            {
                add(s, false, None)?
            }
        }
        if member.is_some() && !market {
            for item in &founder.stacks {
                if item.worn.is_none()
                    && item.room.is_none()
                    && b.good(&item.item).is_ok_and(|d| d.slot.is_some())
                {
                    add(item, false, None)?
                }
            }
        }
        for (n, t) in b.tonics.iter().enumerate() {
            let count = g.pack.iter().filter(|id| **id == t.id).count() as u8;
            if count > 0 {
                add(
                    &Stack {
                        unique: None,
                        roll: None,
                        // Personal equipment also uses the high bit. In the
                        // member view drinking targets the tonic index, never a
                        // market key. Keep the market's canonical sale keys.
                        key: if member.is_some() && !market {
                            u32::MAX - n as u32
                        } else {
                            TONIC_KEY + n as u32
                        },
                        item: t.id.clone(),
                        room: None,
                        count,
                        worn: None,
                        found: false,
                    },
                    false,
                    None,
                )?
            }
        }
    }
    let record = (recipient.is_none() || market).then_some(&g.record);
    let receipt = history.or_else(|| record?.receipt.as_ref());
    if let Some(m) = merchant {
        for (s, price) in &i.account.consignments {
            add(s, false, Some((Trade::Buy, *price)))?;
        }
        for (n, l) in m
            .listings
            .iter()
            .enumerate()
            .filter(|(_, l)| i.account.stock(l))
        {
            let d = b.good(&l.item).map_err(|_| Error::Unavailable)?;
            add(
                &Stack {
                    unique: None,
                    roll: None,
                    item: l.item.clone(),
                    key: n as u32,
                    count: if l.stock == Stock::Special {
                        1
                    } else {
                        d.stack.max(1)
                    },
                    room: None,
                    worn: None,
                    found: false,
                },
                false,
                Some((Trade::Buy, i.account.price(l, &b.market))),
            )?;
        }
        for (s, unit) in &i.account.sales {
            add(s, false, Some((Trade::Buyback, *unit)))?
        }
        for s in &i.account.storage {
            add(s, false, Some((Trade::Withdraw, 0)))?
        }
    } else if let Some(r) = receipt {
        for s in &r.finds {
            add(s, true, None)?
        }
    }
    if let Some(r) = run.filter(|_| history.is_none()) {
        for k in &r.keys {
            index += 1;
            if index <= offset || index > offset + PAGE {
                continue;
            }
            rows.push(Row {
                custody: None,
                recipient_load: None,
                quote: None,
                key: 0,
                name: format!("{k} key"),
                properties: String::new(),
                description: "Opens a matching lock. Expires on return.".into(),
                quality: "Expedition".into(),
                category: 4,
                weight: 0,
                quantity: 1,
                risk: 0,
                loose: false,
                worn: None,
                slot: None,
                two: false,
                requirement: String::new(),
                proposed: None,
                second: None,
                tonic: None,
                treatments: vec![],
                receipt: false,
            })
        }
    }
    let more = index > offset + PAGE;
    let complete = g.route(b).is_some();
    let mut journal = vec![];
    if let Some(r) = history {
        journal.extend(r.story.iter().cloned());
        journal.push(r.summary.clone());
        journal.push(format!("{} rooms visited", r.trail.len()));
    } else if !market && member.is_none() {
        if let Some(r) = run {
            journal.push(format!(
                "{} / {} / {} XP earned / {} doses used",
                r.spec.name(b).ok_or(Error::Unavailable)?,
                if complete { "Complete" } else { "Open" },
                r.earned,
                r.used
            ));
            if r.spec.generated().is_some_and(|s| !s.has_quest()) {
                journal.push("Explore freely. Return at the entrance to secure your finds.".into());
            } else if let Some(assignment) = r.assignment(b, complete) {
                journal.push(assignment);
            } else if let Some(f) = r.spec.definition(b) {
                journal.push(match r.alternative {
                    _ if complete => "Objective complete. Return to secure carried loot.".into(),
                    Some(Alternative::Survey) => format!(
                        "Map {} of {} rooms and return to the entrance, or defeat the guardian.",
                        r.rooms.len() - 1,
                        r.rooms.len()
                    ),
                    Some(Alternative::Patrol) => {
                        "Clear every patrol or defeat the guardian. Escaped enemies still count."
                            .into()
                    }
                    None if f.accord.is_some() && (r.writ_read(f) || r.helped(f)) => {
                        "Evidence ready. Parley at the lower altar to forgo the guardian drop."
                            .into()
                    }
                    None if f.accord.is_some() && !r.relief_failed(f) => {
                        "Reach an accord or defeat the guardian.".into()
                    }
                    None if f.accord.is_some() => {
                        "Read the upper writ or defeat the guardian.".into()
                    }
                    None => format!("Defeat the guardian of {}.", f.title),
                });
            }

            journal.extend(r.note(b));
            let risk = founder
                .stacks
                .iter()
                .chain(
                    g.company
                        .iter()
                        .flat_map(|t| t.active())
                        .flat_map(|m| &m.kit.stacks),
                )
                .filter(|s| s.found && s.room.is_none())
                .count();
            let left = founder
                .stacks
                .iter()
                .filter(|s| s.room == Some(r.position))
                .count();
            journal.push(format!("{} g carried · Finds at risk (including loans) · {risk} · {left} loose here. Return secures finds. Defeat or abandonment loses finds and field gold.",r.gold));
            let mut visits = String::from("First visits");
            for &index in &r.trail {
                let room = r.rooms.get(index).ok_or(Error::Unavailable)?;
                let (name, _) = r.spec.room(b, &room.archetype).ok_or(Error::Unavailable)?;
                if visits.len() + name.len() + 5 > 250 {
                    visits.push_str(" …");
                    break;
                }
                visits.push_str(" → ");
                visits.push_str(name)
            }
            journal.push(visits);
        }
        if let Some(r) = receipt {
            journal.extend(r.story.iter().cloned());
        }
    }
    journal.truncate(12);
    let fitting = member
        .map(|m| m.load(b).map(|v| [v, m.capacity()]))
        .transpose()
        .map_err(|_| Error::Unavailable)?;
    let mut equipped = vec![];
    if market {
        for s in &kit.stacks {
            if let Some(slot) = s.worn {
                equipped.push((
                    slot as u8,
                    s.title(b.good(&s.item).map_err(|_| Error::Unavailable)?),
                ));
            }
        }
    }
    let carrier = recipient.filter(|_| !market);
    let page = Bag {
        archived: record.map_or(0, |r| r.previous.len() as u8),
        acting: acting.map(|m| (m.name.clone(), hero.class.clone(), hero.level)),
        journal,
        xp: if let Some(r) = history {
            r.xp
        } else if let Some(r) = run {
            r.return_xp(b, complete).map_err(|_| Error::Unavailable)?
        } else {
            receipt.map_or(0, |r| r.xp)
        },
        member: member.map(|m| (m.key(), m.name.clone())),
        shop: merchant.map(|m| Shop {
            equipped,
            fitting,
            name: m.name.clone(),
            used: i.account.storage.len() as u16,
            slots: i.account.slots() as u16,
            upgrade: i.account.upgrade(m),
        }),
        revision: revision.into(),
        rows,
        more,
        load: carrier
            .map_or_else(|| g.load(b), |m| m.load(b))
            .map_err(|_| Error::Unavailable)?,
        capacity: carrier.map_or_else(|| g.capacity(), Member::capacity),
        current: stats(b, hero, off, hero),
        gold: g.gold,
        carried: run.filter(|_| member.is_none()).map(|r| r.gold),
        bounty: run.filter(|_| complete).map_or(0, |r| r.spec.bounty()),
        combat: run.is_some_and(|r| r.encounter.is_some()),
        spent: run.is_some_and(|r| r.encounter.as_ref().is_some_and(|e| e.quick_spent)),
        exit: run.is_some_and(|r| {
            r.encounter.is_none()
                && (complete || r.position == 0 && r.rooms.iter().skip(1).any(|x| x.visited))
        }),
        receipt: receipt.map(|r| Settlement {
            abandoned: r.abandoned,
            lost: r.lost,
            gold: r.gold,
            bounty: r.bounty,
            keys: r.keys.len() as u8,
        }),
    };
    Ok(page)
}

pub(super) fn properties(b: &Book, d: &Good) -> String {
    use engine::combat::Equipment::*;
    let mut details = vec![];
    if let Some(g) = b.gear.iter().find(|x| x.id == d.id) {
        details.push(match g.effect {
            Weapon { style, die } => format!(
                "{style:?} 1d{} {} / {} hand{}",
                die as u8,
                g.element
                    .map_or_else(|| "Bludgeoning".into(), |e| format!("{e:?}")),
                if d.two { "two" } else { "one" },
                if d.two { "s" } else { "" }
            ),
            Light(n) => format!("Light armor / AC {n} + Dex"),
            Medium(n) => format!("Medium armor / AC {n} + Dex (max +2)"),
            Heavy(n) => format!("Heavy armor / AC {n}"),
            Shield(n) => format!("Shield / {n:+} AC"),
        });
    }
    if d.power != 0 {
        details.push(format!("{:+} attack and damage", d.power));
    }
    if d.magic != 0 {
        details.push(format!("{:+} ability attack and damage", d.magic));
    }
    if d.defense != 0 {
        details.push(format!("{:+} AC", d.defense));
    }
    if let Some(skill) = &d.skill {
        details.push(format!(
            "+1 {} {}",
            skill.replace('_', " "),
            if d.slot.is_some() {
                "worn"
            } else {
                "carried (once)"
            }
        ));
    }
    if !d.bane.is_empty() {
        let targets = d
            .bane
            .iter()
            .map(|id| {
                b.enemies
                    .iter()
                    .find(|e| e.id == *id)
                    .map_or(id.as_str(), |e| e.name.as_str())
            })
            .collect::<Vec<_>>()
            .join(", ");
        details.push(format!("+{} damage vs {targets}", b.forge.bane_damage));
    }
    if details.is_empty() && d.slot == Some(Slot::Back) {
        details.push("Implement / No bonus. Abilities work without it.".into());
    }
    details.join(". ")
}

impl Session<'_> {
    pub async fn company(
        &self,
        w: &World,
        id: CharacterId,
        revision: &str,
        offset: u8,
    ) -> Result<protocol::company::Directory, Error> {
        let g = self.private_state(w, id, revision).await?;
        let b = &w.book;
        project_company(&g, b, id, revision, offset)
    }
}
pub fn project_company(
    g: &Game,
    b: &Book,
    id: CharacterId,
    revision: &str,
    offset: u8,
) -> Result<protocol::company::Directory, Error> {
    use protocol::company::{Directory, Member};
    let team = g
        .company
        .as_ref()
        .filter(|t| {
            t.company.founder() == id
                && (matches!(g.context, Context::Home) || g.field_management())
        })
        .ok_or(Error::Unavailable)?;
    let growth = |h: &engine::combat::Hero, xp: u64| -> Result<protocol::company::Growth, Error> {
        let policy = &b.progression;
        Ok(protocol::company::Growth {
            level: h.level,
            path: h.path.clone(),
            next: policy.next(h),
            earned: policy.earned(xp),
        })
    };
    let mut page = Directory {
        founder: growth(&g.hero, g.xp)?,
        revision: revision.into(),
        fee: team.fee(b).map_err(|_| Error::Unavailable)?,
        back: team.founder_back,
        more: false,
        rows: vec![],
    };
    for (n, m) in team
        .candidates
        .iter()
        .chain(&team.members)
        .enumerate()
        .filter(|(n, m)| {
            !g.field_management() || *n >= team.candidates.len() && g.can_outfit(m.key())
        })
        .skip(offset.into())
    {
        let h = &m.hero;
        let class = b
            .classes
            .iter()
            .find(|c| c.id == h.class)
            .ok_or(Error::Unavailable)?;
        page.rows.push(Member {
            growth: growth(h, m.xp)?,
            key: m.key(),
            name: m.name.clone(),
            race: m.race.clone(),
            class: h.class.clone(),
            personality: m.temperament.clone(),
            background: m.build.background.clone(),
            candidate: n < team.candidates.len(),
            position: team
                .company
                .active()
                .iter()
                .position(|v| *v == m.id)
                .map(|i| i as u8),
            back: m.back,
            scores: h.attributes,
            hp: h.hp,
            max: h.max_hp,
            ac: h.ac,
            points: h.points,
            resource: class.resource.clone(),
            skills: h.skills.iter().map(|(k, v)| (k.clone(), *v)).collect(),
            kit: m
                .kit
                .stacks
                .iter()
                .map(|s| {
                    b.good(&s.item)
                        .map(|d| {
                            if s.key < TONIC_KEY {
                                format!("{} (loan)", s.title(d))
                            } else {
                                s.title(d)
                            }
                        })
                        .map_err(|_| Error::Unavailable)
                })
                .collect::<Result<_, _>>()?,
            xp: m.xp,
        });
    }
    Ok(page)
}
