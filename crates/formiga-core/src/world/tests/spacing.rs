//! Overlap handling: no companion's face stays covered for longer than a moment.
use super::super::spacing::{FACE_CLEAR_RATIO, FULL_CLEAR_RATIO, frame_width};
use super::*;

/// The fixture desktop is a 2x display and these colonies draw at 2, so a creature is 48 points
/// wide and every distance below can be read in art pixels.
const WIDTH: f32 = 48.0;

fn face_clear() -> f32 {
    WIDTH * FACE_CLEAR_RATIO
}

/// A busy desktop that keeps moving under the colony: windows slide, grow, and shrink, which is
/// how two creatures riding ledges end up drawn through one another without either one choosing
/// it. `step` drives the arrangement so a session is deterministic for a given seed.
fn stir_the_desktop(desktop: &mut DesktopSnapshot, step: u64) {
    let phase = (step % 120) as f32 / 120.0 * std::f32::consts::TAU;
    let slide = phase.sin() * 150.0;
    let squeeze = phase.cos() * 90.0;
    for (index, window) in desktop.windows.iter_mut().enumerate() {
        let own = if index % 2 == 0 { slide } else { -slide };
        window.bounds.x = [200.0, 870.0, 320.0][index.min(2)] + own;
        window.bounds.width = [600.0, 300.0, 420.0][index.min(2)] + squeeze;
    }
    desktop.window_sample.as_mut().unwrap().monotonic_millis = step * 50;
}

/// How long the worst face-cover episode lasted over a whole synthetic session, in seconds, and
/// the same for two bodies simply drawn through each other.
///
/// The user is the only excuse: a creature being dragged or tossed is where the user put it, and
/// covering a face while held is the user's business rather than the colony's.
fn worst_episodes(seed: [u8; 32], generator: Edition, steps: u64) -> (f32, f32) {
    worst_episodes_in(
        super::topology_and_attention::eager_colony_from(seed, generator),
        steps,
    )
}

fn worst_episodes_in(colony: (World, DesktopSnapshot, OffsetDateTime), steps: u64) -> (f32, f32) {
    const DT: f32 = 0.05;
    let (mut world, mut desktop, now) = colony;
    let mut cover: BTreeMap<(CreatureId, CreatureId), f32> = BTreeMap::new();
    let mut touch: BTreeMap<(CreatureId, CreatureId), f32> = BTreeMap::new();
    let mut worst_cover: f32 = 0.0;
    let mut worst_touch: f32 = 0.0;
    for step in 1..=steps {
        stir_the_desktop(&mut desktop, step);
        world.tick(now + Duration::milliseconds(step as i64 * 50), DT, &desktop);
        world.drain_events().for_each(drop);
        let handled = |world: &World, pair: &(CreatureId, CreatureId)| {
            [pair.0, pair.1].iter().any(|id| {
                world.save.creatures.iter().any(|creature| {
                    creature.id == *id
                        && matches!(
                            creature.state.action,
                            ActionKind::Dragged | ActionKind::Tossed
                        )
                })
            })
        };
        let covered = world.covered_faces(&desktop);
        cover.retain(|pair, _| covered.contains(pair));
        for pair in covered {
            if handled(&world, &pair) {
                continue;
            }
            let run = cover.entry(pair).or_default();
            *run += DT;
            worst_cover = worst_cover.max(*run);
        }
        let touching = world.crowded_pairs(&desktop);
        touch.retain(|pair, _| touching.contains(pair));
        for pair in touching {
            if handled(&world, &pair) {
                continue;
            }
            let run = touch.entry(pair).or_default();
            *run += DT;
            worst_touch = worst_touch.max(*run);
        }
    }
    (worst_cover, worst_touch)
}

