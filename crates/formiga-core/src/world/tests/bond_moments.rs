//! What a bond looks like with a third companion about, and when two meet again.
use super::*;
use crate::{Axes, Temperament, TemperamentKind};

const CREATED: OffsetDateTime = datetime!(2026-01-01 0:00 UTC);

/// Three on one floor, a creature's width or two apart and standing about, with nothing between
/// any of them yet and temperaments of no particular kind.
fn trio(seed: u8) -> (World, [CreatureId; 3]) {
    let mut world = two_creature_world([seed; 32], CREATED);
    let mut third = world.save.creatures[1].clone();
    third.id = world.save.creatures.iter().map(|c| c.id).max().unwrap() + 1;
    third.colony_order = 2;
    world.save.creatures.push(third);
    crate::world::normalize_relationships(&mut world.save);
    for (index, creature) in world.save.creatures.iter_mut().enumerate() {
        creature.state.position.x = 500.0 + index as f32 * 70.0;
        creature.temperament = Some(Temperament {
            kind: TemperamentKind::Explorer,
            axes: Axes::MIDDLING,
            tension: None,
        });
    }
    let ids = [0, 1, 2].map(|index| world.save.creatures[index].id);
    (world, ids)
}

fn temper(
    world: &mut World,
    id: CreatureId,
    kind: TemperamentKind,
    change: impl FnOnce(&mut Axes),
) {
    let mut axes = Axes::MIDDLING;
    change(&mut axes);
    let creature = world
        .save
        .creatures
        .iter_mut()
        .find(|c| c.id == id)
        .unwrap();
    creature.temperament = Some(Temperament {
        kind,
        axes,
        tension: None,
    });
}

fn bond(world: &World, a: CreatureId, b: CreatureId) -> CreatureRelationship {
    *relationship_between(&world.save.relationships, a, b).unwrap()
}

fn bond_mut(world: &mut World, a: CreatureId, b: CreatureId) -> &mut CreatureRelationship {
    relationship_mut_or_insert(&mut world.save.relationships, a, b).unwrap()
}

fn happen(world: &mut World, a: CreatureId, b: CreatureId, experience: RelationshipExperience) {
    World::emit(
        &mut world.events,
        WorldEvent::BondInteraction { a, b, experience },
    );
    world.project_events(CREATED + Duration::hours(2));
}

fn beat(world: &World, id: CreatureId) -> Option<BeatKind> {
    world
        .save
        .creatures
        .iter()
        .find(|c| c.id == id)
        .and_then(|c| c.state.beat)
        .map(|beat| beat.kind)
}

