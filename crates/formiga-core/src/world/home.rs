use super::*;
use crate::tuning::VILLAGE_LIFE;

pub(super) const HOME_DURATION: time::Duration = time::Duration::minutes(15);
const HOME_COOLDOWN: time::Duration = time::Duration::minutes(15);
/// While the village stays out: how long a visit home lasts after dark, when the colony is
/// home three times as long as it is out.
const NIGHT_HOME_DURATION: time::Duration = time::Duration::minutes(45);
/// While the village stays out: how long the person at the desk has been away before everyone
/// heads home, and stays there until they are back.
const AWAY_FROM_DESK: std::time::Duration = std::time::Duration::from_secs(5 * 60);

/// The village spaces its residents with its own copy of the colony-wide spacing rule, because
/// `habitat` is below `world` and cannot see into it. The two must never drift apart.
const _: () = assert!(crate::REST_CLEAR_RATIO == spacing::FACE_CLEAR_RATIO);

/// Where a resident's own house stands, half its width, and which of the village's houses it is,
/// counting the colony house as zero.
pub(super) type HouseAt = (Point, f32, usize);

/// The most quiet moments at a door at once, for a village of `residents`: one in a small
/// village, where two at once would be most of it, and up to three in a full one. Somebody
/// asleep at its door is not counted: a nap lasts minutes, and the village goes on round it.
const fn max_moments(residents: usize) -> usize {
    match residents {
        0..=2 => 1,
        3 | 4 => 2,
        _ => 3,
    }
}

/// The most residents out and about on plans of their own at once: enough that a neighbour can
/// be at the garden while somebody else is up on a roof, and few enough that most of the
/// village is still at rest or out for a stroll. Whoever a caller has stopped is not counted.
const fn max_about(residents: usize) -> usize {
    match residents {
        0 | 1 => 1,
        2 | 3 => 2,
        _ => 3,
    }
}

/// How fast a resident's wait for its next turn runs, against the clock: quicker for the brisk,
/// quicker again for the sociable while somebody is out and about, and slow for the sleepy. A
/// village whose residents are drowsy is quiet for a while, and one where something has started
/// tends to have something else start: nobody keeps time for it. In a village big enough that
/// about half of it keeps indoors, it is quicker too for each of the village that is in
/// (`indoors` of `residents`), so the few who are out are busier and a village with half its
/// residents in sight is not half as much to watch.
fn tempo(creature: &Creature, about: usize, indoors: usize, residents: usize) -> f32 {
    let personality = &creature.personality;
    let mut tempo = 0.6 + 0.8 * personality.activity;
    if about > 0 {
        tempo *= 1.0 + 0.4 * personality.sociability;
    }
    if village_life::uncrowded(residents) < residents {
        tempo *= 1.0 + VILLAGE_LIFE.few_out_gain * indoors as f32 / residents as f32;
    }
    if creature.state.drives.sleep_pressure > 0.6 {
        tempo *= 0.6;
    }
    tempo
}
/// How far a resident will go for a belonging: two or three steps along its own stretch of the
/// strip. Anything further stays where it is.
const ERRAND_REACH_FRAMES: f32 = 1.5;
/// How long the walk to a belonging and back may take before it gives up and settles.
const ERRAND_WALK_SECS: f32 = 8.0;
/// The pause at the belonging itself, before turning round.
const ERRAND_PAUSE_SECS: f32 = 2.5;

/// What stage of a quiet moment a resident is in. Everything but an errand is one held clip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum MomentPhase {
    Hold,
    Away,
    Poke,
    Back,
}

/// Where a resident is strolling to while the colony is home, and how long it means to stay once
/// it arrives. Runtime-only, like every other thing a village does: a corner that moves underneath
/// the colony simply hands out new places.
#[derive(Clone, Copy, Debug)]
pub(super) struct RoamStep {
    target: Point,
    /// How far back on the village ground the target is: the front for its own place and most
    /// strolls, the middle path or somebody's doorstep for the rest.
    depth: f32,
    dwell: f32,
    leg: RoamLeg,
}

/// Which part of its afternoon a resident is in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RoamLeg {
    /// The walk home and the first stop, beside its own door.
    Arriving,
    /// At its own place on the commons, between strolls.
    Resting,
    /// Out on a stroll, or looking about at the far end of one.
    Out,
    /// Strolling back to its own place.
    Back,
}

impl RoamStep {
    /// Out on a stroll, there or back, rather than at home on its own place.
    fn strolling(&self) -> bool {
        matches!(self.leg, RoamLeg::Out | RoamLeg::Back)
    }

    /// Whether `creature` is where this step takes it, as far back as it takes it.
    fn reached(&self, creature: &Creature) -> bool {
        creature.state.position == self.target
            && village_paths::same_depth(creature.state.depth, self.depth)
    }
}

/// How long a resident stays at its own place between strolls, and how long it looks about at the
/// far end of one before heading back.
const STROLL_REST: std::ops::Range<f32> = 9.0..26.0;
const STROLL_PAUSE: std::ops::Range<f32> = 1.5..5.0;

/// The pause at the far end of a stroll that ends in front of somebody: long enough to turn round,
/// not long enough to stand on anybody's face.
const STROLL_PASSING_PAUSE: std::ops::Range<f32> = 0.4..1.0;

/// How long a resident waits before asking again when the commons already has its fill of people
/// out strolling.
const STROLL_WAIT: std::ops::Range<f32> = 2.0..6.0;

/// The most residents out strolling at once. The rest are at home on their own places, or doing
/// one of the quiet things residents do there.
pub(super) const MAX_STROLLING: usize = 3;

/// How fast a stroll goes, against a companion's ordinary walk. The walk cycle slows to match, so
/// the feet keep up with the ground rather than skating over it.
pub(super) const STROLL_PACE: f32 = 0.45;

/// How long a stroll takes to pick up to the ordinary walk going past somebody, and to ease back
/// down once it is by.
const BRISK_EASE_SECS: f32 = 0.4;

/// How fast a companion walks, against the one just ahead going the same way, while it drops
/// back to give that one room.
const FALLING_BEHIND: f32 = 0.5;

/// How fast a companion crosses the village on its own feet, in points a second: this steady pace
/// for the least active, half as fast again for the briskest.
pub(super) const WALK_SPEED: f32 = 24.0;
pub(super) const WALK_SPEED_PER_ACTIVITY: f32 = 34.0;

/// How far a stroll goes at the least, in creature widths: far enough to read as going somewhere.
const STROLL_REACH_FRAMES: f32 = 1.5;

/// On grass too short for a stroll of `STROLL_REACH_FRAMES`, how much of it a stroll crosses at
/// the least.
const SHORT_STROLL_SHARE: f32 = 0.3;

/// How often a stroll goes into the village rather than along its front, in hundredths: up onto
/// the trodden path along the middle, or up to a doorstep set back from the front.
const PATH_STROLL_CHANCE: u32 = 40;
const DOORSTEP_STROLL_CHANCE: u32 = 30;

/// How often one of the other strolls, along the strip, goes along it somewhere back from the
/// front rather than at the front, in hundredths.
const BACK_STROLL_CHANCE: u32 = 50;

/// How often a resident rests at the front of the grass rather than somewhere back in front of
/// the house behind its place, in hundredths. The rest of the time it stands between halfway and
/// all the way back to that house.
const FRONT_REST_CHANCE: u32 = 15;
const REST_DEPTH_SHARE: std::ops::RangeInclusive<f32> = 0.5..=1.0;

/// How far back along the strip a stroll that goes back from the front ends, against the
/// furthest it could: anywhere from a little way back to all the way.
const BACK_STROLL_SHARE: std::ops::RangeInclusive<f32> = 0.35..=1.0;

/// How long a resident stands somewhere it strolled up to in the village, on the path or a
/// doorstep, looking about, before heading back down.
const INSIDE_PAUSE: std::ops::Range<f32> = 4.0..12.0;

/// How close, in face-clear distances, a resident's place has to be to another's for the two to
/// stand in different rows.
const ROW_NEIGHBOUR_REACH: f32 = 3.0;

/// How far back a resident rests in the row in front of a neighbour standing back, and in the
/// row behind one standing at the front, against the furthest back it could.
const FRONT_ROW_SHARE: std::ops::RangeInclusive<f32> = 0.0..=0.3;
const BACK_ROW_SHARE: std::ops::RangeInclusive<f32> = 0.7..=1.0;

/// How far back a resident rests at its own place, with `open` shelter pixels of grass in front
/// of the house behind it, in whole shelter pixels so it lines up with the houses. Beside a
/// neighbour it takes the other row — in front of one standing back, behind one at the front — so
/// the village stands in staggered rows that read as room, not as a line along the front. On its
/// own it stands at the front now and then, and otherwise between halfway and all the way back.
/// `neighbour_back` is whether the nearest neighbour stands back, if one is near.
fn rest_depth(rng: &mut ChaCha12Rng, open: f32, neighbour_back: Option<bool>) -> f32 {
    if open < 1.0 {
        return 0.0;
    }
    match neighbour_back {
        Some(true) => (open * rng.random_range(FRONT_ROW_SHARE)).round(),
        Some(false) => (open * rng.random_range(BACK_ROW_SHARE))
            .round()
            .max(crate::SET_BACK_DEPTH.ceil())
            .min(open),
        None if rng.random_range(0..100) < FRONT_REST_CHANCE => 0.0,
        None => (open * rng.random_range(REST_DEPTH_SHARE)).round(),
    }
}

/// How many places a companion considers before settling for the best of a bad lot. Six is
/// enough that a busy commons still finds somewhere, and few enough to be free.
const ROAM_TRIES: usize = 6;

/// How many places a companion coming home tries for its stop at the door: the one beside it,
/// and a step or two further out when somebody already has that.
const DOORSTEP_STEPS: usize = 3;

/// Where a resident goes next, and at what pace. The whole run of ground between the two trees is
/// the colony's, and a companion with nothing to do strolls it: from its own place out to
/// somewhere along it, a look about, and back again, then a rest before the next. Its own place is
/// kept for it while it is out, so the village always has somewhere clear for everyone to come back
/// to. At most `MAX_STROLLING` are out at once, and the rest wait their turn. The far end of a
/// stroll keeps clear of doorways and of whoever is standing there if it can, and where it cannot
/// it is only a place to turn round. Somebody busy right beside a resident's own place — napping on
/// a cushion, at work in the garden — has it to themselves until they are done, and the resident
/// stays out on the commons meanwhile.
#[allow(clippy::too_many_arguments)]
fn roam_target(
    roam: &mut BTreeMap<CreatureId, RoamStep>,
    rng: &mut ChaCha12Rng,
    paths: (&village_paths::VillagePaths, &mut ChaCha12Rng),
    creature: &Creature,
    commons: HomeCommons,
    house: Option<(Point, f32)>,
    occupied: &[(CreatureId, Point)],
    taken: &[(CreatureId, Point)],
    doorways: &[(f32, f32)],
    settled: Point,
    dt: f32,
) -> (Point, f32, f32) {
    let (paths, path_rng) = paths;
    let clear = CREATURE_FRAME_WIDTH * REST_CLEAR_RATIO * commons.scale;
    let half = RESTING_WIDTH / 2.0 * commons.scale;
    // How far back its own place is this time: its place along the strip stays where the
    // village laid it out, but the resident stands at it anywhere from the front of the grass to
    // the house behind it.
    let neighbour_back = roam
        .iter()
        .filter(|(id, _)| **id != creature.id)
        .map(|(_, step)| ((step.target.x - settled.x).abs(), step.depth))
        .filter(|(apart, _)| *apart <= clear * ROW_NEIGHBOUR_REACH)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, depth)| depth >= crate::SET_BACK_DEPTH);
    let mut home_depth = || rest_depth(path_rng, paths.open_depth(settled.x, half), neighbour_back);
    let pace = |leg: RoamLeg| {
        if matches!(leg, RoamLeg::Out | RoamLeg::Back) {
            STROLL_PACE
        } else {
            1.0
        }
    };
    let Some(step) = roam.get(&creature.id).copied() else {
        // The first place a companion goes when the houses appear is its own doorstep — or its
        // big version's, for a mini, which has no house of its own. Beside the door rather than
        // across it: the walk home ends where somebody lives, not in front of where they live.
        // Whoever got there first keeps the spot — a big version, or a neighbour whose door is
        // the next one along — and this one stands a step further out; with no step left to
        // take, it goes straight to its own place.
        let first = house.map_or(settled, |(point, half)| {
            let toward = if commons.high_x - point.x >= point.x - commons.low_x {
                1.0
            } else {
                -1.0
            };
            let beside = point.x + toward * (half + RESTING_WIDTH / 2.0 * commons.scale);
            (0..DOORSTEP_STEPS)
                .map(|out| {
                    (beside + toward * clear * out as f32).clamp(commons.low_x, commons.high_x)
                })
                .find(|x| {
                    !roam.iter().any(|(id, other)| {
                        *id != creature.id && spacing::closer_than(other.target.x - x, clear)
                    })
                })
                .map_or(settled, |x| Point {
                    x,
                    y: commons.ground_y,
                })
        });
        // Up on the doorstep, as far back as the grass in front of the house there goes.
        let depth = paths.open_depth(first.x, half);
        roam.insert(
            creature.id,
            RoamStep {
                target: first,
                depth,
                dwell: rng.random_range(STROLL_REST),
                leg: RoamLeg::Arriving,
            },
        );
        return (first, 1.0, depth);
    };
    // A stop at the door, or at the far end of a stroll, is over once somebody comes to stand
    // beside it: it goes on rather than keep that one company with a face behind it.
    // Nor does it stand on beside somebody busy there, or two who have met there.
    let joined = matches!(step.leg, RoamLeg::Arriving | RoamLeg::Out)
        && step.target != settled
        && step.reached(creature)
        && (roam.iter().any(|(id, other)| {
            *id != creature.id
                && spacing::closer_than(other.target.x - step.target.x, clear)
                && occupied
                    .iter()
                    .any(|(standing, point)| standing == id && *point == other.target)
        }) || taken.iter().any(|(id, spot)| {
            *id != creature.id && spacing::closer_than(spot.x - step.target.x, clear)
        }));
    if joined && let Some(step) = roam.get_mut(&creature.id) {
        step.dwell = 0.0;
    }
    let step = roam.get(&creature.id).copied().unwrap_or(step);
    // Its own place, unless somebody is busy right beside it just now. A resident there, or on
    // its way there, goes back out of the way at once.
    let home_free = !taken
        .iter()
        .any(|(id, spot)| *id != creature.id && spacing::closer_than(spot.x - settled.x, clear));
    let crowded_out = step.target == settled && !home_free;
    // Still on the way there, or still where it meant to be for a while.
    if !crowded_out && (!step.reached(creature) || step.dwell > 0.0) {
        if step.reached(creature)
            && let Some(step) = roam.get_mut(&creature.id)
        {
            step.dwell -= dt;
        }
        return (step.target, pace(step.leg), step.depth);
    }
    let next = match step.leg {
        // Seen the far end: back to its own place, and a rest there.
        RoamLeg::Out if home_free => RoamStep {
            target: settled,
            depth: home_depth(),
            dwell: rng.random_range(STROLL_REST),
            leg: RoamLeg::Back,
        },
        RoamLeg::Arriving | RoamLeg::Resting | RoamLeg::Back
            if step.target != settled && home_free =>
        {
            RoamStep {
                target: settled,
                depth: home_depth(),
                dwell: rng.random_range(STROLL_REST),
                leg: RoamLeg::Resting,
            }
        }
        // Rested: a stroll, if the commons has room for one more out. Kept out of its own place,
        // it waits nearby instead, clear of everybody, until the one busy beside it is done.
        _ => {
            let out = roam
                .iter()
                .filter(|(id, step)| **id != creature.id && step.strolling())
                .count();
            let stroll = Stroll {
                occupied,
                taken,
                roam,
                doorways,
                settled,
                clear,
            };
            if !home_free {
                RoamStep {
                    target: stroll.waiting_spot(creature, commons),
                    depth: 0.0,
                    dwell: rng.random_range(STROLL_WAIT),
                    leg: RoamLeg::Out,
                }
            } else if out >= MAX_STROLLING {
                // Waiting its turn where it is resting, as far back as it is resting.
                RoamStep {
                    target: settled,
                    depth: if step.target == settled {
                        step.depth
                    } else {
                        home_depth()
                    },
                    dwell: rng.random_range(STROLL_WAIT),
                    leg: RoamLeg::Resting,
                }
            } else {
                match stroll.in_among_the_houses(path_rng, creature, commons, paths) {
                    Some(step) => step,
                    None => {
                        let mut step = stroll.to(rng, creature, commons);
                        // Along the strip somewhere back from the front, now and then, as far
                        // back as the grass in front of the house there lets it.
                        if step.leg == RoamLeg::Out
                            && step.target != settled
                            && path_rng.random_range(0..100) < BACK_STROLL_CHANCE
                        {
                            step.depth = (paths.open_depth(step.target.x, half)
                                * path_rng.random_range(BACK_STROLL_SHARE))
                            .round();
                        }
                        step
                    }
                }
            }
        }
    };
    roam.insert(creature.id, next);
    (next.target, pace(next.leg), next.depth)
}

