//! Replay format v1. Streams use SplitMix64 with explicit wrapping arithmetic.
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Stream(u64);
impl Stream {
    pub(crate) fn seed(self) -> u64 {
        self.0
    }
    pub fn new(seed: u64) -> Self {
        Self(seed)
    }
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
        z ^ (z >> 31)
    }
    pub fn fork(&mut self) -> Self {
        Self(self.next())
    }
    pub(crate) fn index(&mut self, count: usize) -> usize {
        // Multiply high maps a full word to the requested range in one draw.
        ((u128::from(self.next()) * count as u128) >> 64) as usize
    }
    /// Consume exactly one draw for a nonempty, positive weight total.
    pub(crate) fn weighted<'a, T>(
        &mut self,
        pool: &'a [T],
        weight: impl Fn(&T) -> usize,
    ) -> Option<&'a T> {
        let total = pool
            .iter()
            .try_fold(0usize, |n, t| n.checked_add(weight(t)))?;
        if total == 0 {
            return None;
        }
        let mut draw = self.index(total);
        pool.iter().find(|t| {
            let n = weight(t);
            if draw < n {
                true
            } else {
                draw -= n;
                false
            }
        })
    }
    pub fn roll(&mut self, die: Die) -> i16 {
        1 + self.index(die as usize) as i16
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Die {
    D4 = 4,
    D6 = 6,
    D8 = 8,
    D10 = 10,
    D12 = 12,
    D20 = 20,
    D100 = 100,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Dice {
    components: Vec<(u8, Die)>,
    flat: i16,
}
#[derive(Debug, PartialEq, Eq)]
pub enum InvalidDice {
    Syntax,
    Limit,
}

impl std::str::FromStr for Dice {
    type Err = InvalidDice;
    /// One to eight positive dice terms, at most 32 dice, optional final signed constant.
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        use InvalidDice::*;
        if input.len() > 80 {
            return Err(Limit);
        }
        let mut components = Vec::new();
        let mut total = 0u16;
        let mut rest = input;
        let mut flat = 0;
        loop {
            let (count, tail) = rest.split_once('d').ok_or(Syntax)?;
            if !count.bytes().all(|b| b.is_ascii_digit()) {
                return Err(Syntax);
            }
            let n = if count.is_empty() {
                1
            } else {
                count.parse::<u8>().map_err(|_| Limit)?
            };
            total += u16::from(n);
            if n == 0 || total > 32 || components.len() == 8 {
                return Err(Limit);
            }
            let (sides, next) = tail.split_at(tail.find(['+', '-']).unwrap_or(tail.len()));
            let die = match sides {
                "4" => Die::D4,
                "6" => Die::D6,
                "8" => Die::D8,
                "10" => Die::D10,
                "12" => Die::D12,
                "20" => Die::D20,
                "100" => Die::D100,
                _ => return Err(Syntax),
            };
            components.push((n, die));
            if next.is_empty() {
                break;
            }
            if next.contains('d') {
                rest = next.strip_prefix('+').ok_or(Syntax)?;
            } else {
                flat = next.parse::<i16>().map_err(|_| Syntax)?;
                if !(-1000..=1000).contains(&flat) {
                    return Err(Limit);
                }
                break;
            }
        }
        Ok(Self { components, flat })
    }
}
impl Dice {
    pub fn range(&self) -> [i16; 2] {
        self.components
            .iter()
            .fold([self.flat; 2], |[lo, hi], &(n, die)| {
                [lo + i16::from(n), hi + i16::from(n) * die as i16]
            })
    }
    pub(crate) fn single(die: Die) -> Self {
        Self {
            components: vec![(1, die)],
            flat: 0,
        }
    }
    /// At most 64 d100 plus 1000 even on a critical.
    pub fn roll(&self, rng: &mut Stream, critical: bool) -> i16 {
        let mut result = self.flat;
        for &(n, die) in &self.components {
            for _ in 0..n * (1 + u8::from(critical)) {
                result += rng.roll(die)
            }
        }
        result
    }
}
pub fn proficiency(level: u8) -> Option<i16> {
    (1..=crate::LEVEL_CAP)
        .contains(&level)
        .then(|| 2 + i16::from((level - 1) / 4))
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Edge {
    pub advantage: bool,
    pub disadvantage: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roll {
    pub first: i16,
    pub second: Option<i16>,
    pub kept: i16,
    pub bonus: i16,
    pub target: i16,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Degree {
    Severe,
    Failure,
    Success,
    Exceptional,
}

impl Edge {
    pub fn check(self, rng: &mut Stream, bonus: i16, target: i16) -> Roll {
        let first = rng.roll(Die::D20);
        let second = (self.advantage != self.disadvantage).then(|| rng.roll(Die::D20));
        self.resolve(first, second, bonus, target)
    }

    /// Exact hit probability in basis points. Enumeration is independent of all RNG streams.
    pub fn attack_chance(self, bonus: i16, target: i16) -> u16 {
        let mut successes = 0;
        for first in 1..=20 {
            if self.advantage == self.disadvantage {
                if self.resolve(first, None, bonus, target).hits() {
                    successes += 500
                }
            } else {
                for second in 1..=20 {
                    if self.resolve(first, Some(second), bonus, target).hits() {
                        successes += 25
                    }
                }
            }
        }
        successes
    }
    fn resolve(self, first: i16, second: Option<i16>, bonus: i16, target: i16) -> Roll {
        let kept = match second {
            None => first,
            Some(n) if self.advantage => first.max(n),
            Some(n) => first.min(n),
        };
        Roll {
            first,
            second,
            kept,
            bonus,
            target,
        }
    }
}
impl Roll {
    fn margin(self) -> i32 {
        i32::from(self.kept) + i32::from(self.bonus) - i32::from(self.target)
    }
    pub fn hits(self) -> bool {
        self.kept == 20 || (self.kept != 1 && self.margin() >= 0)
    }
    pub fn degree(self, natural_shift: bool) -> Degree {
        use Degree::*;
        let base = match self.margin() {
            ..=-10 => 0,
            -9..=-1 => 1,
            0..=9 => 2,
            _ => 3,
        };
        let shift = match (natural_shift, self.kept) {
            (true, 1) => -1,
            (true, 20) => 1,
            _ => 0,
        };
        match base + shift {
            ..=0 => Severe,
            1 => Failure,
            2 => Success,
            _ => Exceptional,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    proptest::proptest! {
        #[test]
        fn weighted_draws_do_not_cross_streams(
            seed in 0..u64::MAX,
            weights in proptest::collection::vec(0u8..=120,0..40),
            extra in 0..100usize
        ){
            use proptest::prelude::*;
            let mut root=Stream::new(seed);
            let mut cosmetic=root.fork();
            let mut selection=root.fork();
            let checks=root.fork();
            let mut replay=selection;
            for _ in 0..extra { cosmetic.roll(Die::D20); }
            let draw=selection.weighted(&weights,|v|usize::from(*v));
            prop_assert_eq!(draw.is_some(),weights.iter().any(|w|*w>0));
            prop_assert!(draw.is_none_or(|w| *w>0));
            prop_assert_eq!(draw,replay.weighted(&weights,|v|usize::from(*v)));
            prop_assert_eq!(selection,replay);
            let mut original=Stream::new(seed);
            original.fork();
            original.fork();
            prop_assert_eq!(checks,original.fork());
        }
    }
    #[test]
    fn limits_and_replay() {
        for bad in [
            "",
            "d3",
            "d6+",
            "0d4",
            "33d6",
            "d8-d6",
            "2d4+99999",
            "d6+1+2",
            "d6+2d6+1001",
            "d4;exit",
            "9999999999999d6",
        ] {
            assert!(bad.parse::<Dice>().is_err(), "{bad}");
        }
        let mut rng = Stream::new(0);
        assert_eq!(rng.next(), 0xe220a8397b1dcdaf);
        let mut expected = rng;
        let rolled = "2d6+d4-3".parse::<Dice>().unwrap().roll(&mut rng, true);
        assert_eq!(
            rolled,
            (0..4).map(|_| expected.roll(Die::D6)).sum::<i16>()
                + expected.roll(Die::D4)
                + expected.roll(Die::D4)
                - 3
        );
        assert_eq!(rng, expected);
    }
    #[test]
    fn odds_use_natural_rolls_and_cancellation() {
        let normal = Edge::default();
        assert_eq!(normal.attack_chance(0, 11), 5000);
        assert_eq!(normal.attack_chance(-100, 11), 500);
        assert_eq!(normal.attack_chance(100, 11), 9500);
        assert_eq!(
            Edge {
                advantage: true,
                disadvantage: true
            }
            .attack_chance(0, 11),
            5000
        );
        assert_eq!(
            Edge {
                advantage: true,
                ..normal
            }
            .attack_chance(0, 11),
            7500
        );
        assert_eq!(
            Edge {
                disadvantage: true,
                ..normal
            }
            .attack_chance(0, 11),
            2500
        );
    }
    #[test]
    fn boundaries() {
        assert_eq!(
            [0, 1, 4, 5, 9, 13, 17, 20, 21].map(proficiency),
            [
                None,
                Some(2),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(6),
                Some(6),
                None
            ]
        );
        let mut rng = Stream::new(4);
        let roll = Edge {
            advantage: true,
            disadvantage: true,
        }
        .check(&mut rng, 0, 15);
        assert!(roll.second.is_none());
        use Degree::*;
        assert_eq!(
            [5, 6, 14, 15, 25].map(|kept| Roll { kept, ..roll }.degree(false)),
            [Severe, Failure, Failure, Success, Exceptional]
        );
        assert!(
            Roll {
                kept: 20,
                target: 100,
                ..roll
            }
            .hits()
        );
        assert!(
            !Roll {
                kept: 1,
                target: 1,
                ..roll
            }
            .hits()
        );
        assert_eq!(Roll { kept: 20, ..roll }.degree(true), Exceptional);
    }
}
