use super::*;

fn ready() -> (World, DesktopSnapshot, OffsetDateTime) {
    let desktop = desktop();
    let now = datetime!(2026-01-01 0:00 UTC);
    let mut world = World::new([88; 32], now, &desktop);
    let_colony_wander(&mut world, now);
    world.save.creatures.truncate(1);
    let c = &mut world.save.creatures[0];
    c.temperament = None;
    c.personality.boldness = 0.72;
    c.appearance.design = None;
    c.state.position = Point { x: 500.0, y: 470.0 };
    c.state.facing_right = true;
    c.state.arrival_delay_secs = 0.0;
    (world, desktop, now)
}

#[test]
fn the_reason_for_a_fall_and_the_body_both_matter() {
    let (mut world, _, _) = ready();
    let c = &mut world.save.creatures[0];
    let still = Point::default();
    assert!(matches!(
        TossFlight::launch(c, still, false),
        TossFlight::Throw
    ));
    assert!(matches!(
        TossFlight::launch(c, still, true),
        TossFlight::Tumble
    ));
    let mut impulsive = c.temperament();
    impulsive.axes.impulsiveness = 0.95;
    c.temperament = Some(impulsive);
    assert!(matches!(
        TossFlight::launch(c, still, false),
        TossFlight::Tumble
    ));

    let mut design = CreatureDesign::detailed([4; 32], 0).0;
    design.body = BodyPlan::Round;
    design.details.wings = 1;
    c.appearance.design = Some(design);
    assert!(matches!(
        TossFlight::launch(c, still, true),
        TossFlight::Wings { .. }
    ));
    c.appearance.sculpt = Some(forms::Sculpt::starter(forms::Plan::Upright));
    assert!(
        !c.appearance.has_wings(),
        "a sculpt hides its fallback recipe"
    );
    c.appearance.sculpt = Some(forms::Sculpt::starter(forms::Plan::Percher));
    assert!(c.appearance.has_wings());
    c.appearance.echo_fox = true;
    assert!(!c.appearance.has_wings());
}

#[test]
fn a_planned_drop_tucks_or_banks_and_always_finds_its_mark() {
    for (wings, reduced) in [(false, false), (true, false), (true, true)] {
        let (mut world, desktop, now) = ready();
        world.save.settings.reduce_motion = reduced;
        let c = &mut world.save.creatures[0];
        if wings {
            c.appearance.sculpt = Some(forms::Sculpt::starter(forms::Plan::Percher));
        }
        let target = Point { x: 500.0, y: 846.0 };
        let journey = flight::roaming_drop(c, 1, target, reduced);
        c.state.action = journey.initial_action();
        let WindowJourney::Hop(hop) = &journey else {
            unreachable!()
        };
        let expected = if reduced {
            hop.duration
        } else {
            HOP_GATHER_SECS + hop.duration / 0.8
        };
        world.window_journeys.insert(c.id, journey);
        let mut elapsed = 0.0;
        let mut farthest = 0.0_f32;
        let mut moves = Vec::new();
        let mut last_y = 470.0;
        for _ in 0..80 {
            world.tick(now, 0.05, &desktop);
            let state = &world.save.creatures[0].state;
            elapsed += 0.05;
            assert!(state.position.y >= last_y);
            last_y = state.position.y;
            farthest = farthest.max((state.position.x - target.x).abs());
            moves.extend(state.presence.air);
            if world.window_journeys.is_empty() {
                break;
            }
        }
        let state = &world.save.creatures[0].state;
        assert_eq!(state.position, target);
        assert!(state.presence.air.is_none());
        assert!((elapsed - expected).abs() <= 0.051);
        assert_eq!(farthest > 65.0, wings && !reduced);
        if reduced {
            assert!(moves.is_empty());
        } else if wings {
            assert!(moves.iter().any(|m| matches!(m, AirMove::Glide { .. })));
        } else {
            assert!(
                moves
                    .iter()
                    .any(|m| matches!(m, AirMove::Flip(p) if (0.4..0.6).contains(p)))
            );
            assert!(matches!(moves.last(), Some(AirMove::Flip(p)) if *p > 0.87));
        }
    }
}

