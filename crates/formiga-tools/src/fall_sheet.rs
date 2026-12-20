//! Real releases on the same empty desktop, sampled at the overlay's cadence.
use crate::{draw_rect_alpha, fixture_desktop, reference_creatures};
use anyhow::Result;
use formiga_art::{AirTurn, BodyPresentation, CreatureRenderer, FRAME_SIZE, FramePlacement};
use formiga_core::*;
use std::path::PathBuf;
use time::{Duration, OffsetDateTime};

const SCALE: u32 = 2;
const LANE: u32 = 200 * SCALE;
const WIDTH: u32 = 3 * LANE;
const HEIGHT: u32 = 310 * SCALE;
const FLOOR: f32 = 846.0;
const START: Point = Point {
    x: 600.0,
    y: FLOOR - 186.0,
};

const WALL_START: f32 = 1380.0;

fn releases(index: usize, look: AppearanceGenome, count: usize, wall: bool) -> Vec<Vec<Creature>> {
    let mut desktop = fixture_desktop();
    desktop.cursor.available = false;
    let created = OffsetDateTime::UNIX_EPOCH + Duration::days(20_000);
    let now = created + Duration::days(40);
    let mut world = World::new([47; 32], created, &desktop);
    world.tick(now, 0.05, &desktop);
    world.save.settings.display_scale = 2;
    world.save.home.active_since_utc = None;
    world.save.home.last_disappeared_utc = Some(now);
    world.save.creatures.truncate(1);
    let c = &mut world.save.creatures[0];
    c.appearance = look;
    c.temperament = None;
    c.personality.boldness = if index == 0 { 0.1 } else { 0.75 };
    c.state.arrival_delay_secs = 0.0;
    c.state.indoors = false;
    c.state.depth = 0.0;
    c.state.facing_right = true;
    let creature_id = c.id;
    let start = if wall {
        Point {
            x: WALL_START,
            ..START
        }
    } else {
        START
    };
    let velocity = if wall {
        Point {
            x: 390.0,
            y: -280.0,
        }
    } else {
        Point { x: 0.0, y: -440.0 }
    };
    let mut now = now;
    let mut flights = Vec::new();
    for _ in 0..count {
        let cursor = world.save.creatures[0].state.position;
        for command in [
            WorldCommand::BeginInteraction {
                creature_id,
                cursor,
            },
            WorldCommand::UpdateInteraction {
                cursor: start,
                velocity,
            },
            WorldCommand::EndInteraction {
                cursor: start,
                velocity,
            },
        ] {
            assert!(world.handle_command(command, &desktop));
        }
        let mut frames = Vec::new();
        for _ in 1..=70 {
            now += Duration::milliseconds(50);
            world.tick(now, 0.05, &desktop);
            let c = &world.save.creatures[0];
            frames.push(c.clone());
            if c.state.action == ActionKind::Landing && c.state.action_elapsed >= 0.45 {
                break;
            }
        }
        flights.push(frames);
    }
    flights
}

/// Sample the composed picture at display resolution, around the same centre
/// the overlay turns the body and face about.
pub(crate) fn draw_body(pixels: &mut [u8], width: u32, c: &Creature, x: i32, y: i32, scale: u32) {
    let body = BodyPresentation::for_creature(c);
    let face = CreatureRenderer::resolve_face_state(c, CursorSnapshot::default(), false);
    let frame = CreatureRenderer::render_composited_frame(
        &c.appearance,
        body.clip,
        body.frame,
        body.facing_right,
        false,
        face,
    );
    let baseline = CreatureRenderer::resting_baseline(&c.appearance, false);
    let placement = FramePlacement::for_creature(c, baseline);
    let turn = AirTurn::for_creature(c);
    let size = FRAME_SIZE as i32 * scale as i32;
    let left = x - size / 2;
    let top = y + placement.origin_y * scale as i32;
    let height = pixels.len() as i32 / (4 * width as i32);
    let pad = size / 4;
    for dy in -pad..size + pad {
        for dx in -pad..size + pad {
            let (px, py) = (left + dx, top + dy);
            if !(0..width as i32).contains(&px) || !(0..height).contains(&py) {
                continue;
            }
            let u = (dx as f32 + 0.5) / scale as f32;
            let v = (dy as f32 + 0.5) / scale as f32;
            let color = if let Some(turn) = turn {
                let Some((sx, sy)) = turn.source(u, v) else {
                    continue;
                };
                frame.get(sx as i32, sy as i32)
            } else {
                frame.get(u.floor() as i32, v.floor() as i32)
            };
            if color.a > 0 {
                crate::blend_pixel(
                    pixels,
                    width,
                    px as u32,
                    py as u32,
                    [color.r, color.g, color.b, color.a],
                );
            }
        }
    }
}

