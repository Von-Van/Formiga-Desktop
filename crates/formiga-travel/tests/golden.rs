//! Every travel version as it shipped. These files are never regenerated to make a test pass: a
//! change that breaks one of them breaks every Hill already installed, or every snapshot an older
//! Desktop already wrote. Version 1 shipped with Desktop 0.66.4, version 2 added each trait's
//! identifier, version 3 the souvenirs Desktop keeps, version 4 four more of them, version 5 the Echo Fox, and
//! version 6 a form sculpted in Formiga Farm, version 7 anatomy, and version 8 how each pair
//! stands and what one feels about another. `FORMIGA_TRAVEL_BLESS=1` writes this
//! build's own version's files only, so a new version's fixtures go beside the old ones and never
//! over them.

mod common;

use common::{MADE, farm_colony, with_feelings};
use formiga_travel::*;
use std::path::PathBuf;
use time::macros::datetime;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name)
}

fn read(name: &str) -> Vec<u8> {
    std::fs::read(fixture(name)).unwrap_or_else(|error| panic!("{name}: {error}"))
}

fn session() -> SessionId {
    SessionId::parse("5eed5eed5eed5eed5eed5eed5eed5eed").unwrap()
}

/// Every version a fixture set has been written for.
const SHIPPED: std::ops::RangeInclusive<u32> = 1..=TRAVEL_FORMAT_VERSION;

/// The fixtures as this build writes them, named for this build's version. Since version 6 the
/// colony has a companion reshaped in Formiga Farm, and since version 8 a few who feel something
/// about another.
fn written_now() -> Vec<(String, Vec<u8>)> {
    let snapshot =
        project_colony(&with_feelings(farm_colony(3)), session(), MADE, "0.66.1").unwrap();
    let snapshot_bytes = encode(&snapshot).unwrap();
    let seal = SnapshotSeal::of(&snapshot, &snapshot_bytes);
    let ack = Acknowledgement::accepted(&seal, "0.1.0");
    let receipt = ReturnReceipt::new(
        &seal,
        datetime!(2026-10-02 11:05 UTC),
        "0.1.0",
        vec![
            ReturnEffect::Visit {
                arrived_at_utc: datetime!(2026-10-02 9:31 UTC),
                left_at_utc: datetime!(2026-10-02 11:04 UTC),
            },
            ReturnEffect::Souvenir {
                id: "picnic_ribbon".to_owned(),
            },
        ],
    );
    let recall = Recall::new(
        session(),
        datetime!(2026-10-02 11:00 UTC),
        RecallReason::OwnerAsked,
    );
    let name = |kind: &str| format!("{kind}-v{TRAVEL_FORMAT_VERSION}.json");
    vec![
        (name("snapshot"), snapshot_bytes),
        (name("ack"), encode(&ack).unwrap()),
        (name("receipt"), encode(&receipt).unwrap()),
        (name("recall"), encode(&recall).unwrap()),
    ]
}

#[test]
fn this_version_is_still_written_exactly_as_it_shipped() {
    let bless = std::env::var_os("FORMIGA_TRAVEL_BLESS").is_some();
    for (name, bytes) in written_now() {
        if bless {
            std::fs::write(fixture(&name), &bytes).unwrap();
            continue;
        }
        assert!(
            read(&name) == bytes,
            "{name} is no longer written the way travel version {TRAVEL_FORMAT_VERSION} shipped"
        );
    }
}

#[test]
fn every_shipped_snapshot_still_imports_and_draws() {
    for version in SHIPPED {
        let snapshot: TravelSnapshot = decode(&read(&format!("snapshot-v{version}.json"))).unwrap();
        assert_eq!(snapshot.version, version);
        assert_eq!(snapshot.min_reader_version, 1);
        assert_eq!(snapshot.session_id, session());
        assert_eq!(snapshot.travelers.len(), 6);
        assert!(snapshot.offers(Capability::VisitRecord));
        for traveler in &snapshot.travelers {
            let creature = traveler.to_creature().unwrap();
            let dress = traveler.accessory.map(|accessory| accessory.to_art());
            let frame = formiga_art::CreatureRenderer::render_dressed_body_frame(
                &creature.appearance,
                dress,
                formiga_art::BodyClip::Action(formiga_core::ActionKind::Idle),
                0,
                false,
            );
            assert!(
                frame.canvas.alpha_bounds().is_some(),
                "{} in version {version} draws as something",
                traveler.name
            );
        }
    }
}

