use super::*;
use engine::{
    adventure::*,
    combat::*,
    resolution::{Dice, Die},
};

/// Separate version boundary so P3 snapshots remain byte-for-byte compatible.
pub fn load_play(root: impl AsRef<Path>, creation: &Definitions) -> Result<Book, String> {
    let root = root.as_ref().join("play");
    let release: Release = read(&root.join("release.json"))?;
    let mut origins = Origins::default();
    macro_rules! list {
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
    let book = Book {
        tonics: list!("loot", Tonic),
        locations: list!("locations", Location),
        release,
        classes: list!("disciplines", Discipline),
        gear: list!("gear", Gear),
        enemies: list!("enemies", Enemy),
        rooms: list!("rooms", Fragment),
        features: list!("features", Fragment),
    };
    validate(&book, creation).map_err(|e| format!("{}: {e}", root.display()))?;
    Ok(book)
}
fn label(s: &str) -> bool {
    (1..=120).contains(&s.len()) && s.trim() == s && !s.chars().any(char::is_control)
}
fn validate(book: &Book, creation: &Definitions) -> Result<(), String> {
    let r = &book.release;
    if !book.locations.iter().any(|l| l.id == r.starting_location)
        || book
            .locations
            .iter()
            .any(|l| !label(&l.name) || !label(&l.description))
        || r.board_tiers.as_ref().is_some_and(|tiers| {
            !(1..=Release::MAX_OFFERS as usize).contains(&tiers.len())
                || tiers.iter().any(|t| *t > 3)
        })
        || r.version != 1
        || r.creation_version != creation.version
        || !label(&r.theme)
        || book.rooms.len() < 8
        || r.inhabitants.is_empty()
        || r.inhabitants.contains(&r.boss)
        || !r
            .inhabitants
            .iter()
            .chain([&r.boss])
            .all(|id| book.enemies.iter().any(|e| e.id == *id))
    {
        return Err("invalid release, room count or creature references".into());
    }
    for t in &book.tonics {
        if !label(&t.name) || t.healing == 0 {
            return Err(format!("invalid tonic {}", t.id));
        }
    }
    for f in book.rooms.iter().chain(&book.features) {
        if !label(&f.text) {
            return Err(format!("invalid fragment {}", f.id));
        }
    }
    for e in &book.enemies {
        if !label(&e.name)
            || !(1..=1000).contains(&e.hp)
            || !(1..=30).contains(&e.ac)
            || !(1..=30).contains(&e.dexterity)
            || !(-10..=20).contains(&e.attack)
            || e.weight == 0
            || e.charge_every.is_some_and(|n| n < 2)
            || e.damage.parse::<Dice>().is_err()
        {
            return Err(format!("invalid enemy {}", e.id));
        }
    }
    for c in &book.classes {
        if !creation.classes.iter().any(|x| x.id == c.id)
            || !label(&c.ability)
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
    for g in &book.gear {
        let valid = match g.effect {
            Equipment::Weapon { .. } => true,
            Equipment::Shield(n) => (1..=5).contains(&n),
            Equipment::Light(n) | Equipment::Medium(n) | Equipment::Heavy(n) => {
                (10..=20).contains(&n)
            }
        };
        if !valid || !creation.items.iter().any(|i| i.id == g.id) {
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
