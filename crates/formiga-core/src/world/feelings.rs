//! What companions feel about one another on their own account, and how it shows.
//!
//! A pair's shared scores are kept by `experience.rs`; this is everything around them that makes
//! a feeling something a person at the desk can see. Who each companion has on its mind for the
//! next minute or two, so that it is not always its closest friend. A cross one answering a hello
//! with a huff and its back turned, and a wary one starting when the companion it is shy of comes
//! close, then taking itself off — behind a friend, where it has one. Two with something between
//! them making it up. And time: a cross mood passes in an afternoon, wariness takes longer, and a
//! closeness nothing keeps up settles back to what the two are to each other without trying.
//!
//! Everything here uses beats and bubbles the colony already had. None of it is saved beyond the
//! scores themselves, and every choice comes from a seeded stream of its own, so none of it
//! shifts any other choice the colony makes.

use super::*;
use crate::Chemistry;

/// How long a companion keeps one other in mind before it thinks of somebody else.
const FOCUS_SECS: std::ops::Range<f32> = 60.0..150.0;
/// How near another companion has to come, in creature widths, to be minded.
const NEAR_FRAMES: f32 = 2.2;
/// How far a companion takes itself off from one it would rather not be near, in creature widths.
const BERTH_FRAMES: f32 = 4.5;
/// How long a pair is left alone after one of them has tried to make it up.
const MEND_WAIT_SECS: std::ops::Range<f32> = 240.0..600.0;
/// How far apart two can be for one to think of going over to make it up.
const MEND_REACH: f32 = 420.0;
/// A pair with this much between them has something to make up.
pub(super) const MENDABLE_TENSION: u8 = 80;
/// A pair with this much between them may squabble over nothing.
pub(super) const SQUABBLE_TENSION: u8 = 40;

/// What a feeling fades by in a minute out and about, left to itself: a cross mood that shows
/// is gone in a couple of days of the app running, the distance a pair keeps in three or four,
/// and wariness takes longest. Making up is the quick way.
const IRRITATION_FADE: f32 = 0.08;
const WARINESS_FADE: f32 = 0.04;
const AVOIDANCE_FADE: f32 = 0.06;
/// What a closeness nothing keeps up settles by in a minute, down to where the pair's chemistry
/// rests it: a point of affinity in an hour and a half, a point of playfulness in three quarters
/// of an hour. Only for a pair that has shared nothing warm for `KEPT_UP_MINUTES`: two who still
/// seek each other out lose nothing.
const AFFINITY_SETTLE: f32 = 1.0 / 90.0;
const PLAYFULNESS_SETTLE: f32 = 1.0 / 45.0;
const KEPT_UP_MINUTES: u8 = 30;

/// The colony's feelings under way: who has whom in mind, who is standing near whom, which
/// hellos have had their answer, and which pairs have lately tried to make it up.
#[derive(Clone, Debug)]
pub(super) struct Feelings {
    rng: ChaCha12Rng,
    focus: BTreeMap<CreatureId, (CreatureId, f32)>,
    /// `(who minds, whom)` for every two standing near each other, so that a start is at
    /// somebody arriving and not at somebody who has been there all along.
    near: BTreeSet<(CreatureId, CreatureId)>,
    answered: BTreeSet<CreatureId>,
    /// Who is about to take itself off, and from whom.
    retreating: BTreeMap<CreatureId, CreatureId>,
    mend_wait: BTreeMap<(CreatureId, CreatureId), f32>,
    /// Minutes each pair's closeness is still kept up for by the last warm thing they shared.
    kept_up: BTreeMap<(CreatureId, CreatureId), u8>,
}

impl Feelings {
    pub(super) fn new(streams: &SeedStream) -> Self {
        Self {
            rng: streams.rng("chemistry", 0),
            focus: BTreeMap::new(),
            near: BTreeSet::new(),
            answered: BTreeSet::new(),
            retreating: BTreeMap::new(),
            mend_wait: BTreeMap::new(),
            kept_up: BTreeMap::new(),
        }
    }

