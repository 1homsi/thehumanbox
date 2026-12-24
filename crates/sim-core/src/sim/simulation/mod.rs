use super::config::{
    season_growth, DAY_LENGTH, DEFAULT_MAX_POPULATION, MAX_POPULATION_LIMIT, MIN_POPULATION_LIMIT, SEASONS,
    SEASON_LENGTH,
};
use super::spatial::SpatialIndex;
use super::world_events::{
    end_drought, push_event, tick_drought, tick_heat_wave, tick_ice, tick_lava, tick_outbreak, tick_weather,
    tick_world_evolution, DroughtState, WeatherState,
};
use super::{courtship, growth, social};
use crate::hashing::FxHashMap;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::organism::animal::{Animal, AnimalKind};
use crate::organism::attributes::check_earned_attributes;
use crate::organism::columns::OrganismColumns;
use crate::organism::decision_bias::directive_aligns_action;
use crate::organism::organism::{Hot, Organism, DIRECTIONS};
use crate::physics::engine::PhysicsEngine;
use crate::world::{
    grid::{TrailKind, WorldGrid, HEIGHT, WIDTH},
    tiles::Tile,
};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

/// Preserve population order while limiting lineage-wide reads to its members.
mod animals;
mod carcasses;
mod carried;
mod census;
pub mod era_branches;
mod flocks;
mod helpers;
mod herds;
pub(crate) mod infrastructure;
mod lineage;
mod living;
mod memory;
mod organism_tick;
pub(crate) mod pasture;
mod schools;
mod separation;
mod strategy;
mod swimming;
mod territory;
mod tick;
pub(crate) mod town_lod;
mod tribe_chronicle;
mod types;
pub(crate) mod wary_game;
pub mod waymarks;
mod wild_herds;
mod wolf_packs;
mod world;

pub use types::*;

pub(crate) use carcasses::Carcass;
use helpers::*;
use memory::read_self_rss_kb_local;

/// The structure layer the last stream frame described, and the viewport window it covered
/// (`origin_x`, `origin_y`, `width`, `height`).
pub(crate) type StructureBase = ((i32, i32, usize, usize), Vec<[u16; 3]>);

/// Settlement snapshots and the tick they describe.
pub(crate) type SettlementSnapshotCache = (
    u64,
    std::sync::Arc<Vec<crate::sim::civ::settlements::SettlementSnapshot>>,
);

