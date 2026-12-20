//! Descents with a known destination and free falls share the same poses. Only a free
//! fall can change where it lands. Nothing here consumes the colony's random streams.
use super::*;
use std::f32::consts::{PI, TAU};

impl AppearanceGenome {
    /// Follow the body actually on display, including a sculpt that replaces its recipe.
    pub fn has_wings(&self) -> bool {
        !self.echo_fox
            && self.sculpt.as_ref().map_or_else(
                || {
                    self.design
                        .is_some_and(|d| d.body == BodyPlan::Winged || d.details.wings != 0)
                },
                |sculpt| sculpt.part(forms::Slot::Wings).is_some(),
            )
    }
}

/// A distracted or very impulsive companion misses its tuck. Older companions have
/// no named temperament, but still have a head for heights (or a lack of one).
fn sure_footed(creature: &Creature) -> bool {
    let axes = creature.temperament().axes;
    axes.boldness >= 0.32
        && axes.impulsiveness < 0.8
        && !creature
            .traits()
            .iter()
            .any(|t| matches!(t, Trait::Distractible | Trait::Messy | Trait::Reckless))
}

/// Run the descent, including its poses and steering, at 80% speed. Only
/// the part of a tick past the apex or the takeoff crouch is slowed.
const FALL_SPEED: f32 = 0.8;

pub(super) fn fall_step(dt: f32, until_descent: f32) -> f32 {
    let before = until_descent.max(0.0).min(dt);
    before + (dt - before) * FALL_SPEED
}

impl WindowJourney {
    /// A drop can continue in either the wandering or homebound loop. Keep
    /// the same clock across that handoff. Skip jumps with a rising arc
    /// and scenes timed to another companion, such as a rescue.
    pub(super) fn advance_with_fall_speed(&mut self, dt: f32, free: bool) -> JourneyStep {
        if free && let Self::Hop(hop) = self {
            let drop = hop.target.y - hop.start.y;
            // The initial slope of a ballistic hop is drop - 4 * lift.
            let descending = hop.lift == 0.0 || (hop.ballistic && drop >= 4.0 * hop.lift);
            if hop.surface.kind == SurfaceKind::ScreenFloor && drop > 0.0 && descending {
                let step = fall_step(dt, -hop.elapsed);
                return self.advance(step);
            }
        }
        self.advance(dt)
    }
}

const MIN_DROP: f32 = 72.0;
pub(super) const TURN_SECS: f32 = 0.55;

/// A voluntary descent winds up on the ledge. Most bodies accelerate all
/// the way down. Wings buy time to bank and return to the chosen mark.
pub(super) fn roaming_drop(
    creature: &Creature,
    monitor_id: MonitorId,
    target: Point,
    reduced: bool,
) -> WindowJourney {
    let start = creature.state.position;
    let drop = target.y - start.y;
    let tall = !reduced && drop >= MIN_DROP && (target.x - start.x).abs() < 1.0;
    let ballistic = tall && !creature.appearance.has_wings();
    let duration = if ballistic {
        (2.0 * drop / 820.0).sqrt().max(0.7)
    } else if tall {
        (drop / 180.0).clamp(0.8, 3.0)
    } else {
        (start.distance(target) / 180.0).max(0.1)
    };
    WindowJourney::Hop(HopJourney {
        start,
        target,
        surface: SurfaceAttachment {
            kind: SurfaceKind::ScreenFloor,
            monitor_id,
            window_key: None,
            relative_x: 0.5,
        },
        elapsed: if tall { -HOP_GATHER_SECS } else { 0.0 },
        duration,
        // Subtracting this lift from the chord gives y = drop * progress².
        lift: if ballistic { drop * 0.25 } else { 0.0 },
        ballistic,
    })
}

/// Mix in a second descent on alternate climbs. A hop to meet a friend or
/// cross a gap keeps its trajectory.
fn alternate_drop(c: &Creature, hop: &HopJourney) -> bool {
    c.memory.window_climbs % 2 == 1
        && c.state.attention.is_none()
        && hop.surface.kind == SurfaceKind::ScreenFloor
        && (hop.target.x - hop.start.x).abs() < 1.0
        && (hop.ballistic || hop.lift == 0.0)
}

