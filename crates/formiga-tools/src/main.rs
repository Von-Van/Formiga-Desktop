mod accessory_sheet;
mod app_icon;
mod arrival_sheet;
mod bonds_watch;
mod bridge_sheet;
mod cast;
mod catch_sheet;
mod climb_sheet;
mod colony_card;
mod creature_sheets;
mod cuteness_sheet;
mod decoration_sheet;
mod demo_images;
mod dev;
mod dev_art;
mod dev_catalog;
mod dev_save;
mod fall_sheet;
mod feelings_sheet;
mod fixtures;
mod forms_sheet;
mod fox_sheet;
mod habit_sheet;
mod home_yard_sheet;
mod magic_sheet;
mod palette_sheet;
mod pixels;
mod pose_sheets;
mod postcard;
mod prop_sheet;
mod shelter_sheet;
mod simulate;
mod soak;
mod social_preview;
mod sticker;
mod tick_bench;
mod train_sheet;
mod turn_sheet;
mod ui_sheet;
mod vignette_sheet;
mod village_life_sheet;
mod village_watch;
mod wonder_sheet;

use anyhow::Result;
use app_icon::app_icon;
use creature_sheets::{
    animation_preview, classic_sheet, contact_sheet, creature_card, expression_sheet,
    generation_sheet,
};
use demo_images::{demo_animation, hero_image};
use fixtures::{fixture_desktop, reference_creatures};
use home_yard_sheet::{home_yard_sheet, village_depth_sheet};
use pixels::{
    SCENE_CELL, blend_pixel, blit_canvas_scaled, blit_scaled, blit_scaled_anchor,
    blit_scaled_square_alpha, draw_rect_alpha, fill_gradient, fill_rect, write_png,
};
use pose_sheets::{
    activity_sheet, ambient_sheet, doings_sheet, gesture_face, gesture_sheet, hold_sheet,
    meal_sheet, motion_sheet, play_sheet, repertoire_sheet, rest_sheet, talk_sheet,
};
use shelter_sheet::shelter_sheet;
use simulate::simulate;
use std::path::PathBuf;

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("contact-sheet") => contact_sheet(output_argument(&args)),
        Some("generation-sheet") => generation_sheet(output_argument_with_default(
            &args,
            "docs/assets/generation-sheet.png",
        )),
        Some("classic-sheet") => classic_sheet(output_argument_with_default(
            &args,
            "docs/assets/classic-sheet.png",
        )),
        Some("face-sheet") => cuteness_sheet::face_sheet(output_argument_with_default(
            &args,
            "docs/assets/face-sheet.png",
        )),
        Some("temperament-sheet") => cuteness_sheet::temperament_sheet(
            output_argument_with_default(&args, "docs/assets/temperament-sheet.png"),
            &cast::cast_argument(&args)?,
        ),
        Some("cuteness-sheet") => cuteness_sheet::run(
            output_argument_with_default(&args, "cuteness-sheet.png"),
            cuteness_sheet::options(&args)?,
        ),
        Some("home-yard-sheet") => home_yard_sheet(output_argument_with_default(
            &args,
            "docs/assets/home-yard-sheet.png",
        )),
        Some("village-depth-sheet") => village_depth_sheet(output_argument_with_default(
            &args,
            "docs/assets/village-depth-sheet.png",
        )),
        Some("animation-preview") => animation_preview(
            output_argument_with_default(&args, "animation-preview.png"),
            seed_argument(&args),
        ),
        Some("expression-sheet") => expression_sheet(output_argument_with_default(
            &args,
            "docs/assets/expression-sheet.png",
        )),
        Some("fall-sheet") if args.iter().any(|arg| arg == "--animate") => fall_sheet::animate(
            output_argument_with_default(&args, "fall-sheet.gif"),
            args.iter().any(|arg| arg == "--extra"),
        ),
        Some("fall-sheet") => fall_sheet::sheet(
            output_argument_with_default(&args, "fall-sheet.png"),
            args.iter().any(|arg| arg == "--extra"),
        ),
        Some("motion-sheet") => motion_sheet(output_argument_with_default(
            &args,
            "docs/assets/motion-sheet.png",
        )),
        Some("doings-sheet") => doings_sheet(output_argument_with_default(
            &args,
            "docs/assets/doings-sheet.png",
        )),
        Some("talk-sheet") => talk_sheet(output_argument_with_default(
            &args,
            "docs/assets/talk-sheet.png",
        )),
        Some("play-sheet") => play_sheet(output_argument_with_default(
            &args,
            "docs/assets/play-sheet.png",
        )),
        Some("meal-sheet") => meal_sheet(output_argument_with_default(
            &args,
            "docs/assets/meal-sheet.png",
        )),
        Some("bridge-sheet") => {
            bridge_sheet::run(output_argument_with_default(&args, "bridge-sheet.png"))
        }
        Some("repertoire-sheet") => repertoire_sheet(output_argument_with_default(
            &args,
            "docs/assets/repertoire-sheet.png",
        )),
        Some("rest-sheet") => rest_sheet(output_argument_with_default(
            &args,
            "docs/assets/rest-sheet.png",
        )),
        Some("gesture-sheet") => gesture_sheet(output_argument_with_default(
            &args,
            "docs/assets/gesture-sheet.png",
        )),
        Some("decoration-sheet") => decoration_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/decoration-sheet.png",
        )),
        Some("catch-sheet") => catch_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/catch-sheet.png",
        )),
        Some("village-life-sheet") => village_life_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/village-life-sheet.png",
        )),
        Some("accessory-sheet") => accessory_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/accessory-sheet.png",
        )),
        Some("forms-sheet") => forms_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/forms-sheet.png",
        )),
        Some("fox-sheet") => fox_sheet::run(output_argument_with_default(&args, "fox-sheet.png")),
        Some("feelings-sheet") => feelings_sheet::run(
            output_argument_with_default(&args, "feelings-sheet.png"),
            &args,
        ),
        Some("magic-sheet") => {
            magic_sheet::run(output_argument_with_default(&args, "magic-sheet.png"))
        }
        Some("habit-sheet") => habit_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/habit-sheet.png",
        )),
        Some("vignette-sheet") => vignette_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/vignette-sheet.png",
        )),
        // With reduced motion it is a review sheet, not the documentation image.
        Some("activity-sheet") => {
            let reduced = args.iter().any(|arg| arg == "--reduced");
            activity_sheet(
                output_argument_with_default(
                    &args,
                    if reduced {
                        "activity-sheet-reduced.png"
                    } else {
                        "docs/assets/activity-sheet.png"
                    },
                ),
                reduced,
            )
        }
        Some("ambient-sheet") => ambient_sheet(output_argument_with_default(
            &args,
            "docs/assets/ambient-sheet.png",
        )),
        Some("hold-sheet") => hold_sheet(output_argument_with_default(&args, "hold-sheet.png")),
        Some("turn-sheet") if args.iter().any(|arg| arg == "--wearables") => {
            turn_sheet::wearables(output_argument_with_default(&args, "turn-wearables.png"))
        }
        Some("turn-sheet") if args.iter().any(|arg| arg == "--anatomy") => {
            turn_sheet::anatomy(output_argument_with_default(&args, "anatomy-sheet.png"))
        }
        Some("turn-sheet") if args.iter().any(|arg| arg == "--animate") => {
            turn_sheet::animate(output_argument_with_default(&args, "turn-walks.gif"), &args)
        }
        Some("turn-sheet") => {
            turn_sheet::run(output_argument_with_default(&args, "turn-sheet.png"), &args)
        }
        Some("climb-sheet") if args.iter().any(|arg| arg == "--animate") => {
            climb_sheet::animate(output_argument_with_default(&args, "climb.gif"), &args)
        }
        Some("climb-sheet") => climb_sheet::climb_sheet(
            output_argument_with_default(&args, "climb-sheet.png"),
            &args,
        ),
        Some("ui-sheet") => ui_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/ui-sheet.png",
        )),
        Some("hero-image") => {
            hero_image(output_argument_with_default(&args, "docs/assets/hero.png"))
        }
        Some("demo-animation") => demo_animation(
            output_argument_with_default(&args, "docs/assets/formiga-demo.gif"),
            &cast::cast_argument(&args)?,
        ),
        Some("social-preview") => social_preview::social_preview(
            output_argument_with_default(&args, "docs/assets/social-preview.png"),
            &cast::cast_argument(&args)?,
        ),
        Some("itch-cover") => social_preview::itch_cover(output_argument_with_default(
            &args,
            "packaging/itch/cover.png",
        )),
        Some("app-icon") => app_icon(
            output_argument_with_default(&args, "packaging/shared"),
            source_argument(&args),
        ),
        Some("arrival-sheet") => {
            arrival_sheet::run(output_argument_with_default(&args, "arrival-sheet.png"))
        }
        Some("train-sheet") => train_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/train-sheet.png",
        )),
        Some("wonder-sheet") => wonder_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/wonder-sheet.png",
        )),
        Some("prop-sheet") => prop_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/prop-sheet.png",
        )),
        Some("shelter-sheet") => shelter_sheet(output_argument_with_default(
            &args,
            "docs/assets/shelter-sheet.png",
        )),
        Some("village-palette-sheet") => palette_sheet::run(output_argument_with_default(
            &args,
            "docs/assets/village-palette-sheet.png",
        )),
        Some("creature-card") => creature_card(output_argument_with_default(
            &args,
            "docs/assets/creature-card.png",
        )),
        Some("sticker") => sticker::run(
            output_argument_with_default(&args, "docs/assets/sticker-wave.gif"),
            sticker::clip_argument(&args)?,
            sticker::scale_argument(&args)?,
            sticker::seed_argument(&args)?,
            &cast::cast_argument(&args)?,
        ),
        Some("colony-card") => colony_card::run(output_argument_with_default(
            &args,
            "docs/assets/colony-card.png",
        )),
        Some("postcard") => postcard::run(
            output_argument_with_default(&args, "docs/assets/postcard.png"),
            postcard::scene_argument(&args)?,
            &postcard::caption_argument(&args),
            &cast::cast_argument(&args)?,
        ),
        Some("postcard-sheet") => postcard::sheet(
            output_argument_with_default(&args, "docs/assets/postcards.png"),
            &cast::cast_argument(&args)?,
        ),
        Some("tick-bench") => tick_bench::run(&args[2..]),
        Some("soak") => soak::run(&args[2..]),
        Some("village-watch") => village_watch::run(&args[2..]),
        Some("bonds-watch") => bonds_watch::run(&args[2..]),
        Some("dev") => dev::run(&args[2..]),
        Some("simulate") => simulate(
            args.get(2)
                .and_then(|value| value.parse().ok())
                .unwrap_or(181),
        ),
        _ => {
            eprintln!(
                "usage:\n  formiga-tools contact-sheet [--output PATH]\n  formiga-tools generation-sheet [--output PATH]\n  formiga-tools classic-sheet [--output PATH]\n  formiga-tools face-sheet [--output PATH]\n  formiga-tools temperament-sheet [--cast NAME@COLONY.json|four-pawed[:N]]... [--output PATH]\n  formiga-tools cuteness-sheet [--count N] [--seed NUMBER] [--edition details|archetypes|original] [--ratings FILE] [--output PATH]\n  formiga-tools home-yard-sheet [--output PATH]\n  formiga-tools village-depth-sheet [--output PATH]\n  formiga-tools animation-preview [--seed NUMBER] [--output PATH]\n  formiga-tools expression-sheet [--output PATH]\n  formiga-tools gesture-sheet [--output PATH]\n  formiga-tools motion-sheet [--output PATH]\n  formiga-tools fall-sheet [--extra] [--animate] [--output PATH]\n  formiga-tools rest-sheet [--output PATH]\n  formiga-tools bridge-sheet [--output PATH]\n  formiga-tools repertoire-sheet [--output PATH]\n  formiga-tools doings-sheet [--output PATH]\n  formiga-tools meal-sheet [--output PATH]\n  formiga-tools play-sheet [--output PATH]\n  formiga-tools talk-sheet [--output PATH]\n  formiga-tools fox-sheet [--output PATH]\n  formiga-tools habit-sheet [--output PATH]\n  formiga-tools feelings-sheet [--moments] [--colony COLONY.json] [--output PATH]\n  formiga-tools magic-sheet [--output PATH]\n  formiga-tools vignette-sheet [--output PATH]\n  formiga-tools forms-sheet [--output PATH]\n  formiga-tools activity-sheet [--reduced] [--output PATH]\n  formiga-tools ambient-sheet [--output PATH]\n  formiga-tools hold-sheet [--output PATH]\n  formiga-tools climb-sheet [--animate] [--colony COLONY.json] [--cast NAME@COLONY.json]... [--output PATH]\n  formiga-tools turn-sheet [--animate] [--colony COLONY.json] [--cast NAME@COLONY.json]... [--output PATH]\n  formiga-tools prop-sheet [--output PATH]\n  formiga-tools wonder-sheet [--output PATH]\n  formiga-tools arrival-sheet [--output PATH]\n  formiga-tools train-sheet [--output PATH]\n  formiga-tools ui-sheet [--output PATH]\n  formiga-tools social-preview [--cast NAME@COLONY.json|four-pawed[:N]]... [--output PATH]\n  formiga-tools itch-cover [--output PATH]\n  formiga-tools hero-image [--output PATH]\n  formiga-tools demo-animation [--cast NAME@COLONY.json|four-pawed[:N]]... [--output PATH]\n  formiga-tools app-icon [--source PNG] [--output DIRECTORY]\n  formiga-tools shelter-sheet [--output PATH]\n  formiga-tools decoration-sheet [--output PATH]\n  formiga-tools village-palette-sheet [--output PATH]\n  formiga-tools creature-card [--output PATH]\n  formiga-tools sticker [--seed NUMBER | --cast NAME@COLONY.json|four-pawed[:N]] [--clip NAME] [--scale 4|8] [--output PATH]\n  formiga-tools colony-card [--output PATH]\n  formiga-tools postcard [--scene nap|picnic|play|dusk] [--caption TEXT] [--cast ...]... [--output PATH]\n  formiga-tools postcard-sheet [--cast NAME@COLONY.json|four-pawed[:N]]... [--output PATH]\n  formiga-tools simulate [DAYS]\n  formiga-tools tick-bench [--ticks N] [--warmup N] [FILTER]\n  formiga-tools village-watch [--minutes N] [--seeds N] [--residents 1,3,6] [--bare]\n  formiga-tools bonds-watch [--colony FILE]... [--seeds N] [--days N] [--hours N]\n  formiga-tools soak [--colonies N] [--days N] [--seed N] [--threads N] [--damage N] [--only N] [--out DIR]\n  formiga-tools dev fixtures | fixture NAME --out DIR [--now-unix SECONDS] | check-fixtures | capture NAME --out PNG [--now-unix SECONDS] | catalog | art-check --out DIR [--kind KIND] | fits NAME | save FILE"
            );
            Ok(())
        }
    }
}

fn output_argument(args: &[String]) -> PathBuf {
    output_argument_with_default(args, "contact-sheet.png")
}

fn output_argument_with_default(args: &[String], default: &str) -> PathBuf {
    args.windows(2)
        .find(|window| window[0] == "--output")
        .map(|window| PathBuf::from(&window[1]))
        .unwrap_or_else(|| PathBuf::from(default))
}

fn seed_argument(args: &[String]) -> u64 {
    args.windows(2)
        .find(|window| window[0] == "--seed")
        .and_then(|window| window[1].parse().ok())
        .unwrap_or(17)
}

fn source_argument(args: &[String]) -> PathBuf {
    args.windows(2)
        .find(|window| window[0] == "--source")
        .map(|window| PathBuf::from(&window[1]))
        .unwrap_or_else(|| PathBuf::from("packaging/shared/Formiga-mascot-master.png"))
}
