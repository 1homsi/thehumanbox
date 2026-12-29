//! What people need from the rest of the world, in their own words.
//! The person itself (`crate::organism`) is this domain's own model.

use super::People;
use crate::intern::Sym;
use crate::organism::{
    columns::OrganismColumns,
    lessons::Lessons,
    organism::{Discoveries, Organism},
    vocabulary::Vocabulary,
};
use crate::world::tiles::Tile;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

pub(crate) type Place = (i32, i32);

/// The size of the map. The numbers come from the adapter.
pub(crate) struct Map;

pub(crate) trait Dimensions {
    const WIDTH: usize;
    const HEIGHT: usize;
    fn in_bounds(x: i32, y: i32) -> bool;
    fn clamp(x: i32, y: i32) -> Place;
}

pub(crate) const WIDTH: usize = Map::WIDTH;
pub(crate) const HEIGHT: usize = Map::HEIGHT;

/// How far a tribe has come, which decides the trades it knows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Era {
    PreStone,
    Stone,
    Bronze,
    Iron,
    Classical,
    Medieval,
    Renaissance,
    Industrial,
    Modern,
    Information,
    Atomic,
    Space,
    Digital,
    Quantum,
    Solar,
    Fusion,
    Genetic,
    Orbital,
    Lunar,
    Martian,
    Cyber,
    Neural,
    Posthuman,
    Interstellar,
    Singularity,
    Galactic,
    Dyson,
    Kardashev2,
    Kardashev3,
    Stellar,
    Nebular,
    Universal,
    Multiverse,
    Transcendent,
    Eldritch,
    Voidborn,
    Chronal,
    Akashic,
    Entropic,
    Oneiric,
    Mythic,
    Demiurge,
    Pantheon,
    Omega,
    Rebirth,
    Bloom,
    Confluence,
    Starweave,
}

impl Era {
    pub(crate) const ALL: [Era; 48] = [
        Era::PreStone,
        Era::Stone,
        Era::Bronze,
        Era::Iron,
        Era::Classical,
        Era::Medieval,
        Era::Renaissance,
        Era::Industrial,
        Era::Modern,
        Era::Information,
        Era::Atomic,
        Era::Space,
        Era::Digital,
        Era::Quantum,
        Era::Solar,
        Era::Fusion,
        Era::Genetic,
        Era::Orbital,
        Era::Lunar,
        Era::Martian,
        Era::Cyber,
        Era::Neural,
        Era::Posthuman,
        Era::Interstellar,
        Era::Singularity,
        Era::Galactic,
        Era::Dyson,
        Era::Kardashev2,
        Era::Kardashev3,
        Era::Stellar,
        Era::Nebular,
        Era::Universal,
        Era::Multiverse,
        Era::Transcendent,
        Era::Eldritch,
        Era::Voidborn,
        Era::Chronal,
        Era::Akashic,
        Era::Entropic,
        Era::Oneiric,
        Era::Mythic,
        Era::Demiurge,
        Era::Pantheon,
        Era::Omega,
        Era::Rebirth,
        Era::Bloom,
        Era::Confluence,
        Era::Starweave,
    ];
}

