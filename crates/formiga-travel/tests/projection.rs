//! The projection from Desktop's colony to a travel snapshot: deterministic, complete enough to
//! draw every traveler exactly, and holding nothing about the desktop the colony lives on.

mod common;

use common::{MADE, colony, farm_colony, with_feelings};
use formiga_art::{AccessoryArt, BodyClip, CreatureRenderer, MotionSignature, palette_for};
use formiga_core::{ActionKind, Edition, Gesture};
use formiga_travel::*;
use serde_json::Value;

fn session() -> SessionId {
    SessionId::parse("0f1e2d3c4b5a69788796a5b4c3d2e1f0").unwrap()
}

fn snapshot_of(save: &formiga_core::SaveFile) -> TravelSnapshot {
    project_colony(save, session(), MADE, "0.66.1").expect("a colony can be described")
}

#[test]
fn the_same_colony_gives_the_same_snapshot_byte_for_byte() {
    for seed in [3, 41, 200] {
        let save = colony(seed);
        let first = encode(&snapshot_of(&save)).unwrap();
        let second = encode(&snapshot_of(&save.clone())).unwrap();
        assert_eq!(first, second, "colony {seed}");
        let read: TravelSnapshot = decode(&first).unwrap();
        assert_eq!(
            read,
            snapshot_of(&save),
            "colony {seed} reads back as itself"
        );
    }
}

#[test]
fn the_test_colony_has_one_of_everything() {
    let save = colony(3);
    let editions: Vec<_> = save
        .creatures
        .iter()
        .map(|creature| creature.appearance.design.map(|design| design.edition()))
        .collect();
    for wanted in [
        None,
        Some(Edition::Original),
        Some(Edition::Archetypes),
        Some(Edition::Details),
    ] {
        assert!(
            editions.contains(&wanted),
            "{wanted:?} missing from {editions:?}"
        );
    }
    assert!(
        save.creatures.iter().any(|creature| creature
            .appearance
            .design
            .is_some_and(|d| !d.classic.is_modular())),
        "a classic-parts recipe"
    );
    assert!(
        save.creatures
            .iter()
            .any(|creature| !creature.role.is_adult())
    );
    assert_eq!(save.creatures.len(), formiga_core::MAX_COLONY_CREATURES);
}

#[test]
fn every_look_crosses_exactly_and_draws_the_same() {
    for seed in [3, 41, 200] {
        let save = colony(seed);
        let snapshot: TravelSnapshot = decode(&encode(&snapshot_of(&save)).unwrap()).unwrap();
        assert_eq!(snapshot.travelers.len(), save.creatures.len());
        let members: Vec<_> = save
            .creatures
            .iter()
            .map(|creature| palette_for(&creature.appearance))
            .collect();
        for (creature, traveler) in save.creatures.iter().zip(&snapshot.travelers) {
            assert_eq!(traveler.id, TravelerId(creature.id));
            let genome = traveler.appearance.to_genome().unwrap();
            assert_eq!(genome, creature.appearance, "{}'s look", creature.name);
            let stand_in = traveler.to_creature().unwrap();
            assert_eq!(stand_in.appearance, creature.appearance);
            assert_eq!(
                stand_in.display_scale_percent,
                creature.display_scale_percent
            );
            assert_eq!(stand_in.role, creature.role);
            assert_eq!(stand_in.accessory, creature.accessory);
            assert_eq!(stand_in.memory.habits, creature.memory.habits);
            assert_eq!(stand_in.temperament().kind, creature.temperament().kind);
            assert_eq!(
                stand_in.traits(),
                creature.traits(),
                "{}'s traits",
                creature.name
            );
            assert_eq!(
                MotionSignature::for_creature(&stand_in),
                MotionSignature::for_creature(creature),
                "{} keeps its own pace",
                creature.name
            );
            assert_eq!(
                traveler
                    .motion
                    .celebration
                    .map(formiga_core::Celebration::from),
                Some(formiga_core::Celebration::for_creature(creature)),
                "{} celebrates its own way",
                creature.name
            );
            assert_eq!(
                traveler.character.trait_ids,
                creature.traits().map(Trait::from).to_vec(),
                "{}'s traits travel by identifier, in the order its profile shows them",
                creature.name
            );
            let home_dress = creature
                .accessory
                .map(|accessory| AccessoryArt::resolve(accessory, save.colony_seed, &members));
            let travel_dress = traveler.accessory.map(|accessory| accessory.to_art());
            assert_eq!(travel_dress, home_dress, "{}'s accessory", creature.name);
            for (clip, frame) in [
                (BodyClip::Action(ActionKind::Idle), 0),
                (BodyClip::Action(ActionKind::Traverse), 3),
                (BodyClip::Gesture(Gesture::Reach), 1),
            ] {
                let at_home = CreatureRenderer::render_dressed_body_frame(
                    &creature.appearance,
                    home_dress,
                    clip,
                    frame,
                    false,
                );
                let away = CreatureRenderer::render_dressed_body_frame(
                    &genome,
                    travel_dress,
                    clip,
                    frame,
                    false,
                );
                assert!(
                    at_home.canvas.pixels() == away.canvas.pixels(),
                    "{} is drawn differently away from home",
                    creature.name
                );
            }
        }
    }
}

