use super::*;

#[test]
fn drag_release_lands_inside_the_desktop_habitat() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([21; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let original = world.save.creatures[0].state.position;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: original,
        },
        &desktop,
    ));
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Idle);
    assert!(world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point { x: 900.0, y: 300.0 },
            velocity: Point::default(),
        },
        &desktop,
    ));
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Dragged);
    assert!(world.handle_command(
        WorldCommand::EndInteraction {
            cursor: Point { x: 900.0, y: 300.0 },
            velocity: Point::default(),
        },
        &desktop,
    ));
    let creature = &world.save.creatures[0];
    assert_eq!(creature.state.action, ActionKind::Landing);
    assert!(
        desktop.monitors[0]
            .usable_bounds
            .contains(creature.state.position)
    );
    assert_eq!(creature.state.surface.kind, SurfaceKind::ScreenFloor);
}

#[test]
fn click_without_drag_pets_and_does_not_dismiss_the_shelter() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([81; 32], created, &desktop);
    world.tick(created, 0.05, &desktop);
    finish_home_approach(&mut world, created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let position = world.save.creatures[0].state.position;
    assert!(world.save.home.is_active());
    world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: position,
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: Point {
                x: position.x + DRAG_THRESHOLD,
                y: position.y,
            },
            velocity: Point::default(),
        },
        &desktop,
    );
    let creature = &world.save.creatures[0];
    assert!(world.save.home.is_active());
    assert_eq!(creature.state.action, ActionKind::PetReaction);
    assert_eq!(creature.memory.times_petted, 1);
    assert!(creature.tendencies.cursor_trust > 0.0);
    assert!(creature.tendencies.sociability > 0.0);
}

#[test]
fn a_companion_takes_one_pet_a_second() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([83; 32], created, &desktop);
    world.tick(created, 0.05, &desktop);
    let creature_id = world.save.creatures[0].id;
    let pet = |world: &mut World| {
        let position = world.save.creatures[0].state.position;
        world.handle_command(
            WorldCommand::BeginInteraction {
                creature_id,
                cursor: position,
            },
            &desktop,
        );
        world.handle_command(
            WorldCommand::EndInteraction {
                cursor: position,
                velocity: Point::default(),
            },
            &desktop,
        );
        world
            .drain_events()
            .filter(|event| matches!(event, WorldEvent::CreaturePetted { .. }))
            .count()
    };
    let mut now = created;
    let mut wait = |world: &mut World, seconds: f32| {
        for _ in 0..(seconds / 0.05).round() as usize {
            now += time::Duration::milliseconds(50);
            world.tick(now, 0.05, &desktop);
        }
    };
    assert_eq!(pet(&mut world), 1);
    // A burst of clicks within the second is still the one pet, and does not start it over.
    for _ in 0..4 {
        wait(&mut world, 0.15);
        assert_eq!(pet(&mut world), 0);
    }
    let creature = &world.save.creatures[0];
    assert_eq!(creature.state.action, ActionKind::PetReaction);
    assert!(creature.state.action_elapsed >= 0.55);
    assert_eq!(creature.memory.times_petted, 1);
    // Once the second is up, the next click is a pet again.
    wait(&mut world, 0.5);
    assert_eq!(pet(&mut world), 1);
    assert_eq!(world.save.creatures[0].memory.times_petted, 2);
}

#[test]
fn drag_out_and_back_uses_maximum_excursion_instead_of_release_position() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([82; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let start = world.save.creatures[0].state.position;
    world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: start,
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point {
                x: start.x + DRAG_THRESHOLD + 0.1,
                y: start.y,
            },
            velocity: Point::default(),
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: start,
            velocity: Point::default(),
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: start,
            velocity: Point::default(),
        },
        &desktop,
    );
    assert_eq!(world.save.creatures[0].memory.times_petted, 0);
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Landing);
}

#[test]
fn cancelled_drag_restores_the_last_safe_state() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([22; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let original_position = world.save.creatures[0].state.position;
    let original_surface = world.save.creatures[0].state.surface.clone();
    let original_action = world.save.creatures[0].state.action;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: original_position,
        },
        &desktop,
    ));
    world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point {
                x: -500.0,
                y: -500.0,
            },
            velocity: Point::default(),
        },
        &desktop,
    );
    assert!(world.handle_command(WorldCommand::CancelInteraction, &desktop));
    let creature = &world.save.creatures[0];
    assert_eq!(creature.state.position, original_position);
    assert_eq!(creature.state.surface, original_surface);
    assert_eq!(creature.state.action, original_action);
}

