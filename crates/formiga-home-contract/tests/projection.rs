//! Opening a house: who comes through the door, what the colony has to show, and how the snapshot
//! is held to the contract either way.

mod common;

use common::session;
use formiga_core::{CreatureRole, house_owners};
use formiga_home_contract::*;
use std::collections::BTreeSet;
use time::Duration;

#[test]
fn the_sample_house_is_the_founder_and_its_little_one() {
    let snapshot = sample::snapshot();
    let keeper = &snapshot.residents[0];
    assert_eq!(keeper.id, snapshot.household.keeper);
    assert_eq!(
        snapshot.household.slot, 0,
        "the founder keeps the colony house"
    );
    assert_eq!(snapshot.residents.len(), 2);
    assert_eq!(snapshot.residents[1].name, "Pip");
    assert!(matches!(
        snapshot.residents[1].role,
        formiga_travel::TravelRole::Mini { parent_id } if parent_id == keeper.id
    ));
    let home = |id| snapshot.resident(id).is_some();
    let own = snapshot
        .relationships
        .iter()
        .filter(|pair| home(pair.a) && home(pair.b))
        .count();
    assert_eq!(own, 1, "the household's own bond");
    for pair in &snapshot.relationships {
        let here = |id| snapshot.resident(id).is_some() || snapshot.visitor(id).is_some();
        assert!(
            here(pair.a) && here(pair.b),
            "a bond with someone who is not in the house"
        );
    }
    let adults = sample::colony()
        .creatures
        .iter()
        .filter(|creature| creature.role.is_adult())
        .count();
    assert_eq!(snapshot.village.len(), adults, "every adult keeps a house");
    assert_eq!(snapshot.days_lived, sample::DAYS_LIVED as u32);
}

#[test]
fn every_other_house_opens_to_its_own_keeper_alone() {
    let save = sample::colony();
    let owners = house_owners(&save.creatures, &save.home.cottage_order);
    for (slot, keeper) in owners.as_slice().iter().enumerate().skip(1) {
        let snapshot = project_household(
            &save,
            *keeper,
            &[],
            &HomeCapability::ALL,
            session(),
            sample::MADE + Duration::days(2),
            "test",
        )
        .unwrap();
        assert_eq!(usize::from(snapshot.household.slot), slot);
        let ids: Vec<_> = snapshot.residents.iter().map(|r| r.id.0).collect();
        assert_eq!(
            ids,
            vec![*keeper],
            "nobody lives in house {slot} but its keeper"
        );
        assert!(snapshot.relationships.is_empty());
    }
}

#[test]
fn a_little_one_is_never_a_house_of_its_own() {
    let save = sample::colony();
    let mini = save
        .creatures
        .iter()
        .find(|creature| matches!(creature.role, CreatureRole::Mini { .. }))
        .unwrap();
    assert!(matches!(
        project_household(
            &save,
            mini.id,
            &[],
            &HomeCapability::ALL,
            session(),
            sample::MADE,
            "test"
        ),
        Err(ProjectionError::NoSuchHouse)
    ));
}

#[test]
fn everything_the_colony_has_can_be_shown_and_nothing_else() {
    let snapshot = sample::snapshot();
    let finds: BTreeSet<_> = sample::FINDS
        .iter()
        .map(|(variant, _)| DisplayId::find(*variant))
        .collect();
    let souvenirs: BTreeSet<_> = sample::SOUVENIRS
        .iter()
        .map(|souvenir| DisplayId::souvenir(souvenir.id()).unwrap())
        .collect();
    let listed: BTreeSet<_> = snapshot
        .inventory
        .iter()
        .map(|item| item.id.clone())
        .collect();
    assert_eq!(listed, finds.union(&souvenirs).cloned().collect());
    for item in &snapshot.inventory {
        assert!(
            item.allows(DisplayMode::FallbackCard),
            "{} has no card",
            item.id
        );
        match &item.source {
            DisplaySource::DesktopFind { variant } => {
                assert!(item.ink.is_some());
                assert_eq!(
                    item.name,
                    formiga_core::trinket_info(*variant).unwrap().name
                );
                assert!(item.finder_name.is_some(), "a find remembers who found it");
            }
            DisplaySource::HillSouvenir { id } => {
                assert!(item.ink.is_none(), "a souvenir has its own colours");
                assert!(formiga_core::Souvenir::from_id(id).is_some());
            }
            DisplaySource::BattleKeepsake { id } => {
                assert!(item.ink.is_none(), "a keepsake has its own colours");
                assert!(formiga_core::BattleKeepsake::from_id(id).is_some());
            }
            DisplaySource::HomeMemento { .. } => panic!("Desktop never sends a keepsake"),
            DisplaySource::Unknown => panic!("Desktop wrote a source it does not know"),
        }
    }
}