/// What the next stroll has to keep clear of, and where it starts from.
struct Stroll<'a> {
    occupied: &'a [(CreatureId, Point)],
    taken: &'a [(CreatureId, Point)],
    roam: &'a BTreeMap<CreatureId, RoamStep>,
    doorways: &'a [(f32, f32)],
    settled: Point,
    clear: f32,
}

/// How finely a companion kept out of its own place looks along the commons for somewhere clear
/// to wait, in face-clear distances.
const WAIT_SEARCH_STEP: f32 = 0.25;

impl Stroll<'_> {
    /// Where the next stroll goes: somewhere along the commons at least a step or two from home,
    /// clear of doorways and of anybody standing, busy or headed there if such a place can be
    /// found.
    fn to(&self, rng: &mut ChaCha12Rng, creature: &Creature, commons: HomeCommons) -> RoamStep {
        // Far enough to read as going somewhere; on a village too short for that, a lone
        // house's, as far as a third of the grass there is.
        let (low, high) = commons.standing_span();
        let reach = (CREATURE_FRAME_WIDTH * STROLL_REACH_FRAMES * commons.scale)
            .min((high - low) * SHORT_STROLL_SHARE);
        let near = |x: f32| spacing::closer_than(x, self.clear);
        let mut best: Option<(Point, u8)> = None;
        for _ in 0..ROAM_TRIES {
            let candidate = commons.along(rng.random_range(0.0..1.0));
            if (candidate.x - self.settled.x).abs() < reach {
                continue;
            }
            let crowded = self
                .occupied
                .iter()
                .chain(self.taken)
                .any(|(id, point)| *id != creature.id && near(point.x - candidate.x))
                || self
                    .roam
                    .iter()
                    .any(|(id, step)| *id != creature.id && near(step.target.x - candidate.x));
            let in_a_doorway = self
                .doorways
                .iter()
                .any(|(x, reach)| (x - candidate.x).abs() < *reach);
            let score = u8::from(!crowded) * 2 + u8::from(!in_a_doorway);
            if best.is_none_or(|(_, previous)| score > previous) {
                best = Some((candidate, score));
                if score == 3 {
                    break;
                }
            }
        }
        match best {
            Some((target, score)) => RoamStep {
                target,
                depth: 0.0,
                dwell: rng.random_range(if score >= 2 {
                    STROLL_PAUSE
                } else {
                    STROLL_PASSING_PAUSE
                }),
                leg: RoamLeg::Out,
            },
            // A commons too short to go anywhere on: stay home a while and ask again.
            None => RoamStep {
                target: self.settled,
                depth: 0.0,
                dwell: rng.random_range(STROLL_WAIT),
                leg: RoamLeg::Resting,
            },
        }
    }

    /// Now and then a stroll goes into the village instead of along its front: up the path to a
    /// door set back from the front and along the trodden path in the middle, to stand
    /// somewhere along it that is not behind a house, or up to a doorstep set back from the
    /// front to look about from there. `None` for an ordinary stroll, and whenever the village
    /// has nowhere clear to go in to.
    fn in_among_the_houses(
        &self,
        rng: &mut ChaCha12Rng,
        creature: &Creature,
        commons: HomeCommons,
        paths: &village_paths::VillagePaths,
    ) -> Option<RoamStep> {
        let near = |x: f32| spacing::closer_than(x, self.clear);
        let crowded = |x: f32| {
            self.occupied
                .iter()
                .chain(self.taken)
                .any(|(id, point)| *id != creature.id && near(point.x - x))
                || self
                    .roam
                    .iter()
                    .any(|(id, step)| *id != creature.id && near(step.target.x - x))
        };
        let roll = rng.random_range(0..100);
        if roll < PATH_STROLL_CHANCE {
            let (low, high) = paths.path_span()?;
            let half = RESTING_WIDTH / 2.0 * commons.scale;
            let (low, high) = (
                low.max(commons.low_x + half),
                high.min(commons.high_x - half),
            );
            if high <= low {
                return None;
            }
            let target = (0..ROAM_TRIES)
                .map(|_| Point {
                    x: rng.random_range(low..=high),
                    y: commons.ground_y,
                })
                .find(|point| {
                    !crowded(point.x) && !paths.hidden(point.x, village_paths::PATH_DEPTH, half)
                })?;
            return Some(RoamStep {
                target,
                depth: village_paths::PATH_DEPTH,
                dwell: rng.random_range(INSIDE_PAUSE),
                leg: RoamLeg::Out,
            });
        }
        if roll < PATH_STROLL_CHANCE + DOORSTEP_STROLL_CHANCE {
            let free: Vec<village_paths::Door> =
                paths.doorsteps().filter(|door| !crowded(door.x)).collect();
            if free.is_empty() {
                return None;
            }
            let door = free[rng.random_range(0..free.len())];
            return Some(RoamStep {
                target: Point {
                    x: door.x,
                    y: commons.ground_y,
                },
                depth: door.depth,
                dwell: rng.random_range(INSIDE_PAUSE),
                leg: RoamLeg::Out,
            });
        }
        None
    }

    /// Where a companion kept out of its own place waits: the nearest place to its own that is
    /// clear of everybody standing, everybody busy, and everybody on the way to a place of their
    /// own. Somebody busy away from its place has left that place empty, and it is often the
    /// nearest one. A village with no such place in front of the houses has the trees' yards to
    /// wait in, and one with none even there gives it the roomiest spot going, or leaves it be.
    fn waiting_spot(&self, creature: &Creature, commons: HomeCommons) -> Point {
        let busy = |id: &CreatureId| self.taken.iter().any(|(busy, _)| busy == id);
        // How far a spot is from the nearest of everybody it keeps clear of.
        let room = |x: f32| {
            self.occupied
                .iter()
                .chain(self.taken)
                .filter(|(id, _)| *id != creature.id)
                .map(|(_, point)| point.x)
                .chain(
                    self.roam
                        .iter()
                        .filter(|(id, _)| **id != creature.id && !busy(id))
                        .map(|(_, step)| step.target.x),
                )
                .map(|other| (other - x).abs())
                .fold(f32::INFINITY, f32::min)
        };
        let clear = |x: &f32| !spacing::closer_than(room(*x), self.clear);
        let half = RESTING_WIDTH / 2.0 * commons.scale;
        let (front_low, front_high) = commons.standing_span();
        let (low, high) = (
            commons.low_x + half,
            (commons.high_x - half).max(commons.low_x + half),
        );
        let step = self.clear * WAIT_SEARCH_STEP;
        let x = outward(self.settled.x, front_low, front_high, step)
            .find(clear)
            .or_else(|| outward(self.settled.x, low, high, step).find(clear))
            // A slower arrival can leave only a reserved place free. Wait
            // there rather than covering a face. The joined check above
            // makes the waiter move on when the resident returns.
            .or_else(|| {
                outward(self.settled.x, low, high, step).find(|x| {
                    !self.occupied.iter().chain(self.taken).any(|(id, at)| {
                        *id != creature.id && spacing::closer_than(at.x - x, self.clear)
                    })
                })
            })
            .unwrap_or_else(|| {
                outward(self.settled.x, low, high, step).fold(
                    creature.state.position.x,
                    |best, x| {
                        if room(x) > room(best) { x } else { best }
                    },
                )
            });
        Point {
            x,
            y: commons.ground_y,
        }
    }
}

/// Half the ground a settled companion claims, in points, on the village's commons.
fn commons_half_width(commons: Option<HomeCommons>) -> f32 {
    RESTING_WIDTH / 2.0 * commons.map_or(1.0, |commons| commons.scale)
}

/// Places along the ground from `low` to `high`, `step` apart, nearest to `from` first.
fn outward(from: f32, low: f32, high: f32, step: f32) -> impl Iterator<Item = f32> {
    let reach = ((from - low).abs().max((high - from).abs()) / step).ceil() as i32;
    (1..=reach)
        .flat_map(|out| [out, -out])
        .map(move |out| from + step * out as f32)
        .filter(move |x| (low..=high).contains(x))
}

/// A short, quiet thing a resident does at its own door while the home is out. It is a clip and
/// nothing else: no moment emits an `ActionCompleted`, so none of them teaches the creature a
/// tendency, fills a counter, moves a bond or writes a line in the journal.
#[derive(Clone, Copy, Debug)]
pub(super) struct HomeMoment {
    action: ActionKind,
    phase: MomentPhase,
    remaining: f32,
    /// The spot this resident returns to. A village that moves under it ends the moment.
    rest: Point,
    /// How far back in the village it is had: wherever the resident was standing for a moment
    /// had where it stands, and the front for one at a belonging or a hangout spot, which stand
    /// at the front. It walks there first.
    depth: f32,
    /// The belonging an errand is walking to.
    errand: Option<Point>,
    /// A neighbour waving back, or a moment the person at the desk asked for. Neither counts
    /// against "one resident busy at a time", and the scheduler never displaces either.
    courtesy: bool,
    /// The hangout spot it is sitting on, lying in, or sitting by once it gets there.
    seat: Option<HangoutKind>,
    /// Seconds it has been holding still at its spot.
    held: f32,
    /// What a walk to a hangout spot is for: done where the walk ends, instead of a poke at a
    /// belonging and a walk back.
    visit: Option<HangoutVisit>,
    /// Held out by the person at the desk: a snack taken on the doorstep is still a treat.
    offered: bool,
}

impl HomeMoment {
    /// Where it is doing something worth stopping to look at, and how far back: a game of its
    /// own, or something to eat, had standing at its own place. And whether it is eating.
    fn watchable(&self) -> Option<(Point, f32, bool)> {
        let eating = self.action == ActionKind::Eat;
        (self.phase == MomentPhase::Hold
            && !self.courtesy
            && self.seat.is_none()
            && (eating || self.action == ActionKind::SoloPlay))
            .then_some((self.rest, self.depth, eating))
    }

    /// Whether it counts against how many quiet moments may be had at once.
    #[cfg(test)]
    pub(super) fn counted(&self) -> bool {
        !self.courtesy && self.action != ActionKind::Sleep
    }

    /// The spot it sits on, lies in or sits by, for tests that check a pose ends with its moment.
    #[cfg(test)]
    pub(super) const fn seat(&self) -> Option<HangoutKind> {
        self.seat
    }

    /// Where this moment keeps its resident a while: wherever it is holding still, or the spot a
    /// visit is walking to. An errand's few steps to a belonging and back keep it nowhere long.
    fn spot(&self) -> Option<Point> {
        match self.phase {
            MomentPhase::Hold => Some(self.rest),
            MomentPhase::Away if self.visit.is_some() => self.errand,
            MomentPhase::Away | MomentPhase::Poke | MomentPhase::Back => None,
        }
    }
}

