//! The private board belongs to the company. Its identities survive ordering,
//! rest and reconnect. Only a resolved expedition replaces the collection.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Service {
    Board,
    Rest,
    Sheet,
    Inventory,
}

impl Location {
    pub fn services(&self) -> &'static [Service] {
        &[
            Service::Board,
            Service::Rest,
            Service::Sheet,
            Service::Inventory,
        ]
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: u32,
    pub spec: Offer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    next: u32,
    pub entries: Vec<Opportunity>,
}

impl Board {
    pub(super) fn from_offers(offers: impl IntoIterator<Item = Offer>, start: u32) -> Self {
        let mut next = start;
        let entries = offers
            .into_iter()
            .map(|spec| {
                let id = next;
                next += 1;
                Opportunity { id, spec }
            })
            .collect();
        Self { next, entries }
    }

    pub(super) fn generate(rng: &mut Stream, book: &Book, start: u32) -> Self {
        let tiers = &book.release.board_tiers;
        let mut families: Vec<_> = book.families.iter().collect();
        let offset = rng.index(families.len());
        families.rotate_left(offset);
        let first_size = rng.index(book.release.sizes.len());
        let mut board = Self::from_offers(
            tiers.iter().enumerate().map(|(i, &threat)| {
                let f = families[i % families.len()];
                let [min, max] = book.release.sizes
                    [(first_size + i + i / families.len()) % book.release.sizes.len()];
                Offer {
                    case: None,
                    case_only: false,
                    followup: false,
                    seed: rng.fork().seed(),
                    family: f.id.clone(),
                    name: f.names[(i / families.len() + offset) % f.names.len()].clone(),
                    size: min + rng.index(usize::from(max - min + 1)) as u8,
                    threat,
                    bounty: 10 + u16::from(threat) * 8,
                }
            }),
            start,
        );
        Director::new(book).issue(&mut board, &[]);
        board
    }
}

impl Game {
    pub fn board(&self) -> Option<&[Opportunity]> {
        matches!(self.context, Context::Home).then_some(self.board.entries.as_slice())
    }

    pub(super) fn return_home(&mut self, book: &Book) -> Result<(), Error> {
        self.board
            .next
            .checked_add(Release::MAX_OFFERS)
            .ok_or(Error::Limit)?;
        self.release = book.release.version;
        self.board = Board::generate(&mut self.opportunities, book, self.board.next);
        // Set the challenge once at issue. Reopening a board never changes a contract.
        {
            let shift = u8::from(self.hero.level >= 10) + u8::from(self.hero.level >= 15);
            for entry in &mut self.board.entries {
                let offer = &mut entry.spec;
                offer.threat = offer
                    .threat
                    .checked_add(shift)
                    .filter(|v| *v <= 5)
                    .ok_or(Error::InvalidDefinition)?;
                if offer.threat > 3 {
                    offer.size = offer.size.max(15);
                    offer.bounty = if offer.threat == 4 { 56 } else { 80 };
                } else {
                    offer.bounty = 10 + u16::from(offer.threat) * 8;
                }
            }
        }
        let inv = &mut self.inventory;
        if let Context::Dungeon(run) = &self.context
            && let Some(id) = &run.spec.case
        {
            inv.recent.insert(0, id.clone());
            inv.recent.truncate(Director::new(book).memory());
        }
        Director::new(book).issue(&mut self.board, &inv.recent);
        self.context = Context::Home;
        Ok(())
    }
}

impl Release {
    // Bound work and the serialized public projection, independently of layout.
    pub const MAX_OFFERS: u32 = 24;
}

#[derive(Deserialize)]
pub(super) struct Saved {
    inventory: Inventory,
    company: Option<Household>,
    version: u32,
    release: u32,
    home: String,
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
            home,
            hero,
            context,
            board,
            inventory,
            company,
            pack,
            gold,
            xp,
            seconds,
            opportunities,
        } = saved;
        if version != 3 || (!matches!(context, Context::Home) && !board.entries.is_empty()) {
            return Err("incompatible adventure snapshot");
        }
        if board.entries.len() > Release::MAX_OFFERS as usize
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
            home,
            hero,
            context,
            board,
            inventory,
            company,
            pack,
            gold,
            xp,
            seconds,
            opportunities,
        })
    }
}
