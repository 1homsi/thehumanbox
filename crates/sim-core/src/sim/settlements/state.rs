use crate::hashing::FxHashMap as HashMap;
use crate::hashing::FxHashSet as HashSet;

/// Buildings, building sites, towns and the claims on the ground they stand on.
pub struct Settlements {
    /// Current work shift, refreshed every construction beat. A worker's id
    /// survives population compaction. The target is a walkable site entrance.
    pub(crate) construction_shift: HashMap<crate::intern::Sym, (Option<u32>, (i32, i32))>,
    /// Short-lived requests rebuilt each town planning pass. No resources
    /// or land belong to these until the first worker is available.
    pub(crate) construction_queue: Vec<crate::sim::simulation::civ_tick::WorkRequest>,
    pub buildings: crate::sim::settlements::buildings::BuildingList,
    pub next_building_id: u32,
    /// Each town's plaza and streets (see `civ::civ_tick::town`).
    pub towns: Vec<crate::sim::settlements::town::Town>,
    pub(crate) next_town_id: u32,
    /// Incremented whenever construction, ownership, damage, repair, or
    /// eviction changes a building so the wire can publish it immediately
    /// without shipping the entire building list on every hot frame.
    pub(crate) building_state_revision: u64,
    /// The settlements as of the tick they were taken in (see `settlements::snapshots_this_tick`):
    /// the trade checks ask for them once per person and neighbour, and rebuilding them each time
    /// walked every person and building again.
    pub(crate) settlement_snapshots:
        std::sync::Mutex<Option<crate::sim::simulation::SettlementSnapshotCache>>,
    pub(crate) active_structure_tiles: HashSet<(i32, i32)>,
    pub(crate) settlement_tiers: HashMap<String, u8>,
    // lineage_id → set of claimed tiles. Kept for serialisation, draw
    // overlays, and territory-size eviction logic.
    pub(crate) territory: HashMap<crate::intern::Sym, HashSet<(i32, i32)>>,
    // Inverse of `territory`: tile → most-recent-claimer lineage_id.
    // Avoids the O(L × T) scan of the forward map for per-org rival
    // lookups every tick. "Most recent wins" is fine for our attitude-
    // decay use - we just need *a* rival, not the full conflict set.
    pub(crate) tile_owner: HashMap<(i32, i32), crate::intern::Sym>,
    /// Distinct living homes, sorted by x then y, so a search for an empty
    /// founding site can reject a candidate without walking every person.
    /// Rebuilt when homes move.
    pub(crate) home_spots: Vec<(i32, i32)>,
    pub(crate) home_spots_ok: bool,
}

impl Default for Settlements {
    fn default() -> Self {
        Self {
            construction_shift: Default::default(),
            construction_queue: Vec::new(),
            buildings: Default::default(),
            next_building_id: 1,
            towns: Vec::new(),
            next_town_id: 1,
            building_state_revision: 0,
            settlement_snapshots: std::sync::Mutex::new(None),
            active_structure_tiles: HashSet::default(),
            settlement_tiers: HashMap::default(),
            territory: HashMap::default(),
            tile_owner: HashMap::default(),
            home_spots: Vec::new(),
            home_spots_ok: false,
        }
    }
}