/// Every key anywhere in a JSON document.
fn keys(value: &Value, into: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (key, inner) in map {
                into.push(key.clone());
                keys(inner, into);
            }
        }
        Value::Array(items) => items.iter().for_each(|item| keys(item, into)),
        _ => {}
    }
}

#[test]
fn the_snapshot_holds_nothing_about_the_desktop_or_the_colony_file() {
    let save = colony(41);
    let bytes = encode(&snapshot_of(&save)).unwrap();
    let value: Value = serde_json::from_slice(&bytes).unwrap();
    let mut found = Vec::new();
    keys(&value, &mut found);
    for desktop_only in [
        "position",
        "velocity",
        "surface",
        "monitor",
        "monitor_id",
        "display",
        "display_key",
        "window",
        "window_key",
        "windows",
        "cursor",
        "bounds",
        "usable_bounds",
        "drives",
        "routines",
        "memory",
        "tendencies",
        "behavior_seed",
        "colony_seed",
        "settings",
        "habitat",
        "journal",
        "home",
        "visitors",
        "state",
        "leaning",
        "save_version",
        "application_occlusion_rules",
        "kept",
    ] {
        assert!(
            !found.iter().any(|key| key == desktop_only),
            "the snapshot carries {desktop_only:?}"
        );
    }
    let top: std::collections::BTreeSet<_> = value
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        top,
        std::collections::BTreeSet::from([
            "format",
            "version",
            "min_reader_version",
            "session_id",
            "colony_id",
            "created_at_utc",
            "desktop_version",
            "capabilities",
            "accepts_souvenirs",
            "travelers",
            "relationships",
            "standings",
            "presentation",
        ])
    );
    // The colony's own seed is never written, in any spelling.
    let text = String::from_utf8(bytes).unwrap();
    let seed_hex: String = save
        .colony_seed
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    assert!(!text.contains(&seed_hex));
}

#[test]
fn bonds_cross_as_bands_between_travelers_only() {
    let mut save = colony(200);
    let first = save.creatures[0].id;
    // A bond with somebody no longer in the colony is not carried.
    let mut stray = formiga_core::CreatureRelationship::new(first, 0xdead_beef).unwrap();
    stray.affinity = 200;
    save.relationships.push(stray);
    let snapshot = snapshot_of(&save);
    let pairs = save.creatures.len() * (save.creatures.len() - 1) / 2;
    assert_eq!(snapshot.relationships.len(), pairs);
    assert!(
        snapshot
            .relationships
            .windows(2)
            .all(|w| (w[0].a, w[0].b) < (w[1].a, w[1].b))
    );
    for pair in &snapshot.relationships {
        let bond = formiga_core::relationship_between(&save.relationships, pair.a.0, pair.b.0)
            .expect("the pair is in the colony");
        assert_eq!(pair.affinity, Band::of(bond.affinity));
        assert_eq!(pair.familiarity, Band::of(bond.familiarity));
        assert_eq!(pair.playfulness, Band::of(bond.playfulness));
        assert_eq!(pair.avoidance, Band::of(bond.avoidance));
    }
    let bands: std::collections::BTreeSet<_> = snapshot
        .relationships
        .iter()
        .map(|pair| pair.affinity)
        .collect();
    assert!(bands.len() >= 3, "the colony spans the bands: {bands:?}");
}

