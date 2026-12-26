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
                    sites: vec![],
                    inhabitants: vec![],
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
        for entry in &mut board.entries {
            entry.spec.select_group(book);
        }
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
                // Stable within the pinned family order, independent of spelling.
                let mut rng = Stream::new(visit.seed() ^ i as u64).fork();
                let band = rng.index(book.release.sizes.len());
                let base = rng.index(book.director.level_offsets.len()) as u8;
                let (size, threat) =
                    book.release
                        .scale_visit(&mut rng, band, base, self.hero.level);
                let mut entry = Opportunity {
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
                        sites: vec![],
                        inhabitants: vec![],
                    },
                };
                entry.spec.select_group(book);
                entry.spec.populate_sites(&book.sites);
                Some(entry)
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
    /// Resolve population independently of the optional work it can support.
    pub(in crate::adventure) fn select_group(&mut self, book: &Book) {
        let mut rng = Stream::new(self.seed ^ 0xe14c);
        let Some(f) = self.definition(book) else {
            return;
        };
        self.draw_inhabitants(f, book.forces(), &mut rng);
    }
    pub(super) fn draw_inhabitants(&mut self, f: &Family, forces: Forces<'_>, rng: &mut Stream) {
        self.inhabitants.clear();
        if f.inhabitants.is_empty() || rng.index(6) == 0 {
            return;
        }
        let count = (1 + usize::from(self.threat) + usize::from(self.size.saturating_sub(5)) / 8)
            .min(usize::from(self.size.saturating_sub(3)));
        for _ in 0..count {
            let Ok(id) = forces.inhabitant(self, f, rng, |id| {
                self.inhabitants.iter().filter(|other| *other == id).count()
            }) else {
                break;
            };
            self.inhabitants.push(id);
        }
    }
    pub fn requires_group(&self, lead: &str) -> bool {
        self.quest.as_ref().is_some_and(|q| {
            q.conditions()
                .any(|c| matches!(c,Condition::Defeated(id)|Condition::Peace(id) if id==lead))
        })
    }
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