fn flights(extra: bool) -> Vec<Vec<Creature>> {
    let mut cast = reference_creatures();
    let mut wings = CreatureDesign::modular([29; 32], 0, None);
    wings.body = BodyPlan::Winged;
    apply_creature_design(&mut cast[2], Some(wings));
    if !extra {
        return cast
            .into_iter()
            .enumerate()
            .map(|(i, c)| releases(i, c.appearance, 1, false).remove(0))
            .collect();
    }
    let mut all = Vec::new();
    for (i, c) in cast.into_iter().enumerate() {
        if i == 1 {
            all.extend(releases(i, c.appearance.clone(), 1, true));
        }
        let count = if i == 2 { 2 } else { 3 };
        let mut takes = releases(i, c.appearance, count, false);
        takes.remove(0);
        // A companion can try these two in either order.
        takes.sort_by_key(|take| {
            matches!(
                take[0].state.presence.air,
                Some(AirMove::Swoon { .. } | AirMove::Cannonball { .. })
            )
        });
        all.extend(takes);
    }
    all
}

const LABELS: [&str; 3] = ["TUMBLE", "FLIP", "GLIDE"];
const EXTRA_LABELS: [&str; 6] = [
    "AIR RUN",
    "SWOON",
    "WALL SLIDE",
    "SWAN DIVE",
    "CANNONBALL",
    "HOVER",
];
fn tint(i: usize, extra: bool) -> [u8; 4] {
    if extra {
        [
            TINTS[0],
            [250, 228, 232, 255],
            [233, 227, 248, 255],
            TINTS[1],
            [251, 239, 206, 255],
            TINTS[2],
        ][i]
    } else {
        TINTS[i]
    }
}
const TINTS: [[u8; 4]; 3] = [
    [247, 229, 218, 255],
    [225, 239, 230, 255],
    [224, 236, 247, 255],
];

/// Centre each sample on its contact point to compare the poses up close.
pub fn sheet(path: PathBuf, extra: bool) -> Result<()> {
    const CELL: u32 = 150;
    const COLS: u32 = 10;
    let width = COLS * CELL;
    let cast = flights(extra);
    let height = cast.len() as u32 * CELL;
    let mut pixels = vec![0; (width * height * 4) as usize];
    for (row, frames) in cast.iter().enumerate() {
        let top = row as u32 * CELL;
        draw_rect_alpha(&mut pixels, width, 0, top, width, CELL, tint(row, extra));
        let end = frames
            .iter()
            .position(|c| c.state.action == ActionKind::Landing)
            .unwrap_or(frames.len() - 1);
        for col in 0..COLS {
            let c = &frames[end * col as usize / (COLS as usize - 1)];
            draw_body(
                &mut pixels,
                width,
                c,
                (col * CELL + CELL / 2) as i32,
                (top + CELL - 12) as i32,
                3,
            );
        }
    }
    crate::write_png(&path, width, height, &pixels)
}

