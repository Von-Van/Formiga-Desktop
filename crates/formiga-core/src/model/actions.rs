//! What a companion is doing: its action, the surface it is on, its drives and runtime state,
//! and the short beats it has between everything else.

use super::{CreatureId, GardenKind, MonitorId, Point, WindowKey};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ActionKind {
    Idle,
    Traverse,
    SqueezeWindow,
    Perch,
    Sleep,
    InvestigateCursor,
    AvoidCursor,
    ReactToWindow,
    RideWindow,
    SoloPlay,
    Eat,
    Drink,
    Sprint,
    Greet,
    Follow,
    SocialPlay,
    Dragged,
    Landing,
    Homebound,
    ClimbWindow,
    Dangle,
    InspectScreen,
    PresentDiscovery,
    Tossed,
    PetReaction,
}

impl ActionKind {
    pub const ALL: [Self; 25] = [
        Self::Idle,
        Self::Traverse,
        Self::SqueezeWindow,
        Self::Perch,
        Self::Sleep,
        Self::InvestigateCursor,
        Self::AvoidCursor,
        Self::ReactToWindow,
        Self::RideWindow,
        Self::SoloPlay,
        Self::Eat,
        Self::Drink,
        Self::Sprint,
        Self::Greet,
        Self::Follow,
        Self::SocialPlay,
        Self::Dragged,
        Self::Landing,
        Self::Homebound,
        Self::ClimbWindow,
        Self::Dangle,
        Self::InspectScreen,
        Self::PresentDiscovery,
        Self::Tossed,
        Self::PetReaction,
    ];

    /// Unique body clips baked into the creature atlas. Tossing has two frames of its own, balled
    /// up in the air, and a squeeze through a narrow gap two pinched frames of its own, each added
    /// last so every clip before it keeps its place in the atlas.
    pub const BODY_CLIPS: [Self; 24] = [
        Self::Idle,
        Self::Traverse,
        Self::Perch,
        Self::Sleep,
        Self::InvestigateCursor,
        Self::AvoidCursor,
        Self::ReactToWindow,
        Self::RideWindow,
        Self::SoloPlay,
        Self::Eat,
        Self::Drink,
        Self::Sprint,
        Self::Greet,
        Self::Follow,
        Self::SocialPlay,
        Self::Dragged,
        Self::Landing,
        Self::Homebound,
        Self::ClimbWindow,
        Self::Dangle,
        Self::InspectScreen,
        Self::PresentDiscovery,
        Self::Tossed,
        Self::SqueezeWindow,
    ];

    pub const AUTONOMOUS: [Self; 15] = [
        Self::Idle,
        Self::Traverse,
        Self::Perch,
        Self::Sleep,
        Self::InvestigateCursor,
        Self::AvoidCursor,
        Self::ReactToWindow,
        Self::RideWindow,
        Self::SoloPlay,
        Self::Eat,
        Self::Drink,
        Self::Sprint,
        Self::Greet,
        Self::Follow,
        Self::SocialPlay,
    ];

