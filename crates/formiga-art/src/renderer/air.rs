//! The whole drawing turns about the centre of its frame, including the separate
//! face. A turn costs no atlas cells, and never rotates the shadow or a bubble.
use super::*;
use formiga_core::AirMove;
use std::f32::consts::TAU;

pub(super) fn movement(creature: &Creature) -> Option<AirMove> {
    let state = &creature.state;
    if state.presence.reduced
        || state.play_shown().is_some()
        || !matches!(state.action, ActionKind::Tossed | ActionKind::Landing)
    {
        return None;
    }
    state.presence.air
}

pub(super) fn pose(creature: &Creature) -> Option<BodyPresentation> {
    let leap = BodyClip::Gesture(Gesture::Leap);
    let tuck = BodyClip::Action(ActionKind::Tossed);
    let (clip, frame) = match movement(creature)? {
        AirMove::AirRun(t) if t < -0.12 => (leap, 0),
        AirMove::AirRun(t) if t < 0.32 => {
            let clip = if can_turn(&creature.appearance) {
                BodyClip::Gesture(Gesture::Dash)
            } else {
                BodyClip::Action(ActionKind::Sprint)
            };
            (clip, ((t + 0.12) * 18.0) as u8 % 6)
        }
        AirMove::AirRun(t) if t < 0.47 => (Gesture::Watch.into(), 1),
        AirMove::AirRun(t) if t < 0.66 => (Gesture::Gasp.into(), 1),
        AirMove::AirRun(t) => (Gesture::Cover.into(), (t * 9.0) as u8 % 2),
        AirMove::Swoon { recovery, .. } if recovery > 0.55 => {
            (Gesture::Shake.into(), (recovery * 8.0) as u8 % 4)
        }
        AirMove::Swoon { seconds, .. } => (Gesture::Swoon.into(), ((seconds * 6.0) as u8).min(2)),
        AirMove::Dive(p) => match p {
            ..0.18 => (Gesture::Balance.into(), 1),
            ..0.66 => (Gesture::Stretch.into(), 2),
            ..0.84 => (Gesture::Reach.into(), 1),
            _ => (leap, 3),
        },
        AirMove::Cannonball { seconds, bounces } => match (bounces, seconds) {
            (0, ..0.14) => (Gesture::Cheer.into(), 1),
            (0, ..0.26) => (Gesture::Crouch.into(), 1),
            (1.., ..0.08) => (ActionKind::Landing.into(), 0),
            (2.., 0.12..) => (leap, 3),
            _ => (tuck, 0),
        },
        AirMove::WallSlide(t) if t < 0.10 => (Gesture::Reach.into(), 1),
        AirMove::WallSlide(t) if t < 0.45 => {
            (ActionKind::ClimbWindow.into(), 5 - (t * 14.0) as u8 % 6)
        }
        AirMove::WallSlide(_) => (Gesture::Crouch.into(), 1),
        AirMove::WallKick(t) if t < 0.12 => (leap, 0),
        AirMove::WallKick(t) if t < 0.28 => (Gesture::Cheer.into(), 1),
        AirMove::WallKick(t) if t < 0.40 => (leap, 2),
        AirMove::WallKick(_) => (leap, 3),
        AirMove::Flutter(t) if t < 0.0 => (leap, 2),
        AirMove::Flutter(t) if t >= 1.0 => (Gesture::Balance.into(), 2),
        AirMove::Flutter(t) => match (t * 20.0) as u8 % 5 {
            0 => (Gesture::Cheer.into(), 1),
            1 => (leap, 0),
            2 => (leap, 3),
            3 => (leap, 1),
            _ => (leap, 2),
        },
        // Scramble for a grip, curl into a ball, then flail again.
        AirMove::Tumble(t) => match (t * 10.0) as u32 % 6 {
            0 => (leap, 0),
            1 | 5 => (leap, 2),
            _ => (tuck, 0),
        },
        AirMove::Rebound { progress, .. } => match progress {
            ..0.32 => (tuck, 0),
            ..0.72 => (leap, 2),
            _ => (leap, 3),
        },
        AirMove::Flip(p) => match p {
            ..0.16 => (leap, 0),
            ..0.29 => (leap, 1),
            ..0.68 => (tuck, 0),
            ..0.85 => (leap, 2),
            _ => (leap, 3),
        },
        // A quick downstroke, a slower recovery, then hold the wings out to sail.
        AirMove::Glide { seconds, .. }
            if creature.appearance.sculpt.is_some() && seconds % 0.6 < 0.12 =>
        {
            (BodyClip::Gesture(Gesture::Cheer), 1)
        }
        AirMove::Glide { seconds, .. } => (leap, [0, 3, 1, 2, 2, 2][(seconds * 10.0) as usize % 6]),
    };
    Some(BodyPresentation {
        clip,
        frame,
        facing_right: creature.state.facing_right,
    })
}