/// No tricks on a little hop, a level crossing, or while somebody is holding it up.
pub(super) fn descent(creature: &Creature, journey: &WindowJourney) -> Option<AirMove> {
    let WindowJourney::Hop(hop) = journey else {
        return None;
    };
    let progress = hop.elapsed / hop.duration;
    if hop.target.y - hop.start.y < MIN_DROP || hop.duration < TURN_SECS || progress <= 0.05 {
        return None;
    }
    if creature.state.play_shown().is_some() {
        return None;
    }
    if alternate_drop(creature, hop) {
        return Some(if creature.appearance.has_wings() {
            AirMove::Flutter(progress)
        } else if sure_footed(creature) {
            AirMove::Dive(progress)
        } else {
            AirMove::Swoon {
                seconds: hop.elapsed,
                recovery: ((progress - 0.70) / 0.30).clamp(0.0, 1.0),
            }
        });
    }
    if creature.appearance.has_wings() {
        let bank = (PI * progress).sin() * (TAU * progress).cos();
        Some(AirMove::Glide {
            seconds: hop.elapsed,
            bank,
        })
    } else if sure_footed(creature) {
        // Even on a long descent the turn itself takes at most a second.
        Some(AirMove::Flip(
            (hop.elapsed / hop.duration.min(1.05)).min(1.0),
        ))
    } else {
        Some(AirMove::Tumble(hop.elapsed))
    }
}

/// Coming straight down off a ledge, sail out and bank back to the chosen spot.
/// The whole curve fits in one allowed rectangle, even beside a habitat exclusion.
/// Directed leaps (including a friend's catch) keep their exact trajectories.
pub(super) fn glide_path(
    creature: &Creature,
    hop: &HopJourney,
    desktop: &DesktopSnapshot,
    settings: &Settings,
    point: &mut Point,
) {
    if hop.ballistic
        || hop.lift != 0.0
        || hop.surface.kind != SurfaceKind::ScreenFloor
        || (hop.start.x - hop.target.x).abs() > 1.0
        || hop.target.y - hop.start.y < MIN_DROP
        || hop.duration < TURN_SECS
        || hop.elapsed <= 0.0
        || hop.elapsed >= hop.duration
    {
        return;
    }
    let Some(monitor) = desktop
        .monitors
        .iter()
        .find(|m| m.id == hop.surface.monitor_id)
    else {
        return;
    };
    let half = body_half_width(monitor, settings.display_scale);
    let Some(region) = accessible_regions(&settings.habitat, monitor)
        .into_iter()
        .find(|r| r.contains(hop.start) && r.contains(hop.target))
    else {
        return;
    };
    let (left, right) = standing_span(region.x, region.right(), half);
    let room = if right - hop.start.x >= hop.start.x - left {
        right - hop.start.x
    } else {
        left - hop.start.x
    };
    let p = hop.elapsed / hop.duration;
    if alternate_drop(creature, hop) {
        // Brake twice, rising briefly after each downstroke. This curve
        // stays between the takeoff and landing even on a shallow drop.
        let descent = p + 1.65 * (2.0 * TAU * p).sin() / (2.0 * TAU);
        point.y = lerp(hop.start.y, hop.target.y, descent);
        return;
    }
    let reach = (hop.duration * 52.0).min(128.0);
    let arc = (PI * p).sin();
    point.x = (point.x + room.clamp(-reach, reach) * arc).clamp(left, right);
    // Dip to gather speed, catch the air through the turn, then flare.
    point.y = lerp(hop.start.y, hop.target.y, p - (2.0 * TAU * p).sin() * 0.045);
}

/// Keep the first release familiar. After that each companion alternates its
/// wing moves and tries both other tricks before repeating the first. A short
/// release costs no turn. The order is personal and independent of colony RNG.
#[derive(Clone, Copy, Default)]
pub(super) struct Repertoire {
    controlled: u8,
    clumsy: u8,
    hover: bool,
}

impl Repertoire {
    pub(super) fn choose(&mut self, c: &Creature, launch: TossFlight, duration: f32) -> TossFlight {
        use TossFlight::*;
        let next = |counter: &mut u8| {
            let pick = *counter;
            *counter = (pick + 1 + (c.behavior_seed[1] & 1)) % 3;
            pick
        };
        match launch {
            Throw if duration < TURN_SECS => Brace,
            Throw => match next(&mut self.controlled) {
                0 => Flip(duration),
                1 => Dive(duration),
                _ => Cannonball {
                    bounces: 0,
                    impact: 0.0,
                },
            },
            Tumble if duration >= TURN_SECS && c.state.attention.is_none() => {
                match next(&mut self.clumsy) {
                    0 => Tumble,
                    1 => AirRun {
                        apex: (-c.state.velocity.y / TOSS_GRAVITY).max(0.0),
                    },
                    _ => Swoon,
                }
            }
            Wings { open, .. } if duration >= TURN_SECS && c.state.attention.is_none() => {
                self.hover = !self.hover;
                if self.hover { launch } else { Flutter { open } }
            }
            _ => launch,
        }
    }
}

