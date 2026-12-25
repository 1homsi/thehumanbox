use crate::hashing::FxHashMap as HashMap;
use std::collections::VecDeque;

/// What a tribe is: its name, government, era, plans and past.
#[derive(Default)]
pub struct Tribes {
    pub crowns: Crowns,
    pub(crate) choosing_tribes: Option<HashMap<crate::intern::Sym, (usize, usize)>>,
    pub lineage_names: HashMap<String, String>,
    pub(crate) lineage_strategies: HashMap<String, (String, u64)>,
    pub(crate) lineage_strategy_objectives: HashMap<String, crate::sim::simulation::StrategyObjective>,
    pub(crate) lineage_strategy_history: VecDeque<crate::sim::simulation::StrategyCampaignRecord>,
    pub(crate) lineage_elders: HashMap<String, String>,
    pub(crate) lineage_centroid_history: HashMap<String, VecDeque<[i32; 3]>>,
    /// Ancestral home per lineage - stamped the first time the
    /// lineage shows up in tick_lineage_centroids and never overwritten.
    /// Lets the client render an "where this lineage came from"
    /// overlay even after living members have wandered far away.
    /// Format: [home_x, home_y, radius_tiles]. Radius is fixed at 30
    /// tiles today; future work can derive it from the historical
    /// spread of centroids.
    pub(crate) lineage_homes: HashMap<String, [i32; 3]>,
    pub lineage_eras: HashMap<crate::intern::Sym, crate::sim::tribes::eras::Era>,
    pub(crate) lineage_era_since: HashMap<crate::intern::Sym, u64>,
    pub(crate) infrastructure_loss_since: HashMap<crate::intern::Sym, u64>,
    pub(crate) recovery_ceiling: HashMap<crate::intern::Sym, crate::sim::tribes::eras::Era>,
    pub(crate) historical_eras: HashMap<crate::intern::Sym, crate::sim::tribes::eras::history::Progress>,
    pub(crate) lineage_branches: HashMap<crate::intern::Sym, crate::sim::tribes::era_branches::LineageBranch>,
    /// The highest generation born in each tribe, counted from 1 for the founders.
    pub(crate) lineage_generations_reached: HashMap<String, u32>,
    /// Unrest building in each tribe whose wealth gap is stark (civ/society/unrest.rs).
    pub lineage_unrest: HashMap<String, f32>,
    /// The hungry winter each tribe remembers (see `civ::society::hard_winters`).
    pub lineage_winter_memory: HashMap<String, crate::sim::tribes::hard_winters::WinterMemory>,
    pub lineage_customs: std::collections::BTreeMap<String, crate::sim::tribes::customs::Customs>,
    /// Thefts, killings and punishments in each tribe (civ/society/crime.rs).
    pub(crate) lineage_crime: HashMap<String, crate::sim::tribes::crime::CrimeTally>,
    pub(crate) lineage_aggregates: HashMap<crate::intern::Sym, crate::sim::simulation::LineageAggregate>,
    pub governments: HashMap<String, crate::sim::tribes::government::Government>,
    pub(crate) lineage_peak_pop: HashMap<String, u32>,
    /// Tribes the world has warned are on the brink (runtime; re-detected
    /// within one check after a load).
    pub(crate) tribe_peril: HashMap<String, crate::sim::divine::peril::Peril>,
    /// Each tribe's own history for its card (runtime, display only: not in the save).
    pub(crate) tribe_chronicle: crate::sim::tribes::tribe_chronicle::TribeChronicle,
    /// Each tribe's recent deaths and their causes, newest last (runtime).
    pub(crate) recent_deaths: HashMap<String, VecDeque<(u64, &'static str)>>,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Crowns {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub nations: Vec<super::nations::Nation>,
    pub next_nation_id: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub claims: Vec<crate::sim::tribes::rulers::Claim>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub marriages: Vec<crate::sim::tribes::rulers::RoyalMarriage>,
    #[serde(skip)]
    pub nation_of: std::collections::BTreeMap<String, u32>,
}

impl Tribes {
    pub(crate) fn retain_homes(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_homes.retain(|k, _| keep(k));
    }
}