/// A quiet moment at one of the spots the person at the desk put down.
#[derive(Clone, Copy, Debug)]
struct HangoutVisit {
    action: ActionKind,
    seconds: f32,
    /// Which way to face once there: out over the desktop at a lookout, and otherwise however
    /// the walk left it.
    facing_right: Option<bool>,
    /// The spot itself, for the ones that are sat on, lain in or played (see [`posed_at`]).
    seat: Option<HangoutKind>,
}

/// The longest a walk across the village to a hangout spot may take before the companion gives
/// up on it and does its thing wherever it has got to.
const HANGOUT_WALK_SECS: f32 = 30.0;

/// Advances one resident's quiet moment. Returns the clip it should show and how much of the
/// moment is left, or `None` once it is over and the resident should stand at its door again.
fn advance_home_moment(
    moment: &mut HomeMoment,
    creature: &mut Creature,
    rest: Point,
    dt: f32,
) -> Option<(ActionKind, f32)> {
    // The ground moved under the village: another display, a narrowed habitat, a new scale.
    if moment.rest.distance(rest) > 0.5 {
        return None;
    }
    moment.remaining -= dt;
    match moment.phase {
        MomentPhase::Hold => {
            moment.held += dt;
            if moment.remaining <= 0.0 {
                return None;
            }
        }
        MomentPhase::Away | MomentPhase::Back => {
            let goal = if moment.phase == MomentPhase::Away {
                moment.errand.unwrap_or(rest)
            } else {
                rest
            };
            let start = creature.state.position;
            let distance = start.distance(goal);
            if distance > 0.0 {
                creature.state.facing_right = goal.x >= start.x;
                let speed = 22.0 + creature.personality.activity * 18.0;
                creature.state.position =
                    lerp_point(start, goal, (speed * dt / distance).clamp(0.0, 1.0));
            }
            if let Some(visit) = moment.visit
                && moment.phase == MomentPhase::Away
                && (creature.state.position == goal || moment.remaining <= 0.0)
            {
                // At the hangout spot, or as near as the walk got: its thing, done right here.
                // Only a spot it actually reached is sat on or played, though: a bench short of
                // its bench sits on nothing, and a drummer short of the stump drums the air.
                let reached = creature.state.position == goal;
                moment.phase = MomentPhase::Hold;
                moment.seat = visit.seat.filter(|_| reached);
                moment.held = 0.0;
                moment.action = visit.action;
                moment.remaining = visit.seconds;
                moment.rest = creature.state.position;
                moment.visit = None;
                if let Some(facing_right) = visit.facing_right {
                    creature.state.facing_right = facing_right;
                }
            } else if creature.state.position == goal || moment.remaining <= 0.0 {
                creature.state.position = goal;
                if moment.phase == MomentPhase::Away {
                    moment.phase = MomentPhase::Poke;
                    moment.remaining = ERRAND_PAUSE_SECS;
                    moment.action = ActionKind::Idle;
                } else {
                    return None;
                }
            }
        }
        MomentPhase::Poke => {
            if moment.remaining <= 0.0 {
                moment.phase = MomentPhase::Back;
                moment.remaining = ERRAND_WALK_SECS;
                moment.action = ActionKind::Traverse;
            }
        }
    }
    Some((moment.action, moment.remaining))
}

/// What a hangout spot is for: whether this companion feels like it just now, the clip it does
/// there, and how long for.
pub(super) fn hangout_moment(
    kind: HangoutKind,
    creature: &Creature,
) -> (bool, ActionKind, f32, f32) {
    let drives = &creature.state.drives;
    let personality = &creature.personality;
    let sleepy = drives.sleep_pressure > 0.5;
    let playful = personality.playfulness > 0.6;
    let curious = personality.curiosity > 0.6;
    match kind {
        HangoutKind::Cushion | HangoutKind::Hammock => (sleepy, ActionKind::Sleep, 60.0, 150.0),
        HangoutKind::StargazingMat => (sleepy, ActionKind::Sleep, 40.0, 100.0),
        HangoutKind::SunnyRock => (drives.comfort < 0.5, ActionKind::Sleep, 30.0, 80.0),
        HangoutKind::Blanket => (drives.energy < 0.45, ActionKind::Eat, 6.0, 12.0),
        HangoutKind::TeaTable => (drives.comfort < 0.5, ActionKind::Drink, 5.0, 10.0),
        HangoutKind::Lookout => (curious, ActionKind::InspectScreen, 5.0, 9.0),
        HangoutKind::BookNook | HangoutKind::BirdFeeder => {
            (curious, ActionKind::InspectScreen, 8.0, 16.0)
        }
        HangoutKind::Swing | HangoutKind::Sandbox | HangoutKind::Puddle => {
            (playful, ActionKind::SoloPlay, 8.0, 16.0)
        }
        // Played with the paws, as a drum (see `drum_stance`), not as a place to play with a
        // toy: an ordinary game here would put something else in its paws on arrival.
        HangoutKind::DrumStump => (playful, ActionKind::Idle, 6.0, 12.0),
        HangoutKind::Campfire | HangoutKind::Bench => (
            personality.sociability > 0.6 || drives.energy < 0.5,
            ActionKind::Idle,
            10.0,
            20.0,
        ),
    }
}

/// Whether a spot is sat on, lain in or sat beside, rather than stood at.
pub(super) const fn seated_at(kind: HangoutKind) -> bool {
    matches!(
        kind,
        HangoutKind::Bench | HangoutKind::Swing | HangoutKind::Hammock | HangoutKind::BookNook
    )
}

/// Whether a spot is used in a stance of its own once reached: sat on, lain in, sat beside, or
/// played like the drum stump.
const fn posed_at(kind: HangoutKind) -> bool {
    seated_at(kind) || matches!(kind, HangoutKind::DrumStump)
}

/// One round at the drum stump: two taps on it — a paw reached down onto its skin, and again,
/// as a garden is picked — then a moment with the paws still, listening, before the next two.
const DRUM_TAPS_SECS: f32 = 2.0;
const DRUM_ROUND_SECS: f32 = 3.0;

/// How a companion at the drum stump stands, `held` seconds into its time there: beside it and
/// turned to it (see `hangout_stand`), tapping and listening with its eyes on it, round after
/// round, pleased with the sound.
fn drum_stance(held: f32) -> wonders::Stance {
    use wonders::Stance;
    let stance = Stance::at(0.0, 0.0, true).looking(22.0, 6.0);
    if held % DRUM_ROUND_SECS < DRUM_TAPS_SECS {
        stance.pose(Gesture::Pluck)
    } else {
        stance
    }
}

/// How high the seat of a spot is above the ground, in art pixels, as the village's object
/// sheet draws it: the bench's plank, the swing's board, the middle of the hammock. A book nook
/// is sat beside, on the ground.
const fn seat_height(kind: HangoutKind) -> f32 {
    match kind {
        HangoutKind::Bench => 7.0,
        HangoutKind::Swing | HangoutKind::Hammock => 5.0,
        _ => 0.0,
    }
}

/// How a companion on a spot it sits on is placed and posed, `held` seconds into its time there
/// with `remaining` to go: a crouch and a hop up, sat there (or asleep, in a hammock), and a hop
/// down again at the end, all as offsets in art pixels from where it stands to use the spot.
fn seated_stance(kind: HangoutKind, held: f32, remaining: f32) -> wonders::Stance {
    use wonders::{HOP_SECS, Stance, hop};
    if kind == HangoutKind::DrumStump {
        return drum_stance(held);
    }
    let lift = seat_height(kind);
    let seat = (0.0, -lift);
    let settled = if kind == HangoutKind::Hammock {
        Stance::at(seat.0, seat.1, true).doing(ActionKind::Sleep)
    } else if kind == HangoutKind::BookNook {
        // Sat down by the books with its eyes on the one in its lap.
        Stance::at(0.0, 0.0, true)
            .pose(Gesture::Sit)
            .looking(4.0, 0.0)
            .feeling(AttentionEmotion::Curious)
    } else {
        Stance::at(seat.0, seat.1, true).pose(Gesture::Sit)
    };
    if lift <= 0.0 {
        return settled;
    }
    if let Some(stance) = hop(held, (0.0, 0.0), seat, true) {
        return stance;
    }
    if remaining < HOP_SECS
        && let Some(stance) = hop(HOP_SECS - remaining, seat, (0.0, 0.0), true)
    {
        return stance;
    }
    settled
}

/// Places and poses a companion sat on a spot whose ground line is `ground_y`, `held` seconds
/// into its time there with `remaining` to go, `frame` points wide. Returns the clip the stance
/// asks for, if it asks for one rather than leaving the moment's own.
pub(super) fn sit_at(
    creature: &mut Creature,
    kind: HangoutKind,
    ground_y: f32,
    held: f32,
    remaining: f32,
    frame: f32,
) -> Option<ActionKind> {
    let stance = seated_stance(kind, held, remaining);
    let unit = frame / CREATURE_ART_WIDTH;
    creature.state.position.y = ground_y + stance.dy * unit;
    creature.state.attention = Some(AttentionPose {
        target: Point {
            x: creature.state.position.x
                + stance.look.map_or(0.0, |look| look.0)
                    * unit
                    * if creature.state.facing_right {
                        1.0
                    } else {
                        -1.0
                    },
            y: ground_y + stance.look.map_or(-16.0, |look| look.1) * unit,
        },
        emotion: stance.emotion,
        hanging: 0.0,
        gesture: stance.gesture,
    });
    (stance.action != ActionKind::Idle).then_some(stance.action)
}

/// Where a companion stands to use a spot: on it, or beside it and turned toward it.
fn hangout_stands_beside(kind: HangoutKind) -> bool {
    matches!(
        kind,
        HangoutKind::Lookout
            | HangoutKind::TeaTable
            | HangoutKind::BookNook
            | HangoutKind::Campfire
            | HangoutKind::DrumStump
            | HangoutKind::BirdFeeder
    )
}

/// Where along the ground a companion coming from `from` stands to use a spot, and which way it
/// faces once there: on the cushion or the blanket; beside the lookout, looking out past it; and
/// beside anything else that is for standing at, on the side it comes from, turned toward it.
pub(super) fn hangout_stand(hangout: FreeHangout, from: Point, frame: f32) -> (f32, Option<bool>) {
    let from_right = from.x > hangout.at.x;
    match hangout.kind {
        HangoutKind::Lookout => (
            hangout.at.x + if hangout.open_right { -0.45 } else { 0.45 } * frame,
            Some(hangout.open_right),
        ),
        kind if hangout_stands_beside(kind) => (
            hangout.at.x + if from_right { 0.45 } else { -0.45 } * frame,
            Some(!from_right),
        ),
        _ => (hangout.at.x, None),
    }
}

/// Picks one quiet moment for a resident standing at `rest`. Everything it can choose is a clip
/// the colony already has; the choice comes from the colony's own seeded stream, so the same
/// colony always fidgets the same way.
/// A hangout spot free for a quiet moment: what it is, where it stands, and whether the open
/// desktop lies to its right.
#[derive(Clone, Copy, Debug)]
pub(super) struct FreeHangout {
    pub(super) kind: HangoutKind,
    pub(super) at: Point,
    pub(super) open_right: bool,
}

#[allow(clippy::too_many_arguments)]
fn choose_home_moment(
    rng: &mut ChaCha12Rng,
    creature: &mut Creature,
    rest: Point,
    house: Option<(Point, f32)>,
    neighbour: Option<(CreatureId, Point)>,
    belongings: &[Point],
    hangouts: &[FreeHangout],
    frame: f32,
) -> (HomeMoment, Option<CreatureId>) {
    // Two or three steps for something close by, stopping beside it rather than on top of it,
    // and always back on the same ground line the village stands on.
    let errand = belongings
        .iter()
        .copied()
        .map(|point| ((point.x - rest.x).abs(), point))
        .filter(|(distance, _)| *distance > frame * 0.6 && *distance <= frame * ERRAND_REACH_FRAMES)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, point)| Point {
            x: point.x - (point.x - rest.x).signum() * frame * 0.35,
            y: rest.y,
        });
    // Weighted so an ordinary visit is mostly nibbling and pottering; a nap or a wave is rarer
    // and worth noticing when it happens.
    let mut choices: Vec<(u8, ActionKind, f32, f32, Option<FreeHangout>)> = vec![
        (4, ActionKind::Eat, 6.0, 12.0, None),
        (4, ActionKind::Drink, 5.0, 10.0, None),
        (4, ActionKind::SoloPlay, 8.0, 16.0, None),
        (3, ActionKind::InspectScreen, 5.0, 9.0, None),
        (2, ActionKind::Sleep, 60.0, 150.0, None),
    ];
    if neighbour.is_some() {
        choices.push((3, ActionKind::Greet, 4.0, 7.0, None));
    }
    if errand.is_some() {
        choices.push((
            3,
            ActionKind::Traverse,
            ERRAND_WALK_SECS,
            ERRAND_WALK_SECS,
            None,
        ));
    }
    // A spot the person at the desk put down draws the moment it is for, a little more so for a
    // companion who feels like it: a sleepy one to the cushion, a hungry one to the blanket, a
    // curious one to the lookout. It is only ever one choice among the rest.
    for hangout in hangouts.iter().copied() {
        let (keen, action, low, high) = hangout_moment(hangout.kind, creature);
        choices.push((2 + 2 * u8::from(keen), action, low, high, Some(hangout)));
    }
    let total: u32 = choices.iter().map(|(weight, ..)| u32::from(*weight)).sum();
    let mut roll = rng.random_range(0..total);
    let (_, action, low, high, hangout) = choices
        .iter()
        .copied()
        .find(|(weight, ..)| {
            let hit = roll < u32::from(*weight);
            roll = roll.saturating_sub(u32::from(*weight));
            hit
        })
        .unwrap_or((1, ActionKind::Eat, 6.0, 12.0, None));
    let seconds = if low < high {
        rng.random_range(low..high)
    } else {
        low
    };

    if let Some(hangout) = hangout {
        // A blanket is for a drink as much as a snack.
        let action = if hangout.kind == HangoutKind::Blanket && rng.random_bool(0.4) {
            ActionKind::Drink
        } else {
            action
        };
        let (x, facing_right) = hangout_stand(hangout, creature.state.position, frame);
        let stand = Point { x, y: rest.y };
        let speed = 22.0 + creature.personality.activity * 18.0;
        let walk = (stand.x - creature.state.position.x).abs() / speed + 2.0;
        return (
            HomeMoment {
                action: ActionKind::Traverse,
                phase: MomentPhase::Away,
                remaining: walk.min(HANGOUT_WALK_SECS),
                rest,
                depth: 0.0,
                errand: Some(stand),
                courtesy: false,
                seat: None,
                held: 0.0,
                visit: Some(HangoutVisit {
                    action,
                    seconds,
                    facing_right,
                    seat: posed_at(hangout.kind).then_some(hangout.kind),
                }),
                offered: false,
            },
            None,
        );
    }

    let mut answering = None;
    match action {
        ActionKind::Greet => {
            if let Some((id, point)) = neighbour {
                creature.state.facing_right = point.x >= rest.x;
                answering = Some(id);
            }
        }
        ActionKind::InspectScreen => {
            if let Some((point, _)) = house {
                creature.state.facing_right = point.x >= rest.x;
            }
        }
        _ => {}
    }
    let walking = action == ActionKind::Traverse;
    (
        HomeMoment {
            action,
            phase: if walking {
                MomentPhase::Away
            } else {
                MomentPhase::Hold
            },
            remaining: seconds,
            rest,
            depth: if walking { 0.0 } else { creature.state.depth },
            errand: walking.then_some(errand).flatten(),
            courtesy: false,
            seat: None,
            held: 0.0,
            visit: None,
            offered: false,
        },
        answering,
    )
}