#[test]
fn names_and_profiles_are_plain_text_when_they_leave() {
    let mut save = colony(3);
    save.creatures[0].name = "\u{202E}wollaM".to_owned();
    save.creatures[1].name = "  Biscuit\u{2066}  ".to_owned();
    save.creatures[2].name = "\u{200B}".to_owned();
    let snapshot = snapshot_of(&save);
    assert_eq!(snapshot.travelers[0].name, "wollaM");
    assert_eq!(snapshot.travelers[1].name, "Biscuit");
    assert_eq!(snapshot.travelers[2].name, "Companion");
    for traveler in &snapshot.travelers {
        assert!(is_sanitized(
            &traveler.character.phrase,
            limits::MAX_PHRASE_CHARS
        ));
        assert_eq!(traveler.character.traits.len(), 3);
    }
}

#[test]
fn the_little_one_travels_with_its_adult() {
    let save = colony(3);
    let snapshot = snapshot_of(&save);
    let mini = snapshot
        .travelers
        .iter()
        .find(|traveler| matches!(traveler.role, TravelRole::Mini { .. }))
        .unwrap();
    let TravelRole::Mini { parent_id } = mini.role else {
        unreachable!()
    };
    assert_eq!(
        snapshot.traveler(parent_id).unwrap().role,
        TravelRole::Adult
    );
    assert!(mini.scale_percent < 100);
    assert!(
        mini.appearance.logical_size
            < snapshot
                .traveler(parent_id)
                .unwrap()
                .appearance
                .logical_size
    );
}

#[test]
fn the_owners_reduced_motion_goes_with_them() {
    let mut save = colony(3);
    assert!(!snapshot_of(&save).presentation.reduce_motion);
    save.settings.reduce_motion = true;
    assert!(snapshot_of(&save).presentation.reduce_motion);
}

#[test]
fn a_colony_with_nobody_in_it_is_not_sent() {
    let mut save = colony(3);
    save.creatures.clear();
    assert!(matches!(
        project_colony(&save, session(), MADE, "0.66.1"),
        Err(ProjectionError::Empty)
    ));
}

#[test]
fn a_snapshot_that_does_not_add_up_is_refused_both_ways() {
    let snapshot = snapshot_of(&colony(3));
    let mut cases: Vec<(&str, TravelSnapshot)> = Vec::new();
    let mut twin = snapshot.clone();
    twin.travelers[1].id = twin.travelers[0].id;
    cases.push(("twins", twin));
    let mut orphan = snapshot.clone();
    let mini = orphan
        .travelers
        .iter()
        .position(|t| matches!(t.role, TravelRole::Mini { .. }))
        .unwrap();
    orphan.travelers[mini].role = TravelRole::Mini {
        parent_id: TravelerId(1),
    };
    cases.push(("orphan", orphan));
    let mut crowd = snapshot.clone();
    while crowd.travelers.len() <= limits::MAX_TRAVELERS {
        let mut extra = crowd.travelers[0].clone();
        extra.id = TravelerId(crowd.travelers.len() as u64 + 1000);
        extra.role = TravelRole::Adult;
        crowd.travelers.push(extra);
    }
    cases.push(("crowd", crowd));
    let mut hostile = snapshot.clone();
    hostile.travelers[0].name = "Mallow\u{202E}".to_owned();
    cases.push(("hostile name", hostile));
    let mut giant = snapshot.clone();
    giant.travelers[0].appearance.logical_size = 200;
    cases.push(("giant", giant));
    let mut stray = snapshot.clone();
    stray.relationships[0].b = TravelerId(99);
    cases.push(("stray bond", stray));
    let mut nonsense = snapshot.clone();
    nonsense.travelers[0].character.axes.social = f32::NAN;
    cases.push(("nonsense", nonsense));
    let mut souvenir_twice = snapshot.clone();
    souvenir_twice
        .accepts_souvenirs
        .push("picnic_ribbon".to_owned());
    cases.push(("souvenir twice", souvenir_twice));
    let mut souvenir_path = snapshot.clone();
    souvenir_path.accepts_souvenirs[0] = "../colony.json".to_owned();
    cases.push(("souvenir path", souvenir_path));
    let mut souvenir_flood = snapshot.clone();
    souvenir_flood.accepts_souvenirs = (0..=limits::MAX_SOUVENIRS)
        .map(|index| format!("souvenir_{index}"))
        .collect();
    cases.push(("souvenir flood", souvenir_flood));
    let mut unknown = snapshot;
    unknown.travelers[0].appearance.design = Some(DesignRecipe {
        parts: "ff".repeat(20),
        details: None,
    });
    cases.push(("unknown recipe", unknown));
    for (what, case) in cases {
        assert!(encode(&case).is_err(), "{what} was written");
        let bytes = serde_json::to_vec(&case).unwrap();
        assert!(decode::<TravelSnapshot>(&bytes).is_err(), "{what} was read");
    }
}