#[test]
fn wings_catch_the_air_turn_at_the_wall_and_settle_when_motion_is_reduced() {
    let (mut world, desktop, now) = ready();
    let half = body_half_width(&desktop.monitors[0], world.save.settings.display_scale);
    let right = desktop.monitors[0].usable_bounds.right() - half;
    let c = &mut world.save.creatures[0];
    c.appearance.sculpt = Some(forms::Sculpt::starter(forms::Plan::Percher));
    c.state.position.x = right - 18.0;
    c.state.action = ActionKind::Tossed;
    c.state.velocity = Point::default();
    world.tosses.insert(
        c.id,
        TossState {
            flight: TossFlight::launch(c, c.state.velocity, true),
            elapsed: 0.0,
            last_safe_position: c.state.position,
            last_safe_surface: c.state.surface.clone(),
        },
    );
    for _ in 0..12 {
        world.tick(now, 0.05, &desktop);
        let state = &world.save.creatures[0].state;
        assert!(state.position.x <= right);
        assert!(matches!(state.presence.air, Some(AirMove::Glide { .. })));
    }
    let state = &world.save.creatures[0].state;
    assert!(state.position.x < right - 32.0);
    assert!(state.position.y < 600.0);
    world.save.settings.reduce_motion = true;
    world.tick(now, 0.05, &desktop);
    assert!(world.tosses.is_empty());
    assert!(world.save.creatures[0].state.presence.air.is_none());
}

#[test]
fn a_short_throw_braces_for_the_ledge_instead_of_flipping_through_it() {
    let (mut world, mut desktop, now) = ready();
    desktop.windows.push(DesktopWindow {
        key: 95,
        bounds: DesktopRect {
            x: 300.0,
            y: 525.0,
            width: 500.0,
            height: 200.0,
        },
        z_order: 0,
        visible: true,
        minimized: false,
        application: None,
        application_name: None,
    });
    world.save.settings.window_ledges = true;
    let c = &world.save.creatures[0];
    let id = c.id;
    let start = c.state.position;
    assert!(world.handle_command(
        WorldCommand::BeginInteraction {
            creature_id: id,
            cursor: start,
        },
        &desktop
    ));
    assert!(world.handle_command(
        WorldCommand::EndInteraction {
            cursor: Point {
                x: start.x + 30.0,
                ..start
            },
            velocity: Point { x: 300.0, y: 0.0 },
        },
        &desktop
    ));
    world.tick(now, 0.05, &desktop);
    assert!(matches!(world.tosses[&id].flight, TossFlight::Brace));
    for _ in 0..10 {
        world.tick(now, 0.05, &desktop);
        if world.tosses.is_empty() {
            break;
        }
    }
    let state = &world.save.creatures[0].state;
    assert_eq!(state.surface.window_key, Some(95));
    assert_eq!(state.position.y, 525.0);
    assert_eq!(state.action, ActionKind::Landing);
    assert!(state.presence.air.is_none());
}

#[test]
fn alternate_descents_stay_over_the_mark_and_touch_down_once() {
    for kind in 0..3 {
        let (mut world, desktop, now) = ready();
        let c = &mut world.save.creatures[0];
        c.memory.window_climbs = 1;
        if kind == 1 {
            c.personality.boldness = 0.1;
        } else if kind == 2 {
            c.appearance.sculpt = Some(forms::Sculpt::starter(forms::Plan::Percher));
        }
        let target = Point { x: 500.0, y: 846.0 };
        let journey = flight::roaming_drop(c, 1, target, false);
        c.state.action = journey.initial_action();
        world.window_journeys.insert(c.id, journey);
        let mut rose = false;
        let mut y = 470.0;
        let mut seen = false;
        for _ in 0..80 {
            world.tick(now, 0.05, &desktop);
            let state = &world.save.creatures[0].state;
            assert_eq!(state.position.x, target.x);
            assert!((470.0..=846.0).contains(&state.position.y));
            rose |= state.position.y < y;
            y = state.position.y;
            if let Some(m) = state.presence.air {
                assert!(matches!(
                    (kind, m),
                    (0, AirMove::Dive(_)) | (1, AirMove::Swoon { .. }) | (2, AirMove::Flutter(_))
                ));
                seen = true;
            }
            if world.window_journeys.is_empty() {
                break;
            }
        }
        assert!(seen);
        assert_eq!(rose, kind == 2);
        let state = &world.save.creatures[0].state;
        assert_eq!(state.position, target);
        assert!(state.presence.air.is_none());
    }
}

