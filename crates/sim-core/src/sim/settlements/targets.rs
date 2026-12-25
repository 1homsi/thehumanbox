use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::construction::*;
use crate::sim::simulation::civ_tick::lineage_center;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

/// Faith at which a tribe raises a place of worship to its gods.
pub(crate) const DEVOUT_FAITH: i32 = 8;

/// A shrine (or, from the Bronze Age, a temple) for a tribe whose prayers
/// the gods have answered often, if it has no place of worship yet.
pub(crate) fn devout_target(
    sim: &Simulation,
    lid: &str,
    era: Era,
    pop: usize,
    considered: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    if era < Era::Stone
        || sim
            .divine
            .prayers
            .faith
            .get(lid)
            .is_none_or(|&f| f < DEVOUT_FAITH)
    {
        return None;
    }
    let worship = [Shrine, Temple, Cathedral, Mosque, Synagogue, Pagoda];
    if worship.iter().any(|k| considered.contains(k)) {
        return None;
    }
    let temple_ready =
        era >= Era::Bronze && pop >= construction_population_requirement(12, sim.population_limit());
    Some(if temple_ready { Temple } else { Shrine })
}

/// Modern science needs somewhere to be done, and without a laboratory no
/// tribe learns anything past the Industrial age. A tribe raises its
/// schools, observatory and university ahead of the rest of the town so the
/// ages beyond are never held up behind a long list of market stalls.
pub(crate) fn research_target(
    era: Era,
    pop: usize,
    population_limit: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    const RESEARCH_FIRST: [(Era, usize, BuildingKind); 6] = [
        (Era::Classical, 18, School),
        (Era::Classical, 18, Library),
        (Era::Classical, 22, Observatory),
        (Era::Renaissance, 40, University),
        (Era::Information, 140, Datacenter),
        (Era::Digital, 180, ResearchLab),
    ];
    RESEARCH_FIRST.into_iter().find_map(|(from, base, kind)| {
        (era >= from
            && pop >= construction_population_requirement(base, population_limit)
            && !existing.contains(&kind))
        .then_some(kind)
    })
}

pub(crate) const GREAT_WORSHIP: [BuildingKind; 5] = [
    BuildingKind::Cathedral,
    BuildingKind::Mosque,
    BuildingKind::Synagogue,
    BuildingKind::Pagoda,
    BuildingKind::Stupa,
];

pub(crate) struct Needs {
    pub(crate) shore: bool,
    pub(crate) rock: bool,
    pub(crate) fields: bool,
    pub(crate) streets: bool,
    dense: bool,
    pub(crate) agriculture: bool,
    pub(crate) worship: Option<BuildingKind>,
}

impl Needs {
    #[cfg(test)]
    pub(crate) fn any() -> Self {
        Needs {
            shore: true,
            rock: true,
            fields: true,
            streets: true,
            dense: true,
            agriculture: true,
            worship: None,
        }
    }

