#[cfg(test)]
use crate::PALETTES;
use crate::{Canvas, Palette, Rgba};
use formiga_core::{
    ActionKind, AppearanceGenome, BodyFamily, BrowStyle, Celebration, CheekStyle, Creature,
    CursorSnapshot, EffectMotif, EyeShape, ForelimbStyle, Gesture, Habit, HeadAppendageStyle,
    HighlightStyle, HopMoment, LimbTipStyle, MouthStyle, PatternKind, PupilStyle, RestPose,
    TailStyle,
};
use rand::{Rng, SeedableRng};
use rand_chacha::ChaCha12Rng;
mod accessories;
mod air;
pub use air::AirTurn;
mod beats;
mod bridge;
mod classic;
mod effects;
mod face;
mod face_change;
mod foods;
mod fox;
mod held;
mod meals;
mod modular;
mod play;
mod playthings;
mod pose;
mod props;
mod squeeze;
pub use accessories::AccessoryArt;
pub use beats::village_held;
pub use bridge::{BRIDGE_ROWS, BridgeReason, ClipBridge, FrameShape, SETTLE_FRAME};
use classic::*;
use effects::*;
use face::*;
pub use face_change::{FACE_CHANGE_FACE, FaceChange};
use held::toy_colourway;
pub use held::{
    HELD_CELL, HELD_CELLS, HELD_SHEET_COLUMNS, HELD_SHEET_HEIGHT, HELD_SHEET_WIDTH, HeldPlacement,
    HeldThing, KITE_STRING, TOY_COLOURWAYS, render_held_sheet,
};
pub use meals::{
    MealPose, held_now, meal_eyelids, meal_face, meal_held, meal_offset, meal_pose,
    shows_held_by_default,
};
pub use modular::{TURNED_STRIDE_FRAMES, View, can_turn, walks_turned};
pub use play::{held_tether, play_face, play_held, play_offset, play_pose, prop_in_motion};
pub use playthings::Plaything as PlayPicture;
use pose::*;
use props::*;
pub use props::{DRINK_KINDS, SNACK_KINDS, TOY_KINDS, prop_variants};

