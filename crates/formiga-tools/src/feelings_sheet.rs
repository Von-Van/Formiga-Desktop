//! What companions feel about one another, drawn as the overlay draws it: every way a feeling
//! shows, staged with the poses and bubbles the colony already had.
//!
//!   cargo run -p formiga-tools -- feelings-sheet [--moments] [--colony COLONY.json] [--output PATH]
//!
//! With `--colony`, the companions of that colony play the parts; otherwise the sheet's usual
//! subjects do. One row per pair of companions, and along each row, left to right:
//!
//! - a hello to one that is cross with the caller: the caller greets, and the other has puffed
//!   up with its back turned, grumbling;
//! - a hello to one that is shy of the caller: it answers from behind its paws;
//! - one it is wary of walks up: it starts;
//! - and, wary enough, hides behind its paws;
//! - then it takes itself off, in behind a friend, who is left between the two;
//! - words were had: both grumble, backs turned;
//! - its toy went off with the other: a stamp of the foot;
//! - making it up: one goes over, and both are glad of it.
//!
//! With `--moments` it draws the moments of `world/bond_moments.rs` instead, the two-part ones
//! early and late:
//!
//! - one has been given a fright, and a feisty friend draws itself up at whoever did it;
//! - or a gentle friend goes to it instead, paws out;
//! - two have a game, and a jealous best friend of one huffs at the other;
//! - best friends meeting again: both paws up, and then a dance;
//! - rivals squaring up: chins up, and then down low;
//! - making it up: a last huff from the one sought out, and then it gives in.
//!
//! Every companion is placed by `FramePlacement` and posed by `BodyPresentation`, the rules the
//! overlay draws with, and every bubble is the UI atlas's own, hung where the overlay hangs it.

use crate::magic_sheet::{SCALE, blit, fill};
use crate::{cast, write_png};
use anyhow::Result;
use formiga_art::{
    BUBBLE_ANCHOR, BodyPresentation, Canvas, ContactShadow, CreatureRenderer, FRAME_SIZE,
    FramePlacement, Holding, ShadowGround, UiAtlasRenderer,
};
use formiga_core::*;
use std::path::PathBuf;

/// One scene, in art pixels: room for three companions side by side with bubbles over them.
const CELL: (u32, u32) = (124, 84);
/// Where the ground is in a cell, from its top.
const GROUND: i32 = 74;

/// One companion in a scene: where along the cell it stands, and the bubble over it.
struct Part {
    creature: Creature,
    x: i32,
    bubble: Option<BubbleIcon>,
}

fn base(subject: &Creature, facing_right: bool) -> Creature {
    let mut creature = subject.clone();
    let state = &mut creature.state;
    state.facing_right = facing_right;
    state.attention = None;
    state.flourish = None;
    state.beat = None;
    state.magic = None;
    state.indoors = false;
    state.velocity = Point::default();
    state.action = ActionKind::Idle;
    state.action_elapsed = 0.0;
    state.position = Point::default();
    creature
}

fn doing(subject: &Creature, facing_right: bool, action: ActionKind, into: f32) -> Creature {
    let mut creature = base(subject, facing_right);
    creature.state.action = action;
    creature.state.action_elapsed = into;
    if action == ActionKind::Traverse {
        creature.state.presence.stepping = true;
        creature.state.presence.stride = 1.0;
    }
    creature
}

fn beat(subject: &Creature, facing_right: bool, kind: BeatKind, length: f32, at: f32) -> Creature {
    let mut creature = base(subject, facing_right);
    creature.state.beat = Some(Beat {
        elapsed: at,
        ..Beat::new(kind, length)
    });
    creature
}

fn part(creature: Creature, x: i32, bubble: Option<BubbleIcon>) -> Part {
    Part {
        creature,
        x,
        bubble,
    }
}