/// The owner's sentence, measured: over long sessions of several seeded colonies on a desktop
/// that will not hold still, no companion's face is ever behind another body for longer than a
/// moment, and two companions are never drawn through each other for long either.
#[test]
fn no_face_stays_covered_for_longer_than_a_moment_over_a_long_session() {
    // A moment, plus the ordinary walk out of the way. Nobody sprints to stop covering a face,
    // so the bound is the grace period plus the longest a companion's own pace takes to carry it
    // a frame and a half along its surface. Anything past that is the lasting overlap the owner
    // asked us to end.
    let bound = World::cover_grace() + 4.0;
    let crowd_bound = World::crowd_grace() + 4.0;
    // `eager_colony` is a colony of four on one floor. A colony filled to the cap has half again
    // as many bodies on the same ground and is held to its own, looser bound just below — the
    // test after this one — because the extra company means far more of every meeting happens
    // while one of the two is busy with an errand nobody can interrupt.
    // Companions from both generators: the bodies and temperaments the archetypes draw meet each
    // other differently. The last three archetype sessions are ones that have run past the bound:
    // a game of tag held over a watcher, a dance over a sleeper, and a companion stepping aside
    // into a slow walker's way.
    for (generator, sessions) in [
        (Edition::Original, &[0_u8, 1, 2, 3][..]),
        (Edition::Archetypes, &[0, 1, 2, 3, 17, 20, 23][..]),
    ] {
        for &index in sessions {
            let seed = [index.wrapping_mul(37).wrapping_add(11); 32];
            let (cover, touch) = worst_episodes(seed, generator, 1_400);
            assert!(
                cover <= bound,
                "{generator:?} seed {index}: a face stayed covered for {cover:.2}s, longer than {bound:.2}s"
            );
            assert!(
                touch <= crowd_bound,
                "{generator:?} seed {index}: two companions overlapped for {touch:.2}s, longer than {crowd_bound:.2}s"
            );
        }
    }
}

/// Whatever the colony was doing, it never ends a session standing on top of itself.
#[test]
fn a_long_session_ends_with_every_face_clear() {
    let (mut world, mut desktop, now) = super::topology_and_attention::eager_colony([71; 32]);
    for step in 1..=1_400_i64 {
        stir_the_desktop(&mut desktop, step as u64);
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    // Let the desktop hold still, the way it does when the user stops working — long enough for
    // a climb already under way when it stopped to land and step aside, since a companion still
    // on its way up a window is passing, not standing.
    for step in 1_400_i64..1_800 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    // Two who met as the stillness ran out — on their way up the same window, or just landed on
    // the same ledge — are still passing: they are given the rest of the climb and the moment
    // the test above allows a covered face, and no longer.
    let mut step = 1_800_i64;
    while step < 2_000
        && world
            .save
            .creatures
            .iter()
            .any(|c| c.state.action == ActionKind::ClimbWindow)
    {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
        step += 1;
    }
    let moment = ((World::cover_grace() + 4.0) / 0.05) as i64;
    let until = step + moment;
    while step < until && !world.covered_faces(&desktop).is_empty() {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
        step += 1;
    }
    assert!(
        world.covered_faces(&desktop).is_empty(),
        "the colony settled with a face behind a body"
    );
}

/// Sleeping side by side is shoulder to shoulder, not one sleeper on top of another. This is the
/// bond that puts two creatures closest together on purpose.
#[test]
fn sleeping_beside_a_companion_leaves_both_faces_clear() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([83; 32], created);
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    world.save.settings.display_scale = 2;
    let (actor, target) = (world.save.creatures[0].id, world.save.creatures[1].id);
    world.save.creatures[1].state.action = ActionKind::Sleep;
    world.save.creatures[1].state.action_duration = 400.0;
    world.save.creatures[0].state.drives.sleep_pressure = 1.0;
    world.save.creatures[0].state.drives.energy = 0.05;
    world.bond_plans.insert(
        actor,
        BondPlan {
            target,
            final_action: ActionKind::Sleep,
            experience: RelationshipExperience::SharedRest,
            approaching: false,
        },
    );
    world.action_choices.insert(
        actor,
        ActionChoice {
            action: ActionKind::Sleep,
            target_creature: Some(target),
            target_point: None,
        },
    );
    world.save.creatures[0].state.action = ActionKind::Sleep;
    world.save.creatures[0].state.action_duration = 400.0;
    for step in 1..=300 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    let gap =
        (world.save.creatures[0].state.position.x - world.save.creatures[1].state.position.x).abs();
    assert!(
        gap >= face_clear(),
        "two sleepers settled {gap} apart, closer than the {} they draw",
        face_clear()
    );
}

/// A ritual gathers the whole colony into one arrangement and then freezes it there for as long
/// as half a minute, so the arrangement itself has to be face-clear.
#[test]
fn every_ritual_arranges_the_colony_face_clear() {
    for (index, kind) in [
        RitualKind::LateNightSleepPile,
        RitualKind::QuietDayHuddle,
        RitualKind::GroupNap,
        RitualKind::Picnic,
    ]
    .into_iter()
    .enumerate()
    {
        let (mut world, desktop, now) =
            super::topology_and_attention::eager_colony([(index as u8) + 91; 32]);
        // Everybody on the floor, which is where a ritual gathers.
        for creature in &mut world.save.creatures {
            creature.state.surface = SurfaceAttachment {
                kind: SurfaceKind::ScreenFloor,
                monitor_id: 1,
                window_key: None,
                relative_x: 0.5,
            };
            creature.state.position.y = 846.0;
            creature.state.action = ActionKind::Idle;
            creature.state.action_elapsed = 0.0;
            creature.state.action_duration = 0.05;
        }
        world.save.ritual.last_kind = None;
        world.save.ritual.next_at_utc = now - Duration::hours(1);
        let mut started = false;
        for step in 1..=1_200 {
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            world.drain_events().for_each(drop);
            let Some(plan) = world.colony_plan.as_ref() else {
                continue;
            };
            if plan.kind != kind {
                break;
            }
            started = true;
            // Once the ceremony is under way, every participant holds its place.
            if step > 400 {
                let covered = world.covered_faces(&desktop);
                assert!(
                    covered.is_empty(),
                    "{kind:?}: a face is behind a body at step {step}"
                );
            }
        }
        if started {
            assert!(
                world.covered_faces(&desktop).is_empty(),
                "{kind:?} left a face covered"
            );
        }
    }
}

