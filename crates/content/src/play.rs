use super::*;
use engine::{
    adventure::*,
    combat::*,
    resolution::{Dice, Die},
};

/// Load the play catalogue against the supplied creation definitions.
pub fn load_play(root: impl AsRef<Path>, creation: &Definitions) -> Result<Book, String> {
    let root = root.as_ref().join("play");
    let release: Release = read(&root.join("release.json"))?;
    let mut origins = Origins::default();
    macro_rules! list {
        (optional $dir:literal,$ty:ty) => {{
            if root.join($dir).try_exists().map_err(|e| e.to_string())? {
                list!($dir, $ty)
            } else {
                Vec::new()
            }
        }};
        ($dir:literal,$ty:ty) => {{
            let files = entries(&root.join($dir))?;
            if !(1..=1024).contains(&files.len())
                || files
                    .iter()
                    .any(|p| p.extension().is_none_or(|e| e != "json"))
            {
                return Err(format!("play/{}: expected 1–1024 JSON files", $dir));
            }
            origins.load($dir, &files, |x: &$ty| &x.id)?
        }};
    }
    let mut goods = list!("goods", Good);
    for g in &mut goods {
        if let Some(i) = creation.items.iter().find(|i| i.id == g.id) {
            g.name = i.display_name.clone();
            g.requires.clone_from(&i.required_proficiencies)
        }
    }
    let guide: Guide = read(&root.join("field.json"))?;
    let tonics = list!("loot", Tonic);
    for t in &tonics {
        goods.push(Good {
            bane: vec![],
            id: t.id.clone(),
            name: t.name.clone(),
            description: format!("{} Quick action in combat.", t.description(&guide)),
            weight: 1,
            slot: None,
            stack: 54,
            power: 0,
            magic: 0,
            defense: 0,
            two: false,
            quality: String::new(),
            skill: None,
            requires: vec![],
        })
    }
    let recruitment_path = root.join("recruitment.json");
    let policy = if recruitment_path.try_exists().map_err(|e| e.to_string())? {
        read(&recruitment_path)?
    } else {
        RecruitmentPolicy::default()
    };
    let recruitment = Recruitment::build(policy, creation).map_err(
        |_| "recruitment.json: invalid groups, fees, personalities or recommended builds",
    )?;
    let progression: Progression = read(&root.join("progression.json"))?;
    progression
        .validate(creation)
        .map_err(|_| "play/progression.json: invalid enemy growth, thresholds, XP, class, specialization or skill")?;
    use crate::narrative::definitions;
    let features = list!(optional "features", FeatureDefinition);
    let mut used = BTreeSet::new();
    let families = list!("families", Family<String>)
        .into_iter()
        .map(|f| {
            let objects = f
                .objects
                .iter()
                .map(|id| {
                    used.insert(id.clone());
                    features
                        .iter()
                        .find(|o| o.id == *id)
                        .cloned()
                        .ok_or_else(|| format!("{}: unknown feature {id}", f.id))
                })
                .collect::<Result<_, _>>()?;
            Ok::<_, String>(Family {
                objects,
                id: f.id,
                title: f.title,
                passage: f.passage,
                lower_floor: f.lower_floor,
                parley: f.parley,
                names: f.names,
                entry: f.entry,
                rooms: f.rooms,
                inhabitants: f.inhabitants,
                populations: f.populations,
                exploration: f.exploration,
                relief: f.relief,
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    if let Some(orphan) = features.iter().find(|o| !used.contains(&o.id)) {
        return Err(format!("unused feature {}", orphan.id));
    }
    let mut adventures = definitions(&root, "adventures", 48, |a: &Adventure| a.id)?;
    for a in &mut adventures {
        a.rooms.sort_by(|x, y| x.id.cmp(&y.id));
        for pair in &mut a.connections {
            pair.sort()
        }
        a.connections.sort();
    }
    let mut book = Book {
        npcs: definitions(
            &root,
            "npcs",
            40,
            |p: &engine::adventure::dialogue::Person| p.id,
        )?,
        dialogue: crate::narrative::conversations(&root)?,
        quests: definitions(&root, "quests", 64, |q: &quest::Quest| q.id)?,
        campaigns: definitions(&root, "campaigns", 16, |c: &quest::Campaign| c.id)?,
        adventures,
        guide,
        entities: list!(optional "entities", Entity),
        requests: list!(optional "requests", Request),
        sites: list!(optional "sites", Site),
        director: read(&root.join("director.json"))?,
        forge: read(&root.join("forge.json"))?,
        progression,
        recruitment,
        market: read(&root.join("market.json"))?,
        goods,
        treasures: list!("treasures", Treasure),
        families,
        tonics,
        home: read(&root.join("home.json"))?,
        release,
        classes: list!("disciplines", Discipline),
        gear: list!("gear", Gear),
        enemies: list!(optional "enemies", Enemy),
    };
    book.guide
        .prepare(creation, &book.director)
        .map_err(|e| format!("{}: {e}", root.join("field.json").display()))?;
    book.validate_world()?;
    crate::narrative::validate(&book, creation)?;
    validate(&book, creation).map_err(|e| format!("{}: {e}", root.display()))?;
    Ok(book)
}
fn label(s: &str) -> bool {
    (1..=120).contains(&s.len()) && s.trim() == s && !s.chars().any(char::is_control)
}
fn validate_populations(f: &Family) -> Result<(), String> {
    let mut ids = BTreeSet::new();
    let mut members = BTreeSet::new();
    for p in &f.populations {
        let mut rivals = BTreeSet::new();
        if !valid_key(&p.id)
            || !ids.insert(&p.id)
            || p.leads.is_empty()
            || p.leads
                .iter()
                .any(|id| !f.inhabitants.contains(id) || !members.insert(id))
            || p.hearing > 2
            || p.radius > 22
            || p.pursuit > 6
            || p.hostile_to.iter().any(|id| {
                *id == p.id
                    || !rivals.insert(id)
                    || !f.populations.iter().any(|other| other.id == *id)
            })
        {
            return Err(format!(
                "play/families/{}: invalid range, membership or rival for population {}",
                f.id, p.id
            ));
        }
    }
    Ok(())
}

fn validate(book: &Book, creation: &Definitions) -> Result<(), String> {
    book.forge
        .validate(book, creation)
        .map_err(|e| format!("forge.json: {e}"))?;
    let market = &book.market;
    if !(1..=99).contains(&market.resale_percent)
        || market.referral_gold > 10
        || !label(&market.name)
        || market.name.len() > 32
        || market.upgrade == 0
        || !(1..=64).contains(&market.listings.len())
    {
        return Err("invalid market.json".into());
    }
    for (n, l) in market.listings.iter().enumerate() {
        if book.good(&l.item).is_err()
            || !(2..=1000).contains(&l.price)
            || market.sale(&l.item).is_none_or(|n| {
                n == 0
                    || l.stock == Stock::Special && n > l.price.saturating_sub(market.referral_gold)
            })
            || l.resale.is_some_and(|n| n == 0 || n >= l.price)
            || market.listings[..n].iter().any(|v| v.item == l.item)
        {
            return Err(format!("market.json invalid listing {}", l.item));
        }
    }
    let r = &book.release;
    if !valid_key(&book.home.id) || !label(&book.home.name) || !label(&book.home.description) {
        return Err("home.json: invalid id, name or description".into());
    }
    if !(1..=Release::MAX_OFFERS as usize).contains(&r.board_tiers.len())
        || r.board_tiers.iter().any(|t| *t > 3)
        || r.version != 32
        || r.sizes.is_empty()
        || r.sizes.iter().any(|[a, b]| *a < 5 || a > b || *b > 22)
        || book.families.is_empty()
        || r.creation_version != creation.version
    {
        return Err("invalid release, room count or creature references".into());
    }
    let mut names = std::collections::BTreeSet::new();
    for f in &book.families {
        validate_populations(f)?;
        let rules = &f.exploration;
        use engine::adventure::Consequence;
        if f.relief
            .as_ref()
            .is_some_and(|r| !label(&r.group) || r.group.len() > 18 || !(1..=50).contains(&r.bonus))
        {
            return Err(format!("{} invalid relief group or bonus", f.id));
        }
        let [low, high] = rules.cache_gold;
        if [rules.loops, rules.gate, rules.secret]
            .iter()
            .any(|n| *n > 100)
            || low == 0 && (high > 0 || f.objects.iter().any(|d| d.gold))
            || low > high
            || high > 20
            || rules.traps.len() > 4
        {
            return Err(format!(
                "{} invalid placement percentages, cache bounds or traps",
                f.id
            ));
        }
        let has_key = f.objects.iter().any(|d| d.key_source);
        if (has_key || !rules.key.is_empty()) && (!label(&rules.key) || rules.key.len() > 32) {
            return Err(format!("{} invalid key", f.id));
        }
        for (i, h) in rules.traps.iter().enumerate() {
            if !valid_key(&h.id)
                || !label(&h.name)
                || h.name.len() > 32
                || matches!(h.consequence,Consequence::Condition(id) if book.guide.condition(id).is_none())
                || matches!(h.consequence, Consequence::Damage(n) | Consequence::Drain(n) if !(1..=6).contains(&n))
                || !(5..=30).contains(&h.notice)
                || !(5..=30).contains(&h.disarm)
                || rules.traps[..i]
                    .iter()
                    .any(|x| x.id == h.id || x.name == h.name)
            {
                return Err(format!("{} invalid hazard {}", f.id, h.name));
            }
        }
        for o in &f.objects {
            if o.passage.is_some_and(|v| {
                !matches!(v, Barrier::Hidden | Barrier::Locked)
                    || o.cache.is_some()
                    || o.key_source
                    || o.technique.is_some()
            }) || o
                .cache
                .is_some_and(|v| !matches!(v, Verb::Move | Verb::Open))
                || o.key_source && o.cache == Some(Verb::Move)
                || o.gold && o.cache.is_none()
                || o.salvage && o.cache.is_none() && o.technique.is_none()
            {
                return Err(format!("{} incompatible capabilities on {}", f.id, o.id));
            }
            let valid = match &o.technique {
                None => !o.reveal && o.noise == 0,
                Some(t) => {
                    let check = &t.check;
                    let treatment = t.healing > 0 || t.treats.is_some();
                    o.freestanding()
                        && o.cache != Some(Verb::Open)
                        && creation.skills.iter().any(|skill| skill.id == check.skill)
                        && (5..=30).contains(&check.dc)
                        && label(&check.success)
                        && label(&check.failure)
                        && o.noise <= 2
                        && matches!(
                            t.verb,
                            Verb::Sound
                                | Verb::Consecrate
                                | Verb::Silence
                                | Verb::Vent
                                | Verb::Brace
                                | Verb::Interpret
                                | Verb::Sneak
                                | Verb::Pray
                        )
                        && t.neutralizes
                            .as_ref()
                            .is_none_or(|id| rules.traps.iter().any(|h| &h.id == id))
                        && t.treats.is_none_or(|id| book.guide.condition(id).is_some())
                        && (treatment
                            || o.reveal
                            || o.noise > 0
                            || o.cache.is_some()
                            || o.salvage
                            || t.neutralizes.is_some())
                }
            };
            if !valid {
                return Err(format!("{} invalid technique on {}", f.id, o.id));
            }
        }
        let valid_id = |id: &str| valid_key(id) && id.len() <= 40;
        if f.parley.as_ref().is_some_and(|p| {
            p.lead.is_empty() || !f.inhabitants.contains(&p.lead)
                || ![&p.hint, &p.ready, &p.result].into_iter().all(|s| label(s))
                || !f.objects.iter().any(|o| o.id == p.place && o.freestanding())
                // Reserve separate rooms for the encounter and meeting place
                // even on a five-room map. One action must work after a failed roll.
                || p.accepts.len() > 3
                || !p.accepts.is_empty() && !p.accepts.iter().any(|(_,v)|matches!(v,Verb::Read|Verb::Open))
                || p.accepts.iter().enumerate().any(|(index, (id,v))| {
                    id == &p.place || p.accepts[..index].iter().any(|(other,_)|other==id)
                        || !f.objects.iter().any(|o| &o.id == id && o.freestanding() && match v {
                            Verb::Read => o.inscription.is_some(),
                            Verb::Open => o.cache == Some(Verb::Open),
                            _ => o.technique.as_ref().is_some_and(|t| t.verb == *v && t.cost == 0 && t.healing == 0 && t.treats.is_none()),
                        })
                })
        }) || !label(&f.title)
            || (rules.secret > 0 || !f.passage.is_empty()) && !label(&f.passage)
            || f.passage.len() > 80
            || f.names.is_empty()
            || !f
                .names
                .iter()
                .all(|n| label(n) && n.len() <= 32 && names.insert(n))
            || !f.inhabitants.is_empty() && !(1..=20).all(|level| {
                book.enemies.iter().any(|e| {
                    f.inhabitants.contains(&e.id)
                        && matches!(e.rank, Rank::Minion | Rank::Standard)
                        && e.eligible(level)
                })
            })
            || f.inhabitants.iter().collect::<BTreeSet<_>>().len() != f.inhabitants.len()
            || !f
                .inhabitants
                .iter()
                .all(|id| book.enemies.iter().any(|e| e.id == *id))
            || !f.rooms.iter().any(|r| r.id != f.entry)
            || !f.rooms.iter().any(|r| r.id == f.entry)
            || !f.rooms.iter().enumerate().all(|(i, r)| {
                valid_id(&r.id)
                    && label(&r.name)
                    && label(&r.description)
                    && r.features.iter().enumerate().all(|(index, id)| {
                        !r.features[..index].contains(id) && f.objects.iter().any(|o| o.id == *id)
                    })
                    && !f.rooms[..i].iter().any(|a| a.id == r.id)
            })
            || rules.secret > 0 && !f.objects.iter().any(|d| d.passage == Some(Barrier::Hidden))
            || rules.gate > 0 && (!has_key || !f.objects.iter().any(|d| d.passage == Some(Barrier::Locked)))
            || f.relief.as_ref().is_some_and(|side| {
                !f.objects
                    .iter()
                    .any(|o| o.id == side.feature && o.cache.is_none() && o.technique.is_some())
            })
            || !f.objects.iter().enumerate().all(|(i, o)| {
                valid_id(&o.id)
                    && label(&o.name)
                    && o.name.len() <= 24
                    && label(&o.observation)
                    && o.observation.len() <= 86
                    && label(&o.detail)
                    && o.aliases.len() <= 4
                    && o.aliases.iter().all(|a| label(a) && a.len() <= 24)
                    && !f.objects[..i]
                        .iter()
                        .any(|a| a.id == o.id || a.name == o.name)
            })
        {
            return Err(format!(
                "invalid play/families definition or references for {}",
                f.id
            ));
        }
    }
    if book.tonics.len() > 8 {
        return Err("at most eight combat tonics".into());
    }
    for t in &book.tonics {
        if !label(&t.name)
            || t.treats
                .is_some_and(|id| book.guide.condition(id).is_none())
            || (t.healing == 0 && t.restore == 0 && t.treats.is_none())
            || t.restore > 8
        {
            return Err(format!("invalid tonic {}", t.id));
        }
    }
    for e in &book.enemies {
        let traits = [e.weak, e.resist, e.immune];
        if e.mend
            .is_some_and(|n| !(1..=10).contains(&n) || !e.pattern.contains(&Intent::Mend))
            || e.pattern.is_empty()
            || e.pattern.len() > 8
            || e.pattern.contains(&Intent::Interrupted)
            || !e.valid_formation()
            || !e
                .pattern
                .iter()
                .any(|a| matches!(a, Intent::Attack | Intent::Crush | Intent::Surface))
            || match e.role {
                Role::Support => !e
                    .pattern
                    .iter()
                    .any(|i| matches!(i, Intent::Mend | Intent::Rally)),
                Role::Controller => !e.pattern.contains(&Intent::Distract),
                Role::Caster => !e.pattern.contains(&Intent::Sing),
                Role::Scout => !e.pattern.contains(&Intent::Alarm),
                Role::Defender => !e
                    .pattern
                    .iter()
                    .any(|i| matches!(i, Intent::Brace | Intent::Cover)),
                _ => false,
            }
            || e.allies.iter().chain(&e.summon).any(|id| {
                !book.enemies.iter().any(|other| {
                    other.id == *id && (other.rank != Rank::Elite || e.summon.as_ref() != Some(id))
                })
            })
            || e.pattern
                .iter()
                .any(|i| matches!(i, Intent::Alarm | Intent::Toll))
                != e.summon.is_some()
            || traits
                .iter()
                .enumerate()
                .any(|(i, a)| a.is_some() && traits[..i].contains(a))
        {
            return Err(format!(
                "{} invalid pattern, summon, allies or traits",
                e.id
            ));
        }
        if e.name.len() > 18
            || !label(&e.name)
            || !(1..=30).contains(&e.dexterity)
            || e.weight == 0
            || e.damage.parse::<Dice>().is_err()
        {
            return Err(format!("invalid enemy {}", e.id));
        }
    }
    for c in &book.classes {
        // Count the largest legal action menu, including four universal actions,
        // all supplies and only the techniques from one specialization.
        let fits = |path: &String| {
            let techniques = c
                .skills
                .iter()
                .filter(|skill| skill.path.is_none() || skill.path.as_ref() == Some(path))
                .count();
            4 + book.tonics.len() + techniques <= 17
        };
        let Some(class) = creation.classes.iter().find(|x| x.id == c.id) else {
            return Err(format!("unknown class for discipline {}", c.id));
        };
        if !book.progression.validate_class(c)
            || c.element.is_none()
            || !label(&c.menu)
            || c.menu.len() > 14
            || !label(&c.resource)
            || c.resource.len() > 24
            || !c.valid_resource()
            || c.skills.iter().filter(|s| s.unlock.is_none()).count() < 3
            || !class.specializations.iter().all(fits)
            || !c.skills.iter().any(|s| {
                s.unlock.is_none()
                    && s.cost == 0
                    && !s.quick
                    && s.damage.is_some()
                    && s.aim == Aim::One
            })
        {
            return Err(format!(
                "{} requires valid resources, a menu, signature element and at least three starting skills including a free attack within the combat action limit",
                c.id
            ));
        }
        for (i, s) in c.skills.iter().enumerate() {
            let valid_gate = match (s.unlock, &s.path) {
                (None | Some(2..=20), None) => true,
                (Some(l), Some(path)) if book.progression.path_levels[..2].contains(&l) => creation
                    .classes
                    .iter()
                    .any(|x| x.id == c.id && x.specializations.contains(path)),
                _ => false,
            };
            if s.mastery.len() > 4
                || s.mastery
                    .iter()
                    .enumerate()
                    .any(|(i, m)| s.mastery[..i].contains(m) || s.improved(m).is_none())
                || s.rider.is_some_and(|r| !r.valid())
                || s.path.is_some() != s.rider.is_some()
                || !valid_gate
                || s.unlock.is_some()
                    && c.skills[..i]
                        .iter()
                        .any(|a| a.unlock == s.unlock && a.path == s.path)
                || !label(&s.name)
                || s.name.len() > 20
                || s.id == 0
                || c.skills[..i]
                    .iter()
                    .any(|a| a.id == s.id || a.name == s.name)
                || s.cost > c.capacity
                || s.damage.is_some() != s.element.is_some()
                || s.damage
                    .as_ref()
                    .is_some_and(|d| d.parse::<Dice>().is_err())
                || !s.valid_shape()
            {
                return Err(format!(
                    "{} invalid skill {} (ID, cost, target, dice or effect)",
                    c.id, s.name
                ));
            }
        }
        if !label(&c.ability)
            || c.saves[0] == c.saves[1]
            || !matches!(c.hit_die, Die::D6 | Die::D8 | Die::D10 | Die::D12)
            || c.cost == 0
            || c.cost > c.capacity
            || c.damage.parse::<Dice>().is_err()
        {
            return Err(format!("invalid discipline {}", c.id));
        }
    }
    if book.classes.len() != creation.classes.len() {
        return Err("missing class combat rules".into());
    }
    for (n, g) in book.goods.iter().enumerate() {
        if !label(&g.name)
            || g.name.len() > 48
            || !label(&g.description)
            || !(1..=20).contains(&g.weight)
            || g.bane
                .iter()
                .any(|id| !book.enemies.iter().any(|e| e.id == *id))
            || (g.power > 0 || !g.bane.is_empty()) && g.slot != Some(Slot::Main)
            || g.slot == Some(Slot::Main)
                && !book
                    .gear
                    .iter()
                    .any(|x| x.id == g.id && matches!(x.effect, Equipment::Weapon { .. }))
            || g.stack > 54
            || g.stack > 1 && g.slot.is_some()
            || g.two && g.slot != Some(Slot::Main)
            || g.slot == Some(Slot::Second)
            || ![g.power, g.magic, g.defense]
                .iter()
                .all(|x| (0..=2).contains(x))
            || g.skill
                .as_ref()
                .is_some_and(|k| !creation.skills.iter().any(|s| s.id == *k))
            || g.requires
                .iter()
                .any(|k| !creation.proficiencies.iter().any(|s| s.id == *k))
            || book.goods[..n].iter().any(|x| x.id == g.id)
            || !matches!(g.quality.as_str(), "" | "Common" | "Uncommon" | "Rare")
        {
            return Err(format!("invalid goods definition {}", g.id));
        }
    }
    for i in &creation.items {
        book.good(&i.id)
            .map_err(|_| format!("missing weight for {}", i.id))?;
    }
    for f in &book.families {
        let t = book
            .treasures
            .iter()
            .find(|t| t.id == f.id)
            .ok_or_else(|| format!("missing treasure table {}", f.id))?;
        for pool in [&t.common, &t.uncommon, &t.rare]
            .into_iter()
            .chain((!t.advanced.is_empty()).then_some(&t.advanced))
        {
            if pool.is_empty() || pool.iter().any(|id| book.good(id).is_err()) {
                return Err(format!("invalid treasure table {}", f.id));
            }
        }
    }
    for g in &book.gear {
        let valid = match g.effect {
            Equipment::Weapon { .. } => g.element.is_some(),
            Equipment::Shield(n) => (1..=5).contains(&n),
            Equipment::Light(n) | Equipment::Medium(n) | Equipment::Heavy(n) => {
                (10..=20).contains(&n)
            }
        };
        let slot = match g.effect {
            Equipment::Weapon { .. } => Slot::Main,
            Equipment::Shield(_) => Slot::Off,
            _ => Slot::Body,
        };
        if !valid || book.good(&g.id).ok().and_then(|d| d.slot) != Some(slot) {
            return Err(format!("invalid equipment {}", g.id));
        }
    }
    for p in &creation.packages {
        if book
            .gear
            .iter()
            .filter(|g| p.items.contains(&g.id) && matches!(g.effect, Equipment::Weapon { .. }))
            .count()
            != 1
        {
            return Err(format!("expected one weapon for {}", p.id));
        }
    }
    Ok(())
}