pub(super) fn expression(creature: &Creature) -> Option<(ExpressionKind, EyelidPose)> {
    let open = EyelidPose::Open;
    Some(match movement(creature)? {
        AirMove::AirRun(t) if t < 0.32 => (ExpressionKind::Determined, open),
        AirMove::AirRun(t) if t < 0.66 => (ExpressionKind::Startled, open),
        AirMove::AirRun(_) => (ExpressionKind::Worried, EyelidPose::Closed),
        AirMove::Swoon { recovery, .. } if recovery > 0.55 => (ExpressionKind::Startled, open),
        AirMove::Swoon { seconds, .. } => (
            ExpressionKind::Worried,
            if seconds > 0.18 {
                EyelidPose::Closed
            } else {
                open
            },
        ),
        AirMove::Dive(p) if p < 0.85 => (ExpressionKind::Focused, open),
        AirMove::Dive(_) => (ExpressionKind::Joy, open),
        AirMove::Cannonball { seconds, bounces } if bounces > 0 && seconds < 0.10 => {
            (ExpressionKind::Joy, EyelidPose::Closed)
        }
        AirMove::Cannonball { .. } => (ExpressionKind::Joy, open),
        AirMove::WallSlide(t) if t < 0.2 => (ExpressionKind::Startled, open),
        AirMove::WallSlide(_) => (ExpressionKind::Determined, EyelidPose::Half),
        AirMove::WallKick(t) if t < 0.28 => (ExpressionKind::Joy, open),
        AirMove::WallKick(_) => (ExpressionKind::Smug, open),
        AirMove::Flutter(t) if t < 1.0 => (ExpressionKind::Determined, open),
        AirMove::Flutter(_) => (ExpressionKind::Content, EyelidPose::Half),
        AirMove::Tumble(t) => {
            let tucked = matches!((t * 10.0) as u32 % 6, 2..=4);
            (
                ExpressionKind::Startled,
                if tucked { EyelidPose::Closed } else { open },
            )
        }
        AirMove::Rebound { progress, .. } => (
            ExpressionKind::Worried,
            if progress < 0.32 {
                EyelidPose::Closed
            } else {
                open
            },
        ),
        AirMove::Flip(p) if p >= 0.8 => (ExpressionKind::Smug, open),
        AirMove::Flip(_) => (ExpressionKind::Determined, open),
        AirMove::Glide { .. } => (ExpressionKind::Joy, open),
    })
}

/// Rotation in screen pixels, clockwise positive. The overlay transforms the
/// vertices, while the grab mask and review sheets sample the inverse.
#[derive(Clone, Copy, Debug)]
pub struct AirTurn {
    pub radians: f32,
    sin: f32,
    cos: f32,
}

