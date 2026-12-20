//! Keeping each creature's [`Presence`] up to date: whether its own feet are carrying it, since
//! when, how far, and a clock for its eyes.
//!
//! Every action moves a creature its own way — a walk by its velocity, a journey home along a
//! path, a shuffle out of a friend's way, a window carrying whoever stands on it — so the one
//! honest measure of whether it is walking is where it has got to. This pass reads that at the
//! end of each tick and writes nothing anything else in the simulation reads, so it cannot change
//! what a colony does: only how the art draws it doing it.

use super::*;

/// Slower than this along the ground, in points a second, a creature is standing, however it is
/// being nudged. The slowest walk anything does is a tow at sixteen.
const STEPPING_PACE: f32 = 6.0;
/// How long a change between stepping and standing has to hold before it shows, in seconds:
/// two ticks of a moving colony, so a single tick's nudge is never drawn as a step.
const SETTLE_SECS: f32 = 0.1;
/// How long a creature keeps stepping or standing at the least, once it has started, in seconds,
/// so one hovering at the edge of where it means to stop is not drawn flickering between the two.
const HOLD_SECS: f32 = 0.25;
/// Further than this in one tick, in points, is a jump — a hop across a gap, a new display, a
/// colony arriving — and is not counted as walking.
const JUMP_POINTS: f32 = 40.0;
/// How long one whole walking stride is, against the body's own size: a little under half of
/// it. Six frames make a stride, so this sets how fast the feet go for how fast the ground goes
/// by. At the default size and an average companion's pace it is the ten frames a second the walk
/// has always played at, so the walk itself looks as it did; what changes is that a slow
/// stroller steps slowly, a busy one briskly, and a mini patters.
const WALK_STRIDE: f32 = 0.4;
/// A run's stride, against the body: twice a walk's and a little more, its legs stretched out.
const RUN_STRIDE: f32 = 0.83;
/// However fast or slow the ground goes by, the feet keep within these, in frames a second: any
/// slower and a step reads as the picture sticking, any faster as a blur.
const WALK_FRAMES_PER_SEC: std::ops::RangeInclusive<f32> = 7.0..=15.0;
const RUN_FRAMES_PER_SEC: std::ops::RangeInclusive<f32> = 9.0..=18.0;
/// How long its feet have to carry a walking creature a new way before it is drawn turned that
/// way, in seconds: three ticks, so a step or two round a corner of a path is not a spin.
const TURN_SECS: f32 = 0.15;
/// How much further back or forward than along a walk has to go, to be a walk away or a walk
/// toward the screen rather than a walk along.
const AWAY_SHARE: f32 = 1.0;
/// How long what a creature last did is remembered after it stops, in seconds: long enough for
/// a stretch on waking or a shake on being set down.
const AFTER_SECS: f32 = 3.0;
/// The clock goes round every two hours, which keeps it precise; the eyes never notice.
const CLOCK_ROUND_SECS: f32 = 7_200.0;
/// The stride count goes round too, at a whole number of six-frame strides.
const STRIDE_ROUND: f32 = 6.0 * 10_000.0;

impl World {
    /// Measure where everyone has got to since the last tick. Called once, at the end of every
    /// tick, paused or not: paused, with no time passing, so its clocks hold still while where
    /// everyone stands is still kept up to date.
    pub(super) fn carry_presence(&mut self, dt: f32, desktop: &DesktopSnapshot) {
        let display_scale = f32::from(self.save.settings.display_scale.max(1));
        let reduced = self.save.settings.reduce_motion;
        for creature in &mut self.save.creatures {
            let pixels_per_point = desktop
                .monitors
                .iter()
                .find(|monitor| monitor.id == creature.state.surface.monitor_id)
                .map_or(1.0, |monitor| monitor.scale_factor.max(0.1))
                / display_scale;
            creature.state.presence.reduced = reduced;
            // Whatever is carrying it through a hop: its own journey, a wonder it is on its way
            // to, or a plan about the village taking it up onto its roof.
            let hop = self
                .window_journeys
                .get(&creature.id)
                .and_then(WindowJourney::hop_moment)
                .or_else(|| {
                    self.village_life
                        .get(&creature.id)
                        .and_then(village_life::VillageActivity::hop_moment)
                })
                .or_else(|| self.wonders.hop_moment(creature.id));
            creature.state.presence.air = if reduced {
                None
            } else if let Some(toss) = self.tosses.get(&creature.id) {
                toss.air_move(creature.state.velocity)
            } else {
                self.window_journeys
                    .get(&creature.id)
                    .and_then(|journey| flight::descent(creature, journey))
            };
            carry(creature, dt, desktop, pixels_per_point);
            follow_hop(creature, hop, dt);
        }
    }
}

/// Keeps up where a creature is in a hop, given where whatever is carrying it says it is this
/// tick (`None` once nothing is). The tick a hop stops carrying it while it was in the air, it
/// has touched down, and it counts the time since for as long as it keeps its feet — until
/// something picks it up, throws it, or it sets off on another hop.
fn follow_hop(creature: &mut Creature, struck: Option<HopMoment>, dt: f32) {
    let handled = matches!(
        creature.state.action,
        ActionKind::Dragged | ActionKind::Tossed | ActionKind::Dangle | ActionKind::ClimbWindow
    );
    let presence = &mut creature.state.presence;
    presence.hop = match (struck, presence.hop) {
        (Some(moment), _) => Some(moment),
        _ if handled => None,
        (None, Some(HopMoment::Flight(_))) => Some(HopMoment::Down(0.0)),
        (None, Some(HopMoment::Down(since))) if since < AFTER_SECS => {
            Some(HopMoment::Down(since + dt.max(0.0)))
        }
        _ => None,
    };
}

