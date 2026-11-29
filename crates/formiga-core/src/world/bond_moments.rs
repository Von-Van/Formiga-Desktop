//! What a bond looks like when a third companion is about, and when two meet again.
//!
//! `feelings.rs` is what two companions make of each other face to face. This is the rest of it:
//! the moments that only happen because somebody is fond of somebody.
//!
//! - **Stepping in.** Somebody is pranked, spooked or minds its toy being taken, and a close friend
//!   standing by takes its part. A feisty or guardian sort draws itself up at whoever did it and
//!   stamps a foot, and is a little cross with them afterwards; a gentle one goes to its friend
//!   instead with its paws out, and the fright is a little less for it.
//! - **A friend's other company.** Two have a game, and a jealous companion whose best friend is
//!   one of them huffs at the other.
//! - **Meeting again.** Best friends who have not been near each other for a while bounce and
//!   have a little dance when they are; rivals draw themselves up at each other, chins up, and
//!   then get down low, ready to go.
//!
//! Every pose is one the atlas already has, put together as a beat of its own
//! (`BeatKind::StandUp`, `Comfort`, `Reunion`, `SquareUp`, and `Forgive` in `feelings.rs`).
//! Nothing here is saved: how long a pair has been apart is forgotten with the session, and what
//! comes of a moment is kept only in the pair's bond, through the experiences `experience.rs`
//! already records. Every choice comes from a seeded stream of its own, so none of it shifts any
//! other choice the colony makes.

use super::*;
use crate::{BEST_FRIENDS, FEELING_SHOWS, Standing};

/// How near a friend has to be, in creature widths, to see what happened and do something
/// about it.
const REACH_FRAMES: f32 = 5.0;
/// How near two have to come, in creature widths, to have met.
const MEET_FRAMES: f32 = 2.4;
/// How long best friends have to have been apart for meeting again to be an occasion.
const REUNION_AFTER_SECS: f32 = 300.0;
/// How long rivals have to have been apart to square up again.
const SQUARE_UP_AFTER_SECS: f32 = 90.0;
/// A friend at least this fond takes somebody's part.
pub(super) const FOND: u8 = 144;
/// How often a friend standing by does something about it.
const STEPS_IN: f64 = 0.7;
/// How often a jealous companion makes something of its best friend's game with another.
const ENVIES: f64 = 0.3;
/// How often rivals who meet square up.
const SQUARES_UP: f64 = 0.6;

/// The colony's moments of this kind under way: what has just happened that a friend might make
/// something of, and how long each pair has been apart.
#[derive(Clone, Debug)]
pub(super) struct BondMoments {
    rng: ChaCha12Rng,
    noticed: Vec<(CreatureId, CreatureId, RelationshipExperience)>,
    /// Seconds since each pair last stood near each other, out and about.
    apart: BTreeMap<(CreatureId, CreatureId), f32>,
}

impl BondMoments {
    pub(super) fn new(streams: &SeedStream) -> Self {
        Self {
            rng: streams.rng("bond-moments", 0),
            noticed: Vec::new(),
            apart: BTreeMap::new(),
        }
    }

    /// Notes something two companions have just shared, for the next tick to look at. A handful
    /// at most wait at once.
    pub(super) fn notice(
        &mut self,
        a: CreatureId,
        b: CreatureId,
        experience: RelationshipExperience,
    ) {
        // A taken toy is usually part of the game: only one that was minded is anybody's
        // business (`robbed`).
        let worth = matches!(
            experience,
            RelationshipExperience::Pranked
                | RelationshipExperience::Spooked
                | RelationshipExperience::PositivePlay
        );
        if worth && self.noticed.len() < 8 {
            self.noticed.push((a, b, experience));
        }
    }

    /// Notes that `victim` minded `thief` going off with its toy.
    pub(super) fn robbed(&mut self, thief: CreatureId, victim: CreatureId) {
        if self.noticed.len() < 8 {
            self.noticed
                .push((thief, victim, RelationshipExperience::StoleToy));
        }
    }

    /// The pair has been apart this long, as far as a meeting is concerned.
    #[cfg(test)]
    pub(super) fn set_apart(&mut self, a: CreatureId, b: CreatureId, seconds: f32) {
        if let Some(pair) = canonical_creature_pair(a, b) {
            self.apart.insert(pair, seconds);
        }
    }

    #[cfg(test)]
    pub(super) fn apart(&self, a: CreatureId, b: CreatureId) -> f32 {
        canonical_creature_pair(a, b)
            .and_then(|pair| self.apart.get(&pair).copied())
            .unwrap_or(0.0)
    }
}