/// The scenes one pair plays, with a third companion for the friend to hide behind.
fn scenes(a: &Creature, b: &Creature, friend: &Creature) -> Vec<Vec<Part>> {
    use ActionKind::{Greet, Traverse};
    use BubbleIcon::{Grumble, Heart, Surprise};
    vec![
        // A hello to one that is cross: back turned, grumbling.
        vec![
            part(doing(a, true, Greet, 0.6), 34, None),
            part(beat(b, true, BeatKind::Huff, 2.4, 1.2), 82, Some(Grumble)),
        ],
        // A hello to one that is shy: from behind its paws.
        vec![
            part(doing(a, true, Greet, 0.6), 34, None),
            part(beat(b, false, BeatKind::Peek, 2.0, 1.2), 82, None),
        ],
        // The one it is wary of walks up: a start.
        vec![
            part(doing(a, true, Traverse, 0.3), 30, None),
            part(
                beat(b, false, BeatKind::Startle, 1.0, 0.4),
                84,
                Some(Surprise),
            ),
        ],
        // Wary enough, it hides behind its paws.
        vec![
            part(doing(a, true, Traverse, 0.3), 30, None),
            part(beat(b, false, BeatKind::Peek, 1.8, 1.0), 84, Some(Surprise)),
        ],
        // And takes itself off, in behind a friend.
        vec![
            part(base(a, true), 22, None),
            part(base(friend, false), 66, None),
            part(doing(b, true, Traverse, 0.3), 104, None),
        ],
        // Words were had.
        vec![
            part(beat(a, false, BeatKind::Huff, 2.4, 1.2), 38, Some(Grumble)),
            part(beat(b, true, BeatKind::Huff, 2.4, 1.2), 86, Some(Grumble)),
        ],
        // Its toy went off with the other.
        vec![
            part(doing(a, false, Traverse, 0.3), 30, None),
            part(beat(b, false, BeatKind::Stomp, 1.8, 0.9), 84, Some(Grumble)),
        ],
        // Making it up.
        vec![
            part(doing(a, true, Greet, 0.6), 38, Some(Heart)),
            part(base(b, false), 86, Some(Heart)),
        ],
    ]
}

/// The moments a bond makes with a third companion about, or when two meet again.
fn moment_scenes(a: &Creature, b: &Creature, friend: &Creature) -> Vec<Vec<Part>> {
    use ActionKind::{Greet, SocialPlay, Traverse};
    use BubbleIcon::{Grumble, Heart, Jealous, Music, Sparkle, Surprise};
    let pair = |kind: BeatKind, length: f32, at: f32, first, second| {
        vec![
            part(beat(a, true, kind, length, at), 40, first),
            part(beat(b, false, kind, length, at), 84, second),
        ]
    };
    vec![
        // A fright, and a feisty friend squares up to whoever gave it.
        vec![
            part(base(a, true), 22, None),
            part(
                beat(b, false, BeatKind::Startle, 1.0, 0.4),
                62,
                Some(Surprise),
            ),
            part(
                beat(friend, false, BeatKind::StandUp, 2.2, 1.3),
                102,
                Some(Grumble),
            ),
        ],
        // Or a gentle friend goes to it instead.
        vec![
            part(doing(a, false, Traverse, 0.3), 20, None),
            part(beat(b, true, BeatKind::Peek, 2.0, 1.2), 64, None),
            part(
                beat(friend, false, BeatKind::Comfort, 2.6, 1.6),
                100,
                Some(Heart),
            ),
        ],
        // Two have a game, and a jealous best friend of one huffs at the other.
        vec![
            part(doing(a, true, SocialPlay, 0.6), 24, None),
            part(doing(b, false, SocialPlay, 0.9), 60, None),
            part(
                beat(friend, false, BeatKind::Huff, 2.4, 1.2),
                104,
                Some(Jealous),
            ),
        ],
        // Best friends meeting again: both paws up, then a dance.
        pair(BeatKind::Reunion, 2.8, 0.5, Some(Heart), None),
        pair(BeatKind::Reunion, 2.8, 2.0, None, Some(Music)),
        // Rivals: chins up, then down low and ready.
        pair(BeatKind::SquareUp, 2.4, 0.6, Some(Sparkle), None),
        pair(BeatKind::SquareUp, 2.4, 1.8, None, None),
        // Making it up: a last huff, and then it gives in.
        vec![
            part(doing(a, true, Greet, 0.6), 38, None),
            part(beat(b, false, BeatKind::Forgive, 2.6, 0.5), 86, None),
        ],
        vec![
            part(doing(a, true, Greet, 1.4), 38, Some(Heart)),
            part(beat(b, false, BeatKind::Forgive, 2.6, 1.8), 86, Some(Heart)),
        ],
    ]
}