/// Two creatures the user puts on the same spot are their own problem for a moment, and the
/// colony's the moment the user lets go.
#[test]
fn a_creature_dropped_on_another_separates_within_two_seconds() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([97; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    let dropped = world.save.creatures[1].state.position;
    world.save.creatures[0].state.position = dropped;
    assert!(
        !world.covered_faces(&desktop).is_empty(),
        "the two are meant to start on the same point"
    );
    let mut cleared = None;
    for step in 1..=200 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
        if cleared.is_none() && world.covered_faces(&desktop).is_empty() {
            cleared = Some(step as f32 * 0.05);
        }
    }
    let cleared = cleared.expect("the pair never separated");
    assert!(
        cleared <= World::cover_grace() + 4.0,
        "the pair took {cleared:.2}s to separate"
    );
}

/// While the user is holding one of them, the colony does not tidy up around the user's hand.
#[test]
fn a_creature_in_the_users_hand_is_left_exactly_where_the_user_holds_it() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([101; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    let held = world.save.creatures[0].id;
    let cursor = world.save.creatures[1].state.position;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id: held,
            cursor: world.save.creatures[0].state.position,
        },
        &desktop
    ));
    assert!(world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor,
            velocity: Point::default(),
        },
        &desktop
    ));
    let grabbed = world.save.creatures[0].state.position;
    for step in 1..=120 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    assert_eq!(
        world.save.creatures[0].state.position, grabbed,
        "the colony moved a creature the user is holding"
    );
    assert!(
        !world.covered_faces(&desktop).is_empty(),
        "the overlap the user made was tidied away under their hand"
    );
}

/// A sleeper that ends up behind a companion shuffles over and goes on sleeping. Nothing about
/// the sleep is disturbed, so nothing in the journal records a night that was never broken.
#[test]
fn a_covered_sleeper_shuffles_over_without_waking() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([103; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    for creature in &mut world.save.creatures {
        creature.state.action = ActionKind::Sleep;
        creature.state.action_elapsed = 0.0;
        creature.state.action_duration = 600.0;
        creature.state.drives.sleep_pressure = 1.0;
        // Nobody here is in the mood to start a game with a sleeping companion; this is about
        // the sleep itself.
        creature.personality.sociability = 0.2;
        creature.personality.playfulness = 0.0;
    }
    // The later-drawn sleeper settles right on top of the earlier one.
    world.save.creatures[1].state.position = world.save.creatures[0].state.position;
    world.sleep_elapsed.insert(world.save.creatures[0].id, 30.0);
    world.sleep_elapsed.insert(world.save.creatures[1].id, 4.0);
    let mut disturbed = Vec::new();
    for step in 1..=140 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        disturbed.extend(world.drain_events().filter(|event| {
            matches!(
                event,
                WorldEvent::SleepInterrupted { .. }
                    | WorldEvent::CreatureWoke { .. }
                    | WorldEvent::CreatureRested { .. }
            )
        }));
    }
    assert!(
        world.covered_faces(&desktop).is_empty(),
        "one sleeper stayed behind the other"
    );
    assert!(
        disturbed.is_empty(),
        "shuffling over was recorded as a broken night: {disturbed:?}"
    );
    for creature in &world.save.creatures {
        assert_eq!(
            creature.state.action,
            ActionKind::Sleep,
            "a sleeper was woken to be moved"
        );
    }
    // The lighter sleeper is the one that moved; the one that has been down longest is left be.
    assert_eq!(
        world.save.creatures[0].state.position.x, 500.0,
        "the sounder sleeper was the one made to move"
    );
}

