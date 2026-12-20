//! How a companion carries itself between the big moments: feet that agree with where it is
//! going, a rest that holds still and shifts at its own pace, and eyes that blink and look about.
use super::*;
use formiga_core::{DesktopSnapshot, HopMoment, Presence, PresenceMark, World};

/// A companion as the world has it after a tick or two: measured, standing, on the floor.
fn measured(seed: u8) -> Creature {
    let mut creature = World::preview_adult(
        [seed; 32],
        time::OffsetDateTime::UNIX_EPOCH,
        &DesktopSnapshot::default(),
    );
    creature.state.attention = None;
    creature.state.beat = None;
    creature.state.flourish = None;
    creature.state.facing_right = true;
    creature.state.presence = Presence {
        since: 30.0,
        last: Some(PresenceMark {
            x: creature.state.position.x,
            depth: 0.0,
            window: None,
        }),
        ..Presence::default()
    };
    creature
}

/// A walk going nowhere is drawn resting, and a greeting still walking over is drawn walking;
/// a companion the world has never measured is drawn exactly as its action says.
#[test]
fn the_body_drawn_agrees_with_the_feet() {
    let mut creature = measured(41);
    creature.state.action = ActionKind::Follow;
    let body = BodyPresentation::for_creature(&creature);
    assert_eq!(
        body.clip,
        BodyClip::Action(ActionKind::Idle),
        "standing by a friend"
    );
    creature.state.presence.stepping = true;
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Action(ActionKind::Follow)
    );
    creature.state.action = ActionKind::Greet;
    assert!(
        matches!(
            BodyPresentation::for_creature(&creature).clip,
            BodyClip::Action(ActionKind::Traverse) | BodyClip::Gesture(Gesture::Skip)
        ),
        "walking over to say hello"
    );
    creature.state.presence.stepping = false;
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Action(ActionKind::Greet),
        "and saying it once there"
    );
    creature.state.action = ActionKind::Traverse;
    creature.state.presence = Presence::default();
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Action(ActionKind::Traverse),
        "unmeasured, as the action says"
    );
}

/// A walk's frames follow the ground covered, one after another in order, rather than the clock.
#[test]
fn the_steps_follow_the_ground() {
    let mut creature = measured(43);
    creature.state.action = ActionKind::Traverse;
    creature.state.presence.stepping = true;
    let frames: Vec<u8> = (0..12)
        .map(|stride| {
            creature.state.presence.stride = stride as f32 + 0.5;
            // However long it has been walking.
            creature.state.action_elapsed = 3.0;
            BodyPresentation::for_creature(&creature).frame
        })
        .collect();
    for pair in frames.windows(2) {
        assert_eq!(pair[1], (pair[0] + 1) % 6, "{frames:?}");
    }
}

/// The rest a companion holds: a settle as it comes to rest, then stillness on the plain
/// settle broken by beats of the authored loop, never the same loop going round, and a calm
/// companion holding still for longer than a lively one.
#[test]
fn a_rest_holds_still_and_shifts_at_its_own_pace() {
    let creature = measured(47);
    let motion = MotionSignature::for_creature(&creature);
    let frames: Vec<u8> = (0..180)
        .map(|at| motion.rest_frame(at as f32 / 3.0))
        .collect();
    assert_eq!(frames[0], 1, "it comes to rest with a settle");
    assert_eq!(frames[3], 0, "and then holds still");
    for beat in 0..6 {
        assert!(
            frames.contains(&beat),
            "beat {beat} of the rest shows: {frames:?}"
        );
    }
    assert!(
        (0..frames.len() - 6).any(|at| frames[at] != frames[at + 6]),
        "not a six-frame loop"
    );
    let stillness = |motion: MotionSignature| {
        let frames: Vec<u8> = (0..600)
            .map(|at| motion.rest_frame(at as f32 / 3.0))
            .collect();
        frames.iter().filter(|frame| **frame == 0).count()
    };
    let calm = MotionSignature {
        calm: 1.0,
        ..motion
    };
    let lively = MotionSignature {
        calm: 0.0,
        ..motion
    };
    assert!(
        stillness(calm) > stillness(lively) + 60,
        "calm holds still longer"
    );
}

/// When each blink starts and how long its lids stay shut, over `secs` of a creature's clock.
fn blinks(creature: &mut Creature, secs: f32) -> Vec<(f32, f32)> {
    let mut found = Vec::new();
    let mut shut_since = None;
    for step in 0..(secs * 50.0) as u32 {
        let clock = step as f32 / 50.0;
        creature.state.presence.clock = clock;
        let face = CreatureRenderer::resolve_face_state(creature, CursorSnapshot::default(), true);
        match (face.eyelids == EyelidPose::Closed, shut_since) {
            (true, None) => shut_since = Some(clock),
            (false, Some(since)) => {
                found.push((since, clock - since));
                shut_since = None;
            }
            _ => {}
        }
    }
    found
}

/// Blinks come at irregular intervals, now and then two together, and a content companion
/// blinks slowly some of the time.
#[test]
fn blinks_are_irregular_and_sometimes_slow() {
    let mut creature = measured(53);
    creature.state.action = ActionKind::Idle;
    creature.state.drives.comfort = 0.3;
    creature.state.drives.boredom = 0.2;
    creature.state.drives.sleep_pressure = 0.1;
    let quick = blinks(&mut creature, 240.0);
    assert!((30..=100).contains(&quick.len()), "{} blinks", quick.len());
    let gaps: Vec<f32> = quick.windows(2).map(|pair| pair[1].0 - pair[0].0).collect();
    let shortest = gaps.iter().copied().fold(f32::MAX, f32::min);
    let longest = gaps.iter().copied().fold(0.0, f32::max);
    assert!(shortest < 0.6, "now and then two together: {shortest}");
    assert!(longest > 5.0, "now and then a long while: {longest}");
    assert!(
        quick.iter().all(|(_, shut)| *shut < 0.25),
        "neutral blinks are quick"
    );
    creature.state.drives.comfort = 0.9;
    let content = blinks(&mut creature, 240.0);
    assert!(
        content.iter().any(|(_, shut)| *shut > 0.3),
        "a content companion blinks slowly"
    );
}