    /// Notes that a pair has just shared something warm: their closeness is kept up a while.
    pub(super) fn keep_up(&mut self, a: CreatureId, b: CreatureId) {
        if let Some(pair) = canonical_creature_pair(a, b) {
            self.kept_up.insert(pair, KEPT_UP_MINUTES);
        }
    }

    /// Who `creature` has in mind just now.
    pub(super) fn focus_of(&self, creature: CreatureId) -> Option<CreatureId> {
        self.focus.get(&creature).map(|(target, _)| *target)
    }

    /// Whether `creature` has just flinched from somebody and is about to take itself off.
    pub(super) fn take_retreat(&mut self, creature: CreatureId) -> Option<CreatureId> {
        self.retreating.remove(&creature)
    }

    /// Whether this pair has lately had one of them try to make it up.
    pub(super) fn mending(&self, a: CreatureId, b: CreatureId) -> bool {
        canonical_creature_pair(a, b).is_some_and(|pair| self.mend_wait.contains_key(&pair))
    }

    /// Notes that one of this pair has set out to make it up, and leaves them be for a while.
    pub(super) fn begin_mending(&mut self, a: CreatureId, b: CreatureId) {
        if let Some(pair) = canonical_creature_pair(a, b) {
            let wait = self.rng.random_range(MEND_WAIT_SECS);
            self.mend_wait.insert(pair, wait);
        }
    }

    /// Counts down how long each pair is left alone after a try at making up. The village runs
    /// this on its own tick, since two at home make it up with a warm welcome and wait the same
    /// while between tries; nothing else of the desktop's reactions runs there.
    pub(super) fn wait_to_mend(&mut self, dt: f32) {
        for wait in self.mend_wait.values_mut() {
            *wait -= dt;
        }
        self.mend_wait.retain(|_, wait| *wait > 0.0);
    }

    /// A fractional change as a whole one: the whole part, and one more as often as the rest says.
    pub(super) fn roll(&mut self, amount: f32) -> i16 {
        roll(&mut self.rng, amount)
    }

    /// Whether something that happens `chance` of the time happens this time.
    pub(super) fn chance(&mut self, chance: f32) -> bool {
        self.rng.random_bool(f64::from(chance.clamp(0.0, 1.0)))
    }

    pub(super) fn forget(&mut self, creature: CreatureId) {
        self.focus
            .retain(|id, (target, _)| *id != creature && *target != creature);
        self.near.retain(|(a, b)| *a != creature && *b != creature);
        self.answered.remove(&creature);
        self.retreating
            .retain(|id, from| *id != creature && *from != creature);
        self.mend_wait
            .retain(|(a, b), _| *a != creature && *b != creature);
        self.kept_up
            .retain(|(a, b), _| *a != creature && *b != creature);
    }

    /// Lets every pair try again to make it up without waiting.
    #[cfg(test)]
    pub(super) fn patience_over(&mut self) {
        self.mend_wait.clear();
    }

    /// Lets everyone think again about who they have in mind.
    #[cfg(test)]
    pub(super) fn think_again(&mut self) {
        self.focus.clear();
    }

    /// Forgets who was standing near whom, so the next tick sees everyone close as arriving.
    #[cfg(test)]
    pub(super) fn look_up(&mut self) {
        self.near.clear();
    }
}

fn roll(rng: &mut ChaCha12Rng, amount: f32) -> i16 {
    let amount = amount.max(0.0);
    let whole = amount.floor();
    let rest = amount - whole;
    whole as i16 + i16::from(rest > 0.0 && rng.random::<f32>() < rest)
}

/// How much `creature` would rather not be near the other of `relationship` on its own account:
/// its wariness or its crossness, whichever is the stronger, and which of the two it is.
fn own_feeling(relationship: &CreatureRelationship, creature: CreatureId) -> (u8, bool) {
    let (wary, cross) = (
        relationship.wariness_of(creature),
        relationship.irritation_of(creature),
    );
    (wary.max(cross), wary >= cross)
}

