use crate::{
    hashing::FxHashSet,
    intern::Sym,
    organism::organism::Organism,
    sim::{
        nature::world_events::push_event,
        people::age_stage::AgeStage,
        settlements::village_stores,
        settlements::{
            buildings::{Building, BuildingKind as Structure},
            town::{self, Town},
        },
        simulation::Simulation,
        transport::{ports::*, Transport, Travel},
        tribes::eras::Era as Age,
        war::warfare::TreatyKind as Pact,
    },
    world::{
        grid::{self, TrailKind, WorldGrid},
        tiles::Tile,
    },
};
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
            _ => Self::Other,
        }
    }
}
impl From<Pact> for TreatyKind {
    fn from(v: Pact) -> Self {
        match v {
            Pact::Alliance => Self::Alliance,
            Pact::Trade => Self::Trade,
            Pact::Defensive => Self::Defensive,
            _ => Self::Other,
        }
    }
}
impl From<Structure> for BuildingKind {
    fn from(v: Structure) -> Self {
        match v {
            Structure::Bridge => Self::Bridge,
            Structure::Fountain => Self::Fountain,
            Structure::FusionPlant => Self::FusionPlant,
            Structure::Gate => Self::Gate,
            Structure::Granary => Self::Granary,
            Structure::Lighthouse => Self::Lighthouse,
            Structure::Lighthouse2 => Self::Lighthouse2,
            Structure::Mine => Self::Mine,
            Structure::PowerPlant => Self::PowerPlant,
            Structure::Quarry => Self::Quarry,
            Structure::SawMill => Self::SawMill,
            Structure::Shipyard => Self::Shipyard,
            Structure::SolarArray => Self::SolarArray,
            Structure::SolarPanel => Self::SolarPanel,
            Structure::Substation => Self::Substation,
            Structure::TrainStation => Self::TrainStation,
            Structure::Warehouse => Self::Warehouse,
            Structure::Well => Self::Well,
            Structure::WindFarm => Self::WindFarm,
            Structure::WindTurbine => Self::WindTurbine,
            _ => Self::Other,
        }
    }
}
fn built_kind(kind: BuildingKind) -> Structure {
    match kind {
        BuildingKind::Bridge => Structure::Bridge,
        BuildingKind::Fountain => Structure::Fountain,
        BuildingKind::FusionPlant => Structure::FusionPlant,
        BuildingKind::Gate => Structure::Gate,
        BuildingKind::Granary => Structure::Granary,
        BuildingKind::Lighthouse => Structure::Lighthouse,
        BuildingKind::Lighthouse2 => Structure::Lighthouse2,
        BuildingKind::Mine => Structure::Mine,
        BuildingKind::PowerPlant => Structure::PowerPlant,
        BuildingKind::Quarry => Structure::Quarry,
        BuildingKind::SawMill => Structure::SawMill,
        BuildingKind::Shipyard => Structure::Shipyard,
        BuildingKind::SolarArray => Structure::SolarArray,
        BuildingKind::SolarPanel => Structure::SolarPanel,
        BuildingKind::Substation => Structure::Substation,
        BuildingKind::TrainStation => Structure::TrainStation,
        BuildingKind::Warehouse => Structure::Warehouse,
        BuildingKind::Well => Structure::Well,
        BuildingKind::WindFarm => Structure::WindFarm,
        BuildingKind::WindTurbine => Structure::WindTurbine,
        BuildingKind::Other => unreachable!("only port works and stations are built here"),
    }
}
impl Dimensions for Map {
    const GRANARY_CAP: u32 = village_stores::GRANARY_CAP;
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    const THIRSTY: f32 = crate::organism::thirst::THIRSTY;
    const CART_PHASE: u64 = crate::sim::simulation::CART_PHASE;
    const COLONY_PHASE: u64 = crate::sim::simulation::COLONY_PHASE;
    const DIRECTIONS: [Cell; 8] = crate::organism::organism::DIRECTIONS;
    const BUILDER_ROADS: u32 = crate::sim::tribes::rulers::BUILDER_ROADS;
    const ROAD_NONE: u8 = grid::ROAD_NONE;
    const ROAD_TRACK: u8 = grid::ROAD_TRACK;
    const ROAD_RAIL: u8 = grid::ROAD_RAIL;
    const ROAD_BRIDGE: u8 = grid::ROAD_BRIDGE;
    const ROAD_CANAL: u8 = grid::ROAD_CANAL;
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
    fn station_size() -> (u8, u8) {
        Structure::TrainStation.footprint()
    }
    fn idx(x: i32, y: i32) -> usize {
        WorldGrid::idx(x, y)
    }
    fn on_beat(t: u64, period: u64, phase: u64) -> bool {
        crate::sim::simulation::on_beat(t, period, phase)
    }
    fn chance(p: f32, dt: u64) -> f32 {
        crate::sim::pace::town_lod::chance(p, dt)
    }
    fn chebyshev(a: Cell, b: Cell) -> i32 {
        crate::organism::mind::chebyshev(a, b)
    }
}
impl Ground for WorldGrid {
    fn get(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
    fn is_wet(&self, tile: Tile, x: i32, y: i32) -> bool {
        self.is_wet(tile, x, y)
    }
    fn road_at(&self, x: i32, y: i32) -> u8 {
        self.road_at(x, y)
    }
    fn road(&self) -> &[u8] {
        &self.road
    }
    fn road_mut(&mut self) -> &mut [u8] {
        &mut self.road
    }
    fn path_trail(&self) -> &[f32] {
        &self.path_trail
    }
    fn pressure(&self) -> &[f32] {
        &self.pressure
    }
    fn elevation(&self) -> &[f32] {
        &self.elevation
    }
    fn trail_dirty(&self) -> impl Iterator<Item = &u32> {
        (&self.trail_dirty).into_iter()
    }
    fn trail_at(&self, x: i32, y: i32) -> f32 {
        self.trail_at(x, y, TrailKind::Path)
    }
    fn leave_trail(&mut self, x: i32, y: i32, n: f32) {
        self.leave_trail(x, y, TrailKind::Path, n);
    }
    fn hazard_at(&self, x: i32, y: i32) -> f32 {
        self.hazard_at(x, y)
    }
    fn land_components(&self) -> (Vec<u32>, Vec<usize>) {
        self.land_components()
    }
}
impl Site for Building {
    type Label = Structure;
    fn label(&self) -> Structure {
        self.kind
    }
    fn kind(&self) -> BuildingKind {
        self.kind.into()
    }
    fn owner(&self) -> Option<&'static str> {
        self.owner_lineage.map(|id| id.as_str())
    }
    fn x(&self) -> i32 {
        self.x
    }
    fn y(&self) -> i32 {
        self.y
    }
    fn id(&self) -> u32 {
        self.id
    }
    fn footprint(&self) -> (u8, u8) {
        self.footprint()
    }
    fn size(&self) -> (u8, u8) {
        self.kind.footprint()
    }
    fn is_operational(&self) -> bool {
        self.is_operational()
    }
    fn is_ruined(&self) -> bool {
        self.is_ruined()
    }
    fn decorative(&self) -> bool {
        self.decorative
    }
    fn stock(&self) -> u32 {
        self.stock
    }
    fn store(&mut self, n: u32) {
        self.stock = n;
    }
    fn hull_work(&self) -> Option<u64> {
        self.hull_work
    }
    fn work(&mut self, n: Option<u64>) {
        self.hull_work = n;
    }
    fn town(&self) -> Option<u32> {
        self.town
    }
    fn built_at_tick(&self) -> u64 {
        self.built_at_tick
    }
    fn damage_fraction(&self) -> f32 {
        self.damage_fraction()
    }
    fn home(&self) -> bool {
        crate::sim::settlements::vacancy::is_home(self.kind)
    }
    fn needs_shore(&self) -> bool {
        self.kind.needs_shore()
    }
}
impl Settlement for Town {
    fn center(&self) -> [i32; 2] {
        self.center
    }
    fn id(&self) -> u32 {
        self.id
    }
    fn lineage(&self) -> Sym {
        self.lineage
    }
    fn distance(&self, x: i32, y: i32) -> i32 {
        self.distance(x, y)
    }
    fn reserved_tiles(&self) -> Vec<Cell> {
        self.reserved_tiles()
    }
}
impl Vitals for Organism {
    fn x(&self) -> f32 {
        self.x
    }
    fn set_x(&mut self, v: f32) {
        self.x = v;
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn set_y(&mut self, v: f32) {
        self.y = v;
    }
    fn home_x(&self) -> f32 {
        self.home_x
    }
    fn set_home_x(&mut self, v: f32) {
        self.home_x = v;
    }
    fn home_y(&self) -> f32 {
        self.home_y
    }
    fn set_home_y(&mut self, v: f32) {
        self.home_y = v;
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, v: f32) {
        self.energy = v;
    }
    fn hydration(&self) -> f32 {
        self.hydration
    }
    fn health(&self) -> f32 {
        self.health
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn set_fear_level(&mut self, v: f32) {
        self.fear_level = v;
    }
    fn water_ticks(&self) -> u32 {
        self.water_ticks
    }
    fn set_water_ticks(&mut self, v: u32) {
        self.water_ticks = v;
    }
}
impl Supplies for Organism {
    fn inv_wood(&self) -> u8 {
        self.belongings.wood()
    }
    fn set_inv_wood(&mut self, v: u8) {
        self.belongings.set_wood(v);
    }
    fn inv_water(&self) -> u8 {
        self.belongings.water()
    }
    fn inv_stone(&self) -> u8 {
        self.belongings.stone()
    }
    fn set_inv_stone(&mut self, v: u8) {
        self.belongings.set_stone(v);
    }
    fn provisions(&self) -> u8 {
        self.belongings
            .tools()
            .get("winter_provisions")
            .copied()
            .unwrap_or_default()
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn set_inv_food(&mut self, v: u8) {
        self.belongings.set_food(v);
    }
}
impl Directions for Organism {
    fn travel(&self) -> &Travel {
        &self.travel
    }
    fn travel_mut(&mut self) -> &mut Travel {
        &mut self.travel
    }
    fn journey(&self) -> Option<Journey<'_>> {
        self.journey.as_ref().map(|j| Journey {
            target: j.target,
            description: &j.description,
        })
    }
    fn intent(&self) -> Option<Cell> {
        self.intent.as_ref().map(|i| i.target)
    }
    fn wander_target(&self) -> Option<Cell> {
        self.wander_target
    }
    fn wander(&mut self, at: Option<Cell>) {
        self.wander_target = at;
    }
    fn begin_journey(&mut self, at: Cell, description: &str, tick: u64) {
        self.begin_journey(at, description, tick);
    }
    fn end_journey(&mut self) {
        self.journey = None;
    }
    fn blocked(&self, at: Cell) -> bool {
        self.route.borrow().recently_blocked(at)
    }
    fn reset_route(&mut self) {
        self.route = Default::default();
    }
    fn food_memory(&self) -> &Memory {
        &self.food_memory
    }
    fn food_mut(&mut self) -> &mut Memory {
        &mut self.food_memory
    }
    fn water_memory(&self) -> &Memory {
        &self.water_memory
    }
    fn water_mut(&mut self) -> &mut Memory {
        &mut self.water_memory
    }
    fn danger_memory(&self) -> &Memory {
        &self.danger_memory
    }
    fn memories(&mut self) -> (&mut Memory, &mut Memory, &mut Memory) {
        (
            &mut self.food_memory,
            &mut self.water_memory,
            &mut self.danger_memory,
        )
    }
    fn escaping(&self) -> bool {
        self.water.escape().is_some()
    }
}
impl Traveller for Organism {
    fn alive(&self) -> bool {
        self.alive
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
    fn max_age(&self) -> u32 {
        self.max_age
    }
    fn child(&self) -> bool {
        matches!(self.age_stage(), AgeStage::Infant | AgeStage::Child)
    }
    fn partner(&self) -> Option<&str> {
        self.partner_id.as_deref()
    }
    fn parent(&self) -> &str {
        &self.parent_id
    }
    fn father(&self) -> Option<&str> {
        self.father_id.as_deref()
    }
    fn attitude_toward(&self, l: &str) -> f32 {
        self.attitude_toward(l)
    }
    fn knows(&self, key: &str) -> bool {
        self.knowledge.discoveries().contains(key)
    }
    fn discover(&mut self, key: &str) {
        self.discover(key);
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn log_event(&mut self, text: String) {
        self.log_event(text);
    }
}
pub struct BuildingSpace(village_stores::OccupiedMap);
impl Occupied for BuildingSpace {
    fn contains(&self, x: i32, y: i32) -> bool {
        self.0.contains(x, y)
    }
}
impl Infrastructure for Simulation {
    type Building = Building;
    type Space = BuildingSpace;
    type Town = Town;
    fn buildings(&self) -> &[Self::Building] {
        self.settlements.buildings()
    }
    fn site_mut(&mut self, i: usize) -> &mut Self::Building {
        let buildings = self.settlements.buildings_mut();
        &mut buildings[i]
    }
    fn changed(&mut self) {
        self.settlements.buildings_changed();
    }
    fn next_site(&mut self) -> u32 {
        let id = self.settlements.next_building_id();
        *self.settlements.next_building_id_mut() = id.saturating_add(1);
        id
    }
    fn build(&mut self, id: u32, kind: BuildingKind, at: Cell, owner: String, tick: u64, condition: f32) {
        let mut b = Building::new(id, built_kind(kind), at.0, at.1, Some(owner), tick);
        b.condition = condition;
        self.settlements.buildings_mut().push(b);
    }
    fn occupied(&self) -> Self::Space {
        BuildingSpace(village_stores::OccupiedMap::of(self))
    }
    fn fits(&self, x: i32, y: i32, kind: BuildingKind, space: &Self::Space) -> bool {
        village_stores::fits(self, x, y, built_kind(kind), &space.0)
    }
    fn water_for(&self, kind: BuildingKind, x: i32, y: i32) -> bool {
        built_kind(kind).has_water_for(&self.grid, x, y)
    }
    fn covered(&self) -> FxHashSet<Cell> {
        crate::sim::simulation::civ_tick::footprint_set(self.settlements.buildings().iter())
    }
    fn towns(&self) -> &[Self::Town] {
        self.settlements.towns()
    }
    fn reserved(&self, x: i32, y: i32) -> bool {
        town::town_reserved(self, x, y)
    }
    fn capital(&self, l: &str) -> Option<u32> {
        town::main_town(self, l).map(|t| t.id)
    }
    fn tiers(&self) -> std::collections::BTreeMap<String, u8> {
        crate::sim::settlements::snapshots::snapshots_this_tick(self)
            .iter()
            .map(|s| (s.lineage_id.clone(), s.tier))
            .collect()
    }
    fn planted(&self, key: u32) -> bool {
        self.farming.plantings().contains_key(&key)
    }
    fn fields(&self) -> impl Iterator<Item = Field<'_>> {
        self.farming.farms().iter().map(|f| Field {
            harvested: f.harvested,
            owner_lineage: &f.owner_lineage,
            x: f.x,
            y: f.y,
        })
    }
    fn agreements(&self) -> impl Iterator<Item = Agreement> {
        self.war.treaties().iter().map(|t| Agreement {
            lineage_a: t.lineage_a,
            lineage_b: t.lineage_b,
            kind: t.kind.into(),
        })
    }
    fn routes(&self) -> impl Iterator<Item = Route<'_>> {
        self.economy.trade_routes().iter().map(|t| Route {
            lineage_a: &t.lineage_a,
            lineage_b: &t.lineage_b,
            deliveries: t.deliveries,
            last_dispatch_tick: t.last_dispatch_tick,
        })
    }
    fn deposit(&mut self, l: &str, n: u32) -> u32 {
        village_stores::deposit(self, l, n)
    }
}
impl Traffic for Simulation {
    type Land = WorldGrid;
    fn network(&self) -> &Transport {
        &self.transport
    }
    fn network_mut(&mut self) -> &mut Transport {
        &mut self.transport
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn stride(&self) -> u64 {
        self.pace.stride()
    }
    fn night(&self) -> bool {
        self.is_night()
    }
    fn storm(&self) -> bool {
        self.nature.weather().kind == 2
    }
    fn roll(&mut self) -> f32 {
        self.rng.random()
    }
    fn land(&self) -> &Self::Land {
        &self.grid
    }
    fn land_mut(&mut self) -> &mut Self::Land {
        &mut self.grid
    }
    fn roads_and_ground(&mut self) -> (&mut Transport, &mut Self::Land) {
        (&mut self.transport, &mut self.grid)
    }
    fn age(&self, l: &str) -> Era {
        self.era(l).into()
    }
    fn recorded_age(&self, l: &str) -> Option<Era> {
        self.tribes.eras().get(l).copied().map(Into::into)
    }
    fn builder(&self, l: &str) -> bool {
        self.ruled_by(l, crate::sim::tribes::rulers::RulerTrait::Builder)
    }
    fn name(&self, l: &str) -> Option<String> {
        self.tribes.names().get(l).cloned()
    }
    fn event(&mut self, tick: u64, kind: &str, name: &str, detail: &str) {
        push_event(&mut self.events, tick, kind, name, detail);
    }
    fn headline(&mut self, h: (u64, String)) {
        self.headlines.push_back(h);
    }
    fn boats_made(&mut self) {
        self.nature.waters_mut().stats.boats_made += 1;
    }
    fn passengers(&mut self) {
        self.nature.waters_mut().stats.passengers += 1;
    }
    fn boat_crossings(&mut self) {
        self.nature.waters_mut().stats.boat_crossings += 1;
    }
    fn boats_wrecked(&mut self) {
        self.nature.waters_mut().stats.boats_wrecked += 1;
    }
}
impl Passengers for Simulation {
    type Person = Organism;
    fn people(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Self::Person] {
        &mut self.organisms
    }
    fn riders(&mut self) -> (&mut Transport, &mut [Self::Person]) {
        (&mut self.transport, &mut self.organisms)
    }
    fn water_here(&self, i: usize) -> bool {
        self.organisms[i].drinks_here(&self.grid).is_some()
    }
    fn sees_food(&self, i: usize, r: i32) -> bool {
        self.organisms[i]
            .nearest_visible(&self.grid, Tile::Food, r)
            .is_some()
    }
    fn toward(&self, i: usize, to: Cell) -> usize {
        self.organisms[i].toward(to, &self.grid)
    }
    fn threats(&self) -> impl Iterator<Item = Cell> {
        self.wildlife
            .animals()
            .iter()
            .filter(|a| a.alive && !a.away && a.kind.hostile())
            .map(|a| (a.x as i32, a.y as i32))
    }
}
use rand::RngExt;
impl World for Simulation {
    type Ages = crate::sim::tribes::Tribes;
    fn transit(&mut self) -> Transit<'_, Self> {
        Transit {
            network: &mut self.transport,
            people: &mut self.organisms,
            ground: &self.grid,
            ages: &self.tribes,
        }
    }
    fn travellers(&mut self) -> (&Self::Land, &mut [Self::Person]) {
        (&self.grid, &mut self.organisms)
    }
}

use crate::sim::farming::CartGrain;
impl Grain for CartGrain {
    fn lineage(&self) -> &str {
        &self.lineage
    }
    fn at(&self) -> [i32; 2] {
        self.at
    }
    fn grain(&self) -> u32 {
        self.grain
    }
    fn since(&self) -> u64 {
        self.since
    }
    fn remove(&mut self, amount: u32) {
        self.grain -= amount;
    }
}
impl Freight for Simulation {
    type Batch = CartGrain;
    fn loads(&self) -> &[CartGrain] {
        self.farming.waiting_grain()
    }
    fn loading(&mut self) -> (&mut Transport, &mut [CartGrain]) {
        (&mut self.transport, self.farming.loads_mut())
    }
    fn unloading(&mut self) -> (&mut Transport, &mut [Building]) {
        (&mut self.transport, self.settlements.buildings_mut())
    }
    fn enqueue(&mut self, w: Load) {
        self.farming.queue_grain(CartGrain {
            lineage: w.lineage,
            at: w.at,
            grain: w.grain,
            since: w.since,
        });
    }
    fn keep_loads(&mut self, keep: impl FnMut(&CartGrain) -> bool) {
        self.farming.retain_loads(keep);
    }
}
use crate::sim::transport::railways::RailwaysRules;
impl RailwaysRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_rails(&mut self) {
        RailwaysRules::tick_rails(self)
    }
    pub(crate) fn train_next_cell(
        &self,
        v: &crate::sim::transport::transportation::Vehicle,
    ) -> Option<(i32, i32)> {
        RailwaysRules::train_next_cell(self, v)
    }
}
use crate::sim::transport::boats::BoatsRules;
impl BoatsRules for Simulation {}
impl Simulation {
    pub(crate) fn voyage_of(&self, idx: usize) -> Option<usize> {
        BoatsRules::voyage_of(self, idx)
    }
    pub(crate) fn release_the_parted(&mut self) {
        BoatsRules::release_the_parted(self)
    }
    pub(crate) fn tick_colonization(&mut self) {
        BoatsRules::tick_colonization(self)
    }
    pub(crate) fn boat_action(&mut self, idx: usize) -> Option<(usize, Option<String>, &'static str)> {
        BoatsRules::boat_action(self, idx)
    }
}
use crate::sim::transport::fleet::FleetRules;
impl FleetRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_fleet(&mut self) {
        FleetRules::tick_fleet(self)
    }
}
impl Organism {
    pub(crate) fn cairn_before(&self, known: Option<Cell>) -> Option<Cell> {
        crate::sim::transport::waymarks::Scout::cairn_before(self, known)
    }
}
use crate::sim::transport::waymarks::WaymarksRules;
impl WaymarksRules for Simulation {}
impl Simulation {
    pub(crate) fn wants_waymark(&self, idx: usize) -> bool {
        WaymarksRules::wants_waymark(self, idx)
    }
    pub(crate) fn raise_waymark(&mut self, idx: usize) {
        WaymarksRules::raise_waymark(self, idx)
    }
    pub(crate) fn heed_waymark(&mut self, idx: usize) -> bool {
        WaymarksRules::heed_waymark(self, idx)
    }
    pub(crate) fn before_walking(&self) -> Vec<Cell> {
        WaymarksRules::before_walking(self)
    }
    pub(crate) fn tick_waymarks(&mut self, before: &[Cell]) {
        WaymarksRules::tick_waymarks(self, before)
    }
    pub(crate) fn look_over(&mut self, idx: usize) -> bool {
        WaymarksRules::look_over(self, idx)
    }
    pub(crate) fn reach_scouted_land(&mut self, idx: usize) {
        WaymarksRules::reach_scouted_land(self, idx)
    }
}
use crate::sim::transport::shuttles::ShuttlesRules;
impl ShuttlesRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_shuttles(&mut self) {
        ShuttlesRules::tick_shuttles(self)
    }
}
use crate::sim::transport::road_net::RoadNetRules;
impl RoadNetRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_road_net(&mut self) {
        RoadNetRules::tick_road_net(self)
    }
}
use crate::sim::transport::own_boats::OwnBoatsRules;
impl OwnBoatsRules for Simulation {}
impl Simulation {
    pub(crate) fn leave_boat(&mut self, idx: usize, raft: bool) -> bool {
        OwnBoatsRules::leave_boat(self, idx, raft)
    }
}
use crate::sim::transport::ferry::FerryRules;
impl FerryRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_ferries(&mut self) {
        FerryRules::tick_ferries(self)
    }
}
use crate::sim::transport::networks::NetworksRules;
impl NetworksRules for Simulation {}
impl Technology for crate::sim::tribes::Tribes {
    fn age(&self, lineage: &str) -> Era {
        self.eras().get(lineage).copied().unwrap_or(Age::PreStone).into()
    }
}