pub struct Simulation {
    pub grid: WorldGrid,
    pub physics: PhysicsEngine,
    pub organisms: Vec<Organism>,
    /// Hot fields packed beside [`Self::organisms`]. Same index, not saved.
    pub(crate) organism_columns: OrganismColumns,
    pub animals: Vec<Animal>,
    /// How wary the game in each patch of land has grown of hunters (see `wary_game`).
    pub game_wariness: crate::hashing::FxHashMap<(i32, i32), f32>,
    /// The cairns standing, by patch of land (see `waymarks`).
    pub waymarks: crate::hashing::FxHashMap<(i32, i32), waymarks::Waymark>,
    pub waymark_tally: waymarks::WaymarkTally,
    pub gear_tally: crate::sim::agents::gear::GearTally,
    /// Where predators made kills, and what is left of the prey (see `carcasses`).
    pub carcasses: Vec<Carcass>,
    pub tick_count: u64,
    pub(crate) population_limit: usize,
    pub(crate) adaptive_population: bool,
    pub events: VecDeque<Event>,
    pub history: History,
    pub drought: DroughtState,
    pub weather: WeatherState,
    pub flood_tiles: Vec<(i32, i32, u64)>,
    /// The gods' wards over the land (see `civ::wards`).
    pub wards: Vec<super::civ::wards::Ward>,
    /// Poisoned ground a bomb left behind (see `world_events::fallout`).
    pub fallout: Vec<crate::sim::world_events::Fallout>,
    /// Today's smoke from industry (runtime; recomputed daily).
    pub(crate) smog: Vec<super::civ::smog::SmogSource>,
    /// Player-planted crops, orchards and saplings, keyed by tile index.
    pub plantings: std::collections::BTreeMap<u32, crate::sim::tech::plantings::Planting>,
    /// Prayers tribes send the player, and the faith answering them earns.
    pub prayers: crate::sim::civ::prayers::PrayerState,
    /// This winter is a hard one: colder, hungrier, sicker.
    pub hard_winter: bool,
    /// Autumn's forecast that the coming winter will be hard.
    pub hard_winter_ahead: bool,
    pub story_history: VecDeque<StoryEntry>,
    pub pending_memory_flushes: Vec<PendingMemoryFlush>,
    pub(crate) pending_learning: Vec<organism_tick::PendingLearn>,
    pub(crate) choosing_tribes: Option<HashMap<crate::intern::Sym, (usize, usize)>>,
    /// Where the animals are, while people choose and act. None the rest of the time.
    pub(crate) animals_about: Option<super::spatial::SpatialIndex>,
    pub(crate) library_tally: crate::sim::civ::society::library::LibraryTally,
    pub(crate) focus_points: Vec<(i32, i32, u64)>,
    pub lineage_names: HashMap<String, String>,
    pub lineage_strategies: HashMap<String, (String, u64)>,
    pub lineage_strategy_objectives: HashMap<String, StrategyObjective>,
    pub lineage_strategy_history: VecDeque<StrategyCampaignRecord>,
    pub(crate) lineage_elders: HashMap<String, String>,
    pub pop_history: VecDeque<[u64; 2]>,
    pub lineage_centroid_history: HashMap<String, VecDeque<[i32; 3]>>,
    /// Ancestral home per lineage - stamped the first time the
    /// lineage shows up in tick_lineage_centroids and never overwritten.
    /// Lets the client render an "where this lineage came from"
    /// overlay even after living members have wandered far away.
    /// Format: [home_x, home_y, radius_tiles]. Radius is fixed at 30
    /// tiles today; future work can derive it from the historical
    /// spread of centroids.
    pub lineage_homes: HashMap<String, [i32; 3]>,
    pub lineage_eras: HashMap<crate::intern::Sym, super::era::Era>,
    pub lineage_era_since: HashMap<crate::intern::Sym, u64>,
    pub(crate) infrastructure_loss_since: HashMap<crate::intern::Sym, u64>,
    pub(crate) recovery_ceiling: HashMap<crate::intern::Sym, crate::sim::era::Era>,
    pub(crate) labor: std::collections::BTreeMap<String, crate::sim::civ::society::livelihoods::Market>,
    pub(crate) historical_eras: HashMap<crate::intern::Sym, crate::sim::era::history::Progress>,
    pub lineage_branches: HashMap<crate::intern::Sym, era_branches::LineageBranch>,
    /// The highest generation born in each tribe, counted from 1 for the founders.
    pub lineage_generations_reached: HashMap<String, u32>,
    /// Unrest building in each tribe whose wealth gap is stark (civ/society/unrest.rs).
    pub lineage_unrest: HashMap<String, f32>,
    /// The hungry winter each tribe remembers (see `civ::society::hard_winters`).
    pub lineage_winter_memory: HashMap<String, crate::sim::civ::society::hard_winters::WinterMemory>,
    pub lineage_customs: std::collections::BTreeMap<String, crate::sim::agents::customs::Customs>,
    /// How weary of war each tribe is, and how many of its people have fallen.
    pub lineage_war_weariness: HashMap<String, crate::sim::civ::society::war_weariness::WarWeariness>,
    /// The craft each tribe is known for (see `civ::society::tribe_crafts`). Runtime only, worked out daily.
    pub lineage_crafts: HashMap<String, crate::organism::skills::Skill>,
    /// Whether `lineage_crafts` has been worked out since the world was made or loaded. Runtime only.
    pub lineage_crafts_ready: bool,
    /// Thefts, killings and punishments in each tribe (civ/society/crime.rs).
    pub lineage_crime: HashMap<String, crate::sim::civ::society::crime::CrimeTally>,
    pub(crate) lineage_aggregates: HashMap<crate::intern::Sym, LineageAggregate>,
    /// Current work shift, refreshed every construction beat. A worker's id
    /// survives population compaction. The target is a walkable site entrance.
    pub(crate) construction_shift: HashMap<crate::intern::Sym, (Option<u32>, (i32, i32))>,
    /// Short-lived requests rebuilt each town planning pass. No resources
    /// or land belong to these until the first worker is available.
    pub(crate) construction_queue: Vec<crate::sim::civ_tick::WorkRequest>,
    pub buildings: super::buildings::BuildingList,
    pub next_building_id: u32,
    pub governments: HashMap<String, super::government::Government>,
    pub religions: Vec<super::culture::Religion>,
    pub next_religion_id: u32,
    pub artworks: Vec<super::culture::Artwork>,
    pub next_artwork_id: u32,
    pub festivals: Vec<super::culture::Festival>,
    pub next_festival_id: u32,
    pub action_counts: HashMap<&'static str, u64>,
    pub decision_counts: HashMap<&'static str, u64>,
    /// Times someone learned a skill by watching kin or a friend work. Runtime only, for reports.
    pub lessons_watched: u64,
    pub workshop_hits: HashMap<&'static str, (u64, u64)>,
    pub last_witness_tick: u64,
    pub books: Vec<super::language_tech::Book>,
    pub next_book_id: u32,
    pub farms: Vec<super::agriculture::Farm>,
    pub next_farm_id: u32,
    pub vehicles: Vec<super::transportation::Vehicle>,
    pub next_vehicle_id: u32,
    /// The last land survey for ferries (see `tech/ferry.rs`); rebuilt every few hundred ticks, not saved.
    pub(crate) ferry_survey: crate::sim::tech::ferry::FerrySurvey,
    /// What the command in progress reported about itself (see `command/outcome.rs`). Runtime only.
    pub(crate) command_report: Option<crate::sim::command::outcome::Report>,
    /// The people queued at each ferry pier, and the passengers aboard (see `tech/ferry.rs`); not saved.
    pub(crate) ferry_queues: crate::sim::tech::ferry::FerryQueues,
    pub(crate) living: living::Living,
    pub battles: Vec<super::warfare::Battle>,
    pub next_battle_id: u32,
    pub treaties: Vec<super::warfare::Treaty>,
    pub outbreaks: Vec<super::medicine::Outbreak>,
    pub milestones_achieved: HashSet<String>,
    pub lineage_peak_pop: HashMap<String, u32>,
    /// Tribes the world has warned are on the brink (runtime; re-detected
    /// within one check after a load).
    pub(crate) tribe_peril: HashMap<String, super::civ::peril::Peril>,
    /// Each tribe's own history for its card (runtime, display only: not in the save).
    pub(crate) tribe_chronicle: tribe_chronicle::TribeChronicle,
    /// When each tribe last began a festival (runtime).
    pub(crate) festival_last: HashMap<String, u64>,
    /// The player's goals, difficulty and whether the world is lost (saved).
    pub goals: crate::sim::goals::GoalBook,
    /// Where each tribe gathers this evening (runtime; worked out at dusk).
    pub(crate) evening_places: std::collections::BTreeMap<String, (i32, i32)>,
    pub(crate) calm_towns: Option<town_lod::CalmMap>,
    pub(crate) lod_units: Vec<Option<u32>>,
    pub stride: u64,
    pub(crate) lod_steps: Vec<u64>,
    pub(crate) turn_dt: u64,
    pub lod: bool,
    pub(crate) followed: Option<String>,
    /// Local campuses by owner during school hours. Rebuilt after loading.
    pub(crate) school_places: std::collections::BTreeMap<crate::intern::Sym, Vec<(i32, i32)>>,
    /// The recently dead, newest last: who died and when (runtime).
    pub(crate) fallen: VecDeque<(String, u64)>,
    /// When each tribe last had someone raised from the dead (runtime).
    pub(crate) revive_cooldown: HashMap<String, u64>,
    /// When each tribe was last taught by the gods (runtime).
    pub(crate) teach_cooldown: HashMap<String, u64>,
    /// Where grown people died, waiting for a gravestone (runtime).
    pub(crate) grave_queue: Vec<(String, f32, f32)>,
    /// Where each tribe's cemetery lies (runtime; found again after a load).
    pub(crate) cemeteries: HashMap<String, (i32, i32)>,
    /// Each tribe's recent deaths and their causes, newest last (runtime).
    pub(crate) recent_deaths: HashMap<String, VecDeque<(u64, &'static str)>>,
    /// When each faith lost its last follower (runtime).
    pub(crate) faith_empty_since: HashMap<String, u64>,
    pub headlines: VecDeque<(u64, String)>,
    pub trades: VecDeque<super::civ::economy::Trade>,
    pub trade_routes: Vec<super::civ::trade_routes::TradeRoute>,
    pub caravans: Vec<super::civ::trade_routes::Caravan>,
    /// Roads villages have laid to their wells, fields and neighbouring villages (see `civ::land::village_roads`).
    pub village_roads: Vec<super::civ::land::village_roads::VillageRoad>,
    /// Railway lines between a tribe's stations, each with one train (see `tech/railways.rs`).
    pub rail_lines: Vec<super::tech::railways::RailLine>,
    pub rail_remnants: Vec<super::tech::networks::RailRemnant>,
    pub road_net: super::civ::land::road_net::RoadNet,
    pub land: super::civ::land::land_memory::LandMemory,
    pub waters: super::civ::land::waters::Waters,
    pub diplomacy: super::civ::society::diplomacy::Diplomacy,
    /// Harvests waiting at their fields for a village cart (see `civ::land::village_carts`).
    pub cart_grain: Vec<super::civ::land::village_carts::CartGrain>,
    /// Each town's plaza and streets (see `civ::civ_tick::town`).
    pub towns: Vec<super::civ::civ_tick::town::Town>,
    pub next_town_id: u32,
    pub world_mods: crate::sim::command::world_mods::WorldMods,
    pub next_trade_route_id: u32,
    pub next_caravan_id: u32,
    /// Coin a tribe has earned by selling goods to other tribes, by lineage (what the
    /// caravans paid its merchants and people). Read by the wealth view and the houses.
    pub trade_income: std::collections::BTreeMap<String, u64>,
    /// Goods a tribe has taken in exchange for its own before money (the Stone age trades
    /// in kind), by lineage. Counted in units of food.
    pub trade_barter: std::collections::BTreeMap<String, u64>,
    /// The land good each tribe is known for (a mining town, a salt town...), by lineage.
    pub specialties: std::collections::BTreeMap<String, String>,
    pub water_use: HashMap<(i32, i32), u32>,
    pub current_era: String,
    pub sex_words: [String; 2],
    pub world_seed: u64,
    pub(crate) next_animal_id: usize,
    /// Wild animals of each censused kind at the last census (not saved: a
    /// reload takes a fresh census before it announces anything).
    pub(crate) animal_census: Vec<u32>,
    /// How cropped the land is where wild animals graze.
    pub(crate) pasture: pasture::Pasture,
    /// Kinds with no wild pair left, and since when.
    pub(crate) wild_gone_since: FxHashMap<AnimalKind, u64>,
    pub(crate) rng: ChaCha8Rng,
    pub last_immigration_tick: u64,
    pub(crate) cached_tribal_relations: serde_json::Value,
    pub(crate) cached_lineage_sizes: serde_json::Value,
    pub(crate) slow_compute_tick: u64,
    /// Incremented whenever construction, ownership, damage, repair, or
    /// eviction changes a building so the wire can publish it immediately
    /// without shipping the entire building list on every hot frame.
    pub(crate) building_state_revision: u64,
    pub(crate) serialized_building_state_revision: u64,
    /// Bumped whenever a planting is added, removed or changes stage.
    pub(crate) planting_revision: u64,
    pub(crate) serialized_planting_revision: u64,
    /// The structure layer the last stream frame described, so a hot frame can send only what
    /// changed.
    pub(crate) serialized_structure: Option<StructureBase>,
    /// The tick of the last stream frame that carried the static grid layers (trails, fertility,
    /// hazard, roads), so they go out every `STATIC_LAYER_TICKS` whatever the emit cadence.
    pub(crate) serialized_static_tick: u64,
    /// The settlements as of the tick they were taken in (see `settlements::snapshots_this_tick`):
    /// the trade checks ask for them once per person and neighbour, and rebuilding them each time
    /// walked every person and building again.
    pub(crate) settlement_snapshots: std::sync::Mutex<Option<SettlementSnapshotCache>>,
    pub(crate) active_structure_tiles: HashSet<(i32, i32)>,
    pub(crate) field_fortifications: Vec<super::warfare::FieldFortification>,
    pub(crate) settlement_tiers: HashMap<String, u8>,
    // lineage_id → set of claimed tiles. Kept for serialisation, draw
    // overlays, and territory-size eviction logic.
    pub territory: HashMap<crate::intern::Sym, HashSet<(i32, i32)>>,
    // Inverse of `territory`: tile → most-recent-claimer lineage_id.
    // Avoids the O(L × T) scan of the forward map for per-org rival
    // lookups every tick. "Most recent wins" is fine for our attitude-
    // decay use - we just need *a* rival, not the full conflict set.
    pub(crate) tile_owner: HashMap<(i32, i32), crate::intern::Sym>,
    pub(crate) cached_territory: serde_json::Value,
    /// Distinct living homes, sorted by x then y, so a search for an empty
    /// founding site can reject a candidate without walking every person.
    /// Rebuilt when homes move.
    pub(crate) home_spots: Vec<(i32, i32)>,
    pub(crate) home_spots_ok: bool,
}

impl Simulation {
    pub fn new(seed: u64) -> Self {
        let mut sim = Self::on_grid(seed, WorldGrid::new(seed));
        sim.spawn_founders();
        sim.spawn_first_herds();
        sim
    }

