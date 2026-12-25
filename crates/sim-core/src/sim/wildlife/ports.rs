use super::{animal::Animal, Wildlife};
use crate::intern::Sym;
use crate::world::tiles::Tile;

pub(crate) struct Turn<'a, W> {
    pub wildlife: &'a mut Wildlife,
    pub world: &'a mut W,
    pub tick_count: u64,
}
pub(crate) struct Map;
pub(crate) trait Dimensions {
    const WIDTH: usize;
    const HEIGHT: usize;
    fn in_bounds(x: i32, y: i32) -> bool;
}
pub(crate) const WIDTH: usize = Map::WIDTH;
pub(crate) const HEIGHT: usize = Map::HEIGHT;
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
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
pub trait Ground {
    fn get(&self, x: i32, y: i32) -> Tile;
}
pub(crate) trait Range: Ground {
    fn biome_at(&self, x: i32, y: i32) -> Biome;
    fn fertility_at(&self, x: i32, y: i32) -> f32;
    fn base_fertility(&self, x: i32, y: i32) -> f32;
    fn temperature(&self, x: i32, y: i32) -> f32;
    fn row(&self, left: i32, right: i32, y: i32) -> &[i8];
    fn set(&mut self, x: i32, y: i32, tile: Tile);
    fn restore_fertility(&mut self, x: i32, y: i32, amount: f32);
    fn reduce_fertility(&mut self, x: i32, y: i32, amount: f32);
}
pub(crate) trait Habitat {
    type Land: Range;
    type Random: rand::Rng;
    fn land(&self) -> &Self::Land;
    fn land_mut(&mut self) -> &mut Self::Land;
    fn movement(&mut self) -> (&Self::Land, &mut Self::Random);
    fn rng(&mut self) -> &mut Self::Random;
    fn season(&self) -> &'static str;
    fn is_night(&self) -> bool;
    fn stride(&self) -> u64;
    fn planted(&self, x: i32, y: i32) -> bool;
    fn plots(&self) -> impl Iterator<Item = (i32, i32)>;
    fn regrowth(&self) -> f32;
    fn register_fire(&mut self, x: i32, y: i32, intensity: f32);
    fn dragonfire(&mut self, x: i32, y: i32, radius: f32, core: f32, edge: f32);
}
pub(crate) trait Nearby {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize>;
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>);
    fn candidates(&self, x: f32, y: f32, radius: i32, out: &mut Vec<usize>);
}
pub(crate) trait People {
    type Index: Nearby;
    type Person: Hunter;
    fn people(&self) -> &[Self::Person];
    fn person_mut(&mut self, i: usize) -> &mut Self::Person;
    fn human_index(&self, size: i32) -> Self::Index;
    fn animal_index(&self, animals: &[Animal], size: i32) -> Self::Index;
    fn positions(
        &self,
        index: &Self::Index,
        x: f32,
        y: f32,
        radius: i32,
        candidates: &mut Vec<usize>,
        out: &mut Vec<(f32, f32)>,
    );
    fn warded(&self, x: f32, y: f32) -> bool;
    fn tribe_name(&self, tribe: &str) -> String;
    fn event(&mut self, kind: &str, name: &str, detail: &str);
}
pub(crate) trait Hunt {
    fn use_weapon(&mut self, i: usize);
    fn practise(&mut self, i: usize, watchers: &[usize]) -> u8;
    fn attempt(&mut self, armed: bool, caught: bool);
    fn discount_catch(&mut self);
}
pub(crate) trait Hunter: Wellbeing + Experience + Equipment {
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn home_x(&self) -> f32;
    fn home_y(&self) -> f32;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn age(&self) -> u32;
    fn alive(&self) -> bool;
    fn aggression(&self) -> f32;
    fn defence_edge(&self) -> f32;
    fn hunting_edge(&self) -> f32;
    fn unarmed_edge(&self) -> f32;
    fn name(&self) -> &str;
    fn hunting_chance(&self, p: f32) -> f32;
}
pub(crate) trait Wellbeing {
    fn health(&self) -> f32;
    fn set_health(&mut self, value: f32);
    fn energy(&self) -> f32;
    fn set_energy(&mut self, value: f32);
    fn loneliness(&self) -> f32;
    fn set_loneliness(&mut self, value: f32);
    fn comfort(&self) -> f32;
    fn set_comfort(&mut self, value: f32);
    fn boredom(&self) -> f32;
    fn set_boredom(&mut self, value: f32);
    fn fear_level(&self) -> f32;
    fn set_fear_level(&mut self, value: f32);
    fn joy_ticks(&self) -> u32;
    fn set_joy_ticks(&mut self, value: u32);
    fn mark_bite(&mut self, tick: u64);
}
pub(crate) trait Experience {
    fn memory_strength(&self) -> f32;
    fn log_event(&mut self, text: String);
    fn think(&mut self, text: &str, tick: u64);
    fn knows(&self, name: &str) -> bool;
    fn learn(&mut self, name: &str);
    fn discover(&mut self, name: &str);
    fn remember_food(&mut self, x: i32, y: i32, strength: f32, memory: f32);
    fn has_milestone(&self, name: &str) -> bool;
    fn milestone(&mut self, name: &str);
    fn episode(&mut self, text: String, tick: u64, salience: f32, emotion: i8);
}
pub(crate) trait Equipment {
    fn inv_food(&self) -> u8;
    fn set_inv_food(&mut self, value: u8);
    fn has_coat(&self) -> bool;
    fn has_tool(&self, name: &str) -> bool;
    fn can_carry_food(&self) -> bool;
    fn armed(&self) -> bool;
    fn stock(&self, name: &str) -> u8;
    fn store(&mut self, name: &str, n: u8);
}