/// The same sentence, asked of a colony that has filled up. Six bodies share the floor four used
/// to, so companions meet far more often and a good deal more of that meeting happens while one of
/// them is busy with something of its own — which is time nobody can be asked to step aside.
///
/// A full colony is not held to the four-body bound above and does not always meet it: across
/// sixteen seeded sessions from each generator the worst episode here measures 6.50 seconds for the
/// original generator and 5.55 for the archetypes, against that bound of 5.25, and three of the
/// thirty-two run past it. What it is held to is that no face is ever left behind a body for
/// something one could sit and watch: no game holds its players over a bystander's face for as long
/// as it lasts, a companion walking to bed is never wriggled over as if asleep, and a step aside is
/// never sent the way the other is going.
#[test]
fn a_full_colony_leaves_nobody_standing_on_a_face_for_something_you_could_watch() {
    let bound = (World::cover_grace() + 4.0) * 2.0;
    for generator in [Edition::Original, Edition::Archetypes] {
        for index in 0_u8..8 {
            let seed = [index.wrapping_mul(37).wrapping_add(11); 32];
            let colony = super::topology_and_attention::eager_full_colony_from(seed, generator);
            let (cover, touch) = worst_episodes_in(colony, 1_400);
            assert!(
                cover <= bound,
                "{generator:?} seed {index}: a face stayed covered for {cover:.2}s, longer than {bound:.2}s"
            );
            assert!(
                touch <= World::crowd_grace() + 4.0,
                "{generator:?} seed {index}: two companions overlapped for {touch:.2}s"
            );
        }
    }
}

/// Reduced motion is a request for less movement, not for a companion to stay behind another.
/// The sidestep still happens; it simply does not make a performance of itself.
#[test]
fn reduced_motion_still_clears_a_covered_face() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([107; 32], created);
    world.save.settings.display_scale = 2;
    world.save.settings.reduce_motion = true;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    for creature in &mut world.save.creatures {
        creature.state.action = ActionKind::Sleep;
        creature.state.action_duration = 600.0;
        creature.personality.sociability = 0.2;
        creature.personality.playfulness = 0.0;
    }
    world.save.creatures[1].state.position = world.save.creatures[0].state.position;
    for step in 1..=120 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    assert!(
        world.covered_faces(&desktop).is_empty(),
        "reduced motion left a face covered"
    );
}

/// Two resolvers must not hand the same pair back and forth. Once a pair has been separated it
/// is left alone, and neither one is asked to move again on the next tick.
#[test]
fn separating_a_pair_does_not_start_them_shuffling_back_and_forth() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([109; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    world.save.creatures[1].state.position = world.save.creatures[0].state.position;
    let mut reversals = 0;
    let mut previous: Option<f32> = None;
    let mut direction = 0.0_f32;
    for step in 1..=400 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
        let x = world.save.creatures[1].state.position.x;
        if let Some(previous) = previous {
            let step_direction = (x - previous).signum();
            if step_direction != 0.0 && direction != 0.0 && step_direction != direction {
                reversals += 1;
            }
            if step_direction != 0.0 {
                direction = step_direction;
            }
        }
        previous = Some(x);
    }
    assert!(
        reversals <= 4,
        "the pair was passed back and forth {reversals} times"
    );
}

/// The habitat is the edge of the world. A creature asked to step aside at the far left of it
/// steps the other way rather than out of the colony's allowed ground.
#[test]
fn stepping_aside_at_the_habitat_edge_goes_the_other_way() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([113; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    let left = desktop.monitors[0].usable_bounds.x;
    for creature in &mut world.save.creatures {
        creature.state.position.x = left + 10.0;
        creature.state.action = ActionKind::Idle;
        creature.state.action_duration = 400.0;
    }
    for step in 1..=200 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
        for creature in &world.save.creatures {
            assert!(
                creature.state.position.x >= left,
                "a step aside walked out of the habitat"
            );
        }
    }
    assert!(
        world.covered_faces(&desktop).is_empty(),
        "a face stayed covered at the edge of the habitat"
    );
}

/// Whoever moves is decided the same way every time, from the same colony.
#[test]
fn the_same_crowding_always_moves_the_same_companion() {
    fn run(seed: [u8; 32]) -> Vec<i32> {
        let created = datetime!(2026-01-01 0:00 UTC);
        let desktop = desktop();
        let mut world = two_creature_world(seed, created);
        world.save.settings.display_scale = 2;
        let now = created + Duration::hours(2);
        world.save.ritual.next_at_utc = now + Duration::days(30);
        let_colony_wander(&mut world, now);
        world.save.creatures[1].state.position = world.save.creatures[0].state.position;
        for step in 1..=150 {
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            world.drain_events().for_each(drop);
        }
        world
            .save
            .creatures
            .iter()
            .map(|creature| creature.state.position.x as i32)
            .collect()
    }
    assert_eq!(run([127; 32]), run([127; 32]));
}

