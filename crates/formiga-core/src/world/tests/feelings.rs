//! What companions feel about one another on their own account: where it comes from, how it
//! shows, and how it passes.
use super::*;
use crate::world::feelings as felt;
use crate::{Axes, Chemistry, Temperament, TemperamentKind};

const CREATED: OffsetDateTime = datetime!(2026-01-01 0:00 UTC);

fn temper(world: &mut World, index: usize, kind: TemperamentKind, change: impl FnOnce(&mut Axes)) {
    let mut axes = Axes::MIDDLING;
    change(&mut axes);
    world.save.creatures[index].temperament = Some(Temperament {
        kind,
        axes,
        tension: None,
    });
}

/// A pair on one floor: the first loud and bold, the second meek and suspicious.
fn loud_and_meek(seed: u8) -> (World, CreatureId, CreatureId) {
    let mut world = two_creature_world([seed; 32], CREATED);
    temper(&mut world, 0, TemperamentKind::Troublemaker, |axes| {
        axes.boldness = 0.95;
        axes.energy = 0.95;
        axes.feistiness = 0.9;
    });
    temper(&mut world, 1, TemperamentKind::Wallflower, |axes| {
        axes.boldness = 0.05;
        axes.suspicion = 0.9;
        axes.feistiness = 0.1;
    });
    let (loud, meek) = (world.save.creatures[0].id, world.save.creatures[1].id);
    (world, loud, meek)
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

/// A prank, a fright and being left out each land on the one they happened to, in the feeling
/// that fits, and are counted on that side; the one who did it feels nothing of it.
#[test]
fn what_one_does_is_felt_by_the_other_alone_and_counted_on_its_side() {
    let (mut world, loud, meek) = loud_and_meek(61);
    for _ in 0..6 {
        happen(&mut world, loud, meek, RelationshipExperience::Pranked);
        happen(&mut world, loud, meek, RelationshipExperience::Spooked);
    }
    let pair = bond(&world, loud, meek);
    assert!(pair.wariness_of(meek) >= 40, "{pair:?}");
    assert_eq!(pair.wariness_of(loud), 0);
    assert_eq!(pair.irritation_of(loud), 0);
    assert_eq!(pair.avoidance, 0, "nothing mutual came of it");
    assert_eq!(pair.aversion(loud), 0);
    assert!(pair.closeness_for(meek) < pair.closeness_for(loud));

    let tally = tally_between(&world.save.tallies, loud, meek).unwrap();
    let meek_side = usize::from(meek > loud);
    assert_eq!(tally.tally.upsets[meek_side], 12);
    assert_eq!(tally.tally.upsets[1 - meek_side], 0);
    assert_eq!(tally.tally.squabbles, 0);

    // The loud one gets the fuss, and it is the loud one the meek one is put out with.
    for _ in 0..8 {
        happen(&mut world, loud, meek, RelationshipExperience::Envied);
    }
    let pair = bond(&world, loud, meek);
    assert!(pair.irritation_of(meek) >= 16);
    assert_eq!(pair.irritation_of(loud), 0);
}

/// The same pounce is a joke to a steady friend.
#[test]
fn a_prank_on_a_steady_companion_is_only_a_game() {
    let mut world = two_creature_world([62; 32], CREATED);
    for index in 0..2 {
        temper(&mut world, index, TemperamentKind::Explorer, |axes| {
            axes.boldness = 0.9;
            axes.suspicion = 0.1;
            axes.feistiness = 0.2;
        });
    }
    let (a, b) = (world.save.creatures[0].id, world.save.creatures[1].id);
    // A pair with no quirk of its own between them, so the temperaments alone decide.
    let chemistry = Chemistry::between(&world.save.creatures[0], &world.save.creatures[1]);
    if chemistry.touchiness.iter().any(|touchy| *touchy > 0.12)
        || chemistry.timidity.iter().any(|timid| *timid > 0.0)
    {
        return;
    }
    let before = bond(&world, a, b);
    for _ in 0..10 {
        happen(&mut world, a, b, RelationshipExperience::Pranked);
    }
    let after = bond(&world, a, b);
    assert_eq!(after.wariness, [0, 0]);
    assert!(after.irritation_of(b) <= 10);
    assert!(after.playfulness > before.playfulness);
}

/// Left alone, a cross mood, wariness and the distance a pair keeps all pass in a few days;
/// and two as close as two can be are still best friends after days of never once seeking each
/// other out, and lose nothing at all while they do.
#[test]
fn feelings_fade_and_a_closeness_nothing_keeps_up_only_settles_slowly() {
    let (mut world, loud, meek) = loud_and_meek(63);
    {
        let pair = bond_mut(&mut world, loud, meek);
        pair.affinity = 255;
        pair.familiarity = 255;
        pair.playfulness = 255;
        pair.avoidance = 60;
        pair.irritation = [70, 70];
        pair.wariness = [70, 70];
    }
    // Five hours out and about.
    for _ in 0..300 {
        world.fade_feelings();
    }
    let pair = bond(&world, loud, meek);
    assert!(
        pair.irritation.iter().all(|c| (30..=60).contains(c)),
        "{pair:?}"
    );
    assert!(
        pair.wariness.iter().all(|w| (48..=66).contains(w)),
        "{pair:?}"
    );
    assert!((30..=52).contains(&pair.avoidance), "{pair:?}");
    // And three long days more.
    for _ in 0..2_880 {
        world.fade_feelings();
    }
    let pair = bond(&world, loud, meek);
    assert_eq!(pair.irritation, [0, 0]);
    assert_eq!(pair.avoidance, 0);
    assert_eq!(pair.wariness, [0, 0]);
    assert_eq!(pair.familiarity, 255, "nobody is unmet");
    assert!(pair.affinity >= crate::BEST_FRIENDS, "{pair:?}");
    assert!(pair.playfulness >= 160);

    // Two who keep it up lose none of it, however long.
    let before = bond(&world, loud, meek);
    for _ in 0..600 {
        world.feelings.keep_up(loud, meek);
        world.fade_feelings();
    }
    let after = bond(&world, loud, meek);
    assert_eq!(
        (after.affinity, after.playfulness),
        (before.affinity, before.playfulness)
    );
}

/// Two touchy companions with nothing at all between them: now and then a game ends in words,
/// each grumbles, and once there is enough between them one keeps clear of the other.
#[test]
fn two_touchy_companions_squabble_over_a_game_with_nothing_between_them_before() {
    let mut world = two_creature_world([64; 32], CREATED);
    for index in 0..2 {
        temper(&mut world, index, TemperamentKind::Grump, |axes| {
            axes.feistiness = 0.95;
            axes.affection = 0.2;
        });
    }
    let (a, b) = (world.save.creatures[0].id, world.save.creatures[1].id);
    assert!(Chemistry::between(&world.save.creatures[0], &world.save.creatures[1]).spark() >= 0.5);
    bond_mut(&mut world, a, b).avoidance = 0;
    let desktop = desktop();
    let now = CREATED + Duration::hours(1);
    let mut squabbles = 0;
    let mut grumbled = false;
    for _ in 0..120 {
        // A game the first has just finished playing with the second.
        world.bond_plans.insert(
            a,
            BondPlan {
                target: b,
                final_action: ActionKind::SocialPlay,
                experience: RelationshipExperience::PositivePlay,
                approaching: false,
            },
        );
        let player = &mut world.save.creatures[0];
        player.state.action = ActionKind::SocialPlay;
        player.state.beat = None;
        player.state.action_duration = 4.0;
        player.state.action_elapsed = 4.0;
        world.tick(now, 0.05, &desktop);
        squabbles += world
            .drain_events()
            .filter(|event| {
                matches!(
                    event,
                    WorldEvent::BondInteraction {
                        experience: RelationshipExperience::Squabble,
                        ..
                    }
                )
            })
            .count();
        world.tick(now, 0.05, &desktop);
        grumbled |= world
            .bubbles
            .iter()
            .any(|bubble| bubble.icon == BubbleIcon::Grumble);
    }
    assert!(
        (3..60).contains(&squabbles),
        "{squabbles} games ended in words"
    );
    assert!(grumbled, "a squabble shows");
    let pair = bond(&world, a, b);
    assert!(pair.irritation[0] > 0 && pair.irritation[1] > 0, "{pair:?}");
    let tally = tally_between(&world.save.tallies, a, b).unwrap();
    assert_eq!(usize::from(tally.tally.squabbles), squabbles);
}

/// A hello to somebody cross with you gets a huff and a turned back, and counts as a snub: it
/// warms nobody, and it is the one who said hello who is put out.
#[test]
fn a_cross_companion_answers_a_hello_with_a_huff_and_its_back_turned() {
    let (mut world, caller, host) = loud_and_meek(65);
    let side = usize::from(host > caller);
    bond_mut(&mut world, caller, host).irritation[side] = 255;
    let before = bond(&world, caller, host);
    let desktop = desktop();
    let now = CREATED + Duration::hours(1);
    world.bond_plans.insert(
        caller,
        BondPlan {
            target: host,
            final_action: ActionKind::Greet,
            experience: RelationshipExperience::Greeting,
            approaching: false,
        },
    );
    world.save.creatures[0].state.action = ActionKind::Greet;
    world.save.creatures[0].state.action_duration = 4.0;
    world.tick(now, 0.05, &desktop);

    let answer = world.save.creatures[1].state.beat.expect("an answer");
    assert_eq!(answer.kind, BeatKind::Huff);
    // The caller is to its left, and it has turned to face right.
    assert!(world.save.creatures[0].state.position.x < world.save.creatures[1].state.position.x);
    assert!(world.save.creatures[1].state.facing_right);
    assert!(
        world
            .bubbles
            .iter()
            .any(|bubble| bubble.creature_id == host && bubble.icon == BubbleIcon::Grumble)
    );
    assert_eq!(
        world.bond_plans[&caller].experience,
        RelationshipExperience::Snubbed
    );

    world.save.creatures[0].state.action_elapsed = 4.0;
    world.tick(now, 0.05, &desktop);
    let after = bond(&world, caller, host);
    assert!(after.affinity <= before.affinity);
    assert!(after.irritation_of(caller) > before.irritation_of(caller));
    let tally = tally_between(&world.save.tallies, caller, host).unwrap();
    assert_eq!(tally.tally.upsets[1 - side], 1, "the caller was snubbed");
    assert_eq!(tally.tally.greetings, 0);
}

/// One shy of the caller hides behind its paws, and the hello still counts: kindness is how a
/// wary companion comes round.
#[test]
fn a_wary_companion_hides_from_a_hello_that_still_counts_for_something() {
    let mut answered = 0;
    for seed in 66..74 {
        let (mut world, caller, host) = loud_and_meek(seed);
        let side = usize::from(host > caller);
        bond_mut(&mut world, caller, host).wariness[side] = 200;
        let desktop = desktop();
        let now = CREATED + Duration::hours(1);
        world.bond_plans.insert(
            caller,
            BondPlan {
                target: host,
                final_action: ActionKind::Greet,
                experience: RelationshipExperience::Greeting,
                approaching: false,
            },
        );
        world.save.creatures[0].state.action = ActionKind::Greet;
        world.save.creatures[0].state.action_duration = 4.0;
        world.tick(now, 0.05, &desktop);
        if let Some(beat) = world.save.creatures[1].state.beat {
            assert_eq!(beat.kind, BeatKind::Peek);
            answered += 1;
        }
        assert_eq!(
            world.bond_plans[&caller].experience,
            RelationshipExperience::Greeting
        );
        world.save.creatures[0].state.action_elapsed = 4.0;
        world.tick(now, 0.05, &desktop);
        assert_eq!(
            tally_between(&world.save.tallies, caller, host)
                .unwrap()
                .tally
                .greetings,
            1
        );
    }
    assert!((2..=7).contains(&answered), "{answered} of 8 hid");
}

/// The wide berth: away from whoever it minds, and in behind its closest friend where that
/// puts the friend between them. Nobody it does not mind sends it anywhere.
#[test]
fn a_wide_berth_leads_away_and_behind_a_friend_where_there_is_one() {
    let (world, loud, meek) = loud_and_meek(75);
    let mut creatures = world.save.creatures.clone();
    let mut friend = creatures[0].clone();
    friend.id = loud.max(meek) + 1;
    creatures.push(friend.clone());
    let at = |creatures: &mut Vec<Creature>, id: CreatureId, x: f32| {
        creatures
            .iter_mut()
            .find(|c| c.id == id)
            .unwrap()
            .state
            .position
            .x = x;
    };
    at(&mut creatures, loud, 560.0);
    at(&mut creatures, meek, 600.0);
    at(&mut creatures, friend.id, 900.0);
    let shy = |creatures: &[Creature]| creatures.iter().find(|c| c.id == meek).unwrap().clone();
    let frame = 64.0;

    let mut wary = CreatureRelationship::new(loud, meek).unwrap();
    assert!(felt::wide_berth(&shy(&creatures), &creatures, &[wary], frame).is_none());
    wary.wariness[wary.side(meek).unwrap()] = 120;
    let (from, strength, to) =
        felt::wide_berth(&shy(&creatures), &creatures, &[wary], frame).unwrap();
    assert_eq!((from, strength), (loud, 120));
    assert!(to.x > 600.0 + 3.0 * frame, "well away, on the far side");
    // The loud one feels nothing, and goes nowhere.
    let bold = creatures.iter().find(|c| c.id == loud).unwrap().clone();
    assert!(felt::wide_berth(&bold, &creatures, &[wary], frame).is_none());

    // With a friend along the floor, it tucks in on the friend's far side.
    let mut close = CreatureRelationship::new(meek, friend.id).unwrap();
    close.affinity = 200;
    close.familiarity = 200;
    let (_, _, to) = felt::wide_berth(&shy(&creatures), &creatures, &[wary, close], frame).unwrap();
    assert!(
        to.x > 900.0 && to.x < 900.0 + 1.5 * frame,
        "behind the friend: {to:?}"
    );
    // A friend on the near side is no shelter: it would mean walking past the one it minds.
    at(&mut creatures, friend.id, 300.0);
    let (_, _, to) = felt::wide_berth(&shy(&creatures), &creatures, &[wary, close], frame).unwrap();
    assert!(to.x > 600.0);
    // One it is merely cross with it walks away from, without hiding behind anybody.
    at(&mut creatures, friend.id, 900.0);
    let mut cross = CreatureRelationship::new(loud, meek).unwrap();
    cross.irritation[cross.side(meek).unwrap()] = 120;
    let (_, _, to) =
        felt::wide_berth(&shy(&creatures), &creatures, &[cross, close], frame).unwrap();
    assert!((to.x - (600.0 + 4.5 * frame)).abs() < 1.0, "{to:?}");
    // Once the other has gone further off, there is nothing to keep clear of.
    at(&mut creatures, loud, 100.0);
    assert!(felt::wide_berth(&shy(&creatures), &creatures, &[wary], frame).is_none());
}

/// Lived, on a floor: the one it is wary of walks up, it starts, and then it takes itself off,
/// ending further away than it began. The other never knows.
#[test]
fn a_wary_companion_starts_when_the_other_walks_up_and_takes_itself_off() {
    let mut walked_away = 0;
    for seed in 76..82 {
        let (mut world, loud, meek) = loud_and_meek(seed);
        let side = usize::from(meek > loud);
        bond_mut(&mut world, loud, meek).wariness[side] = 220;
        let desktop = desktop();
        let now = CREATED + Duration::hours(1);
        // The loud one is on its way over, and arrives.
        world.save.creatures[0].state.action = ActionKind::Traverse;
        let began = world.save.creatures[1].state.position.x;
        let mut started = false;
        for step in 0..400 {
            if !started {
                world.feelings.look_up();
                world.save.creatures[0].state.action = ActionKind::Traverse;
                world.save.creatures[0].state.action_elapsed = 0.0;
                world.save.creatures[0].state.position.x = 500.0;
                world.save.creatures[1].state.position.x = began;
            }
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            started |= world.save.creatures[1]
                .state
                .beat
                .is_some_and(|beat| matches!(beat.kind, BeatKind::Peek | BeatKind::Startle));
            // The loud one stays where it arrived.
            if started {
                world.save.creatures[0].state.action = ActionKind::Idle;
                world.save.creatures[0].state.action_elapsed = 0.0;
                world.save.creatures[0].state.action_duration = 100.0;
                world.save.creatures[0].state.position.x = 500.0;
            }
        }
        assert!(
            started,
            "seed {seed}: it never started at the one it is wary of"
        );
        let ended = world.save.creatures[1].state.position.x;
        if ended - 500.0 > (began - 500.0) + 100.0 {
            walked_away += 1;
        }
        assert!(world.save.creatures[0].state.beat.is_none());
        assert_eq!(bond(&world, loud, meek).wariness_of(loud), 0);
    }
    assert!(walked_away >= 5, "{walked_away} of 6 took themselves off");
}

/// Making up, when it is let, lets go of most of what was between two and is written down;
/// and left to themselves on one floor, two with something between them do get round to it.
#[test]
fn two_with_something_between_them_make_it_up() {
    let (mut world, a, b) = loud_and_meek(83);
    bond_mut(&mut world, a, b).irritation = [110, 90];
    bond_mut(&mut world, a, b).avoidance = 60;
    let before = bond(&world, a, b);
    happen(&mut world, b, a, RelationshipExperience::MadeUp);
    let after = bond(&world, a, b);
    assert!(after.tension() < felt::MENDABLE_TENSION, "{after:?}");
    assert!(after.affinity >= before.affinity);
    assert!(
        world
            .save
            .companion
            .journal
            .iter()
            .any(|entry| { entry.creature == Some(b) && entry.moment == JournalMoment::MadeUp(a) })
    );

    // And on their own: side by side with a good deal between them, one of them goes over, and
    // sooner or later the other lets it, with a last huff before it gives in where it is free
    // to give one.
    let mut gave_in = 0;
    for seed in 84..88 {
        let (mut world, a, b) = loud_and_meek(seed);
        for index in 0..2 {
            world.save.creatures[index].temperament = None;
        }
        bond_mut(&mut world, a, b).irritation = [100, 100];
        let desktop = desktop();
        let now = CREATED + Duration::hours(1);
        let (mut went_over, mut made_up) = (false, false);
        for step in 0..6_000 {
            // Nobody waits ten minutes between tries, and each has nothing else to do.
            world.feelings.patience_over();
            for index in 0..2 {
                let id = world.save.creatures[index].id;
                let state = &mut world.save.creatures[index].state;
                // Whatever else it had thought of doing, it is standing about again.
                if !world.bond_plans.contains_key(&id) && state.beat.is_none() {
                    state.position.x = 500.0 + index as f32 * 150.0;
                    state.action = ActionKind::Idle;
                    state.action_duration = 2.0;
                    state.action_elapsed = if index == 0 { 2.0 } else { 0.0 };
                }
            }
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            world.drain_events().for_each(drop);
            went_over |= world
                .bond_plans
                .values()
                .any(|plan| plan.experience == RelationshipExperience::MadeUp);
            made_up = world
                .save
                .companion
                .journal
                .iter()
                .any(|entry| matches!(entry.moment, JournalMoment::MadeUp(_)));
            gave_in += u32::from(world.save.creatures.iter().any(|creature| {
                creature
                    .state
                    .beat
                    .is_some_and(|beat| beat.kind == BeatKind::Forgive && beat.elapsed < 0.06)
            }));
            if made_up {
                break;
            }
        }
        assert!(went_over, "seed {seed}: neither went over to make it up");
        assert!(made_up, "seed {seed}: nothing mended");
        assert!(bond(&world, a, b).tension() < 100);
    }
    assert!(gave_in >= 1, "nobody gave in with a huff: {gave_in}");
}

/// A falling-out is written down once, as it happens.
#[test]
fn a_falling_out_is_written_in_the_journal_once() {
    let mut world = two_creature_world([88; 32], CREATED);
    for index in 0..2 {
        temper(&mut world, index, TemperamentKind::Grump, |axes| {
            axes.feistiness = 0.95;
        });
    }
    let (a, b) = (world.save.creatures[0].id, world.save.creatures[1].id);
    for _ in 0..40 {
        happen(&mut world, a, b, RelationshipExperience::Squabble);
    }
    assert!(bond(&world, a, b).tension() >= FEELING_STRONG);
    let written = world
        .save
        .companion
        .journal
        .iter()
        .filter(|entry| matches!(entry.moment, JournalMoment::FellOut(_)))
        .count();
    assert_eq!(written, 1);
}

/// Who a companion has in mind: the only other one about, always; with several, its closest
/// friend most often and the others now and then, the one it cannot stand least of all.
#[test]
fn a_companion_has_its_closest_friend_in_mind_most_often_and_the_others_now_and_then() {
    let mut world = two_creature_world([89; 32], CREATED);
    let (me, friend) = (world.save.creatures[0].id, world.save.creatures[1].id);
    for _ in 0..20 {
        world.feelings.think_again();
        world.advance_feelings(0.05, &desktop());
        assert_eq!(world.feelings.focus_of(me), Some(friend));
    }
    let (stranger, foe) = (friend.max(me) + 1, friend.max(me) + 2);
    for id in [stranger, foe] {
        let mut newcomer = world.save.creatures[1].clone();
        newcomer.id = id;
        newcomer.colony_order = world.save.creatures.len() as u8;
        world.save.creatures.push(newcomer);
    }
    crate::world::normalize_relationships(&mut world.save);
    {
        let close = bond_mut(&mut world, me, friend);
        close.affinity = 255;
        close.familiarity = 255;
        close.playfulness = 255;
        let cold = bond_mut(&mut world, me, foe);
        let side = cold.side(me).unwrap();
        cold.irritation[side] = 255;
    }
    let mut minded: BTreeMap<CreatureId, u32> = BTreeMap::new();
    for _ in 0..600 {
        world.feelings.think_again();
        world.advance_feelings(0.05, &desktop());
        *minded
            .entry(world.feelings.focus_of(me).unwrap())
            .or_default() += 1;
    }
    let of = |id| minded.get(&id).copied().unwrap_or(0);
    assert!(of(friend) > 400, "{minded:?}");
    assert!((40..200).contains(&of(stranger)), "{minded:?}");
    assert!(of(foe) < 30, "{minded:?}");
    // And it keeps whoever it has in mind for a while rather than thinking again every tick.
    let now = world.feelings.focus_of(me);
    for _ in 0..200 {
        world.advance_feelings(0.05, &desktop());
    }
    assert_eq!(world.feelings.focus_of(me), now);
}