    pub fn new_blank(seed: u64) -> Self {
        Self::on_grid(seed, WorldGrid::blank())
    }

    /// A year-one world whose tribes already speak apart. The usual `new`
    /// world is unchanged; this is only for a player who asks for a head start.
    pub fn new_head_start(seed: u64) -> Self {
        let mut sim = Self::new(seed);
        sim.plant_language_head_start();
        sim
    }

    fn on_grid(seed: u64, grid: WorldGrid) -> Self {
        let rng = ChaCha8Rng::seed_from_u64(seed);
        let mut physics = PhysicsEngine::new();
        physics.register_existing_fires(&grid);

        let sex_words = {
            use crate::organism::vocabulary::gen_phoneme_word;
            use rand::SeedableRng;
            let mut word_rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed.wrapping_add(0xc0ffee));
            let w0 = gen_phoneme_word(&mut word_rng);
            let mut w1 = gen_phoneme_word(&mut word_rng);
            while w1 == w0 {
                w1 = gen_phoneme_word(&mut word_rng);
            }
            [w0, w1]
        };

        Simulation {
            grid,
            physics,
            organisms: Vec::new(),
            organism_columns: OrganismColumns::new(),
            animals: Vec::new(),
            game_wariness: Default::default(),
            waymarks: Default::default(),
            waymark_tally: Default::default(),
            gear_tally: Default::default(),
            carcasses: Vec::new(),
            tick_count: 0,
            population_limit: DEFAULT_MAX_POPULATION,
            adaptive_population: false,
            events: VecDeque::new(),
            history: History::default(),
            drought: DroughtState::default(),
            weather: WeatherState::default(),
            flood_tiles: Vec::new(),
            wards: Vec::new(),
            fallout: Vec::new(),
            smog: Vec::new(),
            plantings: Default::default(),
            prayers: Default::default(),
            hard_winter: false,
            hard_winter_ahead: false,
            story_history: VecDeque::new(),
            pending_memory_flushes: Vec::new(),
            pending_learning: Vec::new(),
            choosing_tribes: None,
            animals_about: None,
            library_tally: Default::default(),
            focus_points: Vec::new(),
            lineage_names: HashMap::default(),
            lineage_strategies: HashMap::default(),
            lineage_strategy_objectives: HashMap::default(),
            lineage_strategy_history: VecDeque::new(),
            lineage_elders: HashMap::default(),
            pop_history: VecDeque::new(),
            lineage_centroid_history: HashMap::default(),
            lineage_homes: HashMap::default(),
            lineage_eras: HashMap::default(),
            lineage_era_since: HashMap::default(),
            infrastructure_loss_since: HashMap::default(),
            recovery_ceiling: HashMap::default(),
            labor: std::collections::BTreeMap::new(),
            historical_eras: HashMap::default(),
            lineage_branches: HashMap::default(),
            lineage_generations_reached: HashMap::default(),
            lineage_unrest: HashMap::default(),
            lineage_winter_memory: HashMap::default(),
            lineage_customs: Default::default(),
            lineage_war_weariness: HashMap::default(),
            lineage_crafts: HashMap::default(),
            lineage_crafts_ready: false,
            lineage_crime: HashMap::default(),
            lineage_aggregates: HashMap::default(),
            construction_shift: Default::default(),
            construction_queue: Vec::new(),
            buildings: Default::default(),
            next_building_id: 1,
            governments: HashMap::default(),
            religions: Vec::new(),
            next_religion_id: 1,
            artworks: Vec::new(),
            next_artwork_id: 1,
            festivals: Vec::new(),
            next_festival_id: 1,
            action_counts: HashMap::default(),
            decision_counts: HashMap::default(),
            lessons_watched: 0,
            workshop_hits: HashMap::default(),
            last_witness_tick: 0,
            books: Vec::new(),
            next_book_id: 1,
            farms: Vec::new(),
            next_farm_id: 1,
            vehicles: Vec::new(),
            next_vehicle_id: 1,
            ferry_survey: Default::default(),
            ferry_queues: Default::default(),
            living: Default::default(),
            command_report: None,
            battles: Vec::new(),
            next_battle_id: 1,
            treaties: Vec::new(),
            outbreaks: Vec::new(),
            milestones_achieved: HashSet::default(),
            lineage_peak_pop: HashMap::default(),
            tribe_peril: HashMap::default(),
            tribe_chronicle: Default::default(),
            festival_last: HashMap::default(),
            goals: Default::default(),
            evening_places: Default::default(),
            calm_towns: None,
            lod_units: Vec::new(),
            stride: 1,
            lod_steps: Vec::new(),
            turn_dt: 1,
            lod: true,
            followed: None,
            school_places: Default::default(),
            fallen: VecDeque::new(),
            revive_cooldown: HashMap::default(),
            teach_cooldown: HashMap::default(),
            grave_queue: Vec::new(),
            cemeteries: HashMap::default(),
            recent_deaths: HashMap::default(),
            faith_empty_since: HashMap::default(),
            headlines: VecDeque::new(),
            trades: VecDeque::new(),
            trade_routes: Vec::new(),
            village_roads: Vec::new(),
            rail_lines: Vec::new(),
            rail_remnants: Vec::new(),
            road_net: Default::default(),
            land: Default::default(),
            waters: Default::default(),
            diplomacy: Default::default(),
            cart_grain: Vec::new(),
            towns: Vec::new(),
            next_town_id: 1,
            world_mods: Default::default(),
            caravans: Vec::new(),
            next_trade_route_id: 1,
            next_caravan_id: 1,
            trade_income: Default::default(),
            trade_barter: Default::default(),
            specialties: Default::default(),
            water_use: HashMap::default(),
            current_era: "genesis".to_string(),
            sex_words,
            world_seed: seed,
            next_animal_id: 0,
            animal_census: Vec::new(),
            pasture: Default::default(),
            wild_gone_since: Default::default(),
            rng,
            last_immigration_tick: 0,
            cached_tribal_relations: serde_json::Value::Array(vec![]),
            cached_lineage_sizes: serde_json::Value::Array(vec![]),
            slow_compute_tick: 0,
            building_state_revision: 0,
            serialized_building_state_revision: 0,
            planting_revision: 0,
            serialized_planting_revision: 0,
            serialized_structure: None,
            serialized_static_tick: 0,
            settlement_snapshots: std::sync::Mutex::new(None),
            active_structure_tiles: HashSet::default(),
            field_fortifications: Vec::new(),
            settlement_tiers: HashMap::default(),
            territory: HashMap::default(),
            tile_owner: HashMap::default(),
            cached_territory: serde_json::Value::Null,
            home_spots: Vec::new(),
            home_spots_ok: false,
        }
    }

    /// Browser preference. Reconstruct the initial bracket from the loaded
    /// residents, then expand only in response to player additions, never births.
    pub fn use_adaptive_population(&mut self) {
        self.adaptive_population = true;
        self.population_limit = crate::sim::config::BROWSER_POPULATION;
        self.accommodate_arrivals();
    }

    pub(crate) fn accommodate_arrivals(&mut self) {
        if self.adaptive_population {
            let used = crate::sim::growth::population_slots_used(&self.organisms);
            if used > self.population_limit {
                self.population_limit = (used.div_ceil(500) * 500).min(MAX_POPULATION_LIMIT);
            }
        }
    }

    /// Sets the natural population ceiling for this runtime. Hosted
    /// worlds keep the conservative default; downloadable worlds can opt into
    /// a much larger long game without changing the save format.
    pub fn set_population_limit(&mut self, limit: usize) -> usize {
        self.adaptive_population = false;
        self.population_limit = limit.clamp(MIN_POPULATION_LIMIT, MAX_POPULATION_LIMIT);
        self.population_limit
    }

    pub fn population_limit(&self) -> usize {
        self.population_limit
    }
}

#[cfg(test)]
mod tests;