#[test]
fn a_snapshot_asks_for_the_oldest_reader_that_can_draw_everyone() {
    for seed in [3, 41, 200] {
        let save = colony(seed);
        let snapshot = snapshot_of(&save);
        assert_eq!(snapshot.version, TRAVEL_FORMAT_VERSION);
        assert_eq!(
            snapshot.min_reader_version,
            reader_for_colony(&save),
            "colony {seed}"
        );
        // Every edition before anatomy is drawn by the first travel version, so an older Hill can
        // still host any colony without it; a companion with anatomy needs version 7.
        let anatomy = save.creatures.iter().any(|creature| {
            creature
                .appearance
                .design
                .is_some_and(|design| design.edition() == Edition::Anatomy)
        });
        assert_eq!(snapshot.min_reader_version, if anatomy { 7 } else { 1 });
    }
}

/// What a Formiga Hill built on Desktop 0.69.0 (travel version 6) can read. Its own rules were:
/// a document whose `min_reader_version` is at most 6 is read whatever its `version` says, and a
/// recipe's details are read only if every part is within what 0.69.0 drew (wings 2, horns 2,
/// belly 1, tip 2), the way its `DetailParts::from_bytes` and `bounded` refused anything else.
fn a_0_69_0_hill_reads(snapshot: &TravelSnapshot) -> bool {
    const TRAVEL_6: u32 = 6;
    snapshot.min_reader_version <= TRAVEL_6
        && snapshot.travelers.iter().all(|traveler| {
            traveler
                .appearance
                .design
                .as_ref()
                .and_then(|recipe| recipe.details.as_deref())
                .is_none_or(|hex| {
                    let byte =
                        |at: usize| u8::from_str_radix(&hex[at * 2..at * 2 + 2], 16).unwrap();
                    let (parts, more) = (byte(0), byte(1));
                    (parts & 0x0f) <= 2
                        && (parts >> 4) <= 2
                        && (more & 0x0f) <= 1
                        && (more >> 4) <= 2
                })
        })
}

/// Every colony without a companion carrying anatomy — every colony that exists today — is
/// written as travel version 7 but still asks for reader 1, and a Hill built on 0.69.0 reads it
/// as it always has; one with anatomy asks for 7 and that Hill turns it away as too new.
#[test]
fn a_colony_without_anatomy_still_travels_to_a_0_69_0_hill() {
    for seed in [3, 41, 200] {
        let save = colony(seed);
        assert!(save.creatures.iter().all(|creature| {
            creature
                .appearance
                .design
                .is_none_or(|design| design.edition() != Edition::Anatomy)
        }));
        let snapshot = snapshot_of(&save);
        assert_eq!(
            snapshot.version, TRAVEL_FORMAT_VERSION,
            "written as this build's travel version"
        );
        assert_eq!(snapshot.min_reader_version, 1, "read by every Hill");
        assert!(a_0_69_0_hill_reads(&snapshot), "colony {seed}");
    }
    // Colonies made today, each a few companions from the generator new companions come from.
    for seed in 0..40_u8 {
        let desktop = formiga_core::DesktopSnapshot::default();
        let save = formiga_core::World::new([seed; 32], MADE, &desktop).save;
        let anatomy = save.creatures.iter().any(|creature| {
            creature
                .appearance
                .design
                .is_some_and(|design| design.edition() == Edition::Anatomy)
        });
        let snapshot = snapshot_of(&save);
        assert_eq!(a_0_69_0_hill_reads(&snapshot), !anatomy, "colony {seed}");
        assert_eq!(snapshot.min_reader_version, if anatomy { 7 } else { 1 });
    }
}