#[test]
fn a_souvenir_desktop_has_kept_reaches_every_house_without_hill() {
    let mut save = sample::colony();
    save.trips.souvenirs.clear();
    let keeper = sample::keeper(&save);
    let before = project_household(
        &save,
        keeper,
        &[],
        &HomeCapability::ALL,
        session(),
        sample::MADE,
        "test",
    )
    .unwrap();
    assert!(
        before
            .item(&DisplayId::souvenir("well_penny").unwrap())
            .is_none()
    );
    save.trips.souvenirs.push(formiga_core::SouvenirRecord {
        souvenir: formiga_core::Souvenir::WellPenny,
        brought_home_at_utc: sample::MADE,
    });
    let after = project_household(
        &save,
        keeper,
        &[],
        &HomeCapability::ALL,
        session(),
        sample::MADE,
        "test",
    )
    .unwrap();
    let penny = after
        .item(&DisplayId::souvenir("well_penny").unwrap())
        .unwrap();
    assert_eq!(penny.name, "Well penny");
}

#[test]
fn a_keepsake_from_formiga_battle_can_be_shown_in_every_house() {
    let mut save = sample::colony();
    let keeper = sample::keeper(&save);
    let trophy = DisplayId::battle_keepsake("battle.trophy.backyard_cup").unwrap();
    let project = |save: &formiga_core::SaveFile| {
        project_household(
            save,
            keeper,
            &[],
            &HomeCapability::ALL,
            session(),
            sample::MADE,
            "test",
        )
        .unwrap()
    };
    assert!(project(&save).item(&trophy).is_none());
    save.battle
        .keepsakes
        .push(formiga_core::BattleKeepsakeRecord {
            keepsake: formiga_core::BattleKeepsake::BackyardCupTrophy,
            earned_at_utc: sample::MADE,
        });
    let after = project(&save);
    let shown = after.item(&trophy).unwrap();
    assert_eq!(shown.name, "Backyard Cup trophy");
    assert!(shown.allows(DisplayMode::SurfaceSmall) && shown.allows(DisplayMode::FallbackCard));
    // An older Home reads it as a source it does not know, and shows it on its card.
    let mut older = serde_json::to_value(shown).unwrap();
    older["source"]["kind"] = "a_source_from_later".into();
    let read: DisplayItem = serde_json::from_value(older).unwrap();
    assert_eq!(read.source, DisplaySource::Unknown);
    assert_eq!(DisplayId::battle_keepsake("souvenir.well_penny"), None);
}

#[test]
fn the_same_house_opened_twice_is_the_same_snapshot_byte_for_byte() {
    let a = encode(&sample::snapshot()).unwrap();
    let b = encode(&sample::snapshot()).unwrap();
    assert_eq!(a, b);
    let read: HomeSnapshot = decode(&a).unwrap();
    assert_eq!(read, sample::snapshot());
}

#[test]
fn a_snapshot_that_does_not_add_up_is_refused() {
    let base = sample::snapshot();
    let mut keeperless = base.clone();
    keeperless.residents.swap(0, 1);
    let mut lonely = base.clone();
    lonely.residents.clear();
    let mut twice = base.clone();
    twice.inventory.push(base.inventory[0].clone());
    let mut cardless = base.clone();
    cardless.inventory[0]
        .modes
        .retain(|mode| *mode != DisplayMode::FallbackCard);
    let mut impostor = base.clone();
    impostor.inventory[0].id = DisplayId::find(150);
    let mut homeless = base.clone();
    homeless
        .village
        .retain(|house| house.keeper != base.household.keeper);
    let mut shouting = base.clone();
    shouting.residents[0].name = "Pip\u{202E}".to_owned();
    let mut newer_looks = base;
    newer_looks.travel_min_reader_version = newer_looks.travel_version + 1;
    for snapshot in [
        keeperless,
        lonely,
        twice,
        cardless,
        impostor,
        homeless,
        shouting,
        newer_looks,
    ] {
        assert!(
            encode(&snapshot).is_err(),
            "{:?} was accepted",
            snapshot.household
        );
    }
}