/// Free flight is chosen once, at release. The opening time of a glide is measured
/// from release too, so a long throw up still gets its full rise.
#[derive(Clone, Copy, Debug)]
pub(super) enum TossFlight {
    Throw,
    Tumble,
    Rebound {
        impact: f32,
        duration: f32,
        swoon: bool,
    },
    AirRun {
        apex: f32,
    },
    Swoon,
    Dive(f32),
    Cannonball {
        bounces: u8,
        impact: f32,
    },
    Flutter {
        open: f32,
    },
    WallSlide {
        start: f32,
        side: f32,
    },
    Kick {
        start: f32,
    },
    Brace,
    Flip(f32),
    Wings {
        open: f32,
        direction: f32,
    },
}

impl TossFlight {
    pub(super) fn dizzy(self) -> bool {
        matches!(
            self,
            Self::Tumble | Self::Rebound { .. } | Self::Swoon | Self::AirRun { .. }
        )
    }

    pub(super) fn bounced(self) -> bool {
        matches!(
            self,
            Self::Rebound { .. } | Self::Cannonball { bounces: 1.., .. }
        )
    }

    pub(super) fn launch(creature: &Creature, velocity: Point, accident: bool) -> Self {
        if creature.appearance.has_wings() {
            let right = if velocity.x.abs() < 1.0 {
                creature.state.facing_right
            } else {
                velocity.x > 0.0
            };
            Self::Wings {
                open: (-velocity.y / TOSS_GRAVITY).max(0.0) + 0.1,
                direction: if right { 1.0 } else { -1.0 },
            }
        } else if accident || !sure_footed(creature) {
            Self::Tumble
        } else {
            // The first step measures the room to turn against the live supports.
            Self::Throw
        }
    }
}

impl TossState {
    pub(super) fn air_move(&self, velocity: Point) -> Option<AirMove> {
        match self.flight {
            TossFlight::Tumble => Some(AirMove::Tumble(self.elapsed)),
            TossFlight::AirRun { apex } => Some(AirMove::AirRun(self.elapsed - apex)),
            TossFlight::Swoon => Some(AirMove::Swoon {
                seconds: self.elapsed,
                recovery: 0.0,
            }),
            TossFlight::Dive(duration) => Some(AirMove::Dive((self.elapsed / duration).min(1.0))),
            TossFlight::Cannonball { bounces, impact } => Some(AirMove::Cannonball {
                seconds: self.elapsed - impact,
                bounces,
            }),
            TossFlight::Flutter { open } => Some(AirMove::Flutter(self.elapsed - open)),
            TossFlight::WallSlide { start, .. } => Some(AirMove::WallSlide(self.elapsed - start)),
            TossFlight::Rebound {
                impact,
                duration,
                swoon: true,
            } => Some(AirMove::Swoon {
                seconds: impact,
                recovery: ((self.elapsed - impact) / duration).clamp(0.0, 1.0),
            }),
            TossFlight::Rebound {
                impact,
                duration,
                swoon: false,
            } => Some(AirMove::Rebound {
                impact,
                progress: ((self.elapsed - impact) / duration).clamp(0.0, 1.0),
            }),
            TossFlight::Kick { start } => Some(AirMove::WallKick(self.elapsed - start)),
            TossFlight::Brace => Some(AirMove::Flip(1.0)),
            TossFlight::Flip(duration) => Some(AirMove::Flip((self.elapsed / duration).min(1.0))),
            TossFlight::Wings { open, .. } => Some(AirMove::Glide {
                seconds: (self.elapsed - open).max(0.0),
                bank: (velocity.x / 165.0).clamp(-1.0, 1.0),
            }),
            TossFlight::Throw => None,
        }
    }

    /// Catch the outer edge of the screen, never the seam to another display.
    /// The feet stop just inside the edge so the reaching paws meet it.
    fn catch_wall(
        &mut self,
        c: &mut Creature,
        desktop: &DesktopSnapshot,
        policy: &HabitatPolicy,
        scale: u8,
        dt: f32,
    ) {
        let state = &mut c.state;
        let vx = state.velocity.x;
        if vx.abs() < 95.0
            || state.attention.is_some()
            || self.elapsed > 1.5
            || !matches!(
                self.flight,
                TossFlight::Tumble
                    | TossFlight::Swoon
                    | TossFlight::Brace
                    | TossFlight::Flip(_)
                    | TossFlight::Dive(_)
                    | TossFlight::Cannonball { bounces: 0, .. }
                    | TossFlight::AirRun { .. }
            )
        {
            return;
        }
        let p = state.position;
        let Some(monitor) = desktop.monitors.iter().find(|m| m.bounds.contains(p)) else {
            return;
        };
        let side = vx.signum();
        let edge = if side > 0.0 {
            monitor.bounds.right()
        } else {
            monitor.bounds.x
        };
        // A slide uses the climb frames in reverse, so use the same grip
        // distance as a climb, including the extra reach of a long body.
        let unit = spacing::frame_width(scale, monitor.scale_factor) / CREATURE_ART_WIDTH;
        let reach = (climb_grip_reach(&c.appearance) - CLIMB_GRIP_OVER_EDGE) * unit;
        let gap = (edge - p.x) * side - reach;
        if gap < -reach
            || gap > vx.abs() * dt
            || desktop.monitors.iter().any(|m| {
                m.bounds.contains(Point {
                    x: edge + side,
                    ..p
                })
            })
        {
            return;
        }
        let contact = Point {
            x: edge - side * reach,
            ..p
        };
        if !accessible_regions(policy, monitor).iter().any(|r| {
            r.contains(p)
                && r.contains(contact)
                && r.bottom() - p.y > 85.0
                && r.width > 2.0 * reach + 80.0
        }) {
            return;
        }
        self.flight = TossFlight::WallSlide {
            start: self.elapsed,
            side,
        };
        state.facing_right = side > 0.0;
        state.velocity.x = (contact.x - p.x) / dt;
        state.velocity.y = 0.0;
    }