#[test]
fn a_companion_with_anatomy_asks_for_travel_version_7() {
    let mut save = colony(3);
    let design = save
        .creatures
        .iter()
        .find_map(|creature| creature.appearance.design.filter(|d| d.archetype > 0))
        .expect("an archetype recipe");
    let mut worn = formiga_core::Anatomy::Ruff.put_on(design, [240, 230, 210]);
    if !worn.details.has_anatomy() {
        worn = formiga_core::Anatomy::Brush.put_on(design, [240, 230, 210]);
    }
    assert_eq!(worn.edition(), Edition::Anatomy);
    for creature in &mut save.creatures {
        if creature.appearance.design == Some(design) {
            formiga_core::apply_creature_design(creature, Some(worn));
        }
    }
    assert_eq!(reader_for_colony(&save), 7);
    let snapshot = snapshot_of(&save);
    assert_eq!(snapshot.min_reader_version, 7);
    let bytes = encode(&snapshot).unwrap();
    let read: TravelSnapshot = decode(&bytes).unwrap();
    assert_eq!(read, snapshot);
}

#[test]
fn the_souvenirs_desktop_keeps_say_nothing_about_the_colony() {
    let every: Vec<String> = formiga_core::Souvenir::ALL
        .map(|souvenir| souvenir.id().to_owned())
        .to_vec();
    let mut brought_some_home = colony(200);
    brought_some_home.trips.souvenirs = vec![formiga_core::SouvenirRecord {
        souvenir: formiga_core::Souvenir::FairTicket,
        brought_home_at_utc: MADE,
    }];
    for save in [colony(3), colony(41), brought_some_home] {
        let snapshot = snapshot_of(&save);
        assert!(snapshot.offers(Capability::Souvenirs));
        assert_eq!(snapshot.accepts_souvenirs, every);
        for souvenir in formiga_core::Souvenir::ALL {
            assert!(snapshot.accepts_souvenir(souvenir.id()));
        }
        assert!(!snapshot.accepts_souvenir("acorn-badge"));
    }
    // A receipt can bring every one of them home along with the visit.
    assert!(formiga_core::Souvenir::ALL.len() < limits::MAX_EFFECTS);
    assert!(formiga_core::Souvenir::ALL.len() <= limits::MAX_SOUVENIRS);
}

#[test]
fn a_souvenir_on_the_list_is_kept_only_while_the_capability_is_offered() {
    let mut snapshot = snapshot_of(&colony(3));
    snapshot
        .capabilities
        .retain(|capability| *capability != Capability::Souvenirs);
    assert!(!snapshot.accepts_souvenir("picnic_ribbon"));
}