impl World {
    /// Lets friends make something of what has just happened to a friend, and lets pairs who
    /// have been apart meet again. Called once a tick, after the feelings.
    pub(super) fn advance_bond_moments(&mut self, dt: f32, desktop: &DesktopSnapshot) {
        // At home the village seats everyone a step from a neighbour, so who is near whom says
        // nothing; and a ritual is the colony's own moment.
        let lively = self.save.settings.visible
            && !self.save.settings.paused
            && self.colony_plan.is_none()
            && !self.save.home.is_active();
        let noticed = std::mem::take(&mut self.bond_moments.noticed);
        if !lively {
            return;
        }
        for (a, b, experience) in noticed {
            match experience {
                RelationshipExperience::PositivePlay => self.envy_company(a, b, desktop),
                _ => self.step_in_for(b, a, desktop),
            }
        }
        self.meet_again(dt, desktop);
    }

    /// Everyone but `apart_from` near `around`, on its display, who is free for a moment.
    fn standing_by(
        &self,
        around: &Creature,
        apart_from: [CreatureId; 2],
        desktop: &DesktopSnapshot,
    ) -> Vec<CreatureId> {
        let reach = REACH_FRAMES
            * spacing::creature_frame_width(around, self.save.settings.display_scale, desktop);
        self.save
            .creatures
            .iter()
            .filter(|other| {
                !apart_from.contains(&other.id)
                    && other.state.surface.monitor_id == around.state.surface.monitor_id
                    && other.state.position.distance(around.state.position) <= reach
                    && self.antic_ready(other)
            })
            .map(|other| other.id)
            .collect()
    }

    /// `culprit` has upset `victim`: its fondest friend standing by takes its part.
    fn step_in_for(&mut self, victim: CreatureId, culprit: CreatureId, desktop: &DesktopSnapshot) {
        let find = |id| self.save.creatures.iter().find(|c| c.id == id);
        let (Some(hurt), Some(did_it)) = (find(victim), find(culprit)) else {
            return;
        };
        let (hurt_at, did_it_at) = (hurt.state.position, did_it.state.position);
        let fondest = self
            .standing_by(hurt, [victim, culprit], desktop)
            .into_iter()
            .filter_map(|id| {
                let bond = relationship_between(&self.save.relationships, id, victim)?;
                (bond.affinity >= FOND && bond.aversion(id) < FEELING_SHOWS)
                    .then_some((bond.affinity, std::cmp::Reverse(id)))
            })
            .max()
            .map(|(_, std::cmp::Reverse(id))| id);
        let Some(friend) = fondest else {
            return;
        };
        if !self.bond_moments.rng.random_bool(STEPS_IN) {
            return;
        }
        let Some(temperament) = find(friend).map(Creature::temperament) else {
            return;
        };
        let axes = temperament.axes;
        // Nobody squares up to somebody it is shy of itself.
        let shy_of_them = relationship_between(&self.save.relationships, friend, culprit)
            .is_some_and(|bond| bond.wariness_of(friend) >= FEELING_SHOWS);
        let stands_up = !shy_of_them
            && (temperament.kind == TemperamentKind::Guardian
                || axes.feistiness >= 0.6
                || (axes.boldness >= 0.65 && axes.feistiness >= 0.45));
        if stands_up {
            self.play_antic(
                friend,
                BeatKind::StandUp,
                2.2,
                Some(did_it_at),
                Some(BubbleIcon::Grumble),
            );
            // And is a little cross with them for it.
            let cross = self.bond_moments.rng.random_range(2..=5);
            if let Some(bond) =
                relationship_mut_or_insert(&mut self.save.relationships, friend, culprit)
                && let Some(side) = bond.side(friend)
            {
                bond.adjust_irritation(side, cross);
            }
        } else {
            self.play_antic(
                friend,
                BeatKind::Comfort,
                2.6,
                Some(hurt_at),
                Some(BubbleIcon::Heart),
            );
            self.antics.bubble_later(victim, BubbleIcon::Heart, 1.2);
            // With a friend beside it, the fright is a little less.
            if let Some(bond) =
                relationship_mut_or_insert(&mut self.save.relationships, victim, culprit)
                && let Some(side) = bond.side(victim)
            {
                bond.adjust_wariness(side, -4);
            }
        }
        // Either way it was a kindness between the two friends: the same concern one shows for a
        // friend who has had a fall.
        Self::emit(
            &mut self.events,
            WorldEvent::BondInteraction {
                a: friend,
                b: victim,
                experience: RelationshipExperience::ConcernedAfterToss,
            },
        );
    }

