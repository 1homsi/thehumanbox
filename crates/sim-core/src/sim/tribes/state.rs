use crate::hashing::FxHashMap as HashMap;
use std::collections::VecDeque;

/// What a tribe is: its name, government, era, plans and past.
#[derive(Default)]
pub struct Tribes {
    crowns: Crowns,
    choosing_tribes: Option<HashMap<crate::intern::Sym, (usize, usize)>>,
    lineage_names: HashMap<String, String>,
    lineage_strategies: HashMap<String, (String, u64)>,
    lineage_strategy_objectives: HashMap<String, StrategyObjective>,
    lineage_strategy_history: VecDeque<StrategyCampaignRecord>,
    lineage_elders: HashMap<String, String>,
    lineage_centroid_history: HashMap<String, VecDeque<[i32; 3]>>,
    /// Ancestral home per lineage - stamped the first time the
    /// lineage shows up in tick_lineage_centroids and never overwritten.
    /// Lets the client render an "where this lineage came from"
    /// overlay even after living members have wandered far away.
    /// Format: [home_x, home_y, radius_tiles]. Radius is fixed at 30
    /// tiles today; future work can derive it from the historical
    /// spread of centroids.
    lineage_homes: HashMap<String, [i32; 3]>,
    lineage_eras: HashMap<crate::intern::Sym, self::eras::Era>,
    lineage_era_since: HashMap<crate::intern::Sym, u64>,
    infrastructure_loss_since: HashMap<crate::intern::Sym, u64>,
    recovery_ceiling: HashMap<crate::intern::Sym, self::eras::Era>,
    historical_eras: HashMap<crate::intern::Sym, self::eras::history::Progress>,
    lineage_branches: HashMap<crate::intern::Sym, self::era_branches::LineageBranch>,
    /// The highest generation born in each tribe, counted from 1 for the founders.
    lineage_generations_reached: HashMap<String, u32>,
    /// Unrest building in each tribe whose wealth gap is stark (civ/society/unrest.rs).
    lineage_unrest: HashMap<String, f32>,
    /// The hungry winter each tribe remembers (see `civ::society::hard_winters`).
    lineage_winter_memory: HashMap<String, self::hard_winters::WinterMemory>,
    lineage_customs: std::collections::BTreeMap<String, self::customs::Customs>,
    /// Thefts, killings and punishments in each tribe (civ/society/crime.rs).
    lineage_crime: HashMap<String, self::crime::CrimeTally>,
    lineage_aggregates: HashMap<crate::intern::Sym, LineageAggregate>,
    governments: HashMap<String, self::government::Government>,
    lineage_peak_pop: HashMap<String, u32>,
    /// Each tribe's own history for its card (runtime, display only: not in the save).
    tribe_chronicle: self::tribe_chronicle::TribeChronicle,
}

#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Crowns {
    #[serde(skip_serializing_if = "Vec::is_empty")]
    nations: Vec<nations::Nation>,
    next_nation_id: u32,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    claims: Vec<self::rulers::Claim>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    marriages: Vec<self::rulers::RoyalMarriage>,
    #[serde(skip)]
    nation_of: std::collections::BTreeMap<String, u32>,
}

#[path = "crime.rs"]
pub mod crime;
#[path = "customs.rs"]
pub mod customs;
#[path = "customs_summary.rs"]
pub mod customs_summary;
#[path = "era_branches.rs"]
pub mod era_branches;
#[path = "eras/mod.rs"]
pub mod eras;
#[path = "government.rs"]
pub mod government;
#[path = "hard_winters.rs"]
pub mod hard_winters;
#[path = "lineage.rs"]
pub(crate) mod lineage;
#[path = "milestones.rs"]
pub(crate) mod milestones;
#[path = "nations.rs"]
pub mod nations;
#[path = "politics.rs"]
pub(crate) mod politics;
#[path = "rulers.rs"]
pub mod rulers;
#[path = "standing_json.rs"]
pub mod standing_json;
#[path = "strategy.rs"]
pub(crate) mod strategy;
#[path = "tribe_chronicle.rs"]
pub(crate) mod tribe_chronicle;
#[path = "unrest.rs"]
pub mod unrest;
#[path = "world_milestones.rs"]
pub mod world_milestones;