/// With nothing to look at, a resting companion's eyes look out and now and then about; a
/// walking one looks where it is going; one waiting on a friend watches them; and under reduced
/// motion they look out as they always have.
#[test]
fn eyes_wander_when_nothing_has_them() {
    let gazes = |creature: &mut Creature, colony: &[Creature], reduce_motion: bool| {
        (0..1_200)
            .map(|step| {
                creature.state.presence.clock = step as f32 / 10.0;
                CreatureRenderer::resolve_face_state_among(
                    creature,
                    colony,
                    CursorSnapshot::default(),
                    true,
                    reduce_motion,
                )
                .gaze
            })
            .collect::<Vec<_>>()
    };
    let mut creature = measured(59);
    creature.state.action = ActionKind::Idle;
    let resting = gazes(&mut creature, &[], false);
    let away = resting
        .iter()
        .filter(|gaze| **gaze != GazeDirection::default())
        .count();
    assert!(
        (60..=700).contains(&away),
        "looks about some of the time: {away} of 1200"
    );
    assert!(
        gazes(&mut creature, &[], true)
            .iter()
            .all(|gaze| *gaze == GazeDirection::default()),
        "reduced motion keeps the eyes still"
    );
    creature.state.presence.stepping = true;
    let ahead = gazes(&mut creature, &[], false)
        .iter()
        .filter(|gaze| **gaze == GazeDirection::new(1, 0))
        .count();
    assert!(ahead > 600, "a walker looks where it is going: {ahead}");
    creature.state.presence.stepping = false;
    // Just stopped beside its friend: settling, not washing.
    creature.state.presence.since = 0.5;
    creature.state.action = ActionKind::Follow;
    let mut friend = measured(61);
    friend.id = creature.id + 1;
    friend.state.position.x = creature.state.position.x - 80.0;
    friend.state.surface = creature.state.surface.clone();
    let colony = [creature.clone(), friend];
    let watching = gazes(&mut creature, &colony, false)
        .iter()
        .filter(|gaze| gaze.x == -1)
        .count();
    assert!(
        watching > 900,
        "keeps an eye on the friend it is with: {watching}"
    );
}

/// A rest has room for things a companion does with itself — washing, shaking itself off,
/// sniffing the air — as its temperament leans, and none of them under reduced motion.
#[test]
fn a_rest_has_moments_of_its_own() {
    let motion = MotionSignature::for_creature(&measured(67));
    let own = |motion: MotionSignature, fidgets: bool| {
        let mut seen = std::collections::HashMap::new();
        for step in 0..3_000 {
            if let RestMoment::Own(gesture, _) = motion.rest_moment(step as f32 / 10.0, fidgets) {
                *seen.entry(gesture).or_insert(0) += 1;
            }
        }
        seen
    };
    assert!(
        own(motion, false).is_empty(),
        "nothing of its own when asked not to"
    );
    let seen = own(motion, true);
    let total: i32 = seen.values().sum();
    assert!(
        (150..=1_500).contains(&total),
        "some of a rest is its own, not most: {total} of 3000"
    );
    let washer = MotionSignature {
        calm: 1.0,
        energy: 0.0,
        curiosity: 0.0,
        ..motion
    };
    let shaker = MotionSignature {
        calm: 0.0,
        energy: 1.0,
        curiosity: 0.0,
        ..motion
    };
    let count = |seen: &std::collections::HashMap<Gesture, i32>, gesture| {
        seen.get(&gesture).copied().unwrap_or(0)
    };
    let (washes, shakes) = (own(washer, true), own(shaker, true));
    assert!(count(&washes, Gesture::Groom) > count(&shakes, Gesture::Groom));
    assert!(count(&shakes, Gesture::Shake) > count(&washes, Gesture::Shake));
}

/// Naps are taken different ways — curled, sprawled, loafed — a trusting companion sprawling
/// more than a wary one, and a long nap now and then turning over into another way.
#[test]
fn naps_are_taken_different_ways() {
    let motion = MotionSignature::for_creature(&measured(71));
    let ways = |motion: MotionSignature| {
        let mut seen = std::collections::HashMap::new();
        for nap in 0..400 {
            *seen
                .entry(motion.nap_pose(nap as f32 * 37.0, 1.0, 30.0, true))
                .or_insert(0) += 1;
        }
        seen
    };
    let seen = ways(motion);
    assert_eq!(seen.len(), 3, "curled, sprawled and loafed: {seen:?}");
    let trusting = ways(MotionSignature {
        trusting: 1.0,
        ..motion
    });
    let wary = ways(MotionSignature {
        trusting: 0.0,
        ..motion
    });
    let sprawled = |seen: &std::collections::HashMap<Option<Gesture>, i32>| {
        seen.get(&Some(Gesture::Sprawl)).copied().unwrap_or(0)
    };
    assert!(sprawled(&trusting) > sprawled(&wary) + 40);
    let turned = (0..400)
        .filter(|nap| {
            let began = *nap as f32 * 37.0;
            motion.nap_pose(began, 1.0, 40.0, true) != motion.nap_pose(began, 39.0, 40.0, true)
        })
        .count();
    assert!(
        (40..=250).contains(&turned),
        "{turned} of 400 long naps turn over"
    );
    assert!(
        (0..400).all(|nap| {
            let began = nap as f32 * 37.0;
            motion.nap_pose(began, 1.0, 40.0, false) == motion.nap_pose(began, 39.0, 40.0, false)
        }),
        "never under reduced motion"
    );
}

/// The three ways of sleeping and the three ways of walking are each drawn differently, on every
/// body: a sprawl lies lower and wider than a curl, a loaf sits taller, and a skip bounces up
/// where a trudge hangs low.
/// Turning over in a long nap is shown as a turn — a stir, its weight gathered up in a crouch,
/// and down the other way — not as one way of lying swapped for another between two frames. It
/// begins and ends on the same settled ways as before, and with motion reduced there is none.
#[test]
fn a_nap_turns_over_rather_than_swapping() {
    let mut creature = measured(71);
    let motion = MotionSignature::for_creature(&creature);
    let length = 40.0;
    let (began, turn) = (0..400)
        .map(|nap| nap as f32 * 37.0)
        .find_map(|began| Some((began, motion.nap_turn(began, length, true)?)))
        .expect("some long nap turns over");
    creature.state.action = ActionKind::Sleep;
    creature.state.action_duration = length;
    let shown_at = |creature: &mut Creature, into: f32| {
        creature.state.action_elapsed = into;
        creature.state.presence.clock = began + into;
        BodyPresentation::for_creature(creature).clip
    };
    let lying =
        |way: Option<Gesture>| way.map_or(BodyClip::Action(ActionKind::Sleep), BodyClip::Gesture);
    assert_eq!(shown_at(&mut creature, turn.at - 0.1), lying(turn.from));
    assert_eq!(
        shown_at(&mut creature, turn.at + 0.2),
        lying(turn.from),
        "a stir first"
    );
    assert_eq!(
        shown_at(&mut creature, turn.at + 0.8),
        BodyClip::Gesture(Gesture::Crouch),
        "its weight gathered up"
    );
    assert_eq!(
        shown_at(&mut creature, turn.at + NAP_TURN_SECS - 0.1),
        lying(turn.to)
    );
    assert_eq!(
        shown_at(&mut creature, turn.at + NAP_TURN_SECS + 0.1),
        lying(turn.to)
    );
    creature.state.presence.reduced = true;
    for tenth in 0..=((NAP_TURN_SECS + 1.0) * 10.0) as u32 {
        assert_eq!(
            shown_at(&mut creature, turn.at - 0.5 + tenth as f32 / 10.0),
            lying(turn.from),
            "no turn with motion reduced"
        );
    }
}