    pub(crate) fn of(sim: &Simulation, lineage: &str, agriculture: bool) -> Self {
        use crate::world::tiles::Tile;
        let town = super::town::main_town(sim, lineage);
        let (cx, cy) = town
            .map(|t| (t.center[0], t.center[1]))
            .unwrap_or_else(|| lineage_center(sim, lineage));
        let near = |reach: i32, want: &dyn Fn(Tile) -> bool| {
            (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| want(sim.grid.get(cx + dx, cy + dy))))
        };
        let pick = lineage.bytes().map(usize::from).sum::<usize>() % GREAT_WORSHIP.len();
        Needs {
            shore: near(16, &|t| t == Tile::Water),
            rock: near(20, &|t| matches!(t, Tile::Rock | Tile::Mineral)),
            fields: sim.farming.farms().iter().any(|f| f.owner_lineage == lineage)
                || sim
                    .settlements
                    .buildings
                    .iter()
                    .any(|b| b.kind == BuildingKind::Pen && b.owner_lineage.as_deref() == Some(lineage)),
            dense: town.is_some_and(|t| {
                sim.settlements
                    .buildings
                    .iter()
                    .filter(|b| {
                        b.town == Some(t.id)
                            && b.is_operational()
                            && matches!(
                                b.kind,
                                BuildingKind::Apartment
                                    | BuildingKind::TownHouse
                                    | BuildingKind::House
                                    | BuildingKind::Manor
                            )
                    })
                    .take(4)
                    .count()
                    >= 4
            }),
            streets: town.is_some_and(|t| t.planned && t.streets.len() >= 6),
            agriculture,
            worship: Some(GREAT_WORSHIP[pick]),
        }
    }

    pub(crate) fn allows(&self, kind: BuildingKind, existing: &HashSet<BuildingKind>) -> bool {
        use BuildingKind::*;
        match kind {
            Port | Marina | Drydock | Dock | Lighthouse | Fishmonger | Aquaculture | Shipyard => self.shore,
            Lighthouse2 => self.shore && !existing.contains(&Lighthouse),
            Greenhouse2 => !existing.contains(&Greenhouse),
            Fountain2 => !existing.contains(&Fountain),
            Hospital2 => !existing.contains(&Hospital),
            Quarry | Mine => self.rock,
            Fence => self.fields,
            Mill | Windmill | Vineyard | Ranch | Orchard | Silo => self.agriculture,
            Skyscraper => self.dense && self.streets && existing.contains(&Apartment),
            BusStop | StreetLight | Lamppost | Crosswalk | ParkingLot | TelephonePole => self.streets,
            Cathedral | Mosque | Synagogue | Pagoda | Stupa => self.worship.is_none_or(|w| w == kind),
            _ => true,
        }
    }
}

#[cfg(test)]
pub(crate) fn next_target_building(
    era: Era,
    pop: usize,
    population_limit: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    next_needed_building(era, pop, population_limit, existing, &Needs::any())
}

