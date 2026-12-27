//! Private recruits have their own identity and bound starting kit. Their
//! random stream never consumes an offer, check or encounter draw.
use super::*;
use crate::{
    CharacterId, CompanionId, Company,
    content::Definitions,
    creation::{Actor, Grant},
};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RecruitmentPolicy {
    fee: u16,
    groups: Vec<Vec<String>>,
    temperaments: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
struct Template {
    build: crate::creation::Build,
    race: String,
    actor: Actor,
    grants: Vec<Grant>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Recruitment {
    policy: RecruitmentPolicy,
    builds: Vec<Template>,
    names: std::collections::BTreeMap<String, Vec<String>>,
}
impl Recruitment {
    pub fn build(policy: RecruitmentPolicy, data: &Definitions) -> Result<Self, Error> {
        let classes: Vec<_> = policy.groups.iter().flatten().collect();
        if policy.groups.is_empty() {
            return Ok(Self {
                policy,
                builds: Vec::new(),
                names: Default::default(),
            });
        }
        if !(1..=1000).contains(&policy.fee)
            || policy.groups.len() > tactics::MAX_CANDIDATES
            || policy.groups.iter().any(Vec::is_empty)
            || classes.len() > data.classes.len()
            || classes.iter().enumerate().any(|(i, id)| {
                classes[..i].contains(id) || !data.classes.iter().any(|c| &c.id == *id)
            })
            || !(1..=32).contains(&policy.temperaments.len())
            || policy
                .temperaments
                .iter()
                .any(|s| s.trim().is_empty() || s.len() > 24 || s.chars().any(char::is_control))
        {
            return Err(Error::InvalidDefinition);
        }
        let mut builds = vec![];
        let mut pools = std::collections::BTreeMap::new();
        for race in &data.races {
            let names: Vec<_> = data
                .suggestions(&race.id, 0)
                .map_err(|_| Error::InvalidDefinition)?
                .collect();
            for class in data.classes.iter().filter(|c| classes.contains(&&c.id)) {
                let build = data
                    .recommend(&race.id, &class.id, None)
                    .map_err(|_| Error::InvalidDefinition)?;
                let (actor, grants) = data.resolve(&build).map_err(|_| Error::InvalidDefinition)?;
                builds.push(Template {
                    race: race.display_name.clone(),
                    build,
                    actor,
                    grants,
                });
            }
            pools.insert(race.id.clone(), names);
        }
        Ok(Self {
            policy,
            builds,
            names: pools,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Member {
    pub build: crate::creation::Build,
    pub id: CompanionId,
    pub name: String,
    pub race: String,
    pub temperament: String,
    pub hero: Hero,
    pub actor: Actor,
    pub kit: Inventory,
    pub back: bool,
    pub xp: u64,
}
impl Member {
    pub fn key(&self) -> u64 {
        self.id.0.get()
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Household {
    pub founder: CharacterId,
    pub company: Company,
    pub candidates: Vec<Member>,
    pub members: Vec<Member>,
    pub founder_back: bool,
    hired: bool,
    next: u64,
    stream: Stream,
}
impl Household {
    pub fn fee(&self, book: &Book) -> Result<u16, Error> {
        let definitions = &book.recruitment;
        Ok(if self.hired {
            definitions.policy.fee
        } else {
            0
        })
    }
    pub fn active(&self) -> impl Iterator<Item = &Member> {
        self.company
            .active()
            .iter()
            .filter_map(|id| self.members.iter().find(|m| m.id == *id))
    }
    pub(super) fn refresh(&mut self, b: &Book, xp: u64) -> Result<(), Error> {
        let defs = &b.recruitment;
        self.candidates.clear();
        for (i, group) in defs.policy.groups.iter().enumerate() {
            let class = &group[self.stream.index(group.len())];
            let pool: Vec<_> = defs
                .builds
                .iter()
                .filter(|t| &t.build.class == class)
                .collect();
            if pool.is_empty() {
                return Err(Error::InvalidDefinition);
            }
            // A race can have a small or shared name pool. Visit every eligible
            // template before concluding there is no legal recruit.
            let first = self.stream.index(pool.len());
            let (t, name) = pool
                .iter()
                .cycle()
                .skip(first)
                .take(pool.len())
                .find_map(|&t| {
                    let names = defs
                        .names
                        .get(&t.build.race)
                        .filter(|names| !names.is_empty())?;
                    let start = self.stream.index(names.len());
                    names
                        .iter()
                        .cycle()
                        .skip(start)
                        .take(names.len())
                        .find(|name| {
                            !self
                                .members
                                .iter()
                                .chain(&self.candidates)
                                .any(|m| m.name.eq_ignore_ascii_case(name))
                        })
                        .map(|name| (t, name))
                })
                .ok_or(Error::InvalidDefinition)?;
            let discipline = b
                .classes
                .iter()
                .find(|c| &c.id == class)
                .ok_or(Error::InvalidDefinition)?;
            let hero = Hero::initialize(&t.actor, &t.grants, 1, discipline, b)?;
            let mut kit = Inventory::starting(
                b,
                &t.grants.iter().map(|g| g.item.clone()).collect::<Vec<_>>(),
                &hero,
            )?;
            // Personal keys cannot alias founder allocations. Personal gear
            // never leaves the recruit, including after dismissal.
            kit.bind();
            let mut hero = hero;
            let xp = b.progression.floor(xp);
            // Catch up automatically until the first player decision.
            let p = &b.progression;
            while p.next(&hero).is_some_and(|n| u64::from(n) <= xp) && !p.decision(hero.level + 1) {
                p.raise(&mut hero, 0, b)?;
            }
            hero.origin = b.guide.background(&t.build);
            kit.apply(b, &mut hero)?;
            let id = CompanionId(self.next.try_into().map_err(|_| Error::Limit)?);
            self.next = self.next.checked_add(1).ok_or(Error::Limit)?;
            let traits = &defs.policy.temperaments;
            self.candidates.push(Member {
                build: t.build.clone(),
                id,
                name: name.clone(),
                race: t.race.clone(),
                temperament: traits[self.stream.index(traits.len())].clone(),
                actor: t.actor.clone(),
                hero,
                kit,
                back: i != 0,
                xp,
            });
        }
        Ok(())
    }
    pub(super) fn award(&mut self, xp: u32, floor: u64) -> Result<(), Error> {
        for member in &mut self.members {
            let share = if self.company.active().contains(&member.id) {
                xp
            } else {
                xp / 2
            };
            member.xp = member
                .xp
                .checked_add(u64::from(share))
                .ok_or(Error::Limit)?
                .max(floor);
        }
        Ok(())
    }
}
impl Game {
    pub fn initialize_company(&mut self, b: &Book, founder: CharacterId) -> Result<(), Error> {
        if let Some(team) = &self.company {
            return if team.founder == founder {
                Ok(())
            } else {
                Err(Error::Unavailable)
            };
        }
        if self.context != Context::Home {
            return Ok(());
        }
        let mut stream = Stream::new(self.opportunities.seed() ^ founder.0.get());
        let next = 1 + (stream.fork().seed() >> 12);
        let mut team = Household {
            founder,
            company: Company::new(),
            members: vec![],
            candidates: vec![],
            founder_back: false,
            hired: false,
            next,
            stream,
        };
        team.refresh(b, self.xp)?;
        self.company = Some(team);
        Ok(())
    }
    pub fn field_management(&self) -> bool {
        matches!(&self.context,Context::Dungeon(r) if r.encounter.is_none() && self.hero.hp>0)
    }
    pub fn can_outfit(&self, key: u64) -> bool {
        self.context == Context::Home
            || self.field_management()
                && self
                    .company
                    .as_ref()
                    .is_some_and(|t| t.active().any(|m| m.key() == key))
    }
    pub(super) fn manage_company(&mut self, b: &Book, action: CompanyAction) -> Result<(), Error> {
        use CompanyAction::*;
        if self.context != Context::Home
            && !(self.field_management() && matches!(action,Rank(k) if k==0 || self.can_outfit(k)))
        {
            return Err(Error::Unavailable);
        }
        let team = self.company.as_mut().ok_or(Error::Unavailable)?;
        let mut active = team.company.active().to_vec();
        let index = |key| {
            team.members
                .iter()
                .position(|m| m.key() == key)
                .ok_or(Error::Unavailable)
        };
        match action {
            Advance(key, level, choice) => return self.advance_member(b, key, level, choice),
            Hire(key, fee) => {
                if team.fee(b)? != fee {
                    return Err(Error::Unavailable);
                }
                let n = team
                    .candidates
                    .iter()
                    .position(|m| m.key() == key)
                    .ok_or(Error::Unavailable)?;
                let m = team.candidates.remove(n);
                team.company.add(m.id).map_err(|_| Error::Limit)?;
                self.gold = self
                    .gold
                    .checked_sub(u64::from(fee))
                    .ok_or(Error::Exhausted)?;
                if active.len() < 3 {
                    active.push(m.id)
                }
                team.members.push(m);
                team.hired = true;
            }
            Dismiss(key) => {
                let m = team.members.remove(index(key)?);
                self.inventory.reclaim(m.kit);
                team.company.dismiss(m.id).map_err(|_| Error::Unavailable)?;
                active.retain(|id| *id != m.id);
            }
            Reserve(key) => {
                let id = team.members[index(key)?].id;
                if !active.contains(&id) {
                    return Err(Error::Unavailable);
                }
                active.retain(|v| *v != id)
            }
            Deploy(key) => active.push(team.members[index(key)?].id),
            Rank(0) => team.founder_back = !team.founder_back,
            Rank(key) => {
                let n = index(key)?;
                team.members[n].back = !team.members[n].back
            }
            Swap(old, new) => {
                let a = active
                    .iter()
                    .position(|v| v.0.get() == old)
                    .ok_or(Error::Unavailable)?;
                if old == new {
                    return Err(Error::Unavailable);
                }
                if let Some(z) = active.iter().position(|v| v.0.get() == new) {
                    active.swap(a, z)
                } else {
                    active[a] = team.members[index(new)?].id
                }
            }
        }
        team.company
            .deploy(&active)
            .map_err(|_| Error::Unavailable)?;
        if matches!(action, Dismiss(_)) && self.load(b)? > self.capacity() {
            return Err(Error::Limit);
        }
        Ok(())
    }
}
