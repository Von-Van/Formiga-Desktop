//! The bond between each pair of companions and the tally of what they have done together.

use super::{CreatureId, MAX_COLONY_CREATURES};
use serde::{Deserialize, Serialize};
use time::OffsetDateTime;

pub const MAX_RELATIONSHIPS: usize = MAX_COLONY_CREATURES * (MAX_COLONY_CREATURES - 1) / 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatureRelationship {
    pub a: CreatureId,
    pub b: CreatureId,
    pub affinity: u8,
    pub familiarity: u8,
    pub playfulness: u8,
    pub avoidance: u8,
    /// How wary each is of the other, as `[a of b, b of a]`. One-sided: a timid companion can
    /// shy from a boisterous one that has no idea.
    #[serde(default)]
    pub wariness: [u8; 2],
    /// How cross each is with the other, the same way round.
    #[serde(default)]
    pub irritation: [u8; 2],
}

/// A one-sided feeling at or above this shows: a cross companion huffs at a hello, a wary one
/// flinches and keeps its distance, and the notebook says so.
pub const FEELING_SHOWS: u8 = 64;
/// A one-sided feeling at or above this is a strong one: the companion would rather not be near
/// the other at all.
pub const FEELING_STRONG: u8 = 128;

/// What one pair has actually been seen doing together, kept beside the pair's bond scores rather
/// than inside them: the scores are read by every companion's every decision, and copied with them,
/// and the tally is read only by the notebook. Never filled in for time before it was kept: a
/// colony from an earlier release starts every pair at nothing, however close they already are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairTally {
    pub a: CreatureId,
    pub b: CreatureId,
    #[serde(default)]
    pub tally: RelationshipTally,
}

/// The tally of what two companions have done together, if anything has been counted.
pub fn tally_between(tallies: &[PairTally], a: CreatureId, b: CreatureId) -> Option<&PairTally> {
    let (a, b) = canonical_creature_pair(a, b)?;
    tallies.iter().find(|tally| tally.a == a && tally.b == b)
}

/// The tally for two companions, started at nothing if this is the first thing counted, with
/// the pair in its canonical order. `None` for a companion and itself, or once every pair a full
/// colony can have is already counted.
pub fn tally_mut_or_insert(
    tallies: &mut Vec<PairTally>,
    a: CreatureId,
    b: CreatureId,
) -> Option<&mut PairTally> {
    let (a, b) = canonical_creature_pair(a, b)?;
    // Kept in the pairs' own order, which is the order a colony read back from disk has them in.
    match tallies.binary_search_by_key(&(a, b), |t| (t.a, t.b)) {
        Ok(index) => tallies.get_mut(index),
        Err(_) if tallies.len() >= MAX_RELATIONSHIPS => None,
        Err(index) => {
            tallies.insert(
                index,
                PairTally {
                    a,
                    b,
                    tally: RelationshipTally::default(),
                },
            );
            tallies.get_mut(index)
        }
    }
}

/// The kinds of moment a pair's tally counts, and the one its memory names.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SharedMomentKind {
    /// Five calm minutes spent near one another.
    Calm,
    Greeting,
    /// A nap side by side.
    Rest,
    Play,
    /// A found treasure brought over to the other.
    Gift,
    Squabble,
    /// One of them put the other out: a fright, a prank that was not funny, a snub.
    Upset,
}

/// The last warm thing a pair shared, and when: the moment a relationship memory names. Only ever
/// written from a moment that happened, so a memory can never say something the colony did not do.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PairMemory {
    #[serde(with = "time::serde::rfc3339")]
    pub at: OffsetDateTime,
    pub kind: SharedMomentKind,
}

/// Counts of what one pair has done together, each held at its ceiling rather than wrapping. The
/// numbers an observation quotes as its evidence, so they only ever go up by a moment that
/// happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct RelationshipTally {
    pub calm_spells: u16,
    pub greetings: u16,
    pub shared_rests: u16,
    pub plays: u16,
    pub gifts: u16,
    pub squabbles: u16,
    /// How often each was put out by the other — startled, pranked, snubbed, or left huffing while
    /// the other got the fuss — as `[a by b, b by a]`.
    pub upsets: [u16; 2],
    /// How often each went looking for the other on its own — followed it, went to greet it
    /// coming home, or brought it a find — as `[a sought b, b sought a]`. A greeting a ritual
    /// asked of everyone is not counted here, since nobody chose it.
    pub sought: [u16; 2],
    #[serde(skip_serializing_if = "Option::is_none")]
    pub memory: Option<PairMemory>,
}

impl RelationshipTally {
    pub fn is_empty(&self) -> bool {
        *self == Self::default()
    }

    /// Every moment counted, of whatever kind.
    pub fn total(&self) -> u32 {
        [
            self.calm_spells,
            self.greetings,
            self.shared_rests,
            self.plays,
            self.gifts,
            self.squabbles,
            self.upsets[0],
            self.upsets[1],
        ]
        .into_iter()
        .map(u32::from)
        .sum()
    }