/// Where `creature` takes itself off to when somebody it would rather not be near is standing
/// close: well away on the far side, or tucked in behind its closest friend where that puts the
/// friend between them. `None` when nobody close is anybody it minds.
pub(super) fn wide_berth(
    creature: &Creature,
    creatures: &[Creature],
    relationships: &[CreatureRelationship],
    frame_width: f32,
) -> Option<(CreatureId, u8, Point)> {
    let on_floor_here = |other: &Creature| {
        other.id != creature.id
            && other.state.arrival_delay_secs <= 0.0
            && other.state.surface.monitor_id == creature.state.surface.monitor_id
            && other.state.surface.kind == SurfaceKind::ScreenFloor
    };
    let at = creature.state.position;
    let (strength, wary, from) = relationships
        .iter()
        .filter_map(|relationship| {
            let other = relationship.other(creature.id)?;
            let other = creatures.iter().find(|c| c.id == other)?;
            let (strength, wary) = own_feeling(relationship, creature.id);
            (on_floor_here(other)
                && strength >= FEELING_SHOWS
                && at.distance(other.state.position) <= NEAR_FRAMES * frame_width)
                .then_some((strength, wary, other))
        })
        .max_by_key(|(strength, _, other)| (*strength, std::cmp::Reverse(other.id)))?;
    let from_x = from.state.position.x;
    let away = if at.x > from_x || (at.x == from_x && creature.id > from.id) {
        1.0
    } else {
        -1.0
    };
    let mut x = at.x + away * BERTH_FRAMES * frame_width;
    // A shy one would sooner have a friend between it and whoever it is shy of.
    if wary {
        let friend = relationships
            .iter()
            .filter(|relationship| {
                relationship.affinity >= 96 && relationship.aversion(creature.id) < FEELING_SHOWS
            })
            .filter_map(|relationship| {
                let friend = relationship.other(creature.id)?;
                let friend = creatures
                    .iter()
                    .find(|c| c.id == friend && c.id != from.id && on_floor_here(c))?;
                Some((relationship.closeness_for(creature.id), friend))
            })
            .max_by_key(|(closeness, friend)| (*closeness, std::cmp::Reverse(friend.id)))
            .map(|(_, friend)| friend.state.position.x);
        if let Some(friend_x) = friend {
            let side = if friend_x >= from_x { 1.0 } else { -1.0 };
            let behind = friend_x + side * (spacing::FACE_CLEAR_RATIO * frame_width + BOND_SETTLE);
            // Only where getting there does not mean walking past the one it minds.
            if (behind - from_x) * away > (at.x - from_x).abs() + frame_width
                && (behind - at.x).abs() < 10.0 * frame_width
            {
                x = behind;
            }
        }
    }
    Some((from.id, strength, Point { x, y: at.y }))
}

/// Somebody `creature` has something to make up with, near enough to go over to: the pair with
/// the most between them that it is not itself too cross or too shy to approach.
pub(super) fn someone_to_make_up_with(
    creature: &Creature,
    creatures: &[Creature],
    relationships: &[CreatureRelationship],
    feelings: &Feelings,
) -> Option<(CreatureId, Point)> {
    relationships
        .iter()
        .filter(|relationship| {
            relationship.tension() >= MENDABLE_TENSION
                && relationship.irritation_of(creature.id) < FEELING_STRONG
                && relationship.wariness_of(creature.id) < FEELING_SHOWS
        })
        .filter_map(|relationship| {
            let other = relationship.other(creature.id)?;
            let other = creatures.iter().find(|c| c.id == other)?;
            (other.state.arrival_delay_secs <= 0.0
                && other.state.surface.monitor_id == creature.state.surface.monitor_id
                && other.state.surface.kind == creature.state.surface.kind
                && creature.state.position.distance(other.state.position) <= MEND_REACH
                && !feelings.mending(creature.id, other.id))
            .then_some((relationship.tension(), other))
        })
        .max_by_key(|(tension, other)| (*tension, std::cmp::Reverse(other.id)))
        .map(|(_, other)| (other.id, other.state.position))
}

