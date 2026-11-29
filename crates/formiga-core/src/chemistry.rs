//! How two particular companions take to each other.
//!
//! A bond's scores say what has happened between a pair; chemistry says how readily the same
//! thing happens to this pair rather than another. It is read from the two temperaments and a
//! small quirk of the pair's own, never saved, and the same for a pair every time it is asked:
//! two gentle, like-minded companions warm to each other quickly, a feisty one is quick to take
//! offence, a timid one grows wary of a loud one that means nothing by it, and now and then two
//! simply rub each other the wrong way for no reason either could name.
//!
//! Everything here is one-sided where the feeling is: how readily the first gets cross with the
//! second says nothing about the second.

use crate::{Axes, Creature, CreatureId, CreatureRelationship, RelationshipExperience};
use crate::{Temperament, TemperamentKind};

/// How a pair takes to each other, with the pair in its canonical order: side 0 is the companion
/// with the lower id, as in [`CreatureRelationship`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chemistry {
    /// How readily a warm moment draws the two closer, from 0.5 to 1.4.
    pub ease: f32,
    /// How readily a game makes them more playful together, from 0.5 to 1.5.
    pub liveliness: f32,
    /// How readily each gets cross with the other, from 0 to 1, as `[a with b, b with a]`.
    pub touchiness: [f32; 2],
    /// How readily each grows wary of the other, from 0 to 1, the same way round.
    pub timidity: [f32; 2],
}

/// The affinity from which the notebook calls a pair best friends.
pub const BEST_FRIENDS: u8 = 200;

/// The touchiness from which a companion minds being come over to.
const PESTERED_FROM: f32 = 0.4;

/// How far above its middle an axis sits, from 0 to 1.
fn above(value: f32) -> f32 {
    ((value - 0.5) * 2.0).clamp(0.0, 1.0)
}

fn mix(mut x: u64) -> u64 {
    x ^= x >> 30;
    x = x.wrapping_mul(0xbf58_476d_1ce4_e5b9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94d0_49bb_1331_11eb);
    x ^ (x >> 31)
}

/// A number from -1 to 1 that belongs to this pair and `salt` and never changes.
fn quirk(a: CreatureId, b: CreatureId, salt: u64) -> f32 {
    let hash = mix(mix(a ^ salt.wrapping_mul(0x9e37_79b9_7f4a_7c15)).wrapping_add(b));
    (hash >> 40) as f32 / (1u64 << 24) as f32 * 2.0 - 1.0
}

/// How readily one of `own` temperament gets cross with one of `other`.
fn touchiness(own: &Temperament, other: &Axes, rub: f32) -> f32 {
    let axes = &own.axes;
    let grump = if own.kind == TemperamentKind::Grump {
        0.15
    } else {
        0.0
    };
    (0.08 + above(axes.feistiness) * 0.5 + grump
        // A calm, patient one finds a boisterous, impulsive one wearing.
        + (other.energy - axes.energy).max(0.0) * 0.35
        + (other.impulsiveness - axes.impulsiveness).max(0.0) * 0.2
        - above(axes.affection) * 0.15
        // And one in five simply finds the other grating.
        + (rub - 0.6).max(0.0))
    .clamp(0.0, 1.0)
}

/// How readily one of `own` axes grows wary of one of `other`.
fn timidity(own: &Axes, other: &Axes, awe: f32) -> f32 {
    let meek = (1.0 - own.boldness) * 0.6 + own.suspicion * 0.4;
    let loud = (other.boldness + other.energy + other.feistiness) / 3.0;
    (((meek - 0.42) * 1.8).max(0.0) * (0.35 + loud * 1.1).min(1.2) + (awe - 0.7).max(0.0) * 0.8)
        .clamp(0.0, 1.0)
}

impl Chemistry {
    /// A pair of no particular chemistry: every experience lands as its table says.
    pub const PLAIN: Self = Self {
        ease: 1.0,
        liveliness: 1.0,
        touchiness: [0.25; 2],
        timidity: [0.25; 2],
    };

    /// The chemistry between two companions, whichever way round they are named.
    pub fn between(first: &Creature, second: &Creature) -> Self {
        let (a, b) = if first.id <= second.id {
            (first, second)
        } else {
            (second, first)
        };
        Self::of(a.id, &a.temperament(), b.id, &b.temperament())
    }