#[test]
fn close_friends_from_other_houses_are_lent_and_nobody_else_is() {
    let save = sample::colony();
    let keeper = sample::keeper(&save);
    let friends = likely_visitors(&save, keeper);
    assert!(!friends.is_empty() && friends.len() <= 2, "{friends:?}");
    let snapshot = sample::snapshot();
    let lent: Vec<_> = snapshot
        .visitors
        .iter()
        .map(|visitor| visitor.id.0)
        .collect();
    assert_eq!(lent, friends);
    for visitor in &snapshot.visitors {
        assert!(
            snapshot.resident(visitor.id).is_none(),
            "a visitor does not live here"
        );
        assert!(
            snapshot.neighbour(visitor.id).is_some(),
            "a visitor keeps a house of its own"
        );
    }
    // Desktop asking for someone who cannot visit gets nobody in their place.
    let pip = snapshot.residents[1].id.0;
    let asked = [pip, keeper, 0xdead, friends[0], friends[0]];
    let odd = project_household(
        &save,
        keeper,
        &asked,
        &HomeCapability::ALL,
        session(),
        sample::MADE,
        "test",
    )
    .unwrap();
    let lent: Vec<_> = odd.visitors.iter().map(|visitor| visitor.id.0).collect();
    assert_eq!(lent, vec![friends[0]]);
}

#[test]
fn a_snapshot_whose_visitors_do_not_add_up_is_refused() {
    let base = sample::snapshot();
    assert!(!base.visitors.is_empty());
    let mut a_resident = base.clone();
    a_resident.visitors.push(base.residents[1].clone());
    let mut homeless = base.clone();
    let stranger = homeless.visitors[0].id;
    homeless.village.retain(|house| house.keeper != stranger);
    let mut crowd = base.clone();
    crowd.visitors = vec![base.visitors[0].clone(); limits::MAX_VISITORS + 1];
    for snapshot in [a_resident, homeless, crowd] {
        assert!(
            encode(&snapshot).is_err(),
            "{:?} was accepted",
            snapshot.visitors.len()
        );
    }
}

#[test]
fn a_snapshot_offers_only_what_desktop_takes_back() {
    let save = sample::colony();
    let keeper = sample::keeper(&save);
    let offered = |offers: &[HomeCapability]| {
        project_household(&save, keeper, &[], offers, session(), sample::MADE, "test")
            .unwrap()
            .capabilities
    };
    assert_eq!(
        offered(&[HomeCapability::VisitRecord]),
        [HomeCapability::VisitRecord]
    );
    assert!(offered(&[]).is_empty());
    // In the contract's own order, once each, and never anything this build does not know.
    assert_eq!(
        offered(&[
            HomeCapability::NextDoor,
            HomeCapability::VisitRecord,
            HomeCapability::NextDoor,
            HomeCapability::Unknown,
        ]),
        [HomeCapability::VisitRecord, HomeCapability::NextDoor]
    );
    assert_eq!(offered(&HomeCapability::ALL), HomeCapability::ALL);
}