/// A form sculpted in Formiga Farm travels as itself, with the companion recipe Desktop keeps
/// beside it, so a reader from before version 6 still draws the nearest companion in its colours.
/// It asks nothing more of a reader than any other colony does.
#[test]
fn a_sculpted_form_travels_as_itself_with_its_recipe_beside_it() {
    let plain = colony(3);
    let save = farm_colony(3);
    let sculpted = &save.creatures[1];
    let sculpt = sculpted.appearance.sculpt.clone().expect("a sculpted form");
    let snapshot = snapshot_of(&save);
    assert_eq!(
        snapshot.min_reader_version,
        snapshot_of(&plain).min_reader_version
    );
    let traveler = snapshot.traveler(TravelerId(sculpted.id)).unwrap();
    assert_eq!(traveler.appearance.sculpt.as_ref(), Some(&sculpt));
    let genome = traveler.appearance.to_genome().unwrap();
    assert_eq!(genome, sculpted.appearance);
    assert_eq!(genome.design, sculpted.appearance.design);
    let written = String::from_utf8(encode(&snapshot).unwrap()).unwrap();
    assert_eq!(
        written.matches("\"sculpt\"").count(),
        1,
        "only the sculpted one says so"
    );
    let read: TravelSnapshot = decode(written.as_bytes()).unwrap();
    assert_eq!(read, snapshot);
}

/// What a reader from before version 6 makes of a sculpted traveler: the recipe it always drew,
/// because the sculpt is a field it ignores.
#[test]
fn a_reader_without_sculpts_draws_the_recipe_kept_beside_one() {
    let save = farm_colony(3);
    let mut value = serde_json::to_value(snapshot_of(&save)).unwrap();
    for traveler in value["travelers"].as_array_mut().unwrap() {
        traveler["appearance"]
            .as_object_mut()
            .unwrap()
            .remove("sculpt");
    }
    let read: TravelSnapshot = decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    let sculpted = &save.creatures[1];
    let genome = read
        .traveler(TravelerId(sculpted.id))
        .unwrap()
        .appearance
        .to_genome()
        .unwrap();
    assert_eq!(genome.sculpt, None);
    assert_eq!(genome.design, sculpted.appearance.design);
}

/// A sculpt from a newer design model, on a plan or with a part this build does not know, is left
/// behind: the traveler is drawn as its recipe, and the colony still visits.
#[test]
fn a_sculpt_this_build_cannot_read_is_left_behind_for_its_recipe() {
    let save = farm_colony(3);
    let sculpted = &save.creatures[1];
    let index = save
        .creatures
        .iter()
        .position(|creature| creature.id == sculpted.id)
        .unwrap();
    for (field, value) in [("plan", "sea_serpent"), ("face_template", "wide")] {
        let mut written = serde_json::to_value(snapshot_of(&save)).unwrap();
        written["travelers"][index]["appearance"]["sculpt"][field] = value.into();
        let read: TravelSnapshot = decode(&serde_json::to_vec(&written).unwrap())
            .unwrap_or_else(|error| panic!("an unknown {field}: {error}"));
        let appearance = &read.travelers[index].appearance;
        assert_eq!(appearance.sculpt, None, "an unknown {field}");
        assert_eq!(
            appearance.to_genome().unwrap().design,
            sculpted.appearance.design
        );
    }
}

/// A sculpt this build can read but Desktop would never keep is refused, as any other look out of
/// bounds is: one out of range, and one with no recipe beside it for older readers.
#[test]
fn a_sculpt_desktop_would_not_keep_is_refused_both_ways() {
    let save = farm_colony(3);
    let snapshot = snapshot_of(&save);
    let index = snapshot
        .travelers
        .iter()
        .position(|traveler| traveler.appearance.sculpt.is_some())
        .unwrap();
    let mut out_of_range = snapshot.clone();
    out_of_range.travelers[index]
        .appearance
        .sculpt
        .as_mut()
        .unwrap()
        .shape
        .head = 200;
    let mut no_recipe = snapshot;
    no_recipe.travelers[index].appearance.design = None;
    for (what, case) in [("out of range", out_of_range), ("no recipe", no_recipe)] {
        assert!(encode(&case).is_err(), "{what} was written");
        let bytes = serde_json::to_vec(&case).unwrap();
        assert!(decode::<TravelSnapshot>(&bytes).is_err(), "{what} was read");
    }
}