    pub const fn routine_code(self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::Traverse => 1,
            Self::Perch => 2,
            Self::Sleep => 3,
            Self::InvestigateCursor => 4,
            Self::AvoidCursor => 5,
            Self::ReactToWindow => 6,
            Self::RideWindow => 7,
            Self::SoloPlay => 8,
            Self::Eat => 9,
            Self::Drink => 10,
            Self::Sprint => 11,
            Self::Greet => 12,
            Self::Follow => 13,
            Self::SocialPlay => 14,
            Self::Dragged => 15,
            Self::Landing => 16,
            Self::Homebound => 17,
            Self::ClimbWindow => 18,
            Self::Dangle => 19,
            Self::InspectScreen => 20,
            Self::PresentDiscovery => 21,
            Self::Tossed => 22,
            Self::PetReaction => 23,
            // Appended so existing fixed routine keys remain byte-for-byte stable.
            Self::SqueezeWindow => 24,
        }
    }

    pub fn from_legacy_name(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|action| format!("{action:?}") == name)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActionChoice {
    pub action: ActionKind,
    pub target_creature: Option<CreatureId>,
    pub target_point: Option<Point>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SurfaceKind {
    ScreenFloor,
    WindowLedge,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SurfaceAttachment {
    pub kind: SurfaceKind,
    pub monitor_id: MonitorId,
    pub window_key: Option<WindowKey>,
    pub relative_x: f32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Drives {
    pub energy: f32,
    pub sleep_pressure: f32,
    pub curiosity_satisfaction: f32,
    pub boredom: f32,
    pub comfort: f32,
    pub arousal: f32,
    pub social_need: f32,
}

impl Default for Drives {
    fn default() -> Self {
        Self {
            energy: 0.82,
            sleep_pressure: 0.15,
            curiosity_satisfaction: 0.45,
            boredom: 0.2,
            comfort: 0.65,
            arousal: 0.15,
            social_need: 0.3,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CreatureState {
    #[serde(skip)]
    pub attention: Option<crate::AttentionPose>,
    pub position: Point,
    pub velocity: Point,
    pub facing_right: bool,
    pub action: ActionKind,
    pub action_elapsed: f32,
    pub action_duration: f32,
    pub drives: Drives,
    pub surface: SurfaceAttachment,
    pub cursor_cooldown: f32,
    /// Runtime presentation selection for generated activity art. It is defaulted for v4 saves
    /// and reset with interrupted actions, so it does not form a discovery collection.
    #[serde(default)]
    pub activity_variant: u8,
    /// Runtime-visible countdown used to stage several earned arrivals after a long absence.
    /// It is persisted so quitting during the reveal sequence cannot skip or duplicate a mini.
    #[serde(default)]
    pub arrival_delay_secs: f32,
    /// A habit being done at the start of the current action. Runtime only, like `attention`.
    #[serde(skip)]
    pub flourish: Option<crate::Flourish>,
    /// Being moved over while asleep: towed on a rope by a friend, or wriggling over by itself.
    /// Runtime only, like `attention`.
    #[serde(skip)]
    pub nudge: Option<SleepNudge>,
    /// A small moment it is having by itself: a yawn, a leaf on its face, a turn at the garden or
    /// at its own door. Runtime only, like `attention`.
    #[serde(skip)]
    pub beat: Option<Beat>,
    /// Inside its own house, out of sight behind the drawn curtain. Runtime only: a colony
    /// always opens with everybody outside.
    #[serde(skip)]
    pub indoors: bool,
    /// How far back on the village ground it is standing, in shelter pixels from the front edge
    /// of the grass: nought everywhere but at home, where a path or a doorstep set back takes it
    /// further in. Drawn that much higher up the display, in front of the houses further back
    /// and behind the ones further forward. Runtime only, like `indoors`: a colony always opens
    /// with everybody at the front.
    #[serde(skip)]
    pub depth: f32,
    /// How it has been carrying itself from one tick to the next, kept for the art. Runtime
    /// only, like `attention`.
    #[serde(skip)]
    pub presence: Presence,
    /// What it is eating and how far through the meal it is, while it eats. Runtime only, like
    /// `presence`, and read by nothing but the art.
    #[serde(skip)]
    pub meal: Option<crate::meals::Meal>,
    /// What it is playing with and how far through the game it is, while it plays, and an
    /// umbrella it is riding down from a ledge. Runtime only, like `meal`.
    #[serde(skip)]
    pub play: Option<crate::play::Play>,
    /// A magic fruit it ate a little while ago, and what it is doing to it. Runtime only, like
    /// `presence`: a spell simply ends on a relaunch.
    #[serde(skip)]
    pub magic: Option<crate::magic::Spell>,
}

/// How a creature has been carrying itself lately: whether its feet are actually taking it
/// anywhere, since when, how far they have taken it, and a clock of its own for its eyes.
///
/// The world keeps this up to date at the end of every tick, from where the creature has got to,
/// and only the art reads it, so nothing a colony does can change because of it. It is what lets
/// a companion that has walked up to a friend stand beside them instead of walking on the spot, a
/// greeting that still has a few steps to go walk them before it wiggles, and a walk step as
/// briskly as the ground is going by under it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Presence {
    /// Seconds it has been about since the colony opened, counted round every two hours.
    pub clock: f32,
    /// Whether its own feet are carrying it along: walking, running, or shuffling over.
    pub stepping: bool,
    /// Seconds since it last set off or came to a stop.
    pub since: f32,
    /// How many walking frames its feet have gone through, from how far they have carried it.
    pub stride: f32,
    /// Seconds it has spent wanting to change between stepping and standing.
    pub pending: f32,
    /// Where it was at the end of the last tick, where it was measured at all: its contact
    /// point's x, and the window it stood on with where that window was, so a window carrying it
    /// does not count as walking.
    pub last: Option<PresenceMark>,
    /// What it was doing at the end of the last tick.
    pub last_action: Option<ActionKind>,
    /// What it was doing before what it is doing now, and how many seconds ago it stopped: what
    /// tells the art a companion has just woken, or just been set down.
    pub after: Option<(ActionKind, f32)>,
    /// Whether the person has asked for reduced motion, so the art keeps a resting companion's
    /// own little moments to itself.
    pub reduced: bool,
    /// Where it is in a hop: gathering itself to spring, in the air, or just down again. A hop
    /// keeps the one action from the gather to the touchdown, so this is what lets the art draw
    /// the crouch, the flight and the landing each as its own pose.
    pub hop: Option<HopMoment>,
    /// The move being made in midair, cleared on contact or pick-up.
    pub air: Option<AirMove>,
    /// Which way it is turned to whoever is watching, from which way its feet are carrying it.
    pub turn: Turn,
    /// Seconds its feet have been carrying it some other way than the way it is turned.
    pub turning: f32,
}

/// What a creature is doing in the air. Runtime presentation only, like the hop clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AirMove {
    /// Seconds spent tumbling before the first impact.
    Tumble(f32),
    /// Seconds from the top of the arc. Runs on air, looks down, then drops.
    AirRun(f32),
    /// A faint, and how far it has come round on the rebound.
    Swoon { seconds: f32, recovery: f32 },
    /// Head first, drawing the feet underneath again before contact.
    Dive(f32),
    /// Time since release or the most recent impact, and how many springs so far.
    Cannonball { seconds: f32, bounces: u8 },
    /// Scrabbling down the wall before kicking away.
    WallSlide(f32),
    /// Seconds since pushing away from the wall.
    WallKick(f32),
    /// Seconds from the first beat that brakes the fall.
    Flutter(f32),
    /// The last roll, from the angle at impact back onto its feet.
    Rebound { impact: f32, progress: f32 },
    /// Fraction of a single controlled flip, held at one with feet out to land.
    Flip(f32),
    /// Seconds since the wings opened and the lean through the turn.
    Glide { seconds: f32, bank: f32 },
}

/// Which way a creature is turned to whoever is watching it. Standing, and doing anything but
/// walking, it faces the screen, as everything it does is drawn; walking along it is side-on to
/// the way it goes, and walking back into the village it has its back to the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Turn {
    /// Facing the screen.
    #[default]
    Front,
    /// Side-on, facing the way it is going.
    Side,
    /// Its back to the screen, going away.
    Back,
}

/// Where a creature is in a hop or a leap, as the world saw it at the end of the last tick.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HopMoment {
    /// Crouched to spring, this many seconds into the crouch.
    Gather(f32),
    /// In the air, this far across: just off the ground at nought, about to touch down at one.
    Flight(f32),
    /// Down again, this many seconds since it touched down.
    Down(f32),
}

/// Where a creature stood at the end of a tick, as [`Presence`] measures it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PresenceMark {
    pub x: f32,
    /// How far back on the village ground it stood, in shelter pixels.
    pub depth: f32,
    pub window: Option<(WindowKey, f32)>,
}

/// Two presences are always equal. A presence is how a creature has been carrying itself lately,
/// never part of what it is, and a save drops it, so a colony compared before and after a save —
/// or a creature compared with itself a tick later — compares the same.
impl PartialEq for Presence {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Presence {
    /// Whether the world has measured this creature yet. A creature put together for a sheet or
    /// a test, never ticked, has not, and is drawn as its action alone would draw it.
    pub fn measured(&self) -> bool {
        self.last.is_some()
    }
}

/// A short moment a companion has between everything else it does: a yawn it caught from a
/// friend, a leaf landing on its face, watering a garden, fluffing the cushion its house is made
/// of. Each is a few seconds long and plays from start to finish unless something bigger comes
/// along; the art reads how far through it is to choose a pose, a face, and anything it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Beat {
    pub kind: BeatKind,
    /// Seconds since it began.
    pub elapsed: f32,
    /// Seconds it lasts.
    pub length: f32,
    /// Where it is looking, if anywhere in particular.
    pub look: Option<Point>,
    /// What it is holding up, if anything.
    pub held: Option<VillageProp>,
}

impl Beat {
    pub fn new(kind: BeatKind, length: f32) -> Self {
        Self {
            kind,
            elapsed: 0.0,
            length: length.max(0.1),
            look: None,
            held: None,
        }
    }

    /// How far through it is, from 0 to 1.
    pub fn progress(&self) -> f32 {
        (self.elapsed / self.length).clamp(0.0, 1.0)
    }

    pub fn finished(&self) -> bool {
        self.elapsed >= self.length
    }

    /// How far its legs hang down over a ledge it is sitting on, in art pixels: easing down as it
    /// sits and back up as it gets up again.
    pub fn ledge_sink(&self) -> f32 {
        let ease = 0.4_f32.min(self.length * 0.5);
        let into = (self.elapsed / ease).clamp(0.0, 1.0);
        let out = ((self.length - self.elapsed) / ease).clamp(0.0, 1.0);
        crate::tuning::SURROUNDINGS.ledge_sink * into.min(out)
    }
}

/// What a beat is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BeatKind {
    /// Breathing in, a yawn, and settling again.
    Yawn,
    /// Lips pressed together and a little shake of the head: trying not to yawn, for now.
    ResistYawn,
    /// Stopped to look at something a companion nearby is doing.
    Notice,
    /// A leaf landed on its face: a start, a shake to get it off, and back to what it was doing.
    LeafOnFace,
    /// What it was eating got away from it: a start, then off after it.
    DroppedSnack,
    /// Picking up what rolled away.
    Retrieve,
    /// Sat down beside the cushion rather than on it: a start, and a shuffle across.
    MissedCushion,
    /// Watering a garden patch.
    Watering,
    /// Crouched over a patch, looking closely at what is coming up.
    InspectSprout,
    /// Picking something from a patch.
    Picking,
    /// Carrying something it grew over to a friend. Strikes no pose of its own: the walk shows,
    /// with the thing held out in front.
    Carrying,
    /// Holding up something it grew for a friend to see.
    ShowingOff,
    /// Looking on, pleased, at something a friend is showing it.
    Admiring,
    /// Retying the flap of a tent.
    AdjustFlap,
    /// Plumping up the cushion a pillow fort is made of.
    FluffCushion,
    /// Looking up at the cap of a mushroom house and giving it a pat.
    InspectCap,
    /// Tidying the leaves of a leaf house.
    TidyLeaves,
    /// Sitting up on top of its house, looking out.
    RoofSit,
    /// Puffed up with its paws folded and its nose in the air: jealous of a pet somebody else
    /// got, or grumbling at one it got itself. This and the rest below are a companion's
    /// temperament showing.
    Huff,
    /// A start, then a paw to the brow and down it goes: a dramatic companion at a fright.
    Swoon,
    /// Sat up with its paws together, looking at somebody else's snack.
    Beg,
    /// A pose struck for whoever is watching, after a climb or a find.
    Strut,
    /// Hiding behind its paws and peeking out: shy, or embarrassed.
    Peek,
    /// A foot stamped: it will not, or it is tired of waiting.
    Stomp,
    /// Crouched and wound up, then a pounce: a troublemaker springing on a dozing friend.
    Pounce,
    /// Jumping at something: the friend a troublemaker has just pounced on.
    Startle,
    /// Both paws thrown up for joy: a magic fruit working, a friend up a window, a friend nudged
    /// off a ledge. This and the four below come from `world/magic.rs` and
    /// `world/surroundings.rs`, and use poses the atlas already has.
    Delight,
    /// A paw out toward a window nearby, then a long look at it.
    PointAt,
    /// Low at the side of a window, leaning to look round its edge.
    PeekRound,
    /// Sat on the top of a window with its legs hanging over the front, looking down.
    LedgeSit,
    /// A paw put out to give a friend at the end of a ledge a little push.
    Nudge,
    /// Looking over, paws gathered, at a friend who has just come down from a fall: glad it is
    /// all right.
    Relieved,
    /// Looking over at a friend who has just come down from a fall, and finding it funny.
    Amused,
    /// Drawn up at whoever has just upset a friend, and a foot stamped: leave it alone. This and
    /// the four below are a bond showing (`world/bond_moments.rs`, `world/feelings.rs`), put
    /// together from poses the atlas already has.
    StandUp,
    /// A paw out to a friend who has had a fright, then close in with both: there, there.
    Comfort,
    /// A bounce for joy at a best friend it has not been near for a while, and a little dance.
    Reunion,
    /// Chin up at a rival, then down low and wound up, ready to go.
    SquareUp,
    /// A last huff at the one who has come to make it up, and then it cannot keep it up.
    Forgive,
}

