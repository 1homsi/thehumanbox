use crate::{
    intern::Sym,
    organism::{
        memory::{MemoryEntry, MemoryKind},
        organism::{Carried, Harm, Organism},
        skills::{self, Skill},
    },
    sim::{
        nature::{seasons::food_season, world_events::push_event},
        settlements::building_damage::{strike_buildings, DamageCause},
        simulation::{helpers, Simulation},
        spatial::SpatialIndex,
        wildlife::{animal::Animal, ports::*},
    },
    world::{
        grid::{self, WorldGrid},
        tiles::{Biome as Terrain, Tile},
    },
};
use rand_chacha::ChaCha8Rng;
impl Dimensions for Map {
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
}
impl From<Terrain> for Biome {
    fn from(b: Terrain) -> Self {
        match b {
            Terrain::Grassland => Self::Grassland,
            Terrain::Forest => Self::Forest,
            Terrain::Desert => Self::Desert,
            Terrain::Wetland => Self::Wetland,
            Terrain::Tundra => Self::Tundra,
            Terrain::Volcanic => Self::Volcanic,
            Terrain::Jungle => Self::Jungle,
            Terrain::Savanna => Self::Savanna,
            Terrain::Taiga => Self::Taiga,
            Terrain::Badlands => Self::Badlands,
        }
    }
}
impl Ground for WorldGrid {
    fn get(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
}
impl Range for WorldGrid {
    fn biome_at(&self, x: i32, y: i32) -> Biome {
        self.biome_at(x, y).into()
    }
    fn fertility_at(&self, x: i32, y: i32) -> f32 {
        self.fertility_at(x, y)
    }
    fn base_fertility(&self, x: i32, y: i32) -> f32 {
        self.biome_at(x, y).base_fertility()
    }
    fn temperature(&self, x: i32, y: i32) -> f32 {
        self.temperature[Self::idx(x, y)]
    }
    fn row(&self, left: i32, right: i32, y: i32) -> &[i8] {
        &self.tiles[Self::idx(left, y)..=Self::idx(right, y)]
    }
    fn set(&mut self, x: i32, y: i32, tile: Tile) {
        self.set(x, y, tile);
    }
    fn restore_fertility(&mut self, x: i32, y: i32, amount: f32) {
        self.restore_fertility(x, y, amount);
    }
    fn reduce_fertility(&mut self, x: i32, y: i32, amount: f32) {
        self.reduce_fertility(x, y, amount);
    }
}
impl Habitat for Simulation {
    type Land = WorldGrid;
    type Random = ChaCha8Rng;
    fn land(&self) -> &Self::Land {
        &self.grid
    }
    fn land_mut(&mut self) -> &mut Self::Land {
        &mut self.grid
    }
    fn movement(&mut self) -> (&Self::Land, &mut Self::Random) {
        (&self.grid, &mut self.rng)
    }
    fn rng(&mut self) -> &mut Self::Random {
        &mut self.rng
    }
    fn season(&self) -> &'static str {
        self.season()
    }
    fn is_night(&self) -> bool {
        self.is_night()
    }
    fn stride(&self) -> u64 {
        self.pace.stride
    }
    fn planted(&self, x: i32, y: i32) -> bool {
        self.farming
            .plantings()
            .contains_key(&(WorldGrid::idx(x, y) as u32))
    }
    fn plots(&self) -> impl Iterator<Item = (i32, i32)> {
        self.farming.farms().iter().map(|f| (f.x, f.y))
    }
    fn regrowth(&self) -> f32 {
        food_season(self.season())
    }
    fn register_fire(&mut self, x: i32, y: i32, intensity: f32) {
        *self.grid.fire_intensity_mut(x, y) = intensity;
        self.physics.register_fire(x, y);
    }
    fn dragonfire(&mut self, x: i32, y: i32, radius: f32, core: f32, edge: f32) {
        strike_buildings(self, x, y, radius, core, edge, DamageCause::Dragonfire);
    }
}
impl Nearby for SpatialIndex {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize> {
        self.query(x, y, radius)
    }
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>) {
        self.query_into(x, y, radius, out);
    }
    fn candidates(&self, x: f32, y: f32, radius: i32, out: &mut Vec<usize>) {
        helpers::ordered_human_candidates(self, x, y, radius, out);
    }
}
impl People for Simulation {
    type Index = SpatialIndex;
    type Person = Organism;
    fn people(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn person_mut(&mut self, i: usize) -> &mut Self::Person {
        &mut self.organisms[i]
    }
    fn human_index(&self, size: i32) -> Self::Index {
        SpatialIndex::build(&self.organisms, size)
    }
    fn animal_index(&self, animals: &[Animal], size: i32) -> Self::Index {
        SpatialIndex::build_animals(animals, size)
    }
    fn positions(
        &self,
        index: &Self::Index,
        x: f32,
        y: f32,
        radius: i32,
        candidates: &mut Vec<usize>,
        out: &mut Vec<(f32, f32)>,
    ) {
        helpers::nearby_human_positions(&self.organisms, index, x, y, radius, candidates, out);
    }
    fn warded(&self, x: f32, y: f32) -> bool {
        self.warded(x, y)
    }
    fn tribe_name(&self, tribe: &str) -> String {
        self.tribe_name(tribe)
    }
    fn event(&mut self, kind: &str, name: &str, detail: &str) {
        push_event(&mut self.events, self.tick_count, kind, name, detail);
    }
}
impl Hunt for Simulation {
    fn use_weapon(&mut self, i: usize) {
        if let Some(gear) = self.organisms[i].gear_for(Skill::Hunting) {
            self.use_gear(i, gear);
        }
    }
    fn practise(&mut self, i: usize, watchers: &[usize]) -> u8 {
        self.practise_skill(i, Skill::Hunting, true, watchers)
    }
    fn attempt(&mut self, armed: bool, caught: bool) {
        let count = &mut self.people.gear_tally.passing[usize::from(armed)];
        count.tries += 1;
        count.landed += u64::from(caught);
    }
    fn discount_catch(&mut self) {
        self.people.gear_tally.passing[1].landed -= 1;
    }
}
impl Hunter for Organism {
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn home_x(&self) -> f32 {
        self.home_x
    }
    fn home_y(&self) -> f32 {
        self.home_y
    }
    fn id(&self) -> Sym {
        self.id
    }
    fn lineage_id(&self) -> Sym {
        self.lineage_id
    }
    fn age(&self) -> u32 {
        self.age
    }
    fn alive(&self) -> bool {
        self.alive
    }
    fn aggression(&self) -> f32 {
        self.traits.aggression
    }
    fn defence_edge(&self) -> f32 {
        self.defence_edge()
    }
    fn hunting_edge(&self) -> f32 {
        self.hunting_edge()
    }
    fn unarmed_edge(&self) -> f32 {
        self.unarmed_edge()
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn hunting_chance(&self, p: f32) -> f32 {
        skills::success_chance(p, self.skills.level(Skill::Hunting))
    }
}
impl Wellbeing for Organism {
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, value: f32) {
        self.health = value;
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, value: f32) {
        self.energy = value;
    }
    fn loneliness(&self) -> f32 {
        self.loneliness
    }
    fn set_loneliness(&mut self, value: f32) {
        self.loneliness = value;
    }
    fn comfort(&self) -> f32 {
        self.comfort
    }
    fn set_comfort(&mut self, value: f32) {
        self.comfort = value;
    }
    fn boredom(&self) -> f32 {
        self.boredom
    }
    fn set_boredom(&mut self, value: f32) {
        self.boredom = value;
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn set_fear_level(&mut self, value: f32) {
        self.fear_level = value;
    }
    fn joy_ticks(&self) -> u32 {
        self.joy_ticks
    }
    fn set_joy_ticks(&mut self, value: u32) {
        self.joy_ticks = value;
    }
    fn mark_bite(&mut self, tick: u64) {
        self.mark_harm(Harm::Beast, tick);
    }
}
impl Experience for Organism {
    fn memory_strength(&self) -> f32 {
        self.traits.memory_strength
    }
    fn log_event(&mut self, text: String) {
        self.log_event(text);
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn knows(&self, name: &str) -> bool {
        self.knowledge.discoveries().contains(name)
    }
    fn learn(&mut self, name: &str) {
        self.knowledge.discoveries_mut().insert(name.to_string());
    }
    fn discover(&mut self, name: &str) {
        self.discover(name);
    }
    fn remember_food(&mut self, x: i32, y: i32, strength: f32, memory: f32) {
        Organism::remember(&mut self.food_memory, x, y, strength, memory);
    }
    fn has_milestone(&self, name: &str) -> bool {
        self.attributes.contains(name)
    }
    fn milestone(&mut self, name: &str) {
        self.attributes.insert(name.to_string());
    }
    fn episode(&mut self, text: String, tick: u64, salience: f32, emotion: i8) {
        self.memories.insert(
            MemoryEntry::new(MemoryKind::Episode, text, tick)
                .with_salience(salience)
                .with_emotion(emotion),
        );
    }
}
impl Equipment for Organism {
    fn inv_food(&self) -> u8 {
        self.inv_food
    }
    fn set_inv_food(&mut self, value: u8) {
        self.inv_food = value;
    }
    fn has_coat(&self) -> bool {
        self.has_tool(crate::sim::actions::crafting::clothing::COAT)
    }
    fn has_tool(&self, name: &str) -> bool {
        self.has_tool(name)
    }
    fn can_carry_food(&self) -> bool {
        self.room_for(Carried::Food) > 0
    }
    fn armed(&self) -> bool {
        self.gear_for(Skill::Hunting).is_some()
    }
    fn stock(&self, name: &str) -> u8 {
        self.tools.get(name).copied().unwrap_or(0)
    }
    fn store(&mut self, name: &str, n: u8) {
        self.tools.insert(name.to_string(), n);
    }
}
impl Simulation {
    fn with_wildlife<R>(&mut self, run: impl FnOnce(&mut Turn<'_, Self>) -> R) -> R {
        let mut wildlife = self.wildlife.take_for_turn();
        let tick_count = self.tick_count;
        let result = run(&mut Turn {
            wildlife: &mut wildlife,
            world: self,
            tick_count,
        });
        self.wildlife = wildlife;
        result
    }
    pub(crate) fn game_wariness(&self, x: f32, y: f32) -> f32 {
        self.wildlife.game_wariness(x, y)
    }
    pub(crate) fn fish_school_near(&self, x: f32, y: f32) -> usize {
        self.wildlife.fish_school_near(x, y)
    }
    pub(crate) fn take_nearest_fish(&mut self, x: f32, y: f32) {
        self.wildlife.take_nearest_fish(x, y);
    }
    pub(crate) fn tick_animals(&mut self, ids: &crate::hashing::FxHashMap<Sym, usize>) {
        self.with_wildlife(|turn| turn.tick_animals(ids));
    }
    pub(crate) fn tick_game_wariness(&mut self) {
        self.with_wildlife(|turn| turn.tick_game_wariness());
    }
    pub(crate) fn spawn_first_herds(&mut self) {
        self.with_wildlife(|turn| turn.spawn_first_herds());
    }
    #[cfg(test)]
    pub(crate) fn spawn_animal_of_kind(
        &mut self,
        kind: crate::sim::wildlife::animal::AnimalKind,
        count: usize,
    ) {
        self.with_wildlife(|turn| turn.spawn_animal_of_kind(kind, count));
    }
    pub(crate) fn check_animal_catches(&mut self) {
        self.with_wildlife(|turn| turn.check_animal_catches());
    }
    pub(crate) fn ignite(&mut self, x: i32, y: i32) {
        self.with_wildlife(|turn| turn.ignite(x, y));
    }
    pub(crate) fn spook_game(&mut self, x: f32, y: f32, hunter: usize) {
        self.with_wildlife(|turn| turn.spook_game(x, y, hunter));
    }
    #[cfg(test)]
    pub(crate) fn tick_herds(&mut self) {
        self.with_wildlife(|turn| turn.tick_herds());
    }
    #[cfg(test)]
    pub(crate) fn tick_scavengers(&mut self) {
        self.with_wildlife(|turn| turn.tick_scavengers());
    }
    #[cfg(test)]
    pub(crate) fn tick_animal_census(&mut self) {
        self.with_wildlife(|turn| turn.tick_animal_census());
    }
    #[cfg(test)]
    pub(crate) fn tick_pasture(&mut self) {
        self.with_wildlife(|turn| turn.tick_pasture());
    }
    #[cfg(test)]
    pub(crate) fn tick_bird_flocks(&mut self) {
        self.with_wildlife(|turn| turn.tick_bird_flocks());
    }
    #[cfg(test)]
    pub(crate) fn tick_fish_schools(&mut self) {
        self.with_wildlife(|turn| turn.tick_fish_schools());
    }
    #[cfg(test)]
    pub(crate) fn tick_wild_births(&mut self) {
        self.with_wildlife(|turn| turn.tick_wild_births());
    }
    #[cfg(test)]
    pub(crate) fn tick_wild_ranges(&mut self) {
        self.with_wildlife(|turn| turn.tick_wild_ranges());
    }
    #[cfg(test)]
    pub(crate) fn tick_newcomers(&mut self) {
        self.with_wildlife(|turn| turn.tick_newcomers());
    }
}
