//! Validate the current snapshot before resolving catalogue references.
use super::*;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Saved {
    story: dialogue::Knowledge,
    inventory: Inventory,
    record: ExpeditionRecord,
    company: Option<Household>,
    version: u32,
    release: u32,
    hero: Hero,
    context: Context,
    board: Board,
    pack: Vec<String>,
    gold: u64,
    xp: u64,
    seconds: u64,
    opportunities: Stream,
}

impl TryFrom<Saved> for Game {
    type Error = &'static str;
    fn try_from(saved: Saved) -> Result<Self, Self::Error> {
        let Saved {
            version,
            release,
            hero,
            context,
            board,
            inventory,
            record,
            company,
            pack,
            gold,
            xp,
            seconds,
            opportunities,
            story,
        } = saved;
        if version != Self::SAVE_VERSION {
            return Err("incompatible adventure snapshot");
        }
        if let Some(team) = &company {
            let mut roster = crate::Company::new(team.company.founder());
            for member in &team.members {
                roster
                    .add(member.id)
                    .map_err(|_| "invalid company roster")?;
            }
            roster
                .deploy(team.company.active())
                .map_err(|_| "invalid deployment")?;
            if roster != team.company
                || team.candidates.iter().enumerate().any(|(i, m)| {
                    roster.roster().contains(&m.id)
                        || team.candidates[..i].iter().any(|other| other.id == m.id)
                })
            {
                return Err("invalid companion identities");
            }
        }
        if let Context::Dungeon(run) = &context {
            let challenge = run.challenge();
            if !challenge.valid()
                || run
                    .encounter
                    .iter()
                    .map(Box::as_ref)
                    .chain(run.groups.iter().filter_map(|g| g.suspended.as_deref()))
                    .any(|battle| !battle.matches_challenge(challenge))
            {
                return Err("invalid expedition challenge");
            }
        }
        if board
            .entries
            .iter()
            .any(|e| !(1..=20).contains(&e.spec.level) || e.spec.threat > 5)
            || board.entries.len() > Release::MAX_OFFERS as usize
            || board
                .entries
                .iter()
                .enumerate()
                .any(|(i, e)| e.id >= board.next || board.entries[..i].iter().any(|v| v.id == e.id))
        {
            return Err("invalid board identities");
        }
        Ok(Game {
            version,
            release,
            hero,
            context,
            board,
            inventory,
            record,
            company,
            pack,
            gold,
            xp,
            seconds,
            opportunities,
            story,
        })
    }
}