#[test]
fn toss_release_threshold_and_reduced_motion_preserve_precise_placement() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([37; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let start = world.save.creatures[0].state.position;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: start,
        },
        &desktop,
    ));
    assert!(world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point {
                x: start.x + 12.0,
                y: start.y,
            },
            velocity: Point { x: 300.0, y: 0.0 },
        },
        &desktop,
    ));
    assert!(world.handle_command(
        WorldCommand::EndInteraction {
            cursor: start,
            velocity: Point { x: 300.0, y: 0.0 },
        },
        &desktop,
    ));
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Tossed);
    assert!(world.tosses.contains_key(&creature_id));
    assert_eq!(world.save.creatures[0].state.velocity.x, 195.0);
    assert!(world.drain_events().any(|event| matches!(
        event,
        WorldEvent::DragEnded {
            outcome: DragReleaseKind::Tossed { .. },
            ..
        }
    )));

    world.save.settings.paused = true;
    world.tick(created, 0.05, &desktop);
    assert!(world.tosses.is_empty());
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Landing);
    assert!(world.drain_events().any(|event| matches!(
        event,
        WorldEvent::TossLanded {
            creature_id: landed_id,
            surface: SurfaceKind::ScreenFloor,
            ..
        } if landed_id == creature_id
    )));

    let mut below_threshold = World::new([45; 32], created, &desktop);
    let creature_id = below_threshold.save.creatures[0].id;
    let start = below_threshold.save.creatures[0].state.position;
    below_threshold.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: start,
        },
        &desktop,
    );
    below_threshold.handle_command(
        WorldCommand::EndInteraction {
            cursor: start,
            velocity: Point { x: 219.0, y: 0.0 },
        },
        &desktop,
    );
    assert_eq!(
        below_threshold.save.creatures[0].state.action,
        ActionKind::PetReaction
    );
    assert_eq!(below_threshold.save.creatures[0].memory.times_petted, 1);
    assert!(below_threshold.tosses.is_empty());

    let mut reduced = World::new([38; 32], created, &desktop);
    reduced.save.settings.reduce_motion = true;
    let creature_id = reduced.save.creatures[0].id;
    let start = reduced.save.creatures[0].state.position;
    reduced.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: start,
        },
        &desktop,
    );
    reduced.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point {
                x: start.x + 12.0,
                y: start.y,
            },
            velocity: Point {
                x: 900.0,
                y: -100.0,
            },
        },
        &desktop,
    );
    reduced.handle_command(
        WorldCommand::EndInteraction {
            cursor: start,
            velocity: Point {
                x: 900.0,
                y: -100.0,
            },
        },
        &desktop,
    );
    assert_eq!(reduced.save.creatures[0].state.action, ActionKind::Idle);
    assert!(reduced.tosses.is_empty());
}

#[test]
fn drag_velocity_history_is_fixed_capacity_and_caps_launch_speed() {
    let mut drag = InteractionSession {
        press_cursor: Point::default(),
        max_excursion: 0.0,
        dragging: true,
        creature_id: 1,
        guest: false,
        grab_offset: Point::default(),
        original_position: Point::default(),
        original_surface: SurfaceAttachment {
            kind: SurfaceKind::ScreenFloor,
            monitor_id: 1,
            window_key: None,
            relative_x: 0.5,
        },
        original_action: ActionKind::Idle,
        velocity_samples: [Point::default(); 3],
        velocity_sample_count: 0,
        next_velocity_sample: 0,
    };
    for x in [100.0, 200.0, 300.0, 400.0] {
        drag.record_velocity(Point { x, y: 0.0 });
    }
    assert_eq!(drag.velocity_sample_count, 3);
    assert_eq!(drag.release_velocity(), Point { x: 300.0, y: 0.0 });

    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([44; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let start = world.save.creatures[0].state.position;
    world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: start,
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: Point {
                x: start.x + 12.0,
                y: start.y,
            },
            velocity: Point { x: 2_000.0, y: 0.0 },
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: start,
            velocity: Point { x: 2_000.0, y: 0.0 },
        },
        &desktop,
    );
    assert_eq!(world.save.creatures[0].state.velocity.x, TOSS_MAX_SPEED);
}