pub fn animate(path: PathBuf, extra: bool) -> Result<()> {
    let cast = flights(extra);
    let height = if extra { HEIGHT * 2 } else { HEIGHT };
    let length = cast.iter().map(Vec::len).max().unwrap();
    let file = std::io::BufWriter::new(std::fs::File::create(path)?);
    let mut gif = gif::Encoder::new(file, WIDTH as u16, height as u16, &[])?;
    gif.set_repeat(gif::Repeat::Infinite)?;
    for tick in 0..length {
        let mut pixels = vec![0; (WIDTH * height * 4) as usize];
        for (i, samples) in cast.iter().enumerate() {
            let c = &samples[tick.min(samples.len() - 1)];
            let left = i as u32 % 3 * LANE;
            let top = i as u32 / 3 * HEIGHT;
            draw_rect_alpha(&mut pixels, WIDTH, left, top, LANE, HEIGHT, tint(i, extra));
            let label = if extra { EXTRA_LABELS[i] } else { LABELS[i] };
            crate::social_preview::draw_text(
                &mut pixels,
                WIDTH as i32,
                height as i32,
                (left + LANE / 2) as i32 - label.len() as i32 * 6,
                top as i32 + 19,
                label,
                2,
                [54, 63, 76, 255],
            );
            let ground = top + HEIGHT - 24;
            let mut origin = START.x;
            if extra && i == 2 {
                origin = WALL_START;
                let edge = left + LANE / 2 + (1440.0 - WALL_START) as u32 * SCALE;
                draw_rect_alpha(
                    &mut pixels,
                    WIDTH,
                    edge,
                    top,
                    left + LANE - edge,
                    HEIGHT - 24,
                    [53, 53, 62, 36],
                );
            }
            draw_rect_alpha(&mut pixels, WIDTH, left, ground, LANE, 24, [53, 53, 62, 36]);
            let x = (left + LANE / 2) as i32
                + ((c.state.position.x - origin) * SCALE as f32).round() as i32;
            let y = ground as i32 + ((c.state.position.y - FLOOR) * SCALE as f32).round() as i32;
            draw_body(&mut pixels, WIDTH, c, x, y, SCALE);
        }
        let mut frame = gif::Frame::from_rgba_speed(WIDTH as u16, height as u16, &mut pixels, 15);
        frame.delay = if tick == 0 {
            30
        } else if tick + 1 == length {
            65
        } else {
            5
        };
        gif.write_frame(&frame)?;
    }
    Ok(())
}

#[test]
fn the_three_releases_show_all_three_moves_and_land() {
    for (i, frames) in flights(false).iter().enumerate() {
        assert!(matches!(
            (i, frames[0].state.presence.air),
            (0, Some(AirMove::Tumble(_)))
                | (1, Some(AirMove::Flip(_)))
                | (2, Some(AirMove::Glide { .. }))
        ));
        assert_eq!(frames.last().unwrap().state.position.y, FLOOR);
    }
}

#[test]
fn six_distinct_falls_from_real_releases() {
    let cast = flights(true);
    assert_eq!(cast.len(), 6);
    for (i, frames) in cast.iter().enumerate() {
        let distinctive = frames
            .iter()
            .filter(|c| match (i, c.state.presence.air) {
                (0, Some(AirMove::AirRun(t))) => t >= 0.0 && c.state.velocity.y == 0.0,
                (1, Some(AirMove::Swoon { recovery, .. })) => recovery > 0.0,
                (2, Some(AirMove::WallSlide(_))) => c.state.velocity.x == 0.0,
                (3, Some(AirMove::Dive(p))) => (0.4..0.6).contains(&p),
                (4, Some(AirMove::Cannonball { bounces: 2, .. })) => c.state.velocity.y < 0.0,
                (5, Some(AirMove::Flutter(t))) => t >= 0.0 && c.state.velocity.y < 0.0,
                _ => false,
            })
            .count();
        assert!(
            distinctive >= 2,
            "{} was missing its signature motion",
            EXTRA_LABELS[i]
        );
        for c in frames {
            let body = BodyPresentation::for_creature(c);
            assert!(body.frame < formiga_art::AnimationSpec::for_clip(body.clip).frames);
        }
        let end = &frames.last().unwrap().state;
        assert_eq!(end.position.y, FLOOR);
        assert_eq!(end.action, ActionKind::Landing);
        assert!(end.presence.air.is_none());
    }
}