#[test]
fn every_body_sleeps_and_walks_in_more_than_one_way() {
    let creature = measured(73);
    let mut bodies = vec![creature.appearance.clone()];
    for plan in formiga_core::BodyPlan::ALL {
        let mut appearance = creature.appearance.clone();
        let mut design = formiga_core::CreatureDesign::modular([29; 32], 0, None);
        design.body = plan;
        appearance.design = Some(design);
        bodies.push(appearance);
    }
    for family in [
        BodyFamily::Blob,
        BodyFamily::Hopper,
        BodyFamily::SoftQuadruped,
    ] {
        bodies.push(genome(family));
    }
    for genome in &bodies {
        let bounds = |clip: BodyClip, frame: u8| {
            CreatureRenderer::render_body_frame(genome, clip, frame, false)
                .canvas
                .alpha_bounds()
                .expect("drawn")
        };
        let curl = bounds(BodyClip::Action(ActionKind::Sleep), 0);
        let sprawl = bounds(BodyClip::Gesture(Gesture::Sprawl), 0);
        let loaf = bounds(BodyClip::Gesture(Gesture::Loaf), 0);
        let width = |(left, _, right, _): (u32, u32, u32, u32)| right - left;
        let height = |(_, top, _, bottom): (u32, u32, u32, u32)| bottom - top;
        assert!(
            width(sprawl) > width(curl) || height(sprawl) < height(curl),
            "{:?}: a sprawl is longer or lower than a curl",
            genome.design.map(|design| design.body)
        );
        assert_ne!(
            (sprawl, loaf, curl.1),
            (curl, curl, loaf.1),
            "three different ways to sleep"
        );
        // A body bounces up off its legs in a skip, and carries itself low in a trudge.
        let highest = |clip: BodyClip| {
            (0..6)
                .map(|frame| bounds(clip, frame).1)
                .min()
                .expect("six frames")
        };
        assert!(
            highest(BodyClip::Gesture(Gesture::Skip)) < highest(BodyClip::Gesture(Gesture::Trudge)),
            "{:?}: a skip carries itself higher than a trudge",
            genome.design.map(|design| design.body)
        );
    }
}

/// Up from a nap, a companion stretches or shakes itself before it rests, and it washes with
/// its eyes shut.
#[test]
fn waking_and_washing_show() {
    let mut creature = measured(79);
    creature.state.action = ActionKind::Idle;
    creature.state.action_elapsed = 0.3;
    creature.state.presence.since = 0.3;
    creature.state.presence.after = Some((ActionKind::Sleep, 0.3));
    let body = BodyPresentation::for_creature(&creature);
    assert!(
        matches!(
            body.clip,
            BodyClip::Gesture(Gesture::Stretch | Gesture::Shake)
        ),
        "{body:?}"
    );
    creature.state.presence.reduced = true;
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Action(ActionKind::Idle),
        "not under reduced motion"
    );
    creature.state.presence.reduced = false;
    creature.state.presence.after = None;
    let motion = MotionSignature::for_creature(&creature);
    let washing = (0..3_000).map(|step| step as f32 / 10.0).find(|at| {
        matches!(
            motion.rest_moment(*at, true),
            RestMoment::Own(Gesture::Groom, _)
        )
    });
    if let Some(at) = washing {
        creature.state.action_elapsed = at;
        creature.state.presence.since = at;
        let face =
            CreatureRenderer::resolve_face_state(&creature, CursorSnapshot::default(), false);
        assert_eq!(face.eyelids, EyelidPose::Closed, "eyes shut to wash");
    }
}

/// Each chore has its own pose — watering, picking, tidying, holding up what was grown — rather
/// than all reaching, a pet is leaned into rather than waved at, and eating and drinking, and
/// playing alone and with a friend, move differently.
#[test]
fn what_a_companion_is_doing_shows() {
    use formiga_core::{Beat, BeatKind};
    let mut creature = measured(83);
    creature.state.action = ActionKind::Idle;
    let doing = |creature: &mut Creature, kind: BeatKind| {
        creature.state.beat = Some(Beat {
            elapsed: 0.5,
            ..Beat::new(kind, 3.0)
        });
        BodyPresentation::for_creature(creature).clip
    };
    let chores = [
        (BeatKind::Watering, BodyClip::Gesture(Gesture::Pour)),
        (BeatKind::Picking, BodyClip::Gesture(Gesture::Pluck)),
        (BeatKind::Retrieve, BodyClip::Gesture(Gesture::Pluck)),
        (BeatKind::TidyLeaves, BodyClip::Gesture(Gesture::Tend)),
        (BeatKind::AdjustFlap, BodyClip::Gesture(Gesture::Tend)),
        (BeatKind::FluffCushion, BodyClip::Gesture(Gesture::Tend)),
        (
            BeatKind::ShowingOff,
            BodyClip::Action(ActionKind::PresentDiscovery),
        ),
    ];
    for (kind, clip) in chores {
        assert_eq!(doing(&mut creature, kind), clip, "{kind:?}");
    }
    creature.state.beat = None;
    creature.state.action = ActionKind::PetReaction;
    // A grump huffs at a pet instead (see `a_petted_grump_huffs_at_the_hand`).
    creature.temperament = Some(formiga_core::Temperament {
        kind: formiga_core::TemperamentKind::Sweetheart,
        axes: formiga_core::Axes::MIDDLING,
        tension: None,
    });
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Gesture(Gesture::Bask)
    );
    let face = CreatureRenderer::resolve_face_state(&creature, CursorSnapshot::default(), false);
    assert_eq!(face.eyelids, EyelidPose::Closed, "eyes shut under the hand");
    let genome = &creature.appearance;
    let differ = |a: ActionKind, b: ActionKind| {
        (0..4).any(|frame| {
            Pose::new(genome, BodyClip::Action(a), frame, false).lean
                != Pose::new(genome, BodyClip::Action(b), frame, false).lean
                || Pose::new(genome, BodyClip::Action(a), frame, false).crouch
                    != Pose::new(genome, BodyClip::Action(b), frame, false).crouch
        })
    };
    assert!(differ(ActionKind::Eat, ActionKind::Drink));
    assert!(differ(ActionKind::SoloPlay, ActionKind::SocialPlay));
    // Drinking tips the head back; eating dips it forward.
    let leans = |action| {
        (0..4)
            .map(|frame| Pose::new(genome, BodyClip::Action(action), frame, false).lean)
            .collect::<Vec<_>>()
    };
    assert!(leans(ActionKind::Drink).iter().any(|lean| *lean < 0));
    assert!(leans(ActionKind::Eat).iter().all(|lean| *lean >= 0));
}