    /// Apply lift, a moment of suspension, or a push off the wall after gravity.
    /// A banking turn eases through zero horizontal speed. Near a wall, turn
    /// back early and trim the step to keep a wing inside the habitat.
    pub(super) fn steer(
        &mut self,
        creature: &mut Creature,
        desktop: &DesktopSnapshot,
        policy: &HabitatPolicy,
        scale: u8,
        dt: f32,
    ) {
        if dt <= 0.0 {
            return;
        }
        self.catch_wall(creature, desktop, policy, scale, dt);
        let v = &mut creature.state.velocity;
        match self.flight {
            TossFlight::AirRun { apex } if (0.0..0.45).contains(&(self.elapsed - apex)) => {
                // Feet still going when the ground runs out. Gravity resumes at the double take.
                v.y = 0.0;
            }
            TossFlight::WallSlide { start, side } => {
                let t = self.elapsed - start;
                if t >= 0.55 {
                    *v = Point {
                        x: -side * 205.0,
                        y: -145.0,
                    };
                    self.flight = TossFlight::Kick {
                        start: self.elapsed,
                    };
                } else if t > 0.0 {
                    v.x = 0.0;
                    v.y = 38.0 + 145.0 * t + 30.0 * (t * TAU * 5.0).sin();
                }
                return;
            }
            _ => {}
        }
        let (open, direction) = match &mut self.flight {
            TossFlight::Wings { open, direction } => (*open, Some(direction)),
            TossFlight::Flutter { open } => (*open, None),
            _ => return,
        };
        let t = self.elapsed - open;
        if t < 0.0 {
            return;
        }
        let state = &mut creature.state;
        let Some(monitor) = desktop
            .monitors
            .iter()
            .find(|m| m.bounds.contains(state.position))
        else {
            return;
        };
        let Some(region) = accessible_regions(policy, monitor)
            .into_iter()
            .find(|r| r.contains(state.position))
        else {
            return;
        };
        let (lo, hi) = standing_span(region.x, region.right(), body_half_width(monitor, scale));
        let x = state.position.x;
        if !(lo..=hi).contains(&x) {
            return;
        }
        // Keep lateral momentum inside the same walls as the glide runs out.
        if t >= 1.35 {
            state.velocity.x = state.velocity.x.clamp((lo - x) / dt, (hi - x) / dt);
            return;
        }
        let Some(direction) = direction else {
            // Two bursts of lift. The wings briefly beat faster than gravity
            // pulls, then tire and let the last part of the drop through.
            let v = &mut state.velocity;
            v.x *= (-5.0 * dt).exp();
            v.x = v.x.clamp((lo - x) / dt, (hi - x) / dt);
            v.y = if t < 1.0 {
                (95.0 - 220.0 * (t * TAU / 0.5).cos()).max((region.y - state.position.y) / dt)
            } else {
                v.y.min(255.0)
            };
            return;
        };
        let turn = (t * PI / 1.35).cos();
        let target = *direction * 175.0 * turn;
        if hi - lo < 32.0 {
            state.velocity.x = 0.0;
            state.velocity.y = state.velocity.y.min(185.0);
            return;
        }
        if (target < 0.0 && x - lo < 16.0) || (target > 0.0 && hi - x < 16.0) {
            *direction = -*direction;
        }
        let v = &mut state.velocity;
        v.x = lerp(v.x, *direction * 175.0 * turn, (dt * 7.0).min(1.0));
        v.x = v.x.clamp((lo - x) / dt, (hi - x) / dt);
        let sink = 145.0 + 55.0 * turn.abs();
        v.y = v.y.min(sink.max(v.y * (1.0 - 5.0 * dt)));
    }
}