/// One companion with its contact point at art pixel (`x`, `ground`), its shadow under it and
/// its bubble over its head.
fn draw(
    pixels: &mut [u8],
    width: u32,
    part: &Part,
    (x, ground): (i32, i32),
    shadows: &Canvas,
    atlas: &Canvas,
) {
    let creature = &part.creature;
    let body = BodyPresentation::for_creature(creature);
    let face = CreatureRenderer::resolve_face_state(creature, CursorSnapshot::default(), false);
    let canvas = CreatureRenderer::render_composited_frame_holding(
        &creature.appearance,
        None,
        body.clip,
        body.frame,
        body.facing_right,
        false,
        face,
        Holding::AsClip,
    );
    let baseline = CreatureRenderer::resting_baseline(&creature.appearance, false);
    let rect =
        FramePlacement::for_creature(creature, baseline).frame_rect(x as f32, ground as f32, 1.0);
    let top = rect.top.round() as i32;
    let left = x - FRAME_SIZE as i32 / 2;
    if let Some(feet) = ContactShadow::feet(&canvas)
        && let Some(shadow) = ContactShadow::under(feet, 0.0)
    {
        let shadow = if body.facing_right {
            shadow
        } else {
            shadow.mirrored()
        };
        let cell = shadow.cell(ShadowGround::Desktop);
        blit(
            pixels,
            width,
            shadows,
            left + shadow.left().round() as i32,
            ground - 1,
            (cell.x, cell.y, cell.width, cell.height),
        );
    }
    blit(
        pixels,
        width,
        &canvas,
        left,
        top,
        (0, 0, FRAME_SIZE, FRAME_SIZE),
    );
    if let Some(icon) = part.bubble
        && let Some((min_x, min_y, max_x, _)) = canvas.alpha_bounds()
    {
        let bubble = UiAtlasRenderer::bubble(icon, BubbleGrowth::Full);
        let head_x = left + (min_x + max_x) as i32 / 2;
        let head_top = top + min_y as i32;
        blit(
            pixels,
            width,
            atlas,
            head_x - BUBBLE_ANCHOR.0 as i32,
            head_top - 1 - BUBBLE_ANCHOR.1 as i32,
            (bubble.x, bubble.y, bubble.width, bubble.height),
        );
    }
}

pub fn run(path: PathBuf, args: &[String]) -> Result<()> {
    let mut subjects = cast::colony_argument(args)?;
    if subjects.len() < 3 {
        subjects = crate::habit_sheet::subjects();
    }
    let shadows = ContactShadow::sheet();
    let atlas = UiAtlasRenderer::render();
    // Each companion plays the second part once, opposite the one before it, with the one
    // after it for the friend.
    let count = subjects.len();
    let scenes = if args.iter().any(|arg| arg == "--moments") {
        moment_scenes
    } else {
        scenes
    };
    let rows: Vec<Vec<Vec<Part>>> = (0..count)
        .map(|index| {
            scenes(
                &subjects[(index + count - 1) % count],
                &subjects[index],
                &subjects[(index + 1) % count],
            )
        })
        .collect();
    let columns = rows[0].len() as u32;
    let width = columns * CELL.0 * SCALE;
    let height = count as u32 * CELL.1 * SCALE;
    let mut pixels = vec![0_u8; (width * height * 4) as usize];
    fill(
        &mut pixels,
        width,
        (
            0,
            0,
            (columns * CELL.0) as i32,
            (count as u32 * CELL.1) as i32,
        ),
        [228, 232, 238, 255],
    );
    for (row, scenes) in rows.iter().enumerate() {
        for (column, scene) in scenes.iter().enumerate() {
            let (cx, cy) = (column as i32 * CELL.0 as i32, row as i32 * CELL.1 as i32);
            // The floor, and a rule between one scene and the next.
            fill(
                &mut pixels,
                width,
                (cx, cy + GROUND, CELL.0 as i32, 1),
                [170, 176, 186, 255],
            );
            fill(
                &mut pixels,
                width,
                (cx, cy, 1, CELL.1 as i32),
                [206, 211, 220, 255],
            );
            for part in scene {
                draw(
                    &mut pixels,
                    width,
                    part,
                    (cx + part.x, cy + GROUND),
                    &shadows,
                    &atlas,
                );
            }
        }
    }
    write_png(&path, width, height, &pixels)?;
    println!("wrote {}", path.display());
    Ok(())
}