/// A grump being petted huffs at the hand as its bubble grumbles: no lean into it, no heart, no
/// eyes shut on a smile, and its nose in the air, looking away from the hand.
#[test]
fn a_petted_grump_huffs_at_the_hand() {
    let mut creature = measured(89);
    creature.state.action = ActionKind::PetReaction;
    creature.temperament = Some(formiga_core::Temperament {
        kind: formiga_core::TemperamentKind::Grump,
        axes: formiga_core::Axes {
            feistiness: 0.9,
            playfulness: 0.1,
            affection: 0.3,
            ..formiga_core::Axes::MIDDLING
        },
        tension: None,
    });
    assert!(creature.grumbles_when_petted());
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Gesture(Gesture::Huff)
    );
    let hand = CursorSnapshot {
        position: formiga_core::Point {
            x: creature.state.position.x + 20.0,
            y: creature.state.position.y - 30.0,
        },
        available: true,
        ..CursorSnapshot::default()
    };
    let face = CreatureRenderer::resolve_face_state(&creature, hand, true);
    assert_eq!(face.expression, ExpressionKind::Grumpy);
    assert_ne!(face.eyelids, EyelidPose::Closed);
    assert_eq!(
        face.gaze,
        GazeDirection::new(-1, -1),
        "nose up, away from the hand"
    );

    // A sweetheart still leans into it.
    creature.temperament = Some(formiga_core::Temperament {
        kind: formiga_core::TemperamentKind::Sweetheart,
        axes: formiga_core::Axes::MIDDLING,
        tension: None,
    });
    assert!(!creature.grumbles_when_petted());
    assert_eq!(
        BodyPresentation::for_creature(&creature).clip,
        BodyClip::Gesture(Gesture::Bask)
    );
    let face = CreatureRenderer::resolve_face_state(&creature, hand, true);
    assert_eq!(face.expression, ExpressionKind::Affectionate);
}

/// A companion a friend is walking over to watches it come.
#[test]
fn a_friend_coming_over_is_watched() {
    let mut creature = measured(89);
    creature.state.action = ActionKind::Idle;
    creature.state.presence.since = 0.5;
    let mut friend = measured(97);
    friend.id = creature.id + 1;
    friend.state.surface = creature.state.surface.clone();
    friend.state.position.x = creature.state.position.x + 150.0;
    friend.state.action = ActionKind::Greet;
    friend.state.presence.stepping = true;
    friend.state.facing_right = false;
    let colony = [creature.clone(), friend];
    let watched = (0..600)
        .filter(|step| {
            creature.state.presence.clock = *step as f32 / 10.0;
            CreatureRenderer::resolve_face_state_among(
                &creature,
                &colony,
                CursorSnapshot::default(),
                true,
                false,
            )
            .gaze
            .x == 1
        })
        .count();
    assert!(watched > 540, "watching its friend come: {watched} of 600");
}

/// Skipping up or down a village path, a companion changes size only as it lands, on the skip's
/// own landing frames, never up in the air, whatever its body's stride would call a footfall.
#[test]
fn a_skip_changes_village_size_as_it_lands() {
    let mut skipped = 0;
    for seed in 0..60_u8 {
        let mut creature = measured(seed);
        let mut design = formiga_core::CreatureDesign::modular([seed; 32], 0, None);
        design.body =
            formiga_core::BodyPlan::ALL[usize::from(seed) % formiga_core::BodyPlan::ALL.len()];
        creature.appearance.design = Some(design);
        creature.state.action = ActionKind::Traverse;
        creature.state.presence.stepping = true;
        creature.state.drives.comfort = 0.9;
        creature.state.drives.boredom = 0.1;
        creature.state.drives.arousal = 0.3;
        creature.state.drives.energy = 0.9;
        creature.state.drives.sleep_pressure = 0.1;
        let mut found = false;
        for began in 0..40 {
            creature.state.presence.clock = 30.0 + began as f32 * 0.25;
            if BodyPresentation::for_creature(&creature).clip == BodyClip::Gesture(Gesture::Skip) {
                found = true;
                break;
            }
        }
        if !found {
            continue;
        }
        skipped += 1;
        for (from, to) in [(0.0, formiga_core::SET_BACK_DEPTH + 0.5), (6.0, 1.0)] {
            creature.state.depth = from;
            let mut shown = shown_set_back(&creature, true, None);
            creature.state.depth = to;
            for step in 0..24 {
                creature.state.presence.stride = step as f32 * 0.5;
                let body = BodyPresentation::for_creature(&creature);
                assert_eq!(body.clip, BodyClip::Gesture(Gesture::Skip));
                let now = shown_set_back(&creature, true, Some(shown));
                if now != shown {
                    assert!(
                        pose::skip_landing(usize::from(body.frame % 6)),
                        "changed size on frame {}, in the air",
                        body.frame
                    );
                    shown = now;
                }
            }
            assert_eq!(
                shown,
                creature.state.set_back(),
                "changed size skipping {from} to {to}"
            );
        }
    }
    assert!(skipped >= 3, "only {skipped} companions skipped");
}

/// Walking up or down a village path, a companion changes to its set-back size and back on a
/// planted step — a frame where a foot is just down — never mid-stride; standing, it changes as
/// soon as it is far enough back; and it is never set back with the village in.
#[test]
fn the_village_size_changes_on_a_planted_step() {
    let mut bodies = vec![measured(41)];
    for family in [BodyFamily::Blob, BodyFamily::SoftQuadruped] {
        let mut creature = measured(43);
        creature.appearance = genome(family);
        bodies.push(creature);
    }
    for plan in formiga_core::BodyPlan::ALL {
        let mut creature = measured(47);
        let mut design = formiga_core::CreatureDesign::modular([29; 32], 0, None);
        design.body = plan;
        creature.appearance.design = Some(design);
        bodies.push(creature);
    }
    for mut creature in bodies {
        creature.state.action = ActionKind::Traverse;
        creature.state.presence.stepping = true;
        for (from, to) in [(0.0, formiga_core::SET_BACK_DEPTH + 0.5), (6.0, 1.0)] {
            creature.state.depth = from;
            let mut shown = shown_set_back(&creature, true, None);
            assert_eq!(shown, creature.state.set_back());
            creature.state.depth = to;
            let mut changed_on = None;
            for step in 0..24 {
                creature.state.presence.stride = step as f32 * 0.5;
                let now = shown_set_back(&creature, true, Some(shown));
                if now != shown {
                    let frame = BodyPresentation::for_creature(&creature).frame;
                    changed_on = Some(frame);
                    assert!(
                        pose::footfall(&creature.appearance, usize::from(frame % 6)),
                        "changed size on frame {frame}, mid-stride"
                    );
                    shown = now;
                }
            }
            assert!(
                changed_on.is_some(),
                "never changed size walking {from} to {to}"
            );
            assert_eq!(shown, creature.state.set_back());
        }
        // Standing, at once; and never with the village in.
        creature.state.presence.stepping = false;
        creature.state.depth = formiga_core::SET_BACK_DEPTH + 1.0;
        assert!(shown_set_back(&creature, true, Some(false)));
        assert!(!shown_set_back(&creature, false, Some(true)));
    }
}