/// The places people live, work and meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum BuildingKind {
    Hut,
    House,
    Manor,
    TownHouse,
    Apartment,
    School,
    University,
    Library,
    Market,
    Temple,
    Factory,
    Hospital,
    Forge,
    Mill,
    Bakery,
    Inn,
    Bank,
    Workshop,
    Granary,
    Barracks,
    Lighthouse,
    Windmill,
    Watermill,
    Aqueduct,
    Bridge,
    Wall,
    Tower,
    Plaza,
    Statue,
    Fountain,
    TrainStation,
    Airport,
    Port,
    Stadium,
    Museum,
    Cathedral,
    Castle,
    Theatre,
    Observatory,
    Tavern,
    Brewery,
    Butcher,
    Fishmonger,
    Cheesemonger,
    Tailor,
    Cobbler,
    ClothingShop,
    Jeweler,
    Apothecary,
    Herbalist,
    Barbershop,
    Scribe,
    BookStore,
    ArtGallery,
    MusicHall,
    Cafe,
    Restaurant,
    Hotel,
    GuildHall,
    Courthouse,
    CityHall,
    PostOffice,
    PoliceStation,
    FireStation,
    Pharmacy,
    Clinic,
    Spa,
    Bathhouse,
    Greenhouse,
    Vineyard,
    Ranch,
    Stable,
    Kennel,
    Dovecote,
    Quarry,
    Mine,
    SawMill,
    Tannery,
    Smithy,
    Goldsmith,
    Refinery,
    PowerPlant,
    Substation,
    WaterTower,
    Reservoir,
    GasStation,
    AutoShop,
    Garage,
    MallShop,
    Supermarket,
    OfficeTower,
    Skyscraper,
    Datacenter,
    Studio,
    Spaceport,
    OrbitalLift,
    SolarArray,
    WindFarm,
    FusionPlant,
    NeuralHub,
    AiCore,
    Biodome,
    Cryolab,
    NanoFab,
    Hyperloop,
    Maglev,
    Hospital2,
    ResearchLab,
    Megastructure,
    Well,
    Lamppost,
    Signpost,
    MarketStall,
    FoodCart,
    Cart,
    Tent,
    Pavilion,
    Gazebo,
    Bench,
    Fence,
    Gate,
    Watchtower,
    Gallows,
    Monument,
    Obelisk,
    Shrine,
    Cemetery,
    GraveStone,
    Garden,
    Orchard,
    Pond,
    PlayGround,
    FlagPole,
    Bandstand,
    Kiosk,
    BillBoard,
    TelephonePole,
    StreetLight,
    BusStop,
    ParkingLot,
    Crosswalk,
    Pyramid,
    Ziggurat,
    Coliseum,
    TriumphalArch,
    ClockTower,
    Mosque,
    Synagogue,
    Pagoda,
    Stupa,
    Mausoleum,
    Hangar,
    Silo,
    Warehouse,
    Dock,
    Marina,
    Lighthouse2,
    Drydock,
    Shipyard,
    Crane,
    RadioTower,
    SatelliteDish,
    WindTurbine,
    SolarPanel,
    ChargingStation,
    RoboticArm,
    Drone,
    HoloBoard,
    NeonSign,
    ArcadeBox,
    Fountain2,
    FoodTruck,
    Greenhouse2,
    MushroomFarm,
    Aquaculture,
    Pen,
    Barn,
    Longhouse,
}