    /// Count one experience between `a` (who began it, where anyone did) and `b`, at `now`.
    pub fn count(
        &mut self,
        a_began: Option<bool>,
        experience: RelationshipExperience,
        now: OffsetDateTime,
    ) {
        let kind = experience.shared_kind();
        let field = match kind {
            SharedMomentKind::Calm => &mut self.calm_spells,
            SharedMomentKind::Greeting => &mut self.greetings,
            SharedMomentKind::Rest => &mut self.shared_rests,
            SharedMomentKind::Play => &mut self.plays,
            SharedMomentKind::Gift => &mut self.gifts,
            SharedMomentKind::Squabble => &mut self.squabbles,
            // Whoever began it is the one who did it, so the other is the one put out.
            SharedMomentKind::Upset => match a_began {
                Some(a_began) => &mut self.upsets[usize::from(a_began)],
                None => return,
            },
        };
        *field = field.saturating_add(1);
        if experience.sought_out()
            && let Some(a_began) = a_began
        {
            let side = &mut self.sought[usize::from(!a_began)];
            *side = side.saturating_add(1);
        }
        if !matches!(
            kind,
            SharedMomentKind::Calm | SharedMomentKind::Squabble | SharedMomentKind::Upset
        ) {
            self.memory = Some(PairMemory { at: now, kind });
        }
    }
}

impl CreatureRelationship {
    pub fn new(a: CreatureId, b: CreatureId) -> Option<Self> {
        let (a, b) = canonical_creature_pair(a, b)?;
        Some(Self {
            a,
            b,
            ..Self::default()
        })
    }

    pub fn contains(self, creature_id: CreatureId) -> bool {
        self.a == creature_id || self.b == creature_id
    }

    pub fn other(self, creature_id: CreatureId) -> Option<CreatureId> {
        if self.a == creature_id {
            Some(self.b)
        } else if self.b == creature_id {
            Some(self.a)
        } else {
            None
        }
    }

    pub fn closeness(self) -> i16 {
        i16::from(self.affinity) * 2 + i16::from(self.familiarity) - i16::from(self.avoidance) * 2
    }

    /// Which side of the pair `creature_id` is: 0 for `a`, 1 for `b`.
    pub fn side(self, creature_id: CreatureId) -> Option<usize> {
        if self.a == creature_id {
            Some(0)
        } else if self.b == creature_id {
            Some(1)
        } else {
            None
        }
    }

    /// How wary `creature_id` is of the other. Nothing for a stranger to the pair.
    pub fn wariness_of(self, creature_id: CreatureId) -> u8 {
        self.side(creature_id).map_or(0, |side| self.wariness[side])
    }

    /// How cross `creature_id` is with the other.
    pub fn irritation_of(self, creature_id: CreatureId) -> u8 {
        self.side(creature_id)
            .map_or(0, |side| self.irritation[side])
    }

    /// How much `creature_id` would rather keep away from the other just now: the distance the
    /// two keep between them, or its own wariness or crossness, whichever is strongest. What the
    /// other feels does not come into it.
    pub fn aversion(self, creature_id: CreatureId) -> u8 {
        self.avoidance
            .max(self.wariness_of(creature_id))
            .max(self.irritation_of(creature_id))
    }

    /// How near the pair is to a squabble: the distance they keep, or how cross either is.
    pub fn tension(self) -> u8 {
        self.avoidance
            .max(self.irritation[0])
            .max(self.irritation[1])
    }

    /// How close the pair is as `creature_id` feels it: the closeness they share, less its own
    /// wariness and crossness.
    pub fn closeness_for(self, creature_id: CreatureId) -> i16 {
        self.closeness()
            - i16::from(self.wariness_of(creature_id)) * 2
            - i16::from(self.irritation_of(creature_id)) * 2
    }

    /// The same for every pair: what an experience does to the scores two companions share,
    /// before their chemistry has its say (`Chemistry::land`).
    pub fn apply(&mut self, experience: RelationshipExperience) {
        let [affinity, familiarity, playfulness, avoidance] = experience.shared_change();
        adjust_relationship_score(&mut self.affinity, affinity);
        adjust_relationship_score(&mut self.familiarity, familiarity);
        adjust_relationship_score(&mut self.playfulness, playfulness);
        adjust_relationship_score(&mut self.avoidance, avoidance);
    }

    /// Moves one side's wariness by `delta`.
    pub fn adjust_wariness(&mut self, side: usize, delta: i16) {
        adjust_relationship_score(&mut self.wariness[side], delta);
    }

    /// Moves one side's crossness by `delta`.
    pub fn adjust_irritation(&mut self, side: usize, delta: i16) {
        adjust_relationship_score(&mut self.irritation[side], delta);
    }
}