/// A hop is one action from the crouch to the touchdown, and how far through it the world says it
/// is decides what is drawn: the crouch it springs from, the leap rising and then coming down,
/// and, once down, the landing played from the touch to standing, with no shake after it. A toss
/// still lands on the landing clip by the time it has spent landing.
#[test]
fn a_hop_shows_the_crouch_then_the_leap_then_the_landing() {
    let mut creature = measured(83);
    creature.state.action = ActionKind::Landing;
    creature.state.action_elapsed = 0.1;
    let shown = |creature: &Creature| {
        let body = BodyPresentation::for_creature(creature);
        (body.clip, body.frame)
    };
    creature.state.presence.hop = Some(HopMoment::Gather(0.1));
    assert_eq!(shown(&creature).0, BodyClip::Gesture(Gesture::Crouch));
    for (across, frame) in [(0.1, 0), (0.4, 1), (0.7, 2), (0.9, 3)] {
        creature.state.presence.hop = Some(HopMoment::Flight(across));
        assert_eq!(shown(&creature), (BodyClip::Gesture(Gesture::Leap), frame));
    }

    // Touched down and standing: squashed on the touch, standing at the end, then resting.
    creature.state.action = ActionKind::Idle;
    creature.state.action_elapsed = 0.0;
    creature.state.presence.since = 0.0;
    creature.state.presence.after = Some((ActionKind::Landing, 0.0));
    creature.state.presence.hop = Some(HopMoment::Down(0.0));
    assert_eq!(shown(&creature), (BodyClip::Action(ActionKind::Landing), 0));
    creature.state.presence.hop = Some(HopMoment::Down(0.45));
    assert_eq!(shown(&creature), (BodyClip::Action(ActionKind::Landing), 3));
    creature.state.action_elapsed = 0.6;
    creature.state.presence.since = 0.6;
    creature.state.presence.after = Some((ActionKind::Landing, 0.6));
    creature.state.presence.hop = Some(HopMoment::Down(0.6));
    assert_eq!(
        shown(&creature).0,
        BodyClip::Action(ActionKind::Idle),
        "a hop it meant to take is not shaken off"
    );

    // Set down after a toss: the landing by the time spent landing, then the shake.
    creature.state.presence.hop = None;
    creature.state.action = ActionKind::Landing;
    creature.state.action_elapsed = 0.2;
    assert_eq!(shown(&creature), (BodyClip::Action(ActionKind::Landing), 1));
    creature.state.action = ActionKind::Idle;
    creature.state.action_elapsed = 0.1;
    creature.state.presence.since = 0.1;
    creature.state.presence.after = Some((ActionKind::Landing, 0.1));
    assert_eq!(shown(&creature).0, BodyClip::Gesture(Gesture::Shake));

    // Picked up out of the air, it is drawn carried.
    creature.state.action = ActionKind::Dragged;
    creature.state.presence.hop = Some(HopMoment::Flight(0.5));
    assert_eq!(shown(&creature).0, BodyClip::Action(ActionKind::Dragged));
}

/// The three original families and every modular plan, with and without limbs, and the fox.
fn every_body() -> Vec<(String, AppearanceGenome)> {
    let preview = measured(29).appearance;
    let mut bodies: Vec<(String, AppearanceGenome)> = [
        BodyFamily::Blob,
        BodyFamily::Hopper,
        BodyFamily::SoftQuadruped,
    ]
    .into_iter()
    .flat_map(|family| {
        [
            (format!("{family:?}"), genome(family)),
            (
                format!("fox {family:?}"),
                AppearanceGenome {
                    echo_fox: true,
                    ..genome(family)
                },
            ),
        ]
    })
    .collect();
    for limbs in 0..=2 {
        for plan in formiga_core::BodyPlan::ALL {
            let mut appearance = preview.clone();
            let mut design = formiga_core::CreatureDesign::modular([29; 32], 0, None);
            design.body = plan;
            design.classic.limbs = limbs;
            appearance.design = Some(design);
            bodies.push((format!("{plan:?} limbs {limbs}"), appearance));
        }
    }
    bodies
}

/// Sat on a window or on its doorstep, and asleep however it lies, a body breathes: four frames
/// of one breath, no two alike, and each a pixel's move from the one before, never a jump. A
/// seated breath is eight frames, the second breath the first again but for a flick of the tail
/// at its end, so the atlas keeps one cell for each frame alike.
#[test]
fn sitting_and_sleeping_bodies_breathe() {
    let breathing = [
        BodyClip::Action(ActionKind::Perch),
        BodyClip::Action(ActionKind::Homebound),
        BodyClip::Action(ActionKind::Sleep),
        BodyClip::Gesture(Gesture::Sprawl),
        BodyClip::Gesture(Gesture::Loaf),
    ];
    for clip in breathing {
        let spec = AnimationSpec::for_clip(clip);
        assert_eq!(spec.fps, 2, "{clip:?} breathes slowly");
        assert_eq!(spec.playback, PlaybackMode::Loop);
    }
    for (body, genome) in every_body() {
        for clip in breathing {
            let frames: Vec<_> = (0..AnimationSpec::for_clip(clip).frames)
                .map(|frame| CreatureRenderer::render_body_frame(&genome, clip, frame, false))
                .collect();
            // The top of the breath is never the bottom, and the breath has four frames. A body
            // already as wide or as tall as its plan draws one, or a cat whose ears are as tall
            // as they go, has a frame fewer to breathe with, but never fewer than three.
            assert_ne!(frames[0].canvas, frames[2].canvas, "{body}: {clip:?}");
            let distinct: std::collections::HashSet<_> = frames[..4]
                .iter()
                .map(|frame| frame.canvas.rgba_bytes())
                .collect();
            assert!(
                distinct.len() >= 3,
                "{body}: {clip:?} breathes in {} frames",
                distinct.len()
            );
            // The body moves a step at a time: its outline, the little z aside, never shifts by
            // more than a step from one frame to the next, the loop coming round included. A
            // step is a pixel, or two at the crown of a blob, whose one mass grows up from the
            // floor on both sides of its middle.
            let figure = |frame: &RenderedBodyFrame| {
                let mut canvas = frame.canvas.clone();
                let face = frame.face_anchor;
                for y in 0..FRAME_SIZE as i32 {
                    for x in (face.x + 6).max(0)..FRAME_SIZE as i32 {
                        if y < face.y - 3 {
                            canvas.set(x, y, Rgba::TRANSPARENT);
                        }
                    }
                }
                canvas.alpha_bounds().expect("drawn")
            };
            for a in 0..4 {
                let (one, other) = (figure(&frames[a]), figure(&frames[(a + 1) % 4]));
                let moved = [
                    one.0.abs_diff(other.0),
                    one.1.abs_diff(other.1),
                    one.2.abs_diff(other.2),
                    one.3.abs_diff(other.3),
                ];
                assert!(
                    moved.iter().all(|step| *step <= 2),
                    "{body}: {clip:?} jumps from frame {a} {one:?} to {other:?}"
                );
            }
            if frames.len() == 8 {
                for frame in 4..7 {
                    assert_eq!(
                        frames[frame],
                        frames[frame - 4],
                        "{body}: {clip:?} frame {frame} is the first breath again"
                    );
                }
                // A hopper's cotton tail sits where it is in every pose.
                if genome.design.is_none()
                    && !genome.echo_fox
                    && genome.family != BodyFamily::Hopper
                {
                    assert_ne!(
                        frames[7].canvas, frames[3].canvas,
                        "{body}: {clip:?} ends its second breath on a flick of the tail"
                    );
                }
            }
            // With motion reduced it holds the first frame, still.
            for frame in 1..AnimationSpec::for_clip(clip).frames {
                assert_eq!(
                    CreatureRenderer::render_body_frame(&genome, clip, frame, true),
                    CreatureRenderer::render_body_frame(&genome, clip, 0, true),
                    "{body}: {clip:?}"
                );
            }
        }
    }
}