/// The village as it stands this tick, looked over once before any resident takes its turn: the
/// display and the ground it is on, where everyone's place and house are, what is on the ground,
/// and who is where. Nothing here changes while the residents are walked; what they set up for
/// one another as they go is a [`HomeDoings`].
struct HomeScene<'a> {
    now: OffsetDateTime,
    dt: f32,
    desktop: &'a DesktopSnapshot,
    /// Where the colony stands when the village has no commons to stroll.
    anchor: Point,
    /// Which way the open desktop lies from the home's corner: 1 from the left, -1 from the right.
    inward: f32,
    /// Where each member waits out a visit, and where its own house stands.
    resting: BTreeMap<CreatureId, Point>,
    houses: BTreeMap<CreatureId, HouseAt>,
    commons: Option<HomeCommons>,
    /// Each house's middle on the commons, and how close to it puts a frame across its door.
    doorways: Vec<(f32, f32)>,
    /// The paths in from the front of the grass to every door, and the one along the middle.
    paths: village_paths::VillagePaths,
    /// Where everyone stood as the tick began.
    standing: Vec<(CreatureId, Point)>,
    belongings: Vec<Point>,
    frame: f32,
    face_clear: f32,
    /// Everybody out in the open, and how fast they were going: whose face a walk should not
    /// dawdle in front of, nor keep step with.
    in_view: Vec<(CreatureId, Point, f32)>,
    hangouts: Vec<FreeHangout>,
    gardens: Vec<village_life::PlantedPatch>,
    /// Whether passive moments are off: a still desktop, or a hidden one.
    quiet: bool,
    reduce_motion: bool,
    /// How many of the colony have arrived.
    residents: usize,
    house_styles: [ShelterStyle; MAX_COLONY_CREATURES],
    house_depths: [u8; MAX_COLONY_CREATURES],
    /// Whose roof somebody is already sitting on.
    roofs_taken: Vec<usize>,
    onlookers: Vec<village_life::Onlooker>,
    with_visitor: bool,
    /// Who is standing at its own place with nothing on: a neighbour a moment might greet.
    settled: Vec<(CreatureId, Point)>,
    find_allowed: bool,
    /// Everybody as the tick began, with what each is doing with or about anybody else.
    everyone: Vec<village_company::Resident>,
    /// Who is at work somewhere it can be watched.
    working: Vec<village_life::Working>,
}

impl HomeScene<'_> {
    /// Whether a spot is no place to start something: right beside somebody busy there, or
    /// beside somebody standing there.
    fn spoken_for(&self, taken: &[(CreatureId, Point)], creature: CreatureId, x: f32) -> bool {
        let near = |other: f32| spacing::closer_than(other - x, self.face_clear);
        taken
            .iter()
            .any(|(id, spot)| *id != creature && near(spot.x))
            || self
                .in_view
                .iter()
                .any(|(id, at, speed)| *id != creature && speed.abs() < 1.0 && near(at.x))
    }
}

/// What the residents set up for one another as the tick goes, each turn seeing what the turns
/// before it began, and what is left to do once everyone has had its turn.
struct HomeDoings {
    /// Where somebody is busy, or on the way to be: a moment held somewhere, a visit to one of
    /// the spots the person at the desk put down, a nap on a cushion, a turn in the garden.
    /// Nobody stands about right beside such a spot until it is free, and nothing new starts
    /// there.
    taken: Vec<(CreatureId, Point)>,
    /// How many of the quiet moments at a door are under way, napping aside.
    moments: usize,
    /// How many are out and about on plans of their own.
    about: usize,
    /// Whether one of the little mishaps is under way: one of those at a time.
    mishap: bool,
    /// Who was asked for their company this tick.
    invites: Vec<village_company::Invite>,
    /// How many are indoors, never so many that the village looks empty.
    indoors: usize,
    /// What the plans asked of the others this tick.
    asides: Vec<village_life::Aside>,
    /// Who was greeted, where it stands, and for how long: it waves back once the turns are over.
    answering: Vec<(CreatureId, Point, f32)>,
    /// Who climbed onto a roof this tick.
    up_on_roofs: Vec<CreatureId>,
}

/// Where a resident's feet are headed this tick, at what pace against its ordinary walk, and its
/// place in a moment the village was asked to share, if it has one.
#[derive(Clone, Copy, Debug)]
struct HomeHeading {
    target: Point,
    /// How far back on the village ground `target` is.
    depth: f32,
    pace: f32,
    shared: Option<moments::MomentPlace>,
}