impl World {
    /// Moves the colony's feelings along for one tick: who has whom in mind, hellos answered in
    /// kind, and a start at somebody unwelcome arriving.
    pub(super) fn advance_feelings(&mut self, dt: f32, desktop: &DesktopSnapshot) {
        self.feelings.wait_to_mend(dt);
        self.keep_in_mind(dt);
        let lively =
            self.save.settings.visible && !self.save.settings.paused && self.colony_plan.is_none();
        if !lively {
            self.feelings.near.clear();
            self.feelings.answered.clear();
            self.feelings.retreating.clear();
            return;
        }
        self.answer_hellos();
        self.start_at_arrivals(desktop);
    }

    /// Gives every companion somebody to have in mind. Its closest friend most of the time, and
    /// now and then one of the others, less often the less it likes them; with only one other
    /// about, that one.
    fn keep_in_mind(&mut self, dt: f32) {
        let creatures = &self.save.creatures;
        let here = |id: CreatureId| {
            creatures
                .iter()
                .any(|c| c.id == id && c.state.arrival_delay_secs <= 0.0)
        };
        self.feelings.focus.retain(|id, (target, left)| {
            *left -= dt;
            *left > 0.0 && here(*id) && here(*target)
        });
        for creature in creatures {
            if creature.state.arrival_delay_secs > 0.0
                || self.feelings.focus.contains_key(&creature.id)
            {
                continue;
            }
            let candidates: Vec<(CreatureId, f32)> = self
                .save
                .relationships
                .iter()
                .filter_map(|relationship| {
                    let other = relationship.other(creature.id)?;
                    let other = creatures
                        .iter()
                        .find(|c| c.id == other && c.state.arrival_delay_secs <= 0.0)?;
                    let same_monitor =
                        creature.state.surface.monitor_id == other.state.surface.monitor_id;
                    let score = relationship.closeness_for(creature.id)
                        + i16::from(relationship.playfulness) / 2
                        + if same_monitor { 32 } else { -128 };
                    Some((other.id, f32::from((score + 160).max(12))))
                })
                .collect();
            let picked = match candidates.as_slice() {
                [] => continue,
                [(only, _)] => (*only, FOCUS_SECS.end),
                several => {
                    let total: f32 = several.iter().map(|(_, weight)| weight).sum();
                    let mut draw = self.feelings.rng.random_range(0.0..total);
                    let mut chosen = several[several.len() - 1].0;
                    for (id, weight) in several {
                        if draw < *weight {
                            chosen = *id;
                            break;
                        }
                        draw -= weight;
                    }
                    (chosen, self.feelings.rng.random_range(FOCUS_SECS))
                }
            };
            self.feelings.focus.insert(creature.id, picked);
        }
    }