/// The little z over a sleeper rises a pixel a frame for three pixels, fading as it goes, and
/// with motion reduced it stays put and solid.
#[test]
fn a_sleepers_z_rises_three_pixels_and_fades() {
    let colour = Rgba::new(200, 120, 60, 255);
    let face = PixelPoint { x: 22, y: 24 };
    let drawn = |frame: u8, reduce: bool| {
        let mut canvas = Canvas::new(FRAME_SIZE, FRAME_SIZE);
        draw_sleep_z(&mut canvas, face, colour, frame, reduce);
        let (_, top, _, _) = canvas.alpha_bounds().expect("a z");
        let alpha = canvas.pixels().iter().map(|pixel| pixel.a).max().unwrap();
        (top, alpha)
    };
    let frames: Vec<_> = (0..4).map(|frame| drawn(frame, false)).collect();
    assert_eq!(frames[0], (16, 255), "it starts where it always has, solid");
    for frame in 1..4 {
        assert_eq!(frames[frame].0 + 1, frames[frame - 1].0, "a pixel a frame");
        assert!(frames[frame].1 < frames[frame - 1].1, "fading");
    }
    assert!(frames[3].1 > 16, "still there on its last frame");
    assert_eq!(
        drawn(4, false),
        frames[0],
        "and a new one with the next breath"
    );
    for frame in 0..4 {
        assert_eq!(
            drawn(frame, true),
            frames[0],
            "held still with motion reduced"
        );
    }
    // Over a head near the top of the frame it never reaches the top row.
    let mut canvas = Canvas::new(FRAME_SIZE, FRAME_SIZE);
    draw_sleep_z(&mut canvas, PixelPoint { x: 22, y: 9 }, colour, 3, false);
    assert_eq!(canvas.alpha_bounds().expect("a z").1, 1);
}

/// A tail on the shared bob — riding a window — and a tail hanging from a ledge swing at half the
/// clip's rate: the same swing stepped every other frame. Carried, a body hangs still, its tail
/// with it (see `landing_holds_standing_a_leap_has_its_own_frames_and_a_carry_hangs_still`), and
/// investigating the cursor leans in with the pose of a look at the screen.
#[test]
fn tails_on_the_shared_bob_and_hanging_swing_at_half_rate() {
    let genome = genome(BodyFamily::SoftQuadruped);
    for action in [ActionKind::RideWindow, ActionKind::Dangle] {
        let sway: Vec<i32> = (0..8)
            .map(|frame| Pose::new(&genome, BodyClip::Action(action), frame, false).tail_sway)
            .collect();
        for pair in sway.chunks_exact(2) {
            assert_eq!(pair[0], pair[1], "{action:?} {sway:?}: every other frame");
        }
        assert!(
            sway.windows(2).any(|pair| pair[0] != pair[1]),
            "{action:?} {sway:?}: it still swings"
        );
        // Where it ticked with every frame before.
        let bob: Vec<i32> = (0..4)
            .map(|frame| Pose::new(&genome, BodyClip::Action(action), frame, false).bob)
            .collect();
        if action != ActionKind::Dangle {
            assert_eq!(
                bob,
                [0, 1, 0, 1],
                "{action:?}: the body still bobs at the clip's rate"
            );
        }
    }
}

/// Slipping through a narrow gap shows the squeeze's own pinched clip, moving or stopped in the
/// gap, never the walk or a rest: a foot shuffled each stride of ground covered, on both of its
/// frames, and never a frame past them.
#[test]
fn a_squeeze_shows_its_own_clip() {
    let squeeze = BodyClip::Action(ActionKind::SqueezeWindow);
    let frames = AnimationSpec::for_clip(squeeze).frames;
    let mut creature = measured(43);
    creature.state.action = ActionKind::SqueezeWindow;
    creature.state.presence.stepping = true;
    let mut seen = std::collections::BTreeSet::new();
    for step in 0..24 {
        creature.state.presence.stride = step as f32 * 0.5;
        let body = BodyPresentation::for_creature(&creature);
        assert_eq!(body.clip, squeeze, "squeezing through at stride {step}");
        assert!(body.frame < frames, "frame {} of {frames}", body.frame);
        seen.insert(body.frame);
    }
    assert_eq!(seen.len(), usize::from(frames), "both feet shuffle");
    creature.state.presence.stepping = false;
    for tenth in 0..20 {
        creature.state.action_elapsed = tenth as f32 / 10.0;
        let body = BodyPresentation::for_creature(&creature);
        assert_eq!(body.clip, squeeze, "stopped in the gap");
        assert!(body.frame < frames);
    }
    creature.state.presence = Presence::default();
    assert_eq!(BodyPresentation::for_creature(&creature).clip, squeeze);
}

/// A mini rests and gestures a little quicker and lighter than the adult it would be — the same
/// identity and temperament, only smaller — while its walk is left to its own shorter stride and
/// everything else keeps the adult's rate.
#[test]
fn a_mini_rests_and_gestures_quicker_than_its_adult() {
    for seed in [3_u8, 41, 97] {
        let adult = measured(seed);
        let mut mini = adult.clone();
        mini.role = formiga_core::CreatureRole::Mini {
            parent_id: adult.id,
        };
        let (grown, small) = (
            MotionSignature::for_creature(&adult),
            MotionSignature::for_creature(&mini),
        );
        let quicker = [
            BodyClip::Action(ActionKind::Idle),
            BodyClip::Action(ActionKind::Sleep),
            BodyClip::Action(ActionKind::Perch),
            BodyClip::Action(ActionKind::Greet),
            BodyClip::Gesture(Gesture::Bop),
            BodyClip::Gesture(Gesture::Groom),
            BodyClip::Gesture(Gesture::Watch),
            BodyClip::Gesture(Gesture::Loaf),
        ];
        for clip in quicker {
            let ratio = small.rate(clip) / grown.rate(clip);
            assert!(
                (ratio - MINI_PACE).abs() < 1e-4,
                "seed {seed}: {clip:?} plays {ratio}x the adult's rate"
            );
        }
        let same = [
            BodyClip::Action(ActionKind::Traverse),
            BodyClip::Action(ActionKind::Sprint),
            BodyClip::Action(ActionKind::Eat),
            BodyClip::Action(ActionKind::ClimbWindow),
        ];
        for clip in same {
            assert_eq!(
                small.rate(clip),
                grown.rate(clip),
                "seed {seed}: {clip:?} should keep the adult's rate"
            );
        }
        // The walk's steps are counted from the ground covered, the same for both.
        for stride in [0.0, 2.5, 7.0, 13.0] {
            assert_eq!(small.stride_frame(stride), grown.stride_frame(stride));
        }
        // Over the same ten seconds the mini goes round its bop and its rest beats more often.
        let changes = |motion: MotionSignature, clip: BodyClip| {
            (1..1000)
                .filter(|step| {
                    let (was, now) = ((step - 1) as f32 / 100.0, *step as f32 / 100.0);
                    motion.frame(clip, was) != motion.frame(clip, now)
                })
                .count()
        };
        let bop = BodyClip::Gesture(Gesture::Bop);
        assert!(changes(small, bop) > changes(grown, bop));
        // A one-shot gesture reaches its held last frame sooner.
        let held = |motion: MotionSignature| {
            (0..400)
                .map(|step| step as f32 / 100.0)
                .find(|at| motion.frame(Gesture::Stretch, *at) == 3)
                .expect("the stretch reaches the top")
        };
        assert!(held(small) < held(grown));
    }
}