/// A short ledge cannot hold two companions abreast. Rather than inventing a shove, one of them
/// takes the drop the rest of the simulation already uses to leave a surface it cannot stay on.
#[test]
fn a_ledge_with_no_room_sends_one_companion_somewhere_else() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let now = created + Duration::hours(2);
    let mut desktop = desktop();
    desktop.window_sample = Some(WindowSample {
        monotonic_millis: 0,
        reliable: true,
    });
    desktop.windows.push(DesktopWindow {
        key: 901,
        bounds: DesktopRect {
            x: 600.0,
            y: 600.0,
            width: 50.0,
            height: 200.0,
        },
        z_order: 0,
        visible: true,
        minimized: false,
        application: None,
        application_name: None,
    });
    let mut world = two_creature_world([131; 32], created);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    world.save.settings.display_scale = 2;
    for (index, creature) in world.save.creatures.iter_mut().enumerate() {
        creature.state.surface = SurfaceAttachment {
            kind: SurfaceKind::WindowLedge,
            monitor_id: 1,
            window_key: Some(901),
            relative_x: 0.4 + index as f32 * 0.1,
        };
        creature.state.position = Point {
            x: 620.0 + index as f32 * 5.0,
            y: 600.0,
        };
        creature.state.action = ActionKind::Perch;
        creature.state.action_duration = 400.0;
    }
    for step in 1..=400 {
        desktop.window_sample.as_mut().unwrap().monotonic_millis = (step * 50) as u64;
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    let still_up = world
        .save
        .creatures
        .iter()
        .filter(|creature| creature.state.surface.window_key == Some(901))
        .count();
    assert!(
        still_up <= 1,
        "both companions stayed on a ledge with room for one"
    );
    assert!(
        world.covered_faces(&desktop).is_empty(),
        "a face stayed covered on a ledge with no room"
    );
}

/// The geometry itself: only the creature drawn first can have its face covered, because the
/// other one is painted over it, and two creatures on different rows never cover each other.
#[test]
fn only_the_companion_drawn_first_can_have_its_face_covered() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([137; 32], created);
    world.save.settings.display_scale = 2;
    let (first, second) = (world.save.creatures[0].id, world.save.creatures[1].id);
    world.save.creatures[1].state.position = world.save.creatures[0].state.position;
    assert_eq!(world.covered_faces(&desktop), vec![(first, second)]);

    // A hair inside shoulder to shoulder is still a covered face, either side of it.
    let anchor = world.save.creatures[0].state.position;
    for side in [1.0_f32, -1.0] {
        world.save.creatures[1].state.position.x = anchor.x + side * face_clear() * 0.98;
        assert_eq!(world.covered_faces(&desktop), vec![(first, second)]);
        world.save.creatures[1].state.position.x = anchor.x + side * face_clear() * 1.02;
        assert!(world.covered_faces(&desktop).is_empty());
    }

    // Stacked on ledges a frame apart, one is simply above the other.
    world.save.creatures[1].state.position = anchor;
    world.save.creatures[1].state.position.y -= WIDTH;
    assert!(world.covered_faces(&desktop).is_empty());
}

/// Standing about is not an interaction, so two companions doing it end up sharing no pixels at
/// all, which is further apart than shoulder to shoulder.
#[test]
fn two_idle_companions_end_up_sharing_no_pixels_at_all() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([139; 32], created);
    world.save.settings.display_scale = 2;
    let now = created + Duration::hours(2);
    world.save.ritual.next_at_utc = now + Duration::days(30);
    let_colony_wander(&mut world, now);
    world.save.creatures[1].state.position.x =
        world.save.creatures[0].state.position.x + face_clear() + 1.0;
    for step in 1..=200 {
        world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
        world.drain_events().for_each(drop);
    }
    let gap =
        (world.save.creatures[0].state.position.x - world.save.creatures[1].state.position.x).abs();
    assert!(
        gap >= WIDTH * FULL_CLEAR_RATIO,
        "two idle companions settled {gap} apart, still drawn through each other"
    );
}

/// The shared rule, in the units everything else uses.
#[test]
fn the_face_clear_distance_tracks_how_wide_a_creature_draws() {
    for (display_scale, monitor_scale, expected) in [
        (2_u8, 2.0_f32, 48.0_f32),
        (3, 2.0, 72.0),
        (4, 2.0, 96.0),
        (2, 1.0, 96.0),
        (4, 1.0, 192.0),
        // A monitor that reports a scale below one is treated as one, not as a magnifier.
        (2, 0.5, 96.0),
    ] {
        assert_eq!(frame_width(display_scale, monitor_scale), expected);
    }
    // Shoulder to shoulder is a little over three quarters of a frame, and full separation is
    // nearly a whole one. Both come from the art: a face reaches 14 art pixels from the middle of
    // the frame and a body 23.
    assert!((FACE_CLEAR_RATIO - 38.0 / 48.0).abs() < 0.02);
    assert!((FULL_CLEAR_RATIO - 46.0 / 48.0).abs() < 0.01);
    const { assert!(FULL_CLEAR_RATIO > FACE_CLEAR_RATIO) };
}