    /// `a` and `b` have had a game: a jealous companion standing by, whose best friend is one of
    /// them and who is not fond of the other, huffs at the other.
    fn envy_company(&mut self, a: CreatureId, b: CreatureId, desktop: &DesktopSnapshot) {
        let Some(player) = self.save.creatures.iter().find(|c| c.id == a) else {
            return;
        };
        let onlookers = self.standing_by(player, [a, b], desktop);
        for onlooker in onlookers {
            let fondness = |other| {
                relationship_between(&self.save.relationships, onlooker, other)
                    .map_or(0, |bond| bond.affinity)
            };
            let other = match (fondness(a), fondness(b)) {
                (mine, theirs) if mine >= BEST_FRIENDS && theirs < FOND => b,
                (theirs, mine) if mine >= BEST_FRIENDS && theirs < FOND => a,
                _ => continue,
            };
            let jealous = self
                .save
                .creatures
                .iter()
                .find(|c| c.id == onlooker)
                .is_some_and(antics::is_jealous);
            if !jealous || !self.bond_moments.rng.random_bool(ENVIES) {
                continue;
            }
            let look = self
                .save
                .creatures
                .iter()
                .find(|c| c.id == other)
                .map(|c| c.state.position);
            self.play_antic(
                onlooker,
                BeatKind::Huff,
                2.4,
                look,
                Some(BubbleIcon::Jealous),
            );
            Self::emit(
                &mut self.events,
                WorldEvent::BondInteraction {
                    a: other,
                    b: onlooker,
                    experience: RelationshipExperience::Envied,
                },
            );
            // One onlooker's huff is enough for one game.
            return;
        }
    }

    /// Counts how long every pair has been apart, and gives best friends and rivals who have
    /// been apart long enough their moment when they meet. A pair with neither kind of moment
    /// in it starts counting again whenever it meets; one that has, and is busy, keeps its count
    /// until both are free.
    fn meet_again(&mut self, dt: f32, desktop: &DesktopSnapshot) {
        let mut meetings: Vec<(CreatureId, CreatureId, f32)> = Vec::new();
        let creatures = &self.save.creatures;
        for (index, first) in creatures.iter().enumerate() {
            if first.state.arrival_delay_secs > 0.0 {
                continue;
            }
            let near = MEET_FRAMES
                * spacing::creature_frame_width(first, self.save.settings.display_scale, desktop);
            for second in &creatures[index + 1..] {
                let Some(pair) = canonical_creature_pair(first.id, second.id) else {
                    continue;
                };
                let together = second.state.arrival_delay_secs <= 0.0
                    && first.state.surface.monitor_id == second.state.surface.monitor_id
                    && first.state.surface.kind == second.state.surface.kind
                    && first.state.position.distance(second.state.position) <= near;
                let apart = self.bond_moments.apart.entry(pair).or_insert(0.0);
                if !together {
                    *apart += dt;
                } else if *apart >= SQUARE_UP_AFTER_SECS {
                    meetings.push((first.id, second.id, *apart));
                } else {
                    *apart = 0.0;
                }
            }
        }
        self.bond_moments.apart.retain(|(a, b), _| {
            creatures.iter().any(|c| c.id == *a) && creatures.iter().any(|c| c.id == *b)
        });
        for (a, b, apart) in meetings {
            let done = self.meeting(a, b, apart);
            if done && let Some(pair) = canonical_creature_pair(a, b) {
                self.bond_moments.apart.insert(pair, 0.0);
            }
        }
    }

    /// Two who have been apart are together again. Returns whether that is done with: they had
    /// their moment, or there was none for them to have. False while one of them is busy, so
    /// the moment waits for it.
    fn meeting(&mut self, a: CreatureId, b: CreatureId, apart: f32) -> bool {
        let find = |id| self.save.creatures.iter().find(|c| c.id == id);
        let (Some(first), Some(second)) = (find(a), find(b)) else {
            return true;
        };
        let Some(bond) = relationship_between(&self.save.relationships, a, b).copied() else {
            return true;
        };
        let reunion = bond.affinity >= BEST_FRIENDS
            && bond.tension() < FEELING_SHOWS
            && apart >= REUNION_AFTER_SECS;
        // Only scores are read until a pair might be rivals: a temperament is not worked out for
        // every pair standing together on every tick.
        let rivals = !reunion
            && bond.tension() >= FEELING_SHOWS / 2
            && Standing::between(first, second, &bond) == Standing::Rivals;
        if !reunion && !rivals {
            return true;
        }
        if !self.antic_ready(first) || !self.antic_ready(second) {
            return false;
        }
        let (first_at, second_at) = (first.state.position, second.state.position);
        if reunion {
            self.play_antic(
                a,
                BeatKind::Reunion,
                2.8,
                Some(second_at),
                Some(BubbleIcon::Heart),
            );
            self.play_antic(b, BeatKind::Reunion, 2.8, Some(first_at), None);
            self.antics.bubble_later(b, BubbleIcon::Music, 1.1);
            Self::emit(
                &mut self.events,
                WorldEvent::BondInteraction {
                    a,
                    b,
                    experience: RelationshipExperience::Greeting,
                },
            );
        } else if self.bond_moments.rng.random_bool(SQUARES_UP) {
            self.play_antic(
                a,
                BeatKind::SquareUp,
                2.4,
                Some(second_at),
                Some(BubbleIcon::Sparkle),
            );
            self.play_antic(b, BeatKind::SquareUp, 2.4, Some(first_at), None);
        }
        true
    }
}