/// Where a creature is standing now, as [`Presence`] measures it: its contact point, and the
/// window it stands on with where that window's left edge is.
fn mark(creature: &Creature, desktop: &DesktopSnapshot) -> PresenceMark {
    let surface = &creature.state.surface;
    PresenceMark {
        x: creature.state.position.x,
        depth: creature.state.depth,
        window: surface.window_key.and_then(|key| {
            desktop
                .windows
                .iter()
                .find(|window| window.key == key)
                .map(|window| (key, window.bounds.x))
        }),
    }
}

/// Whether what a creature is doing moves it some other way than on its own feet: in a hand, in
/// the air, up a window, hanging from one or carried along on it, or out of sight.
fn carried(creature: &Creature) -> bool {
    creature.state.indoors
        || creature.state.arrival_delay_secs > 0.0
        || creature
            .state
            .attention
            .is_some_and(|pose| pose.hanging > 0.0)
        || matches!(
            creature.state.action,
            ActionKind::Dragged
                | ActionKind::Tossed
                | ActionKind::Landing
                | ActionKind::ClimbWindow
                | ActionKind::Dangle
                | ActionKind::RideWindow
        )
        // Asleep, it is only ever towed or wriggling over; on its way to bed it walks.
        || (creature.state.action == ActionKind::Sleep && !creature.state.walking_to_sleep())
}

pub(super) fn carry(
    creature: &mut Creature,
    dt: f32,
    desktop: &DesktopSnapshot,
    pixels_per_point: f32,
) {
    let now = mark(creature, desktop);
    let carried = carried(creature);
    let logical_size = f32::from(creature.appearance.logical_size.max(8));
    let running = creature.state.action == ActionKind::Sprint;
    // Setting out on a walk shows from its first step: the walk says it is going somewhere, and
    // its feet agree. Anything else that moves it waits a moment to be sure.
    let setting_out = creature.state.walking_to_sleep()
        || matches!(
            creature.state.action,
            ActionKind::Traverse
                | ActionKind::Follow
                | ActionKind::Sprint
                | ActionKind::SqueezeWindow
        );
    let action = creature.state.action;
    let presence = &mut creature.state.presence;
    let dt = dt.max(0.0);
    presence.clock = (presence.clock + dt) % CLOCK_ROUND_SECS;
    presence.since += dt;
    // What it has just stopped doing, kept for as long as a moment after it could matter.
    presence.after = match (presence.last_action, presence.after) {
        (Some(was), _) if was != action => Some((was, 0.0)),
        (_, Some((was, ago))) if ago < AFTER_SECS => Some((was, ago + dt)),
        _ => None,
    };
    presence.last_action = Some(action);
    // How far back into the village it went this tick, in points; forward is negative.
    let away = presence
        .last
        .map_or(0.0, |was| (now.depth - was.depth) / pixels_per_point);
    let walked = match presence.last {
        // On the same window, how far it went less how far the window went: a window dragged
        // with a creature on it carries the creature, and that is not walking.
        Some(PresenceMark {
            x: was_x,
            window: Some((was_on, was_left)),
            ..
        }) if now.window.is_some_and(|(key, _)| key == was_on) => {
            let carried = now.window.map_or(0.0, |(_, left)| left - was_left);
            (now.x - was_x - carried).abs()
        }
        // Up or down a path in the village is walking too, a shelter pixel back for every one
        // the drawing rises.
        Some(was) => (now.x - was.x).abs() + (now.depth - was.depth).abs() / pixels_per_point,
        None => 0.0,
    };
    let first = presence.last.is_none();
    presence.last = Some(now);
    let moving =
        !first && !carried && dt > 0.0 && walked <= JUMP_POINTS && walked >= STEPPING_PACE * dt;
    if moving {
        let (stride, rates) = if running {
            (RUN_STRIDE, RUN_FRAMES_PER_SEC)
        } else {
            (WALK_STRIDE, WALK_FRAMES_PER_SEC)
        };
        let frame_length = logical_size * stride / 6.0;
        let frames =
            (walked * pixels_per_point / frame_length).clamp(rates.start() * dt, rates.end() * dt);
        presence.stride = (presence.stride + frames) % STRIDE_ROUND;
    }
    // Which way its feet are taking it: along, side-on to whoever is watching, unless it is
    // going back or coming forward a good deal more than along.
    let heading = if !moving {
        None
    } else if away.abs() > (walked - away.abs()).max(0.0) * AWAY_SHARE {
        Some(if away > 0.0 { Turn::Back } else { Turn::Front })
    } else {
        Some(Turn::Side)
    };
    match heading {
        Some(heading) if heading != presence.turn && presence.stepping => {
            presence.turning += dt;
            if presence.turning >= TURN_SECS {
                presence.turn = heading;
                presence.turning = 0.0;
            }
        }
        // Setting off, it turns the way it is going with its first step.
        Some(heading) if !presence.stepping => {
            presence.turn = heading;
            presence.turning = 0.0;
        }
        _ => presence.turning = 0.0,
    }
    if carried {
        // Whatever carried it, it lands standing.
        if presence.stepping {
            presence.stepping = false;
            presence.since = 0.0;
        }
        presence.pending = 0.0;
        return;
    }
    if moving == presence.stepping {
        presence.pending = 0.0;
        return;
    }
    presence.pending += dt;
    let sure = (moving && setting_out) || presence.pending >= SETTLE_SECS;
    if sure && presence.since >= HOLD_SECS {
        presence.stepping = moving;
        presence.since = 0.0;
        presence.pending = 0.0;
        if moving {
            // Setting off starts on the stride's first footfall.
            presence.stride = 0.0;
        }
    }
}
