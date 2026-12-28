use super::{Nature, Watercraft};
use crate::intern::Sym;
use crate::world::tiles::Tile;
use rand::Rng;
pub struct Map;
pub trait Dimensions {
    const WIDTH: usize;
    const HEIGHT: usize;
    const ROAD_NONE: u8;
    const ROAD_TRACK: u8;
    const STEPS: [(i32, i32); 8];
    const SNOW_LINE: f32;
    fn is_edge_border(x: i32, y: i32) -> bool;
    fn neighbors(x: i32, y: i32) -> impl Iterator<Item = (i32, i32)>;
    fn in_bounds(x: i32, y: i32) -> bool;
    fn idx(x: i32, y: i32) -> usize;
    fn chance(p: f32, dt: u64) -> f32;
}
pub(crate) const WIDTH: usize = Map::WIDTH;
pub(crate) const HEIGHT: usize = Map::HEIGHT;
pub(crate) const ROAD_NONE: u8 = Map::ROAD_NONE;
pub(crate) const ROAD_TRACK: u8 = Map::ROAD_TRACK;
#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Biome {
    Grassland,
    Forest,
    Desert,
    Wetland,
    Tundra,
    Volcanic,
    Jungle,
    Savanna,
    Taiga,
    Badlands,
}
pub trait ClimateZone {
    fn from_u8(v: u8) -> Self;
    fn base_fertility(self) -> f32;
    fn wooded(self) -> bool;
}
pub trait Ground {
    fn get(&self, x: i32, y: i32) -> Tile;
    fn set(&mut self, x: i32, y: i32, tile: Tile);
    fn biome_at(&self, x: i32, y: i32) -> Biome;
    fn road_at(&self, x: i32, y: i32) -> u8;
    fn depth_at(&self, x: i32, y: i32) -> f32;
    fn water_beside(&self, x: i32, y: i32) -> Option<(i32, i32)>;
    fn fire_intensity_mut(&mut self, x: i32, y: i32) -> &mut f32;
    fn add_hazard(&mut self, x: i32, y: i32, amount: f32);
    fn reduce_fertility(&mut self, x: i32, y: i32, amount: f32);
    fn enrich_soil(&mut self, x: i32, y: i32, amount: f32);