#[test]
fn slides_at_either_outer_wall_but_crosses_a_seam() {
    for (side, seam) in [(1.0, false), (-1.0, false), (1.0, true), (-1.0, true)] {
        let (mut world, mut desktop, _) = ready();
        if seam {
            let mut adjacent = desktop.monitors[0].clone();
            adjacent.id = 2;
            adjacent.primary = false;
            adjacent.display_key = DisplayKey([2; 16]);
            adjacent.bounds.x = side * adjacent.bounds.width;
            adjacent.usable_bounds.x = adjacent.bounds.x;
            desktop.monitors.push(adjacent);
        }
        let c = &mut world.save.creatures[0];
        c.state.position.x = if side > 0.0 { 1380.0 } else { 60.0 };
        c.state.velocity = Point {
            x: 310.0 * side,
            y: -180.0,
        };
        let mut toss = TossState {
            flight: TossFlight::Throw,
            elapsed: 0.0,
            last_safe_position: c.state.position,
            last_safe_surface: c.state.surface.clone(),
        };
        let mut repertoire = flight::Repertoire::default();
        let mut slides = 0;
        let mut kicked = false;
        let mut landed = false;
        for _ in 0..60 {
            let contact = advance_toss(
                c,
                &mut toss,
                0.05,
                &desktop,
                &world.save.settings,
                &mut repertoire,
            );
            if matches!(toss.flight, TossFlight::WallSlide { .. }) {
                slides += 1;
                assert_eq!(c.state.facing_right, side > 0.0);
            }
            if c.state.velocity.x * side < 0.0 && c.state.velocity.y < 0.0 {
                assert!(matches!(
                    toss.air_move(c.state.velocity),
                    Some(AirMove::WallKick(_))
                ));
                kicked = true;
            }
            if let Some((surface, _)) = contact {
                assert_eq!(surface.monitor_id, if seam { 2 } else { 1 });
                landed = true;
                break;
            }
        }
        assert!(landed);
        assert_eq!(slides >= 9, !seam);
        assert_eq!(kicked, !seam);
    }
}

#[test]
fn short_throws_and_accidents_dont_spend_a_controlled_move() {
    let (mut world, _, _) = ready();
    let c = &mut world.save.creatures[0];
    for seed in [0, 1] {
        c.behavior_seed[1] = seed;
        let mut repertoire = flight::Repertoire::default();
        for _ in 0..2 {
            let mut controlled = Vec::new();
            for _ in 0..3 {
                assert!(matches!(
                    repertoire.choose(c, TossFlight::Throw, 0.3),
                    TossFlight::Brace
                ));
                let accident = repertoire.choose(c, TossFlight::Tumble, 0.8);
                assert!(accident.dizzy());
                controlled.push(repertoire.choose(c, TossFlight::Throw, 0.8));
            }
            assert!(matches!(controlled[0], TossFlight::Flip(_)));
            assert!(matches!(
                (controlled[1], controlled[2]),
                (TossFlight::Dive(_), TossFlight::Cannonball { .. })
                    | (TossFlight::Cannonball { .. }, TossFlight::Dive(_))
            ));
        }
    }
}

#[test]
fn a_throw_rises_at_full_speed_then_falls_at_four_fifths_speed() {
    let (mut world, desktop, _) = ready();
    let c = &mut world.save.creatures[0];
    c.state.velocity.y = -240.0;
    let mut toss = TossState {
        flight: TossFlight::Throw,
        elapsed: 0.0,
        last_safe_position: c.state.position,
        last_safe_surface: c.state.surface.clone(),
    };
    let mut repertoire = flight::Repertoire::default();
    for tick in 1..=14 {
        assert!(
            advance_toss(
                c,
                &mut toss,
                0.05,
                &desktop,
                &world.save.settings,
                &mut repertoire
            )
            .is_none()
        );
        // Four full ticks to the apex, then ten ticks covering 0.4 flight seconds.
        let expected = if tick <= 4 {
            tick as f32 * 0.05
        } else {
            0.2 + (tick - 4) as f32 * 0.04
        };
        assert!((toss.elapsed - expected).abs() < 1e-5);
        if tick == 4 {
            assert_eq!(c.state.velocity.y, 0.0);
            assert_eq!(c.state.position.y, 452.0);
        }
    }
    assert!((c.state.position.y - (452.0 + 48.0 * 0.04 * 55.0)).abs() < 0.001);
    // A tick straddling the apex slows just its descending half.
    assert!((flight::fall_step(0.05, 0.025) - 0.045).abs() < 1e-6);
}