#[test]
fn swept_toss_lands_on_ledges_bounces_once_and_settles() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let mut desktop = desktop();
    desktop.windows.push(DesktopWindow {
        key: 95,
        bounds: DesktopRect {
            x: 300.0,
            y: 400.0,
            width: 500.0,
            height: 300.0,
        },
        z_order: 0,
        visible: true,
        minimized: false,
        application: None,
        application_name: None,
    });
    let swept = find_swept_support(
        Point { x: 500.0, y: 100.0 },
        Point { x: 500.0, y: 900.0 },
        &desktop,
        &HabitatPolicy::default(),
        true,
        3,
    )
    .expect("sweep should find the window before the floor");
    assert_eq!(swept.1.kind, SurfaceKind::WindowLedge);
    assert_eq!(swept.1.window_key, Some(95));
    let floor_only = find_swept_support(
        Point { x: 500.0, y: 100.0 },
        Point { x: 500.0, y: 900.0 },
        &desktop,
        &HabitatPolicy::default(),
        false,
        3,
    )
    .expect("disabled ledges should still leave a floor");
    assert_eq!(floor_only.1.kind, SurfaceKind::ScreenFloor);

    desktop.windows.clear();
    let mut creature = World::new([39; 32], created, &desktop)
        .save
        .creatures
        .remove(0);
    creature.state.position = Point { x: 500.0, y: 200.0 };
    creature.state.velocity = Point {
        x: 260.0,
        y: -160.0,
    };
    creature.state.action = ActionKind::Tossed;
    let mut toss = TossState {
        flight: TossFlight::Tumble,
        elapsed: 0.0,
        last_safe_position: Point { x: 500.0, y: 846.0 },
        last_safe_surface: SurfaceAttachment {
            kind: SurfaceKind::ScreenFloor,
            monitor_id: 1,
            window_key: None,
            relative_x: 0.5,
        },
    };
    let settings = Settings::default();
    let mut repertoire = flight::Repertoire::default();
    let mut landed = None;
    for _ in 0..60 {
        landed = advance_toss(
            &mut creature,
            &mut toss,
            0.05,
            &desktop,
            &settings,
            &mut repertoire,
        );
        if landed.is_some() {
            break;
        }
    }
    let (surface, bounced) = landed.expect("toss should settle before its timeout");
    assert!(bounced);
    assert!(matches!(toss.flight, TossFlight::Rebound { .. }));
    assert_eq!(surface.kind, SurfaceKind::ScreenFloor);
    assert_eq!(creature.state.action, ActionKind::Landing);
    assert_eq!(creature.state.velocity, Point::default());

    creature.state.position = Point { x: 500.0, y: 845.0 };
    creature.state.velocity = Point::default();
    creature.state.action = ActionKind::Tossed;
    let mut low_energy = TossState {
        flight: TossFlight::Tumble,
        elapsed: 0.0,
        last_safe_position: Point { x: 500.0, y: 846.0 },
        last_safe_surface: toss.last_safe_surface.clone(),
    };
    let first_impact = advance_toss(
        &mut creature,
        &mut low_energy,
        0.05,
        &desktop,
        &settings,
        &mut repertoire,
    )
    .expect("low-energy impact should settle immediately");
    assert!(!first_impact.1);
    assert!(matches!(low_energy.flight, TossFlight::Tumble));

    creature.state.position = Point {
        x: 2_000.0,
        y: 200.0,
    };
    creature.state.velocity = Point { x: 400.0, y: 0.0 };
    creature.state.action = ActionKind::Tossed;
    let mut timed_out = TossState {
        flight: TossFlight::Tumble,
        elapsed: TOSS_MAX_DURATION - 0.01,
        last_safe_position: Point { x: 500.0, y: 846.0 },
        last_safe_surface: toss.last_safe_surface,
    };
    assert!(
        advance_toss(
            &mut creature,
            &mut timed_out,
            0.05,
            &desktop,
            &settings,
            &mut repertoire,
        )
        .is_some()
    );
    assert!(
        desktop.monitors[0]
            .usable_bounds
            .contains(creature.state.position)
    );
}

/// A colony with something in flight to interrupt: a restless desktop, ticked until somebody
/// stops what they are doing to watch it, plus a throw still in the air.
fn colony_mid_scene(seed: [u8; 32]) -> (World, DesktopSnapshot, OffsetDateTime) {
    let created = datetime!(2026-05-01 0:00 UTC);
    let mut desktop = desktop();
    desktop.window_sample = Some(WindowSample {
        monotonic_millis: 0,
        reliable: true,
    });
    for index in 0..4 {
        desktop.windows.push(DesktopWindow {
            key: 950 + index,
            bounds: DesktopRect {
                x: 120.0 + index as f32 * 300.0,
                y: 560.0 + (index % 2) as f32 * 60.0,
                width: 260.0,
                height: 240.0,
            },
            z_order: index as u32,
            visible: true,
            minimized: false,
            application: None,
            application_name: None,
        });
    }
    let mut world = two_creature_world(seed, created);
    let start = created + Duration::hours(1);
    for step in 1..=4_000 {
        if step % 10 == 0 {
            let index = (step / 10 % 4) as usize;
            desktop.windows[index].bounds.x += if step % 20 == 0 { 24.0 } else { -24.0 };
        }
        desktop.window_sample.as_mut().unwrap().monotonic_millis = step as u64 * 50;
        let now = start + Duration::milliseconds(step * 50);
        world.tick(now, 0.05, &desktop);
        if world.attention.held().0 > 0 {
            let creature = &world.save.creatures[0];
            world.tosses.insert(
                creature.id,
                TossState {
                    flight: TossFlight::Tumble,
                    elapsed: 0.0,
                    last_safe_position: creature.state.position,
                    last_safe_surface: creature.state.surface.clone(),
                },
            );
            return (world, desktop, now);
        }
    }
    panic!("nobody ever stopped to watch the desktop");
}