pub(crate) fn adjust_relationship_score(score: &mut u8, delta: i16) {
    *score = (i16::from(*score) + delta).clamp(0, i16::from(u8::MAX)) as u8;
}

pub fn canonical_creature_pair(a: CreatureId, b: CreatureId) -> Option<(CreatureId, CreatureId)> {
    (a != b).then_some(if a < b { (a, b) } else { (b, a) })
}

pub fn relationship_between(
    relationships: &[CreatureRelationship],
    a: CreatureId,
    b: CreatureId,
) -> Option<&CreatureRelationship> {
    let (a, b) = canonical_creature_pair(a, b)?;
    relationships
        .iter()
        .find(|relationship| relationship.a == a && relationship.b == b)
}

pub fn closest_companion(
    relationships: &[CreatureRelationship],
    creature_id: CreatureId,
) -> Option<CreatureId> {
    relationships
        .iter()
        .copied()
        .filter(|relationship| relationship.contains(creature_id))
        .max_by_key(|relationship| {
            (
                relationship.closeness(),
                std::cmp::Reverse(relationship.other(creature_id)),
            )
        })
        .and_then(|relationship| relationship.other(creature_id))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum RelationshipExperience {
    CalmProximity,
    Followed,
    Greeting,
    SharedRest,
    PositivePlay,
    BroughtDiscovery,
    StoleToy,
    HomecomingGreeting,
    WatchedClimb,
    ConcernedAfterToss,
    Squabble,
    /// The first pounced on the second for a joke. Whether it was funny is the second's to say.
    Pranked,
    /// The first got the fuss, and the second was left huffing about it.
    Envied,
    /// The first came tearing past the second and gave it a fright.
    Spooked,
    /// The first turned the second away: a hello answered with a huff, or a game turned down.
    Snubbed,
    /// The first went to the second to make it up, and the second let it.
    MadeUp,
}

impl RelationshipExperience {
    /// What it does to the four scores a pair shares, as `[affinity, familiarity, playfulness,
    /// avoidance]`, for a pair of no particular chemistry.
    pub const fn shared_change(self) -> [i16; 4] {
        match self {
            Self::CalmProximity => [0, 1, 0, -1],
            Self::Followed => [0, 1, 0, -1],
            Self::Greeting => [2, 1, 0, -1],
            Self::SharedRest => [2, 2, 0, -2],
            Self::PositivePlay => [1, 1, 3, -1],
            Self::BroughtDiscovery => [3, 1, 1, -1],
            Self::StoleToy => [0, 1, 3, 0],
            Self::HomecomingGreeting => [3, 2, 0, -2],
            Self::WatchedClimb => [1, 1, 0, -1],
            Self::ConcernedAfterToss => [2, 1, 0, 0],
            Self::Squabble => [-2, 1, 1, 4],
            Self::Pranked => [0, 1, 1, 0],
            Self::Envied => [0, 0, 0, 0],
            Self::Spooked => [0, 1, 0, 0],
            Self::Snubbed => [-1, 0, 0, 0],
            Self::MadeUp => [3, 1, 0, -48],
        }
    }

    /// A warm moment the two had together, of the kind that takes the edge off a cross mood and
    /// lets a wary companion get used to the other.
    pub const fn warm(self) -> bool {
        matches!(
            self,
            Self::Greeting
                | Self::SharedRest
                | Self::PositivePlay
                | Self::BroughtDiscovery
                | Self::HomecomingGreeting
                | Self::ConcernedAfterToss
                | Self::MadeUp
        )
    }

    /// Something the first did that the second may have minded.
    pub const fn one_sided(self) -> bool {
        matches!(
            self,
            Self::StoleToy | Self::Pranked | Self::Envied | Self::Spooked | Self::Snubbed
        )
    }

    /// Which count in a pair's tally this experience adds to.
    pub const fn shared_kind(self) -> SharedMomentKind {
        match self {
            Self::CalmProximity | Self::Followed | Self::WatchedClimb => SharedMomentKind::Calm,
            Self::Greeting | Self::HomecomingGreeting | Self::ConcernedAfterToss | Self::MadeUp => {
                SharedMomentKind::Greeting
            }
            Self::SharedRest => SharedMomentKind::Rest,
            Self::PositivePlay | Self::StoleToy => SharedMomentKind::Play,
            Self::BroughtDiscovery => SharedMomentKind::Gift,
            Self::Squabble => SharedMomentKind::Squabble,
            Self::Pranked | Self::Envied | Self::Spooked | Self::Snubbed => SharedMomentKind::Upset,
        }
    }

    /// Whether the one who began it went looking for the other of its own accord.
    pub const fn sought_out(self) -> bool {
        matches!(
            self,
            Self::Followed | Self::HomecomingGreeting | Self::BroughtDiscovery
        )
    }
}
