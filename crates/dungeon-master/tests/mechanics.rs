use dungeon_master::{
    composition::{Module, Reachable, compose, include},
    interaction::{Custody, Gate, Progress},
    population::{Attention, Behavior, Occupant, Snapshot},
    space::{Barrier, Connection},
};
use proptest::prelude::*;
use rpg::resolution::Stream;

fn passage(from: usize, to: usize) -> Connection {
    Connection {
        ends: [from, to],
        barrier: Barrier::Open,
        visible: true,
        audible: true,
    }
}

fn resident(room: usize, strength: u32, cautious: bool) -> Occupant {
    Occupant {
        home: room,
        location: room,
        hostile: false,
        attention: None,
        strength,
        active: true,
        behavior: Some(Behavior {
            hearing: 2,
            investigate: true,
            pursuit: 2,
            radius: 2,
            cautious,
        }),
    }
}

proptest! {
    #[test]
    fn a_signal_requires_an_audible_route_and_pursuit_requires_an_open_exit(
        link in 0usize..2, muted in any::<bool>(), noise in 0u8..=3,
        excluded in any::<bool>(), closed in any::<bool>(),
    ) {
        let mut paths = [passage(0, 1), passage(1, 2)];
        paths[link].audible = !muted;
        let mut group = resident(0, 2, false);
        let respond = |paths: &[Connection], group, noise| {
            Snapshot {
                rooms: 3, paths, groups: &[group], position: 2,
                excluded: if excluded { &[1] } else { &[] }, range: 2,
            }.responses(2, noise, |_, _| false).unwrap()[0]
        };
        let first = respond(&paths, group, noise);
        prop_assert_eq!(first.travel, None);
        let heard = noise >= 2 && !muted;
        prop_assert_eq!(first.attention, heard.then_some(Attention { room: 2, remaining: 2, pursuing: false }));

        // Close a passage after detection. The remembered destination stays put.
        group.attention = first.attention;
        if closed {
            paths[link].barrier = Barrier::Locked;
            prop_assert_eq!(respond(&paths, resident(0, 2, false), 2).attention, None);
        }
        let second = respond(&paths, group, 0);
        prop_assert_eq!(second.travel, (heard && !closed && !excluded).then_some(1));
        prop_assert_eq!(second.attention.map(|a| a.remaining), heard.then_some(1));
    }

    #[test]
    fn placement_compares_minimum_risk_among_shortest_routes(
        seed in any::<u64>(), left in 0usize..8, right in 0usize..8, direct in 0usize..8,
    ) {
        // Two shortest routes reach 3. Only the direct route counts for 4.
        // Room 5 is disconnected.
        let edges: [&[usize]; 6] = [&[1, 2, 4], &[3, 4], &[3], &[], &[], &[]];
        let risk = [0, left, right, 0, direct, 0];
        let survey = Reachable::survey(6, 0, |i| edges[i].iter().copied(), |i| risk[i]).unwrap();
        let mut rng = Stream::new(seed);
        let occupied = |i| match i { 3 => Some(1), 4 => Some(0), _ => None };
        let preferred = if 2 + left.min(right) > 1 + direct { 3 } else { 4 };
        prop_assert_eq!(survey.place(2, 10, occupied, &mut rng), Some(preferred));
        prop_assert_eq!(survey.place(2, 0, occupied, &mut rng), Some(4));
        let before = rng;
        prop_assert_eq!(survey.place(2, 10, |i| (i == 5).then_some(0), &mut rng), None);
        prop_assert_eq!(rng, before);
    }
}