/// Telling the colony to settle means the same thing however it is asked for: the houses
/// appearing, a quiet spell, and a gather asked for at the desk all let go of everything in
/// flight, rather than each dropping whichever plans its own author remembered.
#[test]
fn every_way_of_settling_the_colony_lets_go_of_a_scene_and_a_throw() {
    for settle in ["gather", "quiet", "home"] {
        let (mut world, desktop, now) = colony_mid_scene([71; 32]);
        assert!(world.attention.held().0 > 0 && !world.tosses.is_empty());
        match settle {
            "gather" => {
                assert!(world.handle_command(WorldCommand::GatherCreatures, &desktop));
            }
            "quiet" => world.set_quiet_mode(30, now),
            _ => assert!(world.handle_command(WorldCommand::SendHome, &desktop)),
        }
        assert_eq!(world.attention.held().0, 0, "{settle} left a plan behind");
        assert!(
            world
                .save
                .creatures
                .iter()
                .all(|creature| creature.state.attention.is_none()),
            "{settle} left somebody holding a pose"
        );
        assert!(world.tosses.is_empty(), "{settle} left a throw in the air");
        assert!(world.window_journeys.is_empty() && world.window_routes.is_empty());
        assert!(world.action_choices.is_empty() && world.bond_plans.is_empty());
    }
}

#[test]
fn grabbing_a_toss_in_flight_cancels_back_to_its_last_safe_state() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([40; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let original = world.save.creatures[0].state.position;
    world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: original,
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: Point {
                x: original.x + 80.0,
                y: original.y - 80.0,
            },
            velocity: Point {
                x: 700.0,
                y: -500.0,
            },
        },
        &desktop,
    );
    let airborne = world.save.creatures[0].state.position;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: airborne,
        },
        &desktop,
    ));
    assert!(world.tosses.is_empty());
    assert!(world.handle_command(WorldCommand::CancelInteraction, &desktop));
    assert_eq!(world.save.creatures[0].state.position, original);
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Idle);
}

/// A companion caught in the air stays under the hand that caught it and is carried from there,
/// rather than snapping back to where it was thrown from and hanging a throw's length from the
/// cursor; let go without moving, it comes down from where it was caught. Found by the long
/// simulated runs, where a catch carried one thousands of points off every display.
#[test]
fn a_toss_caught_in_flight_is_held_where_it_was_caught() {
    let created = datetime!(2026-01-01 0:00 UTC);
    let desktop = desktop();
    let mut world = World::new([40; 32], created, &desktop);
    let creature_id = world.save.creatures[0].id;
    let original = world.save.creatures[0].state.position;
    world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: original,
        },
        &desktop,
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: Point {
                x: original.x + 80.0,
                y: original.y - 80.0,
            },
            velocity: Point {
                x: 700.0,
                y: -500.0,
            },
        },
        &desktop,
    );
    for _ in 0..4 {
        world.tick(created, 0.05, &desktop);
    }
    let airborne = world.save.creatures[0].state.position;
    assert!(airborne.distance(original) > 60.0, "it is well on its way");
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id,
            cursor: airborne,
        },
        &desktop,
    ));
    assert_eq!(world.save.creatures[0].state.position, airborne);
    assert_eq!(world.save.creatures[0].state.action, ActionKind::Dragged);
    let moved = Point {
        x: airborne.x - 30.0,
        y: airborne.y + 10.0,
    };
    world.handle_command(
        WorldCommand::UpdateInteraction {
            cursor: moved,
            velocity: Point::default(),
        },
        &desktop,
    );
    assert_eq!(
        world.save.creatures[0].state.position, moved,
        "carried under the cursor"
    );
    world.handle_command(
        WorldCommand::EndInteraction {
            cursor: moved,
            velocity: Point::default(),
        },
        &desktop,
    );
    // Let go without a throw, it comes down from where it was let go, never from anywhere else.
    let mut was = world.save.creatures[0].state.position;
    assert_eq!(was.x, moved.x);
    for _ in 0..40 {
        world.tick(created, 0.05, &desktop);
        let now = world.save.creatures[0].state.position;
        assert!(now.distance(was) < 40.0, "{was:?} to {now:?} in one step");
        was = now;
    }
}
