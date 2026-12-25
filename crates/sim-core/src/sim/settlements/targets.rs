use super::buildings::BuildingKind;
use super::construction::*;
use super::ports::*;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};

/// Faith at which a tribe raises a place of worship to its gods.
pub(crate) const DEVOUT_FAITH: i32 = 8;

/// A shrine (or, from the Bronze Age, a temple) for a tribe whose prayers
/// the gods have answered often, if it has no place of worship yet.
pub(crate) fn devout_target(
    world: &impl World,
    lid: &str,
    era: Age,
    pop: usize,
    considered: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    if era < Age::Stone || world.faith(lid).is_none_or(|faith| faith < DEVOUT_FAITH) {
        return None;
    }
    let worship = [Shrine, Temple, Cathedral, Mosque, Synagogue, Pagoda];
    if worship.iter().any(|k| considered.contains(k)) {
        return None;
    }
    let temple_ready =
        era >= Age::Bronze && pop >= construction_population_requirement(12, world.population_limit());
    Some(if temple_ready { Temple } else { Shrine })
}

/// Modern science needs somewhere to be done, and without a laboratory no
/// tribe learns anything past the Industrial age. A tribe raises its
/// schools, observatory and university ahead of the rest of the town so the
/// ages beyond are never held up behind a long list of market stalls.
pub(crate) fn research_target(
    era: Age,
    pop: usize,
    population_limit: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    use BuildingKind::*;
    const RESEARCH_FIRST: [(Age, usize, BuildingKind); 6] = [
        (Age::Classical, 18, School),
        (Age::Classical, 18, Library),
        (Age::Classical, 22, Observatory),
        (Age::Renaissance, 40, University),
        (Age::Information, 140, Datacenter),
        (Age::Digital, 180, ResearchLab),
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

    pub(crate) fn of(world: &impl World, lineage: &str, agriculture: bool) -> Self {
        use crate::world::tiles::Tile;
        let town = super::town::main_town(world, lineage);
        let (cx, cy) = town
            .map(|t| (t.center[0], t.center[1]))
            .unwrap_or_else(|| world.lineage_center(lineage));
        let near = |reach: i32, want: &dyn Fn(Tile) -> bool| {
            (-reach..=reach).any(|dy| (-reach..=reach).any(|dx| want(world.tile(cx + dx, cy + dy))))
        };
        let pick = lineage.bytes().map(usize::from).sum::<usize>() % GREAT_WORSHIP.len();
        Needs {
            shore: near(16, &|t| t == Tile::Water),
            rock: near(20, &|t| matches!(t, Tile::Rock | Tile::Mineral)),
            fields: world.has_fields(lineage)
                || world
                    .settlements()
                    .buildings
                    .iter()
                    .any(|b| b.kind == BuildingKind::Pen && b.owner_lineage.as_deref() == Some(lineage)),
            dense: town.is_some_and(|t| {
                world
                    .settlements()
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
    era: Age,
    pop: usize,
    population_limit: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    next_needed_building(era, pop, population_limit, existing, &Needs::any())
}

pub(crate) fn next_needed_building(
    era: Age,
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
    if era >= Age::Stone && meets(3) {
        wishlist.push(Hut);
        wishlist.push(Tent);
        wishlist.push(Well);
        wishlist.push(Signpost);
        wishlist.push(Shrine);
    }
    if era >= Age::Stone && meets(6) {
        wishlist.push(Watchtower);
        wishlist.push(Fence);
        wishlist.push(Gate);
        wishlist.push(Cart);
    }
    if era >= Age::Bronze && meets(8) {
        wishlist.push(House);
        wishlist.push(Forge);
        wishlist.push(Granary);
        wishlist.push(MarketStall);
        wishlist.push(Smithy);
    }
    if era >= Age::Bronze && meets(10) {
        wishlist.push(Quarry);
        wishlist.push(Mine);
        wishlist.push(SawMill);
        wishlist.push(Tannery);
        wishlist.push(Stable);
    }
    if era >= Age::Bronze && meets(12) {
        wishlist.push(Temple);
        wishlist.push(Garden);
        wishlist.push(Orchard);
        wishlist.push(Pond);
        wishlist.push(Cemetery);
        wishlist.push(Monument);
        wishlist.push(Obelisk);
    }
    if era >= Age::Iron && meets(15) {
        wishlist.push(Market);
        wishlist.push(Workshop);
        wishlist.push(Plaza);
        wishlist.push(Port);
        wishlist.push(FoodCart);
    }
    if era >= Age::Iron && meets(18) {
        wishlist.push(Butcher);
        wishlist.push(Fishmonger);
        wishlist.push(Cheesemonger);
        wishlist.push(Herbalist);
        wishlist.push(Tailor);
        wishlist.push(Cobbler);
        wishlist.push(Goldsmith);
    }
    if era >= Age::Classical && meets(18) {
        wishlist.push(School);
        wishlist.push(Library);
        wishlist.push(Bridge);
        wishlist.push(Bathhouse);
        wishlist.push(Pyramid);
        wishlist.push(Ziggurat);
        wishlist.push(Coliseum);
        wishlist.push(TriumphalArch);
    }
    if era >= Age::Classical && meets(22) {
        wishlist.push(Aqueduct);
        wishlist.push(Observatory);
        wishlist.push(ClockTower);
        wishlist.push(Mausoleum);
        wishlist.push(Pavilion);
        wishlist.push(Gazebo);
        wishlist.push(Bandstand);
    }
    if era >= Age::Medieval && meets(25) {
        wishlist.push(Manor);
        wishlist.push(Mill);
        wishlist.push(Castle);
        wishlist.push(Tavern);
        wishlist.push(Brewery);
        wishlist.push(Apothecary);
        wishlist.push(Jeweler);
        wishlist.push(Scribe);
    }
    if era >= Age::Medieval && meets(30) {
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
    if era >= Age::Renaissance && meets(40) {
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
    if era >= Age::Renaissance && meets(45) {
        wishlist.push(Bank);
        wishlist.push(Courthouse);
        wishlist.push(CityHall);
        wishlist.push(PostOffice);
        wishlist.push(Greenhouse);
        wishlist.push(Marina);
        wishlist.push(Drydock);
    }
    if era >= Age::Industrial && meets(60) {
        wishlist.push(Factory);
        wishlist.push(Barracks);
        wishlist.push(PoliceStation);
        wishlist.push(FireStation);
        wishlist.push(Pharmacy);
        wishlist.push(Clinic);
        wishlist.push(Spa);
        wishlist.push(Refinery);
        wishlist.push(PowerPlant);
        if super::buildings::POWER_SOURCES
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
    if era >= Age::Industrial && meets(70) {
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
    if era >= Age::Modern && meets(100) {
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
    if era >= Age::Modern && meets(120) {
        wishlist.push(Airport);
        wishlist.push(Greenhouse2);
        wishlist.push(MushroomFarm);
        wishlist.push(Aquaculture);
    }
    if era >= Age::Information && meets(140) {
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
    if era >= Age::Atomic && meets(160) {
        wishlist.push(RadioTower);
        wishlist.push(SatelliteDish);
        wishlist.push(Spaceport);
        wishlist.push(SolarArray);
        wishlist.push(WindFarm);
    }
    if era >= Age::Digital && meets(180) {
        wishlist.push(NeuralHub);
        wishlist.push(AiCore);
        wishlist.push(ResearchLab);
        wishlist.push(HoloBoard);
    }
    if era >= Age::Fusion && meets(220) {
        wishlist.push(FusionPlant);
        wishlist.push(OrbitalLift);
        wishlist.push(Biodome);
        wishlist.push(Cryolab);
        wishlist.push(NanoFab);
    }
    if era >= Age::Solar && meets(240) {
        wishlist.push(Hyperloop);
        wishlist.push(Maglev);
        wishlist.push(Hospital2);
    }
    if era >= Age::Galactic && meets(450) {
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
    pub(crate) era: Age,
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
        era: Age::Stone,
        min_pop: 6,
        per_people: 6,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Forge,
        era: Age::Bronze,
        min_pop: 5,
        per_people: 8,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Smithy,
        era: Age::Iron,
        min_pop: 6,
        per_people: 12,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Bakery,
        era: Age::Bronze,
        min_pop: 6,
        per_people: 10,
        needs_agriculture: true,
    },
    CraftNeed {
        kind: BuildingKind::Tavern,
        era: Age::Iron,
        min_pop: 6,
        per_people: 12,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Temple,
        era: Age::Bronze,
        min_pop: 8,
        per_people: 16,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::Market,
        era: Age::Iron,
        min_pop: 8,
        per_people: 16,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::GuildHall,
        era: Age::Medieval,
        min_pop: 12,
        per_people: 30,
        needs_agriculture: false,
    },
    CraftNeed {
        kind: BuildingKind::CityHall,
        era: Age::Renaissance,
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
    era: Age,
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
    era: Age,
    pop: usize,
    existing: &HashSet<BuildingKind>,
) -> Option<BuildingKind> {
    let ready = era >= Age::Stone && pop >= 6;
    (ready && !existing.contains(&BuildingKind::Workshop)).then_some(BuildingKind::Workshop)
}

#[cfg(test)]
#[path = "targets_tests.rs"]
mod tests;
