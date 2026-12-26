//! The private board belongs to the company. Its identities survive ordering,
//! rest and reconnect. Only a resolved expedition replaces the collection.
use super::*;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opportunity {
    pub id: u32,
    pub spec: Offer,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Board {
    pub(super) next: u32,
    pub entries: Vec<Opportunity>,
}

impl Board {
    fn from_offers(offers: impl IntoIterator<Item = Offer>, start: u32) -> Self {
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

    pub(super) fn generate(
        rng: &mut Stream,
        book: &Book,
        start: u32,
        level: u8,
        recent: &[String],
    ) -> Self {
        let tiers = &book.release.board_tiers;
        let mut families: Vec<_> = book.families.iter().collect();
        let offset = rng.index(families.len());
        families.rotate_left(offset);
        let first_size = rng.index(book.release.sizes.len());
        let mut board = Self::from_offers(
            tiers.iter().enumerate().map(|(i, &base)| {
                let f = families[i % families.len()];
                let band = (first_size + i + i / families.len()) % book.release.sizes.len();
                let seed = rng.fork().seed();
                let (size, threat) = book.release.scale_visit(rng, band, base, level);
                Offer {
                    quest: None,
                    level: level
                        .saturating_add_signed(book.director.level_offsets[usize::from(base)])
                        .clamp(1, 20),
                    seed,
                    family: f.id.clone(),
                    name: f.names[(i / families.len() + offset) % f.names.len()].clone(),
                    size,
                    threat,
                }
            }),
            start,
        );
        Director::new(book).offer_quests(&mut board, recent);
        board
    }
}

impl Game {
    /// Direct access does not depend on a posting or on accepting a quest.
    /// A visit consumes a fresh seed on departure, never during inspection.
    pub fn destinations(&self, book: &Book) -> Vec<Opportunity> {
        if !matches!(self.context, Context::Home) {
            return vec![];
        }
        let mut preview = self.opportunities;
        let visit = preview.fork();
        book.families
            .iter()
            .enumerate()
            .filter_map(|(i, f)| {
                // Key each visit by family, independently of catalogue order
                // and the terms or position of any posting.
                let mut rng = f.id.bytes().fold(visit, |stream, byte| {
                    Stream::new(stream.seed() ^ u64::from(byte)).fork()
                });
                let band = rng.index(book.release.sizes.len());
                let base = rng.index(book.director.level_offsets.len()) as u8;
                let (size, threat) =
                    book.release
                        .scale_visit(&mut rng, band, base, self.hero.level);
                Some(Opportunity {
                    id: self
                        .board
                        .next
                        .checked_add(Release::SOURCE_IDS + i as u32)?,
                    spec: Offer {
                        family: f.id.clone(),
                        name: f.names[rng.index(f.names.len())].clone(),
                        level: self.hero.level,
                        threat,
                        size,
                        seed: rng.fork().seed(),
                        quest: None,
                    },
                })
            })
            .collect()
    }

    pub fn board(&self) -> Option<&[Opportunity]> {
        matches!(self.context, Context::Home).then_some(self.board.entries.as_slice())
    }

    pub(super) fn return_home(&mut self, book: &Book) -> Result<(), Error> {
        // Reserve stable IDs for postings derived from this board, even if
        // the company never opened them.
        let start = self
            .board
            .next
            .checked_add(Release::SOURCE_IDS + book.families.len() as u32)
            .ok_or(Error::Limit)?;
        start
            .checked_add(Release::MAX_OFFERS + Release::SOURCE_IDS)
            .ok_or(Error::Limit)?;
        self.board = Board::generate(
            &mut self.opportunities,
            book,
            start,
            self.hero.level,
            &self.record.recent,
        );
        self.context = Context::Home;
        Ok(())
    }
}

impl Release {
    fn scale_visit(&self, rng: &mut Stream, band: usize, base: u8, level: u8) -> (u8, u8) {
        let shift = u8::from(level >= 10) + u8::from(level >= 15);
        let threat = if base >= 2 { base + shift } else { base };
        let [min, max] = self.sizes[band];
        let size = min + rng.index(usize::from(max - min + 1)) as u8;
        (if threat > 3 { size.max(15) } else { size }, threat)
    }

    // Bound work and the serialized public projection, independently of layout.
    pub const SOURCE_IDS: u32 = 1024;
    pub const MAX_OFFERS: u32 = 24;
}

impl Offer {
    pub fn has_quest(&self) -> bool {
        self.quest.is_some()
    }
    pub(super) fn base_bounty(threat: u8) -> u16 {
        match threat {
            4 => 56,
            5 => 80,
            _ => 10 + u16::from(threat) * 8,
        }
    }
}