    /// The chemistry between two temperaments, `a` being the companion with the lower id.
    pub fn of(a: CreatureId, first: &Temperament, b: CreatureId, second: &Temperament) -> Self {
        let (x, y) = (&first.axes, &second.axes);
        let apart = ((x.social - y.social).abs()
            + (x.playfulness - y.playfulness).abs()
            + (x.energy - y.energy).abs()
            + (x.affection - y.affection).abs())
            / 4.0;
        Self {
            ease: (1.25 - apart + quirk(a, b, 0) * 0.15).clamp(0.5, 1.4),
            liveliness: (0.5 + (x.playfulness + y.playfulness) / 2.0).clamp(0.5, 1.5),
            touchiness: [
                touchiness(first, y, quirk(a, b, 1)),
                touchiness(second, x, quirk(a, b, 2)),
            ],
            timidity: [
                timidity(x, y, quirk(a, b, 3)),
                timidity(y, x, quirk(a, b, 4)),
            ],
        }
    }

    /// How close two of this chemistry grow by spending time together, however much of it they
    /// spend: as close as two can be for a pair with a great deal in common, cozy for most, and
    /// no more than friendly for two with little. Warm moments count for less the nearer a pair
    /// is to it.
    pub fn natural_affinity(&self) -> u8 {
        (255.0 * (0.2 + (self.ease - 0.8) * 2.0).clamp(0.2, 1.0)) as u8
    }

    /// How playful two of this chemistry get together, however often they play.
    pub fn natural_playfulness(&self) -> u8 {
        (255.0 * (self.liveliness - 0.35).clamp(0.15, 1.0)) as u8
    }

    /// Where a pair's affinity settles when nothing keeps it up: half of what they could have.
    pub fn rest_affinity(&self) -> u8 {
        self.natural_affinity() / 2
    }

    /// Where a pair's playfulness settles when they stop playing.
    pub fn rest_playfulness(&self) -> u8 {
        self.natural_playfulness() / 2
    }

    /// How readily a game between the two turns into a squabble, from 0 to 1: it takes two.
    pub fn spark(&self) -> f32 {
        self.touchiness[0].min(self.touchiness[1])
    }