/// A feisty friend standing by draws itself up at whoever upset its friend, and is a little
/// cross with them afterwards; a gentle one goes to its friend instead, and the fright is a
/// little less for it. Either way the two friends are the closer for it, and nobody who is not
/// fond of the one upset does anything.
#[test]
fn a_fond_friend_takes_the_part_of_one_who_has_been_upset() {
    let desktop = desktop();
    let (mut stood_up, mut comforted) = (0, 0);
    for seed in 1..=12_u8 {
        for feisty in [true, false] {
            let (mut world, [culprit, victim, friend]) = trio(seed);
            bond_mut(&mut world, friend, victim).affinity = 220;
            if feisty {
                temper(&mut world, friend, TemperamentKind::Guardian, |axes| {
                    axes.feistiness = 0.8;
                });
            } else {
                temper(&mut world, friend, TemperamentKind::Sweetheart, |axes| {
                    axes.feistiness = 0.1;
                    axes.boldness = 0.3;
                });
            }
            {
                let pair = bond_mut(&mut world, culprit, victim);
                let side = pair.side(victim).unwrap();
                pair.wariness[side] = 60;
            }
            happen(&mut world, culprit, victim, RelationshipExperience::Spooked);
            let wary = bond(&world, culprit, victim).wariness_of(victim);
            let fond = bond(&world, friend, victim).affinity;
            let kindnesses = |world: &World| {
                tally_between(&world.save.tallies, friend, victim)
                    .map_or(0, |pair| pair.tally.greetings)
            };
            let before = kindnesses(&world);
            world.advance_bond_moments(0.05, &desktop);
            world.project_events(CREATED + Duration::hours(2));
            match beat(&world, friend) {
                Some(BeatKind::StandUp) => {
                    assert!(feisty, "seed {seed}: a gentle one squared up");
                    stood_up += 1;
                    assert!(bond(&world, friend, culprit).irritation_of(friend) >= 2);
                    assert_eq!(bond(&world, friend, culprit).irritation_of(culprit), 0);
                    assert_eq!(bond(&world, culprit, victim).wariness_of(victim), wary);
                }
                Some(BeatKind::Comfort) => {
                    assert!(!feisty, "seed {seed}: a feisty one only patted");
                    comforted += 1;
                    assert_eq!(bond(&world, culprit, victim).wariness_of(victim), wary - 4);
                    assert_eq!(bond(&world, friend, culprit).irritation_of(friend), 0);
                }
                None => {
                    assert_eq!(bond(&world, friend, victim).affinity, fond);
                    assert_eq!(kindnesses(&world), before);
                    continue;
                }
                other => panic!("seed {seed}: {other:?}"),
            }
            // A kindness between the two friends, counted once; how much closer it brings them
            // is their chemistry's to say.
            assert_eq!(kindnesses(&world), before + 1, "seed {seed}");
            assert!(bond(&world, friend, victim).affinity >= fond, "seed {seed}");
            assert!(beat(&world, culprit).is_none() && beat(&world, victim).is_none());
        }
    }
    assert!((5..=11).contains(&stood_up), "{stood_up} of 12 stood up");
    assert!((5..=11).contains(&comforted), "{comforted} of 12 comforted");

    // Somebody who is not fond of the one upset stays out of it, and so does a friend too far
    // off to have seen; and a feisty one that is itself shy of the culprit only comforts.
    let (mut shy_comforts, mut minded) = (0, 0);
    for seed in 1..=12_u8 {
        let (mut world, [culprit, victim, friend]) = trio(seed);
        bond_mut(&mut world, friend, victim).affinity = 100;
        happen(&mut world, culprit, victim, RelationshipExperience::Pranked);
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, friend), None, "seed {seed}: not fond enough");

        let (mut world, [culprit, victim, friend]) = trio(seed);
        bond_mut(&mut world, friend, victim).affinity = 220;
        world.save.creatures[2].state.position.x = 1300.0;
        happen(&mut world, culprit, victim, RelationshipExperience::Pranked);
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, friend), None, "seed {seed}: too far off");

        let (mut world, [culprit, victim, friend]) = trio(seed);
        bond_mut(&mut world, friend, victim).affinity = 220;
        temper(&mut world, friend, TemperamentKind::Guardian, |axes| {
            axes.feistiness = 0.9;
        });
        {
            let pair = bond_mut(&mut world, friend, culprit);
            let side = pair.side(friend).unwrap();
            pair.wariness[side] = 100;
        }
        happen(&mut world, culprit, victim, RelationshipExperience::Spooked);
        world.advance_bond_moments(0.05, &desktop);
        assert_ne!(
            beat(&world, friend),
            Some(BeatKind::StandUp),
            "seed {seed}: it is shy of them itself"
        );
        shy_comforts += u32::from(beat(&world, friend) == Some(BeatKind::Comfort));

        // A toy taken as part of the game is nobody's business; one that was minded is.
        let (mut world, [culprit, victim, friend]) = trio(seed);
        bond_mut(&mut world, friend, victim).affinity = 220;
        world
            .bond_moments
            .notice(culprit, victim, RelationshipExperience::StoleToy);
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, friend), None, "seed {seed}: only a game");
        world.bond_moments.robbed(culprit, victim);
        world.advance_bond_moments(0.05, &desktop);
        minded += u32::from(beat(&world, friend).is_some());
    }
    assert!(shy_comforts >= 4, "{shy_comforts} of 12 comforted instead");
    assert!(
        minded >= 4,
        "{minded} of 12 stepped in over a toy that was minded"
    );
}