impl BuildingKind {
    pub(crate) const ALL: [BuildingKind; 178] = [
        BuildingKind::Hut,
        BuildingKind::House,
        BuildingKind::Manor,
        BuildingKind::TownHouse,
        BuildingKind::Apartment,
        BuildingKind::School,
        BuildingKind::University,
        BuildingKind::Library,
        BuildingKind::Market,
        BuildingKind::Temple,
        BuildingKind::Factory,
        BuildingKind::Hospital,
        BuildingKind::Forge,
        BuildingKind::Mill,
        BuildingKind::Bakery,
        BuildingKind::Inn,
        BuildingKind::Bank,
        BuildingKind::Workshop,
        BuildingKind::Granary,
        BuildingKind::Barracks,
        BuildingKind::Lighthouse,
        BuildingKind::Windmill,
        BuildingKind::Watermill,
        BuildingKind::Aqueduct,
        BuildingKind::Bridge,
        BuildingKind::Wall,
        BuildingKind::Tower,
        BuildingKind::Plaza,
        BuildingKind::Statue,
        BuildingKind::Fountain,
        BuildingKind::TrainStation,
        BuildingKind::Airport,
        BuildingKind::Port,
        BuildingKind::Stadium,
        BuildingKind::Museum,
        BuildingKind::Cathedral,
        BuildingKind::Castle,
        BuildingKind::Theatre,
        BuildingKind::Observatory,
        BuildingKind::Tavern,
        BuildingKind::Brewery,
        BuildingKind::Butcher,
        BuildingKind::Fishmonger,
        BuildingKind::Cheesemonger,
        BuildingKind::Tailor,
        BuildingKind::Cobbler,
        BuildingKind::ClothingShop,
        BuildingKind::Jeweler,
        BuildingKind::Apothecary,
        BuildingKind::Herbalist,
        BuildingKind::Barbershop,
        BuildingKind::Scribe,
        BuildingKind::BookStore,
        BuildingKind::ArtGallery,
        BuildingKind::MusicHall,
        BuildingKind::Cafe,
        BuildingKind::Restaurant,
        BuildingKind::Hotel,
        BuildingKind::GuildHall,
        BuildingKind::Courthouse,
        BuildingKind::CityHall,
        BuildingKind::PostOffice,
        BuildingKind::PoliceStation,
        BuildingKind::FireStation,
        BuildingKind::Pharmacy,
        BuildingKind::Clinic,
        BuildingKind::Spa,
        BuildingKind::Bathhouse,
        BuildingKind::Greenhouse,
        BuildingKind::Vineyard,
        BuildingKind::Ranch,
        BuildingKind::Stable,
        BuildingKind::Kennel,
        BuildingKind::Dovecote,
        BuildingKind::Quarry,
        BuildingKind::Mine,
        BuildingKind::SawMill,
        BuildingKind::Tannery,
        BuildingKind::Smithy,
        BuildingKind::Goldsmith,
        BuildingKind::Refinery,
        BuildingKind::PowerPlant,
        BuildingKind::Substation,
        BuildingKind::WaterTower,
        BuildingKind::Reservoir,
        BuildingKind::GasStation,
        BuildingKind::AutoShop,
        BuildingKind::Garage,
        BuildingKind::MallShop,
        BuildingKind::Supermarket,
        BuildingKind::OfficeTower,
        BuildingKind::Skyscraper,
        BuildingKind::Datacenter,
        BuildingKind::Studio,
        BuildingKind::Spaceport,
        BuildingKind::OrbitalLift,
        BuildingKind::SolarArray,
        BuildingKind::WindFarm,
        BuildingKind::FusionPlant,
        BuildingKind::NeuralHub,
        BuildingKind::AiCore,
        BuildingKind::Biodome,
        BuildingKind::Cryolab,
        BuildingKind::NanoFab,
        BuildingKind::Hyperloop,
        BuildingKind::Maglev,
        BuildingKind::Hospital2,
        BuildingKind::ResearchLab,
        BuildingKind::Megastructure,
        BuildingKind::Well,
        BuildingKind::Lamppost,
        BuildingKind::Signpost,
        BuildingKind::MarketStall,
        BuildingKind::FoodCart,
        BuildingKind::Cart,
        BuildingKind::Tent,
        BuildingKind::Pavilion,
        BuildingKind::Gazebo,
        BuildingKind::Bench,
        BuildingKind::Fence,
        BuildingKind::Gate,
        BuildingKind::Watchtower,
        BuildingKind::Gallows,
        BuildingKind::Monument,
        BuildingKind::Obelisk,
        BuildingKind::Shrine,
        BuildingKind::Cemetery,
        BuildingKind::GraveStone,
        BuildingKind::Garden,
        BuildingKind::Orchard,
        BuildingKind::Pond,
        BuildingKind::PlayGround,
        BuildingKind::FlagPole,
        BuildingKind::Bandstand,
        BuildingKind::Kiosk,
        BuildingKind::BillBoard,
        BuildingKind::TelephonePole,
        BuildingKind::StreetLight,
        BuildingKind::BusStop,
        BuildingKind::ParkingLot,
        BuildingKind::Crosswalk,
        BuildingKind::Pyramid,
        BuildingKind::Ziggurat,
        BuildingKind::Coliseum,
        BuildingKind::TriumphalArch,
        BuildingKind::ClockTower,
        BuildingKind::Mosque,
        BuildingKind::Synagogue,
        BuildingKind::Pagoda,
        BuildingKind::Stupa,
        BuildingKind::Mausoleum,
        BuildingKind::Hangar,
        BuildingKind::Silo,
        BuildingKind::Warehouse,
        BuildingKind::Dock,
        BuildingKind::Marina,
        BuildingKind::Lighthouse2,
        BuildingKind::Drydock,
        BuildingKind::Shipyard,
        BuildingKind::Crane,
        BuildingKind::RadioTower,
        BuildingKind::SatelliteDish,
        BuildingKind::WindTurbine,
        BuildingKind::SolarPanel,
        BuildingKind::ChargingStation,
        BuildingKind::RoboticArm,
        BuildingKind::Drone,
        BuildingKind::HoloBoard,
        BuildingKind::NeonSign,
        BuildingKind::ArcadeBox,
        BuildingKind::Fountain2,
        BuildingKind::FoodTruck,
        BuildingKind::Greenhouse2,
        BuildingKind::MushroomFarm,
        BuildingKind::Aquaculture,
        BuildingKind::Pen,
        BuildingKind::Barn,
        BuildingKind::Longhouse,
    ];
}

/// The land people settle on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Biome {
    Volcanic,
    Tundra,
    Desert,
    Grassland,
    Wetland,
    Forest,
    Jungle,
    Savanna,
    Taiga,
    Badlands,
}

/// Laws that change how people live.
#[derive(Clone, Copy)]
pub(crate) enum Law {
    ChildLabour,
    Marriage,
    SafetyNet,
    FreedomOfSpeech,
}