/// A body that can be drawn turned walks side-on to the way it goes, runs side-on leant into
/// it, and walks away with its back to the screen; coming forward, with motion reduced, or on a
/// body nothing draws turned, it walks as it always has.
#[test]
fn a_walk_is_drawn_turned_the_way_it_goes() {
    use formiga_core::Turn;
    let mut blob = measured(41);
    blob.appearance.family = BodyFamily::Blob;
    blob.appearance.design = None;
    blob.appearance.sculpt = None;
    blob.appearance.echo_fox = false;
    assert!(crate::can_turn(&blob.appearance));
    blob.state.action = ActionKind::Traverse;
    blob.state.presence.stepping = true;
    let shown = |creature: &Creature| BodyPresentation::for_creature(creature).clip;
    let plain = shown(&blob);
    assert!(
        matches!(
            plain,
            BodyClip::Action(ActionKind::Traverse)
                | BodyClip::Gesture(Gesture::Skip | Gesture::Trudge)
        ),
        "coming forward it faces the screen: {plain:?}"
    );
    blob.state.presence.turn = Turn::Side;
    assert_eq!(shown(&blob), BodyClip::Gesture(Gesture::Stride));
    blob.state.action = ActionKind::Sprint;
    assert_eq!(shown(&blob), BodyClip::Gesture(Gesture::Dash));
    blob.state.action = ActionKind::Follow;
    blob.state.presence.turn = Turn::Back;
    assert_eq!(shown(&blob), BodyClip::Gesture(Gesture::Depart));
    // Standing, it faces the screen whichever way it was last turned.
    blob.state.presence.stepping = false;
    assert!(!matches!(
        shown(&blob),
        BodyClip::Gesture(Gesture::Stride | Gesture::Dash | Gesture::Depart)
    ));
    blob.state.presence.stepping = true;
    blob.state.presence.reduced = true;
    assert!(!matches!(
        shown(&blob),
        BodyClip::Gesture(Gesture::Stride | Gesture::Dash | Gesture::Depart)
    ));
    blob.state.presence.reduced = false;
    blob.appearance.family = BodyFamily::Hopper;
    assert!(!crate::can_turn(&blob.appearance));
    assert!(!matches!(
        shown(&blob),
        BodyClip::Gesture(Gesture::Stride | Gesture::Dash | Gesture::Depart)
    ));
}

/// A turned walk's frames are its own: six that differ, each with a face drawn in or none at
/// all, never the walk facing the screen; and a body nothing draws turned shows that walk
/// with its face in instead.
#[test]
fn turned_walks_are_drawn_for_bodies_that_turn_and_stood_in_for_the_rest() {
    for (name, genome) in every_body() {
        let eye = crate::palette_for(&genome).eye;
        for (turned, front) in [
            (Gesture::Stride, ActionKind::Traverse),
            (Gesture::Dash, ActionKind::Sprint),
            (Gesture::Depart, ActionKind::Traverse),
        ] {
            let frames: Vec<Canvas> = (0..6)
                .map(|frame| {
                    CreatureRenderer::render_body_frame(&genome, turned, frame, false).canvas
                })
                .collect();
            let plain = CreatureRenderer::render_body_frame(&genome, front, 0, false).canvas;
            let eyes = |canvas: &Canvas| canvas.pixels().iter().filter(|px| **px == eye).count();
            if !crate::walks_turned(&genome) {
                // A sculpted form colours its own eyes, so the face is told by the frame being
                // more than the bare walk's.
                let drawn = |canvas: &Canvas| canvas.pixels().iter().filter(|px| px.a > 0).count();
                assert_ne!(frames[0], plain, "{name} {turned:?}: its face is in");
                assert!(drawn(&frames[0]) >= drawn(&plain), "{name} {turned:?}");
                continue;
            }
            for pair in frames.windows(2) {
                assert_ne!(pair[0], pair[1], "{name} {turned:?} holds a frame");
            }
            assert_ne!(
                frames[0], plain,
                "{name} {turned:?} is the walk facing the screen"
            );
            if genome.echo_fox {
                // The fox draws its own eye, in its outline ink.
                continue;
            }
            if turned == Gesture::Depart {
                assert_eq!(eyes(&frames[0]), eyes(&plain), "{name}: a back has no face");
            } else {
                assert!(
                    eyes(&frames[0]) > eyes(&plain),
                    "{name} {turned:?} has an eye"
                );
            }
        }
    }
}

/// A climb is drawn turned the way it is made: side-on to the wall in the climb's own clips, and
/// with its back to the screen in the two that show it so, for a companion the world has turned
/// away. A body nothing draws turned climbs as it always has, whichever way it is turned.
#[test]
fn a_climb_is_drawn_turned_the_way_it_is_made() {
    use formiga_core::Turn;
    let mut blob = measured(41);
    blob.appearance.family = BodyFamily::Blob;
    blob.appearance.design = None;
    blob.appearance.sculpt = None;
    blob.appearance.echo_fox = false;
    assert!(crate::can_turn(&blob.appearance));
    blob.state.action = ActionKind::ClimbWindow;
    let shown = |creature: &Creature| BodyPresentation::for_creature(creature);
    let mantle = formiga_core::AttentionPose {
        target: blob.state.position,
        emotion: formiga_core::AttentionEmotion::Curious,
        hanging: 0.0,
        gesture: Some(Gesture::Mantle),
    };
    for turn in [Turn::Side, Turn::Front] {
        blob.state.presence.turn = turn;
        blob.state.attention = None;
        assert_eq!(shown(&blob).clip, BodyClip::Action(ActionKind::ClimbWindow));
        blob.state.attention = Some(mantle);
        assert_eq!(shown(&blob).clip, BodyClip::Gesture(Gesture::Mantle));
    }
    blob.state.presence.turn = Turn::Back;
    for elapsed in [0.0, 0.15, 0.31, 0.55, 0.9] {
        blob.state.action_elapsed = elapsed;
        blob.state.attention = None;
        let away = shown(&blob);
        assert_eq!(away.clip, BodyClip::Gesture(Gesture::Scale));
        blob.state.attention = Some(mantle);
        let crest = shown(&blob);
        assert_eq!(crest.clip, BodyClip::Gesture(Gesture::Crest));
        // On the same frame the climb and the mantle would show, so the height the world has
        // it at is the height its paws are drawn for.
        blob.state.presence.turn = Turn::Side;
        assert_eq!(shown(&blob).frame, crest.frame, "{elapsed}");
        blob.state.attention = None;
        assert_eq!(shown(&blob).frame, away.frame, "{elapsed}");
        blob.state.presence.turn = Turn::Back;
    }
    blob.state.attention = None;
    blob.appearance.family = BodyFamily::Hopper;
    assert!(!crate::can_turn(&blob.appearance));
    assert_eq!(shown(&blob).clip, BodyClip::Action(ActionKind::ClimbWindow));
}