/// A companion lodging in another's house goes in with that household, and the contract holds
/// the snapshot as ever; a little one living away from its big version stays out on the desktop
/// rather than going in without it, so the snapshot never carries a little one alone.
#[test]
fn lodgers_go_in_with_the_household_they_live_with() {
    let mut save = sample::colony();
    let owners = house_owners(&save.creatures, &save.home.cottage_order);
    let (founder, other) = (owners.as_slice()[0], owners.as_slice()[1]);
    let mini = save
        .creatures
        .iter()
        .find(|creature| creature.role == CreatureRole::Mini { parent_id: founder })
        .map(|creature| creature.id)
        .expect("the founder's little one");
    for creature in &mut save.creatures {
        // The other keeper lodges with the founder, and the founder's little one in the house
        // that is left.
        if creature.id == other {
            creature.lodges_with = Some(founder);
        }
    }
    let third = house_owners(&save.creatures, &save.home.cottage_order)
        .as_slice()
        .get(1)
        .copied();
    let snapshot = project_household(
        &save,
        founder,
        &[],
        &HomeCapability::ALL,
        session(),
        sample::MADE + Duration::days(2),
        "test",
    )
    .unwrap();
    let ids: BTreeSet<_> = snapshot.residents.iter().map(|r| r.id.0).collect();
    assert!(ids.contains(&other), "the lodger goes in");
    assert!(ids.contains(&mini));
    if let Some(third) = third {
        for creature in &mut save.creatures {
            if creature.id == mini {
                creature.lodges_with = Some(third);
            }
        }
        let snapshot = project_household(
            &save,
            third,
            &[],
            &HomeCapability::ALL,
            session(),
            sample::MADE + Duration::days(2),
            "test",
        )
        .unwrap();
        assert!(
            snapshot.residents.iter().all(|r| r.id.0 != mini),
            "a little one does not go in without its big version"
        );
    }
}

/// Every house of a colony without a companion carrying anatomy, and where nobody feels anything
/// about anybody that shows, is written as household version 14, its residents in travel version
/// 8, and still asks for household reader 12 or older and
/// travel reader 1: a Formiga Home built on Desktop 0.69.0 (household 12, travel 6) opens it as it
/// always has. A house with anatomy among its residents asks for travel reader 7, which that Home
/// says it cannot draw rather than calling it damaged.
#[test]
fn a_house_without_anatomy_still_opens_in_a_0_69_0_home() {
    let snapshot = sample::snapshot();
    assert_eq!(snapshot.version, 14);
    assert!(snapshot.min_reader_version <= 12);
    assert!(snapshot.feelings.is_empty());
    assert_eq!(snapshot.travel_version, 8);
    assert_eq!(snapshot.travel_min_reader_version, 1);
    // What 0.69.0's `residents_readable` asked: at most its own travel version, 6.
    assert!(snapshot.travel_min_reader_version <= 6);

    let mut save = sample::colony();
    let keeper = house_owners(&save.creatures, &save.home.cottage_order).as_slice()[0];
    let index = save.creatures.iter().position(|c| c.id == keeper).unwrap();
    let design = save.creatures[index].appearance.design.expect("a recipe");
    let worn = formiga_core::Anatomy::Ruff.put_on(
        formiga_core::CreatureDesign {
            archetype: design.archetype.max(1),
            face_template: design.face_template.max(1),
            body: formiga_core::BodyPlan::Round,
            ..design
        }
        .bounded(),
        [240, 228, 206],
    );
    assert!(worn.details.has_anatomy());
    formiga_core::apply_creature_design(&mut save.creatures[index], Some(worn));
    let snapshot = project_household(
        &save,
        keeper,
        &[],
        &HomeCapability::ALL,
        session(),
        sample::MADE + Duration::days(2),
        "test",
    )
    .expect("a house opens");
    assert_eq!(snapshot.travel_min_reader_version, 7);
    assert!(snapshot.residents_readable(), "this build draws it");
}