pub const FRAME_SIZE: u32 = 48;
pub const FACE_FRAME_SIZE: u32 = 16;
/// The light outer half of the optional two-tone outline ([`CreatureRenderer::outline_frame`]): a
/// pale, faintly warm rim, faint enough that on pale wallpaper it is barely there.
pub const OUTLINE_RIM: Rgba = Rgba::new(236, 234, 222, 96);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PixelPoint {
    pub x: i32,
    pub y: i32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlphaMask {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<bool>,
}

impl AlphaMask {
    pub fn from_canvas(canvas: &Canvas) -> Self {
        Self {
            width: canvas.width(),
            height: canvas.height(),
            pixels: canvas.pixels().iter().map(|pixel| pixel.a > 16).collect(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ExpressionKind {
    Neutral,
    Content,
    Curious,
    Focused,
    Joy,
    Affectionate,
    Sleepy,
    Startled,
    Worried,
    Determined,
    Bored,
    /// Mid-yawn: eyes screwed shut and the mouth wide open.
    Yawning,
    /// Put out: lids low and scowling over a pout.
    Grumpy,
    /// Pleased with itself: lids lowered over a lopsided smile.
    Smug,
    /// Asking with its eyes: wide and shining, worried at the corners.
    Pleading,
}

impl ExpressionKind {
    pub const ALL: [Self; 15] = [
        Self::Neutral,
        Self::Content,
        Self::Curious,
        Self::Focused,
        Self::Joy,
        Self::Affectionate,
        Self::Sleepy,
        Self::Startled,
        Self::Worried,
        Self::Determined,
        Self::Bored,
        Self::Yawning,
        Self::Grumpy,
        Self::Smug,
        Self::Pleading,
    ];

    pub const fn index(self) -> u32 {
        self as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EyelidPose {
    Open,
    Half,
    Closed,
}

impl EyelidPose {
    pub const ALL: [Self; 3] = [Self::Open, Self::Half, Self::Closed];

    pub const fn index(self) -> u32 {
        self as u32
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct GazeDirection {
    pub x: i8,
    pub y: i8,
}

impl GazeDirection {
    pub fn new(x: i8, y: i8) -> Self {
        Self {
            x: x.clamp(-1, 1),
            y: y.clamp(-1, 1),
        }
    }

    pub fn index(self) -> u32 {
        ((self.y.clamp(-1, 1) + 1) as u32) * 3 + (self.x.clamp(-1, 1) + 1) as u32
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct FaceRenderState {
    pub expression: ExpressionKind,
    pub eyelids: EyelidPose,
    pub gaze: GazeDirection,
}

/// Where a body's parts are in one frame, as its drawing placed them: what anything it wears is
/// put on against. Frames are drawn facing right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Figure {
    pub(crate) face: PixelPoint,
    /// The middle of the top of the head: its topmost drawn row.
    pub(crate) crown: PixelPoint,
    /// Half the head's width.
    pub(crate) head_half: i32,
    /// Where a collar sits, and half its width: the neck, or for a body that carries its face on
    /// its front, a band across the body just under the face.
    pub(crate) neck: PixelPoint,
    pub(crate) neck_half: i32,
    /// On the front of the chest.
    pub(crate) chest: PixelPoint,
    /// On the back hip, where a bag hangs.
    pub(crate) hip: PixelPoint,
    /// The top of the back, where a pack rides.
    pub(crate) back: PixelPoint,
    /// The lowest row anything worn may reach: the feet.
    pub(crate) floor: i32,
    /// The near forepaw as this frame draws it, raised or folded, where anything held in a paw
    /// goes; `None` when no forepaw is free to hold anything — a body standing on all four, or a
    /// wing folded to its side — and what it carries goes in its mouth instead.
    pub(crate) hand: Option<PixelPoint>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedBodyFrame {
    pub canvas: Canvas,
    pub face_anchor: PixelPoint,
    pub alpha_mask: AlphaMask,
    /// What the body is holding in this frame and where, drawn apart from it over the body and
    /// face. Not in `canvas` or `alpha_mask`.
    pub held: Option<HeldPlacement>,
    /// Where this frame holds a thing it carries, in frame pixels facing right: on the near
    /// forepaw as this frame draws it, or, for a frame with no forepaw free, just under the mouth
    /// it is carried in. A toy, a found thing held up, a watering can or anything picked is
    /// centred here. Mirrored with facing as `face_anchor` is.
    pub hands: PixelPoint,
    /// The middle of the mouth the face is drawn with, in frame pixels facing right: the face
    /// anchor and the face layout's own mouth pixel. A mouthful or a sip is carried to it.
    pub mouth: PixelPoint,
    /// Whether `hands` is on a paw this frame drew, rather than under the mouth.
    pub(crate) paw: bool,
}

/// Where one frame holds things, in frame pixels facing right: the paw a toy, a cup or a picked
/// thing is put in, and the mouth a snack is carried to. The same two points as a
/// [`RenderedBodyFrame`]'s `hands` and `mouth`. See [`CreatureRenderer::hold_points`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HoldPoints {
    pub hands: PixelPoint,
    pub mouth: PixelPoint,
}

impl HoldPoints {
    /// A frame's two points: on the paw `hand` if one is free, and otherwise in the mouth.
    pub(crate) fn of(hand: Option<PixelPoint>, mouth: PixelPoint) -> Self {
        Self {
            // Carried in the mouth, a thing hangs from the jaw, a little forward and below, so
            // its top meets the mouth rather than its middle covering the face.
            hands: hand.unwrap_or(PixelPoint {
                x: mouth.x + 2,
                y: mouth.y + 3,
            }),
            mouth,
        }
    }
}

/// Where the middle of something held up in a frame's paw goes — a find being shown, a watering
/// can, whatever was picked — given the frame's `hands` and face anchor, for a thing reaching about
/// `half` pixels either side of its middle, in frame pixels facing right. On the paw, unless that
/// would put it over the eyes: then moved the least it takes to clear them, forward, down or back,
/// up only if none of those can, and kept inside the frame. Mirrored with facing as `hands` is.
pub fn held_up_at(hands: PixelPoint, face: PixelPoint, half: i32) -> PixelPoint {
    let inside = |at: PixelPoint| PixelPoint {
        x: at.x.clamp(half + 1, FRAME_SIZE as i32 - 2 - half),
        y: at.y.clamp(half + 1, FRAME_SIZE as i32 - 2 - half),
    };
    // The eyes of every face layout, wide and low ones included, lie in this box.
    let clear = |at: PixelPoint| {
        (at.x - face.x).abs() > 6 + half || at.y + half < face.y - 4 || at.y - half > face.y + 3
    };
    let moved = |(dx, dy): (i32, i32)| {
        inside(PixelPoint {
            x: hands.x + dx,
            y: hands.y + dy,
        })
    };
    // Forward, down or back along the body before up over the head, which reads as balancing it
    // there rather than holding it.
    (0..FRAME_SIZE as i32)
        .flat_map(|step| [(step, 0), (0, step), (-step, 0)].map(moved))
        .chain((1..FRAME_SIZE as i32).map(|step| moved((0, -step))))
        .find(|&at| clear(at))
        .unwrap_or_else(|| inside(hands))
}

/// How far a find or a village prop held up reaches either side of its middle, in art pixels:
/// the drawing inside its 16-pixel cell, not the cell.
pub const HELD_UP_REACH: i32 = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackMode {
    Loop,
    Hold,
}

/// One animated body clip baked into a creature atlas: an action's own motion, or a gesture pose
/// shown over whatever the creature is doing while its attention asks for one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BodyClip {
    Action(ActionKind),
    Gesture(Gesture),
}

impl From<ActionKind> for BodyClip {
    fn from(action: ActionKind) -> Self {
        Self::Action(action)
    }
}

impl From<Gesture> for BodyClip {
    fn from(gesture: Gesture) -> Self {
        Self::Gesture(gesture)
    }
}

impl BodyClip {
    /// What the creature's body shows right now. A gesture stands in for the action's clip only
    /// while the runtime attention pose carries one; the action still moves and places it.
    pub fn for_creature(creature: &Creature) -> Self {
        creature
            .state
            .attention
            .and_then(|pose| pose.gesture)
            .map_or(Self::Action(creature.state.action), Self::Gesture)
    }

    /// Every clip with frames of its own, in atlas order: the body actions, then the gestures.
    pub fn baked() -> impl Iterator<Item = Self> {
        ActionKind::BODY_CLIPS
            .into_iter()
            .map(Self::Action)
            .chain(Gesture::ALL.into_iter().map(Self::Gesture))
    }

    /// The clip whose frames are actually drawn, after actions that share a body are folded.
    pub const fn body(self) -> Self {
        match self {
            Self::Action(action) => Self::Action(AnimationSpec::body_action(action)),
            gesture => gesture,
        }
    }

    /// Whether the clip's frames have the face drawn into them, so that nothing draws a face
    /// over them: a squeeze, whose face is pinched narrower with its body; a walk or a run
    /// turned side-on or away, which shows half a face or none; and a climb and the mantle it
    /// tops out with, side-on to the wall or with its back to the screen.
    pub const fn face_in_frame(self) -> bool {
        matches!(
            self.body(),
            Self::Action(ActionKind::SqueezeWindow | ActionKind::ClimbWindow)
                | Self::Gesture(Gesture::Mantle | Gesture::Scale | Gesture::Crest)
        ) || modular::turned_clip(self).is_some()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct AnimationSpec {
    pub frames: u8,
    pub fps: u8,
    pub playback: PlaybackMode,
}

impl AnimationSpec {
    pub fn for_action(action: ActionKind) -> Self {
        let (frames, fps, playback) = match action {
            ActionKind::Traverse | ActionKind::Follow => (6, 10, PlaybackMode::Loop),
            ActionKind::Sprint => (6, 12, PlaybackMode::Loop),
            // Shuffling through a gap: one foot and then the other, three steps a second.
            ActionKind::SqueezeWindow => (2, 6, PlaybackMode::Loop),
            ActionKind::Eat | ActionKind::Drink => (4, 6, PlaybackMode::Loop),
            // One slow breath in four frames, two seconds in and out.
            ActionKind::Sleep => (4, 2, PlaybackMode::Loop),
            // Resting is the longest clip a companion plays, because it is the one it plays
            // most: six frames at three a second is a two-second loop, room enough to settle,
            // shift its weight, look off at something and settle back without any of those four
            // reading as hurried. Six is also what was left — the two spare slots in the atlas's
            // last row — so the longer rest costs a creature no texture at all.
            ActionKind::Idle => (6, 3, PlaybackMode::Loop),
            // Sat down breathing, a breath every two seconds, and every other breath a flick of
            // the tail: eight frames, of which the first breath and the second share all but the
            // flick, so the atlas keeps one cell for each frame alike.
            ActionKind::Perch | ActionKind::Homebound => (8, 2, PlaybackMode::Loop),
            ActionKind::RideWindow => (4, 4, PlaybackMode::Loop),
            // A stroke with each hand — reach, pull, settle — at the rate the world raises the
            // body by (see `formiga_core::CLIMB_FRAMES_PER_SECOND`), so it rises on the pulls.
            ActionKind::ClimbWindow => (
                2 * formiga_core::CLIMB_STROKE_FRAMES,
                formiga_core::CLIMB_FRAMES_PER_SECOND,
                PlaybackMode::Loop,
            ),
            ActionKind::Dangle => (4, 3, PlaybackMode::Loop),
            ActionKind::InspectScreen => (4, 4, PlaybackMode::Loop),
            ActionKind::PresentDiscovery => (4, 2, PlaybackMode::Hold),
            // Carried: hanging still from the hand, swaying a pixel and back each second. The
            // pairs of frames are alike, so it takes two cells of the atlas.
            ActionKind::Dragged => (4, 4, PlaybackMode::Loop),
            // Down, and played once: squashed on the touch, drawn back up, a little past, and
            // standing, held there for whatever comes next.
            ActionKind::Landing => (4, 8, PlaybackMode::Hold),
            // Balled up, and the same ball turned a little: a tumble three times a second for as
            // long as it is in the air.
            ActionKind::Tossed => (2, 6, PlaybackMode::Loop),
            _ => (4, 8, PlaybackMode::Loop),
        };
        Self {
            frames,
            fps,
            playback,
        }
    }

    /// Frames and timing for any baked clip. Gestures loop: they are held for as long as the
    /// moment lasts, and the attention system decides when that is.
    pub fn for_clip(clip: impl Into<BodyClip>) -> Self {
        let gesture = match clip.into() {
            BodyClip::Action(action) => return Self::for_action(action),
            BodyClip::Gesture(gesture) => gesture,
        };
        let (frames, fps) = match gesture {
            Gesture::Cheer => (4, 8),
            Gesture::Gasp => (2, 6),
            Gesture::Cover => (2, 3),
            Gesture::Worry => (4, 4),
            Gesture::Crouch => (2, 3),
            Gesture::Heave => (4, 5),
            Gesture::Balance => (4, 5),
            Gesture::Reach => (2, 4),
            Gesture::Bop => (4, 6),
            // Held interest, not a beat: six frames at three a second is a two-second breath,
            // slow enough that the tilt and the ear twitch read as one creature paying attention
            // rather than as a body doing something.
            Gesture::Watch => (6, 3),
            // One long breath: a second to get all the way up, then held at the top.
            Gesture::Stretch => (4, 3),
            // In, up, held, and down again, in a little under two seconds.
            Gesture::Yawn => (4, 2),
            // A hmph, and again.
            Gesture::Huff => (2, 3),
            // Going, going, gone: played once and held at the bottom.
            Gesture::Swoon => (3, 3),
            // Bouncing on the spot.
            Gesture::Beg => (2, 4),
            // A flourish, held a beat, and again.
            Gesture::Strut => (2, 3),
            // Covered, then a peek.
            Gesture::Peek => (2, 2),
            // Tap, tap.
            Gesture::Stomp => (2, 4),
            // Feet swinging, slowly: a whole swing back and forth is a second and a third.
            Gesture::Sit => (4, 3),
            // Push, and push: one paw and then the other.
            Gesture::Scoot => (4, 6),
            // Up to the cheek, a rub down it, up again, and a lick of the paw: a second a wash.
            Gesture::Groom => (4, 4),
            // Side to side and back, fast: a shake is over in under a second.
            Gesture::Shake => (4, 10),
            // Sniff, sniff.
            Gesture::Sniff => (4, 5),
            // Breathing, as asleep in a curl: one slow breath in four frames.
            Gesture::Sprawl | Gesture::Loaf => (4, 2),
            // Strides, counted from the ground covered like any walk's.
            Gesture::Skip | Gesture::Trudge => (6, 10),
            // A slow tip of the can, and back.
            Gesture::Pour => (4, 3),
            // Down, grip, tug, up.
            Gesture::Pluck => (4, 4),
            // One paw and the other, busily.
            Gesture::Tend => (4, 5),
            // Pressed down and pushing up, twice a second.
            Gesture::Bask => (4, 4),
            // Quick little bites, two a second.
            Gesture::Nibble => (4, 8),
            // In, a big bite, and back.
            Gesture::Chomp => (4, 5),
            // Munch, munch.
            Gesture::Chew => (2, 4),
            // Head back, mouth open, and down it goes.
            Gesture::Gulp => (4, 6),
            // Hang, pull up, chest over, push up, stand: the pull-up is the first two frames, the
            // haul the next two and the step in the last, at the rate the world times them by.
            // The same beats with its back to the screen.
            Gesture::Mantle | Gesture::Crest => (
                formiga_core::MANTLE_PULL_FRAMES + formiga_core::MANTLE_HAUL_FRAMES + 1,
                formiga_core::MANTLE_FRAMES_PER_SECOND,
            ),
            // A climb's strokes seen from behind, at the climb's own rate.
            Gesture::Scale => (
                2 * formiga_core::CLIMB_STROKE_FRAMES,
                formiga_core::CLIMB_FRAMES_PER_SECOND,
            ),
            // Sprung up, tucked over the top, opened out coming down and feet put down to land: a
            // hop picks the frame by how far across it is.
            Gesture::Leap => (4, 4),
            // Strides turned to the way they go, counted from the ground covered like any
            // walk's or run's.
            Gesture::Stride | Gesture::Depart => (6, 10),
            Gesture::Dash => (6, 12),
        };
        Self {
            frames,
            fps,
            // A stretch, a yawn, a swoon and a mantle are done once, from the moment they start,
            // and held at their last frame until they are let go; every other gesture loops for
            // as long as the moment asks for it.
            playback: if matches!(
                gesture,
                Gesture::Stretch
                    | Gesture::Yawn
                    | Gesture::Swoon
                    | Gesture::Mantle
                    | Gesture::Crest
            ) {
                PlaybackMode::Hold
            } else {
                PlaybackMode::Loop
            },
        }
    }

    /// The frame a clip holds still on with reduced motion, the moment that says best what it is
    /// doing: the first for nearly every clip, play among them, whose first frame has the toy at
    /// the paw already. Eating holds the snack up at the mouth with a bite out of it rather than
    /// away from the face before the first bite, drinking the cup tipped to the mouth rather than
    /// held down, and a mantle the push up, which says what it is doing better than any other
    /// moment of it. A climb holds its first frame, the catch, with both paws on the wall, one
    /// above the other. Under reduced motion every frame of a clip is drawn as this one, so the
    /// atlas bakes the clip as one cell of it.
    pub fn still_frame(clip: impl Into<BodyClip>) -> u8 {
        match clip.into() {
            BodyClip::Action(ActionKind::Eat) => 1,
            BodyClip::Action(ActionKind::Drink) => 2,
            BodyClip::Gesture(Gesture::Mantle | Gesture::Crest) => {
                formiga_core::MANTLE_PULL_FRAMES + 1
            }
            _ => 0,
        }
    }

    pub const fn body_action(action: ActionKind) -> ActionKind {
        match action {
            ActionKind::PetReaction => ActionKind::Greet,
            other => other,
        }
    }

    /// The frame shown `elapsed` seconds into the clip. Frames are counted in `u32`, as
    /// [`MotionSignature::frame`] counts them: counted in `u8`, the count stopped at 255, so a
    /// loop asked for after 255 frames (85 seconds of a 3 fps idle) stood still on one frame.
    pub fn frame_at(self, elapsed: f32) -> u8 {
        let raw = (elapsed.max(0.0) * f32::from(self.fps)) as u32;
        let frame = match self.playback {
            PlaybackMode::Loop => raw % u32::from(self.frames),
            PlaybackMode::Hold => raw.min(u32::from(self.frames) - 1),
        };
        frame as u8
    }
}

/// How much quicker a mini rests and gestures than the adult it would be: a small body does
/// the same things lighter and faster, as its walk already patters on its shorter stride.
pub const MINI_PACE: f32 = 1.15;

/// Stable per-creature timing. The same creature always walks, rests, greets, and recovers with
/// its own cadence and phase, from data that already exists: its identity, its personality and
/// whether it is a mini. Nothing here is stored, no frame is added, and an adult's one-shot clips
/// keep their exact timing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionSignature {
    tempo: [f32; 4],
    /// How much quicker than an adult it rests and gestures: [`MINI_PACE`] for a mini, 1 for an
    /// adult. Its walk is left alone, since its steps are already counted from its own stride.
    pace: f32,
    phase: [u8; 4],
    /// Where its own run of rests comes from: which beats it does between settles, and how long
    /// it holds still in between.
    rest_seed: u64,
    /// How calm and patient it is, from 0 to 1: a calm companion holds still longer between
    /// shifts of its weight.
    calm: f32,
    /// How curious it is, from 0 to 1: a curious one looks about more often when it rests.
    curiosity: f32,
    /// How energetic it is, from 0 to 1: a lively one shakes itself off more than it washes.
    energy: f32,
    /// How playful it is, from 0 to 1: a playful one skips more of its walks.
    playful: f32,
    /// How trusting it is, from 0 to 1: a trusting one sleeps sprawled out more often than a
    /// wary one, which dozes sitting up.
    trusting: f32,
}

/// One moment of a companion's rest: holding still on its settle, one of the authored beats of
/// the rest, or something it does with itself — a wash, a shake, a sniff of the air — and the
/// frame of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RestMoment {
    Settle,
    Beat(u8),
    Own(Gesture, u8),
}

/// Walking, resting, greeting, and recovery share one small vocabulary of timings. Gestures are
/// expressive, so they keep the creature's greeting tempo.
fn motion_group(clip: BodyClip) -> usize {
    let action = match clip {
        BodyClip::Action(action) => action,
        BodyClip::Gesture(_) => return 2,
    };
    match action {
        ActionKind::Traverse
        | ActionKind::Follow
        | ActionKind::Sprint
        | ActionKind::SqueezeWindow
        | ActionKind::Homebound => 0,
        ActionKind::Idle | ActionKind::Perch | ActionKind::RideWindow | ActionKind::Sleep => 1,
        ActionKind::Greet
        | ActionKind::SocialPlay
        | ActionKind::SoloPlay
        | ActionKind::PetReaction => 2,
        _ => 3,
    }
}

impl MotionSignature {
    pub fn for_creature(creature: &Creature) -> Self {
        // One stable stream per identity, mixed with traits the creature already has.
        let mut state = creature.id ^ 0x9e37_79b9_7f4a_7c15;
        let mut next = move || {
            state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = state;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            z ^ (z >> 31)
        };
        let unit = |value: u64| (value & 0xff) as f32 / 255.0;
        let personality = &creature.personality;
        let tempo = [
            0.85 + personality.activity * 0.3 + unit(next()) * 0.1,
            0.8 + unit(next()) * 0.25 + personality.activity * 0.1,
            0.9 + personality.playfulness * 0.3 + unit(next()) * 0.1,
            0.9 + unit(next()) * 0.2,
        ];
        let phase = std::array::from_fn(|_| (next() & 0x7) as u8);
        let rest_seed = next();
        let axes = creature.temperament().axes;
        Self {
            tempo,
            pace: if creature.role.is_adult() {
                1.0
            } else {
                MINI_PACE
            },
            phase,
            rest_seed,
            calm: (1.0 - (axes.energy + axes.impulsiveness) / 2.0).clamp(0.0, 1.0),
            curiosity: axes.curiosity.clamp(0.0, 1.0),
            energy: axes.energy.clamp(0.0, 1.0),
            playful: axes.playfulness.clamp(0.0, 1.0),
            trusting: (1.0 - axes.suspicion).clamp(0.0, 1.0),
        }
    }

    /// How fast `clip` plays for this creature, in frames a second: the clip's own rate at its
    /// tempo for that kind of clip, and for a mini's rests and gestures a little quicker still.
    /// A walk's steps are counted from the ground it covers instead (see [`Self::stride_frame`]).
    pub fn rate(self, clip: impl Into<BodyClip>) -> f32 {
        let clip = clip.into();
        let group = motion_group(clip);
        self.tempo[group] * self.group_pace(group) * f32::from(AnimationSpec::for_clip(clip).fps)
    }

    /// The mini's quickening for a group of clips: rests (1) and gestures (2) only.
    fn group_pace(self, group: usize) -> f32 {
        if matches!(group, 1 | 2) {
            self.pace
        } else {
            1.0
        }
    }

    /// A fraction from 0 to 1 out of its own stream, for `salt` and `index`.
    fn roll(self, salt: u64, index: u64) -> f32 {
        let mixed =
            face::mix_u64(self.rest_seed ^ salt ^ index.wrapping_mul(0x9e37_79b9_7f4a_7c15));
        (mixed & 0xffff) as f32 / 65_535.0
    }

    /// Which of the things a companion does with itself it does now, from a fraction: washing
    /// more the calmer it is, shaking itself off more the livelier, and sniffing the air more
    /// the more curious.
    fn fidget(self, pick: f32) -> Gesture {
        let groom = 0.35 + 0.4 * self.calm;
        let shake = 0.15 + 0.4 * self.energy;
        let sniff = 0.2 + 0.5 * self.curiosity;
        let at = pick * (groom + shake + sniff);
        if at < groom {
            Gesture::Groom
        } else if at < groom + shake {
            Gesture::Shake
        } else {
            Gesture::Sniff
        }
    }

    /// How long one of its own moments lasts, in seconds: a wash twice over, three times for a
    /// calm companion; a shake twice; two sniffs.
    fn fidget_secs(self, gesture: Gesture) -> f32 {
        let spec = AnimationSpec::for_clip(gesture);
        let loops = match gesture {
            Gesture::Groom if self.calm > 0.6 => 3.0,
            _ => 2.0,
        };
        loops * f32::from(spec.frames) / (f32::from(spec.fps) * self.pace)
    }

    /// The frame of a walk or a run its feet have reached, `stride` walking frames along: the
    /// count the world keeps from how far the creature has actually gone, so its steps keep up
    /// with the ground going by under it.
    pub fn stride_frame(self, stride: f32) -> u8 {
        ((stride.max(0.0) as u32).wrapping_add(u32::from(self.phase[0])) % 6) as u8
    }

    /// The frame of the authored rest loop it shows `elapsed` seconds after it came to rest:
    /// [`Self::rest_moment`] without anything of its own, the settle drawn for any stillness.
    pub fn rest_frame(self, elapsed: f32) -> u8 {
        match self.rest_moment(elapsed, false) {
            RestMoment::Beat(beat) => beat,
            RestMoment::Settle | RestMoment::Own(..) => 0,
        }
    }

    /// What it is doing with its rest `elapsed` seconds after it came to rest.
    ///
    /// The six authored beats of resting are not played round and round. A companion comes to
    /// rest with a settle onto one foot, and then holds still on the plain settle for a while —
    /// longer the calmer it is — before it does something: shifts its weight over and back,
    /// looks off to one side and back, plays the whole of the authored loop, or, where `fidgets`
    /// allows, something of its own — washes its face, shakes itself off, or sniffs the air, as
    /// its temperament leans. Which, and how long each stillness lasts, come from its own stream,
    /// so the same companion rests the same way every time it is shown and no two rest in step.
    pub fn rest_moment(self, elapsed: f32, fidgets: bool) -> RestMoment {
        let rate = self.rate(ActionKind::Idle);
        // A rest this long starts over: the run is irregular, so nobody can see where.
        const ROUND_SECS: f32 = 300.0;
        let mut left = elapsed.max(0.0) % ROUND_SECS;
        let mut run = 0_u64;
        loop {
            let roll = face::mix_u64(self.rest_seed ^ run.wrapping_mul(0x9e37_79b9_7f4a_7c15));
            let pick = (roll & 0xff) as f32 / 255.0;
            let own = run > 0 && fidgets && ((roll >> 16) & 0xff) as f32 / 255.0 < 0.3;
            if own {
                let gesture = self.fidget(((roll >> 24) & 0xff) as f32 / 255.0);
                let secs = self.fidget_secs(gesture);
                if left < secs {
                    let spec = AnimationSpec::for_clip(gesture);
                    let frame =
                        (left * f32::from(spec.fps) * self.pace) as u32 % u32::from(spec.frames);
                    return RestMoment::Own(gesture, frame as u8);
                }
                left -= secs;
            } else {
                let beats: &[u8] = if run == 0 {
                    // Coming to rest: a settle onto the foot, before the first stillness.
                    &[1]
                } else if pick < 0.25 + 0.3 * self.curiosity {
                    // A look off to the side, and back.
                    &[5, 3, 4, 3, 5]
                } else if pick < 0.5 + 0.3 * self.curiosity {
                    // Weight over onto the other foot, and back.
                    &[1, 2, 1]
                } else {
                    &[1, 2, 3, 4, 5]
                };
                let secs = beats.len() as f32 / rate;
                if left < secs {
                    return RestMoment::Beat(beats[((left * rate) as usize).min(beats.len() - 1)]);
                }
                left -= secs;
            }
            // Still, on the plain settle, for a third of a second to about three and a half.
            let shortest = 1 + (self.calm * 3.0).round() as u64;
            let longest = shortest + 3 + (self.calm * 3.0).round() as u64;
            let hold = (shortest + (roll >> 8) % (longest - shortest + 1)) as f32 / rate;
            if left < hold {
                return RestMoment::Settle;
            }
            left -= hold;
            run += 1;
        }
    }

    /// How it lies `into` seconds into a nap that began at `began` on its clock and lasts
    /// `length`: curled up, sprawled out, or loafed sitting up — a trusting companion sprawls
    /// more and a wary one dozes sitting up — and, in a long nap, now and then turned over into
    /// another way partway through (see [`MotionSignature::nap_turn`]).
    pub fn nap_pose(self, began: f32, into: f32, length: f32, turns: bool) -> Option<Gesture> {
        match self.nap_turn(began, length, turns) {
            Some(turn) if into >= turn.at => turn.to,
            _ => self.nap_way(began),
        }
    }

    /// The way a nap that began at `began` is first lain in: `None` for curled up.
    fn nap_way(self, began: f32) -> Option<Gesture> {
        self.nap_way_from(self.roll(0x6e61_7031, (began * 4.0).max(0.0) as u64))
    }

    fn nap_way_from(self, pick: f32) -> Option<Gesture> {
        let sprawl = 0.15 + 0.35 * self.trusting;
        let loaf = 0.1 + 0.3 * (1.0 - self.trusting);
        if pick < sprawl {
            Some(Gesture::Sprawl)
        } else if pick < sprawl + loaf {
            Some(Gesture::Loaf)
        } else {
            None
        }
    }

    /// Whether a nap that began at `began` and lasts `length` turns over partway through, and if
    /// so when, from which way and into which. Only a long nap does, never with motion reduced
    /// (`turns` false), and always into a different way from the one it began in.
    pub fn nap_turn(self, began: f32, length: f32, turns: bool) -> Option<NapTurn> {
        let nap = (began * 4.0).max(0.0) as u64;
        if !turns || length <= 25.0 || self.roll(0x6e61_7033, nap) >= 0.45 {
            return None;
        }
        let from = self.nap_way(began);
        let mut pick = self.roll(0x6e61_7034, nap);
        for _ in 0..4 {
            let to = self.nap_way_from(pick);
            if to != from {
                return Some(NapTurn {
                    at: length * (0.4 + 0.25 * self.roll(0x6e61_7032, nap)),
                    from,
                    to,
                });
            }
            pick = (pick + 0.37) % 1.0;
        }
        None
    }

    /// The mood a walk is taken in, if it has one: a trudge when the companion is tired or on
    /// its way to bed, and otherwise, on some of the walks a contented companion takes — more of
    /// a playful one's — a skip. `began` is when on its clock this walk set off, so the whole of
    /// one walk is taken the same way.
    pub fn walk_mood(self, creature: &Creature, began: f32, eager: bool) -> Option<Gesture> {
        let state = &creature.state;
        let drives = &state.drives;
        if state.walking_to_sleep() || drives.sleep_pressure > 0.75 || drives.energy < 0.22 {
            return Some(Gesture::Trudge);
        }
        let content = drives.comfort > 0.5 && drives.boredom < 0.6 && drives.arousal < 0.8;
        let chance = 0.04 + 0.3 * self.playful + if eager { 0.25 } else { 0.0 };
        (content && self.roll(0x736b_6970, (began * 4.0).max(0.0) as u64) < chance)
            .then_some(Gesture::Skip)
    }

    /// The body frame this creature shows, in place of the shared `AnimationSpec::frame_at`.
    pub fn frame(self, clip: impl Into<BodyClip>, elapsed: f32) -> u8 {
        let clip = clip.into();
        let spec = AnimationSpec::for_clip(clip);
        // A climb and the mantle it tops out with keep the world's beat rather than their own: the
        // body is raised on the pull frames and hauled over on the mantle's, counted from the
        // start at the clip's own rate, which a mini's quicker pace would run ahead of.
        if matches!(
            clip,
            BodyClip::Action(ActionKind::ClimbWindow)
                | BodyClip::Gesture(Gesture::Mantle | Gesture::Scale | Gesture::Crest)
        ) {
            return spec.frame_at(elapsed);
        }
        let group = motion_group(clip);
        if spec.playback == PlaybackMode::Hold {
            // Played once at its own rate, a mini's a little quicker.
            return spec.frame_at(elapsed * self.group_pace(group));
        }
        // Multiplied in this order so an adult's frames come out exactly as they always have.
        let advanced =
            elapsed.max(0.0) * self.tempo[group] * self.group_pace(group) * f32::from(spec.fps);
        ((advanced as u32).wrapping_add(u32::from(self.phase[group])) % u32::from(spec.frames))
            as u8
    }
}

/// What a creature's body shows this frame, with its own ways of doing things laid over the
/// action: which clip, which frame of it, and which way it faces. The overlay, the hit mask and
/// the review sheets all draw this, so a twirl or a stretch looks, and is grabbed, the same
/// everywhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BodyPresentation {
    pub clip: BodyClip,
    pub frame: u8,
    pub facing_right: bool,
}

/// A twirl turns the creature round twice a second, with its hop.
const TWIRL_TURN_SECS: f32 = 0.25;
/// Circling before a nap turns it round a little slower, stepping as it goes.
const CIRCLE_TURN_SECS: f32 = 0.4;

impl BodyPresentation {
    pub fn for_creature(creature: &Creature) -> Self {
        if let Some(body) = air::pose(creature) {
            return body;
        }
        let mut body = Self::facing(creature);
        // A climb made with its back to the screen, and its mantle, are clips of their own, on
        // the same frames at the same rate (see `formiga_core::climbs_away`).
        if creature.state.presence.turn == formiga_core::Turn::Back
            && modular::can_turn(&creature.appearance)
        {
            body.clip = match body.clip {
                BodyClip::Action(ActionKind::ClimbWindow) => BodyClip::Gesture(Gesture::Scale),
                BodyClip::Gesture(Gesture::Mantle) => BodyClip::Gesture(Gesture::Crest),
                clip => clip,
            };
        }
        body
    }

    /// What it shows before a climb is turned away from the screen.
    fn facing(creature: &Creature) -> Self {
        let state = &creature.state;
        let motion = MotionSignature::for_creature(creature);
        let shown = |clip: BodyClip, elapsed: f32| Self {
            clip,
            frame: motion.frame(clip, elapsed),
            facing_right: state.facing_right,
        };
        if let Some(gesture) = state.attention.and_then(|pose| pose.gesture) {
            if gesture != Gesture::Cheer {
                return shown(BodyClip::Gesture(gesture), state.action_elapsed);
            }
            // Celebrating is done the creature's own way.
            let celebration = Celebration::for_creature(creature);
            let mut body = shown(
                BodyClip::Gesture(celebration.gesture()),
                state.action_elapsed,
            );
            if celebration == Celebration::Twirl {
                body.facing_right ^= turned(state.action_elapsed, TWIRL_TURN_SECS);
            }
            return body;
        }
        // A hop is one action from the crouch to the touchdown; how far through it is decides the
        // pose.
        if let Some(body) = Self::hopping(creature, motion) {
            return body;
        }
        // A small moment of its own comes next: a yawn, a start, a turn at the garden.
        if let Some(beat) = state.beat
            && let Some((clip, into)) = beats::beat_pose(beat)
        {
            return shown(clip, into);
        }
        // Looking food over as a habit is the meal's own opening look, held as long as the habit
        // takes (see `Meal::look_over_until`), so a meal under way draws itself.
        let flourish = flourish_shown(creature).filter(|(habit, _, _)| {
            *habit != Habit::LooksFoodOver || meals::meal_shown(creature).is_none()
        });
        let Some((habit, action, into)) = flourish else {
            // Wriggling over in its sleep: the breaths come quicker, a squirm rather than a slide.
            if state.action == ActionKind::Sleep
                && state.nudge == Some(formiga_core::SleepNudge::Wriggling)
            {
                return shown(
                    BodyClip::Action(ActionKind::Sleep),
                    state.action_elapsed * WRIGGLE_RATE,
                );
            }
            // Startled by a window: drawn down into a crouch for a moment, the anticipation,
            // before the scramble. The crouch is the gesture's own frame, so it costs no frame.
            if state.action == ActionKind::ReactToWindow
                && !state.presence.reduced
                && state.action_elapsed < STARTLE_GATHER_SECS
            {
                return Self {
                    clip: BodyClip::Gesture(Gesture::Crouch),
                    frame: STARTLE_CROUCH_FRAME,
                    facing_right: state.facing_right,
                };
            }
            // Getting down to sleep rather than dropping into it: a crouch for a moment first.
            if state.action == ActionKind::Sleep
                && !state.walking_to_sleep()
                && state.action_elapsed < LIE_DOWN_SECS
            {
                return shown(BodyClip::Gesture(Gesture::Crouch), state.action_elapsed);
            }
            let body = Self::footing(creature, motion);
            // At play: each move of the game in its own pose. With motion reduced it keeps the
            // calm hold play has always had, and the thing stays in its paws (see `play`).
            if body.clip == BodyClip::Action(ActionKind::SoloPlay)
                && !state.presence.reduced
                && let Some(pose) = play::play_shown(creature).and_then(play::play_pose)
            {
                return match pose {
                    meals::MealPose::Playing(clip, into) => shown(clip, into),
                    meals::MealPose::Held(clip, frame) => Self {
                        clip,
                        frame,
                        facing_right: state.facing_right,
                    },
                };
            }
            // Settled down to a meal: each step of it in its own pose.
            if body.clip == BodyClip::Action(ActionKind::Eat)
                && let Some(meal) = meals::meal_shown(creature)
            {
                return match meals::meal_pose(meal) {
                    meals::MealPose::Playing(clip, into) => shown(clip, into),
                    meals::MealPose::Held(clip, frame) => Self {
                        clip,
                        frame,
                        facing_right: state.facing_right,
                    },
                };
            }
            return body;
        };
        match habit {
            // The snack or the drink held up in front before the first bite or sip: the opening
            // frame of the meal, kept while the creature looks it over.
            Habit::LooksFoodOver => Self {
                clip: BodyClip::Action(action),
                frame: 0,
                facing_right: state.facing_right,
            },
            Habit::StretchesBeforeNaps => shown(BodyClip::Gesture(Gesture::Stretch), into),
            // Stepping round on the spot, turning as it goes.
            Habit::CirclesBeforeNaps => {
                let mut body = shown(BodyClip::Action(ActionKind::Traverse), into);
                body.facing_right ^= turned(into, CIRCLE_TURN_SECS);
                body
            }
            Habit::WavesHello => shown(BodyClip::Gesture(Gesture::Reach), into),
            Habit::PlayBows => shown(BodyClip::Gesture(Gesture::Crouch), into),
        }
    }

    /// A hop as the world last saw it (see [`formiga_core::HopMoment`]): crouched to spring, then
    /// up in the air — the leap's four frames taken in turn as it goes across — and once
    /// down, the landing played through from the touch to standing, as long as it stands there.
    fn hopping(creature: &Creature, motion: MotionSignature) -> Option<Self> {
        let state = &creature.state;
        let shown = |clip: BodyClip, frame: u8| Self {
            clip,
            frame,
            facing_right: state.facing_right,
        };
        let hopping = state.action == ActionKind::Landing;
        match state.presence.hop? {
            HopMoment::Gather(into) if hopping => Some(shown(
                BodyClip::Gesture(Gesture::Crouch),
                motion.frame(Gesture::Crouch, into),
            )),
            HopMoment::Flight(across) if hopping => Some(shown(
                BodyClip::Gesture(Gesture::Leap),
                pose::leap_frame(across),
            )),
            HopMoment::Down(since) => {
                let landing = AnimationSpec::for_action(ActionKind::Landing);
                let standing = !state.presence.stepping
                    && !state.indoors
                    && matches!(
                        state.action,
                        ActionKind::Idle
                            | ActionKind::Perch
                            | ActionKind::Homebound
                            | ActionKind::InspectScreen
                            | ActionKind::Landing
                    );
                (standing && since * f32::from(landing.fps) < f32::from(landing.frames)).then(
                    || {
                        shown(
                            BodyClip::Action(ActionKind::Landing),
                            landing.frame_at(since),
                        )
                    },
                )
            }
            _ => None,
        }
    }

    /// The action's own clip, drawn to agree with what the creature's feet are actually doing.
    ///
    /// An action says what a creature is about, not always whether it is moving: a walk to a
    /// friend ends on its mark with time left on the walk, and a greeting can still have a few
    /// steps to go. Once the world has measured it (see [`formiga_core::Presence`]), a walk that
    /// is going nowhere is drawn as a rest, and a rest, a greeting, a meal or a look that its feet
    /// are carrying along is drawn as the walk it is, until it gets there. A walk's steps are
    /// counted from the ground it has covered rather than the time it has spent, so its feet
    /// keep pace with it. A creature never measured — on a review sheet, say — is drawn exactly
    /// as its action says.
    fn footing(creature: &Creature, motion: MotionSignature) -> Self {
        let state = &creature.state;
        let presence = state.presence;
        let action = if state.walking_to_sleep() {
            // On its way to bed it walks there, and lies down when it arrives.
            ActionKind::Traverse
        } else {
            state.action
        };
        let body = |clip: BodyClip, frame: u8| Self {
            clip,
            frame,
            facing_right: state.facing_right,
        };
        if !presence.measured() {
            return body(
                BodyClip::Action(action),
                motion.frame(BodyClip::Action(action), state.action_elapsed),
            );
        }
        // Slipping through a gap it stays pinched, stopped or not, and shuffles a foot each
        // stride of ground it covers.
        if action == ActionKind::SqueezeWindow {
            let clip = BodyClip::Action(action);
            let frame = if presence.stepping {
                motion.stride_frame(presence.stride) % AnimationSpec::for_clip(clip).frames
            } else {
                motion.frame(clip, state.action_elapsed)
            };
            return body(clip, frame);
        }
        let walking = matches!(
            AnimationSpec::body_action(action),
            ActionKind::Traverse | ActionKind::Follow | ActionKind::Sprint
        );
        let planted = matches!(
            action,
            ActionKind::Idle
                | ActionKind::Greet
                | ActionKind::Eat
                | ActionKind::Drink
                | ActionKind::InspectScreen
                | ActionKind::InvestigateCursor
                | ActionKind::Homebound
                | ActionKind::Perch
        );
        if presence.stepping && (walking || planted) {
            let walk = if walking {
                action
            } else {
                ActionKind::Traverse
            };
            let frame = motion.stride_frame(presence.stride);
            // Going along, it is seen from the side; going back into the village, from behind.
            // Coming forward it faces the screen, as it does standing.
            if modular::walks_turned(&creature.appearance) && !presence.reduced {
                let turned = match presence.turn {
                    formiga_core::Turn::Side if walk == ActionKind::Sprint => Some(Gesture::Dash),
                    formiga_core::Turn::Side => Some(Gesture::Stride),
                    formiga_core::Turn::Back => Some(Gesture::Depart),
                    formiga_core::Turn::Front => None,
                };
                if let Some(turned) = turned {
                    return body(BodyClip::Gesture(turned), frame);
                }
            }
            // A plain walk can be taken in a mood; a run, a squeeze and a bob along a ledge
            // cannot. A greeting walking over is eager about it.
            let mood = matches!(walk, ActionKind::Traverse | ActionKind::Follow)
                .then(|| {
                    motion.walk_mood(
                        creature,
                        presence.clock - presence.since,
                        action == ActionKind::Greet,
                    )
                })
                .flatten();
            return match mood {
                Some(mood) => body(BodyClip::Gesture(mood), frame),
                None => body(BodyClip::Action(walk), frame),
            };
        }
        let resting = walking || matches!(action, ActionKind::Idle | ActionKind::Homebound);
        // Just up from a nap, or just set down: a stretch or a shake before anything else.
        // A hop it meant to take ends in its landing, with nothing to shake off.
        if resting
            && !presence.reduced
            && !matches!(presence.hop, Some(HopMoment::Down(_)))
            && let Some((was, ago)) = presence.after
            && let Some((gesture, lasts)) = motion.after_moment(was)
            && ago < lasts
        {
            return body(BodyClip::Gesture(gesture), motion.frame(gesture, ago));
        }
        if action == ActionKind::Sleep && state.nudge.is_none() {
            let into = state.action_elapsed;
            let began = presence.clock - into;
            // Turning over: a stir, a crouch, and down the other way, the stir's breaths quick.
            if let Some(turn) = motion.nap_turn(began, state.action_duration, !presence.reduced)
                && (turn.at..turn.at + NAP_TURN_SECS).contains(&into)
            {
                let since = into - turn.at;
                let lying = |way: Option<Gesture>, clock: f32| {
                    let clip = way.map_or(BodyClip::Action(ActionKind::Sleep), BodyClip::Gesture);
                    body(clip, motion.frame(clip, clock * WRIGGLE_RATE))
                };
                return if since < TURN_STIR_SECS {
                    lying(turn.from, since)
                } else if since < TURN_STIR_SECS + TURN_GATHER_SECS {
                    body(
                        BodyClip::Gesture(Gesture::Crouch),
                        motion.frame(Gesture::Crouch, since - TURN_STIR_SECS),
                    )
                } else {
                    lying(turn.to, since)
                };
            }
            if let Some(way) = motion.nap_pose(
                presence.clock - into,
                into,
                state.action_duration,
                !presence.reduced,
            ) {
                return body(BodyClip::Gesture(way), motion.frame(way, into));
            }
        }
        // Being petted leans into the hand rather than waving at it, unless it is a grump, which
        // huffs at it as its bubble grumbles.
        if action == ActionKind::PetReaction {
            let gesture = if creature.grumbles_when_petted() {
                Gesture::Huff
            } else {
                Gesture::Bask
            };
            return body(
                BodyClip::Gesture(gesture),
                motion.frame(gesture, state.action_elapsed),
            );
        }
        if resting {
            // At rest since it stopped, or since the rest began, whichever came later.
            let rested = if walking {
                presence.since
            } else {
                state.action_elapsed.min(presence.since)
            };
            let at_home = action == ActionKind::Homebound;
            return match motion.rest_moment(rested, !presence.reduced) {
                RestMoment::Own(gesture, frame) => body(BodyClip::Gesture(gesture), frame),
                // At home it sits as residents do there, and keeps the settle through the beats.
                _ if at_home => body(
                    BodyClip::Action(action),
                    motion.frame(BodyClip::Action(action), state.action_elapsed),
                ),
                RestMoment::Beat(beat) => body(BodyClip::Action(ActionKind::Idle), beat),
                RestMoment::Settle => body(BodyClip::Action(ActionKind::Idle), 0),
            };
        }
        body(
            BodyClip::Action(action),
            motion.frame(BodyClip::Action(action), state.action_elapsed),
        )
    }
}

/// Whether a companion is drawn at its smaller set-back size, standing back in the village with
/// the village out, given whether it was drawn that way last time it was asked (`None` the
/// first time). It changes as soon as it crosses [`formiga_core::SET_BACK_DEPTH`] while it is
/// standing, set down or carried, but while it walks only on a footfall, a foot just down: a
/// companion strolling up or down a path changes size on a planted step, never mid-stride. The
/// overlay draws this size and the grab mask is read at it, so the two always agree.
pub fn shown_set_back(creature: &Creature, village_out: bool, was: Option<bool>) -> bool {
    let wanted = village_out && creature.state.set_back();
    let Some(was) = was.filter(|was| *was != wanted) else {
        return wanted;
    };
    if !creature.state.presence.stepping {
        return wanted;
    }
    let body = BodyPresentation::for_creature(creature);
    let striding = matches!(
        body.clip,
        BodyClip::Action(ActionKind::Traverse | ActionKind::Follow | ActionKind::Sprint)
            | BodyClip::Gesture(
                Gesture::Skip | Gesture::Trudge | Gesture::Stride | Gesture::Dash | Gesture::Depart
            )
    );
    // A skip lands on frames of its own, whatever the body's stride: in between, it is in the air.
    let planted = match body.clip {
        BodyClip::Gesture(Gesture::Skip) => pose::skip_landing(usize::from(body.frame % 6)),
        clip if modular::turned_clip(clip).is_some() => modular::turned_footfall(body.frame),
        _ => footfall_frame(&creature.appearance, body.frame),
    };
    if !striding || planted { wanted } else { was }
}

/// Whether `frame` of a walk is a footfall for this body (see [`shown_set_back`]).
pub fn footfall_frame(genome: &AppearanceGenome, frame: u8) -> bool {
    pose::footfall(genome, usize::from(frame % 6))
}

impl MotionSignature {
    /// What a companion does on stopping `was`, and for how long: up from a nap with a stretch
    /// if it is calm and a shake if it is lively, and a shake on being set down from a hand or
    /// landing from a throw.
    fn after_moment(self, was: ActionKind) -> Option<(Gesture, f32)> {
        match was {
            ActionKind::Sleep if self.calm >= 0.5 => Some((Gesture::Stretch, 1.6)),
            ActionKind::Sleep => Some((Gesture::Shake, 0.8)),
            ActionKind::Dragged | ActionKind::Tossed | ActionKind::Landing => {
                Some((Gesture::Shake, 0.8))
            }
            _ => None,
        }
    }
}

/// How long a companion startled by a window is drawn down into a crouch before it scrambles.
const STARTLE_GATHER_SECS: f32 = 0.15;

/// The frame of `Gesture::Crouch` a startled companion gathers itself in: the lower of the two.
const STARTLE_CROUCH_FRAME: u8 = 1;

/// How long a companion crouches as it gets down to sleep.
const LIE_DOWN_SECS: f32 = 0.45;

/// How many times faster a sleeper's breaths come while it wriggles over in its sleep.
const WRIGGLE_RATE: f32 = 4.0;

/// A long nap turned over partway through: when, `at` seconds in, and from which way into which
/// (`None` for curled up).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NapTurn {
    pub at: f32,
    pub from: Option<Gesture>,
    pub to: Option<Gesture>,
}

/// How a turn over in a nap is shown, rather than one way of lying swapped for another in a
/// frame: a stir where it lies, its breaths quickening, then its weight gathered up in a crouch,
/// and then down into the new way, still stirring a moment before it settles.
const TURN_STIR_SECS: f32 = 0.5;
const TURN_GATHER_SECS: f32 = 0.6;
const TURN_SETTLE_SECS: f32 = 0.5;
pub const NAP_TURN_SECS: f32 = TURN_STIR_SECS + TURN_GATHER_SECS + TURN_SETTLE_SECS;

/// The habit a creature is doing right now, the action it opens and how far into it the creature
/// is. Anything its attention is on comes first, so a flourish never shows under a scene.
fn flourish_shown(creature: &Creature) -> Option<(Habit, ActionKind, f32)> {
    let state = &creature.state;
    if state.attention.is_some() {
        return None;
    }
    let flourish = state.flourish?;
    Some((flourish.habit, flourish.action, flourish.progress(state)?))
}

/// Whether something turning round every `period` seconds faces the other way `elapsed` in.
fn turned(elapsed: f32, period: f32) -> bool {
    (elapsed.max(0.0) / period) as u32 % 2 == 1
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FramePlacement {
    /// Top of the 48x48 body frame relative to the simulation contact point, in art pixels.
    pub origin_y: i32,
}

impl FramePlacement {
    pub fn for_creature(creature: &Creature, resting_baseline: u32) -> Self {
        if let Some(pose) = creature.state.attention {
            let standing = resting_baseline as f32 - FRAME_SIZE as f32;
            Self {
                origin_y: (standing + (-7.0 - standing) * pose.hanging.clamp(0.0, 1.0)).round()
                    as i32,
            }
        } else {
            Self::for_action(creature.state.action, resting_baseline)
        }
    }

    /// Where the frame is drawn for a contact point at `(contact_x, contact_y)`, on a surface with
    /// `unit` of its pixels to an art pixel: centred across on the contact point, as wide as it is
    /// tall (a squeeze through a narrow gap is pinched in its own frames, not drawn narrower). The
    /// overlay places every companion this way, and so does the climb sheet.
    pub fn frame_rect(self, contact_x: f32, contact_y: f32, unit: f32) -> FrameRect {
        let height = FRAME_SIZE as f32 * unit;
        FrameRect {
            centre_x: contact_x,
            top: contact_y + self.origin_y as f32 * unit,
            width: height,
            height,
        }
    }

    pub fn for_action(action: ActionKind, resting_baseline: u32) -> Self {
        Self {
            origin_y: if action == ActionKind::Dangle {
                // Seat the raised hands on the ledge instead of leaving their final pixels just
                // below it. GPU placement and the native interaction proxy share this offset.
                -7
            } else {
                resting_baseline as i32 - FRAME_SIZE as i32
            },
        }
    }
}

/// Where a body frame is drawn, from [`FramePlacement::frame_rect`]: the middle of it across, its
/// top, and its drawn size, in the pixels of whatever it is drawn on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FrameRect {
    pub centre_x: f32,
    pub top: f32,
    pub width: f32,
    pub height: f32,
}

pub struct CreatureRenderer;

/// What a whole-frame render puts in the paws.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Holding {
    /// Whatever the clip holds by default (see [`shows_held_by_default`]).
    AsClip,
    /// This, where the clip holds things.
    Thing(HeldThing),
    /// Nothing.
    Nothing,
}

impl CreatureRenderer {
    pub fn render_frame(
        genome: &AppearanceGenome,
        action: ActionKind,
        frame: u8,
        facing_right: bool,
    ) -> Canvas {
        Self::render_frame_with_options(genome, action, frame, facing_right, false, 0)
    }

    pub fn render_frame_with_options(
        genome: &AppearanceGenome,
        action: ActionKind,
        frame: u8,
        facing_right: bool,
        reduce_motion: bool,
        gaze_x: i8,
    ) -> Canvas {
        let state = FaceRenderState {
            expression: expression_for_action(action),
            eyelids: default_eyelids(action, frame),
            gaze: GazeDirection::new(gaze_x, 0),
        };
        Self::render_composited_frame(genome, action, frame, facing_right, reduce_motion, state)
    }

    /// One frame of how a new face is first shown in the creature studio: out for a walk and
    /// pleased about it, eyes open, and then a wave. Out on the desktop a walk is focused on
    /// where it is going; a first look should show the face at its friendliest.
    pub fn render_studio_frame(genome: &AppearanceGenome, action: ActionKind, frame: u8) -> Canvas {
        let state = FaceRenderState {
            expression: match action {
                ActionKind::Traverse => ExpressionKind::Content,
                action => expression_for_action(action),
            },
            eyelids: EyelidPose::Open,
            gaze: GazeDirection::new(0, 0),
        };
        Self::render_composited_frame(genome, action, frame, true, false, state)
    }

    /// One whole frame of an action with whatever the creature is wearing, looking ahead: how
    /// the colony page shows something being tried on, in each of a few poses.
    pub fn render_dressed_frame(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        action: ActionKind,
        frame: u8,
        facing_right: bool,
    ) -> Canvas {
        let state = FaceRenderState {
            expression: expression_for_action(action),
            eyelids: default_eyelids(action, frame),
            gaze: GazeDirection::new(0, 0),
        };
        Self::render_dressed_composited_frame(
            genome,
            dress,
            action,
            frame,
            facing_right,
            false,
            state,
        )
    }

    /// A piece on its own, as it sits on this creature: every pixel wearing it changes in the
    /// creature's standing frame, cropped to them with a clear pixel all round, so it can be
    /// pictured beside its name at whatever whole-number size a page shows it. `None` when the
    /// piece changes nothing.
    pub fn render_worn_piece(genome: &AppearanceGenome, dress: AccessoryArt) -> Option<Canvas> {
        let bare = Self::render_dressed_frame(genome, None, ActionKind::Idle, 0, true);
        let dressed = Self::render_dressed_frame(genome, Some(dress), ActionKind::Idle, 0, true);
        let mut piece = Canvas::new(dressed.width(), dressed.height());
        for y in 0..dressed.height() as i32 {
            for x in 0..dressed.width() as i32 {
                let pixel = dressed.get(x, y);
                if pixel.a > 0 && pixel != bare.get(x, y) {
                    piece.set(x, y, pixel);
                }
            }
        }
        let (left, top, right, bottom) = piece.alpha_bounds()?;
        let mut cropped = Canvas::new(right - left + 3, bottom - top + 3);
        for y in top..=bottom {
            for x in left..=right {
                let pixel = piece.get(x as i32, y as i32);
                cropped.set((x - left + 1) as i32, (y - top + 1) as i32, pixel);
            }
        }
        Some(cropped)
    }

    pub fn render_body_frame(
        genome: &AppearanceGenome,
        clip: impl Into<BodyClip>,
        frame: u8,
        reduce_motion: bool,
    ) -> RenderedBodyFrame {
        Self::render_dressed_body_frame(genome, None, clip, frame, reduce_motion)
    }

    /// One body frame with whatever the creature is wearing drawn on, placed against the body as
    /// this frame draws it. A sculpted form's body is drawn by [`crate::forms`], and what it
    /// holds and shows is coloured as its face is.
    pub fn render_dressed_body_frame(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        clip: impl Into<BodyClip>,
        frame: u8,
        reduce_motion: bool,
    ) -> RenderedBodyFrame {
        Self::dress_body_frame(genome, dress, clip.into(), frame, reduce_motion, 1, true).0
    }

    /// Where a frame of `clip` places what it holds from, in frame pixels facing right: the paw
    /// a toy, a cup or a picked thing is put in, and the mouth a snack is carried to. These are
    /// the frame's own `hands` and `mouth`, which its belongings are placed by, read for the hold
    /// sheet, which marks them over every frame that holds something so a belonging that misses
    /// its paw shows.
    pub fn hold_points(
        genome: &AppearanceGenome,
        clip: impl Into<BodyClip>,
        frame: u8,
        reduce_motion: bool,
    ) -> HoldPoints {
        let rendered = Self::render_body_frame(genome, clip, frame, reduce_motion);
        HoldPoints {
            hands: rendered.hands,
            mouth: rendered.mouth,
        }
    }

    /// [`Self::render_dressed_body_frame`], and the same frame drawn `detail` pixels to each of
    /// its own, from 1 to [`crate::forms::FINEST_DETAIL`]. A sculpted form's body is painted that
    /// finely (see [`crate::forms`]); whatever it wears, holds and shows is drawn as at frame
    /// size, each pixel a square, and so is all of a companion, which is pixel art at one pixel
    /// to the unit. The face anchor, like the frame, stays in frame pixels.
    pub fn render_dressed_body_frame_in_detail(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        clip: impl Into<BodyClip>,
        frame: u8,
        reduce_motion: bool,
        detail: u32,
    ) -> (RenderedBodyFrame, Canvas) {
        let detail = detail.clamp(1, crate::forms::FINEST_DETAIL);
        let (rendered, fine) = Self::dress_body_frame(
            genome,
            dress,
            clip.into(),
            frame,
            reduce_motion,
            detail,
            true,
        );
        let fine = fine.unwrap_or_else(|| crate::forms::blocks(&rendered.canvas, detail));
        (rendered, fine)
    }

    /// A dressed body frame, with where it holds things, and a sculpted form's painted `detail`
    /// pixels to each of its own when that is more than one. With `trail`, a toy in the air
    /// leaves its dashes back to where it was on the frame before, which is drawn (without one)
    /// to find out.
    fn dress_body_frame(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        clip: BodyClip,
        frame: u8,
        reduce_motion: bool,
        detail: u32,
        trail: bool,
    ) -> (RenderedBodyFrame, Option<Canvas>) {
        let frame = if reduce_motion {
            AnimationSpec::still_frame(clip)
        } else {
            frame
        };
        let clip = clip.body();
        // A walk or a run turned to the way it goes: drawn turned, face and all, for a body
        // that can be; for one that cannot, the walk it has facing the screen with its face
        // drawn in, since nothing draws a face over a turned clip.
        let turned = modular::turned_clip(clip);
        let drawn_turned = turned.filter(|_| modular::walks_turned(genome));
        let clip = match turned {
            Some((_, gait)) if drawn_turned.is_none() => gait.facing_the_screen(),
            _ => clip,
        };
        // A climb made with its back to the screen is the climb seen from behind, and its mantle
        // the mantle: everything about them but how the body is turned is the same.
        let (clip, away) = match clip {
            BodyClip::Gesture(Gesture::Scale) => (BodyClip::Action(ActionKind::ClimbWindow), true),
            BodyClip::Gesture(Gesture::Crest) => (BodyClip::Gesture(Gesture::Mantle), true),
            clip => (clip, false),
        };
        // A climb, and the mantle until it is up on the ledge: turned to the wall, face and all,
        // for a body that can be drawn turned. One that cannot climbs as it always has, whichever
        // of the clips it is asked for.
        let climbs = matches!(
            clip,
            BodyClip::Action(ActionKind::ClimbWindow) | BodyClip::Gesture(Gesture::Mantle)
        );
        let clinging = climbs && modular::clings(clip, frame) && modular::can_turn(genome);
        let previous = (trail && !reduce_motion && clip == BodyClip::Action(ActionKind::SoloPlay))
            .then(|| {
                let frames = AnimationSpec::for_clip(clip).frames;
                let before = (frame + frames - 1) % frames;
                Self::dress_body_frame(genome, None, clip, before, false, 1, false).0
            })
            .and_then(|before| before.held)
            .map(HeldPlacement::middle);
        let wearer = genome;
        let face_genome;
        // The body as painted, before anything is drawn on it, and the same body painted finely.
        let mut fine = None;
        let (genome, mut canvas, figure) = if let Some((view, gait)) =
            drawn_turned.filter(|_| genome.echo_fox)
        {
            // The fox walks and runs turned as every body that turns does.
            let (canvas, figure) = modular::turned_body(genome, view, gait, frame);
            (genome, canvas, figure)
        } else if genome.echo_fox {
            let mut canvas = Canvas::new(FRAME_SIZE, FRAME_SIZE);
            let pose = Pose::new(&fox::posing(genome), clip, frame, reduce_motion);
            let figure = fox::draw(&mut canvas, pose, clip, frame);
            (genome, canvas, figure)
        } else if let Some(sculpt) = &genome.sculpt {
            face_genome = crate::forms::face_genome(sculpt, genome);
            let (canvas, figure) = crate::forms::body(sculpt, genome, clip, frame, reduce_motion);
            if detail > 1 {
                let body = crate::forms::body_in_detail(
                    sculpt,
                    genome,
                    clip,
                    frame,
                    reduce_motion,
                    detail,
                );
                fine = Some((canvas.clone(), body));
            }
            (&face_genome, canvas, figure)
        } else if let Some((view, gait)) = drawn_turned {
            let (canvas, figure) = modular::turned_body(genome, view, gait, frame);
            (genome, canvas, figure)
        } else if clinging {
            let (canvas, figure) = modular::clinging_body(genome, clip, frame, away);
            (genome, canvas, figure)
        } else {
            let (canvas, figure) = Self::draw_recipe_body(genome, clip, frame, reduce_motion);
            (genome, canvas, figure)
        };
        let palette = crate::palette_for(genome);
        let pose = if genome.echo_fox {
            Pose::new(&fox::posing(genome), clip, frame, reduce_motion)
        } else {
            Pose::new(genome, clip, frame, reduce_motion)
        };
        let mut face_anchor = figure.face;
        if let Some(dress) = dress {
            // Worn the way the body is turned: side-on or from behind for a walk or a climb
            // drawn turned, and facing the screen in every other frame.
            let view = match drawn_turned {
                Some((view, _)) => view,
                None if clinging && away => View::Back,
                None if clinging => View::Side,
                None => View::Front,
            };
            accessories::draw_accessory_seen(&mut canvas, dress, figure, genome.logical_size, view);
        }
        // Turned whole, with whatever it wears, and a sculpted form's fine painting with it.
        if let Some(turn) = tumble(clip, frame).and_then(|angle| Turn::about_middle(&canvas, angle))
        {
            turn.canvas(&mut canvas, 1);
            if let Some((bare, body)) = &mut fine {
                turn.canvas(bare, 1);
                turn.canvas(body, detail);
            }
            face_anchor = turn.point(face_anchor);
        }
        // Where this frame holds things: the near paw the body just drew, and the mouth the face
        // will be drawn with.
        let mouth_at = if genome.echo_fox {
            fox::MOUTH_AT
        } else {
            mouth_offset(genome)
        };
        let mut hold = HoldPoints::of(
            figure.hand,
            PixelPoint {
                x: face_anchor.x + mouth_at.x,
                y: face_anchor.y + mouth_at.y,
            },
        );
        let props = prop_hold(genome, pose, clip, hold, figure);
        let mut held = activity_held(genome, props, clip, frame, reduce_motion);
        match clip {
            BodyClip::Action(action) => {
                draw_activity_marks(
                    &mut canvas,
                    genome,
                    palette,
                    props,
                    action,
                    frame,
                    reduce_motion,
                    held,
                    previous,
                );
                draw_effects(
                    &mut canvas,
                    genome,
                    palette,
                    face_anchor,
                    props,
                    action,
                    frame,
                    reduce_motion,
                );
            }
            BodyClip::Gesture(gesture) => draw_gesture_effects(
                &mut canvas,
                genome,
                palette,
                face_anchor,
                gesture,
                frame,
                reduce_motion,
            ),
        }
        // Slipping through a gap, the face is drawn into the frame and pinched narrower with the
        // body: the overlay draws no face of its own over it (see `BodyClip::face_in_frame`).
        let whole_face = if turned.is_some() && drawn_turned.is_none() {
            Some(modular::TURNED_FACE)
        } else if climbs && !clinging {
            Some(modular::climbing_face(clip, frame))
        } else {
            None
        };
        if let Some(state) = whole_face {
            let face = Self::render_face_frame(wearer, state);
            let left = face_anchor.x - FACE_FRAME_SIZE as i32 / 2;
            let top = face_anchor.y - FACE_FRAME_SIZE as i32 / 2;
            blit_transparent(&mut canvas, &face, left, top);
            if let Some((bare, body)) = &mut fine {
                blit_transparent(bare, &face, left, top);
                let fine_face = Self::render_face_frame_in_detail(wearer, state, detail);
                let d = detail as i32;
                blit_transparent(body, &fine_face, left * d, top * d);
            }
        }
        if clip == BodyClip::Action(ActionKind::SqueezeWindow) {
            let face = Self::render_face_frame(wearer, squeeze::face());
            let left = face_anchor.x - FACE_FRAME_SIZE as i32 / 2;
            let top = face_anchor.y - FACE_FRAME_SIZE as i32 / 2;
            blit_transparent(&mut canvas, &face, left, top);
            let pinch = squeeze::Pinch::of(&canvas, &face, PixelPoint { x: left, y: top });
            canvas = pinch.apply(&canvas, 1);
            if let Some((bare, body)) = &mut fine {
                // A sculpted form's face, as finely as its body is painted.
                blit_transparent(bare, &face, left, top);
                let fine_face = Self::render_face_frame_in_detail(wearer, squeeze::face(), detail);
                let d = detail as i32;
                blit_transparent(body, &fine_face, left * d, top * d);
                *bare = pinch.apply(bare, 1);
                *body = pinch.apply(body, detail);
            }
            face_anchor = pinch.point(face_anchor);
            held = held.map(|held| HeldPlacement {
                at: pinch.point(held.at),
                ..held
            });
            hold = HoldPoints {
                hands: pinch.point(hold.hands),
                mouth: pinch.point(hold.mouth),
            };
        }
        let (dx, dy) = keep_atlas_margin(&mut canvas);
        face_anchor.x += dx;
        face_anchor.y += dy;
        let fine = fine.map(|(mut bare, mut body)| {
            bare.translate(dx, dy);
            body.translate(dx * detail as i32, dy * detail as i32);
            crate::forms::dressed_in_detail(&canvas, &bare, &body, detail)
        });
        let alpha_mask = AlphaMask::from_canvas(&canvas);
        let moved = |at: PixelPoint| PixelPoint {
            x: at.x + dx,
            y: at.y + dy,
        };
        let rendered = RenderedBodyFrame {
            canvas,
            face_anchor,
            alpha_mask,
            held: held.map(|held| held.translated(dx, dy)),
            hands: moved(hold.hands),
            mouth: moved(hold.mouth),
            paw: props.paw,
        };
        (rendered, fine)
    }

    /// A body drawn from its recipe, or from its genes for a look from before recipes.
    fn draw_recipe_body(
        genome: &AppearanceGenome,
        clip: BodyClip,
        frame: u8,
        reduce_motion: bool,
    ) -> (Canvas, Figure) {
        let mut canvas = Canvas::new(FRAME_SIZE, FRAME_SIZE);
        let palette = crate::palette_for(genome);
        let pose = Pose::new(genome, clip, frame, reduce_motion);
        let figure = if let Some(design) = genome.design {
            let face = modular::draw(
                &mut canvas,
                design,
                palette,
                pose,
                scale(genome),
                clip,
                frame,
            );
            // The face is where the drawing put it, which for a body turned upright against a
            // wall is known only once it is drawn.
            Figure {
                face,
                ..modular::figure(design, pose, scale(genome), clip, frame)
            }
        } else {
            match genome.family {
                BodyFamily::Blob => draw_blob(&mut canvas, genome, palette, pose, clip, frame),
                BodyFamily::Hopper => draw_hopper(&mut canvas, genome, palette, pose, clip, frame),
                BodyFamily::SoftQuadruped => {
                    draw_quadruped(&mut canvas, genome, palette, pose, clip, frame)
                }
            }
        };
        (canvas, figure)
    }

    /// The face, in its 16-pixel frame. A sculpted form wears the face its layout's recipe draws,
    /// with its own eye colour, so it keeps every expression a companion has.
    pub fn render_face_frame(genome: &AppearanceGenome, state: FaceRenderState) -> Canvas {
        if genome.echo_fox {
            let mut canvas = Canvas::new(FACE_FRAME_SIZE, FACE_FRAME_SIZE);
            fox::draw_face(&mut canvas, state);
            return canvas;
        }
        if let Some(sculpt) = &genome.sculpt {
            let face_genome = crate::forms::face_genome(sculpt, genome);
            let mut face = Self::render_face_frame(&face_genome, state);
            crate::forms::recolor_eyes(&mut face, &face_genome, sculpt.coat.eyes);
            return face;
        }
        let mut canvas = Canvas::new(FACE_FRAME_SIZE, FACE_FRAME_SIZE);
        let palette = crate::palette_for(genome);
        draw_face(&mut canvas, genome, palette, 8, 7, state);
        canvas
    }

    /// [`Self::render_face_frame`] drawn `detail` pixels to each of its own, from 1 to
    /// [`crate::forms::FINEST_DETAIL`]: a sculpted form's redrawn larger with its corners
    /// rounded, to sit on its finely painted body, and a companion's as squares.
    pub fn render_face_frame_in_detail(
        genome: &AppearanceGenome,
        state: FaceRenderState,
        detail: u32,
    ) -> Canvas {
        let face = Self::render_face_frame(genome, state);
        if genome.sculpt.is_some() && !genome.echo_fox {
            crate::forms::rounded_face(&face, detail)
        } else {
            crate::forms::blocks(&face, detail.clamp(1, crate::forms::FINEST_DETAIL))
        }
    }

    /// One trinket at the size the prop quad samples, coloured against this creature alone. The
    /// desktop draws found things from the colony atlas instead; this is for the single-sprite
    /// paths — the review sheets, the contact sheet, and the slots kept in the face texture.
    pub fn render_trinket(genome: &AppearanceGenome, variant: u8) -> Canvas {
        let mut canvas = Canvas::new(FACE_FRAME_SIZE, FACE_FRAME_SIZE);
        draw_generated_trinket(
            &mut canvas,
            crate::palette_for(genome),
            variant,
            genome.marking_seed,
        );
        canvas
    }

    /// Draw a two-tone edge in the transparent pixels around a creature, so it stays readable on
    /// bright, busy or dark wallpaper: a soft dark ring hugging the silhouette, and outside it a
    /// faint light rim ([`OUTLINE_RIM`]). On pale wallpaper the rim is lighter than nothing much
    /// and the dark ring does the work; on dark wallpaper, where the ring vanishes, the rim is what
    /// shows. No rim is drawn below the frame's lowest drawn row, so it never lightens the shadow
    /// under the feet. This reads only the frame's own alpha — never the desktop behind it — and
    /// writes only inside the existing frame, so the silhouette used for clicking and dragging is
    /// unchanged. Edges stay one pixel and hard, never blurred.
    pub fn outline_frame(canvas: &mut Canvas) {
        Self::outline_frame_in_detail(canvas, 1);
    }

    /// [`Self::outline_frame`] for a frame drawn `detail` pixels to each of its own: the same soft
    /// edge, `detail` pixels wide so it is as heavy as at frame size, hugging the finer
    /// silhouette. At one it is exactly [`Self::outline_frame`].
    pub fn outline_frame_in_detail(canvas: &mut Canvas, detail: u32) {
        let (width, height) = (canvas.width() as usize, canvas.height() as usize);
        let reach = detail.max(1) as usize;
        let solid: Vec<bool> = (0..width * height)
            .map(|at| canvas.get((at % width) as i32, (at / width) as i32).a > 16)
            .collect();
        // Whether anything solid lies within `reach` along a row, along a column, and anywhere in
        // the square around a pixel. A pixel near something solid along its row or column makes
        // a full edge pixel; one near it only across a corner softens the corner, which is what
        // keeps a pixel silhouette from growing a halo.
        let near = |line: &dyn Fn(usize) -> bool, length: usize| -> Vec<bool> {
            let mut before = vec![0_usize; length + 1];
            for i in 0..length {
                before[i + 1] = before[i] + usize::from(line(i));
            }
            (0..length)
                .map(|i| before[(i + reach + 1).min(length)] > before[i.saturating_sub(reach)])
                .collect()
        };
        let mut along_row = vec![false; width * height];
        for y in 0..height {
            let row = near(&|x| solid[y * width + x], width);
            along_row[y * width..(y + 1) * width].copy_from_slice(&row);
        }
        let mut along_column = vec![false; width * height];
        let mut around = vec![false; width * height];
        for x in 0..width {
            let column = near(&|y| solid[y * width + x], height);
            let square = near(&|y| along_row[y * width + x], height);
            for y in 0..height {
                along_column[y * width + x] = column[y];
                around[y * width + x] = square[y];
            }
        }
        for at in 0..width * height {
            if solid[at] || !around[at] {
                continue;
            }
            let alpha = if along_row[at] || along_column[at] {
                150
            } else {
                70
            };
            canvas.set(
                (at % width) as i32,
                (at / width) as i32,
                Rgba::new(18, 26, 22, alpha),
            );
        }
        // The light rim: one more edge's width out, all the way round the dark ring. Like the
        // ring, a pixel beside it along a row or a column is a full rim pixel and one touching it
        // only across a corner a softer one, so the rim rounds its corners as the ring does.
        let Some(lowest) = (0..height)
            .rev()
            .find(|&y| solid[y * width..(y + 1) * width].iter().any(|&s| s))
        else {
            return;
        };
        let ring: Vec<bool> = (0..width * height)
            .map(|at| !solid[at] && around[at])
            .collect();
        let mut ring_along_row = vec![false; width * height];
        for y in 0..height {
            let row = near(&|x| ring[y * width + x], width);
            ring_along_row[y * width..(y + 1) * width].copy_from_slice(&row);
        }
        for x in 0..width {
            let column = near(&|y| ring[y * width + x], height);
            let square = near(&|y| ring_along_row[y * width + x], height);
            for y in 0..height {
                let at = y * width + x;
                if solid[at] || around[at] || !square[y] || y > lowest {
                    continue;
                }
                let alpha = if ring_along_row[at] || column[y] {
                    OUTLINE_RIM.a
                } else {
                    OUTLINE_RIM.a / 2
                };
                canvas.set(
                    x as i32,
                    y as i32,
                    Rgba::new(OUTLINE_RIM.r, OUTLINE_RIM.g, OUTLINE_RIM.b, alpha),
                );
            }
        }
    }

    pub fn render_composited_frame(
        genome: &AppearanceGenome,
        clip: impl Into<BodyClip>,
        frame: u8,
        facing_right: bool,
        reduce_motion: bool,
        face_state: FaceRenderState,
    ) -> Canvas {
        Self::render_dressed_composited_frame(
            genome,
            None,
            clip,
            frame,
            facing_right,
            reduce_motion,
            face_state,
        )
    }

    /// One whole frame, face and all, with whatever the creature is wearing: what the overlay
    /// draws, as one picture, for previews and review sheets.
    pub fn render_dressed_composited_frame(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        clip: impl Into<BodyClip>,
        frame: u8,
        facing_right: bool,
        reduce_motion: bool,
        face_state: FaceRenderState,
    ) -> Canvas {
        Self::render_composited_frame_holding(
            genome,
            dress,
            clip,
            frame,
            facing_right,
            reduce_motion,
            face_state,
            Holding::AsClip,
        )
    }

    /// [`Self::render_dressed_composited_frame`] with something chosen in its paws: a meal's
    /// food, say, in place of the snack the clip holds by default, or nothing at all, for a page
    /// that draws its own thing at [`Self::held_point`].
    #[allow(clippy::too_many_arguments)]
    pub fn render_composited_frame_holding(
        genome: &AppearanceGenome,
        dress: Option<AccessoryArt>,
        clip: impl Into<BodyClip>,
        frame: u8,
        facing_right: bool,
        reduce_motion: bool,
        face_state: FaceRenderState,
        holding: Holding,
    ) -> Canvas {
        let clip = clip.into();
        let mut body = Self::render_dressed_body_frame(genome, dress, clip, frame, reduce_motion);
        if !facing_right {
            body.canvas.mirror_horizontal();
            // A 16-pixel face is centered between logical pixel columns; mirroring its full
            // rectangle uses `width - anchor`, rather than the single-pixel `width - 1 - x`.
            body.face_anchor.x = FRAME_SIZE as i32 - body.face_anchor.x;
        }
        let mut source_face_state = face_state;
        if !facing_right {
            source_face_state.gaze.x = -source_face_state.gaze.x;
        }
        if !clip.face_in_frame() {
            let mut face = Self::render_face_frame(genome, source_face_state);
            if !facing_right {
                face.mirror_horizontal();
            }
            blit_transparent(
                &mut body.canvas,
                &face,
                body.face_anchor.x - FACE_FRAME_SIZE as i32 / 2,
                body.face_anchor.y - FACE_FRAME_SIZE as i32 / 2,
            );
        }
        // What it holds goes over the face, as the overlay draws it.
        let held = match holding {
            Holding::AsClip => body.held.filter(|_| shows_held_by_default(clip)),
            Holding::Thing(thing) => body.held.map(|held| held.holding(thing)),
            Holding::Nothing => None,
        };
        if let Some(held) = held {
            held.paint(&mut body.canvas, facing_right);
        }
        body.canvas
    }

    /// Where the middle of what a frame of `clip` holds sits, in frame pixels facing the way
    /// asked, if the frame holds anything: for a page that draws its own thing in the paws.
    pub fn held_point(
        genome: &AppearanceGenome,
        clip: impl Into<BodyClip>,
        frame: u8,
        facing_right: bool,
        reduce_motion: bool,
    ) -> Option<PixelPoint> {
        let held = Self::render_body_frame(genome, clip, frame, reduce_motion).held?;
        let offset = held.thing.offset();
        let x = held.at.x + offset.x;
        Some(PixelPoint {
            x: if facing_right {
                x
            } else {
                FRAME_SIZE as i32 - 1 - x
            },
            y: held.at.y + offset.y,
        })
    }

    /// Empty rows beneath the creature's feet in its resting poses, in art pixels.
    ///
    /// Poses are authored inside the 48x48 frame with clearance under the body so hops and walk
    /// cycles have somewhere to travel. Drawing a frame with its bottom edge on the contact point
    /// therefore leaves the creature hovering above whatever it stands on: one or two pixels for
    /// hoppers and soft quadrupeds, five or six for blobs. Renderers shift the sprite down by this
    /// many pixels so the lowest resting pixel meets the surface.
    ///
    /// Only resting poses are measured, and the smallest clearance among them wins, so the value
    /// is a stable property of the creature. Seating never shifts mid-animation, and airborne
    /// frames keep reading as lift instead of sinking the creature into its perch.
    ///
    /// A sculpted form is measured from its own resting frame, and a floater to the ground it
    /// hovers above, so it is never set down there.
    pub fn resting_baseline(genome: &AppearanceGenome, reduce_motion: bool) -> u32 {
        if let Some(sculpt) = genome.sculpt.as_ref().filter(|_| !genome.echo_fox) {
            return crate::forms::resting_baseline(sculpt, genome);
        }
        const RESTING: [ActionKind; 3] =
            [ActionKind::Idle, ActionKind::Perch, ActionKind::Homebound];
        RESTING
            .into_iter()
            .flat_map(|action| {
                (0..AnimationSpec::for_action(action).frames).map(move |frame| (action, frame))
            })
            .filter_map(|(action, frame)| {
                Self::render_body_frame(genome, action, frame, reduce_motion)
                    .canvas
                    .alpha_bounds()
                    .map(|(_, _, _, max_y)| FRAME_SIZE - 1 - max_y)
            })
            .min()
            .unwrap_or(0)
    }

    /// The face a creature wears on its own, with nobody else about to look at.
    pub fn resolve_face_state(
        creature: &Creature,
        cursor: CursorSnapshot,
        cursor_reactions: bool,
    ) -> FaceRenderState {
        Self::resolve_face_state_among(creature, &[], cursor, cursor_reactions, false)
    }

    /// The face a creature wears among the rest of its `colony`, which its eyes wander to when
    /// nothing else has them. Under reduced motion they do not wander, and look out as they
    /// always have.
    pub fn resolve_face_state_among(
        creature: &Creature,
        colony: &[Creature],
        cursor: CursorSnapshot,
        cursor_reactions: bool,
        reduce_motion: bool,
    ) -> FaceRenderState {
        let (gaze, at_cursor) =
            resolve_gaze(creature, colony, cursor, cursor_reactions, reduce_motion);
        FaceRenderState {
            expression: resolve_expression(creature),
            eyelids: resolve_eyelids(creature, at_cursor),
            gaze,
        }
    }
}

/// How far a thrown body is turned in a frame of its tumble, in radians, nose up: the second of
/// the toss's two frames is the first turned back a little, so the pair read as a ball rolling
/// over in the air. Every other frame is drawn as it stands.
pub(crate) fn tumble(clip: BodyClip, frame: u8) -> Option<f32> {
    (clip == BodyClip::Action(ActionKind::Tossed) && frame % 2 == 1).then_some(TUMBLE)
}

/// About a twentieth of a turn: enough to read as rolling over, not so much that the face,
/// which is drawn upright over the body, looks stuck on.
const TUMBLE: f32 = 0.32;

/// A turn of everything drawn in a frame `angle` radians nose up (anticlockwise as seen, for a
/// body facing right) about the middle of what it draws.
///
/// Pixel art is turned the way RotSprite turns it: the frame is first scaled up eight times by
/// Scale2x, which rounds off diagonals without inventing a colour, and each turned pixel takes
/// the colour found under its middle there. Turned straight from the frame, a one-pixel
/// outline would break into steps and gaps; this keeps it whole and keeps every colour one the
/// creature already had. A sculpted form's fine painting is smooth already and is sampled as it
/// is.
#[derive(Clone, Copy, Debug)]
struct Turn {
    /// The middle of the drawing, in frame pixels.
    pivot: (f32, f32),
    sin: f32,
    cos: f32,
}

impl Turn {
    /// About the middle of what `canvas` draws, or `None` when it draws nothing.
    fn about_middle(canvas: &Canvas, angle: f32) -> Option<Self> {
        let (min_x, min_y, max_x, max_y) = canvas.alpha_bounds()?;
        let (sin, cos) = angle.sin_cos();
        Some(Self {
            pivot: (
                (min_x + max_x + 1) as f32 / 2.0,
                (min_y + max_y + 1) as f32 / 2.0,
            ),
            sin,
            cos,
        })
    }

    /// Where a point in frame pixels goes.
    fn point(self, at: PixelPoint) -> PixelPoint {
        let (dx, dy) = (at.x as f32 - self.pivot.0, at.y as f32 - self.pivot.1);
        PixelPoint {
            x: (self.pivot.0 + dx * self.cos + dy * self.sin).round() as i32,
            y: (self.pivot.1 - dx * self.sin + dy * self.cos).round() as i32,
        }
    }

    /// Turns `canvas`, drawn `detail` pixels to each frame pixel.
    fn canvas(self, canvas: &mut Canvas, detail: u32) {
        let levels = if detail == 1 { 3 } else { 0 };
        let mut big = canvas.clone();
        for _ in 0..levels {
            big = scale2x(&big);
        }
        let up = (1 << levels) as f32;
        let step = 1 << levels;
        let detail = detail as f32;
        let pivot = (self.pivot.0 * detail, self.pivot.1 * detail);
        // Whether a pixel of the drawing as it was lies on its edge, beside something clear.
        let source = canvas.clone();
        let rim = |x: i32, y: i32| {
            source.get(x, y).a > 0
                && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .any(|(ox, oy)| source.get(x + ox, y + oy).a == 0)
        };
        // What is under a point of the turned canvas, before the turn, and whether it is the
        // colour of the drawing's edge there: of an edge pixel it was scaled up from, or took a
        // rounded corner from.
        let under = |x: f32, y: f32| {
            let (dx, dy) = (x - pivot.0, y - pivot.1);
            let from_x = ((pivot.0 + dx * self.cos - dy * self.sin) * up).floor() as i32;
            let from_y = ((pivot.1 + dx * self.sin + dy * self.cos) * up).floor() as i32;
            let pixel = big.get(from_x, from_y);
            let (x, y) = (from_x.div_euclid(step), from_y.div_euclid(step));
            let edge = pixel.a > 0
                && [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)]
                    .into_iter()
                    .any(|(ox, oy)| source.get(x + ox, y + oy) == pixel && rim(x + ox, y + oy));
            (pixel, edge)
        };
        let (width, height) = (canvas.width() as i32, canvas.height() as i32);
        let mut turned = Canvas::new(canvas.width(), canvas.height());
        let mut edges = vec![false; (width * height) as usize];
        for y in 0..height {
            for x in 0..width {
                let (pixel, edge) = under(x as f32 + 0.5, y as f32 + 0.5);
                if pixel.a > 0 {
                    turned.set(x, y, pixel);
                    edges[(y * width + x) as usize] = edge;
                }
            }
        }
        // An outline turned at a slant can be stepped over, leaving the coat inside it on the
        // edge of the turned drawing. Such a pixel takes the outline's colour from wherever in
        // it the outline did pass, so the edge stays drawn all the way round.
        if levels > 0 {
            let mut outlined = turned.clone();
            for y in 0..height {
                for x in 0..width {
                    let on_edge = turned.get(x, y).a > 0
                        && [(1, 0), (-1, 0), (0, 1), (0, -1)]
                            .into_iter()
                            .any(|(ox, oy)| turned.get(x + ox, y + oy).a == 0);
                    if !on_edge || edges[(y * width + x) as usize] {
                        continue;
                    }
                    let inside = [-0.375, 0.0, 0.375];
                    if let Some((pixel, _)) = inside
                        .iter()
                        .flat_map(|oy| inside.iter().map(move |ox| (*ox, *oy)))
                        .map(|(ox, oy)| under(x as f32 + 0.5 + ox, y as f32 + 0.5 + oy))
                        .find(|(_, edge)| *edge)
                    {
                        outlined.set(x, y, pixel);
                    }
                }
            }
            turned = outlined;
        }
        *canvas = turned;
    }
}

/// `canvas` at twice the size by Scale2x: each pixel becomes four, and a corner takes the colour
/// of the two neighbours it lies between when those agree and the other two do not, so a
/// diagonal stays a line rather than becoming a staircase of squares.
fn scale2x(canvas: &Canvas) -> Canvas {
    let mut big = Canvas::new(canvas.width() * 2, canvas.height() * 2);
    for y in 0..canvas.height() as i32 {
        for x in 0..canvas.width() as i32 {
            let p = canvas.get(x, y);
            let (up, left, right, down) = (
                canvas.get(x, y - 1),
                canvas.get(x - 1, y),
                canvas.get(x + 1, y),
                canvas.get(x, y + 1),
            );
            let corner = |a: Rgba, b: Rgba, c: Rgba, d: Rgba| {
                if a == b && a != c && b != d { a } else { p }
            };
            big.set(x * 2, y * 2, corner(left, up, down, right));
            big.set(x * 2 + 1, y * 2, corner(up, right, left, down));
            big.set(x * 2, y * 2 + 1, corner(down, left, right, up));
            big.set(x * 2 + 1, y * 2 + 1, corner(right, down, up, left));
        }
    }
    big
}

fn keep_atlas_margin(canvas: &mut Canvas) -> (i32, i32) {
    let Some((min_x, min_y, max_x, max_y)) = canvas.alpha_bounds() else {
        return (0, 0);
    };
    let margin = 1_i32;
    let max_allowed = FRAME_SIZE as i32 - margin - 1;
    let dx = if min_x < margin as u32 {
        margin - min_x as i32
    } else if max_x > max_allowed as u32 {
        max_allowed - max_x as i32
    } else {
        0
    };
    let dy = if min_y < margin as u32 {
        margin - min_y as i32
    } else if max_y > max_allowed as u32 {
        max_allowed - max_y as i32
    } else {
        0
    };
    canvas.translate(dx, dy);
    (dx, dy)
}

fn scale(genome: &AppearanceGenome) -> f32 {
    genome.logical_size as f32 / 38.0
}

fn blit_transparent(target: &mut Canvas, source: &Canvas, origin_x: i32, origin_y: i32) {
    for y in 0..source.height() as i32 {
        for x in 0..source.width() as i32 {
            let pixel = source.get(x, y);
            if pixel.a > 0 {
                target.set(origin_x + x, origin_y + y, pixel);
            }
        }
    }
}

#[cfg(test)]
mod tests;
