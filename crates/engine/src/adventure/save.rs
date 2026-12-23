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
        if version != Self::SAVE_VERSION
            || (!matches!(context, Context::Home) && !board.entries.is_empty())
        {
            return Err("incompatible adventure snapshot");
        }
        if let Context::Dungeon(run) = &context {
            let challenge = run.challenge();
            if run
                .agreed_bonus
                .is_some_and(|n| n > 300 || run.spec.contract().is_some())
                || !challenge.valid()
                || run.patrol_history.len() > run.rooms.len()
                || run
                    .patrol_history
                    .iter()
                    .any(|ids| ids.is_empty() || ids.len() > 4 || !ids.is_sorted())
                || run
                    .encounter
                    .iter()
                    .map(Box::as_ref)
                    .chain(&run.escaped)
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