/// Since version 14 a household says how each pair in it stands, in Desktop's own word, and what
/// anyone feels about another on its own account where it shows. One with such a feeling asks
/// for a Home that reads it, so an older one says it is too new rather than taking the two for
/// friends; nobody keeping clear of somebody in the house is lent to it as a friend; and a
/// snapshot that names a feeling wrongly is refused.
#[test]
fn a_household_says_how_each_pair_stands_and_what_one_feels_about_another() {
    let plain = sample::snapshot();
    assert_eq!(plain.min_reader_version, 1);
    let pairs = (plain.residents.len() + plain.visitors.len())
        * (plain.residents.len() + plain.visitors.len() - 1)
        / 2;
    assert_eq!(plain.standings.len(), pairs, "one word for every pair");
    assert!(plain.standings.iter().all(|pair| pair.a < pair.b));
    let little = plain.residents[1].id;
    let friend = plain.visitors[0].id;
    assert!(plain.standing(friend, little).is_some());

    // The little one grows shy of the friend who comes round, who has no idea.
    let mut save = sample::colony();
    let keeper = sample::keeper(&save);
    let visitors = likely_visitors(&save, keeper);
    let bond = match save
        .relationships
        .iter()
        .position(|bond| bond.contains(little.0) && bond.contains(friend.0))
    {
        Some(index) => &mut save.relationships[index],
        None => {
            let new = formiga_core::CreatureRelationship::new(little.0, friend.0).unwrap();
            save.relationships.push(new);
            save.relationships.last_mut().unwrap()
        }
    };
    let side = bond.side(little.0).unwrap();
    bond.wariness[side] = 150;
    let open = |save: &formiga_core::SaveFile, visitors: &[formiga_core::CreatureId]| {
        project_household(
            save,
            keeper,
            visitors,
            &HomeCapability::ALL,
            session(),
            sample::MADE + Duration::days(sample::DAYS_LIVED),
            "test",
        )
        .unwrap()
    };
    let shy = open(&save, &visitors);
    assert_eq!(shy.version, 14);
    assert_eq!(shy.min_reader_version, FEELINGS_READER_VERSION);
    assert_eq!(
        shy.feelings,
        [Feeling {
            who: little,
            about: friend,
            wariness: Band::High,
            irritation: Band::None,
        }]
    );
    assert_eq!(
        shy.feeling(friend, little),
        None,
        "the friend feels nothing"
    );
    let stands = shy.standing(little, friend).unwrap();
    assert_eq!(stands.standing, HomeStanding::ShyOf);
    assert_eq!(stands.felt_by, Some(little));
    assert!(stands.standing.uneasy() && stands.standing.one_sided());
    // The bands a trip carries say nothing of it, as before.
    assert_eq!(
        shy.relationships,
        open(&sample::colony(), &visitors).relationships
    );
    // Written and read back, it is the same household.
    let read: HomeSnapshot = decode(&encode(&shy).unwrap()).unwrap();
    assert_eq!(read, shy);

    // Somebody cross with the keeper is not a friend to lend it, however close they are.
    let mut cross = sample::colony();
    for bond in &mut cross.relationships {
        if bond.contains(keeper) && bond.contains(friend.0) {
            bond.irritation = [200, 200];
        }
    }
    assert!(!likely_visitors(&cross, keeper).contains(&friend.0));

    // A feeling too faint to show, one about oneself, and a household that names a feeling
    // without asking for a reader that knows it are all refused.
    let mut faint = shy.clone();
    faint.feelings[0].wariness = Band::Low;
    assert!(faint.validate().is_err());
    let mut own = shy.clone();
    own.feelings[0].about = little;
    assert!(own.validate().is_err());
    let mut unread = shy.clone();
    unread.min_reader_version = 1;
    assert!(unread.validate().is_err());
    let mut unnamed = shy.clone();
    unnamed
        .standings
        .iter_mut()
        .find(|pair| pair.standing == HomeStanding::ShyOf)
        .unwrap()
        .felt_by = None;
    assert!(unnamed.validate().is_err());

    // A one-sided word from a newer Desktop that this build does not know still reads: as
    // `Unknown`, with who feels it kept. Somebody outside the pair feeling it is still refused,
    // and so is a word this build knows to be shared with somebody named as feeling it.
    let mut newer: serde_json::Value = serde_json::from_slice(&encode(&shy).unwrap()).unwrap();
    let pairs = newer["standings"].as_array_mut().unwrap();
    let pair = pairs
        .iter_mut()
        .find(|pair| pair["standing"] == "shy_of")
        .unwrap();
    pair["standing"] = "sweet_on".into();
    let read: HomeSnapshot = decode(&serde_json::to_vec(&newer).unwrap()).unwrap();
    let stands = read.standing(little, friend).unwrap();
    assert_eq!(stands.standing, HomeStanding::Unknown);
    assert_eq!(stands.felt_by, Some(little));
    assert!(!stands.standing.uneasy() && !stands.standing.one_sided());
    let mut outsider = read.clone();
    outsider
        .standings
        .iter_mut()
        .find(|pair| pair.standing == HomeStanding::Unknown)
        .unwrap()
        .felt_by = Some(TravelerId(u64::MAX));
    assert!(outsider.validate().is_err());
    let mut shared = shy.clone();
    let friends = shared
        .standings
        .iter_mut()
        .find(|pair| !pair.standing.one_sided())
        .unwrap();
    friends.felt_by = Some(friends.a);
    assert!(shared.validate().is_err());
}