/// A building as people see it.
#[derive(Clone, Copy)]
pub(crate) struct Building {
    pub id: u32,
    pub kind: BuildingKind,
    pub owner_lineage: Option<Sym>,
    pub x: i32,
    pub y: i32,
    pub size: (u8, u8),
    pub stock: u32,
    pub damage: f32,
    pub decorative: bool,
    pub complete: bool,
    pub ruined: bool,
    /// The age this kind of building comes in.
    pub opens: Era,
    pub market: bool,
}

impl Building {
    pub fn is_complete(&self) -> bool {
        self.complete
    }
    pub fn is_ruined(&self) -> bool {
        self.ruined
    }
    pub fn is_operational(&self) -> bool {
        !self.decorative && self.complete && !self.ruined
    }
    pub fn footprint(&self) -> (u8, u8) {
        self.size
    }
    pub fn closest_footprint_tile(&self, x: i32, y: i32) -> Place {
        (
            x.clamp(self.x, self.x + i32::from(self.size.0) - 1),
            y.clamp(self.y, self.y + i32::from(self.size.1) - 1),
        )
    }
}

/// A field someone can work.
pub(crate) struct Field {
    pub at: Place,
    pub ripe: bool,
    pub harvested: bool,
}

/// The sides of a person that other domains look after.
pub(crate) trait Facets: Sized {
    fn infection(&self) -> f32;
    fn set_infection(&mut self, level: f32);
    fn ease_sickness(&mut self, by: f32);
    fn shake_off_sickness(&mut self, keep: f32);
    fn piety(&self) -> f32;
    fn set_piety(&mut self, level: f32);
    fn vocabulary(&self) -> &Vocabulary;
    fn speech(&mut self) -> &mut Vocabulary;
    fn adopt_words(&mut self, words: Vocabulary);
    fn preserve_speech(&mut self);
    /// Children speak what those around them speak.
    fn raise_among(&mut self, mother: &Self, people: &[Self], tick: u64);
    /// How well two people understand each other, from none to one.
    fn understands(&self, other: &Self) -> f32;
    fn found_people(&mut self, tribe: Sym);
    fn speak_as_one(people: &mut [Self]);
    fn discoveries(&self) -> &Discoveries;
    fn discoveries_mut(&mut self) -> &mut Discoveries;
    fn lessons(&self) -> &Lessons;
    fn lessons_mut(&mut self) -> &mut Lessons;
    fn literacy(&self) -> f32;
    fn set_literacy(&mut self, level: f32);
    fn practise_reading(&mut self, by: f32, cap: f32);
    fn degrees(&self) -> &[String];
    fn attend_school(&mut self, ticks: u32);
    fn study(&mut self, ticks: u32);
    fn university_ticks(&self) -> u32;
    fn graduate(&mut self);
    fn attitudes(&self) -> &std::collections::BTreeMap<Sym, f32>;
    fn feel(&mut self, tribe: Sym, attitude: f32);
    fn resent(&mut self, tribe: Sym, by: f32);
    fn challenged(&mut self, tick: u64);
    // What they own and do for a living.
    fn wealth(&self) -> u32;
    fn earn(&mut self, amount: u32);
    fn spend(&mut self, amount: u32);
    fn water(&self) -> u8;
    fn set_water(&mut self, amount: u8);
    fn add_water(&mut self, amount: u8);
    fn take_water(&mut self, amount: u8);
    fn food(&self) -> u8;
    fn set_food(&mut self, amount: u8);
    fn add_food(&mut self, amount: u8);
    fn take_food(&mut self, amount: u8);
    fn wood(&self) -> u8;
    fn set_wood(&mut self, amount: u8);
    fn add_wood(&mut self, amount: u8);
    fn take_wood(&mut self, amount: u8);
    fn stone(&self) -> u8;
    fn add_stone(&mut self, amount: u8);
    fn take_stone(&mut self, amount: u8);
    fn tools(&self) -> &BTreeMap<String, u8>;
    fn specialty(&self) -> Option<&str>;
    fn set_specialty(&mut self, trade: Option<String>);
    fn mounted_vehicle(&self) -> Option<u32>;
    fn seeks_work(&self) -> bool;
    /// Whether they are grown and fit enough for building work.
    fn can_build(&self) -> bool;
    fn is_elder(&self) -> bool;
    fn become_elder(&mut self);
    fn is_leader(&self) -> bool;
    /// Whether an action is over in one go, so it is no work to carry on with.
    fn done_once(action: usize) -> bool;
}

