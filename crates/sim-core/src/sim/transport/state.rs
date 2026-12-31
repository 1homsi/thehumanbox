/// Roads, rails, vehicles and the waymarks between places.
pub struct Transport {
    /// The cairns standing, by patch of land (see `waymarks`).
    waymarks: crate::hashing::FxHashMap<(i32, i32), waymarks::Waymark>,
    waymark_tally: waymarks::WaymarkTally,
    vehicles: Vec<transportation::Vehicle>,
    next_vehicle_id: u32,
    /// The last land survey for ferries (see `tech/ferry.rs`); rebuilt every few hundred ticks, not saved.
    ferry_survey: ferry::FerrySurvey,
    /// The people queued at each ferry pier, and the passengers aboard (see `tech/ferry.rs`); not saved.
    ferry_queues: ferry::FerryQueues,
    /// Roads villages have laid to their wells, fields and neighbouring villages (see `civ::land::village_roads`).
    village_roads: Vec<village_roads::VillageRoad>,
    /// Railway lines between a tribe's stations, each with one train (see `tech/railways.rs`).
    rail_lines: Vec<railways::RailLine>,
    rail_remnants: Vec<networks::RailRemnant>,
    road_net: road_net::RoadNet,
    /// Where each boat's keeper was last found in the population, by vehicle id (see `own_boats`); a hint that
    /// is checked before use, not saved.
    keeper_seats: crate::hashing::FxHashMap<u32, usize>,
}

impl Default for Transport {
    fn default() -> Self {
        Self {
            waymarks: Default::default(),
            waymark_tally: Default::default(),
            vehicles: Vec::new(),
            next_vehicle_id: 1,
            ferry_survey: Default::default(),
            ferry_queues: Default::default(),
            village_roads: Vec::new(),
            rail_lines: Vec::new(),
            rail_remnants: Vec::new(),
            road_net: Default::default(),
            keeper_seats: Default::default(),
        }
    }
}

