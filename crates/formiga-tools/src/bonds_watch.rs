//! `formiga-tools bonds-watch`: colonies lived for some days with every bond written down at
//! the end of each, to see how a colony's pairs actually come to stand with one another —
//! how many grow close, how many fall out, and whether those who fall out make it up.
//!
//! A colony is one grown from a seed until it is full, or one read from a colony file. Each
//! day is some hours with the app running, twenty ticks a second, on a desktop that holds
//! still, with somebody petted every few minutes; the clock then jumps to the next morning.
//! One line of JSON is printed per colony per sample — every `--sample` minutes, or once at the
//! end of each day: every bond experience since the last by kind, every pair's scores and
//! tally, and the journal's moments by kind. Nothing here reads a
//! field by name, so the same tool built from an earlier release can be run beside this one
//! and the two compared.
//!
//!   cargo run --release -p formiga-tools -- bonds-watch [--colony FILE]... [--seeds N]
//!       [--days N] [--hours N] [--sample MINUTES]

use crate::fixture_desktop;
use anyhow::{Context, Result, bail};
use formiga_core::*;
use std::collections::BTreeMap;
use time::{Duration, OffsetDateTime, macros::datetime};

const DT: f32 = 0.05;
const TICKS_PER_HOUR: i64 = 72_000;
/// Somebody is petted this often: six thousand ticks is five minutes.
const PET_EVERY: i64 = 6_000;

struct Options {
    colonies: Vec<String>,
    seeds: u8,
    days: i64,
    hours: i64,
    /// Minutes between samples; none is one at the end of each day.
    sample: Option<i64>,
}

fn options(args: &[String]) -> Result<Options> {
    let mut options = Options {
        colonies: Vec::new(),
        seeds: 3,
        days: 3,
        hours: 6,
        sample: None,
    };
    let mut args = args.iter();
    while let Some(arg) = args.next() {
        let mut value = || {
            args.next()
                .ok_or_else(|| anyhow::anyhow!("{arg} needs a value"))
        };
        match arg.as_str() {
            "--colony" => options.colonies.push(value()?.clone()),
            "--seeds" => options.seeds = value()?.parse()?,
            "--days" => options.days = value()?.parse()?,
            "--hours" => options.hours = value()?.parse()?,
            "--sample" => options.sample = Some(value()?.parse::<i64>()?.max(1)),
            other => bail!("unknown argument {other}"),
        }
    }
    Ok(options)
}

/// A colony grown from `seed` until every arrival the calendar offers has come.
fn grown(seed: u8, start: OffsetDateTime, desktop: &DesktopSnapshot) -> World {
    let created = start - Duration::days(121);
    let mut world = World::new([seed; 32], created, desktop);
    for day in 1..=120 {
        for _ in 0..40 {
            world.tick(created + Duration::days(day), DT, desktop);
        }
        world.drain_events().for_each(drop);
    }
    world
}

/// The name a moment or an experience goes by, without what it carries.
fn kind_of(value: &impl std::fmt::Debug) -> String {
    let text = format!("{value:?}");
    text.split(['(', ' ', '{']).next().unwrap_or("").to_owned()
}

fn watch(label: &str, mut world: World, start: OffsetDateTime, options: &Options) -> Result<()> {
    let desktop = fixture_desktop();
    for day in 0..options.days {
        let morning = start + Duration::days(day);
        let mut experiences: BTreeMap<String, u32> = BTreeMap::new();
        let ticks = options.hours * TICKS_PER_HOUR;
        let every = options.sample.map_or(ticks, |minutes| minutes * 1_200);
        for tick in 0..ticks {
            let now = morning + Duration::milliseconds(tick * 50);
            if tick % PET_EVERY == PET_EVERY / 2 && !world.save.creatures.is_empty() {
                let index = (tick / PET_EVERY) as usize % world.save.creatures.len();
                let creature = &world.save.creatures[index];
                let (creature_id, cursor) = (creature.id, creature.state.position);
                if world.handle_command(
                    WorldCommand::BeginInteraction {
                        creature_id,
                        cursor,
                    },
                    &desktop,
                ) {
                    world.handle_command(
                        WorldCommand::EndInteraction {
                            cursor,
                            velocity: Point::default(),
                        },
                        &desktop,
                    );
                }
            }
            world.tick(now, DT, &desktop);
            for event in world.drain_events() {
                if let WorldEvent::BondInteraction { experience, .. } = event {
                    *experiences.entry(kind_of(&experience)).or_default() += 1;
                }
            }
            if (tick + 1) % every == 0 || tick + 1 == ticks {
                report(
                    label,
                    &world,
                    day + 1,
                    (tick + 1) / 1_200,
                    options,
                    &experiences,
                );
                experiences.clear();
            }
        }
    }
    Ok(())
}

/// One line of JSON: the colony as it stands, and what its pairs have shared since the last.
fn report(
    label: &str,
    world: &World,
    day: i64,
    minute: i64,
    options: &Options,
    experiences: &BTreeMap<String, u32>,
) {
    let mut journal: BTreeMap<String, u32> = BTreeMap::new();
    for entry in &world.save.companion.journal {
        *journal.entry(kind_of(&entry.moment)).or_default() += 1;
    }
    let names: BTreeMap<String, &str> = world
        .save
        .creatures
        .iter()
        .map(|creature| (creature.id.to_string(), creature.name.as_str()))
        .collect();
    println!(
        "{}",
        serde_json::json!({
            "colony": label,
            "day": day,
            "minute": minute,
            "hours": options.hours,
            "names": names,
            "experiences": experiences,
            "relationships": world.save.relationships,
            "tallies": world.save.tallies,
            "journal": journal,
        })
    );
}

pub fn run(args: &[String]) -> Result<()> {
    let options = options(args)?;
    let desktop = fixture_desktop();
    let start = datetime!(2026-11-02 09:00 UTC);
    for path in &options.colonies {
        let save = SaveStore::new(path)
            .load()
            .with_context(|| format!("reading {path}"))?
            .with_context(|| format!("{path} is not there"))?;
        watch(path, World::from_save(save), start, &options)?;
    }
    for seed in 0..options.seeds {
        let seed = seed.wrapping_mul(37).wrapping_add(11);
        watch(
            &format!("seed {seed}"),
            grown(seed, start, &desktop),
            start,
            &options,
        )?;
    }
    Ok(())
}