    /// Lets whoever is being said hello to, or shown a find, answer as it feels. One cross with
    /// the caller huffs and turns its back, and the hello counts as a snub. One shy of the
    /// caller hides behind its paws, and the hello still counts for something. And one somebody
    /// has come to make it up with either lets them or does not.
    fn answer_hellos(&mut self) {
        let calling = |plan: &BondPlan| {
            !plan.approaching
                && matches!(
                    plan.final_action,
                    ActionKind::Greet | ActionKind::PresentDiscovery
                )
        };
        let bond_plans = &self.bond_plans;
        self.feelings
            .answered
            .retain(|id| bond_plans.get(id).is_some_and(calling));
        let callers: Vec<(CreatureId, BondPlan)> = self
            .bond_plans
            .iter()
            .filter(|(id, plan)| calling(plan) && !self.feelings.answered.contains(id))
            .filter(|(id, plan)| {
                self.save
                    .creatures
                    .iter()
                    .any(|c| c.id == **id && c.state.action == plan.final_action)
            })
            .map(|(id, plan)| (*id, *plan))
            .collect();
        for (caller, plan) in callers {
            self.feelings.answered.insert(caller);
            let Some(relationship) =
                relationship_between(&self.save.relationships, caller, plan.target).copied()
            else {
                continue;
            };
            let (Some(caller_at), Some(host)) = (
                self.save
                    .creatures
                    .iter()
                    .find(|c| c.id == caller)
                    .map(|c| c.state.position),
                self.save.creatures.iter().find(|c| c.id == plan.target),
            ) else {
                continue;
            };
            let host_at = host.state.position;
            let ready = self.antic_ready(host);
            // Its back to the caller: a point the same distance off on the other side.
            let away = Point {
                x: host_at.x * 2.0 - caller_at.x,
                y: host_at.y,
            };
            let cross = relationship.irritation_of(plan.target);
            let wary = relationship.wariness_of(plan.target);
            if plan.experience == RelationshipExperience::MadeUp {
                let lets = (0.9 - f32::from(cross) / 400.0).clamp(0.3, 0.9);
                if self.feelings.chance(lets) {
                    // A last huff where it is free to give one, and then it cannot keep it up.
                    if ready {
                        self.play_antic(
                            plan.target,
                            BeatKind::Forgive,
                            2.6,
                            Some(caller_at),
                            Some(BubbleIcon::Heart),
                        );
                    } else {
                        self.show_bubble(plan.target, BubbleIcon::Heart);
                    }
                    self.antics.bubble_later(caller, BubbleIcon::Heart, 1.2);
                } else {
                    // Not yet. Having been sought out still counts for a little.
                    if let Some(plan) = self.bond_plans.get_mut(&caller) {
                        plan.experience = RelationshipExperience::Followed;
                    }
                    if ready {
                        self.play_antic(
                            plan.target,
                            BeatKind::Huff,
                            2.4,
                            Some(away),
                            Some(BubbleIcon::Grumble),
                        );
                    }
                }
                continue;
            }
            if !ready {
                continue;
            }
            if cross >= FEELING_SHOWS
                && self
                    .feelings
                    .chance(0.4 + f32::from(cross - FEELING_SHOWS) / 255.0)
            {
                self.play_antic(
                    plan.target,
                    BeatKind::Huff,
                    2.4,
                    Some(away),
                    Some(BubbleIcon::Grumble),
                );
                if let Some(plan) = self.bond_plans.get_mut(&caller) {
                    plan.experience = RelationshipExperience::Snubbed;
                }
            } else if wary >= FEELING_SHOWS && self.feelings.chance(0.6) {
                self.play_antic(plan.target, BeatKind::Peek, 2.0, Some(caller_at), None);
            }
        }
    }

    /// A companion starts when one it is wary of comes close, and then takes itself off; and one
    /// timid by nature starts when anybody comes tearing past, which is where wariness begins.
    fn start_at_arrivals(&mut self, desktop: &DesktopSnapshot) {
        let mut near = BTreeSet::new();
        let mut starts: Vec<(CreatureId, CreatureId, Point, Option<u8>)> = Vec::new();
        for creature in &self.save.creatures {
            if creature.state.arrival_delay_secs > 0.0 {
                continue;
            }
            let reach = NEAR_FRAMES
                * spacing::creature_frame_width(
                    creature,
                    self.save.settings.display_scale,
                    desktop,
                );
            for other in &self.save.creatures {
                if other.id == creature.id
                    || other.state.arrival_delay_secs > 0.0
                    || other.state.surface.monitor_id != creature.state.surface.monitor_id
                    || creature.state.position.distance(other.state.position) > reach
                {
                    continue;
                }
                near.insert((creature.id, other.id));
                if self.feelings.near.contains(&(creature.id, other.id))
                    || starts.iter().any(|(id, ..)| *id == creature.id)
                {
                    continue;
                }
                // Only somebody who came over: two set down side by side did not arrive.
                let coming = matches!(
                    other.state.action,
                    ActionKind::Traverse | ActionKind::Sprint | ActionKind::Follow
                );
                if !coming {
                    continue;
                }
                let Some(relationship) =
                    relationship_between(&self.save.relationships, creature.id, other.id)
                else {
                    continue;
                };
                let wary = relationship.wariness_of(creature.id);
                if wary >= FEELING_SHOWS {
                    starts.push((creature.id, other.id, other.state.position, Some(wary)));
                } else if other.state.action == ActionKind::Sprint {
                    let side = relationship.side(creature.id).unwrap_or(0);
                    if Chemistry::between(creature, other).timidity[side] >= 0.3 {
                        starts.push((creature.id, other.id, other.state.position, None));
                    }
                }
            }
        }
        self.feelings.near = near;
        for (id, from, at, wary) in starts {
            let ready = self
                .save
                .creatures
                .iter()
                .find(|c| c.id == id)
                .is_some_and(|c| self.antic_ready(c));
            if !ready || !self.feelings.chance(0.6) {
                continue;
            }
            match wary {
                Some(wary) => {
                    let (kind, length) = if wary >= FEELING_STRONG {
                        (BeatKind::Peek, 1.8)
                    } else {
                        (BeatKind::Startle, 1.0)
                    };
                    self.play_antic(id, kind, length, Some(at), Some(BubbleIcon::Surprise));
                    // Each start is a little more to be wary of.
                    if let Some(relationship) =
                        relationship_mut_or_insert(&mut self.save.relationships, id, from)
                        && let Some(side) = relationship.side(id)
                    {
                        relationship.adjust_wariness(side, 1);
                    }
                    // Whatever it was doing is over; once the start is, it is off.
                    self.feelings.retreating.insert(id, from);
                    if let Some(creature) = creature_mut(&mut self.save.creatures, id)
                        && matches!(
                            creature.state.action,
                            ActionKind::Idle | ActionKind::Traverse
                        )
                    {
                        creature.state.action_elapsed = creature.state.action_duration;
                    }
                }
                None => {
                    self.play_antic(
                        id,
                        BeatKind::Startle,
                        1.0,
                        Some(at),
                        Some(BubbleIcon::Surprise),
                    );
                    Self::emit(
                        &mut self.events,
                        WorldEvent::BondInteraction {
                            a: from,
                            b: id,
                            experience: RelationshipExperience::Spooked,
                        },
                    );
                }
            }
        }
    }