#[derive(Default, Clone, Debug)]
pub struct Travel {
    /// The last cairn or landmark this person marked, to steer back by.
    last_mark: Option<(i32, i32)>,
    /// Where and when they last looked out over the land.
    outlook: Option<(i32, i32, u64)>,
    /// The last cairn they read, and when.
    cairn_read: Option<(i32, i32, u64)>,
    /// The cairn, or the home it points to, that someone in need is making for.
    cairn_way: Option<(i32, i32)>,
    /// Where they last walked through standing food, and when.
    food_seen: Option<(i32, i32, u64)>,
    /// Food a cairn told them of and they have not been to yet.
    cairn_food: Option<waymarks::FoodWord>,
    /// The cairn whose word of food last proved false, and the day of that word.
    cairn_false: Option<(i32, i32, u64)>,
    /// Back from scouting with news not yet told at home.
    scouted: bool,
    mounted_vehicle: Option<u32>,
}
impl Travel {
    pub fn last_mark(&self) -> Option<(i32, i32)> {
        self.last_mark
    }
    pub(crate) fn set_last_mark(&mut self, value: Option<(i32, i32)>) {
        self.last_mark = value;
    }
    pub fn outlook(&self) -> Option<(i32, i32, u64)> {
        self.outlook
    }
    pub(crate) fn set_outlook(&mut self, value: Option<(i32, i32, u64)>) {
        self.outlook = value;
    }
    pub fn cairn_read(&self) -> Option<(i32, i32, u64)> {
        self.cairn_read
    }
    pub(crate) fn set_cairn_read(&mut self, value: Option<(i32, i32, u64)>) {
        self.cairn_read = value;
    }
    pub fn cairn_way(&self) -> Option<(i32, i32)> {
        self.cairn_way
    }
    pub(crate) fn set_cairn_way(&mut self, value: Option<(i32, i32)>) {
        self.cairn_way = value;
    }
    pub fn food_seen(&self) -> Option<(i32, i32, u64)> {
        self.food_seen
    }
    pub(crate) fn set_food_seen(&mut self, value: Option<(i32, i32, u64)>) {
        self.food_seen = value;
    }
    pub fn cairn_food(&self) -> Option<waymarks::FoodWord> {
        self.cairn_food
    }
    pub(crate) fn set_cairn_food(&mut self, value: Option<waymarks::FoodWord>) {
        self.cairn_food = value;
    }
    pub fn cairn_false(&self) -> Option<(i32, i32, u64)> {
        self.cairn_false
    }
    pub(crate) fn set_cairn_false(&mut self, value: Option<(i32, i32, u64)>) {
        self.cairn_false = value;
    }
    pub fn scouted(&self) -> bool {
        self.scouted
    }
    pub(crate) fn set_scouted(&mut self, value: bool) {
        self.scouted = value;
    }
    pub fn mounted_vehicle(&self) -> Option<u32> {
        self.mounted_vehicle
    }
    pub(crate) fn set_mounted_vehicle(&mut self, value: Option<u32>) {
        self.mounted_vehicle = value;
    }
}
use crate::hashing::FxHashMap;
use transportation::Vehicle;
use waymarks::Waymark;
impl Transport {
    pub(crate) fn from_saved(
        waymarks: FxHashMap<(i32, i32), Waymark>,
        vehicles: Vec<Vehicle>,
        next_vehicle_id: u32,
        village_roads: Vec<village_roads::VillageRoad>,
        rail_lines: Vec<railways::RailLine>,
        rail_remnants: Vec<networks::RailRemnant>,
        road_net: road_net::RoadNet,
    ) -> Self {
        Self {
            waymarks,
            vehicles,
            next_vehicle_id,
            village_roads,
            rail_lines,
            rail_remnants,
            road_net,
            ..Default::default()
        }
    }
    pub fn vehicles(&self) -> &[Vehicle] {
        &self.vehicles
    }
    pub(crate) fn vehicles_mut(&mut self) -> &mut [Vehicle] {
        &mut self.vehicles
    }
    pub(crate) fn add_vehicle(&mut self, v: Vehicle) {
        self.vehicles.push(v);
    }
    pub(crate) fn allocate_id(&mut self) -> u32 {
        let id = self.next_vehicle_id;
        self.next_vehicle_id += 1;
        id
    }
    pub(crate) fn next_id(&self) -> u32 {
        self.next_vehicle_id
    }
    pub fn roads(&self) -> &road_net::RoadNet {
        &self.road_net
    }
    pub(crate) fn on_road(&mut self, length: f64, straight: f64) {
        let stats = &mut self.road_net.stats;
        stats.caravans_on_roads += 1;
        stats.caravan_path += length;
        stats.caravan_straight += straight;
    }
    pub(crate) fn off_road(&mut self) {
        self.road_net.stats.caravans_off_roads += 1;
    }
    #[cfg(test)]
    pub(crate) fn reset_roads(&mut self) {
        self.road_net = Default::default();
    }
    #[cfg(test)]
    pub(crate) fn add_edge(&mut self, edge: road_net::NetEdge) {
        self.road_net.edges.push(edge);
    }
    pub fn lines(&self) -> &[railways::RailLine] {
        &self.rail_lines
    }
    pub fn village_roads(&self) -> &[village_roads::VillageRoad] {
        &self.village_roads
    }
    pub(crate) fn remnants(&self) -> &[networks::RailRemnant] {
        &self.rail_remnants
    }
    pub fn waymarks(&self) -> &FxHashMap<(i32, i32), Waymark> {
        &self.waymarks
    }
    pub fn tally(&self) -> &waymarks::WaymarkTally {
        &self.waymark_tally
    }
    #[cfg(test)]
    pub(crate) fn place_mark(&mut self, patch: (i32, i32), mark: Waymark) {
        self.waymarks.insert(patch, mark);
    }
}

impl Transport {
    pub(crate) fn note_caravan(&mut self, legs: &[(u32, bool)], tick: u64) {
        let edges = self.road_net.edges.iter_mut();
        for edge in edges.filter(|e| legs.iter().any(|&(id, _)| id == e.id)) {
            edge.traffic = edge.traffic.saturating_add(road_net::CARAVAN_TRAFFIC);
            edge.last_used = tick;
        }
    }
}