#[path = "records.rs"]
mod records;
pub use records::*;
#[path = "ports.rs"]
pub(crate) mod ports;
pub(crate) struct SavedTribes {
    pub crowns: Crowns,
    pub lineage_strategies: HashMap<String, (String, u64)>,
    pub lineage_strategy_objectives: HashMap<String, StrategyObjective>,
    pub lineage_strategy_history: VecDeque<StrategyCampaignRecord>,
    pub lineage_elders: HashMap<String, String>,
    pub lineage_centroid_history: HashMap<String, VecDeque<[i32; 3]>>,
    pub lineage_homes: HashMap<String, [i32; 3]>,
    pub infrastructure_loss_since: HashMap<crate::intern::Sym, u64>,
    pub recovery_ceiling: HashMap<crate::intern::Sym, self::eras::Era>,
    pub historical_eras: HashMap<crate::intern::Sym, self::eras::history::Progress>,
    pub lineage_era_since: HashMap<crate::intern::Sym, u64>,
    pub lineage_branches: HashMap<crate::intern::Sym, self::era_branches::LineageBranch>,
    pub lineage_eras: HashMap<crate::intern::Sym, self::eras::Era>,
    pub lineage_generations_reached: HashMap<String, u32>,
    pub lineage_unrest: HashMap<String, f32>,
    pub lineage_winter_memory: HashMap<String, self::hard_winters::WinterMemory>,
    pub lineage_customs: std::collections::BTreeMap<String, self::customs::Customs>,
    pub lineage_crime: HashMap<String, self::crime::CrimeTally>,
    pub lineage_names: HashMap<String, String>,
    pub governments: HashMap<String, self::government::Government>,
    pub lineage_peak_pop: HashMap<String, u32>,
}
impl Tribes {
    pub(crate) fn restore(saved: SavedTribes) -> Self {
        Self {
            crowns: saved.crowns,
            lineage_strategies: saved.lineage_strategies,
            lineage_strategy_objectives: saved.lineage_strategy_objectives,
            lineage_strategy_history: saved.lineage_strategy_history,
            lineage_elders: saved.lineage_elders,
            lineage_centroid_history: saved.lineage_centroid_history,
            lineage_homes: saved.lineage_homes,
            infrastructure_loss_since: saved.infrastructure_loss_since,
            recovery_ceiling: saved.recovery_ceiling,
            historical_eras: saved.historical_eras,
            lineage_era_since: saved.lineage_era_since,
            lineage_branches: saved.lineage_branches,
            lineage_eras: saved.lineage_eras,
            lineage_generations_reached: saved.lineage_generations_reached,
            lineage_unrest: saved.lineage_unrest,
            lineage_winter_memory: saved.lineage_winter_memory,
            lineage_customs: saved.lineage_customs,
            lineage_crime: saved.lineage_crime,
            lineage_names: saved.lineage_names,
            governments: saved.governments,
            lineage_peak_pop: saved.lineage_peak_pop,
            ..Default::default()
        }
    }
    pub(crate) fn repair_plans(
        &mut self,
        loaded_tick: u64,
        living_lineages: &crate::hashing::FxHashSet<String>,
    ) -> Vec<(String, String, u64)> {
        self.lineage_strategies
            .retain(|lineage_id, (strategy, expires_tick)| {
                matches!(
                    strategy.as_str(),
                    "hunt" | "explore" | "settle" | "trade" | "defend"
                ) && *expires_tick > loaded_tick
                    && living_lineages.contains(lineage_id)
            });
        let legacy_objectives: Vec<(String, String, u64)> = self
            .lineage_strategies
            .iter()
            .filter(|(lineage_id, (strategy, _))| {
                self.lineage_strategy_objectives
                    .get(*lineage_id)
                    .is_none_or(|objective| objective.strategy != strategy.as_str() || objective.target == 0)
            })
            .map(|(lineage_id, (strategy, expires_tick))| {
                (lineage_id.clone(), strategy.clone(), *expires_tick)
            })
            .collect();
        for (lineage_id, objective) in self.lineage_strategy_objectives.iter_mut() {
            objective.target = objective.target.max(1);
            objective.progress = objective.progress.min(objective.target);
            if objective.completed_tick.is_some() && objective.failed_tick.is_some() {
                if objective.completed_tick <= objective.failed_tick {
                    objective.failed_tick = None;
                } else {
                    objective.completed_tick = None;
                }
            }
            if let Some((strategy, expires_tick)) = self.lineage_strategies.get(lineage_id) {
                if objective.strategy == *strategy && objective.target > 0 {
                    objective.expires_tick = *expires_tick;
                }
            }
        }
        legacy_objectives
    }
    pub(crate) fn name_tribe(&mut self, tribe: String, value: String) {
        self.lineage_names.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn record_peak(&mut self, tribe: String, value: u32) {
        self.lineage_peak_pop.insert(tribe, value);
    }
    pub(crate) fn appoint_elder(&mut self, tribe: String, value: String) {
        self.lineage_elders.insert(tribe, value);
    }
    pub(crate) fn record_generation(&mut self, tribe: String, value: u32) {
        self.lineage_generations_reached.insert(tribe, value);
    }
    pub(crate) fn plan(&mut self, tribe: String, value: (String, u64)) {
        self.lineage_strategies.insert(tribe, value);
    }
    pub fn enter_era(&mut self, tribe: crate::intern::Sym, value: self::eras::Era) {
        self.lineage_eras.insert(tribe, value);
    }
    pub(crate) fn date_era(&mut self, tribe: crate::intern::Sym, value: u64) {
        self.lineage_era_since.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn settle(&mut self, tribe: String, value: [i32; 3]) {
        self.lineage_homes.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn establish(&mut self, tribe: String, value: self::government::Government) {
        self.governments.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn adopt_branch(
        &mut self,
        tribe: crate::intern::Sym,
        value: self::era_branches::LineageBranch,
    ) {
        self.lineage_branches.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn set_objective(&mut self, tribe: String, value: StrategyObjective) {
        self.lineage_strategy_objectives.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn remember_winter(&mut self, tribe: String, value: self::hard_winters::WinterMemory) {
        self.lineage_winter_memory.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn record_ceiling(&mut self, tribe: crate::intern::Sym, value: self::eras::Era) {
        self.recovery_ceiling.insert(tribe, value);
    }
    #[cfg(test)]
    pub(crate) fn govern(&mut self, lid: &str) -> Option<&mut government::Government> {
        self.governments.get_mut(lid)
    }
    pub(crate) fn prepare_chiefdom(&mut self, lid: &str, tick: u64) -> bool {
        use government::{Government, GovernmentKind};
        let g = self
            .governments
            .entry(lid.to_string())
            .or_insert_with(|| Government::new(lid.to_string(), GovernmentKind::Tribal, tick));
        if g.kind.leader_count() != 0 {
            return false;
        }
        g.transition_to(GovernmentKind::Chiefdom, tick);
        true
    }
    pub(crate) fn crown(&mut self, lid: &str, id: String) -> Option<Option<String>> {
        Some(self.governments.get_mut(lid)?.leader_id.replace(id))
    }
    pub(crate) fn spend(&mut self, lid: &str, amount: u64) {
        self.governments.get_mut(lid).unwrap().treasury -= amount;
    }
    pub(crate) fn levy(&mut self, lid: &str, rate: f32, cycle: u64) {
        let g = self.governments.get_mut(lid).unwrap();
        g.tax_rate = rate;
        g.last_levy_cycle = Some(cycle);
    }
    pub(crate) fn enlist(&mut self, lid: &str) {
        self.governments.get_mut(lid).unwrap().conscription = true;
    }
    pub(crate) fn enact(&mut self, lid: &str, law: government::Law) {
        let g = self.governments.get_mut(lid).unwrap();
        if law.kind == government::LawKind::MilitaryService {
            g.conscription = true;
        }
        g.laws.push(law);
    }
    pub(crate) fn ease_taxes(&mut self) {
        for g in self.governments.values_mut() {
            g.ease_tax_rate(1);
        }
    }
    pub(crate) fn withhold(&mut self, lid: &str, amount: u64) {
        if let Some(g) = self.governments.get_mut(lid) {
            g.tax_receipts_pending = g.tax_receipts_pending.saturating_add(amount);
        }
    }
    pub(crate) fn collect_taxes(&mut self, lid: &str) -> u64 {
        self.governments
            .get_mut(lid)
            .map_or(0, government::Government::remit_taxes)
    }
    pub(crate) fn remit_all_taxes(&mut self) {
        for g in self.governments.values_mut() {
            g.remit_taxes();
        }
    }
    pub(crate) fn pay_from_treasury(&mut self, lid: &str, coins: u64) {
        if let Some(g) = self.governments.get_mut(lid) {
            g.treasury = g.treasury.saturating_sub(coins);
        }
    }
    pub(crate) fn keep_army(&mut self, lid: &str, keep: bool) {
        if let Some(g) = self.governments.get_mut(lid) {
            g.conscription = keep;
        }
    }
    pub(crate) fn forget_peak(&mut self, lid: &str) {
        self.lineage_peak_pop.swap_remove(lid);
    }
    pub(crate) fn clear_elders(&mut self) {
        self.lineage_elders.clear();
    }
    pub(crate) fn retire_campaign(&mut self) {
        self.lineage_strategy_history.pop_front();
    }
    pub(crate) fn abandon_objective(&mut self, lid: &str) {
        self.lineage_strategy_objectives.swap_remove(lid);
    }
    pub(crate) fn count_farms(&mut self, census: Option<HashMap<crate::intern::Sym, (usize, usize)>>) {
        self.choosing_tribes = census;
    }
    pub(crate) fn retain_names(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_names.retain(|k, _| keep(k));
    }
    pub(crate) fn retain_strategies(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_strategies.retain(|k, _| keep(k));
    }
    pub(crate) fn retain_objectives(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_strategy_objectives.retain(|k, _| keep(k));
    }
    pub(crate) fn retain_centroids(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_centroid_history.retain(|k, _| keep(k));
    }
    pub(crate) fn retain_elders(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_elders.retain(|k, _| keep(k));
    }
    pub(crate) fn retain_homes(&mut self, mut keep: impl FnMut(&String) -> bool) {
        self.lineage_homes.retain(|k, _| keep(k));
    }
    pub fn crowns(&self) -> &Crowns {
        &self.crowns
    }
    pub fn farm_census(&self) -> &Option<HashMap<crate::intern::Sym, (usize, usize)>> {
        &self.choosing_tribes
    }
    pub fn names(&self) -> &HashMap<String, String> {
        &self.lineage_names
    }
    pub fn strategies(&self) -> &HashMap<String, (String, u64)> {
        &self.lineage_strategies
    }
    pub fn objectives(&self) -> &HashMap<String, StrategyObjective> {
        &self.lineage_strategy_objectives
    }
    pub fn campaigns(&self) -> &VecDeque<StrategyCampaignRecord> {
        &self.lineage_strategy_history
    }
    pub fn elders(&self) -> &HashMap<String, String> {
        &self.lineage_elders
    }
    pub fn centroids(&self) -> &HashMap<String, VecDeque<[i32; 3]>> {
        &self.lineage_centroid_history
    }
    pub fn homes(&self) -> &HashMap<String, [i32; 3]> {
        &self.lineage_homes
    }
    pub fn eras(&self) -> &HashMap<crate::intern::Sym, self::eras::Era> {
        &self.lineage_eras
    }
    pub fn era_starts(&self) -> &HashMap<crate::intern::Sym, u64> {
        &self.lineage_era_since
    }
    pub fn infrastructure_loss_since(&self) -> &HashMap<crate::intern::Sym, u64> {
        &self.infrastructure_loss_since
    }
    pub fn recovery_ceiling(&self) -> &HashMap<crate::intern::Sym, self::eras::Era> {
        &self.recovery_ceiling
    }
    pub fn historical_eras(&self) -> &HashMap<crate::intern::Sym, self::eras::history::Progress> {
        &self.historical_eras
    }
    pub fn branches(&self) -> &HashMap<crate::intern::Sym, self::era_branches::LineageBranch> {
        &self.lineage_branches
    }
    pub fn generations(&self) -> &HashMap<String, u32> {
        &self.lineage_generations_reached
    }
    pub fn unrest(&self) -> &HashMap<String, f32> {
        &self.lineage_unrest
    }
    pub fn winters(&self) -> &HashMap<String, self::hard_winters::WinterMemory> {
        &self.lineage_winter_memory
    }
    pub fn customs(&self) -> &std::collections::BTreeMap<String, self::customs::Customs> {
        &self.lineage_customs
    }
    pub fn crime(&self) -> &HashMap<String, self::crime::CrimeTally> {
        &self.lineage_crime
    }
    pub(crate) fn census(&self) -> &HashMap<crate::intern::Sym, LineageAggregate> {
        &self.lineage_aggregates
    }
    pub fn governments(&self) -> &HashMap<String, self::government::Government> {
        &self.governments
    }
    pub fn peaks(&self) -> &HashMap<String, u32> {
        &self.lineage_peak_pop
    }
    pub(crate) fn chronicle(&self) -> &self::tribe_chronicle::TribeChronicle {
        &self.tribe_chronicle
    }
    #[cfg(test)]
    pub(crate) fn set_crowns(&mut self, crowns: Crowns) {
        self.crowns = crowns;
    }
}
impl Crowns {
    pub fn nations(&self) -> &[nations::Nation] {
        &self.nations
    }
    pub fn claims(&self) -> &[rulers::Claim] {
        &self.claims
    }
    pub fn marriages(&self) -> &[rulers::RoyalMarriage] {
        &self.marriages
    }
    pub fn next_id(&self) -> u32 {
        self.next_nation_id
    }
    pub fn membership(&self) -> &std::collections::BTreeMap<String, u32> {
        &self.nation_of
    }
    pub(crate) fn restore(
        nations: Vec<nations::Nation>,
        next_nation_id: u32,
        claims: Vec<rulers::Claim>,
        marriages: Vec<rulers::RoyalMarriage>,
    ) -> Self {
        Self {
            nations,
            next_nation_id,
            claims,
            marriages,
            ..Default::default()
        }
    }
}
impl Tribes {
    #[cfg(test)]
    pub(crate) fn seed_crowns(&mut self) -> &mut Crowns {
        &mut self.crowns
    }
    #[cfg(test)]
    pub(crate) fn seed_governments(&mut self) -> &mut HashMap<String, self::government::Government> {
        &mut self.governments
    }
    #[cfg(test)]
    pub(crate) fn seed_historical_eras(
        &mut self,
    ) -> &mut HashMap<crate::intern::Sym, self::eras::history::Progress> {
        &mut self.historical_eras
    }
    #[cfg(test)]
    pub(crate) fn seed_census(&mut self) -> &mut HashMap<crate::intern::Sym, LineageAggregate> {
        &mut self.lineage_aggregates
    }
    #[cfg(test)]
    pub(crate) fn seed_era_starts(&mut self) -> &mut HashMap<crate::intern::Sym, u64> {
        &mut self.lineage_era_since
    }
    #[cfg(test)]
    pub(crate) fn seed_eras(&mut self) -> &mut HashMap<crate::intern::Sym, self::eras::Era> {
        &mut self.lineage_eras
    }
    #[cfg(test)]
    pub(crate) fn seed_homes(&mut self) -> &mut HashMap<String, [i32; 3]> {
        &mut self.lineage_homes
    }
    #[cfg(test)]
    pub(crate) fn seed_names(&mut self) -> &mut HashMap<String, String> {
        &mut self.lineage_names
    }
    #[cfg(test)]
    pub(crate) fn seed_campaigns(&mut self) -> &mut VecDeque<StrategyCampaignRecord> {
        &mut self.lineage_strategy_history
    }
    #[cfg(test)]
    pub(crate) fn seed_objectives(&mut self) -> &mut HashMap<String, StrategyObjective> {
        &mut self.lineage_strategy_objectives
    }
    #[cfg(test)]
    pub(crate) fn seed_winters(&mut self) -> &mut HashMap<String, self::hard_winters::WinterMemory> {
        &mut self.lineage_winter_memory
    }
}

#[cfg(test)]
impl Crowns {
    pub(crate) fn include(&mut self, lid: String, nation: u32) {
        self.nation_of.insert(lid, nation);
    }
    pub(crate) fn clear_membership(&mut self) {
        self.nation_of.clear();
    }
    pub(crate) fn found(&mut self, n: nations::Nation) {
        self.nations.push(n);
    }
    pub(crate) fn replace_nations(&mut self, n: Vec<nations::Nation>) {
        self.nations = n;
    }
}