/// A jealous companion whose best friend has a game with somebody it is not fond of huffs at
/// that somebody and holds it against them a little; one who is fond of both, or is not the
/// jealous sort, makes nothing of it.
#[test]
fn a_jealous_companion_minds_the_company_its_best_friend_keeps() {
    let desktop = desktop();
    let jealous = |world: &mut World, id| {
        temper(world, id, TemperamentKind::Sweetheart, |axes| {
            axes.affection = 0.95;
            axes.feistiness = 0.7;
        });
    };
    let mut huffed = 0;
    for seed in 1..=20_u8 {
        let (mut world, [friend, other, onlooker]) = trio(seed);
        jealous(&mut world, onlooker);
        bond_mut(&mut world, onlooker, friend).affinity = 255;
        happen(
            &mut world,
            friend,
            other,
            RelationshipExperience::PositivePlay,
        );
        world.advance_bond_moments(0.05, &desktop);
        world.project_events(CREATED + Duration::hours(2));
        if beat(&world, onlooker) == Some(BeatKind::Huff) {
            huffed += 1;
            let pair = bond(&world, onlooker, other);
            assert_eq!(pair.irritation_of(other), 0, "seed {seed}");
            let tally = tally_between(&world.save.tallies, onlooker, other).unwrap();
            assert_eq!(tally.tally.upsets.iter().sum::<u16>(), 1, "seed {seed}");
        } else {
            assert_eq!(beat(&world, onlooker), None);
        }

        // Fond of both of them: their game is nothing to mind.
        let (mut world, [friend, other, onlooker]) = trio(seed);
        jealous(&mut world, onlooker);
        bond_mut(&mut world, onlooker, friend).affinity = 255;
        bond_mut(&mut world, onlooker, other).affinity = 200;
        happen(
            &mut world,
            friend,
            other,
            RelationshipExperience::PositivePlay,
        );
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, onlooker), None, "seed {seed}: fond of both");

        // Not the jealous sort.
        let (mut world, [friend, other, onlooker]) = trio(seed);
        bond_mut(&mut world, onlooker, friend).affinity = 255;
        happen(
            &mut world,
            friend,
            other,
            RelationshipExperience::PositivePlay,
        );
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, onlooker), None, "seed {seed}: not jealous");
    }
    assert!((2..=12).contains(&huffed), "{huffed} of 20 huffed");
}

/// Best friends who have been apart a while bounce and dance when they meet, once, and it
/// counts as a hello. A meeting that finds one of them busy waits until it is free; one after a
/// short while apart, or with something between the two, is no occasion.
#[test]
fn best_friends_who_have_been_apart_make_an_occasion_of_meeting_again() {
    let desktop = desktop();
    let (mut world, [a, b, _]) = trio(7);
    world.save.creatures[2].state.position.x = 1300.0;
    {
        let close = bond_mut(&mut world, a, b);
        close.affinity = 255;
        close.familiarity = 255;
    }
    // Standing together all along is no reunion.
    for _ in 0..40 {
        world.advance_bond_moments(0.05, &desktop);
    }
    assert_eq!(beat(&world, a), None);
    assert_eq!(world.bond_moments.apart(a, b), 0.0);

    // Apart, the time counts up; a short while is not enough.
    world.save.creatures[1].state.position.x = 1000.0;
    for _ in 0..40 {
        world.advance_bond_moments(0.05, &desktop);
    }
    assert!((world.bond_moments.apart(a, b) - 2.0).abs() < 0.01);
    world.save.creatures[1].state.position.x = 560.0;
    world.advance_bond_moments(0.05, &desktop);
    assert_eq!(beat(&world, a), None);
    assert_eq!(
        world.bond_moments.apart(a, b),
        0.0,
        "met, and nothing of it"
    );

    // A long while is, but it waits for one who is busy.
    world.bond_moments.set_apart(a, b, 400.0);
    world.save.creatures[1].state.action = ActionKind::Eat;
    world.advance_bond_moments(0.05, &desktop);
    assert_eq!(beat(&world, a), None);
    assert_eq!(
        world.bond_moments.apart(a, b),
        400.0,
        "kept for when it is free"
    );
    world.save.creatures[1].state.action = ActionKind::Idle;
    let greetings = tally_between(&world.save.tallies, a, b).map_or(0, |pair| pair.tally.greetings);
    world.advance_bond_moments(0.05, &desktop);
    world.project_events(CREATED + Duration::hours(2));
    assert_eq!(beat(&world, a), Some(BeatKind::Reunion));
    assert_eq!(beat(&world, b), Some(BeatKind::Reunion));
    assert_eq!(world.bond_moments.apart(a, b), 0.0);
    let state = |index: usize| &world.save.creatures[index].state;
    assert!(
        state(0).facing_right && !state(1).facing_right,
        "turned to each other"
    );
    assert_eq!(
        tally_between(&world.save.tallies, a, b)
            .unwrap()
            .tally
            .greetings,
        greetings + 1
    );

    // Something between them: not while it lasts.
    let (mut world, [a, b, _]) = trio(8);
    {
        let close = bond_mut(&mut world, a, b);
        close.affinity = 255;
        close.irritation = [90, 0];
    }
    world.bond_moments.set_apart(a, b, 400.0);
    world.advance_bond_moments(0.05, &desktop);
    assert_eq!(beat(&world, a), None);
    assert_eq!(beat(&world, b), None);
}

