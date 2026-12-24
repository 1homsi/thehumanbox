/// Roads, rails, vehicles and the waymarks between places.
pub struct Transport {
    /// The cairns standing, by patch of land (see `waymarks`).
    pub waymarks: crate::hashing::FxHashMap<(i32, i32), crate::sim::transport::waymarks::Waymark>,
    pub waymark_tally: crate::sim::transport::waymarks::WaymarkTally,
    pub vehicles: Vec<crate::sim::transport::transportation::Vehicle>,
    pub(crate) next_vehicle_id: u32,
    /// The last land survey for ferries (see `tech/ferry.rs`); rebuilt every few hundred ticks, not saved.
    pub(crate) ferry_survey: crate::sim::transport::ferry::FerrySurvey,
    /// The people queued at each ferry pier, and the passengers aboard (see `tech/ferry.rs`); not saved.
    pub(crate) ferry_queues: crate::sim::transport::ferry::FerryQueues,
    /// Roads villages have laid to their wells, fields and neighbouring villages (see `civ::land::village_roads`).
    pub village_roads: Vec<crate::sim::transport::village_roads::VillageRoad>,
    /// Railway lines between a tribe's stations, each with one train (see `tech/railways.rs`).
    pub rail_lines: Vec<crate::sim::transport::railways::RailLine>,
    pub(crate) rail_remnants: Vec<crate::sim::transport::networks::RailRemnant>,
    pub road_net: crate::sim::transport::road_net::RoadNet,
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
        }
    }
}
