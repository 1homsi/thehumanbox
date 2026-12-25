use super::config::{
    season_growth, DAY_LENGTH, DEFAULT_MAX_POPULATION, MAX_POPULATION_LIMIT, MIN_POPULATION_LIMIT, SEASONS,
    SEASON_LENGTH,
};
use super::spatial::SpatialIndex;
use crate::hashing::FxHashMap;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::organism::animal::{Animal, AnimalKind};
use crate::organism::attributes::check_earned_attributes;
use crate::organism::columns::OrganismColumns;
use crate::organism::decision_bias::directive_aligns_action;
use crate::organism::organism::{Hot, Organism, DIRECTIONS};
use crate::physics::engine::PhysicsEngine;
use crate::sim::culture::Culture;
use crate::sim::divine::Divine;
use crate::sim::economy::Economy;
use crate::sim::farming::Farming;
use crate::sim::health::Health;
use crate::sim::nature::world_events::{
    end_drought, push_event, tick_drought, tick_heat_wave, tick_ice, tick_lava, tick_outbreak, tick_weather,
    tick_world_evolution,
};
use crate::sim::nature::Nature;
use crate::sim::pace::Pace;
use crate::sim::people::People;
pub(crate) use crate::sim::people::{courtship, growth, social};
use crate::sim::settlements::Settlements;
use crate::sim::transport::Transport;
use crate::sim::tribes::Tribes;
use crate::sim::war::War;
use crate::sim::wildlife::Wildlife;
use crate::sim::wire::Wire;
use crate::world::{
    grid::{TrailKind, WorldGrid, HEIGHT, WIDTH},
    tiles::Tile,
};
use rand::{RngExt, SeedableRng};
use rand_chacha::ChaCha8Rng;
use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

pub(crate) mod carried;
pub mod civ_tick;
pub(crate) mod helpers;
pub(crate) mod memory;
pub(crate) mod organism_tick;
pub(crate) mod tick;
pub(crate) mod types;
pub(crate) mod world;

pub use types::*;

pub(crate) use crate::sim::wildlife::carcasses::Carcass;
use helpers::*;
use memory::read_self_rss_kb_local;

/// The structure layer the last stream frame described, and the viewport window it covered
/// (`origin_x`, `origin_y`, `width`, `height`).
pub(crate) type StructureBase = ((i32, i32, usize, usize), Vec<[u16; 3]>);

/// Settlement snapshots and the tick they describe.
pub(crate) type SettlementSnapshotCache = (
    u64,
    std::sync::Arc<Vec<crate::sim::settlements::snapshots::SettlementSnapshot>>,
);

/// Headlines kept for the player.
pub(crate) const MAX_HEADLINES: usize = 80;

pub struct Simulation {
    pub grid: WorldGrid,
    pub physics: PhysicsEngine,
    pub organisms: Vec<Organism>,
    /// Hot fields packed beside [`Self::organisms`]. Same index, not saved.
    pub(crate) organism_columns: OrganismColumns,
    pub tick_count: u64,
    pub(crate) population_limit: usize,
    pub(crate) adaptive_population: bool,
    pub events: VecDeque<Event>,
    pub history: History,
    pub story_history: VecDeque<StoryEntry>,
    pub pending_memory_flushes: Vec<PendingMemoryFlush>,
    pub pop_history: VecDeque<[u64; 2]>,
    pub action_counts: HashMap<&'static str, u64>,
    pub decision_counts: HashMap<&'static str, u64>,
    pub workshop_hits: HashMap<&'static str, (u64, u64)>,
    pub milestones_achieved: HashSet<String>,
    pub headlines: VecDeque<(u64, String)>,
    pub current_era: String,
    pub sex_words: [String; 2],
    pub world_seed: u64,
    pub(crate) rng: ChaCha8Rng,
    pub last_immigration_tick: u64,
    pub wildlife: Wildlife,
    pub(crate) animals_about: Option<crate::sim::spatial::SpatialIndex>,
    pub nature: Nature,
    pub farming: Farming,
    pub settlements: Settlements,
    pub transport: Transport,
    pub economy: Economy,
    pub war: War,
    pub tribes: Tribes,
    pub culture: Culture,
    pub divine: Divine,
    pub health: Health,
    pub people: People,
    pub pace: Pace,
    pub wire: Wire,
}

impl Simulation {
    /// Adds a line to the headlines and drops the oldest ones past the limit.
    pub(crate) fn add_headline(&mut self, headline: (u64, String)) {
        self.headlines.push_back(headline);
        while self.headlines.len() > MAX_HEADLINES {
            self.headlines.pop_front();
        }
    }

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
            tick_count: 0,
            population_limit: DEFAULT_MAX_POPULATION,
            adaptive_population: false,
            events: VecDeque::new(),
            history: History::default(),
            story_history: VecDeque::new(),
            pending_memory_flushes: Vec::new(),
            pop_history: VecDeque::new(),
            action_counts: HashMap::default(),
            decision_counts: HashMap::default(),
            workshop_hits: HashMap::default(),
            milestones_achieved: HashSet::default(),
            headlines: VecDeque::new(),
            current_era: "genesis".to_string(),
            sex_words,
            world_seed: seed,
            rng,
            last_immigration_tick: 0,
            wildlife: Default::default(),
            animals_about: None,
            nature: Default::default(),
            farming: Default::default(),
            settlements: Default::default(),
            transport: Default::default(),
            economy: Default::default(),
            war: Default::default(),
            tribes: Default::default(),
            culture: Default::default(),
            divine: Default::default(),
            health: Default::default(),
            people: Default::default(),
            pace: Default::default(),
            wire: Default::default(),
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
            let used = crate::sim::people::growth::population_slots_used(&self.organisms);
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