impl World {
    /// Where residents are busy at home, or on the way to be: a moment held somewhere, a visit
    /// to one of the spots the person at the desk put down, a turn in the garden.
    pub(super) fn busy_spots(&self) -> impl Iterator<Item = (CreatureId, Point)> + '_ {
        self.home_moments
            .iter()
            .filter_map(|(id, moment)| Some((*id, moment.spot()?)))
            .chain(
                self.village_life
                    .iter()
                    .filter_map(|(id, activity)| Some((*id, activity.plan.spot()?))),
            )
            // Two keeping company, or somebody looking on, stand wherever they have met.
            .chain(
                self.save
                    .creatures
                    .iter()
                    .filter(|creature| {
                        self.village_life
                            .get(&creature.id)
                            .is_some_and(village_life::VillageActivity::keeps_still)
                    })
                    .map(|creature| (creature.id, creature.state.position)),
            )
    }

    /// Where residents are standing still somewhere other than their own place: at the far end
    /// of a stroll, on a doorstep, waiting for their place to be free. A resident resting at its
    /// own place is not among them, since it makes room there as it would for a neighbour busy
    /// beside it, and nor is anybody walking past.
    pub(super) fn standing_about(&self) -> impl Iterator<Item = (CreatureId, Point)> + '_ {
        self.save
            .creatures
            .iter()
            .filter(|creature| {
                creature.state.arrival_delay_secs <= 0.0
                    && !creature.state.indoors
                    && creature.state.velocity.x.abs() < 1.0
                    && !self
                        .home_roam
                        .get(&creature.id)
                        .is_some_and(|step| step.leg == RoamLeg::Resting && step.reached(creature))
            })
            .map(|creature| (creature.id, creature.state.position))
    }

    /// Where each resident out on a stroll, or arriving at its door, is headed. Its own place is
    /// not among them: a resident whose place is spoken for waits nearby until it is free.
    pub(super) fn stroll_targets(&self) -> impl Iterator<Item = (CreatureId, Point)> + '_ {
        self.home_roam
            .iter()
            .filter(|(_, step)| matches!(step.leg, RoamLeg::Arriving | RoamLeg::Out))
            .map(|(id, step)| (*id, step.target))
    }

    pub(super) fn update_home_cycle(&mut self, desktop: &DesktopSnapshot) -> bool {
        let timeline_now = self.save.maximum_seen_utc;
        let ritual_shelter = self
            .colony_plan
            .as_ref()
            .is_some_and(|plan| plan.kind == RitualKind::ShelterGathering);
        // A village that stays out keeps the same rhythm, and two reasons to be home besides:
        // nobody at the desk to watch them roam, and the dark, when a visit lasts longer.
        let stays_out = self.save.home.stays_out;
        let away = stays_out && desktop.idle_duration >= AWAY_FROM_DESK;
        let visit = if stays_out && self.dark_at_home(timeline_now) {
            NIGHT_HOME_DURATION
        } else {
            HOME_DURATION
        };
        if !ritual_shelter
            && !away
            && self.village_moment.is_none()
            && self.save.companion.quiet_until.is_none()
            && self
                .save
                .home
                .active_since_utc
                .is_some_and(|started| timeline_now - started >= visit)
        {
            self.dismiss_home(timeline_now, false);
        }

        let due = !self.save.home.is_active()
            && self.colony_plan.is_none()
            && (away
                || self
                    .save
                    .home
                    .last_disappeared_utc
                    .is_none_or(|ended| timeline_now - ended >= HOME_COOLDOWN));
        if due && self.interaction.is_none() && self.resolve_home_monitor(desktop).is_some() {
            self.begin_home_visit(timeline_now);
        }
        // Between visits a village that stays out still needs a display to stand on.
        if stays_out
            && !self.save.home.is_active()
            && !self.save.home.display.is_some_and(|display| {
                desktop
                    .monitors
                    .iter()
                    .any(|monitor| monitor.display_key == display)
            })
        {
            let _ = self.resolve_home_monitor(desktop);
        }

        if ritual_shelter {
            return false;
        }
        // Runs before the paused and hidden branches of the tick take their early exit, so a
        // colony that is put on hold or tucked away settles out of whatever it was doing.
        if !self.save.home.is_active() || self.save.settings.paused || !self.save.settings.visible {
            self.cancel_home_moments();
            self.end_village_life();
            self.end_village_moment(false);
        }
        self.save.home.is_active()
    }

    /// The home appears and everyone sets off for it. Shared by the ordinary cycle and by a
    /// gathering the person at the desk asked for.
    fn begin_home_visit(&mut self, now: OffsetDateTime) {
        self.save.home.active_since_utc = Some(now);
        self.home_moments.clear();
        self.end_village_life();
        self.village_memory.clear();
        self.home_moment_timers.clear();
        self.home_roam.clear();
        self.clear_runtime_plans();
        Self::emit(&mut self.events, WorldEvent::HomeAppeared);
        self.visitor_home_appeared(now);
    }

    /// Call the whole colony home now, without waiting out the cooldown. It is an ordinary
    /// gathering in every other respect: the same length, the same cooldown afterwards, and the
    /// same ways of ending early.
    pub(super) fn send_home(&mut self, desktop: &DesktopSnapshot) -> bool {
        if self.save.home.is_active() {
            return true;
        }
        if self.save.settings.paused
            || self.interaction.is_some()
            || self.resolve_home_monitor(desktop).is_none()
        {
            return false;
        }
        let now = self.save.maximum_seen_utc;
        self.interrupt_colony_plan(now);
        self.begin_home_visit(now);
        let heading_home: Vec<_> = self
            .save
            .creatures
            .iter()
            .filter(|creature| creature.state.arrival_delay_secs <= 0.0)
            .map(|creature| creature.id)
            .collect();
        for creature_id in heading_home {
            self.show_bubble(creature_id, BubbleIcon::Home);
        }
        true
    }

    /// Send everyone back out from a visit home before it is over, to roam the desktop again: the
    /// way back out of a visit the person at the desk asked for, as `send_home` is the way in.
    /// The village stays where it is if it stays out, and goes if it comes and goes; either way
    /// the colony is out for the usual while before the next visit.
    pub(super) fn send_out(&mut self) -> bool {
        if !self.save.home.is_active() {
            return false;
        }
        let now = self.save.maximum_seen_utc;
        let heading_out: Vec<_> = self
            .save
            .creatures
            .iter()
            .filter(|creature| creature.state.arrival_delay_secs <= 0.0)
            .map(|creature| creature.id)
            .collect();
        self.dismiss_home(now, true);
        for creature_id in heading_out {
            self.show_bubble(creature_id, BubbleIcon::Sparkle);
        }
        true
    }

    /// Dark outside by the clock on the wall, for how long a visit home lasts while the village
    /// stays out.
    fn dark_at_home(&self, now: OffsetDateTime) -> bool {
        #[cfg(test)]
        if let Some(dark) = self.dark_at_home_for_tests {
            return dark;
        }
        discovery::after_dark(local_time_or_utc(now))
    }

    fn resolve_home_monitor(&mut self, desktop: &DesktopSnapshot) -> Option<MonitorInfo> {
        let preferred = self.save.home.display;
        let monitor = preferred
            .and_then(|display| {
                desktop.monitors.iter().find(|monitor| {
                    monitor.display_key == display
                        && !accessible_regions(&self.save.settings.habitat, monitor).is_empty()
                })
            })
            .or_else(|| {
                desktop.monitors.iter().find(|monitor| {
                    monitor.primary
                        && !accessible_regions(&self.save.settings.habitat, monitor).is_empty()
                })
            })
            .or_else(|| {
                desktop.monitors.iter().find(|monitor| {
                    !accessible_regions(&self.save.settings.habitat, monitor).is_empty()
                })
            })?
            .clone();
        self.save.home.display = Some(monitor.display_key);
        Some(monitor)
    }

    /// Walks every resident through its part of a visit home. The village is looked over once,
    /// then each resident takes its turn in colony order: sitting the tick out, a plan of its own
    /// about the village, where its feet are headed, a quiet moment in progress, the step itself
    /// and settling it, and what it does with time on its hands. What the turns set up for one
    /// another is seen to last. Each phase reads and changes the world exactly as the same lines
    /// did inline, so a colony lives the same life.
    pub(super) fn tick_homebound_creatures(
        &mut self,
        now: OffsetDateTime,
        dt: f32,
        desktop: &DesktopSnapshot,
    ) {
        let Some((scene, mut doings)) = self.survey_village(now, dt, desktop) else {
            return;
        };
        for index in 0..self.save.creatures.len() {
            // However far back a resident has gone, it stays there while the village has it:
            // only being carried off, or going off to a wonder, takes it forward again.
            let creature = &self.save.creatures[index];
            if !matches!(
                creature.state.action,
                ActionKind::Dragged | ActionKind::Tossed
            ) && !self.wonders.owns(creature.id)
            {
                self.village_walked.push(creature.id);
            }
            if self.sits_out_home_tick(index, &scene) {
                continue;
            }
            if self.follow_village_plan(index, &scene, &mut doings) {
                continue;
            }
            // A yawn, or a look at somebody, is had standing still, wherever it caught them.
            let creature = &mut self.save.creatures[index];
            if creature.state.beat.is_some() && !self.home_moments.contains_key(&creature.id) {
                creature.state.velocity = Point::default();
                continue;
            }
            let heading = self.homebound_heading(index, &scene, &doings);
            if self.hold_home_moment(index, &scene, heading) {
                continue;
            }
            self.come_down_to_walk_home(index, &scene);
            let Some((previous, next_action)) = self.homebound_step(index, &scene, heading) else {
                continue;
            };
            let Some(next_action) =
                self.settle_homebound_step(index, &scene, heading, previous, next_action)
            else {
                continue;
            };
            let Some(at_rest) =
                self.time_on_its_hands(index, &scene, &doings, heading, next_action)
            else {
                continue;
            };
            if self.take_up_village_plan(index, &scene, &mut doings, at_rest) {
                continue;
            }
            self.start_quiet_moment(index, &scene, &mut doings, heading.target);
        }
        let lively = !scene.quiet;
        let half = commons_half_width(scene.commons);
        self.behind_houses = self
            .save
            .creatures
            .iter()
            .filter(|creature| {
                scene
                    .paths
                    .hidden(creature.state.position.x, creature.state.depth, half)
            })
            .map(|creature| creature.id)
            .collect();
        self.finish_homebound_tick(now, doings, &scene);
        if lively {
            self.nod_in_passing(scene.frame);
        }
    }

    /// Looks the village over once before anyone takes its turn: the display and the ground it
    /// stands on, where everyone's place and house are, what is on the ground, and who is where
    /// and busy with what. `None` when the home has nowhere to stand this tick.
    fn survey_village<'a>(
        &mut self,
        now: OffsetDateTime,
        dt: f32,
        desktop: &'a DesktopSnapshot,
    ) -> Option<(HomeScene<'a>, HomeDoings)> {
        let monitor = self.resolve_home_monitor(desktop)?;
        let anchor = resolved_home_anchor(
            &self.save.home,
            colony_cottage_list(&self.save.creatures).as_slice(),
            &monitor,
            self.save.settings.display_scale,
            &self.save.settings.habitat,
        )?;
        let inward = match self.save.home.corner {
            HomeCorner::BottomLeft => 1.0,
            HomeCorner::BottomRight => -1.0,
        };
        // Where the colony settles when it is standing still, laid out by the same walk that
        // places the houses and the belongings, so no two faces end up behind one another.
        let (resting, houses) = self.village_places(desktop);
        // The ground between the two trees, and the doorways on it worth not standing in.
        let cottage_list = colony_cottage_list(&self.save.creatures);
        let commons = home_commons(
            &self.save.home,
            cottage_list.as_slice(),
            &desktop.monitors,
            &self.save.settings.habitat,
            self.save.settings.display_scale,
        );
        let mut doorways = Vec::with_capacity(cottage_list.as_slice().len() + 1);
        let mut doors = Vec::with_capacity(cottage_list.as_slice().len() + 1);
        let house_depths = self.save.home.house_depth_list(&self.save.creatures);
        let lot_widths = home_lot_widths(
            &self.save.home,
            cottage_list.as_slice(),
            &desktop.monitors,
            &self.save.settings.habitat,
            self.save.settings.display_scale,
        );
        if let Some(commons) = commons {
            for slot in 0..=cottage_list.as_slice().len() {
                let Some((_, point)) = home_dwelling_position(
                    &self.save.home,
                    slot,
                    cottage_list.as_slice(),
                    &desktop.monitors,
                    &self.save.settings.habitat,
                    self.save.settings.display_scale,
                ) else {
                    continue;
                };
                // Standing this close to a house's middle puts a frame across its door.
                doorways.push((point.x, CREATURE_FRAME_WIDTH / 2.0 * commons.scale));
                if let Some(width) = lot_widths.get(slot).copied().flatten() {
                    doors.push(village_paths::Door {
                        slot,
                        x: point.x,
                        half: width / 2.0 * commons.scale,
                        depth: f32::from(house_depths[slot.min(house_depths.len() - 1)]),
                    });
                }
            }
        }
        let paths = village_paths::VillagePaths::new(doors, commons.map_or(1.0, |c| c.scale));
        let standing: Vec<(CreatureId, Point)> = self
            .save
            .creatures
            .iter()
            .map(|creature| (creature.id, creature.state.position))
            .collect();
        let belongings = self.village_belongings(desktop);
        let frame = spacing::frame_width(self.save.settings.display_scale, monitor.scale_factor);
        // Everybody out in the open, and how fast they were going: whose face a walk should not
        // dawdle in front of, nor keep step with.
        let face_clear = frame * spacing::FACE_CLEAR_RATIO;
        // A guest walking round the village is somebody out in the open like anyone else.
        let in_view: Vec<(CreatureId, Point, f32)> = self
            .save
            .creatures
            .iter()
            .filter(|creature| creature.state.arrival_delay_secs <= 0.0 && !creature.state.indoors)
            .chain(self.save.visitors.on_stage())
            .map(|creature| {
                (
                    creature.id,
                    creature.state.position,
                    creature.state.velocity.x,
                )
            })
            .collect();
        // Where somebody is busy, or on the way to be: a moment held somewhere, a visit to one of
        // the spots the person at the desk put down, a nap on a cushion, a turn in the garden.
        // Nobody stands about right beside such a spot until it is free, and nothing new starts
        // there.
        // A guest out in the village has the place it is at, or on its way to, the same way.
        let taken: Vec<(CreatureId, Point)> = self.busy_spots().chain(self.guest_spot()).collect();
        // Where each spot the person at the desk put down stands, and which way the open desktop
        // lies from it, on the display the village is on.
        let middle = monitor.usable_bounds.x + monitor.usable_bounds.width / 2.0;
        let ground_items = home_ground_positions(
            &self.save.home,
            cottage_list.as_slice(),
            &desktop.monitors,
            &self.save.settings.habitat,
            self.save.settings.display_scale,
        );
        let hangouts: Vec<FreeHangout> = ground_items
            .iter()
            .filter(|(_, monitor_id, _)| *monitor_id == monitor.id)
            .filter_map(|(item, _, at)| match item {
                GroundItem::Hangout(kind) => Some(FreeHangout {
                    kind: *kind,
                    at: *at,
                    open_right: middle >= at.x,
                }),
                GroundItem::Garden(_) | GroundItem::Ornament(_) => None,
            })
            .collect();
        // The garden patches, and how far along each has grown by now.
        let gardens: Vec<village_life::PlantedPatch> = ground_items
            .iter()
            .filter(|(_, monitor_id, _)| *monitor_id == monitor.id)
            .filter_map(|(item, _, at)| {
                let GroundItem::Garden(kind) = item else {
                    return None;
                };
                let patch = self.save.home.gardens.iter().find(|p| p.kind == *kind)?;
                Some(village_life::PlantedPatch {
                    kind: *kind,
                    at: *at,
                    stage: patch.stage(now),
                })
            })
            .collect();
        // Passive moments are decoration. They stop for a still desktop and for a hidden one.
        let quiet = self.save.settings.reduce_motion || !self.save.settings.visible;
        let reduce_motion = self.save.settings.reduce_motion;
        if quiet {
            self.end_village_life();
        }
        self.village_memory.age(dt);
        let moments = self
            .home_moments
            .values()
            .filter(|moment| !moment.courtesy && moment.action != ActionKind::Sleep)
            .count();
        // Who is out and about on a plan of its own, and who is indoors: only so many of the
        // first, and never so many of the second that the village looks empty.
        let about = self
            .village_life
            .values()
            .filter(|activity| !activity.plan.indoors() && !activity.plan.answering())
            .count();
        let mishap = self
            .village_life
            .values()
            .any(|activity| activity.plan.mishap());
        let everyone: Vec<village_company::Resident> = self
            .save
            .creatures
            .iter()
            .map(|creature| {
                let activity = self.village_life.get(&creature.id);
                village_company::Resident {
                    id: creature.id,
                    at: creature.state.position,
                    depth: creature.state.depth,
                    part: activity.and_then(village_life::VillageActivity::part),
                    working: activity.is_some_and(|activity| activity.working().is_some())
                        || self
                            .home_moments
                            .get(&creature.id)
                            .is_some_and(|moment| moment.watchable().is_some()),
                    home_x: resting.get(&creature.id).map(|place| place.x),
                }
            })
            // A guest out in the village is somebody to keep out of the face of like anyone.
            .chain(
                self.save
                    .visitors
                    .on_stage()
                    .map(|guest| village_company::Resident {
                        id: guest.id,
                        at: guest.state.position,
                        depth: guest.state.depth,
                        // Keeping somebody company who came over to it.
                        part: self.guest_company().map(village_company::guest_part),
                        working: false,
                        home_x: None,
                    }),
            )
            .collect();
        let working: Vec<village_life::Working> = self
            .village_life
            .iter()
            .filter_map(|(id, activity)| {
                let (at, depth, garden) = activity.working()?;
                Some(village_life::Working {
                    id: *id,
                    at,
                    depth,
                    garden,
                    eating: false,
                })
            })
            .chain(self.home_moments.iter().filter_map(|(id, moment)| {
                let (at, depth, eating) = moment.watchable()?;
                Some(village_life::Working {
                    id: *id,
                    at,
                    depth,
                    garden: false,
                    eating,
                })
            }))
            .collect();
        let indoors = self
            .village_life
            .values()
            .filter(|activity| activity.plan.indoors())
            .count();
        let residents = self
            .save
            .creatures
            .iter()
            .filter(|creature| {
                creature.state.arrival_delay_secs <= 0.0 && !self.house_visit.contains(&creature.id)
            })
            .count();
        let house_styles = self.save.home.house_style_list(&self.save.creatures);
        // Whose roof somebody is already sitting on.
        let roofs_taken: Vec<usize> = self
            .village_life
            .values()
            .filter_map(|activity| match activity.plan {
                village_life::Plan::Roof { slot, .. } => Some(slot),
                _ => None,
            })
            .collect();
        // Who is standing about or strolling at home with nothing on, and could stop to look at
        // something.
        let onlookers: Vec<village_life::Onlooker> =
            self.save
                .creatures
                .iter()
                .filter(|creature| {
                    creature.state.arrival_delay_secs <= 0.0
                        && matches!(
                            creature.state.action,
                            ActionKind::Homebound | ActionKind::Traverse
                        )
                        && !creature.state.indoors
                        && !self.home_moments.contains_key(&creature.id)
                        && !self.village_life.contains_key(&creature.id)
                })
                .map(|creature| village_life::Onlooker {
                    id: creature.id,
                    at: creature.state.position,
                    watching: creature.state.beat.is_some(),
                    home: self.home_roam.get(&creature.id).is_some_and(|step| {
                        step.leg != RoamLeg::Arriving || step.reached(creature)
                    }),
                })
                .collect();
        let with_visitor = self.save.visitors.on_stage().is_some();
        let settled: Vec<(CreatureId, Point)> = self
            .save
            .creatures
            .iter()
            .filter(|creature| {
                creature.state.arrival_delay_secs <= 0.0
                    && creature.state.action == ActionKind::Homebound
                    && !self.home_moments.contains_key(&creature.id)
                    && !self.village_life.contains_key(&creature.id)
            })
            .filter_map(|creature| Some((creature.id, *resting.get(&creature.id)?)))
            .collect();
        let find_allowed = self.trinket_find_allowed(now);
        Some((
            HomeScene {
                now,
                dt,
                desktop,
                anchor,
                inward,
                resting,
                houses,
                commons,
                doorways,
                paths,
                standing,
                belongings,
                frame,
                face_clear,
                in_view,
                hangouts,
                gardens,
                quiet,
                reduce_motion,
                residents,
                house_styles,
                house_depths,
                roofs_taken,
                onlookers,
                with_visitor,
                settled,
                find_allowed,
                everyone,
                working,
            },
            HomeDoings {
                taken,
                moments,
                about,
                mishap,
                invites: Vec::new(),
                indoors,
                asides: Vec::new(),
                answering: Vec::new(),
                up_on_roofs: Vec::new(),
            },
        ))
    }

    /// Whether something other than the village has the resident at `index` this tick: being
    /// handled, a wonder, a house open elsewhere, still arriving, or a pet it is reacting to.
    /// Its action clock advances here, once it is on the ground, before the pet is measured
    /// against it.
    fn sits_out_home_tick(&mut self, index: usize, scene: &HomeScene) -> bool {
        let HomeScene {
            now, dt, desktop, ..
        } = *scene;
        let creature = &mut self.save.creatures[index];
        if self
            .interaction
            .as_ref()
            .is_some_and(|interaction| interaction.creature_id == creature.id)
        {
            self.home_moments.remove(&creature.id);
            return true;
        }
        // Off to a wonder, or playing on one: it has its feet until it is over.
        if self.wonders.owns(creature.id) {
            self.home_moments.remove(&creature.id);
            return true;
        }
        // Away in a house open elsewhere.
        if self.house_visit.contains(&creature.id) {
            return true;
        }
        if creature.state.arrival_delay_secs > 0.0 {
            creature.state.arrival_delay_secs = (creature.state.arrival_delay_secs - dt).max(0.0);
            if creature.state.arrival_delay_secs == 0.0 {
                creature.born_at_utc = now;
                let id = creature.id;
                Self::emit(
                    &mut self.events,
                    WorldEvent::CreatureSpawned { creature_id: id },
                );
                self.begin_entrance(id, desktop);
            }
            return true;
        }
        creature.state.action_elapsed += dt;
        if creature.state.action == ActionKind::PetReaction
            && creature.state.action_elapsed < creature.state.action_duration
        {
            self.home_moments.remove(&creature.id);
            return true;
        }
        false
    }

    /// A plan of its own about the village owns the resident's feet until it is over, and then
    /// it goes back to strolling from wherever it has got to. Returns whether the plan still has
    /// it this tick.
    fn follow_village_plan(
        &mut self,
        index: usize,
        scene: &HomeScene,
        doings: &mut HomeDoings,
    ) -> bool {
        let HomeScene {
            now,
            dt,
            commons,
            frame,
            with_visitor,
            find_allowed,
            ..
        } = *scene;
        let creature = &mut self.save.creatures[index];
        let Some(activity) = self.village_life.get_mut(&creature.id) else {
            return false;
        };
        // A plan made for the village as it was is let go if the village has changed under it:
        // the resident is put back on the ground and goes on from there.
        let ground = commons.map(|commons| village_life::PlanGround {
            commons,
            house: scene
                .houses
                .get(&creature.id)
                .map(|(point, _, slot)| (*point, *slot)),
            patch: match activity.plan {
                village_life::Plan::Garden { patch, .. } => scene
                    .gardens
                    .iter()
                    .find(|planted| planted.kind == patch)
                    .map(|planted| planted.at),
                _ => None,
            },
        });
        if !activity.still_on(ground) {
            if let Some(landing) = village_life::settle(activity, creature) {
                // The house it was sitting on has moved: straight down from where it is.
                let landing = Point {
                    x: creature.state.position.x,
                    y: landing.y,
                };
                self.window_journeys
                    .insert(creature.id, village_life::roof_hop_down(creature, landing));
            }
            self.village_life.remove(&creature.id);
            return true;
        }
        let mut context = village_life::VillageContext {
            rng: &mut self.village_life_rng,
            events: &mut self.events,
            asides: &mut doings.asides,
            found: &self.save.companion.scrapbook,
            now,
            created: self.save.created_at_utc,
            with_visitor,
            onlookers: &scene.onlookers,
            frame,
            find_allowed,
            paths: &scene.paths,
            everyone: &scene.everyone,
            invites: &mut doings.invites,
            ground_y: commons.map_or(creature.state.position.y, |commons| commons.ground_y),
            span: commons.map_or((f32::MIN, f32::MAX), |commons| commons.standing_span()),
            half: commons_half_width(commons),
        };
        let was_on_roof = creature
            .state
            .beat
            .is_some_and(|beat| beat.kind == BeatKind::RoofSit);
        let before = creature.state.position;
        let going_on = village_life::advance(activity, creature, dt, &mut context);
        // How fast its plan is walking it, for everybody else to see: a stroll close behind
        // drops back from it, and nobody takes it for somebody standing there.
        if dt > 0.0 && !creature.state.indoors {
            creature.state.velocity = Point {
                x: (creature.state.position.x - before.x) / dt,
                y: 0.0,
            };
        }
        if !was_on_roof
            && creature
                .state
                .beat
                .is_some_and(|beat| beat.kind == BeatKind::RoofSit)
        {
            doings.up_on_roofs.push(creature.id);
        }
        if going_on {
            return true;
        }
        // Over: what it did is remembered, and either it leads straight on to something else or
        // a rest is had first.
        let turned_down = activity.turned_down();
        let plan = activity.plan;
        let follows = self.village_memory.finished(
            creature.id,
            &plan,
            turned_down,
            &mut self.village_life_rng,
        );
        let wait = self.village_life_rng.random_range(if follows {
            VILLAGE_LIFE.follow_on_secs
        } else {
            VILLAGE_LIFE.next_turn_secs
        });
        self.home_moment_timers.insert(creature.id, wait);
        self.village_life.remove(&creature.id);
        creature.state.indoors = false;
        creature.state.beat = None;
        false
    }

    /// Where the resident's feet are headed this tick. Reduced motion keeps the colony where it
    /// stands, and so does a hidden one — there is no sense walking a village nobody can see.
    /// Otherwise everyone has the run of the ground between the two trees. A moment in progress
    /// owns the creature's feet: it is doing its small thing where it was asked, not on the way
    /// to somewhere else. A companion in a moment the village was asked to share has its own
    /// place in the line, and nothing else to do at its door until the moment is over.
    fn homebound_heading(
        &mut self,
        index: usize,
        scene: &HomeScene,
        doings: &HomeDoings,
    ) -> HomeHeading {
        let HomeScene {
            dt,
            anchor,
            commons,
            quiet,
            ..
        } = *scene;
        let creature = &self.save.creatures[index];
        let anchored = scene.resting.get(&creature.id).copied().unwrap_or(anchor);
        let shared = self
            .village_moment
            .as_ref()
            .and_then(|plan| plan.place(creature.id));
        if shared.is_some() {
            self.home_moments.remove(&creature.id);
        }
        let (target, pace, depth) = if let Some(place) = shared {
            (place.spot, 1.0, 0.0)
        } else if let Some(moment) = self.home_moments.get(&creature.id) {
            (moment.rest, 1.0, moment.depth)
        } else {
            match commons.filter(|_| !quiet) {
                Some(commons) => roam_target(
                    &mut self.home_roam,
                    &mut self.home_roam_rng,
                    (&scene.paths, &mut self.village_paths_rng),
                    creature,
                    commons,
                    scene
                        .houses
                        .get(&creature.id)
                        .map(|(point, half, _)| (*point, *half)),
                    &scene.standing,
                    &doings.taken,
                    &scene.doorways,
                    anchored,
                    dt,
                ),
                // Still, or hidden, a resident stays as far back as it is.
                None => (anchored, 1.0, creature.state.depth),
            }
        };
        HomeHeading {
            target,
            depth,
            pace,
            shared,
        }
    }

    /// A quiet moment in progress holds the creature where it is, or walks the two or three steps
    /// of an errand. Anything that moves the village ends it at once. Returns whether the moment
    /// has the resident this tick; otherwise whatever was left of one is dropped.
    fn hold_home_moment(&mut self, index: usize, scene: &HomeScene, heading: HomeHeading) -> bool {
        let HomeScene {
            dt,
            frame,
            reduce_motion,
            ..
        } = *scene;
        let target = heading.target;
        let creature = &mut self.save.creatures[index];
        // A moment at a belonging or a hangout spot, chosen somewhere back in the village, is
        // walked down to the front first; it starts once the resident is there.
        if self
            .home_moments
            .get(&creature.id)
            .is_some_and(|moment| !village_paths::same_depth(creature.state.depth, moment.depth))
        {
            return false;
        }
        let was_seated = self
            .home_moments
            .get(&creature.id)
            .is_some_and(|moment| moment.seat.is_some());
        let held = self
            .home_moments
            .get_mut(&creature.id)
            .and_then(|moment| advance_home_moment(moment, creature, target, dt));
        // Sat on a bench or a swing, in a hammock, or down by the books: placed and posed
        // there for as long as it lasts, and back on its feet on the ground once it is over.
        let seated = held.and_then(|(action, remaining)| {
            let moment = self.home_moments.get(&creature.id)?;
            let kind = moment.seat.filter(|_| moment.phase == MomentPhase::Hold)?;
            let action = sit_at(creature, kind, moment.rest.y, moment.held, remaining, frame)
                .unwrap_or(action);
            Some((action, remaining))
        });
        if seated.is_none() && was_seated {
            creature.state.attention = None;
            creature.state.position.y = target.y;
        }
        let held = seated.or(held);
        if let Some((action, remaining)) = held {
            if creature.state.action != action {
                creature.state.action = action;
                creature.state.action_elapsed = 0.0;
                creature.state.action_duration = remaining.max(dt);
                // Its own little ways come home with it, but a moment at the door teaches
                // nothing, so nothing new is picked up here.
                cue_habit(
                    creature,
                    action,
                    &mut self.habit_rng,
                    false,
                    reduce_motion,
                    &mut self.events,
                );
                Self::emit(
                    &mut self.events,
                    WorldEvent::ActionStarted {
                        creature_id: creature.id,
                        action,
                    },
                );
            }
            creature.state.velocity = Point::default();
            creature.state.drives.comfort = (creature.state.drives.comfort + dt * 0.01).min(1.0);
            creature.state.drives.arousal = (creature.state.drives.arousal - dt * 0.04).max(0.0);
            return true;
        }
        self.home_moments.remove(&creature.id);
        false
    }

    /// Come down from a ledge before walking home. Reuse the existing journey so a house
    /// dismissal in mid-descent still finishes the landing through the ordinary tick path.
    fn come_down_to_walk_home(&mut self, index: usize, scene: &HomeScene) {
        let desktop = scene.desktop;
        let creature = &mut self.save.creatures[index];
        if !self.window_journeys.contains_key(&creature.id)
            && (creature.state.surface.kind == SurfaceKind::WindowLedge
                || creature.state.action != ActionKind::Traverse)
            && let Some((monitor_id, floor)) = nearest_habitat_point(
                &self.save.settings.habitat,
                &desktop.monitors,
                creature.state.position,
                self.save.settings.display_scale,
            )
            && (floor.y - creature.state.position.y).abs() > 0.5
        {
            self.window_journeys.insert(
                creature.id,
                WindowJourney::Hop(HopJourney {
                    start: creature.state.position,
                    target: floor,
                    surface: SurfaceAttachment {
                        kind: SurfaceKind::ScreenFloor,
                        monitor_id,
                        window_key: None,
                        relative_x: 0.5,
                    },
                    // A crouch to spring from first.
                    elapsed: -HOP_GATHER_SECS,
                    duration: (creature.state.position.distance(floor) / 180.0).max(0.1),
                    lift: 0.0,
                    ballistic: false,
                }),
            );
        }
    }

    /// One step of the way: the journey down off a ledge if one is under way, and otherwise the
    /// walk toward where it is headed, at a stroll's pace or the ordinary one. Returns where it
    /// stood before and the clip the step calls for, or `None` when a journey that no longer
    /// holds up has been settled instead.
    fn homebound_step(
        &mut self,
        index: usize,
        scene: &HomeScene,
        HomeHeading {
            target,
            depth,
            pace,
            shared,
        }: HomeHeading,
    ) -> Option<(Point, ActionKind)> {
        let HomeScene {
            dt,
            desktop,
            inward,
            face_clear,
            ..
        } = *scene;
        let creature = &mut self.save.creatures[index];
        let previous = creature.state.position;
        let next_action = if let Some(journey) = self.window_journeys.get_mut(&creature.id) {
            if !journey.valid(desktop) {
                self.window_journeys.remove(&creature.id);
                settle_interrupted_journey(
                    creature,
                    desktop,
                    &self.save.settings.habitat,
                    self.save.settings.display_scale,
                    &mut self.events,
                );
                return None;
            }
            let step = journey.advance_with_fall_speed(dt, !self.save.settings.reduce_motion);
            creature.state.position = step.position;
            if step.complete {
                creature.state.surface = journey.surface().clone();
                self.window_journeys.remove(&creature.id);
            }
            ActionKind::Landing
        } else {
            // On the way somewhere further into the village or back out of it, the next stretch
            // is to the foot or the head of a path, and up or down it.
            let waypoint = scene
                .paths
                .toward(previous, creature.state.depth, target, depth);
            // A stroll is unhurried, but it does not dawdle past anybody: in front of
            // somebody, it is the ordinary walk until it is by. Picking up the pace and
            // easing off again take a moment, rather than happening between two steps.
            let passing = scene.in_view.iter().any(|(id, at, _)| {
                *id != creature.id && spacing::closer_than(at.x - previous.x, face_clear)
            });
            // Somebody close ahead going the same way is not walked in step with, face behind
            // body: it drops back until there is room.
            let heading = (waypoint.point.x - previous.x).signum();
            let leading = scene
                .in_view
                .iter()
                .filter(|(id, at, speed)| {
                    let ahead = (at.x - previous.x) * heading;
                    *id != creature.id
                        && speed.abs() >= 1.0
                        && speed.signum() == heading
                        && (ahead > 0.0 || (ahead == 0.0 && *id > creature.id))
                        && spacing::closer_than(at.x - previous.x, face_clear)
                })
                .map(|(_, _, speed)| speed.abs())
                .min_by(f32::total_cmp);
            let stride = WALK_SPEED + creature.personality.activity * WALK_SPEED_PER_ACTIVITY;
            let wanted = match leading {
                Some(speed) => (stride * pace).min(speed * FALLING_BEHIND),
                None => stride * if passing { 1.0 } else { pace },
            };
            let was = creature.state.velocity.x.hypot(creature.state.velocity.y);
            let speed = if pace < 1.0 && was > 0.0 {
                let ease = stride * (1.0 - STROLL_PACE) * dt / BRISK_EASE_SECS;
                wanted.clamp(was - ease, was + ease)
            } else {
                wanted
            };
            let pace = speed / stride;
            let arrived_before =
                previous == target && village_paths::same_depth(creature.state.depth, depth);
            if !arrived_before {
                scene.paths.step(creature, waypoint, speed, dt);
                // A stroll's steps are slower as well as shorter, so its feet keep pace with
                // the ground: the walk cycle runs at the stroll's own pace.
                if pace < 1.0 && creature.state.action == ActionKind::Traverse {
                    creature.state.action_elapsed -= dt * (1.0 - pace);
                }
            }
            let arrived = creature.state.position == target
                && village_paths::same_depth(creature.state.depth, depth);
            if arrived
                && let Some(place) = shared
                && let Some(plan) = &self.village_moment
            {
                // In its place: turned to the middle of the line, waiting for the others and
                // then doing what the moment is for.
                if (plan.centre.x - target.x).abs() > 0.5 {
                    creature.state.facing_right = plan.centre.x > target.x;
                }
                if plan.together {
                    place.action
                } else {
                    ActionKind::Homebound
                }
            } else if arrived {
                creature.state.facing_right = inward > 0.0;
                match self.home_moments.get_mut(&creature.id) {
                    Some(moment) if moment.remaining > 0.0 => {
                        moment.remaining -= dt;
                        moment.action
                    }
                    _ => {
                        self.home_moments.remove(&creature.id);
                        ActionKind::Homebound
                    }
                }
            } else {
                ActionKind::Traverse
            }
        };
        Some((previous, next_action))
    }

    /// Settles the step just taken: kept inside the habitat, its speed and display noted, the
    /// clip changed if the step calls for another, and its drives eased by being home. Returns
    /// the clip it ends the tick in, or `None` when the ground went from under it and it was
    /// settled by the ordinary support recovery instead.
    fn settle_homebound_step(
        &mut self,
        index: usize,
        scene: &HomeScene,
        heading: HomeHeading,
        previous: Point,
        mut next_action: ActionKind,
    ) -> Option<ActionKind> {
        let HomeScene {
            dt,
            desktop,
            reduce_motion,
            ..
        } = *scene;
        let shared = heading.shared;
        let creature = &mut self.save.creatures[index];
        // A disconnected/excluded part of the habitat is not a shortcut home. Wait at its
        // boundary; if the habitat itself changed underneath us, use normal support recovery.
        if !desktop.monitors.iter().any(|current| {
            habitat_contains(
                &self.save.settings.habitat,
                current,
                creature.state.position,
            )
        }) {
            creature.state.position = previous;
            self.window_journeys.remove(&creature.id);
            if !desktop
                .monitors
                .iter()
                .any(|current| habitat_contains(&self.save.settings.habitat, current, previous))
            {
                settle_interrupted_journey(
                    creature,
                    desktop,
                    &self.save.settings.habitat,
                    self.save.settings.display_scale,
                    &mut self.events,
                );
                return None;
            }
            next_action = ActionKind::Idle;
        }
        creature.state.velocity = if dt > 0.0 && next_action != ActionKind::Homebound {
            Point {
                x: (creature.state.position.x - previous.x) / dt,
                y: (creature.state.position.y - previous.y) / dt,
            }
        } else {
            Point::default()
        };
        // Keep rendering on the source display until the creature actually crosses the seam.
        if let Some(current) = desktop
            .monitors
            .iter()
            .find(|current| current.bounds.contains(creature.state.position))
        {
            creature.state.surface = SurfaceAttachment {
                kind: SurfaceKind::ScreenFloor,
                monitor_id: current.id,
                window_key: None,
                relative_x: ((creature.state.position.x - current.usable_bounds.x)
                    / current.usable_bounds.width)
                    .clamp(0.0, 1.0),
            };
        }
        if creature.state.action != next_action {
            creature.state.action = next_action;
            creature.state.action_elapsed = 0.0;
            creature.state.action_duration = HOME_DURATION.whole_seconds() as f32;
            Self::emit(
                &mut self.events,
                WorldEvent::ActionStarted {
                    creature_id: creature.id,
                    action: next_action,
                },
            );
            // A moment shared because it was asked for is a real one: done the companion's
            // own way, and somewhere a habit can be picked up.
            if shared.is_some_and(|place| place.action == next_action) {
                cue_habit(
                    creature,
                    next_action,
                    &mut self.habit_rng,
                    true,
                    reduce_motion,
                    &mut self.events,
                );
            }
        }
        if let Some(place) = shared
            && next_action == place.action
        {
            creature.state.attention = self.village_moment.as_ref().and_then(|plan| plan.pose());
        }
        creature.state.drives.comfort = (creature.state.drives.comfort + dt * 0.01).min(1.0);
        creature.state.drives.arousal = (creature.state.drives.arousal - dt * 0.04).max(0.0);
        Some(next_action)
    }

    /// A resident with time on its hands: every so often, one thing. Its wait runs at its own
    /// tempo whatever its feet are doing, so a stroll does not put its turn off, and comes due
    /// once it is standing at its own place or its door — never in front of somebody busy or
    /// standing there, and not at the far end of a stroll. One with something it means to get
    /// straight on with does not wait to be back at its place for it. Waiting for the rest of a
    /// shared moment to gather is not time on its hands. Returns whether its turn is due now,
    /// and if so whether it is at rest at its own place, where a quiet moment could be had.
    fn time_on_its_hands(
        &mut self,
        index: usize,
        scene: &HomeScene,
        doings: &HomeDoings,
        heading: HomeHeading,
        next_action: ActionKind,
    ) -> Option<bool> {
        let HomeScene { dt, quiet, .. } = *scene;
        let HomeHeading { target, shared, .. } = heading;
        let creature = &self.save.creatures[index];
        if shared.is_some() {
            self.home_moment_timers.remove(&creature.id);
            return None;
        }
        if quiet {
            return None;
        }
        let pace = tempo(creature, doings.about, doings.indoors, scene.residents);
        let due = {
            let remaining = self
                .home_moment_timers
                .entry(creature.id)
                .or_insert_with(|| {
                    self.home_moment_rng
                        .random_range(VILLAGE_LIFE.first_turn_secs)
                });
            *remaining -= dt * pace;
            *remaining <= 0.0
        };
        if !due {
            return None;
        }
        let strolling = self
            .home_roam
            .get(&creature.id)
            .is_some_and(|step| step.leg == RoamLeg::Out);
        let at_rest = next_action == ActionKind::Homebound
            && !strolling
            && !scene.spoken_for(&doings.taken, creature.id, target.x);
        let on_its_feet = matches!(next_action, ActionKind::Homebound | ActionKind::Traverse);
        (at_rest || (on_its_feet && self.village_memory.eager(creature.id))).then_some(at_rest)
    }

    /// Something about the village rather than a quiet moment at the door: the garden, its
    /// house, indoors, its roof, or a small mishap along the way, where the commons offers one.
    /// Returns whether the resident's turn is spent — on a plan it has taken up, on waiting its
    /// turn, or because there is no commons and somebody already has the one quiet moment.
    fn take_up_village_plan(
        &mut self,
        index: usize,
        scene: &HomeScene,
        doings: &mut HomeDoings,
        at_rest: bool,
    ) -> bool {
        let HomeScene {
            commons,
            frame,
            residents,
            ..
        } = *scene;
        let creature = &self.save.creatures[index];
        let moment_free = at_rest && doings.moments < max_moments(residents);
        let Some(commons) = commons else {
            return !moment_free;
        };
        let plan_free = doings.about < max_about(residents);
        // A job it was taken from in the middle of is gone back to, if there is still room.
        let resumed = self.village_memory.resume(creature.id).filter(|plan| {
            plan_free
                && plan
                    .spot()
                    .is_none_or(|spot| !scene.spoken_for(&doings.taken, creature.id, spot.x))
        });
        if let Some(plan) = resumed {
            self.begin_village_plan(creature.id, plan, doings);
            return true;
        }
        let friends: Vec<village_life::Friend> = scene
            .onlookers
            .iter()
            .filter(|onlooker| {
                // With a guest in the village, the residents' company is the guest's.
                !scene.with_visitor
                    && onlooker.id != creature.id
                    && onlooker.home
                    && !self.behind_houses.contains(&onlooker.id)
                    && !onlooker.watching
                    && !self.village_memory.met(creature.id, onlooker.id)
            })
            .map(|onlooker| village_life::Friend {
                id: onlooker.id,
                at: onlooker.at,
                bond: self.bond(creature.id, onlooker.id),
                guest: false,
            })
            // And the guest is somebody to go over to, once a visit, while it stands about.
            .chain(
                self.guest_free_for_company()
                    .filter(|(guest, at)| {
                        // Only to a guest with room beside it: company is not kept in a
                        // neighbour's face, and a guest among others is left to them.
                        let room = !scene.everyone.iter().any(|other| {
                            other.id != *guest
                                && other.id != creature.id
                                && (other.at.x - at.x).abs() < scene.frame * 1.6
                        });
                        scene.with_visitor && room && !self.village_memory.met(creature.id, *guest)
                    })
                    .map(|(guest, at)| village_life::Friend {
                        id: guest,
                        at,
                        bond: self.guest_bond(creature.id),
                        guest: true,
                    }),
            )
            .collect();
        let house = scene.houses.get(&creature.id).map(|(at, half, slot)| {
            let style = scene.house_styles[(*slot).min(scene.house_styles.len() - 1)];
            // A house set back on the ground stands that much higher up the display.
            let depth = f32::from(scene.house_depths[(*slot).min(scene.house_depths.len() - 1)]);
            let height = house_roof_height(&self.save.home.shelter, style, *slot == 0) + depth;
            village_life::OwnHouse {
                depth,
                slot: *slot,
                at: *at,
                half: *half,
                style,
                roof: Point {
                    x: at.x,
                    y: at.y - height * commons.scale,
                },
            }
        });
        let cushions: Vec<Point> = scene
            .hangouts
            .iter()
            .filter(|hangout| hangout.kind == HangoutKind::Cushion)
            .filter(|hangout| {
                !scene.standing.iter().any(|(id, point)| {
                    *id != creature.id && (point.x - hangout.at.x).abs() < frame * 0.6
                }) && !scene.spoken_for(&doings.taken, creature.id, hangout.at.x)
            })
            .map(|hangout| hangout.at)
            .collect();
        let busy: Vec<Point> = doings
            .taken
            .iter()
            .map(|(id, spot)| (*id, *spot))
            .chain(
                scene
                    .in_view
                    .iter()
                    .filter(|(_, _, speed)| speed.abs() < 1.0)
                    .map(|(id, at, _)| (*id, *at)),
            )
            .filter(|(id, _)| *id != creature.id)
            .map(|(_, spot)| spot)
            .collect();
        let options = village_life::VillageOptions {
            commons,
            frame,
            house,
            gardens: &scene.gardens,
            cushions: &cushions,
            onlookers: &scene.onlookers,
            taken: &busy,
            may_go_in: doings.indoors < village_life::max_indoors(residents),
            crowd: residents
                .saturating_sub(doings.indoors)
                .saturating_sub(village_life::uncrowded(residents))
                .min(village_life::CROWD_MOST) as u32,
            long_stays: village_life::uncrowded(residents) < residents,
            // Asked of the plans as they stand now, not as the tick began: a mini shares its big
            // version's roof, and both may have a turn in the one tick.
            roof_free: house.is_some_and(|house| {
                !scene.roofs_taken.contains(&house.slot)
                    && !self.village_life.values().any(|activity| {
                        matches!(activity.plan, village_life::Plan::Roof { slot, .. } if slot == house.slot)
                    })
            }),
            moment_free,
            plan_free,
            mishap_free: !doings.mishap,
            friends: &friends,
            working: &scene.working,
            recent: self.village_memory.recent(creature.id),
            paths: &scene.paths,
        };
        let creature_id = creature.id;
        let choice = village_life::choose(&mut self.village_life_rng, creature, &options);
        self.village_memory.spent(creature_id);
        match choice {
            village_life::Choice::Moment => false,
            village_life::Choice::Wait => {
                // Nothing it can do just now: it asks again in a little while, not every tick.
                let wait = self
                    .village_life_rng
                    .random_range(VILLAGE_LIFE.ask_again_secs);
                self.home_moment_timers.insert(creature_id, wait);
                true
            }
            village_life::Choice::Plan(plan) => {
                self.begin_village_plan(creature_id, plan, doings);
                true
            }
        }
    }

    /// Sets a resident off on a plan about the village, and counts it against what the others
    /// may start this tick.
    fn begin_village_plan(
        &mut self,
        creature_id: CreatureId,
        plan: village_life::Plan,
        doings: &mut HomeDoings,
    ) {
        if plan.indoors() {
            doings.indoors += 1;
        } else {
            doings.about += 1;
        }
        doings.mishap |= plan.mishap();
        // Should the plan be cut short, this is the rest it has before its next turn; one that
        // runs its course sets its own.
        let wait = self
            .village_life_rng
            .random_range(VILLAGE_LIFE.next_turn_secs);
        self.home_moment_timers.insert(creature_id, wait);
        if let Some(spot) = plan.spot() {
            doings.taken.push((creature_id, spot));
        }
        self.village_life
            .insert(creature_id, village_life::VillageActivity::new(plan));
    }

    /// One of the quiet moments at its door: chosen for the resident, with the neighbour it
    /// might greet and the hangout spots nobody else is standing on or busy beside, and the
    /// neighbour's answer kept for once everyone has had its turn.
    fn start_quiet_moment(
        &mut self,
        index: usize,
        scene: &HomeScene,
        doings: &mut HomeDoings,
        target: Point,
    ) {
        let frame = scene.frame;
        let creature = &mut self.save.creatures[index];
        let neighbour = scene
            .settled
            .iter()
            .copied()
            .filter(|(id, _)| *id != creature.id)
            .map(|(id, point)| (target.distance(point), id, point))
            .filter(|(distance, ..)| *distance <= frame * 4.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id, point)| (id, point));
        // The spots nobody else is standing on right now, nor busy right beside.
        let free: Vec<FreeHangout> = scene
            .hangouts
            .iter()
            .copied()
            .filter(|hangout| {
                let (stand, _) = hangout_stand(*hangout, creature.state.position, frame);
                !scene.standing.iter().any(|(id, point)| {
                    *id != creature.id && (point.x - hangout.at.x).abs() < frame * 0.6
                }) && !scene.spoken_for(&doings.taken, creature.id, stand)
            })
            .collect();
        let (moment, answered) = choose_home_moment(
            &mut self.home_moment_rng,
            creature,
            target,
            scene
                .houses
                .get(&creature.id)
                .map(|(point, half, _)| (*point, *half)),
            neighbour,
            &scene.belongings,
            &free,
            frame,
        );
        let length = moment.remaining;
        if let Some(spot) = moment.spot() {
            doings.taken.push((creature.id, spot));
        }
        if moment.action != ActionKind::Sleep {
            doings.moments += 1;
        }
        self.home_moments.insert(creature.id, moment);
        // The moment itself holds its turn; this is the rest it has once the moment is over.
        self.home_moment_timers.insert(
            creature.id,
            self.home_moment_rng
                .random_range(VILLAGE_LIFE.next_turn_secs),
        );
        if let Some(id) = answered
            && let Some(point) = scene.resting.get(&id).copied()
        {
            doings.answering.push((id, point, length));
        }
    }

    /// What the residents' turns set up for one another: the roofs climbed today are counted,
    /// what a plan asked of the others is carried out, and a neighbour waves back. A courtesy
    /// moment never counts against the one-at-a-time rule and is never chosen over: it only ever
    /// answers something already happening.
    fn finish_homebound_tick(
        &mut self,
        now: OffsetDateTime,
        doings: HomeDoings,
        scene: &HomeScene,
    ) {
        let HomeDoings {
            asides,
            answering,
            up_on_roofs,
            invites,
            ..
        } = doings;
        if let Some(commons) = scene.commons {
            self.apply_invites(
                invites,
                scene.frame,
                commons.standing_span(),
                &scene.paths,
                commons_half_width(scene.commons),
            );
        }
        if !up_on_roofs.is_empty() {
            let day = local_day(now);
            for creature in up_on_roofs {
                self.save.day_book.count_roof(day, creature);
            }
        }

        self.apply_asides(asides);

        for (creature_id, rest, seconds) in answering {
            if self.home_moments.contains_key(&creature_id) {
                continue;
            }
            // Waved back from wherever it is standing, however far back that is.
            let depth = self
                .save
                .creatures
                .iter()
                .find(|creature| creature.id == creature_id)
                .map_or(0.0, |creature| creature.state.depth);
            self.home_moments.insert(
                creature_id,
                HomeMoment {
                    action: ActionKind::Greet,
                    phase: MomentPhase::Hold,
                    remaining: seconds,
                    rest,
                    depth,
                    errand: None,
                    courtesy: true,
                    seat: None,
                    held: 0.0,
                    visit: None,
                    offered: false,
                },
            );
        }
    }

    /// Whether this companion is waiting out a home visit at its own door: standing still there,
    /// or in the middle of one of the small quiet things residents do while the home is out.
    pub fn resting_at_home(&self, creature_id: CreatureId) -> bool {
        self.save.home.is_active()
            && (self.home_moments.contains_key(&creature_id)
                || self.save.creatures.iter().any(|creature| {
                    creature.id == creature_id && creature.state.action == ActionKind::Homebound
                }))
    }

    /// Where this resident is headed, or staying, while the home is out.
    #[cfg(test)]
    pub(super) fn home_stop(&self, creature_id: CreatureId) -> Option<Point> {
        self.home_roam.get(&creature_id).map(|step| step.target)
    }

    /// Sends a resident out on a stroll to `target`, as if it had chosen it.
    #[cfg(test)]
    pub(super) fn send_strolling(&mut self, creature_id: CreatureId, target: Point) {
        self.home_roam.insert(
            creature_id,
            RoamStep {
                target,
                depth: 0.0,
                dwell: STROLL_PAUSE.start,
                leg: RoamLeg::Out,
            },
        );
    }

    /// Keeps a resident at `place` for `seconds`, with nothing of its own coming due meanwhile.
    #[cfg(test)]
    pub(super) fn keep_resting(&mut self, creature_id: CreatureId, place: Point, seconds: f32) {
        self.home_roam.insert(
            creature_id,
            RoamStep {
                target: place,
                depth: 0.0,
                dwell: seconds,
                leg: RoamLeg::Resting,
            },
        );
        self.home_moment_timers.insert(creature_id, seconds);
    }

    /// Whether this companion has come home while the home is out: at its own place or its door,
    /// strolling the commons, or about something of the village's — anywhere but still on its
    /// way there.
    pub(crate) fn come_home(&self, creature_id: CreatureId) -> bool {
        let arrived = self.home_roam.get(&creature_id).is_some_and(|step| {
            step.leg != RoamLeg::Arriving
                || self.save.creatures.iter().any(|creature| {
                    creature.id == creature_id && creature.state.position == step.target
                })
        });
        self.save.home.is_active()
            && (self.resting_at_home(creature_id)
                || self.village_life.contains_key(&creature_id)
                || arrived)
    }

    /// Where every member of the colony waits out a visit, and where its own house stands — how
    /// wide it is, and which of the village's houses it is — in the stable colony order the
    /// village is laid out in.
    pub(super) fn village_places(
        &self,
        desktop: &DesktopSnapshot,
    ) -> (BTreeMap<CreatureId, Point>, BTreeMap<CreatureId, HouseAt>) {
        let cottages = colony_cottage_list(&self.save.creatures);
        let cottages = cottages.as_slice();
        let scale_factor = desktop
            .monitors
            .iter()
            .find(|monitor| Some(monitor.display_key) == self.save.home.display)
            .or_else(|| desktop.monitors.first())
            .map_or(1.0, |monitor| monitor.scale_factor.max(1.0));
        let mut order: Vec<_> = self
            .save
            .creatures
            .iter()
            .map(|creature| (creature.colony_order, creature.id))
            .collect();
        order.sort_unstable();
        let mut resting = BTreeMap::new();
        let mut houses = BTreeMap::new();
        let residents = order.len().max(1);
        // Each house's own lot as the village is laid out here, snug or comfortable.
        let widths = home_lot_widths(
            &self.save.home,
            cottages,
            &desktop.monitors,
            &self.save.settings.habitat,
            self.save.settings.display_scale,
        );
        for (slot, (_, creature_id)) in order.into_iter().enumerate() {
            if let Some((_, point)) = home_resting_position(
                &self.save.home,
                slot,
                residents,
                cottages,
                &desktop.monitors,
                &self.save.settings.habitat,
                self.save.settings.display_scale,
            ) {
                resting.insert(creature_id, point);
            }
            // A mini has no house of its own: the one it comes home to is its big version's.
            let house = self
                .save
                .creatures
                .iter()
                .find(|creature| creature.id == creature_id)
                .map(|creature| {
                    house_slot_for(
                        creature,
                        &self.save.creatures,
                        &self.save.home.cottage_order,
                    )
                })
                .unwrap_or(slot);
            if let Some((_, point)) = home_dwelling_position(
                &self.save.home,
                house,
                cottages,
                &desktop.monitors,
                &self.save.settings.habitat,
                self.save.settings.display_scale,
            ) {
                let width = widths
                    .get(house)
                    .copied()
                    .flatten()
                    .unwrap_or(if house == 0 {
                        DwellingKind::Main.width()
                    } else {
                        DwellingKind::Cottage.width()
                    });
                let unit = f32::from(self.save.settings.display_scale) / scale_factor;
                houses.insert(creature_id, (point, width / 2.0 * unit, house));
            }
        }
        (resting, houses)
    }

    /// The belongings that are actually on the strip right now, for a two-step errand.
    fn village_belongings(&self, desktop: &DesktopSnapshot) -> Vec<Point> {
        let cottages = colony_cottage_list(&self.save.creatures);
        let places = home_object_positions(
            &self.save.home,
            cottages.as_slice(),
            &desktop.monitors,
            &self.save.settings.habitat,
            self.save.settings.display_scale,
        );
        places
            .into_iter()
            .take(self.save.objects.objects.len().min(MAX_COLONY_OBJECTS))
            .flatten()
            .map(|(_, point)| point)
            .collect()
    }

    /// Let one resident do a short thing where it rests — nibble, play, doze — and then settle
    /// again. Refused unless the home is out and the creature has already arrived at its spot.
    // The seam the offers work calls from `world/offers.rs`; nothing on this branch does yet.
    pub(super) fn begin_home_moment(
        &mut self,
        creature_id: CreatureId,
        action: ActionKind,
        seconds: f32,
    ) -> bool {
        if !self.save.home.is_active()
            || self
                .interaction
                .as_ref()
                .is_some_and(|interaction| interaction.creature_id == creature_id)
        {
            return false;
        }
        let resting = self.home_moments.get(&creature_id).copied();
        let Some(creature) = self
            .save
            .creatures
            .iter()
            .find(|creature| creature.id == creature_id)
        else {
            return false;
        };
        // Home and on its own feet. A companion strolling the commons stops where it is and takes
        // what is held out, rather than having to be caught standing still: the walk between two
        // places is most of an afternoon now, and an offer refused because somebody was mid-stroll
        // would read as the offer being broken.
        if creature.state.arrival_delay_secs > 0.0
            || self.window_journeys.contains_key(&creature_id)
            || !matches!(
                creature.state.action,
                ActionKind::Homebound | ActionKind::Traverse | ActionKind::Idle
            ) && resting.is_none()
                && !self.village_life.contains_key(&creature_id)
        {
            return false;
        }
        // An offer outranks an idle fidget, and the scheduler leaves a requested moment alone.
        // Whatever it was about in the village — the garden, a chore, indoors, up on the roof —
        // it leaves off, back on the ground outside, to take what is held out.
        let landing = self.end_village_activity(creature_id);
        let Some(creature) = self
            .save
            .creatures
            .iter()
            .find(|creature| creature.id == creature_id)
        else {
            return false;
        };
        // Down off a roof first, if it was up on one, and what is held out is taken there.
        let rest = resting.map_or(landing.unwrap_or(creature.state.position), |moment| {
            moment.rest
        });
        let depth = resting.map_or(creature.state.depth, |moment| moment.depth);
        // Taking what is held out means stepping out of a shared moment, which carries on without
        // it for as long as there are still two.
        if let Some(plan) = &mut self.village_moment {
            plan.places.retain(|place| place.creature_id != creature_id);
        }
        self.home_moments.insert(
            creature_id,
            HomeMoment {
                action,
                phase: MomentPhase::Hold,
                remaining: seconds.max(0.0),
                rest,
                depth,
                errand: None,
                courtesy: true,
                seat: None,
                held: 0.0,
                visit: None,
                offered: true,
            },
        );
        let wait = seconds.max(0.0)
            + self
                .home_moment_rng
                .random_range(VILLAGE_LIFE.next_turn_secs);
        self.home_moment_timers.insert(creature_id, wait);
        true
    }

    /// The clip a resident is having at home because the person at the desk held it out, if it
    /// is in the middle of one.
    pub(super) fn offered_home_moment(&self, creature_id: CreatureId) -> Option<ActionKind> {
        self.home_moments
            .get(&creature_id)
            .filter(|moment| moment.offered)
            .map(|moment| moment.action)
    }

    /// Ends every quiet moment and settles whoever was in one back into the calm resting pose.
    /// A visit that is over, a paused or hidden colony, and a companion picked up all use this.
    pub(super) fn cancel_home_moments(&mut self) {
        if self.home_moments.is_empty() {
            return;
        }
        let ended: Vec<CreatureId> = self.home_moments.keys().copied().collect();
        self.home_moments.clear();
        for creature in &mut self.save.creatures {
            if !ended.contains(&creature.id) {
                continue;
            }
            creature.state.action = ActionKind::Homebound;
            creature.state.action_elapsed = 0.0;
            creature.state.action_duration = HOME_DURATION.whole_seconds() as f32;
            creature.state.velocity = Point::default();
        }
    }

    pub(super) fn dismiss_home(&mut self, now: OffsetDateTime, interrupted: bool) {
        if interrupted {
            self.save.companion.quiet_until = None;
        }
        if !self.save.home.is_active() {
            return;
        }
        self.save.home.active_since_utc = None;
        self.save.home.last_disappeared_utc = Some(now);
        self.end_village_moment(false);
        self.cancel_home_moments();
        self.end_village_life();
        self.home_moment_timers.clear();
        // Every visit starts with the walk home: nobody picks up a stroll where the last one left
        // off.
        self.home_roam.clear();
        self.visitor_home_disappeared(now);
        for creature in &mut self.save.creatures {
            if matches!(
                creature.state.action,
                ActionKind::Homebound | ActionKind::Traverse
            ) {
                creature.state.action = ActionKind::Idle;
                creature.state.action_elapsed = 0.0;
                creature.state.action_duration = 2.5;
                creature.state.velocity = Point::default();
            }
            if creature.state.arrival_delay_secs <= 0.0 {
                self.pending_home_greetings.insert(creature.id);
            }
        }
        Self::emit(
            &mut self.events,
            WorldEvent::HomeDisappeared { interrupted },
        );
    }
}