/// Rivals who meet after a while apart draw themselves up at each other, and nothing is counted
/// for it; a pair with nothing between them does not.
#[test]
fn rivals_square_up_when_they_meet() {
    let desktop = desktop();
    let mut squared = 0;
    for seed in 1..=12_u8 {
        let (mut world, [a, b, _]) = trio(seed);
        world.save.creatures[2].state.position.x = 1300.0;
        {
            let pair = bond_mut(&mut world, a, b);
            pair.playfulness = 200;
            pair.familiarity = 200;
            pair.irritation = [80, 70];
        }
        assert_eq!(
            crate::Standing::between(
                &world.save.creatures[0],
                &world.save.creatures[1],
                &bond(&world, a, b)
            ),
            crate::Standing::Rivals
        );
        let before = bond(&world, a, b);
        world.bond_moments.set_apart(a, b, 120.0);
        world.advance_bond_moments(0.05, &desktop);
        world.project_events(CREATED + Duration::hours(2));
        assert_eq!(world.bond_moments.apart(a, b), 0.0, "seed {seed}");
        assert_eq!(
            bond(&world, a, b),
            before,
            "seed {seed}: nothing is counted"
        );
        match (beat(&world, a), beat(&world, b)) {
            (Some(BeatKind::SquareUp), Some(BeatKind::SquareUp)) => squared += 1,
            (None, None) => {}
            other => panic!("seed {seed}: {other:?}"),
        }

        let (mut world, [a, b, _]) = trio(seed);
        bond_mut(&mut world, a, b).playfulness = 200;
        world.bond_moments.set_apart(a, b, 120.0);
        world.advance_bond_moments(0.05, &desktop);
        assert_eq!(beat(&world, a), None, "seed {seed}: only playmates");
    }
    assert!((4..=11).contains(&squared), "{squared} of 12 squared up");
}

/// None of it happens while the colony is at home, hidden or paused, and what was noticed then
/// is not kept for later.
#[test]
fn nothing_is_made_of_it_at_home_or_while_hidden() {
    let desktop = desktop();
    for quiet in 0..3 {
        let (mut world, [culprit, victim, friend]) = trio(3);
        bond_mut(&mut world, friend, victim).affinity = 220;
        bond_mut(&mut world, culprit, victim).affinity = 255;
        world.bond_moments.set_apart(culprit, victim, 400.0);
        match quiet {
            0 => world.save.settings.visible = false,
            1 => world.save.settings.paused = true,
            _ => world.save.home.active_since_utc = Some(CREATED),
        }
        for _ in 0..20 {
            happen(&mut world, culprit, victim, RelationshipExperience::Pranked);
            world.advance_bond_moments(0.05, &desktop);
        }
        assert!(
            world.save.creatures.iter().all(|c| c.state.beat.is_none()),
            "case {quiet}"
        );
        assert_eq!(
            world.bond_moments.apart(culprit, victim),
            400.0,
            "case {quiet}"
        );
    }
}