/// Small things the village shows in someone's hands or on the ground.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum VillageProp {
    WateringCan,
    /// Something picked from a garden of this kind.
    Produce(GardenKind),
    /// A snack that rolled away.
    Apple,
    /// A leaf drifting down, or sitting on somebody's face.
    Leaf,
}

/// Somebody inside one of the village's houses, behind its drawn curtain. `slot` counts the
/// colony house as zero, the way the village lays its houses out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HouseOccupancy {
    pub slot: usize,
    /// Asleep in there, so the house breathes out a Z now and then.
    pub napping: bool,
}

/// A house being seen to by its keeper just now: the chore, and how far through it they are, so
/// the house can answer — a cushion plumping up, a cap wobbling, a flap swinging, a leaf coming
/// loose.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HouseMotion {
    pub slot: usize,
    pub chore: BeatKind,
    pub progress: f32,
}

/// How a sleeper that has to make room is moved without being woken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SleepNudge {
    /// Pulled along on a little rope by the companion holding the other end.
    Towed { by: CreatureId },
    /// Wriggling over in its sleep, with nobody free to tow it.
    Wriggling,
}

impl CreatureState {
    /// Forget everything kept only while the app runs, as a colony opened from its save starts:
    /// outside its house, at the front of the village ground, and in no scene, habit, nudge, beat,
    /// meal or game. Naming every field means a new runtime-only one cannot be left out.
    pub fn forget_runtime(&mut self) {
        let Self {
            attention,
            flourish,
            nudge,
            beat,
            indoors,
            depth,
            presence,
            meal,
            play,
            magic,
            position: _,
            velocity: _,
            facing_right: _,
            action: _,
            action_elapsed: _,
            action_duration: _,
            drives: _,
            surface: _,
            cursor_cooldown: _,
            activity_variant: _,
            arrival_delay_secs: _,
        } = self;
        *attention = None;
        *flourish = None;
        *nudge = None;
        *beat = None;
        *indoors = false;
        *depth = 0.0;
        *presence = Presence::default();
        *meal = None;
        *play = None;
        *magic = None;
    }