    /// Lets `experience` land on a pair of this chemistry. `actor` is the side that began it, or
    /// did it; the other side is the one it happened to. `roll` turns a fractional change into a
    /// whole one, so a small lean still shows over many moments.
    pub fn land(
        &self,
        relationship: &mut CreatureRelationship,
        experience: RelationshipExperience,
        actor: usize,
        roll: &mut impl FnMut(f32) -> i16,
    ) {
        let [affinity, familiarity, playfulness, avoidance] = experience.shared_change();
        // A gain counts for less the nearer the pair is to what its chemistry makes of it. Two
        // already as close as best friends keep a little of it whatever their chemistry, so a
        // pair that was best friends before chemistry had a say stays so while it keeps it up.
        let room = |score: u8, natural: u8| {
            (1.0 - f32::from(score) / f32::from(natural.max(1))).clamp(0.0, 1.0)
        };
        let affinity = if affinity > 0 {
            let mut room = room(relationship.affinity, self.natural_affinity());
            if relationship.affinity >= BEST_FRIENDS {
                room = room.max(0.1);
            }
            roll(f32::from(affinity) * self.ease * room)
        } else {
            affinity
        };
        let playfulness = if playfulness > 0 {
            let mut room = room(relationship.playfulness, self.natural_playfulness());
            if relationship.affinity >= BEST_FRIENDS {
                room = room.max(0.1);
            }
            roll(f32::from(playfulness) * self.liveliness * room)
        } else {
            playfulness
        };
        crate::model::adjust_relationship_score(&mut relationship.affinity, affinity);
        crate::model::adjust_relationship_score(&mut relationship.familiarity, familiarity);
        crate::model::adjust_relationship_score(&mut relationship.playfulness, playfulness);
        crate::model::adjust_relationship_score(&mut relationship.avoidance, avoidance);

        let felt = 1 - actor.min(1);
        let (cross, wary) = (self.touchiness[felt], self.timidity[felt]);
        use RelationshipExperience as E;
        // Being come over to is company to most and a bother to a really touchy one: a grump
        // has soon had enough of a lively companion's hellos, however well they are meant.
        if matches!(
            experience,
            E::Greeting | E::HomecomingGreeting | E::PositivePlay | E::Followed
        ) {
            relationship.adjust_irritation(felt, roll((cross - PESTERED_FROM).max(0.0) * 3.0));
        }
        match experience {
            // A warm moment takes the edge off a cross mood, a touchy one's more slowly, and
            // lets a wary one get a little more used to the other.
            E::Greeting
            | E::SharedRest
            | E::PositivePlay
            | E::BroughtDiscovery
            | E::HomecomingGreeting
            | E::ConcernedAfterToss => {
                // A kindness done to a wary one — a hello, a find brought over — is what
                // brings it round; a game or a nap nearby only a little.
                let kindness = if matches!(
                    experience,
                    E::Greeting | E::BroughtDiscovery | E::HomecomingGreeting
                ) {
                    0.5
                } else {
                    0.08
                };
                for side in 0..2 {
                    relationship
                        .adjust_irritation(side, -roll(0.15 * (1.0 - self.touchiness[side] * 0.5)));
                    relationship
                        .adjust_wariness(side, -roll(kindness * (1.0 - self.timidity[side] * 0.5)));
                }
            }
            // Made up: whatever either was cross about is mostly let go.
            E::MadeUp => {
                for side in 0..2 {
                    relationship.adjust_irritation(side, -64);
                    relationship.adjust_wariness(side, -32);
                }
            }
            E::CalmProximity | E::Followed | E::WatchedClimb => {
                for side in 0..2 {
                    relationship.adjust_irritation(side, -roll(0.1));
                    relationship.adjust_wariness(side, -roll(0.1));
                }
            }
            // Rough and tumble to most; only a touchy one minds its toy going off.
            E::StoleToy => relationship.adjust_irritation(felt, roll(cross * 3.0)),
            // A pounce is a joke to a steady companion, a fright to a timid one and an
            // impertinence to a touchy one.
            E::Pranked => {
                relationship.adjust_wariness(felt, roll(wary * 7.0));
                relationship.adjust_irritation(felt, roll(cross * 6.0));
            }
            E::Envied => relationship.adjust_irritation(felt, roll(2.0 + cross * 5.0)),
            E::Spooked => relationship.adjust_wariness(felt, roll(1.0 + wary * 6.0)),
            E::Snubbed => relationship.adjust_irritation(felt, roll(1.0 + cross * 3.0)),
            E::Squabble => {
                for side in 0..2 {
                    relationship.adjust_irritation(side, roll(4.0 + self.touchiness[side] * 8.0));
                    relationship.adjust_wariness(side, roll(self.timidity[side] * 6.0));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temperament(kind: TemperamentKind, change: impl FnOnce(&mut Axes)) -> Temperament {
        let mut axes = Axes::MIDDLING;
        change(&mut axes);
        Temperament {
            kind,
            axes,
            tension: None,
        }
    }

    /// Rounds to the nearest whole number, so a test reads the lean without a stream of chance.
    fn nearest(value: f32) -> i16 {
        value.round() as i16
    }

    #[test]
    fn chemistry_is_the_same_whichever_way_round_a_pair_is_asked_and_stays_in_range() {
        let kinds = TemperamentKind::ALL;
        for (index, kind) in kinds.iter().enumerate() {
            let first = temperament(*kind, |axes| {
                axes.feistiness = index as f32 / 9.0;
                axes.boldness = 1.0 - index as f32 / 9.0;
            });
            let second = temperament(kinds[(index + 3) % kinds.len()], |axes| {
                axes.energy = index as f32 / 9.0;
                axes.suspicion = 1.0 - index as f32 / 9.0;
            });
            let chemistry = Chemistry::of(10 + index as u64, &first, 900, &second);
            assert_eq!(
                chemistry,
                Chemistry::of(10 + index as u64, &first, 900, &second)
            );
            assert!((0.5..=1.4).contains(&chemistry.ease));
            assert!((0.5..=1.5).contains(&chemistry.liveliness));
            for side in 0..2 {
                assert!((0.0..=1.0).contains(&chemistry.touchiness[side]));
                assert!((0.0..=1.0).contains(&chemistry.timidity[side]));
            }
        }
    }

    #[test]
    fn a_feisty_one_is_touchier_and_a_meek_one_is_wary_of_a_loud_one_only() {
        let calm = temperament(TemperamentKind::Sweetheart, |axes| {
            axes.feistiness = 0.2;
            axes.boldness = 0.15;
            axes.suspicion = 0.7;
        });
        let loud = temperament(TemperamentKind::Troublemaker, |axes| {
            axes.feistiness = 0.9;
            axes.boldness = 0.9;
            axes.energy = 0.9;
        });
        // Many pairs of ids, so no one pair's quirk decides it.
        let (mut timid, mut unbothered, mut touchy, mut gentle) = (0.0, 0.0, 0.0, 0.0);
        for id in 0..40 {
            let chemistry = Chemistry::of(id, &calm, 1_000 + id, &loud);
            timid += chemistry.timidity[0];
            unbothered += chemistry.timidity[1];
            gentle += chemistry.touchiness[0];
            touchy += chemistry.touchiness[1];
        }
        assert!(timid / 40.0 > 0.5, "{timid}");
        assert!(unbothered / 40.0 < 0.1, "{unbothered}");
        assert!(touchy > gentle);
    }

    #[test]
    fn a_fright_lands_on_the_one_it_happened_to_and_nobody_else() {
        let chemistry = Chemistry {
            timidity: [0.0, 0.9],
            touchiness: [0.1, 0.1],
            ..Chemistry::PLAIN
        };
        let mut pair = CreatureRelationship::new(1, 2).unwrap();
        for _ in 0..6 {
            chemistry.land(&mut pair, RelationshipExperience::Spooked, 0, &mut nearest);
        }
        assert_eq!(pair.wariness[0], 0);
        assert!(pair.wariness[1] >= 30, "{:?}", pair.wariness);
        assert_eq!(pair.irritation, [0, 0]);
        assert_eq!(pair.wariness_of(2), pair.wariness[1]);
        assert_eq!(pair.aversion(1), 0);
        assert_eq!(pair.aversion(2), pair.wariness[1]);
    }

    #[test]
    fn a_squabble_makes_both_cross_and_making_up_lets_most_of_it_go() {
        let chemistry = Chemistry {
            touchiness: [0.8, 0.3],
            ..Chemistry::PLAIN
        };
        let mut pair = CreatureRelationship::new(1, 2).unwrap();
        for _ in 0..8 {
            chemistry.land(&mut pair, RelationshipExperience::Squabble, 0, &mut nearest);
        }
        assert!(pair.irritation[0] > pair.irritation[1]);
        assert!(pair.irritation[1] >= 40);
        assert!(pair.tension() >= 64);
        let before = pair;
        chemistry.land(&mut pair, RelationshipExperience::MadeUp, 1, &mut nearest);
        assert!(pair.irritation[0] <= before.irritation[0] - 60);
        assert_eq!(pair.irritation[1], 0);
        assert!(pair.avoidance < before.avoidance);
        assert!(pair.affinity > before.affinity);
    }

    #[test]
    fn easy_company_warms_faster_than_a_pair_with_little_in_common() {
        let (easy, awkward) = (
            Chemistry {
                ease: 1.4,
                ..Chemistry::PLAIN
            },
            Chemistry {
                ease: 0.5,
                ..Chemistry::PLAIN
            },
        );
        let (mut close, mut distant) = (
            CreatureRelationship::new(1, 2).unwrap(),
            CreatureRelationship::new(1, 2).unwrap(),
        );
        for _ in 0..20 {
            easy.land(
                &mut close,
                RelationshipExperience::Greeting,
                0,
                &mut nearest,
            );
            awkward.land(
                &mut distant,
                RelationshipExperience::Greeting,
                0,
                &mut nearest,
            );
        }
        assert!(close.affinity > distant.affinity * 2);
        assert_eq!(close.familiarity, distant.familiarity);
        assert!(easy.rest_affinity() > awkward.rest_affinity());
    }
}