/// The land, as someone standing on it sees it.
pub(crate) trait Ground {
    fn get(&self, x: i32, y: i32) -> Tile;
    fn biome_at(&self, x: i32, y: i32) -> Biome;
    fn fertility_at(&self, x: i32, y: i32) -> f32;
    fn hazard_at(&self, x: i32, y: i32) -> f32;
    fn depth_at(&self, x: i32, y: i32) -> f32;
    fn temp_at(&self, x: i32, y: i32) -> f32;
    fn is_wet(&self, tile: Tile, x: i32, y: i32) -> bool;
    fn water_beside(&self, x: i32, y: i32) -> Option<Place>;
    fn nearest_visible(&self, who: &Organism, tile: Tile, reach: i32) -> Option<Place>;
    fn nearest_visible_where(
        &self,
        who: &Organism,
        tile: Tile,
        reach: i32,
        accept: impl Fn(Place) -> bool,
    ) -> Option<Place>;
    /// The step that takes someone toward a place.
    fn toward(&self, who: &Organism, target: Place) -> usize;
    fn drinks_here(&self, who: &Organism) -> Option<Place>;
    fn clean_water(&self, who: &Organism) -> Option<Place>;
    fn known_water(
        &self,
        who: &Organism,
        danger: &crate::hashing::FxHashMap<Place, f32>,
        urgency: f32,
        accept: impl Fn(Place) -> bool,
    ) -> Option<Place>;
}

/// Who stands near whom.
pub(crate) trait Nearby: Sync {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize>;
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>);
    fn ordered_nearby<'a>(
        &self,
        people: &'a [Organism],
        x: f32,
        y: f32,
        radius: i32,
    ) -> impl Iterator<Item = (usize, &'a Organism)>;
}

pub trait News {
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str);
}

/// What the world counts over its whole history.
pub trait Records {
    fn birth(&mut self, tick: u64);
    fn alliance(&mut self);
    fn gift(&mut self, giver: String, receiver: String);
    fn challenge(&mut self);
    fn quarrel(&mut self, struck: String, striker: String);
}

pub(crate) trait Society: Sync {
    type Index: Nearby;
    type Events: News;
    fn people(&self) -> &[Organism];
    fn people_mut(&mut self) -> &mut Vec<Organism>;
    fn life(&self) -> &People;
    fn life_mut(&mut self) -> &mut People;
    fn columns(&self) -> &OrganismColumns;
    fn columns_mut(&mut self) -> &mut OrganismColumns;
    /// The people to change and the news to tell, together.
    fn telling(&mut self) -> (&mut [Organism], &mut Self::Events);
    fn refresh_lineages(&mut self);
    /// Everyone living by place, from the columns.
    fn crowd_index(&self, size: i32) -> Self::Index;
    /// The same, from the people themselves.
    fn around(&self, size: i32) -> Self::Index;
    fn population_limit(&self) -> usize;
    fn accommodate_arrivals(&mut self);
    fn pay_respects(&mut self, who: usize);
    fn reach_scouted_land(&mut self, who: usize);
    /// Whether a journey is a look at land worth settling.
    fn is_scouting(&self, journey: &str) -> bool;
    /// Everyone aboard a vehicle.
    fn aboard(&self) -> crate::hashing::FxHashSet<&str>;
    /// Whether someone steers a boat on this tile.
    fn steers_boat_at(&self, who: Sym, x: i32, y: i32) -> bool;
    fn note_rescue(&mut self);
}

pub(crate) trait Surroundings {
    type Land: Ground;
    fn land(&self) -> &Self::Land;
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.land().get(x, y)
    }
    /// The steps of a walk from one place to another, when there is a way without wading: people settled down turn
    /// back at the water's edge.
    fn dry_way(&self, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>>;
    /// Burns the ground bare.
    fn scorch(&mut self, x: i32, y: i32);
    /// The land to read, the people to change and the dice to roll, together.
    fn settling(&mut self) -> (&Self::Land, &mut Vec<Organism>, &mut ChaCha8Rng);
    /// Zero for clear, two for a storm.
    fn weather_kind(&self) -> u8;
    fn hard_winter(&self) -> bool;
    fn season(&self) -> &'static str;
    fn is_night(&self) -> bool;
    fn season_temperature_now(&self) -> f32;
    fn game(&self) -> impl Iterator<Item = Place>;
    fn fish_school_near(&self, x: f32, y: f32) -> usize;
    fn fields(&self, tribe: &str) -> impl Iterator<Item = Field>;
}