pub(crate) fn next_needed_building(
    era: Era,
    pop: usize,
    population_limit: usize,
    existing: &HashSet<BuildingKind>,
    needs: &Needs,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    let mut wishlist: Vec<BuildingKind> = Vec::new();
    let meets = |base| pop >= construction_population_requirement(base, population_limit);
    if let Some(kind) = research_target(era, pop, population_limit, existing) {
        return Some(kind);
    }
    if era >= Era::Stone && meets(3) {
        wishlist.push(Hut);
        wishlist.push(Tent);
        wishlist.push(Well);
        wishlist.push(Signpost);
        wishlist.push(Shrine);
    }
    if era >= Era::Stone && meets(6) {
        wishlist.push(Watchtower);
        wishlist.push(Fence);
        wishlist.push(Gate);
        wishlist.push(Cart);
    }
    if era >= Era::Bronze && meets(8) {
        wishlist.push(House);
        wishlist.push(Forge);
        wishlist.push(Granary);
        wishlist.push(MarketStall);
        wishlist.push(Smithy);
    }
    if era >= Era::Bronze && meets(10) {
        wishlist.push(Quarry);
        wishlist.push(Mine);
        wishlist.push(SawMill);
        wishlist.push(Tannery);
        wishlist.push(Stable);
    }
    if era >= Era::Bronze && meets(12) {
        wishlist.push(Temple);
        wishlist.push(Garden);
        wishlist.push(Orchard);
        wishlist.push(Pond);
        wishlist.push(Cemetery);
        wishlist.push(Monument);
        wishlist.push(Obelisk);
    }
    if era >= Era::Iron && meets(15) {
        wishlist.push(Market);
        wishlist.push(Workshop);
        wishlist.push(Plaza);
        wishlist.push(Port);
        wishlist.push(FoodCart);
    }
    if era >= Era::Iron && meets(18) {
        wishlist.push(Butcher);
        wishlist.push(Fishmonger);
        wishlist.push(Cheesemonger);
        wishlist.push(Herbalist);
        wishlist.push(Tailor);
        wishlist.push(Cobbler);
        wishlist.push(Goldsmith);
    }
    if era >= Era::Classical && meets(18) {
        wishlist.push(School);
        wishlist.push(Library);
        wishlist.push(Bridge);
        wishlist.push(Bathhouse);
        wishlist.push(Pyramid);
        wishlist.push(Ziggurat);
        wishlist.push(Coliseum);
        wishlist.push(TriumphalArch);
    }
    if era >= Era::Classical && meets(22) {
        wishlist.push(Aqueduct);
        wishlist.push(Observatory);
        wishlist.push(ClockTower);
        wishlist.push(Mausoleum);
        wishlist.push(Pavilion);
        wishlist.push(Gazebo);
        wishlist.push(Bandstand);
    }
    if era >= Era::Medieval && meets(25) {
        wishlist.push(Manor);
        wishlist.push(Mill);
        wishlist.push(Castle);
        wishlist.push(Tavern);
        wishlist.push(Brewery);
        wishlist.push(Apothecary);
        wishlist.push(Jeweler);
        wishlist.push(Scribe);
    }
    if era >= Era::Medieval && meets(30) {
        wishlist.push(Cathedral);
        wishlist.push(Inn);
        wishlist.push(Bakery);
        wishlist.push(Windmill);
        wishlist.push(GuildHall);
        wishlist.push(Barbershop);
        wishlist.push(Vineyard);
        wishlist.push(Ranch);
        wishlist.push(Dovecote);
        wishlist.push(Kennel);
        wishlist.push(Pagoda);
        wishlist.push(Stupa);
        wishlist.push(Mosque);
        wishlist.push(Synagogue);
    }
    if era >= Era::Renaissance && meets(40) {
        wishlist.push(University);
        wishlist.push(TownHouse);
        wishlist.push(Theatre);
        wishlist.push(ClothingShop);
        wishlist.push(BookStore);
        wishlist.push(ArtGallery);
        wishlist.push(MusicHall);
        wishlist.push(Cafe);
        wishlist.push(Restaurant);
        wishlist.push(Hotel);
    }
    if era >= Era::Renaissance && meets(45) {
        wishlist.push(Bank);
        wishlist.push(Courthouse);
        wishlist.push(CityHall);
        wishlist.push(PostOffice);
        wishlist.push(Greenhouse);
        wishlist.push(Marina);
        wishlist.push(Drydock);
    }
    if era >= Era::Industrial && meets(60) {
        wishlist.push(Factory);
        wishlist.push(Barracks);
        wishlist.push(PoliceStation);
        wishlist.push(FireStation);
        wishlist.push(Pharmacy);
        wishlist.push(Clinic);
        wishlist.push(Spa);
        wishlist.push(Refinery);
        wishlist.push(PowerPlant);
        if crate::sim::transport::networks::POWER_SOURCES
            .iter()
            .any(|k| existing.contains(k))
        {
            wishlist.push(Substation);
        }
        wishlist.push(WaterTower);
        wishlist.push(Reservoir);
        wishlist.push(Warehouse);
        wishlist.push(Silo);
    }
    if era >= Era::Industrial && meets(70) {
        wishlist.push(Museum);
        wishlist.push(Lighthouse);
        wishlist.push(Lighthouse2);
        wishlist.push(BillBoard);
        wishlist.push(StreetLight);
        wishlist.push(Lamppost);
        wishlist.push(TelephonePole);
        wishlist.push(BusStop);
        wishlist.push(Crane);
        wishlist.push(Hangar);
        wishlist.push(Dock);
    }
    if era >= Era::Modern && meets(100) {
        wishlist.push(Hospital);
        wishlist.push(Apartment);
        wishlist.push(Stadium);
        wishlist.push(GasStation);
        wishlist.push(AutoShop);
        wishlist.push(Garage);
        wishlist.push(MallShop);
        wishlist.push(Supermarket);
        wishlist.push(ParkingLot);
        wishlist.push(PlayGround);
        wishlist.push(FoodTruck);
        wishlist.push(NeonSign);
        wishlist.push(ArcadeBox);
        wishlist.push(Fountain2);
    }
    if era >= Era::Modern && meets(120) {
        wishlist.push(Airport);
        wishlist.push(Greenhouse2);
        wishlist.push(MushroomFarm);
        wishlist.push(Aquaculture);
    }
    if era >= Era::Information && meets(140) {
        wishlist.push(OfficeTower);
        wishlist.push(Skyscraper);
        wishlist.push(Datacenter);
        wishlist.push(Studio);
        wishlist.push(WindTurbine);
        wishlist.push(SolarPanel);
        wishlist.push(ChargingStation);
        wishlist.push(RoboticArm);
        wishlist.push(Drone);
    }
    if era >= Era::Atomic && meets(160) {
        wishlist.push(RadioTower);
        wishlist.push(SatelliteDish);
        wishlist.push(Spaceport);
        wishlist.push(SolarArray);
        wishlist.push(WindFarm);
    }
    if era >= Era::Digital && meets(180) {
        wishlist.push(NeuralHub);
        wishlist.push(AiCore);
        wishlist.push(ResearchLab);
        wishlist.push(HoloBoard);
    }
    if era >= Era::Fusion && meets(220) {
        wishlist.push(FusionPlant);
        wishlist.push(OrbitalLift);
        wishlist.push(Biodome);
        wishlist.push(Cryolab);
        wishlist.push(NanoFab);
    }
    if era >= Era::Solar && meets(240) {
        wishlist.push(Hyperloop);
        wishlist.push(Maglev);
        wishlist.push(Hospital2);
    }
    if era >= Era::Galactic && meets(450) {
        wishlist.push(Megastructure);
    }
    wishlist
        .into_iter()
        .find(|&k| !existing.contains(&k) && needs.allows(k, existing))
}