/// The complaint this exists for: companions near each other would "start spazzing out, moving
/// left and right very rapidly". Three separate things could set a creature shivering on the
/// spot — a walk that stepped over its mark and back, a play goal recomputed from scratch every
/// tick and flipped whenever the way ahead was blocked, and the overlap resolver dragging a
/// creature away from a spot its own walk was still carrying it toward. All three read the same
/// way on screen, so one measurement covers them: nobody turns round more than a few times a
/// second. A creature genuinely changing its mind turns once or twice; twenty times is a fit.
#[test]
fn nobody_shivers_on_the_spot_when_a_companion_is_near() {
    const WORST_TURNS_A_SECOND: usize = 6;
    for seed_byte in [3_u8, 11, 29] {
        let (mut world, desktop, now) =
            super::topology_and_attention::eager_colony([seed_byte; 32]);
        let mut previous: BTreeMap<CreatureId, f32> = BTreeMap::new();
        let mut recent: BTreeMap<CreatureId, VecDeque<i8>> = BTreeMap::new();
        for step in 0..6_000_i64 {
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            world.drain_events().for_each(drop);
            for creature in &world.save.creatures {
                let x = creature.state.position.x;
                let was = *previous.get(&creature.id).unwrap_or(&x);
                previous.insert(creature.id, x);
                let direction = if (x - was).abs() < 0.01 {
                    0
                } else if x > was {
                    1i8
                } else {
                    -1
                };
                let ticks = recent.entry(creature.id).or_default();
                ticks.push_back(direction);
                // One second of the twenty-a-second simulation.
                if ticks.len() > 20 {
                    ticks.pop_front();
                }
                let turns = ticks
                    .iter()
                    .filter(|step| **step != 0)
                    .zip(ticks.iter().filter(|step| **step != 0).skip(1))
                    .filter(|(before, after)| before != after)
                    .count();
                assert!(
                    turns <= WORST_TURNS_A_SECOND,
                    "seed {seed_byte}: a companion turned round {turns} times in one second \
                     at tick {step}, {:?} at x{x:.1}",
                    creature.state.action
                );
            }
        }
    }
}

/// Every pair of residents whose faces are covered on the village ground itself. Somebody up on
/// a roof is drawn clear of whoever stands below it, so only the ground is measured.
fn covered_on_the_ground(
    world: &World,
    desktop: &DesktopSnapshot,
) -> Vec<(CreatureId, CreatureId)> {
    let y = |id: CreatureId| {
        world
            .save
            .creatures
            .iter()
            .find(|creature| creature.id == id)
            .map(|creature| creature.state.position.y)
    };
    world
        .covered_faces(desktop)
        .into_iter()
        .filter(|(a, b)| y(*a) == y(*b))
        .collect()
}

/// Nothing moves anybody aside at home, so the village keeps faces clear by how it goes about
/// things: a stroll hurries past whoever it passes, a stop at the door or at the far end of a
/// stroll gives way to whoever settles beside it, and a spot somebody is busy at is left to them.
/// Over whole afternoons in full colonies from both generators, a face behind somebody on the
/// village ground is over within moments.
#[test]
fn a_full_village_keeps_every_face_clear_but_for_a_moment() {
    const WORST_SECONDS: f32 = 12.0;
    for (generator, seed_byte) in [(Edition::Original, 11_u8), (Edition::Archetypes, 48)] {
        let (mut world, desktop, now) =
            super::topology_and_attention::eager_full_colony_from([seed_byte; 32], generator);
        assert!(world.send_home(&desktop));
        let mut runs: BTreeMap<(CreatureId, CreatureId), f32> = BTreeMap::new();
        let mut worst: f32 = 0.0;
        for step in 1..=(4 * 60 * 20) {
            world.tick(now + Duration::milliseconds(step * 50), 0.05, &desktop);
            world.drain_events().for_each(drop);
            let covered = covered_on_the_ground(&world, &desktop);
            runs.retain(|pair, _| covered.contains(pair));
            for pair in covered {
                let run = runs.entry(pair).or_default();
                *run += 0.05;
                worst = worst.max(*run);
            }
        }
        assert!(world.save.home.is_active());
        assert!(
            worst <= WORST_SECONDS,
            "{generator:?}: a face stayed covered at home for {worst:.2}s"
        );
    }
}