    fn tick_forest_spread(&mut self, rng: &mut impl Rng);
    fn tick_forest_dieback(&mut self, drought: bool, rng: &mut impl Rng);
    fn tick_earthquake(&mut self, rng: &mut impl Rng);
    fn tiles_mut(&mut self) -> &mut [i8];
    fn tiles(&self) -> &[i8];
    fn temperature(&self) -> &[f32];
    fn biome(&self) -> &[u8];
    fn biome_mut(&mut self) -> &mut [u8];
    fn depth(&self) -> &[f32];
    fn depth_mut(&mut self) -> &mut [f32];
    fn elevation(&self) -> &[f32];
    fn elevation_mut(&mut self) -> &mut [f32];
    fn fertility(&self) -> &[f32];
    fn fertility_mut(&mut self) -> &mut [f32];
    fn hazard(&self) -> &[f32];
    fn pressure(&self) -> &[f32];
    fn road(&self) -> &[u8];
    fn road_mut(&mut self) -> &mut [u8];
}
pub trait Records {
    fn drought(&mut self);
    fn outbreak(&mut self);
    fn sickened(&mut self, n: u64);
}
pub trait Fires {
    fn register_fire(&mut self, x: i32, y: i32);
}
pub trait Crop {
    fn adjust_ready_tick(&mut self, tick: u64, delta: i64);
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
    Information,
    Atomic,
    Space,
    Digital,
    Quantum,
    Solar,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuildingKind {
    PowerPlant,
    Refinery,
    Factory,
    Mine,
    Bridge,
    Wall,
    Gate,
    Aqueduct,
    /// A water tower or a reservoir.
    Waterworks,
    Other,
}
pub trait Site {
    fn kind(&self) -> BuildingKind;
    fn owner(&self) -> Option<Sym>;
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn footprint(&self) -> (u8, u8);
    fn size(&self) -> (u8, u8);
    fn operational(&self) -> bool;
    fn ruined(&self) -> bool;
    fn decorative(&self) -> bool;
}
pub trait Beast {
    fn alive(&self) -> bool;
    fn kill(&mut self);
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn away(&self) -> bool;
    fn sleeping(&self) -> bool;
    fn is_kept(&self) -> bool;
    fn is_tame(&self) -> bool;
    fn aquatic(&self) -> bool;
    fn monster(&self) -> bool;
    fn fits_ground(&self, tile: Tile) -> bool;
    fn step(&mut self, dx: f32, dy: f32);
}
pub trait Vicinity {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize>;
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>);
}
pub trait Provisions {
    fn food(&self) -> u8;
    fn set_food(&mut self, n: u8);
    fn reserve(&self) -> u8;
    fn store(&mut self, n: u8);
    fn friend(&self, id: Sym) -> bool;
    fn kin(&self, other: &Self) -> bool;
    fn can_teach(&self) -> bool;
    fn trust(&mut self, id: String) -> &mut f32;
    fn knows(&self, name: &str) -> bool;
}
pub trait Exposure {
    fn health(&self) -> f32;
    fn set_health(&mut self, x: f32);
    fn energy(&self) -> f32;
    fn set_energy(&mut self, x: f32);
    fn fear_level(&self) -> f32;
    fn set_fear_level(&mut self, x: f32);
    fn disaster(&mut self, tick: u64);
    fn sick(&mut self, tick: u64);
    fn infection(&self) -> f32;
    fn set_infection(&mut self, v: f32);
    fn worsen_to(&mut self, v: f32);
    fn catch(&mut self, name: &str, tick: u64) -> bool;
    fn water_memory(&mut self, place: (i32, i32)) -> Option<&mut f32>;
}
pub trait Adaptation {
    fn fear(&self) -> f32;
    fn set_fear(&mut self, v: f32);
    fn resilience(&self) -> f32;
    fn set_resilience(&mut self, v: f32);
    fn social_tendency(&self) -> f32;
    fn set_social_tendency(&mut self, v: f32);
    fn aggression(&self) -> f32;
    fn set_aggression(&mut self, v: f32);
    fn memory_strength(&self) -> f32;
    fn set_memory_strength(&mut self, v: f32);
    fn curiosity(&self) -> f32;
    fn set_curiosity(&mut self, v: f32);
}
pub trait Resident: Provisions + Exposure + Adaptation + Sized {
    type Index: Vicinity;
    fn alive(&self) -> bool;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn name(&self) -> &str;
    fn adult(&self) -> bool;
    fn stone(&self) -> u8;
    fn set_stone(&mut self, v: u8);
    fn water(&self) -> &Watercraft;
    fn water_mut(&mut self) -> &mut Watercraft;
    fn blocked(&self, at: (i32, i32)) -> bool;
    fn cancel_trip(&mut self);
    fn wander(&mut self, to: Option<(i32, i32)>);
    fn think(&mut self, text: &str, tick: u64);
    fn log_event(&mut self, text: String);
    fn discover(&mut self, key: &str);
    fn nearby(people: &[Self], size: i32) -> Self::Index;
}
pub(crate) trait Landscape {
    type Land: Ground;
    type Random: Rng;
    fn state(&self) -> &Nature;
    fn state_mut(&mut self) -> &mut Nature;
    fn land(&self) -> &Self::Land;
    fn land_mut(&mut self) -> &mut Self::Land;
    fn smoky_ground(&mut self) -> (&Nature, &mut Self::Land);
    fn weathering(&mut self) -> (&mut Self::Land, &mut Self::Random);
    fn rng(&mut self) -> &mut Self::Random;
    fn seed(&self) -> u64;
    fn now(&self) -> u64;
    fn season(&self) -> &'static str;
    fn warming(&self) -> u16;
    fn planted(&self, key: u32) -> bool;
    fn plantings(&self) -> impl Iterator<Item = u32>;
    fn cleared(&self) -> impl Iterator<Item = [i32; 2]>;
    fn farms(&self) -> impl Iterator<Item = (i32, i32)>;
    fn drown(&mut self, wet: &crate::hashing::FxHashSet<(i32, i32)>) -> usize;
    fn changed_plantings(&mut self);
    fn wither(&mut self, x: i32, y: i32, r: i32) -> usize;
    fn refresh_water(&mut self, visible: impl Fn(f32) -> bool);
}
pub(crate) trait Winter {
    const REMEMBERED: f32;
    fn strength(&self) -> f32;
}
pub(crate) trait Communities {
    type Person: Resident;
    type Animal: Beast;
    type Building: Site;
    const DIRECTIONS: usize;
    fn people(&self) -> &[Self::Person];
    fn people_mut(&mut self) -> &mut [Self::Person];
    fn beasts(&self) -> &[Self::Animal];
    fn beasts_mut(&mut self) -> &mut [Self::Animal];
    fn buildings(&self) -> &[Self::Building];
    fn strike(&mut self, x: i32, y: i32, force: f32) -> u32;
    fn age(&self, l: &str) -> Era;
    fn protected(&self, l: &str) -> bool;
    fn name(&self, l: &str) -> Option<String>;
    fn escape_step(&self, i: usize, to: (i32, i32)) -> usize;
    fn case(&mut self);
    fn headline(&mut self, h: (u64, String));
    fn event(&mut self, tick: u64, kind: &str, name: &str, detail: &str);
}
pub(crate) trait World: Landscape + Communities + Sized {
    type Memory: Winter;
    fn winter_stores(&mut self) -> WinterStores<'_, Self>;
}
pub(crate) type WinterStores<'a, W> = (
    &'a mut [<W as Communities>::Person],
    &'a crate::hashing::FxHashMap<String, <W as World>::Memory>,
    &'a mut <W as Landscape>::Random,
);