/// Every frame of a climb is drawn turned to the wall for a body that turns: side-on with an
/// eye showing, and from behind with no face at all, each stroke's frames its own. The mantle
/// follows it round, until it stands on the ledge facing the screen the same way either time.
/// A body nothing draws turned shows the one climb and the one mantle it has for both.
#[test]
fn a_climb_and_its_mantle_are_drawn_both_ways_for_bodies_that_turn() {
    let climb = BodyClip::Action(ActionKind::ClimbWindow);
    let frames = |genome: &AppearanceGenome, clip: BodyClip| -> Vec<Canvas> {
        (0..AnimationSpec::for_clip(clip).frames)
            .map(|frame| CreatureRenderer::render_body_frame(genome, clip, frame, false).canvas)
            .collect()
    };
    for (name, genome) in every_body() {
        let eye = crate::palette_for(&genome).eye;
        let eyes = |canvas: &Canvas| canvas.pixels().iter().filter(|px| **px == eye).count();
        let side = frames(&genome, climb);
        let back = frames(&genome, Gesture::Scale.into());
        let mantle = frames(&genome, Gesture::Mantle.into());
        let crest = frames(&genome, Gesture::Crest.into());
        assert_eq!(
            (side.len(), mantle.len()),
            (back.len(), crest.len()),
            "{name}"
        );
        if !crate::can_turn(&genome) {
            assert_eq!(side, back, "{name}: the one climb it has");
            assert_eq!(mantle, crest, "{name}: the one mantle it has");
            continue;
        }
        for (way, strokes) in [("side-on", &side), ("from behind", &back)] {
            for pair in strokes.windows(2) {
                assert_ne!(pair[0], pair[1], "{name} {way} holds a frame");
            }
        }
        // Bare, as it stands: whatever of the eye's colour its coat or its markings carry.
        let bare = CreatureRenderer::render_body_frame(&genome, ActionKind::Idle, 0, true).canvas;
        for (frame, (side, back)) in side.iter().zip(&back).enumerate() {
            assert_ne!(side, back, "{name} frame {frame}");
            assert!(
                eyes(side) > eyes(&bare),
                "{name} frame {frame}: side-on has an eye"
            );
            assert!(
                eyes(back) <= eyes(&bare),
                "{name} frame {frame}: a back has no face"
            );
        }
        let turned = usize::from(formiga_core::MANTLE_PULL_FRAMES) + 2;
        for frame in 0..turned {
            assert_ne!(mantle[frame], crest[frame], "{name} mantle frame {frame}");
        }
        assert_eq!(
            mantle[turned..],
            crest[turned..],
            "{name}: stood, it faces the screen"
        );
    }
}

/// A climb seen from behind goes up a window's face with the middle of its frame
/// `formiga_core::CLIMB_BACK_INSET` pixels in from the window's edge. The simulation cannot see
/// the art, so this holds that to the frames: across generated companions, nothing a climber
/// seen from behind draws — a paw out to the side, a wing, a tail — is further from the middle
/// of its frame than that, so all of it is on the window.
#[test]
fn a_climb_seen_from_behind_is_all_on_the_windows_face() {
    const CENTRE: i32 = FRAME_SIZE as i32 / 2;
    let desktop = DesktopSnapshot::default();
    let mut turned = 0;
    for index in 0..120_u8 {
        let mut seed = [index; 32];
        seed[1] = index.wrapping_mul(37);
        let modular =
            World::preview_adult(seed, time::OffsetDateTime::UNIX_EPOCH, &desktop).appearance;
        let mut classic = modular.clone();
        classic.design = None;
        for genome in [modular, classic] {
            if !crate::can_turn(&genome) {
                continue;
            }
            turned += 1;
            for clip in [Gesture::Scale, Gesture::Crest] {
                for frame in 0..=formiga_core::MANTLE_PULL_FRAMES {
                    let body = CreatureRenderer::render_body_frame(&genome, clip, frame, false);
                    let (left, _, right, _) = body.canvas.alpha_bounds().expect("drawn");
                    let reach = (CENTRE - left as i32).max(right as i32 + 1 - CENTRE);
                    assert!(
                        reach as f32 <= formiga_core::CLIMB_BACK_INSET,
                        "{clip:?} frame {frame} draws {reach} from the middle of its frame"
                    );
                }
            }
        }
    }
    assert!(turned > 60, "{turned} companions that turn");
}

#[test]
fn a_flip_turns_all_the_way_opens_to_land_and_stops_for_reduced_motion() {
    use formiga_core::AirMove;
    let mut c = measured(18);
    c.state.action = ActionKind::Tossed;
    for right in [true, false] {
        c.state.facing_right = right;
        let direction = if right { 1.0 } else { -1.0 };
        let mut angles = Vec::new();
        for frame in 0..=20 {
            c.state.presence.air = Some(AirMove::Flip(frame as f32 / 20.0));
            let body = BodyPresentation::for_creature(&c);
            assert!(body.frame < AnimationSpec::for_clip(body.clip).frames);
            if frame == 10 {
                assert_eq!(body.clip, BodyClip::Action(ActionKind::Tossed));
            }
            if let Some(turn) = AirTurn::for_creature(&c) {
                angles.push(turn.radians * direction);
                let (dx, dy) = turn.rotate(4.5, -10.5);
                assert_eq!(turn.source(24.0 + dx, 24.0 + dy), Some((28, 13)));
            }
        }
        assert!(angles.first().unwrap().abs() < 0.001);
        assert!(
            angles
                .windows(2)
                .all(|pair| (pair[1] - pair[0]).abs() < 0.65)
        );
        assert!(*angles.last().unwrap() > 6.2);
        assert!(AirTurn::for_creature(&c).is_none());
        assert_eq!(BodyPresentation::for_creature(&c).frame, 3);
    }
    c.state.presence.air = Some(AirMove::Tumble(0.3));
    assert!(AirTurn::for_creature(&c).is_some());
    c.state.presence.reduced = true;
    assert!(AirTurn::for_creature(&c).is_none());
    let still = BodyPresentation::for_creature(&c);
    c.state.presence.air = Some(AirMove::Tumble(0.56));
    assert_eq!(BodyPresentation::for_creature(&c), still);
}
