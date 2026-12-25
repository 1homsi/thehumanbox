use crate::hashing::FxHashMap as HashMap;
use crate::hashing::FxHashSet as HashSet;

/// Buildings, building sites, towns and the claims on the ground they stand on.
pub struct Settlements {
    /// Current work shift, refreshed every construction beat. A worker's id
    /// survives population compaction. The target is a walkable site entrance.
    pub(super) construction_shift: HashMap<crate::intern::Sym, (Option<u32>, (i32, i32))>,
    /// Short-lived requests rebuilt each town planning pass. No resources
    /// or land belong to these until the first worker is available.
    pub(super) construction_queue: Vec<super::construction::WorkRequest>,
    pub(super) buildings: super::buildings::BuildingList,
    pub(super) next_building_id: u32,
    /// Each town's plaza and streets (see `civ::civ_tick::town`).
    pub(super) towns: Vec<super::town::Town>,
    pub(super) next_town_id: u32,
    /// People on their way from one town to another.
    pub(super) migrations: Vec<super::migration::Migration>,
    pub(super) next_migration: u32,
    pub(super) migration_stats: super::migration::MigrationStats,
    /// Incremented whenever construction, ownership, damage, repair, or
    /// eviction changes a building so the wire can publish it immediately
    /// without shipping the entire building list on every hot frame.
    pub(super) building_state_revision: u64,
    /// The settlements as of the tick they were taken in (see `settlements::snapshots_this_tick`):
    /// the trade checks ask for them once per person and neighbour, and rebuilding them each time
    /// walked every person and building again.
    pub(super) settlement_snapshots:
        std::sync::Mutex<Option<(u64, std::sync::Arc<Vec<super::snapshots::SettlementSnapshot>>)>>,
    pub(super) active_structure_tiles: HashSet<(i32, i32)>,
    pub(super) settlement_tiers: HashMap<String, u8>,
    // lineage_id → set of claimed tiles. Kept for serialisation, draw
    // overlays, and territory-size eviction logic.
    pub(super) territory: HashMap<crate::intern::Sym, HashSet<(i32, i32)>>,
    // Inverse of `territory`: tile → most-recent-claimer lineage_id.
    // Avoids the O(L × T) scan of the forward map for per-org rival
    // lookups every tick. "Most recent wins" is fine for our attitude-
    // decay use - we just need *a* rival, not the full conflict set.
    pub(super) tile_owner: HashMap<(i32, i32), crate::intern::Sym>,
}

impl Settlements {
    pub fn construction_shift(&self) -> &HashMap<crate::intern::Sym, (Option<u32>, (i32, i32))> {
        &self.construction_shift
    }
    pub fn construction_shift_mut(&mut self) -> &mut HashMap<crate::intern::Sym, (Option<u32>, (i32, i32))> {
        &mut self.construction_shift
    }
    pub fn buildings(&self) -> &super::buildings::BuildingList {
        &self.buildings
    }
    pub fn buildings_mut(&mut self) -> &mut super::buildings::BuildingList {
        &mut self.buildings
    }
    pub fn next_building_id(&self) -> u32 {
        self.next_building_id
    }
    pub fn next_building_id_mut(&mut self) -> &mut u32 {
        &mut self.next_building_id
    }
    pub fn towns(&self) -> &Vec<super::town::Town> {
        &self.towns
    }
    pub fn towns_mut(&mut self) -> &mut Vec<super::town::Town> {
        &mut self.towns
    }
    pub fn next_town_id(&self) -> u32 {
        self.next_town_id
    }
    pub fn next_town_id_mut(&mut self) -> &mut u32 {
        &mut self.next_town_id
    }
    pub fn migrations(&self) -> &Vec<super::migration::Migration> {
        &self.migrations
    }
    pub fn migrations_mut(&mut self) -> &mut Vec<super::migration::Migration> {
        &mut self.migrations
    }
    pub fn next_migration(&self) -> u32 {
        self.next_migration
    }
    pub fn next_migration_mut(&mut self) -> &mut u32 {
        &mut self.next_migration
    }
    pub fn migration_stats(&self) -> &super::migration::MigrationStats {
        &self.migration_stats
    }
    pub fn migration_stats_mut(&mut self) -> &mut super::migration::MigrationStats {
        &mut self.migration_stats
    }
    pub fn building_state_revision(&self) -> u64 {
        self.building_state_revision
    }
    pub fn building_state_revision_mut(&mut self) -> &mut u64 {
        &mut self.building_state_revision
    }
    pub fn active_structure_tiles(&self) -> &HashSet<(i32, i32)> {
        &self.active_structure_tiles
    }
    pub fn active_structure_tiles_mut(&mut self) -> &mut HashSet<(i32, i32)> {
        &mut self.active_structure_tiles
    }
    pub fn settlement_tiers(&self) -> &HashMap<String, u8> {
        &self.settlement_tiers
    }
    pub fn settlement_tiers_mut(&mut self) -> &mut HashMap<String, u8> {
        &mut self.settlement_tiers
    }
    pub fn territory(&self) -> &HashMap<crate::intern::Sym, HashSet<(i32, i32)>> {
        &self.territory
    }
    pub fn territory_mut(&mut self) -> &mut HashMap<crate::intern::Sym, HashSet<(i32, i32)>> {
        &mut self.territory
    }
    pub fn tile_owner(&self) -> &HashMap<(i32, i32), crate::intern::Sym> {
        &self.tile_owner
    }
    pub fn tile_owner_mut(&mut self) -> &mut HashMap<(i32, i32), crate::intern::Sym> {
        &mut self.tile_owner
    }
    /// Marks the buildings as changed, so the next frame sends them.
    pub(crate) fn buildings_changed(&mut self) {
        self.building_state_revision = self.building_state_revision.wrapping_add(1);
    }
}

/// What a save holds of the settlements.
pub(crate) struct Saved {
    pub active_structure_tiles: HashSet<(i32, i32)>,
    pub settlement_tiers: HashMap<String, u8>,
    pub territory: HashMap<crate::intern::Sym, HashSet<(i32, i32)>>,
    pub buildings: super::buildings::BuildingList,
    pub next_building_id: u32,
    pub towns: Vec<super::town::Town>,
    pub next_town_id: u32,
    pub migrations: Vec<super::migration::Migration>,
    pub next_migration: u32,
}

impl Settlements {
    pub(crate) fn from_saved(saved: Saved) -> Self {
        Self {
            active_structure_tiles: saved.active_structure_tiles,
            settlement_tiers: saved.settlement_tiers,
            territory: saved.territory,
            building_state_revision: 1,
            buildings: saved.buildings,
            next_building_id: saved.next_building_id,
            towns: saved.towns,
            next_town_id: saved.next_town_id,
            migrations: saved.migrations,
            next_migration: saved.next_migration,
            ..Default::default()
        }
    }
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
            migrations: Vec::new(),
            next_migration: 0,
            migration_stats: Default::default(),
            building_state_revision: 0,
            settlement_snapshots: std::sync::Mutex::new(None),
            active_structure_tiles: HashSet::default(),
            settlement_tiers: HashMap::default(),
            territory: HashMap::default(),
            tile_owner: HashMap::default(),
        }
    }
}