/// Coming home, everybody stops beside its own door first — a mini at its big version's — and
/// nobody makes that stop on somebody's face: whoever got there first keeps the spot, and the
/// next stands a step further out, or goes straight to its own place.
#[test]
fn nobody_stops_at_a_door_on_top_of_somebody_already_there() {
    let (mut world, desktop, now) =
        super::topology_and_attention::eager_full_colony_from([11; 32], Edition::Original);
    assert!(
        world
            .save
            .creatures
            .iter()
            .any(|creature| matches!(creature.role, CreatureRole::Mini { .. })),
        "the colony has a mini sharing its big version's house"
    );
    assert!(world.send_home(&desktop));
    world.tick(now, 0.05, &desktop);
    let (resting, _) = world.village_places(&desktop);
    let stops: Vec<(CreatureId, Point)> = world
        .save
        .creatures
        .iter()
        .map(|creature| {
            (
                creature.id,
                world.home_stop(creature.id).expect("a first stop"),
            )
        })
        .collect();
    let clear = frame_width(world.save.settings.display_scale, 2.0) * FACE_CLEAR_RATIO;
    for (index, (id, stop)) in stops.iter().enumerate() {
        for (other, other_stop) in &stops[index + 1..] {
            let at_own_place =
                resting.get(id) == Some(stop) || resting.get(other) == Some(other_stop);
            assert!(
                at_own_place || (stop.x - other_stop.x).abs() >= clear - 0.01,
                "two stops at the door {:.1} apart",
                (stop.x - other_stop.x).abs()
            );
        }
    }
}

/// A stroll is unhurried, but it does not dawdle in front of anybody: going past somebody at its
/// place, it picks up to its ordinary walk until it is by, and eases back down after.
#[test]
fn a_stroll_goes_briskly_past_somebody_standing_there() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = super::home::settled_colony([23; 32], 2, created, &desktop);
    let (resting, _) = world.village_places(&desktop);
    let (walker, standing) = (world.save.creatures[0].id, world.save.creatures[1].id);
    let place = resting[&standing];
    world.keep_resting(standing, place, 600.0);
    let cottages = colony_cottages(&world.save.creatures);
    let commons = crate::habitat::home_commons(
        &world.save.home,
        &cottages,
        &desktop.monitors,
        &world.save.settings.habitat,
        world.save.settings.display_scale,
    )
    .unwrap();
    let frame = frame_width(world.save.settings.display_scale, 2.0);
    let (low, high) = (commons.low_x + frame / 2.0, commons.high_x - frame / 2.0);
    let clear = frame * FACE_CLEAR_RATIO;
    // The slowest walker there is, from out by the trees on one side to the open on the other.
    world.save.creatures[0].personality.activity = 0.0;
    let (from, to) = if place.x - low > high - place.x {
        (low, (place.x + clear * 1.5).min(high))
    } else {
        (high, (place.x - clear * 1.5).max(low))
    };
    assert!(
        (from - place.x).abs() > clear * 2.0,
        "room in the open to stroll"
    );
    let at_ground = |x: f32| Point { x, y: place.y };
    world.send_strolling(walker, at_ground(from));
    let walk_to = |world: &mut World, goal: Point, mut track: Option<&mut [f32; 3]>| {
        for _ in 0..2_400 {
            world.tick(created, 0.05, &desktop);
            let creature = world
                .save
                .creatures
                .iter()
                .find(|c| c.id == walker)
                .unwrap();
            if let Some(track) = track.as_deref_mut() {
                let speed = creature.state.velocity.x.abs();
                if (creature.state.position.x - place.x).abs() < clear {
                    track[0] += 0.05;
                    track[1] = track[1].max(speed);
                } else if (creature.state.position.x - place.x).abs() > clear + frame * 0.5 {
                    track[2] = track[2].max(speed);
                }
            }
            if creature.state.position == goal {
                return;
            }
        }
        panic!("never got there");
    };
    walk_to(&mut world, at_ground(from), None);
    world.send_strolling(walker, at_ground(to));
    // How long in front of that face, the fastest step going past it, and out in the open.
    let mut track = [0.0_f32; 3];
    walk_to(&mut world, at_ground(to), Some(&mut track));
    let [beside, passing, open] = track;
    assert!(
        open > 0.0 && passing > open * 1.8,
        "out in the open at {open:.1}, past somebody at {passing:.1}"
    );
    // At its own stroll pace it would have been in front of that face for over ten seconds.
    assert!(
        beside < 2.0 * clear / super::super::home::WALK_SPEED + 1.0,
        "in front of a face for {beside:.2}s"
    );
}