    /// How far above its contact point it is drawn just now, in art pixels: floating or bouncing
    /// under a spell, or less than nothing while it sits on a ledge with its legs hanging over the
    /// edge. Its feet in the simulation never leave the ground it stands on.
    pub fn drawn_lift(&self) -> f32 {
        let magic = self.magic.map_or(0.0, |spell| spell.lift);
        let sink = self
            .beat
            .filter(|beat| beat.kind == BeatKind::LedgeSit)
            .map_or(0.0, |beat| beat.ledge_sink());
        magic - sink
    }

    /// The game it is playing, where the game is what is drawn: at play, or riding down under an
    /// umbrella, with nothing bigger in front of it — no moment of attention and no small beat of
    /// its own. The art draws the thing in its paws from this, and talk only remarks on a catch
    /// or a topple it can see, so a bubble never describes a moment that was never shown.
    pub fn play_shown(&self) -> Option<&crate::play::Play> {
        (matches!(self.action, ActionKind::SoloPlay | ActionKind::Landing)
            && self.attention.is_none()
            && self.beat.is_none())
        .then_some(self.play.as_ref())
        .flatten()
    }

    /// Still on its way to where it is going to sleep. A nap begins with the walk to the pillow, a
    /// friend, or the spot the colony gathers at, and until it gets there the companion is walking
    /// to bed, drowsy, not already asleep and gliding across the floor.
    pub fn walking_to_sleep(&self) -> bool {
        self.action == ActionKind::Sleep && self.velocity.x.abs() > 1.0
    }

    /// Where it is drawn standing: its contact point, raised up the display by how far back on
    /// the village ground it is. `points_per_pixel` is how many desktop points one shelter pixel
    /// takes on its display, the measure houses set back are raised by too.
    pub fn drawn_position(&self, points_per_pixel: f32) -> Point {
        Point {
            x: self.position.x,
            y: self.position.y - (self.depth + self.drawn_lift()) * points_per_pixel,
        }
    }

    /// Whether it stands far enough back in the village to be drawn at its set-back size
    /// ([`crate::set_back_size`]).
    pub fn set_back(&self) -> bool {
        self.depth >= crate::SET_BACK_DEPTH
    }
}