/// A companion drawn as the Echo Fox on the desktop is a fox wherever it goes, and one that is
/// not says nothing about foxes at all, so a colony out of the mode reads exactly as it did.
#[test]
fn an_echo_fox_travels_as_a_fox_and_nobody_else_mentions_one() {
    let plain = colony(3);
    let written = String::from_utf8(encode(&snapshot_of(&plain)).unwrap()).unwrap();
    assert!(!written.contains("echo_fox"));

    let mut foxes = plain.clone();
    for creature in &mut foxes.creatures {
        creature.appearance.echo_fox = true;
    }
    let snapshot = snapshot_of(&foxes);
    assert_eq!(
        snapshot.min_reader_version,
        snapshot_of(&plain).min_reader_version
    );
    let read: TravelSnapshot = decode(&encode(&snapshot).unwrap()).unwrap();
    for (traveler, creature) in read.travelers.iter().zip(&foxes.creatures) {
        let arrived = traveler.to_creature().unwrap();
        assert!(arrived.appearance.echo_fox);
        let fox = |appearance| {
            CreatureRenderer::render_body_frame(appearance, ActionKind::Idle, 0, false).canvas
        };
        assert_eq!(fox(&arrived.appearance), fox(&creature.appearance));
    }
}

/// The sample colony's first four adults, lowest first in the order the colony keeps them.
fn adults(save: &formiga_core::SaveFile) -> [TravelerId; 4] {
    let ids: Vec<_> = save
        .creatures
        .iter()
        .filter(|creature| creature.role.is_adult())
        .map(|creature| TravelerId(creature.id))
        .take(4)
        .collect();
    ids.try_into().unwrap()
}

#[test]
fn every_travelling_pair_stands_as_desktop_words_it() {
    let mut save = with_feelings(colony(3));
    let first = save.creatures[0].id;
    // A bond with somebody no longer in the colony says nothing on the trip.
    let mut stray = formiga_core::CreatureRelationship::new(first, 0xdead_beef).unwrap();
    stray.wariness = [200, 200];
    save.relationships.push(stray);
    let snapshot = snapshot_of(&save);
    assert_eq!(snapshot.standings.len(), snapshot.relationships.len());
    for pair in &snapshot.standings {
        let bond = formiga_core::relationship_between(&save.relationships, pair.a.0, pair.b.0)
            .expect("the pair is in the colony");
        let creature = |id: TravelerId| save.creatures.iter().find(|c| c.id == id.0).unwrap();
        let desktop = formiga_core::Standing::between(creature(pair.a), creature(pair.b), bond);
        assert_eq!(pair.standing, Standing::from(desktop));
        assert_eq!(
            pair.felt_by,
            if desktop.felt_by_first() {
                Some(pair.a)
            } else if desktop.felt_by_second() {
                Some(pair.b)
            } else {
                None
            }
        );
        assert_eq!(snapshot.standing(pair.b, pair.a), Some(pair));
    }
    assert!(
        !snapshot
            .feelings
            .iter()
            .any(|feeling| feeling.who.0 == 0xdead_beef || feeling.about.0 == 0xdead_beef)
    );
}

#[test]
fn shy_cross_and_rival_companions_say_so_from_the_side_that_feels_it() {
    let save = with_feelings(colony(3));
    let [first, second, third, fourth] = adults(&save);
    let snapshot = snapshot_of(&save);
    let shy = snapshot.standing(second, third).unwrap();
    assert_eq!((shy.standing, shy.felt_by), (Standing::ShyOf, Some(second)));
    assert_eq!(
        snapshot.standing(third, fourth).unwrap().standing,
        Standing::Rivals
    );
    let cross = snapshot.standing(fourth, first).unwrap();
    assert_eq!(
        (cross.standing, cross.felt_by),
        (Standing::CrossWith, Some(first))
    );
    assert_eq!(
        snapshot.feeling(second, third),
        Some(&Feeling {
            who: second,
            about: third,
            wariness: Band::Medium,
            irritation: Band::None,
        })
    );
    assert_eq!(
        snapshot.feeling(first, fourth).unwrap().irritation,
        Band::High
    );
    assert_eq!(
        snapshot.feeling(third, fourth).unwrap().irritation,
        Band::Medium
    );
    // A feeling that does not show stays home, and nobody feels anything back unasked.
    assert_eq!(snapshot.feeling(fourth, third), None);
    assert_eq!(snapshot.feeling(third, second), None);
    assert_eq!(snapshot.feeling(fourth, first), None);
    assert_eq!(snapshot.feelings.len(), 3);
    // The words are Desktop's notebook's.
    assert_eq!(Standing::ShyOf.word(), Some("shy of"));
    assert_eq!(Standing::Unknown.word(), None);
}