#[test]
fn every_shipped_answer_still_reads() {
    for version in SHIPPED {
        let snapshot_bytes = read(&format!("snapshot-v{version}.json"));
        let snapshot: TravelSnapshot = decode(&snapshot_bytes).unwrap();
        let seal = SnapshotSeal::of(&snapshot, &snapshot_bytes);
        let ack: Acknowledgement = decode(&read(&format!("ack-v{version}.json"))).unwrap();
        assert!(ack.accepted && ack.answers(&seal), "version {version}");
        let receipt: ReturnReceipt = decode(&read(&format!("receipt-v{version}.json"))).unwrap();
        assert!(receipt.answers(&seal), "version {version}");
        assert!(matches!(
            receipt.effects.first(),
            Some(ReturnEffect::Visit { .. })
        ));
        let recall: Recall = decode(&read(&format!("recall-v{version}.json"))).unwrap();
        assert_eq!(recall.session_id, session());
    }
}

#[test]
fn version_two_names_every_trait_by_identifier_and_version_one_only_in_words() {
    let old: TravelSnapshot = decode(&read("snapshot-v1.json")).unwrap();
    assert!(
        old.travelers
            .iter()
            .all(|traveler| traveler.character.trait_ids.is_empty()),
        "version 1 never had identifiers, and still reads without them"
    );
    let new: TravelSnapshot = decode(&read("snapshot-v2.json")).unwrap();
    for (before, after) in old.travelers.iter().zip(&new.travelers) {
        assert_eq!(after.character.traits, before.character.traits);
        assert_eq!(
            after.character.trait_ids.len(),
            after.character.traits.len()
        );
        assert!(!after.character.trait_ids.contains(&Trait::Unknown));
    }
}

#[test]
fn the_souvenirs_desktop_keeps_are_listed_from_version_three_and_grow_by_version() {
    for version in [1, 2] {
        let old: TravelSnapshot = decode(&read(&format!("snapshot-v{version}.json"))).unwrap();
        assert!(old.accepts_souvenirs.is_empty() && !old.offers(Capability::Souvenirs));
        assert!(!old.accepts_souvenir("picnic_ribbon"), "version {version}");
    }
    let every: Vec<String> = formiga_core::Souvenir::ALL
        .map(|souvenir| souvenir.id().to_owned())
        .to_vec();
    // Version 3 listed the first seven, and version 4 lists every one this build keeps.
    for (version, listed) in [(3, &every[..7]), (4, &every[..])] {
        let snapshot: TravelSnapshot = decode(&read(&format!("snapshot-v{version}.json"))).unwrap();
        assert!(snapshot.offers(Capability::Souvenirs), "version {version}");
        assert_eq!(snapshot.accepts_souvenirs, listed, "version {version}");
    }
    let new: TravelSnapshot = decode(&read("snapshot-v4.json")).unwrap();
    assert!(new.accepts_souvenir("tug_rope") && new.accepts_souvenir("race_rosette"));
    let receipt: ReturnReceipt = decode(&read("receipt-v3.json")).unwrap();
    assert_eq!(
        receipt.effects[1],
        ReturnEffect::Souvenir {
            id: "picnic_ribbon".to_owned()
        }
    );
}