/// A craft or civic building a tribe keeps a share of once its homes cover
/// its people. `per_people` is how many people one building serves, so a
/// tribe of twenty wants two smithies and a tribe of four wants none.
pub(crate) struct CraftNeed {
    pub(crate) kind: BuildingKind,
    pub(crate) era: Era,
    pub(crate) min_pop: usize,
    pub(crate) per_people: usize,
    /// A bakery only has grain to bake once the tribe has learned to farm.
    pub(crate) needs_agriculture: bool,
}

/// Craft and civic buildings, in the order a tribe prefers them when it lacks
/// the same share of each (see `most_lacking_craft`). Housing takes the first
/// project slot whenever homes fall short, so these used to wait until a tribe
/// had no empty house left, which never happened while it grew.
pub(crate) const CRAFT_CIVIC: [CraftNeed; 9] = [
    CraftNeed {
        kind: BuildingKind::Workshop,
        era: Era::Stone,
        min_pop: 6,
        per_people: 6,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Forge,
        era: Era::Bronze,
        min_pop: 5,
        per_people: 8,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Smithy,
        era: Era::Iron,
        min_pop: 6,
        per_people: 12,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Bakery,
        era: Era::Bronze,
        min_pop: 6,
        per_people: 10,
        needs_agriculture: true,
    },
    CraftNeed {
        kind: BuildingKind::Tavern,
        era: Era::Iron,
        min_pop: 6,
        per_people: 12,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Temple,
        era: Era::Bronze,
        min_pop: 8,
        per_people: 16,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Market,
        era: Era::Iron,
        min_pop: 8,
        per_people: 16,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::GuildHall,
        era: Era::Medieval,
        min_pop: 12,
        per_people: 30,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::CityHall,
        era: Era::Renaissance,
        min_pop: 20,
        per_people: 40,
        needs_agriculture: false,
    },
];

