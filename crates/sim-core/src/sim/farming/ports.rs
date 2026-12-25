use super::{agriculture::CropKind, village_fields::Tribe, Farming};
use crate::intern::Sym;
use crate::world::tiles::Tile;
use serde::{Deserialize, Serialize};
pub(crate) struct Map;
pub(crate) trait Dimensions {
    const WIDTH: usize;
    const HEIGHT: usize;
    const ROAD_NONE: u8;
    const ROAD_CANAL: u8;
    fn in_bounds(x: i32, y: i32) -> bool;
    fn idx(x: i32, y: i32) -> usize;
}
pub(crate) const WIDTH: usize = Map::WIDTH;
pub(crate) const HEIGHT: usize = Map::HEIGHT;
pub(crate) const ROAD_NONE: u8 = Map::ROAD_NONE;
pub(crate) const ROAD_CANAL: u8 = Map::ROAD_CANAL;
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
    Other,
}
#[derive(Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum TownRole {
    #[default]
    Mixed,
    Farming,
    Harbour,
    Mining,
    Timber,
    Trade,
    Capital,
}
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum BuildingKind {
    Granary,
    Warehouse,
    Bakery,
    Hut,
    House,
    Longhouse,
    Pen,
    Fence,
    Gate,
    Wall,
    Other,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum AnimalKind {
    Cow,
    Sheep,
    Goat,
    Chicken,
    Deer,
    Rabbit,
    Boar,
    Other,
}
pub(crate) trait Soil {
    fn get(&self, x: i32, y: i32) -> Tile;
    fn set(&mut self, x: i32, y: i32, tile: Tile);
    fn biome_at(&self, x: i32, y: i32) -> Biome;
    fn change_biome(&mut self, i: usize, b: u8);
    fn fertility_at(&self, x: i32, y: i32) -> f32;
    fn fertility(&self, i: usize) -> f32;
    fn set_fertility(&mut self, i: usize, value: f32);
    fn restore_fertility(&mut self, x: i32, y: i32, value: f32);
    fn road_at(&self, x: i32, y: i32) -> u8;
    fn channel(&mut self, x: i32, y: i32);
    fn path(
        &self,
        from: [i32; 2],
        to: [i32; 2],
        blocked: &impl Fn(i32, i32) -> bool,
    ) -> Option<Vec<[i32; 2]>>;
}
pub(crate) trait Farmer {
    fn alive(&self) -> bool;
    fn lineage_id(&self) -> Sym;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn energy(&self) -> f32;
    fn hope(&self) -> f32;
    fn comfort(&self) -> f32;
    fn cheer(&mut self, hope: f32, comfort: f32);
    fn name(&self) -> &str;
    fn specialty(&self) -> Option<&str>;
    fn inv_food(&self) -> u8;
    fn carry(&mut self, food: u8);
    fn stock(&self, name: &str) -> u8;
    fn knows(&self, name: &str) -> bool;
    fn learn(&mut self, name: &str);
    fn think(&mut self, text: &str, tick: u64);
    fn survey(&mut self, key: String) -> bool;
    fn read(&mut self, amount: f32, cap: f32);
    fn learned(&mut self, now: u64, text: String);
}
pub(crate) trait Site {
    fn kind(&self) -> BuildingKind;
    fn owner(&self) -> Option<Sym>;
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn footprint(&self) -> (u8, u8);
    fn operational(&self) -> bool;
    fn ruined(&self) -> bool;
    fn stock(&self) -> u32;
    fn store(&mut self, n: u32);
    fn spoiled(&self) -> Option<u64>;
    fn mark_spoiled(&mut self, at: Option<u64>);
}
pub(crate) trait Village {
    fn center(&self) -> [i32; 2];
    fn id(&self) -> u32;
    fn role(&self) -> TownRole;
    fn lineage(&self) -> Sym;
    fn planned(&self) -> bool;
    fn founded_tick(&self) -> u64;
}
pub(crate) trait Stock {
    fn alive(&self) -> bool;
    fn id(&self) -> usize;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn kind(&self) -> AnimalKind;
    fn bonded(&self) -> bool;
    fn keeper(&self) -> Option<&str>;
    fn pen(&self) -> Option<(i32, i32)>;
    fn release(&mut self);
    fn keep(&mut self, lineage: String, pen: (i32, i32));
    fn away(&self) -> bool;
    fn sleeping(&self) -> bool;
    fn is_kept(&self) -> bool;
    fn is_young(&self, now: u64) -> bool;
    fn last_reproduced(&self) -> u64;
    fn bred(&mut self, now: u64);
    fn energy(&self) -> f32;
    fn fed(&self) -> bool;
    fn take_milk_record(&mut self) -> bool;
}
pub(crate) trait Occupied {
    fn contains(&self, x: i32, y: i32) -> bool;
}
pub(crate) trait Season {
    type Ground: Soil;
    fn tick(&self) -> u64;
    fn season(&self) -> &'static str;
    fn drought(&self) -> bool;
    fn hard_winter(&self) -> bool;
    fn wet(&self) -> bool;
    fn emissions(&self) -> f32;
    fn roll(&mut self) -> f32;
    fn soil(&self) -> &Self::Ground;
    fn soil_mut(&mut self) -> &mut Self::Ground;
}
pub(crate) trait Villages {
    type Person: Farmer;
    type Town: Village;
    type Building: Site;
    type Animal: Stock;
    fn people(&self) -> &[Self::Person];
    fn people_mut(&mut self) -> &mut [Self::Person];
    fn towns(&self) -> &[Self::Town];
    fn residents(&self) -> crate::hashing::FxHashMap<u32, usize>;
    fn buildings(&self) -> &[Self::Building];
    fn buildings_mut(&mut self) -> &mut [Self::Building];
    fn retain_buildings(&mut self, keep: impl FnMut() -> bool);
    fn animals(&self) -> &[Self::Animal];
    fn animals_mut(&mut self) -> &mut [Self::Animal];
    fn pens_and_stock(&mut self) -> (&mut [Self::Building], &[Self::Animal]);
    fn newborn(&mut self, parent: usize, lineage: String, pen: (i32, i32), now: u64);
    fn tribe_name(&self, lineage: &str) -> String;
    fn lineage_name(&self, lineage: &str) -> Option<String>;
    fn choosing(&self, lineage: &str) -> Option<(usize, usize)>;
    fn age(&self, lineage: &str) -> Era;
    fn event(&mut self, kind: &str, name: &str, detail: &str);
}
pub(crate) trait Stores {
    type Space: Occupied;
    #[cfg(test)]
    fn stock_of(&self, l: &str) -> u32;
    fn occupied(&self) -> Self::Space;
    fn bake(&mut self, t: &Tribe);
    fn ration(&mut self, t: &Tribe);
    fn build_stores(&mut self, t: &Tribe);
    fn place_pen(&mut self, t: &Tribe);
    fn has_barn(&self, l: &str) -> bool;
    fn yield_factor(&self, l: &str) -> f32;
    fn haul(&mut self, l: &str, at: (i32, i32), n: u32) -> bool;
    fn deposit(&mut self, l: &str, n: u32) -> u32;
}
pub(crate) trait Plots {
    fn fields(&self) -> &Farming;
    fn fields_mut(&mut self) -> &mut Farming;
    fn crop(&self, i: usize, x: i32, y: i32, water: bool) -> CropKind;
    fn plant_crop(&mut self, i: usize, x: i32, y: i32, crop: CropKind, prepared: bool) -> bool;
    fn harvest(&mut self, i: usize, x: i32, y: i32) -> Option<u8>;
}
pub(crate) trait Countryside: Season + Villages + Stores + Plots {}
pub(crate) struct Turn<'a, W> {
    pub farming: &'a mut Farming,
    pub world: &'a mut W,
    pub tick_count: u64,
}