    /// A minute's fading for every pair: cross moods and wariness ease, the distance a pair
    /// keeps closes, and a closeness nothing keeps up settles toward where the two rest.
    pub(super) fn fade_feelings(&mut self) {
        let creatures = &self.save.creatures;
        let feelings = &mut self.feelings;
        for minutes in feelings.kept_up.values_mut() {
            *minutes = minutes.saturating_sub(1);
        }
        feelings.kept_up.retain(|_, minutes| *minutes > 0);
        for relationship in &mut self.save.relationships {
            for side in 0..2 {
                if relationship.irritation[side] > 0 {
                    let by = roll(&mut feelings.rng, IRRITATION_FADE);
                    relationship.adjust_irritation(side, -by);
                }
                if relationship.wariness[side] > 0 {
                    let by = roll(&mut feelings.rng, WARINESS_FADE);
                    relationship.adjust_wariness(side, -by);
                }
            }
            if relationship.avoidance > 0 {
                let by = roll(&mut feelings.rng, AVOIDANCE_FADE);
                relationship.avoidance = relationship.avoidance.saturating_sub(by as u8);
            }
            let (Some(a), Some(b)) = (
                creatures.iter().find(|c| c.id == relationship.a),
                creatures.iter().find(|c| c.id == relationship.b),
            ) else {
                continue;
            };
            if feelings
                .kept_up
                .contains_key(&(relationship.a, relationship.b))
            {
                continue;
            }
            let chemistry = Chemistry::between(a, b);
            if relationship.affinity > chemistry.rest_affinity() {
                let by = roll(&mut feelings.rng, AFFINITY_SETTLE);
                relationship.affinity = relationship.affinity.saturating_sub(by as u8);
            }
            if relationship.playfulness > chemistry.rest_playfulness() {
                let by = roll(&mut feelings.rng, PLAYFULNESS_SETTLE);
                relationship.playfulness = relationship.playfulness.saturating_sub(by as u8);
            }
        }
    }

    /// The chemistry between two of the colony, or none in particular where either is not one
    /// of it.
    pub(super) fn chemistry_between(&self, a: CreatureId, b: CreatureId) -> Chemistry {
        let find = |id| self.save.creatures.iter().find(|c| c.id == id);
        match (find(a), find(b)) {
            (Some(a), Some(b)) => Chemistry::between(a, b),
            _ => Chemistry::PLAIN,
        }
    }
}