impl AirTurn {
    pub fn for_creature(creature: &Creature) -> Option<Self> {
        let direction = if creature.state.facing_right {
            1.0
        } else {
            -1.0
        };
        // Spin fastest in the tuck, with an individual rate and direction.
        let tumble = |t: f32| {
            let seed = creature.behavior_seed[0];
            let rate = 1.3 + f32::from(seed & 7) * 0.055;
            let spin = if seed & 8 == 0 { direction } else { -direction };
            spin * (TAU * rate * t - 0.43 * (TAU * t / 0.6).sin())
        };
        let ease = |p: f32| {
            let p = p.clamp(0.0, 1.0);
            p * p * (3.0 - 2.0 * p)
        };
        let radians = match movement(creature)? {
            AirMove::AirRun(t) if t < 0.32 => direction * (0.12 + 0.08 * (TAU * 6.0 * t).sin()),
            AirMove::AirRun(t) if t < 0.47 => direction * 0.32,
            AirMove::AirRun(t) => -direction * 0.22 * (TAU * 3.0 * (t - 0.47)).sin(),
            AirMove::Swoon { seconds, recovery } => {
                -direction
                    * (1.58 + 0.12 * (TAU * 2.5 * seconds).sin())
                    * ease((seconds - 0.08) / 0.38)
                    * (1.0 - ease(recovery / 0.84))
            }
            // Pike nose down and hold, then retrace the arc to pull out.
            AirMove::Dive(p) => {
                direction * 3.06 * ease((p - 0.08) / 0.34) * (1.0 - ease((p - 0.58) / 0.34))
            }
            AirMove::Cannonball { seconds, bounces } => {
                direction
                    * match bounces {
                        0 => -0.35 * ease(seconds / 0.32),
                        1 => 0.26 * (seconds * TAU).sin(),
                        _ => 0.0,
                    }
            }
            AirMove::WallKick(t) => direction * 0.48 * (1.0 - ease(t / 0.48)),
            AirMove::WallSlide(t) => -direction * (0.12 + 0.07 * (t * TAU * 5.0).sin()),
            AirMove::Flutter(t) => direction * (0.13 * (t * TAU * 2.0).sin() - 0.1),
            AirMove::Tumble(t) => tumble(t),
            AirMove::Rebound { impact, progress } => {
                // A short bounce can take only part of a turn. Follow the
                // spin to the nearest upright landing it can reach.
                let start = tumble(impact);
                let upright = (tumble(impact + 0.12) / TAU).round() * TAU;
                let p = (progress / 0.85).min(1.0);
                start + (upright - start) * p * (2.0 - p)
            }
            AirMove::Flip(p) => {
                let turn = ((p - 0.08) / 0.79).clamp(0.0, 1.0);
                // Wind up nose high, spin fastest at the tuck, then open feet first.
                if turn >= 1.0 {
                    return None;
                }
                direction
                    * (TAU * turn * turn * (3.0 - 2.0 * turn)
                        - 0.18 * (p * 10.0).min(std::f32::consts::PI).sin())
            }
            AirMove::Glide { seconds, bank } => {
                0.25 * bank - direction * 0.065 * (seconds * TAU / 0.6).sin()
            }
        };
        let (sin, cos) = radians.sin_cos();
        Some(Self { radians, sin, cos })
    }

    /// Turn an offset from the centre in physical pixels.
    pub fn rotate(self, x: f32, y: f32) -> (f32, f32) {
        (self.cos * x - self.sin * y, self.sin * x + self.cos * y)
    }

    /// Source texel under a point in the turned frame, in art pixels.
    pub fn source(self, x: f32, y: f32) -> Option<(usize, usize)> {
        let mid = FRAME_SIZE as f32 * 0.5;
        let (dx, dy) = (x - mid, y - mid);
        let x = mid + self.cos * dx + self.sin * dy;
        let y = mid - self.sin * dx + self.cos * dy;
        let inside = 0.0..FRAME_SIZE as f32;
        (inside.contains(&x) && inside.contains(&y)).then_some((x as usize, y as usize))
    }
}
