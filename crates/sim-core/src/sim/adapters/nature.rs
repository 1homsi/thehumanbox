use crate::{
    intern::Sym,
    organism::{
        animal::Animal,
        organism::{Harm, Organism},
    },
    physics::engine::PhysicsEngine,
    sim::{
        farming::agriculture::Farm,
        nature::{ports::*, Nature, Watercraft},
        people::age_stage::AgeStage,
        settlements::{
            building_damage::{strike_buildings, DamageCause},
            buildings::{Building, BuildingKind as Structure},
        },
        simulation::{History, Simulation},
        tribes::{eras::Era as Age, government::LawKind},
    },
    world::{
        grid::{self, WorldGrid},
        tiles::{Biome as Terrain, Tile},
    },
};
use rand::Rng;
impl Dimensions for Map {
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    const ROAD_NONE: u8 = grid::ROAD_NONE;
    const ROAD_TRACK: u8 = grid::ROAD_TRACK;
    const STEPS: [(i32, i32); 8] = crate::organism::organism::DIRECTIONS;
    const SNOW_LINE: f32 = crate::physics::engine::SNOW_LINE;
    fn is_edge_border(x: i32, y: i32) -> bool {
        WorldGrid::is_edge_border(x, y)
    }
    fn neighbors(x: i32, y: i32) -> impl Iterator<Item = (i32, i32)> {
        WorldGrid::neighbors(x, y)
    }
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
    fn idx(x: i32, y: i32) -> usize {
        WorldGrid::idx(x, y)
    }
    fn chance(p: f32, dt: u64) -> f32 {
        crate::sim::pace::town_lod::chance(p, dt)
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
impl ClimateZone for Biome {
    fn from_u8(v: u8) -> Self {
        Terrain::from_u8(v).into()
    }
    fn base_fertility(self) -> f32 {
        Terrain::from_u8(self as u8).base_fertility()
    }
    fn wooded(self) -> bool {
        Terrain::from_u8(self as u8).wooded()
    }
}
impl Ground for WorldGrid {
    fn get(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
    fn set(&mut self, x: i32, y: i32, tile: Tile) {
        self.set(x, y, tile);
    }
    fn biome_at(&self, x: i32, y: i32) -> Biome {
        self.biome_at(x, y).into()
    }
    fn road_at(&self, x: i32, y: i32) -> u8 {
        self.road_at(x, y)
    }
    fn depth_at(&self, x: i32, y: i32) -> f32 {
        self.depth_at(x, y)
    }
    fn water_beside(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        self.water_beside(x, y)
    }
    fn fire_intensity_mut(&mut self, x: i32, y: i32) -> &mut f32 {
        self.fire_intensity_mut(x, y)
    }
    fn add_hazard(&mut self, x: i32, y: i32, amount: f32) {
        self.add_hazard(x, y, amount);
    }
    fn reduce_fertility(&mut self, x: i32, y: i32, amount: f32) {
        self.reduce_fertility(x, y, amount);
    }
    fn enrich_soil(&mut self, x: i32, y: i32, amount: f32) {
        self.enrich_soil(x, y, amount);
    }

    fn tick_forest_spread(&mut self, rng: &mut impl Rng) {
        self.tick_forest_spread(rng);
    }
    fn tick_forest_dieback(&mut self, drought: bool, rng: &mut impl Rng) {
        self.tick_forest_dieback(drought, rng);
    }
    fn tick_earthquake(&mut self, rng: &mut impl Rng) {
        self.tick_earthquake(rng);
    }
    fn tiles_mut(&mut self) -> &mut [i8] {
        &mut self.tiles
    }
    fn tiles(&self) -> &[i8] {
        &self.tiles
    }
    fn temperature(&self) -> &[f32] {
        &self.temperature
    }
    fn biome(&self) -> &[u8] {
        &self.biome
    }
    fn biome_mut(&mut self) -> &mut [u8] {
        &mut self.biome
    }
    fn depth(&self) -> &[f32] {
        &self.depth
    }
    fn depth_mut(&mut self) -> &mut [f32] {
        &mut self.depth
    }
    fn elevation(&self) -> &[f32] {
        &self.elevation
    }
    fn elevation_mut(&mut self) -> &mut [f32] {
        &mut self.elevation
    }
    fn fertility(&self) -> &[f32] {
        &self.fertility
    }
    fn fertility_mut(&mut self) -> &mut [f32] {
        &mut self.fertility
    }
    fn hazard(&self) -> &[f32] {
        &self.hazard
    }
    fn pressure(&self) -> &[f32] {
        &self.pressure
    }
    fn road(&self) -> &[u8] {
        &self.road
    }
    fn road_mut(&mut self) -> &mut [u8] {
        &mut self.road
    }
}
impl Records for History {
    fn drought(&mut self) {
        self.droughts += 1;
    }
    fn outbreak(&mut self) {
        self.outbreaks += 1;
    }
    fn sickened(&mut self, n: u64) {
        self.sickness_events += n;
    }
}
impl Fires for PhysicsEngine {
    fn register_fire(&mut self, x: i32, y: i32) {
        self.register_fire(x, y);
    }
}
impl Crop for Farm {
    fn adjust_ready_tick(&mut self, tick: u64, delta: i64) {
        self.adjust_ready_tick(tick, delta);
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
            Age::Atomic => Self::Atomic,
            Age::Space => Self::Space,
            Age::Digital => Self::Digital,
            Age::Quantum => Self::Quantum,
            Age::Solar => Self::Solar,
            _ => Self::Other,
        }
    }
}
impl From<Structure> for BuildingKind {
    fn from(v: Structure) -> Self {
        match v {
            Structure::PowerPlant => Self::PowerPlant,
            Structure::Refinery => Self::Refinery,
            Structure::Factory => Self::Factory,
            Structure::Mine => Self::Mine,
            Structure::Bridge => Self::Bridge,
            Structure::Wall => Self::Wall,
            Structure::Gate => Self::Gate,
            Structure::Aqueduct => Self::Aqueduct,
            Structure::WaterTower | Structure::Reservoir => Self::Waterworks,
            _ => Self::Other,
        }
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
    fn size(&self) -> (u8, u8) {
        self.kind.footprint()
    }
    fn operational(&self) -> bool {
        self.is_operational()
    }
    fn ruined(&self) -> bool {
        self.is_ruined()
    }
    fn decorative(&self) -> bool {
        self.decorative
    }
}
impl Beast for Animal {
    fn alive(&self) -> bool {
        self.alive
    }
    fn kill(&mut self) {
        self.alive = false;
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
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
    fn is_tame(&self) -> bool {
        self.is_tame()
    }
    fn aquatic(&self) -> bool {
        self.kind.aquatic()
    }
    fn monster(&self) -> bool {
        self.kind.monster()
    }
    fn fits_ground(&self, tile: Tile) -> bool {
        self.kind.fits_ground(tile)
    }
    fn step(&mut self, dx: f32, dy: f32) {
        self.x += dx;
        self.y += dy;
    }
}
impl Vicinity for crate::sim::spatial::SpatialIndex {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize> {
        self.query(x, y, radius)
    }
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>) {
        self.query_into(x, y, radius, out);
    }
}
impl Provisions for Organism {
    fn food(&self) -> u8 {
        self.belongings.food()
    }
    fn set_food(&mut self, n: u8) {
        self.belongings.set_food(n);
    }
    fn reserve(&self) -> u8 {
        self.belongings
            .tools()
            .get("winter_provisions")
            .copied()
            .unwrap_or(0)
    }
    fn store(&mut self, n: u8) {
        self.belongings.tools_mut().insert("winter_provisions".into(), n);
    }
    fn friend(&self, id: Sym) -> bool {
        self.friends.contains_key(id.as_str())
    }
    fn kin(&self, other: &Self) -> bool {
        crate::sim::people::lessons::close_kin(self, other)
    }
    fn can_teach(&self) -> bool {
        self.age_stage().can_teach()
    }
    fn trust(&mut self, id: String) -> &mut f32 {
        self.org_trust.entry(id).or_default()
    }
    fn knows(&self, name: &str) -> bool {
        self.knowledge.discoveries().contains(name)
    }
}
impl Exposure for Organism {
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, x: f32) {
        self.health = x;
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, x: f32) {
        self.energy = x;
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn set_fear_level(&mut self, x: f32) {
        self.fear_level = x;
    }
    fn disaster(&mut self, tick: u64) {
        self.mark_harm(Harm::Disaster, tick);
    }
    fn sick(&mut self, tick: u64) {
        self.mark_harm(Harm::Sickness, tick);
    }
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn set_infection(&mut self, v: f32) {
        self.sickness.set_infection(v);
    }
    fn worsen_to(&mut self, v: f32) {
        self.sickness.worsen_to(v);
    }
    fn catch(&mut self, name: &str, tick: u64) -> bool {
        self.sickness.catch(name, tick)
    }
    fn water_memory(&mut self, place: (i32, i32)) -> Option<&mut f32> {
        self.water_memory.get_mut(&place)
    }
}
impl Adaptation for Organism {
    fn fear(&self) -> f32 {
        self.traits.fear
    }
    fn set_fear(&mut self, v: f32) {
        self.traits.fear = v;
    }
    fn resilience(&self) -> f32 {
        self.traits.resilience
    }
    fn set_resilience(&mut self, v: f32) {
        self.traits.resilience = v;
    }
    fn social_tendency(&self) -> f32 {
        self.traits.social_tendency
    }
    fn set_social_tendency(&mut self, v: f32) {
        self.traits.social_tendency = v;
    }
    fn aggression(&self) -> f32 {
        self.traits.aggression
    }
    fn set_aggression(&mut self, v: f32) {
        self.traits.aggression = v;
    }
    fn memory_strength(&self) -> f32 {
        self.traits.memory_strength
    }
    fn set_memory_strength(&mut self, v: f32) {
        self.traits.memory_strength = v;
    }
    fn curiosity(&self) -> f32 {
        self.traits.curiosity
    }
    fn set_curiosity(&mut self, v: f32) {
        self.traits.curiosity = v;
    }
}
impl Resident for Organism {
    type Index = crate::sim::spatial::SpatialIndex;
    fn alive(&self) -> bool {
        self.alive
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn id(&self) -> Sym {
        self.id
    }
    fn lineage_id(&self) -> Sym {
        self.lineage_id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn adult(&self) -> bool {
        self.age_stage() == AgeStage::Adult
    }
    fn stone(&self) -> u8 {
        self.belongings.stone()
    }
    fn set_stone(&mut self, v: u8) {
        self.belongings.set_stone(v);
    }
    fn water(&self) -> &Watercraft {
        &self.water
    }
    fn water_mut(&mut self) -> &mut Watercraft {
        &mut self.water
    }
    fn blocked(&self, at: (i32, i32)) -> bool {
        self.route.borrow().recently_blocked(at)
    }
    fn cancel_trip(&mut self) {
        self.intent = None;
        self.journey = None;
    }
    fn wander(&mut self, to: Option<(i32, i32)>) {
        self.wander_target = to;
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn log_event(&mut self, text: String) {
        self.log_event(text);
    }
    fn discover(&mut self, key: &str) {
        self.discover(key);
    }
    fn nearby(people: &[Self], size: i32) -> Self::Index {
        crate::sim::spatial::SpatialIndex::build(people, size)
    }
}
impl Landscape for Simulation {
    type Land = WorldGrid;
    type Random = rand_chacha::ChaCha8Rng;
    fn state(&self) -> &Nature {
        &self.nature
    }
    fn state_mut(&mut self) -> &mut Nature {
        &mut self.nature
    }
    fn land(&self) -> &Self::Land {
        &self.grid
    }
    fn land_mut(&mut self) -> &mut Self::Land {
        &mut self.grid
    }
    fn smoky_ground(&mut self) -> (&Nature, &mut Self::Land) {
        (&self.nature, &mut self.grid)
    }
    fn weathering(&mut self) -> (&mut Self::Land, &mut Self::Random) {
        (&mut self.grid, &mut self.rng)
    }
    fn rng(&mut self) -> &mut Self::Random {
        &mut self.rng
    }
    fn seed(&self) -> u64 {
        self.world_seed
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn season(&self) -> &'static str {
        self.season()
    }
    fn warming(&self) -> u16 {
        self.farming.land().warming
    }
    fn planted(&self, key: u32) -> bool {
        self.farming.plantings().contains_key(&key)
    }
    fn plantings(&self) -> impl Iterator<Item = u32> {
        self.farming.plantings().keys().copied()
    }
    fn cleared(&self) -> impl Iterator<Item = [i32; 2]> {
        self.farming.land().cleared.iter().map(|c| c.at)
    }
    fn farms(&self) -> impl Iterator<Item = (i32, i32)> {
        self.farming.farms().iter().map(|f| (f.x, f.y))
    }
    fn drown(&mut self, wet: &crate::hashing::FxHashSet<(i32, i32)>) -> usize {
        crate::sim::farming::village_failure::drown(self, wet)
    }
    fn changed_plantings(&mut self) {
        self.farming.plantings_changed();
    }
    fn wither(&mut self, x: i32, y: i32, r: i32) -> usize {
        self.wither_plantings(x, y, r)
    }
    fn refresh_water(&mut self, visible: impl Fn(f32) -> bool) {
        self.grid.set_foul_water(
            self.nature
                .waters()
                .fouled
                .iter()
                .filter(|f| visible(f.level))
                .map(|f| (f.at[0], f.at[1])),
        );
    }
}
impl Winter for crate::sim::tribes::hard_winters::WinterMemory {
    const REMEMBERED: f32 = crate::sim::tribes::hard_winters::REMEMBERED;
    fn strength(&self) -> f32 {
        self.strength
    }
}
impl Communities for Simulation {
    type Person = Organism;
    type Animal = Animal;
    type Building = Building;
    const DIRECTIONS: usize = crate::organism::organism::DIRECTIONS.len();
    fn people(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Self::Person] {
        &mut self.organisms
    }
    fn beasts(&self) -> &[Self::Animal] {
        self.wildlife.animals()
    }
    fn beasts_mut(&mut self) -> &mut [Self::Animal] {
        self.wildlife.animals_mut()
    }
    fn buildings(&self) -> &[Self::Building] {
        self.settlements.buildings()
    }
    fn strike(&mut self, x: i32, y: i32, force: f32) -> u32 {
        strike_buildings(self, x, y, 0.5, force, force, DamageCause::Flood) as u32
    }
    fn age(&self, l: &str) -> Era {
        self.era(l).into()
    }
    fn protected(&self, l: &str) -> bool {
        self.has_law(l, LawKind::EnvironmentalProtection)
    }
    fn name(&self, l: &str) -> Option<String> {
        self.tribes.names().get(l).cloned()
    }
    fn escape_step(&self, i: usize, to: (i32, i32)) -> usize {
        self.organisms[i].toward(to, &self.grid)
    }
    fn case(&mut self) {
        self.history.sickness_events += 1;
    }
    fn headline(&mut self, h: (u64, String)) {
        self.add_headline(h);
    }
    fn event(&mut self, tick: u64, kind: &str, name: &str, detail: &str) {
        crate::sim::nature::world_events::push_event(&mut self.events, tick, kind, name, detail);
    }
}
impl World for Simulation {
    type Memory = crate::sim::tribes::hard_winters::WinterMemory;
    fn winter_stores(&mut self) -> WinterStores<'_, Self> {
        (&mut self.organisms, self.tribes.winters(), &mut self.rng)
    }
}
use crate::sim::nature::{
    seasons::Seasons,
    smog::Pollution,
    waters::{Banks, Flooding, Fouled, Shore},
    world_events::{ClimateChange, Radiation},
};
impl Seasons for Simulation {}
impl Simulation {
    pub(crate) fn season_temperature_now(&self) -> f32 {
        Seasons::season_temperature_now(self)
    }
    pub(crate) fn tick_wild_food(&mut self) {
        Seasons::tick_wild_food(self)
    }
}
impl Pollution for Simulation {}
impl Simulation {
    #[cfg(test)]
    pub(crate) fn smog_at(&self, x: f32, y: f32) -> f32 {
        Pollution::smog_at(self, x, y)
    }
    pub(crate) fn set_fouled(&mut self, fouled: Vec<Fouled>) {
        Pollution::set_fouled(self, fouled)
    }
    pub(crate) fn drink_foul_water(&mut self, idx: usize, x: i32, y: i32) -> bool {
        Pollution::drink_foul_water(self, idx, x, y)
    }
    pub(crate) fn tick_smog(&mut self) {
        Pollution::tick_smog(self)
    }
}
impl Shore for Simulation {}
impl Simulation {
    pub(crate) fn shore_held_cells(&self) -> Vec<bool> {
        Shore::shore_held_cells(self)
    }
    pub(crate) fn tick_shores(&mut self, held: &[bool]) {
        Shore::tick_shores(self, held)
    }
}
impl Flooding for Simulation {}
impl Simulation {
    pub(crate) fn tick_rivers(&mut self) {
        Flooding::tick_rivers(self)
    }
    #[cfg(test)]
    pub(crate) fn fill_rivers(&mut self, steps: f32) {
        Flooding::fill_rivers(self, steps)
    }
    #[cfg(test)]
    pub(crate) fn flood_from(&mut self, from: (i32, i32), level: f32) -> bool {
        Flooding::flood_from(self, from, level)
    }
    pub(crate) fn keep_fleeing_the_flood(&mut self, idx: usize) {
        Flooding::keep_fleeing_the_flood(self, idx)
    }
    pub(crate) fn flood_step(&self, idx: usize) -> Option<usize> {
        Flooding::flood_step(self, idx)
    }
    #[cfg(test)]
    pub(crate) fn mark_high_water(&mut self, cells: &crate::hashing::FxHashSet<(i32, i32)>) {
        Flooding::mark_high_water(self, cells)
    }
}
impl Banks for Simulation {}
impl Simulation {
    pub(crate) fn raise_dyke(&mut self, x: i32, y: i32) -> bool {
        Banks::raise_dyke(self, x, y)
    }
    #[cfg(test)]
    pub(crate) fn raise_dykes(&mut self) {
        Banks::raise_dykes(self)
    }
    pub(crate) fn flood_ground(&self, kind: Structure, x: i32, y: i32) -> bool {
        Banks::flood_ground(self, kind.into(), kind.needs_shore(), kind.footprint(), x, y)
    }
}
impl Radiation for Simulation {}
impl Simulation {
    pub(crate) fn lay_fallout(&mut self, x: f32, y: f32, radius: f32) {
        Radiation::lay_fallout(self, x, y, radius)
    }
    pub(crate) fn tick_fallout(&mut self) {
        Radiation::tick_fallout(self)
    }
}
impl ClimateChange for Simulation {}
impl Simulation {
    #[cfg(test)]
    pub(crate) fn drift_held_cells(&self) -> Vec<bool> {
        ClimateChange::drift_held_cells(self)
    }
    pub(crate) fn tick_land_drift(&mut self) {
        ClimateChange::tick_land_drift(self)
    }
}
