use crate::intern::Sym;
use crate::organism::{organism::Organism, skills};
use crate::sim::{
    culture::{library, tongues},
    knowledge::{discoveries::Discoveries, ports::*, spread, tech_progress, Learning},
    nature::world_events::push_event,
    settlements::buildings::{Building, BuildingKind},
    simulation::{Event, Simulation},
    spatial::SpatialIndex,
    tribes::government::{Government, LawKind},
};
use rand::RngExt;
use rand_chacha::ChaCha8Rng;
use std::collections::VecDeque;

impl ActionMask for Discoveries {
    fn action_bit(name: &str) -> Option<usize> {
        crate::sim::actions::discovery_bit(name)
    }
}
impl Chance for ChaCha8Rng {
    fn roll(&mut self) -> f32 {
        self.random()
    }
    fn pick(&mut self, n: usize) -> usize {
        self.random_range(0..n)
    }
    fn draw(&mut self, n: u32) -> u32 {
        self.random_range(0..n)
    }
}
impl News for VecDeque<Event> {
    fn event(&mut self, tick: u64, kind: &str, person: &str, detail: &str) {
        push_event(self, tick, kind, person, detail);
    }
}
impl Neighbours for SpatialIndex {
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>) {
        self.query_into(x, y, radius, out);
    }
}
impl Library for crate::sim::culture::Culture {
    fn is_knowledge(&self, name: &str) -> bool {
        library::is_knowledge(name)
    }
    fn lost(&mut self, name: &str) {
        self.lost_knowledge(name);
    }
}
fn skill(s: Skill) -> skills::Skill {
    match s {
        Skill::Healing => skills::Skill::Healing,
        Skill::Farming => skills::Skill::Farming,
        Skill::Quarrying => skills::Skill::Quarrying,
        Skill::Hunting => skills::Skill::Hunting,
        Skill::Fishing => skills::Skill::Fishing,
        Skill::Woodcutting => skills::Skill::Woodcutting,
        Skill::Building => skills::Skill::Building,
        Skill::Crafting => skills::Skill::Crafting,
        Skill::Foraging => skills::Skill::Foraging,
    }
}
pub(crate) fn discovery_skill(name: &str) -> Option<skills::Skill> {
    tech_progress::discovery_skill(name).map(skill)
}
impl Site for Building {
    fn operational(&self) -> bool {
        self.is_operational()
    }
    fn kind(&self) -> SiteKind {
        match self.kind {
            BuildingKind::Hut => SiteKind::Hut,
            BuildingKind::House => SiteKind::House,
            BuildingKind::Longhouse => SiteKind::Longhouse,
            BuildingKind::School => SiteKind::School,
            BuildingKind::Library => SiteKind::Library,
            BuildingKind::University => SiteKind::University,
            BuildingKind::Observatory => SiteKind::Observatory,
            BuildingKind::ResearchLab => SiteKind::ResearchLab,
            BuildingKind::Datacenter => SiteKind::Datacenter,
            BuildingKind::NeuralHub => SiteKind::NeuralHub,
            BuildingKind::AiCore => SiteKind::AiCore,
            _ => SiteKind::Other,
        }
    }
    fn makes_power(&self) -> bool {
        matches!(
            self.kind,
            BuildingKind::PowerPlant
                | BuildingKind::FusionPlant
                | BuildingKind::WindFarm
                | BuildingKind::SolarArray
                | BuildingKind::WindTurbine
                | BuildingKind::SolarPanel
        )
    }
    fn owner(&self) -> Option<&str> {
        self.owner_lineage.as_deref()
    }
    fn position(&self) -> (i32, i32) {
        (self.x, self.y)
    }
}
impl Support for Government {
    fn treasury(&self) -> u64 {
        self.treasury
    }
    fn education(&self) -> bool {
        self.has_law(LawKind::Education)
    }
    fn free_speech(&self) -> bool {
        self.has_law(LawKind::FreedomOfSpeech)
    }
    fn digital_rights(&self) -> bool {
        self.has_law(LawKind::DigitalRights)
    }
}
impl Learner for Organism {
    fn studious(&self) -> f32 {
        self.boons.learning()
    }
    fn learning(&self) -> &Learning {
        &self.knowledge
    }
    fn learning_mut(&mut self) -> &mut Learning {
        &mut self.knowledge
    }
    fn alive(&self) -> bool {
        self.alive
    }
    fn age(&self) -> u32 {
        self.age
    }
    fn tribe(&self) -> Sym {
        self.lineage_id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn curiosity(&self) -> f32 {
        self.traits.curiosity
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn level(&self, s: Skill) -> f32 {
        self.skills.level(skill(s))
    }
    fn handy(&self, s: Skill) -> bool {
        self.level(s) >= skills::HANDY
    }
    fn skilled(&self, s: Skill) -> bool {
        self.level(s) >= skills::SKILLED
    }
    fn skill_name(s: Skill) -> &'static str {
        skill(s).name()
    }
    fn milestone(&mut self, tick: u64, text: String) {
        self.log_life(tick, "milestone", text);
    }
}
impl Contact for Organism {
    fn id(&self) -> Sym {
        self.id
    }
    fn position(&self) -> (f32, f32) {
        (self.x, self.y)
    }
    fn sociability(&self) -> f32 {
        self.traits.social_tendency
    }
    fn memory(&self) -> f32 {
        self.traits.memory_strength
    }
    fn attitude(&self, tribe: Sym) -> f32 {
        self.attitude_toward(&tribe)
    }
    fn trust(&self, who: Sym) -> f32 {
        self.org_trust.get(who.as_str()).copied().unwrap_or(0.0)
    }
    fn understanding(&self, teacher: &Self) -> f32 {
        tongues::between(self, teacher)
    }
    fn language(&self) -> Sym {
        tongues::spoken(self)
    }
    fn practise(&mut self, language: Sym, by: f32) {
        tongues::practise(self, language, by);
    }
    fn build_trust(&mut self, teacher: Sym, by: f32) {
        *self.org_trust.entry(teacher.to_string()).or_insert(0.0) += by;
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn warm_to(&mut self, tribe: Sym, by: f32) {
        self.update_attitude(&tribe, by);
    }
}
pub(crate) fn seed_baseline_discoveries(sim: &mut Simulation) {
    tech_progress::seed_baseline_discoveries(&mut sim.organisms, sim.tick_count);
}
pub(crate) fn tick_tech_progress(sim: &mut Simulation) {
    tech_progress::tick_tech_progress(
        sim.tick_count,
        &mut sim.rng,
        &mut sim.organisms,
        &mut sim.events,
        sim.tribes.names(),
        sim.settlements.buildings(),
        sim.tribes.governments(),
    );
}
pub(crate) fn tick_cross_lineage_knowledge(sim: &mut Simulation, spatial: &SpatialIndex) {
    spread::tick_cross_lineage_knowledge(
        &mut sim.organisms,
        spatial,
        &mut sim.rng,
        &mut sim.events,
        sim.tick_count,
    );
}
pub(crate) fn tick_forgetting(sim: &mut Simulation) {
    spread::tick_forgetting(&mut sim.organisms, &mut sim.rng, &mut sim.culture);
}
pub(crate) fn pass_day(sim: &mut Simulation) {
    tick_forgetting(sim);
    sim.tick_tongues();
}
