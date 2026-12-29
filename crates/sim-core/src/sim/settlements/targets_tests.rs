use super::*;
use BuildingKind::*;

#[test]
fn a_tower_needs_residential_density_access_and_apartments() {
    let mut needs = Needs::any();
    let mut existing = HashSet::default();
    assert!(!needs.allows(Skyscraper, &existing));
    existing.insert(Apartment);
    assert!(needs.allows(Skyscraper, &existing));
    needs.dense = false;
    assert!(!needs.allows(Skyscraper, &existing));
}

#[test]
fn a_tribe_of_six_raises_its_first_workshop_before_its_next_home() {
    let built: HashSet<BuildingKind> = [Hut, Tent, Well].into_iter().collect();
    assert_eq!(first_workshop_target(Age::Stone, 6, &built), Some(Workshop));
    // Below six people a tribe has no room for a workshop yet.
    assert_eq!(first_workshop_target(Age::Stone, 5, &built), None);
}

#[test]
fn a_tribe_lacking_a_smithy_raises_one_before_another_shrine() {
    let owned: HashMap<BuildingKind, usize> = [(Workshop, 2), (Forge, 1), (Hut, 9)].into_iter().collect();
    let considered = HashSet::default();
    // Forty people want five forges' worth of work, but only one forge stands.
    assert_eq!(
        most_lacking_craft(Age::Iron, 40, true, &owned, &considered),
        Some(Smithy)
    );
}

#[test]
fn a_tribe_that_has_no_grain_to_bake_does_not_raise_a_bakery() {
    // Workshop and forge already stand, so the bakery is the lack a farming tribe has.
    let owned: HashMap<BuildingKind, usize> = [(Workshop, 2), (Forge, 1)].into_iter().collect();
    let considered = HashSet::default();
    assert_ne!(
        most_lacking_craft(Age::Bronze, 12, false, &owned, &considered),
        Some(Bakery)
    );
    assert_eq!(
        most_lacking_craft(Age::Bronze, 12, true, &owned, &considered),
        Some(Bakery)
    );
}

#[test]
fn a_small_tribe_wants_no_more_craft_than_its_size_allows() {
    let owned: HashMap<BuildingKind, usize> = [(Workshop, 1)].into_iter().collect();
    let considered = HashSet::default();
    // Five people are too few for any craft beyond the first workshop.
    assert_eq!(
        most_lacking_craft(Age::Stone, 5, false, &owned, &considered),
        None
    );
}

#[test]
fn the_wishlist_raises_no_station_and_no_substation_before_its_power_source() {
    let mut existing: HashSet<BuildingKind> = HashSet::default();
    while let Some(kind) = next_target_building(Age::Galactic, 1_000, 1_000, &existing) {
        assert_ne!(kind, TrainStation, "stations come with the lines that serve them");
        if kind == Substation {
            assert!(
                crate::sim::settlements::buildings::POWER_SOURCES
                    .iter()
                    .any(|k| existing.contains(k)),
                "a substation needs a power source to feed it"
            );
        }
        existing.insert(kind);
    }
    assert!(existing.contains(&Substation));
    assert!(!existing.contains(&TrainStation));
}

#[test]
fn a_landlocked_tribe_builds_what_its_land_calls_for_and_one_great_temple() {
    let needs = Needs {
        shore: false,
        rock: false,
        fields: false,
        streets: false,
        dense: false,
        agriculture: true,
        worship: Some(Mosque),
    };
    let mut existing: HashSet<BuildingKind> = HashSet::default();
    while let Some(kind) = next_needed_building(Age::Galactic, 1_000, 1_000, &existing, &needs) {
        existing.insert(kind);
    }
    for kind in [
        Port, Dock, Marina, Lighthouse, Quarry, Mine, Fence, BusStop, Cathedral, Pagoda,
    ] {
        assert!(!existing.contains(&kind), "{kind:?} has no reason here");
    }
    assert!(existing.contains(&Mosque));
    assert!(existing.contains(&Windmill));
}

#[test]
fn a_tribe_with_a_workshop_does_not_raise_another_one_in_the_stone_age() {
    let built: HashSet<BuildingKind> = [Hut, Workshop].into_iter().collect();
    assert_eq!(first_workshop_target(Age::Stone, 40, &built), None);
}

#[test]
fn a_biolab_is_wanted_beside_a_greenhouse() {
    let mut existing = HashSet::default();
    existing.insert(Greenhouse);
    assert!(Needs::any().allows(Greenhouse2, &existing));
}