pub(crate) trait Buildings {
    fn buildings(&self) -> impl Iterator<Item = Building>;
    fn no_buildings(&self) -> bool;
    fn visit_near(&self, x: i32, y: i32, reach: i32, visit: impl FnMut(usize, &Building));
    fn any_near(&self, x: i32, y: i32, reach: i32, test: impl FnMut(&Building) -> bool) -> bool;
    fn take_stock(&mut self, building: usize, meals: u32);
    /// The food a tribe has in store.
    fn stores(&self, tribe: &str) -> u32;
    /// Meals that leave a store in one pass.
    fn rations_per_pass(&self) -> u32;
    /// Whether someone is on a building shift.
    fn on_construction(&self, who: Sym) -> bool;
    /// Whether someone is moving away for work.
    fn travelling_for_work(&self, who: &str) -> bool;
    /// Towns by number and centre, with whether each was laid out.
    fn towns(&self, tribe: Sym) -> impl Iterator<Item = (u32, Place, bool)>;
    /// The centre of every village and larger place, with its tribe.
    fn villages(&self) -> Vec<(Place, String)>;
    /// The work a person's town is known for.
    /// The hour, the weather and the season, as far as they bear on work.
    fn work_circumstances(&self) -> Vec<crate::organism::insight::When>;
    fn town_skill(&self, who: usize) -> Option<crate::organism::skills::Skill>;
}

pub(crate) trait Tribes {
    fn known_name(&self, tribe: &str) -> Option<&String>;
    fn tribe_name(&self, tribe: &str) -> String;
    fn tribe_count(&self) -> usize;
    fn tribe_ids(&self) -> Vec<String>;
    fn name_tribe(&mut self, tribe: String, name: String);
    fn era(&self, tribe: &str) -> Era;
    fn known_era(&self, tribe: &str) -> Option<Era>;
    /// The passing age within an era that a tribe is living through.
    fn city_age(&self, tribe: Sym, era: Era) -> Option<&'static str>;
    fn inherit_era(&mut self, parent: &str, child: &str);
    fn generations_reached(&self, tribe: &str) -> u32;
    fn reach_generation(&mut self, tribe: &str, generation: u32);
    fn has_law(&self, tribe: &str, law: Law) -> bool;
    fn leader(&self, tribe: &str) -> Option<&str>;
    fn treasury(&self, tribe: &str) -> u64;
    fn spend_treasury(&mut self, tribe: &str, coins: u64);
    /// Pays someone for training when the law provides for it.
    fn pay_for_training(&mut self, tribe: Sym) -> bool;
    fn remembers_hard_winter(&self, tribe: &str) -> bool;
    fn in_recession(&self, tribe: &str) -> bool;
}

pub(crate) trait Customs {
    fn gathering_for(&self, tribe: &str) -> Option<Place>;
    fn festival_for(&self, tribe: &str) -> Option<Place>;
    fn loan_word(&mut self, from: &str, to: &str) -> bool;
    fn hand_down_customs(&mut self, from: &str, to: &str);
    /// What a tribe's elders tell of the player from before a child was born.
    fn sky_story(&self, tribe: &str, before: u64) -> Option<String>;
    /// How often misfortune strikes in this world.
    fn misfortune(&self) -> f32;
    /// How some people feel, on average, about each tribe.
    fn mood_toward(&self, people: &[usize], tribe: &str) -> f32;
    fn remember_marriage(&mut self, a: &str, b: &str, warmth: f32);
    /// Makes peace between two tribes that have no treaty yet.
    fn make_peace(&mut self, a: &str, b: &str, until: u64) -> bool;
}

pub(crate) trait Story {
    fn now(&self) -> u64;
    fn rng(&mut self) -> &mut ChaCha8Rng;
    fn on_minute(&self, every: u64, phase: u64) -> bool;
    fn turn_every(&self) -> u64;
    fn event(&mut self, kind: &str, who: &str, detail: &str);
    fn headline(&mut self, line: String);
    /// What happened since a tick: when, what kind, to whom, and the detail.
    fn news_since(&self, tick: u64, wanted: impl Fn(&str) -> bool) -> Vec<(u64, String, String, String)>;
    fn chronicle(
        &mut self,
        tribe: &str,
        kind: &'static str,
        other: Option<&str>,
        detail: Option<&str>,
        at: Option<Place>,
    );
    fn chronicle_home(&self, tribe: &str) -> Option<Place>;
}

pub(crate) trait World: Society + Surroundings + Buildings + Tribes + Customs + Story {}