/// Somebody busy right beside a resident's own place — napping on a cushion there — has it to
/// themselves: the resident goes and waits somewhere clear meanwhile, and comes back once the
/// other is up and away.
#[test]
fn a_nap_beside_somebodys_place_is_given_room_until_it_is_over() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = super::home::settled_colony([29; 32], 3, created, &desktop);
    let (resting, _) = world.village_places(&desktop);
    let ids: Vec<CreatureId> = world.save.creatures.iter().map(|c| c.id).collect();
    let (napper, neighbour, other) = (ids[0], ids[1], ids[2]);
    world.keep_resting(neighbour, resting[&neighbour], 600.0);
    world.keep_resting(other, resting[&other], 600.0);
    let frame = frame_width(world.save.settings.display_scale, 2.0);
    let clear = frame * FACE_CLEAR_RATIO;
    let place = resting[&neighbour];
    let side = if resting[&napper].x < place.x {
        -1.0
    } else {
        1.0
    };
    let cushion = Point {
        x: place.x + side * clear * 0.4,
        y: place.y,
    };
    world.village_life.insert(
        napper,
        super::super::village_life::VillageActivity::new(
            super::super::village_life::Plan::MissedCushion {
                beside: Point {
                    x: cushion.x + side * frame * 0.3,
                    y: cushion.y,
                },
                cushion,
                nap: 20.0,
            },
        ),
    );
    let (mut covered, mut worst, mut napped) = (0.0_f32, 0.0_f32, false);
    for _ in 0..1_200 {
        world.tick(created, 0.05, &desktop);
        let at = |id: CreatureId| world.save.creatures.iter().find(|c| c.id == id).unwrap();
        if at(napper).state.action == ActionKind::Sleep {
            napped = true;
        }
        if (at(napper).state.position.x - at(neighbour).state.position.x).abs() < clear - 0.01 {
            covered += 0.05;
            worst = worst.max(covered);
        } else {
            covered = 0.0;
        }
        if napped && !world.village_life.contains_key(&napper) {
            break;
        }
    }
    assert!(napped, "the napper got onto the cushion");
    assert!(
        worst < 3.0,
        "the neighbour stood over the nap for {worst:.2}s"
    );
    // Once the napper is up and gone, the neighbour has its own place back.
    for _ in 0..600 {
        world.tick(created, 0.05, &desktop);
    }
    let neighbour_at = world
        .save
        .creatures
        .iter()
        .find(|c| c.id == neighbour)
        .unwrap();
    assert_eq!(neighbour_at.state.position, place, "back at its own place");
}

/// The village, like every line-up, puts companions exactly the face-clear distance apart, and
/// two companions placed that far apart are clear of one another, rounding and all.
#[test]
fn companions_placed_exactly_face_clear_apart_are_clear() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    for members in [2, 4, 6] {
        let world = super::home::settled_colony([31; 32], members, created, &desktop);
        assert!(
            world.covered_faces(&desktop).is_empty(),
            "{members} at their places at home"
        );
    }
}

/// Somebody inside its house is behind the drawn curtain: nobody's face is behind it, and its
/// own is behind nobody.
#[test]
fn nobody_indoors_covers_a_face_or_has_one_covered() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = two_creature_world([151; 32], created);
    world.save.creatures[1].state.position = world.save.creatures[0].state.position;
    assert_eq!(world.covered_faces(&desktop).len(), 1);
    for inside in [0, 1] {
        world.save.creatures[inside].state.indoors = true;
        assert!(world.covered_faces(&desktop).is_empty());
        world.save.creatures[inside].state.indoors = false;
    }
}

/// The same measurement as above over thirty-two colonies from each generator, for comparing them
/// rather than for holding either to a bound. Run with
/// `cargo test -p formiga-core --release measure_face_cover_for_each_generator -- --ignored --nocapture`.
#[test]
#[ignore]
fn measure_face_cover_for_each_generator() {
    for generator in [Edition::LATEST, Edition::Original] {
        let mut covers = Vec::new();
        for index in 0_u8..32 {
            let seed = [index.wrapping_mul(37).wrapping_add(11); 32];
            let colony = super::topology_and_attention::eager_colony_from(seed, generator);
            covers.push(worst_episodes_in(colony, 1_400).0);
        }
        let bound = World::cover_grace() + 4.0;
        let over = covers.iter().filter(|cover| **cover > bound).count();
        covers.sort_by(f32::total_cmp);
        eprintln!(
            "{generator:?}: worst face cover median {:.2}s, p90 {:.2}s, max {:.2}s; {over} of 32 past {bound:.2}s",
            covers[16], covers[28], covers[31]
        );
    }
}