#[test]
fn version_six_carries_a_sculpted_form_and_draws_it_as_itself() {
    for version in 1..6 {
        let old: TravelSnapshot = decode(&read(&format!("snapshot-v{version}.json"))).unwrap();
        assert!(
            old.travelers
                .iter()
                .all(|traveler| traveler.appearance.sculpt.is_none()),
            "version {version} never carried a sculpt"
        );
    }
    let new: TravelSnapshot = decode(&read("snapshot-v6.json")).unwrap();
    let sculpted: Vec<_> = new
        .travelers
        .iter()
        .filter(|traveler| traveler.appearance.sculpt.is_some())
        .collect();
    assert_eq!(sculpted.len(), 1);
    let genome = sculpted[0].appearance.to_genome().unwrap();
    assert_eq!(
        genome.sculpt.as_ref().map(|sculpt| sculpt.plan),
        Some(formiga_core::forms::Plan::Floater)
    );
    assert!(
        genome.design.is_some(),
        "the recipe still travels beside it"
    );
    let clip = formiga_art::BodyClip::Action(formiga_core::ActionKind::Idle);
    let drawn = formiga_art::CreatureRenderer::render_body_frame(&genome, clip, 0, false);
    let recipe = formiga_core::AppearanceGenome {
        sculpt: None,
        ..genome.clone()
    };
    let instead = formiga_art::CreatureRenderer::render_body_frame(&recipe, clip, 0, false);
    assert_ne!(
        drawn.canvas, instead.canvas,
        "drawn as its form, not its recipe"
    );
}

#[test]
fn version_eight_says_how_each_pair_stands_and_earlier_versions_say_nothing() {
    for version in 1..8 {
        let old: TravelSnapshot = decode(&read(&format!("snapshot-v{version}.json"))).unwrap();
        assert!(
            old.standings.is_empty() && old.feelings.is_empty(),
            "version {version} never carried standings or feelings"
        );
        let (a, b) = (old.travelers[0].id, old.travelers[1].id);
        assert!(old.standing(a, b).is_none() && old.feeling(a, b).is_none());
    }
    let new: TravelSnapshot = decode(&read("snapshot-v8.json")).unwrap();
    assert_eq!(new.min_reader_version, 1, "any Hill still takes the trip");
    assert_eq!(new.standings.len(), new.relationships.len());
    assert_eq!(new.feelings.len(), 3);
    let words: std::collections::HashSet<_> =
        new.standings.iter().map(|pair| pair.standing).collect();
    for wanted in [Standing::ShyOf, Standing::CrossWith, Standing::Rivals] {
        assert!(words.contains(&wanted), "{wanted:?} missing from {words:?}");
    }
    assert!(!words.contains(&Standing::Unknown));
}

#[test]
fn a_snapshot_from_a_newer_desktop_that_this_build_may_read_is_read() {
    let snapshot: TravelSnapshot = decode(&read("snapshot-future-readable.json")).unwrap();
    assert!(snapshot.version > TRAVEL_FORMAT_VERSION);
    assert_eq!(
        snapshot.capabilities,
        vec![Capability::VisitRecord, Capability::Unknown]
    );
    assert_eq!(snapshot.travelers.len(), 6);
    assert_eq!(
        snapshot.travelers[0].character.trait_ids.last(),
        Some(&Trait::Unknown),
        "a trait this build does not know is read as unknown, not refused"
    );
}

#[test]
fn a_snapshot_that_needs_a_newer_reader_says_so() {
    match decode::<TravelSnapshot>(&read("snapshot-future-needs-newer.json")) {
        Err(TravelError::UnsupportedVersion { needs: 99, reads }) => {
            assert_eq!(reads, TRAVEL_FORMAT_VERSION)
        }
        other => panic!("expected a clear version refusal, got {other:?}"),
    }
}

#[test]
fn a_receipt_from_a_newer_hill_keeps_what_this_build_knows() {
    let receipt: ReturnReceipt = decode(&read("receipt-future-readable.json")).unwrap();
    assert_eq!(
        receipt
            .effects
            .iter()
            .map(ReturnEffect::kind)
            .collect::<Vec<_>>(),
        ["visit", "unsupported", "souvenir"]
    );
}