/// The craft or civic kind a tribe lacks most, among those its era, size and
/// knowledge allow and that are not yet in `considered`. The lack is the
/// ratio of buildings held to buildings wanted, so a tribe with one workshop
/// and six people (wants one) lacks nothing, and one with two smithies and
/// a town of forty (wants three) lacks the third. Ties keep table order.
pub(crate) fn most_lacking_craft(
    era: Era,
    pop: usize,
    agriculture: bool,
    owned: &HashMap<BuildingKind, usize>,
    considered: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    CRAFT_CIVIC
        .iter()
        .filter(|need| {
            era >= need.era
                && pop >= need.min_pop
                && (agriculture || !need.needs_agriculture)
                && !considered.contains(&need.kind)
        })
        .filter_map(|need| {
            let wanted = (pop / need.per_people).max(1);
            let held = owned.get(&need.kind).copied().unwrap_or(0);
            (held < wanted).then_some((held * 1000 / wanted, need.kind))
        })
        .min_by_key(|&(ratio, _)| ratio)
        .map(|(_, kind)| kind)
}

/// A stone-age workshop is where a tribe makes things by hand (carved bowls,
/// spoons, pipes, dolls, kites), and the workshop workplace gate needs one
/// nearby. A tribe of six raises its first one before its next home.
pub(crate) fn first_workshop_target(
    era: Era,
    pop: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    let ready = era >= Era::Stone && pop >= 6;
    (ready && !existing.contains(&BuildingKind::Workshop)).then_some(BuildingKind::Workshop)
}

#[cfg(test)]
mod tests {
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
        assert_eq!(first_workshop_target(Era::Stone, 6, &built), Some(Workshop));
        // Below six people a tribe has no room for a workshop yet.
        assert_eq!(first_workshop_target(Era::Stone, 5, &built), None);
    }

    #[test]
    fn a_tribe_lacking_a_smithy_raises_one_before_another_shrine() {
        let owned: HashMap<BuildingKind, usize> = [(Workshop, 2), (Forge, 1), (Hut, 9)].into_iter().collect();
        let considered = HashSet::default();
        // Forty people want five forges' worth of work, but only one forge stands.
        assert_eq!(
            most_lacking_craft(Era::Iron, 40, true, &owned, &considered),
            Some(Smithy)
        );
    }

    #[test]
    fn a_tribe_that_has_no_grain_to_bake_does_not_raise_a_bakery() {
        // Workshop and forge already stand, so the bakery is the lack a farming tribe has.
        let owned: HashMap<BuildingKind, usize> = [(Workshop, 2), (Forge, 1)].into_iter().collect();
        let considered = HashSet::default();
        assert_ne!(
            most_lacking_craft(Era::Bronze, 12, false, &owned, &considered),
            Some(Bakery)
        );
        assert_eq!(
            most_lacking_craft(Era::Bronze, 12, true, &owned, &considered),
            Some(Bakery)
        );
    }

    #[test]
    fn a_small_tribe_wants_no_more_craft_than_its_size_allows() {
        let owned: HashMap<BuildingKind, usize> = [(Workshop, 1)].into_iter().collect();
        let considered = HashSet::default();
        // Five people are too few for any craft beyond the first workshop.
        assert_eq!(
            most_lacking_craft(Era::Stone, 5, false, &owned, &considered),
            None
        );
    }

    #[test]
    fn the_wishlist_raises_no_station_and_no_substation_before_its_power_source() {
        let mut existing: HashSet<BuildingKind> = HashSet::default();
        while let Some(kind) = next_target_building(Era::Galactic, 1_000, 1_000, &existing) {
            assert_ne!(kind, TrainStation, "stations come with the lines that serve them");
            if kind == Substation {
                assert!(
                    crate::sim::transport::networks::POWER_SOURCES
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
        while let Some(kind) = next_needed_building(Era::Galactic, 1_000, 1_000, &existing, &needs) {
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
        assert_eq!(first_workshop_target(Era::Stone, 40, &built), None);
    }
}
