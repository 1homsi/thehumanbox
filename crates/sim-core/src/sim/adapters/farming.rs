use crate::{
    intern::Sym,
    organism::{
        animal::{self, Animal, AnimalKind as Species},
        organism::Organism,
    },
    sim::{
        actions::agriculture::farm_ops,
        farming::{agriculture::CropKind, plantings::PlantKind, ports::*, village_fields::Tribe, Farming},
        nature::world_events::push_event,
        settlements::{self, village_stores},
        settlements::{
            buildings::{Building, BuildingKind as Structure},
            town::{self, Town},
            town_roles::TownRole as Role,
        },
        simulation::Simulation,
        transport::{carts, village_roads::plan_road_avoiding},
        tribes::eras::Era as Age,
    },
    world::{
        grid::{self, WorldGrid},
        tiles::{Biome as Terrain, Tile},
    },
};
use rand::RngExt;
impl Dimensions for Map {
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    const ROAD_NONE: u8 = grid::ROAD_NONE;
    const ROAD_CANAL: u8 = grid::ROAD_CANAL;
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
    fn idx(x: i32, y: i32) -> usize {
        WorldGrid::idx(x, y)
    }
}
impl From<Age> for Era {
    fn from(v: Age) -> Self {
        match v {
            Age::PreStone => Self::PreStone,
            Age::Stone => Self::Stone,
            Age::Bronze => Self::Bronze,
            Age::Iron => Self::Iron,
            Age::Classical => Self::Classical,
            Age::Medieval => Self::Medieval,
            Age::Renaissance => Self::Renaissance,
            Age::Industrial => Self::Industrial,
            Age::Modern => Self::Modern,
            Age::Information => Self::Information,
            _ => Self::Other,
        }
    }
}
impl From<Role> for TownRole {
    fn from(v: Role) -> Self {
        match v {
            Role::Mixed => Self::Mixed,
            Role::Farming => Self::Farming,
            Role::Harbour => Self::Harbour,
            Role::Mining => Self::Mining,
            Role::Timber => Self::Timber,
            Role::Trade => Self::Trade,
            Role::Capital => Self::Capital,
        }
    }
}
impl From<Terrain> for Biome {
    fn from(v: Terrain) -> Self {
        match v {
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
impl From<Structure> for BuildingKind {
    fn from(v: Structure) -> Self {
        match v {
            Structure::Granary => Self::Granary,
            Structure::Warehouse => Self::Warehouse,
            Structure::Bakery => Self::Bakery,
            Structure::Hut => Self::Hut,
            Structure::House => Self::House,
            Structure::Longhouse => Self::Longhouse,
            Structure::Pen => Self::Pen,
            Structure::Fence => Self::Fence,
            Structure::Gate => Self::Gate,
            Structure::Wall => Self::Wall,
            _ => Self::Other,
        }
    }
}
impl From<Species> for AnimalKind {
    fn from(v: Species) -> Self {
        match v {
            Species::Cow => Self::Cow,
            Species::Sheep => Self::Sheep,
            Species::Goat => Self::Goat,
            Species::Chicken => Self::Chicken,
            Species::Deer => Self::Deer,
            Species::Rabbit => Self::Rabbit,
            Species::Boar => Self::Boar,
            _ => Self::Other,
        }
    }
}
impl Soil for WorldGrid {
    fn get(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
    fn set(&mut self, x: i32, y: i32, tile: Tile) {
        self.set(x, y, tile);
    }
    fn biome_at(&self, x: i32, y: i32) -> Biome {
        self.biome_at(x, y).into()
    }
    fn change_biome(&mut self, i: usize, b: u8) {
        self.biome[i] = b;
    }
    fn fertility_at(&self, x: i32, y: i32) -> f32 {
        self.fertility_at(x, y)
    }
    fn fertility(&self, i: usize) -> f32 {
        self.fertility[i]
    }
    fn set_fertility(&mut self, i: usize, value: f32) {
        self.fertility[i] = value;
    }
    fn restore_fertility(&mut self, x: i32, y: i32, value: f32) {
        self.restore_fertility(x, y, value);
    }
    fn road_at(&self, x: i32, y: i32) -> u8 {
        self.road_at(x, y)
    }
    fn channel(&mut self, x: i32, y: i32) {
        self.road[WorldGrid::idx(x, y)] = grid::ROAD_CANAL;
    }
    fn path(
        &self,
        from: [i32; 2],
        to: [i32; 2],
        blocked: &impl Fn(i32, i32) -> bool,
    ) -> Option<Vec<[i32; 2]>> {
        plan_road_avoiding(self, from, to, blocked, &|_, _| false, None)
    }
}
impl Farmer for Organism {
    fn alive(&self) -> bool {
        self.alive
    }
    fn lineage_id(&self) -> Sym {
        self.lineage_id
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn hope(&self) -> f32 {
        self.hope
    }
    fn comfort(&self) -> f32 {
        self.comfort
    }
    fn cheer(&mut self, hope: f32, comfort: f32) {
        self.hope = hope;
        self.comfort = comfort;
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn carry(&mut self, food: u8) {
        self.belongings.set_food(food);
    }
    fn stock(&self, name: &str) -> u8 {
        self.belongings.tools().get(name).copied().unwrap_or(0)
    }
    fn knows(&self, name: &str) -> bool {
        self.knowledge.discoveries().contains(name)
    }
    fn learn(&mut self, name: &str) {
        self.knowledge.discoveries_mut().insert(name.to_string());
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn survey(&mut self, key: String) -> bool {
        self.attributes.insert(key)
    }
    fn read(&mut self, amount: f32, cap: f32) {
        self.knowledge.practise_reading(amount, cap);
    }
    fn learned(&mut self, now: u64, text: String) {
        self.log_life_rel(now, "learned", text, None, None);
    }
}
impl Site for Building {
    fn kind(&self) -> BuildingKind {
        self.kind.into()
    }
    fn owner(&self) -> Option<Sym> {
        self.owner_lineage
    }
    fn x(&self) -> i32 {
        self.x
    }
    fn y(&self) -> i32 {
        self.y
    }
    fn footprint(&self) -> (u8, u8) {
        self.footprint()
    }
    fn operational(&self) -> bool {
        self.is_operational()
    }
    fn ruined(&self) -> bool {
        self.is_ruined()
    }
    fn stock(&self) -> u32 {
        self.stock
    }
    fn store(&mut self, n: u32) {
        self.stock = n;
    }
    fn spoiled(&self) -> Option<u64> {
        self.spoiled_tick
    }
    fn mark_spoiled(&mut self, at: Option<u64>) {
        self.spoiled_tick = at;
    }
}
impl Village for Town {
    fn center(&self) -> [i32; 2] {
        self.center
    }
    fn id(&self) -> u32 {
        self.id
    }
    fn role(&self) -> TownRole {
        self.role.into()
    }
    fn lineage(&self) -> Sym {
        self.lineage
    }
    fn planned(&self) -> bool {
        self.planned
    }
    fn founded_tick(&self) -> u64 {
        self.founded_tick
    }
}
impl Stock for Animal {
    fn alive(&self) -> bool {
        self.alive
    }
    fn id(&self) -> usize {
        self.id
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn kind(&self) -> AnimalKind {
        self.kind.into()
    }
    fn bonded(&self) -> bool {
        self.bonded_org.is_some()
    }
    fn keeper(&self) -> Option<&str> {
        self.keeper.as_deref()
    }
    fn pen(&self) -> Option<(i32, i32)> {
        self.pen
    }
    fn release(&mut self) {
        self.keeper = None;
        self.pen = None;
    }
    fn keep(&mut self, lineage: String, pen: (i32, i32)) {
        self.move_to_pen(lineage, pen);
    }
    fn away(&self) -> bool {
        self.away
    }
    fn sleeping(&self) -> bool {
        self.sleeping
    }
    fn is_kept(&self) -> bool {
        self.is_kept()
    }
    fn is_young(&self, now: u64) -> bool {
        self.is_young(now)
    }
    fn last_reproduced(&self) -> u64 {
        self.last_reproduced
    }
    fn bred(&mut self, now: u64) {
        self.last_reproduced = now;
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn fed(&self) -> bool {
        self.energy > animal::HUNGRY_ENERGY
    }
    fn take_milk_record(&mut self) -> bool {
        std::mem::take(&mut self.milk_collected)
    }
}
impl Occupied for village_stores::OccupiedMap {
    fn contains(&self, x: i32, y: i32) -> bool {
        self.contains(x, y)
    }
}
impl Season for Simulation {
    type Ground = WorldGrid;
    fn tick(&self) -> u64 {
        self.tick_count
    }
    fn season(&self) -> &'static str {
        self.season()
    }
    fn drought(&self) -> bool {
        self.nature.drought().active
    }
    fn hard_winter(&self) -> bool {
        self.nature.hard_winter()
    }
    fn wet(&self) -> bool {
        self.nature.weather().kind >= 1 || self.tick_count < self.nature.weather().wet_until
    }
    fn emissions(&self) -> f32 {
        self.nature.smoke().iter().map(|s| s.strength).sum()
    }
    fn roll(&mut self) -> f32 {
        self.rng.random()
    }
    fn soil(&self) -> &Self::Ground {
        &self.grid
    }
    fn soil_mut(&mut self) -> &mut Self::Ground {
        &mut self.grid
    }
}
impl Villages for Simulation {
    type Person = Organism;
    type Town = Town;
    type Building = Building;
    type Animal = Animal;
    fn people(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Self::Person] {
        &mut self.organisms
    }
    fn towns(&self) -> &[Self::Town] {
        self.settlements.towns()
    }
    fn residents(&self) -> crate::hashing::FxHashMap<u32, usize> {
        town::town_residents(self)
    }
    fn buildings(&self) -> &[Self::Building] {
        self.settlements.buildings()
    }
    fn buildings_mut(&mut self) -> &mut [Self::Building] {
        self.settlements.buildings_mut()
    }
    fn retain_buildings(&mut self, mut keep: impl FnMut() -> bool) {
        self.settlements.buildings_mut().retain(|_| keep());
        self.settlements.buildings_changed();
    }
    fn animals(&self) -> &[Self::Animal] {
        self.wildlife.animals()
    }
    fn animals_mut(&mut self) -> &mut [Self::Animal] {
        self.wildlife.animals_mut()
    }
    fn pens_and_stock(&mut self) -> (&mut [Self::Building], &[Self::Animal]) {
        (self.settlements.buildings_mut(), self.wildlife.animals())
    }
    fn newborn(&mut self, parent: usize, lineage: String, pen: (i32, i32), now: u64) {
        let id = self.wildlife.allocate_id();
        let mut young = Animal::new(
            id,
            pen.0 as f32,
            pen.1 as f32,
            self.wildlife.animals()[parent].kind,
        );
        young.born_tick = now;
        young.keeper = Some(lineage);
        young.pen = Some(pen);
        self.wildlife.release(young);
    }
    fn tribe_name(&self, lineage: &str) -> String {
        self.tribe_name(lineage)
    }
    fn lineage_name(&self, lineage: &str) -> Option<String> {
        self.tribes.names().get(lineage).cloned()
    }
    fn choosing(&self, lineage: &str) -> Option<(usize, usize)> {
        self.tribes
            .farm_census()
            .as_ref()
            .and_then(|t| t.get(lineage).copied())
    }
    fn age(&self, lineage: &str) -> Era {
        self.era(lineage).into()
    }
    fn event(&mut self, kind: &str, name: &str, detail: &str) {
        push_event(&mut self.events, self.tick_count, kind, name, detail);
    }
}
/// A farming tribe as the village stores know it.
fn keeper(tribe: &Tribe) -> settlements::ports::Tribe {
    settlements::ports::Tribe {
        lineage: tribe.lineage.clone(),
        members: tribe.members.clone(),
        dwellings: tribe.dwellings.clone(),
    }
}
impl Stores for Simulation {
    type Space = village_stores::OccupiedMap;
    #[cfg(test)]
    fn stock_of(&self, l: &str) -> u32 {
        village_stores::stock_of(self, l)
    }
    fn occupied(&self) -> Self::Space {
        village_stores::OccupiedMap::of(self)
    }
    fn bake(&mut self, t: &Tribe) {
        village_stores::bake(self, &keeper(t));
    }
    fn ration(&mut self, t: &Tribe) {
        village_stores::ration(self, &keeper(t));
    }
    fn build_stores(&mut self, t: &Tribe) {
        village_stores::build_stores(self, &keeper(t));
    }
    fn place_pen(&mut self, t: &Tribe) {
        village_stores::place(self, &keeper(t), Structure::Pen);
    }
    fn has_barn(&self, l: &str) -> bool {
        village_stores::owns(self, l, Structure::Barn)
    }
    fn yield_factor(&self, l: &str) -> f32 {
        village_stores::yield_factor(self, l)
    }
    fn haul(&mut self, l: &str, at: (i32, i32), n: u32) -> bool {
        carts::haul_harvest(self, l, at, n)
    }
    fn deposit(&mut self, l: &str, n: u32) -> u32 {
        village_stores::deposit(self, l, n)
    }
}
impl Plots for Simulation {
    fn fields(&self) -> &Farming {
        &self.farming
    }
    fn fields_mut(&mut self) -> &mut Farming {
        &mut self.farming
    }
    fn crop(&self, i: usize, x: i32, y: i32, water: bool) -> CropKind {
        farm_ops::crop_for_plot(self, i, x, y, water)
    }
    fn plant_crop(&mut self, i: usize, x: i32, y: i32, crop: CropKind, prepared: bool) -> bool {
        farm_ops::plant_crop(self, i, x, y, crop, prepared).is_some()
    }
    fn harvest(&mut self, i: usize, x: i32, y: i32) -> Option<u8> {
        farm_ops::harvest_crop(self, i, x, y).map(|h| h.yield_units)
    }
}
impl Countryside for Simulation {}
impl Simulation {
    fn with_land<R>(&mut self, run: impl FnOnce(&mut Turn<'_, Self>) -> R) -> R {
        let mut farming = std::mem::take(&mut self.farming);
        let tick_count = self.tick_count;
        let result = run(&mut Turn {
            farming: &mut farming,
            world: self,
            tick_count,
        });
        self.farming = farming;
        result
    }
    pub(crate) fn plant(&mut self, x: i32, y: i32, kind: PlantKind, radius: i32) -> usize {
        self.with_land(|turn| turn.plant(x, y, kind, radius))
    }
    pub(crate) fn ripen_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        self.with_land(|turn| turn.ripen_plantings(x, y, radius))
    }
    pub(crate) fn warm_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        self.with_land(|turn| turn.warm_plantings(x, y, radius))
    }
    pub(crate) fn wither_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        self.with_land(|turn| turn.wither_plantings(x, y, radius))
    }
    pub(crate) fn frost_plantings(&mut self, x: i32, y: i32, radius: i32) -> usize {
        self.with_land(|turn| turn.frost_plantings(x, y, radius))
    }
    #[cfg(test)]
    pub(crate) fn flowers_cheer(&mut self) {
        self.with_land(|turn| turn.flowers_cheer())
    }
    pub(crate) fn tick_plantings(&mut self) {
        self.with_land(|turn| turn.tick_plantings())
    }
    pub(crate) fn tick_land_memory(&mut self) {
        self.with_land(|turn| turn.tick_land_memory())
    }
    pub(crate) fn note_abandoned_towns(&mut self, dropped: &[Town]) {
        self.with_land(|turn| turn.note_abandoned_towns(dropped))
    }
    pub(crate) fn resettle_ruin(&mut self, lineage: &str, at: [i32; 2]) -> Option<[i32; 2]> {
        self.with_land(|turn| turn.resettle_ruin(lineage, at))
    }
}
