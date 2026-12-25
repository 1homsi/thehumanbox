use super::{Transport, Travel};
use crate::hashing::{FxHashMap, FxHashSet};
use crate::intern::Sym;
use crate::world::tiles::Tile;
pub struct Map;
pub type Cell = (i32, i32);
pub type Memory = FxHashMap<Cell, f32>;
pub struct Journey<'a> {
    pub target: Cell,
    pub description: &'a str,
}
pub struct Field<'a> {
    pub harvested: bool,
    pub owner_lineage: &'a str,
    pub x: i32,
    pub y: i32,
}
pub struct Agreement {
    pub lineage_a: Sym,
    pub lineage_b: Sym,
    pub kind: TreatyKind,
}
pub struct Route<'a> {
    pub lineage_a: &'a str,
    pub lineage_b: &'a str,
    pub deliveries: u32,
    pub last_dispatch_tick: u64,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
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
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TreatyKind {
    Alliance,
    Trade,
    Defensive,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuildingKind {
    Bridge,
    Fountain,
    FusionPlant,
    Gate,
    Granary,
    Lighthouse,
    Lighthouse2,
    Mine,
    PowerPlant,
    Quarry,
    SawMill,
    Shipyard,
    SolarArray,
    SolarPanel,
    Substation,
    TrainStation,
    Warehouse,
    Well,
    WindFarm,
    WindTurbine,
    Other,
}
pub trait Dimensions {
    const GRANARY_CAP: u32;
    const WIDTH: usize;
    const HEIGHT: usize;
    const THIRSTY: f32;
    const CART_PHASE: u64;
    const COLONY_PHASE: u64;
    const DIRECTIONS: [Cell; 8];
    const BUILDER_ROADS: u32;
    const ROAD_NONE: u8;
    const ROAD_TRACK: u8;
    const ROAD_RAIL: u8;
    const ROAD_BRIDGE: u8;
    const ROAD_CANAL: u8;
    fn in_bounds(x: i32, y: i32) -> bool;
    fn station_size() -> (u8, u8);
    fn idx(x: i32, y: i32) -> usize;
    fn on_beat(t: u64, period: u64, phase: u64) -> bool;
    fn chance(p: f32, dt: u64) -> f32;
    fn chebyshev(a: Cell, b: Cell) -> i32;
}
pub const WIDTH: usize = Map::WIDTH;
pub const HEIGHT: usize = Map::HEIGHT;
pub const THIRSTY: f32 = Map::THIRSTY;
pub const COLONY_PHASE: u64 = Map::COLONY_PHASE;
pub const DIRECTIONS: [Cell; 8] = Map::DIRECTIONS;
pub const BUILDER_ROADS: u32 = Map::BUILDER_ROADS;
pub const ROAD_NONE: u8 = Map::ROAD_NONE;
pub const ROAD_TRACK: u8 = Map::ROAD_TRACK;
pub const ROAD_RAIL: u8 = Map::ROAD_RAIL;
pub const ROAD_BRIDGE: u8 = Map::ROAD_BRIDGE;
pub const ROAD_CANAL: u8 = Map::ROAD_CANAL;
pub trait Ground {
    fn get(&self, x: i32, y: i32) -> Tile;
    fn is_wet(&self, tile: Tile, x: i32, y: i32) -> bool;
    fn road_at(&self, x: i32, y: i32) -> u8;
    fn road(&self) -> &[u8];
    fn road_mut(&mut self) -> &mut [u8];
    fn path_trail(&self) -> &[f32];
    fn pressure(&self) -> &[f32];
    fn elevation(&self) -> &[f32];
    fn trail_dirty(&self) -> impl Iterator<Item = &u32>;
    fn trail_at(&self, x: i32, y: i32) -> f32;
    fn leave_trail(&mut self, x: i32, y: i32, n: f32);
    fn hazard_at(&self, x: i32, y: i32) -> f32;
    fn land_components(&self) -> (Vec<u32>, Vec<usize>);
}
pub trait Site {
    type Label;
    fn label(&self) -> Self::Label;
    fn kind(&self) -> BuildingKind;
    fn owner(&self) -> Option<&'static str>;
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn id(&self) -> u32;
    fn footprint(&self) -> (u8, u8);
    fn size(&self) -> (u8, u8);
    fn is_operational(&self) -> bool;
    fn is_ruined(&self) -> bool;
    fn decorative(&self) -> bool;
    fn stock(&self) -> u32;
    fn store(&mut self, n: u32);
    fn hull_work(&self) -> Option<u64>;
    fn work(&mut self, n: Option<u64>);
    fn town(&self) -> Option<u32>;
    fn built_at_tick(&self) -> u64;
    fn damage_fraction(&self) -> f32;
    fn home(&self) -> bool;
    fn needs_shore(&self) -> bool;
}
pub trait Settlement {
    fn center(&self) -> [i32; 2];
    fn id(&self) -> u32;
    fn lineage(&self) -> Sym;
    fn distance(&self, x: i32, y: i32) -> i32;
    fn reserved_tiles(&self) -> Vec<Cell>;
}
pub trait Vitals {
    fn x(&self) -> f32;
    fn set_x(&mut self, v: f32);
    fn y(&self) -> f32;
    fn set_y(&mut self, v: f32);
    fn home_x(&self) -> f32;
    fn set_home_x(&mut self, v: f32);
    fn home_y(&self) -> f32;
    fn set_home_y(&mut self, v: f32);
    fn energy(&self) -> f32;
    fn set_energy(&mut self, v: f32);
    fn hydration(&self) -> f32;
    fn health(&self) -> f32;
    fn fear_level(&self) -> f32;
    fn set_fear_level(&mut self, v: f32);
    fn water_ticks(&self) -> u32;
    fn set_water_ticks(&mut self, v: u32);
}
pub trait Supplies {
    fn inv_wood(&self) -> u8;
    fn set_inv_wood(&mut self, v: u8);
    fn inv_water(&self) -> u8;
    fn inv_stone(&self) -> u8;
    fn set_inv_stone(&mut self, v: u8);
    fn provisions(&self) -> u8;
    fn inv_food(&self) -> u8;
    fn set_inv_food(&mut self, v: u8);
}
pub trait Directions {
    fn travel(&self) -> &Travel;
    fn travel_mut(&mut self) -> &mut Travel;
    fn journey(&self) -> Option<Journey<'_>>;
    fn intent(&self) -> Option<Cell>;
    fn wander_target(&self) -> Option<Cell>;
    fn wander(&mut self, at: Option<Cell>);
    fn begin_journey(&mut self, at: Cell, description: &str, tick: u64);
    fn end_journey(&mut self);
    fn blocked(&self, at: Cell) -> bool;
    fn reset_route(&mut self);
    fn food_memory(&self) -> &Memory;
    fn food_mut(&mut self) -> &mut Memory;
    fn water_memory(&self) -> &Memory;
    fn water_mut(&mut self) -> &mut Memory;
    fn danger_memory(&self) -> &Memory;
    fn memories(&mut self) -> (&mut Memory, &mut Memory, &mut Memory);
    fn escaping(&self) -> bool;
}
pub trait Traveller: Vitals + Supplies + Directions {
    fn alive(&self) -> bool;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn age(&self) -> u32;
    fn max_age(&self) -> u32;
    fn child(&self) -> bool;
    fn partner(&self) -> Option<&str>;
    fn parent(&self) -> &str;
    fn father(&self) -> Option<&str>;
    fn attitude_toward(&self, l: &str) -> f32;
    fn knows(&self, key: &str) -> bool;
    fn discover(&mut self, key: &str);
    fn think(&mut self, text: &str, tick: u64);
    fn log_event(&mut self, text: String);
}
pub trait Occupied {
    fn contains(&self, x: i32, y: i32) -> bool;
}
pub trait Infrastructure {
    type Building: Site;
    type Space: Occupied;
    type Town: Settlement;
    fn buildings(&self) -> &[Self::Building];
    fn site_mut(&mut self, i: usize) -> &mut Self::Building;
    fn changed(&mut self);
    fn next_site(&mut self) -> u32;
    fn build(&mut self, id: u32, kind: BuildingKind, at: Cell, owner: String, tick: u64, condition: f32);
    fn occupied(&self) -> Self::Space;
    fn fits(&self, x: i32, y: i32, kind: BuildingKind, space: &Self::Space) -> bool;
    fn water_for(&self, kind: BuildingKind, x: i32, y: i32) -> bool;
    fn covered(&self) -> FxHashSet<Cell>;
    fn towns(&self) -> &[Self::Town];
    fn reserved(&self, x: i32, y: i32) -> bool;
    fn capital(&self, l: &str) -> Option<u32>;
    fn tiers(&self) -> std::collections::BTreeMap<String, u8>;
    fn planted(&self, key: u32) -> bool;
    fn fields(&self) -> impl Iterator<Item = Field<'_>>;
    fn agreements(&self) -> impl Iterator<Item = Agreement>;
    fn routes(&self) -> impl Iterator<Item = Route<'_>>;
    fn deposit(&mut self, l: &str, n: u32) -> u32;
}
pub trait Traffic {
    type Land: Ground;
    fn network(&self) -> &Transport;
    fn network_mut(&mut self) -> &mut Transport;
    fn now(&self) -> u64;
    fn stride(&self) -> u64;
    fn night(&self) -> bool;
    fn storm(&self) -> bool;
    fn roll(&mut self) -> f32;
    fn land(&self) -> &Self::Land;
    fn land_mut(&mut self) -> &mut Self::Land;
    fn roads_and_ground(&mut self) -> (&mut Transport, &mut Self::Land);
    fn age(&self, l: &str) -> Era;
    fn recorded_age(&self, l: &str) -> Option<Era>;
    fn builder(&self, l: &str) -> bool;
    fn name(&self, l: &str) -> Option<String>;
    fn event(&mut self, tick: u64, kind: &str, name: &str, detail: &str);
    fn headline(&mut self, h: (u64, String));
    fn boats_made(&mut self);
    fn passengers(&mut self);
    fn boat_crossings(&mut self);
    fn boats_wrecked(&mut self);
}
pub trait Passengers {
    type Person: Traveller;
    fn people(&self) -> &[Self::Person];
    fn people_mut(&mut self) -> &mut [Self::Person];
    fn riders(&mut self) -> (&mut Transport, &mut [Self::Person]);
    fn water_here(&self, i: usize) -> bool;
    fn sees_food(&self, i: usize, r: i32) -> bool;
    fn toward(&self, i: usize, to: Cell) -> usize;
    fn threats(&self) -> impl Iterator<Item = Cell>;
}
pub trait World: Freight + Infrastructure + Traffic + Passengers + Sized {
    type Ages: Technology;
    fn transit(&mut self) -> Transit<'_, Self>;
    fn travellers(&mut self) -> (&Self::Land, &mut [Self::Person]);
}

pub struct Load {
    pub lineage: String,
    pub at: [i32; 2],
    pub grain: u32,
    pub since: u64,
}
pub trait Grain {
    fn lineage(&self) -> &str;
    fn at(&self) -> [i32; 2];
    fn grain(&self) -> u32;
    fn since(&self) -> u64;
    fn remove(&mut self, amount: u32);
    fn snapshot(&self) -> Load {
        Load {
            lineage: self.lineage().to_owned(),
            at: self.at(),
            grain: self.grain(),
            since: self.since(),
        }
    }
}
pub trait Freight: Infrastructure {
    type Batch: Grain;
    fn loads(&self) -> &[Self::Batch];
    fn loading(&mut self) -> (&mut Transport, &mut [Self::Batch]);
    fn unloading(&mut self) -> (&mut Transport, &mut [Self::Building]);
    fn enqueue(&mut self, load: Load);
    fn keep_loads(&mut self, keep: impl FnMut(&Self::Batch) -> bool);
}

pub trait Technology {
    fn age(&self, lineage: &str) -> Era;
}
pub struct Transit<'a, W: World> {
    pub network: &'a mut Transport,
    pub people: &'a mut [W::Person],
    pub ground: &'a W::Land,
    pub ages: &'a W::Ages,
}