#[test]
fn feelings_ask_nothing_more_of_the_hill_that_reads_them() {
    // Standings and feelings are optional fields, so a colony with them asks for the same reader
    // as without: a Hill that knows nothing of them still takes the trip.
    for seed in [3, 41, 200] {
        let save = with_feelings(colony(seed));
        let snapshot = snapshot_of(&save);
        assert!(!snapshot.feelings.is_empty(), "colony {seed}");
        assert_eq!(snapshot.min_reader_version, reader_for_colony(&save));
        assert!(a_0_69_0_hill_reads(&snapshot), "colony {seed}");
    }
}

#[test]
fn standings_and_feelings_that_do_not_add_up_are_refused_both_ways() {
    let snapshot = snapshot_of(&with_feelings(colony(3)));
    let mut cases: Vec<(&str, TravelSnapshot)> = Vec::new();
    let mut backwards = snapshot.clone();
    let pair = &mut backwards.standings[0];
    (pair.a, pair.b) = (pair.b, pair.a);
    cases.push(("backwards pair", backwards));
    let mut twice = snapshot.clone();
    twice.standings.push(twice.standings[0]);
    cases.push(("standing twice", twice));
    let mut stray = snapshot.clone();
    stray.standings[0].b = TravelerId(u64::MAX);
    cases.push(("stray standing", stray));
    let mut unclaimed = snapshot.clone();
    let shy = unclaimed
        .standings
        .iter_mut()
        .find(|pair| pair.standing == Standing::ShyOf)
        .unwrap();
    shy.felt_by = None;
    cases.push(("shy of nobody", unclaimed));
    let mut outsider = snapshot.clone();
    let shy = outsider
        .standings
        .iter_mut()
        .find(|pair| pair.standing == Standing::ShyOf)
        .unwrap();
    shy.felt_by = Some(TravelerId(u64::MAX));
    cases.push(("felt by an outsider", outsider));
    let mut both_ways = snapshot.clone();
    let friends = both_ways
        .standings
        .iter_mut()
        .find(|pair| !pair.standing.one_sided())
        .unwrap();
    friends.felt_by = Some(friends.a);
    cases.push(("a shared standing felt by one", both_ways));
    let mut faint = snapshot.clone();
    faint.feelings[0].wariness = Band::Low;
    faint.feelings[0].irritation = Band::Low;
    cases.push(("a feeling that does not show", faint));
    let mut itself = snapshot.clone();
    itself.feelings[0].about = itself.feelings[0].who;
    cases.push(("a feeling about itself", itself));
    let mut repeated = snapshot.clone();
    repeated.feelings.push(repeated.feelings[0]);
    cases.push(("a feeling twice", repeated));
    let mut flood = snapshot;
    while flood.feelings.len() <= limits::MAX_FEELINGS {
        flood.feelings.push(flood.feelings[0]);
    }
    cases.push(("a flood of feelings", flood));
    for (what, case) in cases {
        assert!(encode(&case).is_err(), "{what} was written");
        let bytes = serde_json::to_vec(&case).unwrap();
        assert!(decode::<TravelSnapshot>(&bytes).is_err(), "{what} was read");
    }
}

#[test]
fn a_standing_from_a_newer_desktop_reads_as_unknown_even_felt_by_one() {
    let snapshot = snapshot_of(&with_feelings(colony(3)));
    let mut value: Value = serde_json::from_slice(&encode(&snapshot).unwrap()).unwrap();
    let pair = &mut value["standings"][0];
    pair["standing"] = "sweet_on".into();
    pair["felt_by"] = pair["a"].clone();
    let read: TravelSnapshot = decode(&serde_json::to_vec(&value).unwrap()).unwrap();
    assert_eq!(read.standings[0].standing, Standing::Unknown);
    assert!(!read.standings[0].standing.uneasy());
}
