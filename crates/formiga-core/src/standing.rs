//! How two companions stand with each other, in one word: what the notebook writes under a
//! friend's face, and what a companion app is told about a pair.
//!
//! It is read from the pair's bond and the two temperaments and nothing else, and is said from
//! one side, since what is between two is not always felt by both.

use crate::{
    BEST_FRIENDS, Creature, CreatureRelationship, FEELING_SHOWS, FEELING_STRONG, Temperament,
    TemperamentKind,
};

/// A pair with this much between them is given to squabbling.
const SQUABBLING_TENSION: u8 = 40;
/// A pair at least this playful together plays a good deal.
const PLAYFUL: u8 = 72;

/// How two stand, as the first of them would have it. What is between them now comes first,
/// since that is the thing worth noticing; after that it is how close they have grown and how
/// much they play.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Standing {
    /// The two keep their distance: by agreement, or each for reasons of its own.
    KeepApart,
    /// A playful pair cross with each other both ways.
    Rivals,
    /// The first is shy of the second.
    ShyOf,
    /// The first is cross with the second.
    CrossWith,
    /// The second is shy of the first.
    ShiesAway,
    /// The second is cross with the first.
    InAHuff,
    /// Something between them, not enough to show on either.
    Squabbles,
    BestFriends,
    /// Two troublemakers who play together.
    Mischief,
    /// A grump and somebody of the other temper who have warmed to each other anyway.
    OddCouple,
    Cozy,
    Playmates,
    WarmingUp,
    Polite,
}

impl Standing {
    /// How `first` stands with `second`, from `first`'s side.
    pub fn between(first: &Creature, second: &Creature, bond: &CreatureRelationship) -> Self {
        Self::of(
            bond,
            first.id,
            &first.temperament(),
            second.id,
            &second.temperament(),
        )
    }

    /// The same from the two temperaments, for whoever holds no whole companion.
    pub fn of(
        bond: &CreatureRelationship,
        first: crate::CreatureId,
        first_temper: &Temperament,
        second: crate::CreatureId,
        second_temper: &Temperament,
    ) -> Self {
        let r = bond;
        if r.avoidance >= 160 || r.aversion(first).min(r.aversion(second)) >= FEELING_STRONG {
            return Self::KeepApart;
        }
        let (my_cross, their_cross) = (r.irritation_of(first), r.irritation_of(second));
        let playful = r.playfulness >= PLAYFUL;
        if playful
            && my_cross.max(their_cross) >= FEELING_SHOWS
            && my_cross.min(their_cross) >= FEELING_SHOWS / 2
        {
            return Self::Rivals;
        }
        if r.wariness_of(first) >= FEELING_SHOWS {
            return Self::ShyOf;
        }
        if my_cross >= FEELING_SHOWS {
            return Self::CrossWith;
        }
        if r.wariness_of(second) >= FEELING_SHOWS {
            return Self::ShiesAway;
        }
        if their_cross >= FEELING_SHOWS {
            return Self::InAHuff;
        }
        if r.tension() >= SQUABBLING_TENSION {
            return Self::Squabbles;
        }
        if r.affinity >= BEST_FRIENDS {
            return Self::BestFriends;
        }
        let feisty = |temper: &Temperament| temper.axes.feistiness >= 0.65;
        let grump = |temper: &Temperament| temper.kind == TemperamentKind::Grump;
        if first_temper.kind == TemperamentKind::Troublemaker
            && second_temper.kind == TemperamentKind::Troublemaker
            && playful
        {
            Self::Mischief
        } else if (grump(first_temper) || grump(second_temper))
            && feisty(first_temper) != feisty(second_temper)
            && r.affinity >= 48
        {
            Self::OddCouple
        } else if playful && r.playfulness > r.affinity {
            Self::Playmates
        } else if r.affinity >= 112 {
            Self::Cozy
        } else if playful {
            Self::Playmates
        } else if r.affinity >= 48 {
            Self::WarmingUp
        } else {
            Self::Polite
        }
    }

    /// The word the notebook writes: "best friends", "shy of", "in a huff".
    pub const fn word(self) -> &'static str {
        match self {
            Self::KeepApart => "keep apart",
            Self::Rivals => "rivals",
            Self::ShyOf => "shy of",
            Self::CrossWith => "cross with",
            Self::ShiesAway => "shies away",
            Self::InAHuff => "in a huff",
            Self::Squabbles => "squabbles",
            Self::BestFriends => "best friends",
            Self::Mischief => "mischief",
            Self::OddCouple => "odd couple",
            Self::Cozy => "cozy",
            Self::Playmates => "playmates",
            Self::WarmingUp => "warming up",
            Self::Polite => "polite",
        }
    }

    /// Whether this says what only the first of the two feels.
    pub const fn felt_by_first(self) -> bool {
        matches!(self, Self::ShyOf | Self::CrossWith)
    }

    /// Whether this says what only the second of the two feels.
    pub const fn felt_by_second(self) -> bool {
        matches!(self, Self::ShiesAway | Self::InAHuff)
    }

    /// Whether there is something between the two just now.
    pub const fn uneasy(self) -> bool {
        matches!(
            self,
            Self::KeepApart
                | Self::Rivals
                | Self::ShyOf
                | Self::CrossWith
                | Self::ShiesAway
                | Self::InAHuff
                | Self::Squabbles
        )
    }
}