#[test]
fn a_cautious_rival_withdraws_or_fights_when_cornered() {
    let mut paths = [passage(0, 1), passage(1, 2)];
    let mut rivals = [resident(1, 4, true), resident(1, 6, false)];
    let decide = |paths: &[Connection], groups: &[Occupant], opposed| {
        Snapshot {
            rooms: 3,
            paths,
            groups,
            position: 0,
            excluded: &[],
            range: 2,
        }
        .responses(0, 0, |_, _| opposed)
        .unwrap()
    };
    let response = decide(&paths, &rivals, true);
    assert_eq!(response[0].travel, Some(2));
    assert_eq!(response[0].opponent, None);
    // The second decision reads the same snapshot, before withdrawal.
    assert_eq!(response[1].opponent, Some(0));
    paths[1].barrier = Barrier::Closed;
    let trapped = decide(&paths, &rivals, true);
    assert_eq!(trapped[0].travel, None);
    assert_eq!(trapped[0].opponent, Some(1));
    assert_eq!(decide(&paths, &rivals, false)[0].opponent, None);
    rivals[1].active = false;
    assert_eq!(decide(&paths, &rivals, true)[0].opponent, None);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Part {
    key: u8,
    needs: &'static [u8],
    excludes: Option<u8>,
    weight: usize,
}

impl Module for Part {
    type Key = u8;

    fn key(&self) -> &u8 {
        &self.key
    }
    fn requires(&self) -> &[u8] {
        self.needs
    }
    fn compatible(&self, other: &Self) -> bool {
        self.excludes != Some(other.key)
    }
    fn weight(&self) -> usize {
        self.weight
    }
}

fn part(key: u8, needs: &'static [u8]) -> Part {
    Part {
        key,
        needs,
        excludes: None,
        weight: 1,
    }
}

#[test]
fn dependencies_are_unambiguous_acyclic_and_within_capacity() {
    let root = part(3, &[1, 2]);
    let a = part(1, &[0]);
    let b = part(2, &[0]);
    let base = part(0, &[]);
    let pool = [base, a, b];
    let selected = include(&pool, &[], &root, 4).unwrap();
    assert_eq!(selected.len(), 4);
    assert_eq!(selected[0], &base);
    assert_eq!(selected[3], &root);
    assert!(selected.contains(&&a) && selected.contains(&&b));
    assert!(include(&pool, &[], &root, 3).is_none());
    assert!(include(&[a, b], &[], &root, 4).is_none());
    assert!(include(&[base, base, a, b], &[], &root, 4).is_none());

    let cyclic = [part(0, &[2]), a, b];
    let mut rng = Stream::new(19);
    let before = rng;
    assert!(compose(&cyclic, Some(&root), 1, 8, |_| true, &mut rng).is_none());
    assert!(compose(&pool, Some(&root), 1, 8, |parts| parts.len() <= 3, &mut rng).is_none());
    assert_eq!(rng, before);
}

#[test]
fn custody_changes_which_successful_routes_depend_on_a_cause() {
    use Custody::{Held, InPlace};

    #[derive(Clone, Copy, PartialEq)]
    enum Method {
        Cut,
        Unclip,
    }

    let mut instances = [(Gate::Pending, InPlace); 2];
    let progress = |items: &[(Gate<Method>, Custody<u8>)]| {
        Progress::evaluate(
            &[],
            items,
            |(gate, owner)| gate.resolved() && *owner == Held(1),
            |(gate, _)| *gate == Gate::Resolved(Method::Cut),
        )
    };
    assert!(instances[0].0.resolve(Method::Cut));
    assert!(instances[0].1.transfer(InPlace, Held(1)));
    assert!(instances[1].0.resolve(Method::Unclip));
    assert!(progress(&instances).complete() && progress(&instances).dependent);

    assert!(instances[1].1.transfer(InPlace, Held(1)));
    assert!(progress(&instances).complete() && !progress(&instances).dependent);
    assert!(instances[1].1.transfer(Held(1), Held(2)));
    assert!(progress(&instances).complete() && progress(&instances).dependent);
    assert!(instances[0].1.transfer(Held(1), Held(2)));
    assert!(!progress(&instances).complete());
}

proptest! {
    #[test]
    fn a_shared_prerequisite_is_included_once_and_one_sided_exclusions_hold(
        seed in any::<u64>(), weight in 1usize..=25,
    ) {
        let pool = [
            Part { weight: 0, ..part(0, &[]) },
            Part { excludes: Some(2), weight, ..part(1, &[0]) },
            part(2, &[0]), part(3, &[0]),
        ];
        let draw = |rng: &mut Stream| compose(&pool, None, 4, 4, |_| true, rng).unwrap();
        let mut rng = Stream::new(seed);
        let mut replay = rng;
        let parts = draw(&mut rng);
        prop_assert_eq!(&parts, &draw(&mut replay));
        prop_assert_eq!(rng, replay);
        prop_assert_eq!(parts.len(), 3);
        prop_assert_eq!(parts[0], &pool[0]);
        prop_assert!(parts.contains(&&pool[3]));
        prop_assert_ne!(parts.contains(&&pool[1]), parts.contains(&&pool[2]));
    }

    #[test]
    fn only_the_first_resolution_and_current_owner_can_change_an_instance(
        changes in prop::collection::vec((0usize..2, any::<u8>(), 0u8..3, 0u8..3), 1..40),
    ) {
        let mut twins = [(Gate::Pending, Custody::InPlace); 2];
        let owner = |i| if i == 0 { Custody::InPlace } else { Custody::Held(i) };
        for (id, cause, from, to) in changes {
            let before = twins;
            let (gate, custody) = &mut twins[id];
            let pending = before[id].0 == Gate::Pending;
            prop_assert_eq!(gate.resolve(cause), pending);
            prop_assert_eq!(*gate, if pending { Gate::Resolved(cause) } else { before[id].0 });

            let valid = from != to && before[id].1 == owner(from);
            prop_assert_eq!(custody.transfer(owner(from), owner(to)), valid);
            prop_assert_eq!(*custody, if valid { owner(to) } else { before[id].1 });
            prop_assert_eq!(twins[1 - id], before[1 - id]);
        }
    }

    #[test]
    fn completed_routes_depend_on_a_cause_exactly_when_removing_it_breaks_completion(
        required in prop::collection::vec((any::<bool>(), any::<bool>()), 0..4),
        choices in prop::collection::vec((any::<bool>(), any::<bool>()), 0..5),
    ) {
        let progress = Progress::evaluate(&required, &choices, |c| c.0, |c| c.1);
        let satisfied = |allow_cause: bool| {
            let holds = |&(met, used): &(bool, bool)| met && (allow_cause || !used);
            (!required.is_empty() || !choices.is_empty())
                && required.iter().all(holds)
                && (choices.is_empty() || choices.iter().any(holds))
        };
        prop_assert_eq!(progress.complete(), satisfied(true));
        if progress.complete() {
            prop_assert_eq!(progress.dependent, !satisfied(false));
        }
    }
}
