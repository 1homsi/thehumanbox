use crate::{
    hashing::FxHashMap,
    intern::Sym,
    organism::{
        animal::Animal,
        organism::{Organism, Sex},
    },
    sim::{
        divine::{goals::Difficulty, peril::Peril, ports::*, prayers::PrayerKind, Divine},
        nature::world_events::push_event,
        people::age_stage::AgeStage,
        settlements::buildings::Building,
        simulation::Simulation,
        tribes::eras::Era,
        war::warfare::Battle,
    },
    world::tiles::Tile,
};
use rand::RngExt;
impl World for Simulation {}
impl Signs for Simulation {
    fn divine(&self) -> &Divine {
        &self.divine
    }
    fn divine_mut(&mut self) -> &mut Divine {
        &mut self.divine
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn roll(&mut self) -> f32 {
        self.rng.random()
    }
    fn offset(&mut self) -> i32 {
        self.rng.random_range(-2..=2)
    }
    fn season(&self) -> &'static str {
        self.season()
    }
    fn hard_winter(&self) -> bool {
        self.nature.hard_winter()
    }
    fn raining(&self) -> bool {
        self.nature.weather().kind >= 1
    }
    fn drought(&self) -> bool {
        self.nature.drought().active
    }
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.grid.get(x, y)
    }
    fn event(&mut self, kind: &str, name: &str, detail: &str) {
        push_event(&mut self.events, self.tick_count, kind, name, detail);
    }
    fn headline(&mut self, h: (u64, String)) {
        self.add_headline(h);
    }
    fn report(&mut self, code: &'static str, count: u32, name: Option<&str>) {
        self.report(code, count, name);
    }
}
impl Tribes for Simulation {
    fn name_of(&self, l: &str) -> Option<String> {
        self.tribes.names().get(l).cloned()
    }
    fn rename(&mut self, l: String, name: String) {
        self.tribes.name_tribe(l, name);
    }
    fn peak(&self, l: &str) -> u32 {
        self.tribes.peaks().get(l).copied().unwrap_or(0)
    }
    fn reached_iron(&self) -> bool {
        self.tribes.eras().values().any(|&e| e >= Era::Iron)
    }
    fn furthest_age(&self) -> u8 {
        self.tribes.eras().values().map(|&e| e as u8).max().unwrap_or(0)
    }
    fn advanced(&self, l: &str) -> bool {
        self.era(l) >= Era::Space
    }
    fn age_code(&self, l: &str) -> u8 {
        self.era(l) as u8
    }
    fn age_name(&self, l: &str) -> String {
        self.era(l).name().to_string()
    }
    fn requirements(&self, l: &str) -> Option<&'static [&'static str]> {
        Some(self.tribes.eras().get(l)?.advance()?.required_discoveries())
    }
    fn perils(&mut self) -> &mut FxHashMap<String, Peril> {
        self.divine.perils_mut()
    }
    fn deaths(&self) -> &Deaths {
        self.divine.recent_deaths()
    }
    fn deaths_mut(&mut self) -> &mut Deaths {
        self.divine.recent_deaths_mut()
    }
    fn famine(&mut self, l: &str) {
        let home = self.chronicle_home(l);
        self.chronicle(l, "famine", None, None, home);
    }
    fn camps(&self) -> impl Iterator<Item = (&Sym, Camp)> {
        self.tribes.census().iter().map(|(id, a)| {
            (
                id,
                Camp {
                    at: a.center(),
                    population: a.population,
                },
            )
        })
    }
    fn population(&self, l: &str) -> usize {
        self.tribes.census().get(l).map_or(0, |a| a.population)
    }
}
impl Conflict for Battle {
    fn location(&self) -> (i32, i32) {
        self.location
    }
    fn defender(&self) -> Option<&str> {
        self.defenders.first().map(String::as_str)
    }
    fn ongoing(&self) -> bool {
        self.ended_tick.is_none()
    }
    fn involves(&self, l: &str) -> bool {
        self.attackers.iter().chain(&self.defenders).any(|side| side == l)
    }
}
impl Threat for Animal {
    fn alive(&self) -> bool {
        self.alive
    }
    fn sleeping(&self) -> bool {
        self.sleeping
    }
    fn hostile(&self) -> bool {
        self.kind.hostile()
    }
    fn monster(&self) -> bool {
        self.kind.monster()
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
}
impl Shelter for Building {
    fn owner(&self) -> Option<Sym> {
        self.owner_lineage
    }
    fn shelters(&self, l: &str) -> bool {
        self.provides_shelter_for(l)
    }
    fn capacity(&self) -> usize {
        usize::from(self.kind.capacity())
    }
}
impl People for Simulation {
    type Person = Organism;
    type Beast = Animal;
    type Battle = Battle;
    type Home = Building;
    fn people(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Self::Person] {
        &mut self.organisms
    }
    fn blessings(&mut self) -> (&Divine, &mut [Self::Person]) {
        (&self.divine, &mut self.organisms)
    }
    fn fallen(&self) -> impl Iterator<Item = &(String, u64)> {
        self.people.fallen().iter()
    }
    fn returned(&mut self, id: Sym) {
        self.people.forget_fallen(&id);
    }
    fn beasts(&self) -> &[Self::Beast] {
        self.wildlife.animals()
    }
    fn battles(&self) -> &[Self::Battle] {
        self.war.battles()
    }
    fn homes(&self) -> &[Self::Home] {
        self.settlements.buildings()
    }
}
impl Feelings for Organism {
    fn hope(&self) -> f32 {
        self.hope
    }
    fn set_hope(&mut self, v: f32) {
        self.hope = v;
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn set_fear_level(&mut self, v: f32) {
        self.fear_level = v;
    }
    fn awe(&self) -> f32 {
        self.awe
    }
    fn set_awe(&mut self, v: f32) {
        self.awe = v;
    }
    fn piety(&self) -> f32 {
        self.heritage.piety()
    }
    fn set_piety(&mut self, v: f32) {
        self.heritage.devotion(v);
    }
    fn gratitude(&self) -> f32 {
        self.gratitude
    }
    fn set_gratitude(&mut self, v: f32) {
        self.gratitude = v;
    }
}
impl Health for Organism {
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, v: f32) {
        self.energy = v;
    }
    fn hydration(&self) -> f32 {
        self.hydration
    }
    fn set_hydration(&mut self, v: f32) {
        self.hydration = v;
    }
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, v: f32) {
        self.health = v;
    }
}
impl Believer for Organism {
    fn alive(&self) -> bool {
        self.alive
    }
    fn revive(&mut self) {
        self.alive = true;
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn id(&self) -> Sym {
        self.id
    }
    fn lineage_id(&self) -> Sym {
        self.lineage_id
    }
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    fn age(&self) -> u32 {
        self.age
    }
    fn max_age(&self) -> u32 {
        self.max_age
    }
    fn elder(&self) -> bool {
        self.age_stage() == AgeStage::Elder
    }
    fn adult(&self) -> bool {
        self.age_stage() == AgeStage::Adult
    }
    fn fertile(&self) -> bool {
        self.age_stage().can_reproduce()
    }
    fn female(&self) -> bool {
        matches!(self.sex, Sex::Female)
    }
    fn priest(&self) -> bool {
        self.belongings.specialty() == Some("priest")
    }
    fn travelling(&self) -> bool {
        self.journey.is_some()
    }
    fn wander(&mut self, x: i32, y: i32) {
        self.wander_target = Some((x, y));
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
    fn voice(&mut self, key: String) -> bool {
        self.attributes.insert(key)
    }
    fn learned(&mut self, tick: u64, text: String) {
        self.log_life_rel(tick, "learned", text, None, None);
    }
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn diseased(&self) -> bool {
        self.sickness.has_disease()
    }
    fn fade(&mut self, n: f32) {
        self.sickness.fade(n);
    }
    fn clear_infection(&mut self) {
        self.sickness.set_infection(0.0);
    }
    fn set_boons(&mut self, boons: crate::sim::divine::boons::Boons) {
        self.boons = boons;
    }
}
use crate::sim::divine::goals::GoalsRules;
impl GoalsRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_goals(&mut self) {
        GoalsRules::tick_goals(self)
    }
    #[cfg(test)]
    pub(crate) fn difficulty(&self) -> Difficulty {
        GoalsRules::difficulty(self)
    }
    pub fn set_difficulty(&mut self, level: Difficulty) {
        GoalsRules::set_difficulty(self, level)
    }
}
use crate::sim::divine::teach::TeachRules;
impl TeachRules for Simulation {}
impl Simulation {
    #[cfg(test)]
    pub(crate) fn next_missing_discovery(&self, lineage: &str) -> Option<&'static str> {
        TeachRules::next_missing_discovery(self, lineage)
    }
    pub(crate) fn teach_tribe(&mut self, lineage: &str) -> bool {
        TeachRules::teach_tribe(self, lineage)
    }
}
use crate::sim::divine::wards::WardsRules;
impl WardsRules for Simulation {}
impl Simulation {
    pub(crate) fn warded(&self, x: f32, y: f32) -> bool {
        WardsRules::warded(self, x, y)
    }
    pub(crate) fn cast_ward(&mut self, x: f32, y: f32, radius: f32) -> bool {
        WardsRules::cast_ward(self, x, y, radius)
    }
    pub(crate) fn turn_away_warded(&mut self, battles: Vec<Battle>) -> Vec<Battle> {
        WardsRules::turn_away_warded(self, battles)
    }
    pub(crate) fn tick_wards(&mut self) {
        WardsRules::tick_wards(self)
    }
}
use crate::sim::divine::rename::RenameRules;
impl RenameRules for Simulation {}
impl Simulation {
    pub(crate) fn rename_tribe(&mut self, lineage: &str, raw: &str) -> bool {
        RenameRules::rename_tribe(self, lineage, raw)
    }
}
use crate::sim::divine::revive::ReviveRules;
impl ReviveRules for Simulation {}
impl Simulation {
    pub(crate) fn revive_near(&mut self, x: f32, y: f32) -> bool {
        ReviveRules::revive_near(self, x, y)
    }
    pub(crate) fn fallen_near(&self, x: f32, y: f32) -> Option<usize> {
        ReviveRules::fallen_near(self, x, y)
    }
}
use crate::sim::divine::prayers::PrayersRules;
impl PrayersRules for Simulation {}
impl Simulation {
    pub(crate) fn tribe_name(&self, lineage: &str) -> String {
        PrayersRules::tribe_name(self, lineage)
    }
    pub(crate) fn tick_prayers(&mut self) {
        PrayersRules::tick_prayers(self)
    }
    pub(crate) fn prayers_faith_total(&self) -> i32 {
        PrayersRules::prayers_faith_total(self)
    }
    pub(crate) fn adjust_faith(&mut self, lineage: &str, delta: i32, kind: &str) {
        PrayersRules::adjust_faith(self, lineage, delta, kind)
    }
    pub(crate) fn answer_prayers(&mut self, kinds: &[PrayerKind], at: Option<(f32, f32)>) {
        PrayersRules::answer_prayers(self, kinds, at)
    }
}
use crate::sim::divine::peril::PerilRules;
impl PerilRules for Simulation {}
impl Simulation {
    pub(crate) fn note_death(&mut self, lineage: &str, cause: &'static str) {
        PerilRules::note_death(self, lineage, cause)
    }
    pub(crate) fn tick_tribe_peril(&mut self) {
        PerilRules::tick_tribe_peril(self)
    }
}
use crate::sim::divine::boons::BoonRules;
impl BoonRules for Simulation {}
impl Simulation {
    pub(crate) fn tick_boons(&mut self) {
        BoonRules::tick_boons(self)
    }
    pub(crate) fn carry_boons(&mut self) {
        BoonRules::carry_boons(self)
    }
    pub(crate) fn choose_boon(&mut self, lineage: &str, boon: &str) -> bool {
        BoonRules::choose_boon(self, lineage, boon)
    }
}
use crate::sim::divine::favours::FavourRules;
impl FavourRules for Simulation {}
impl Simulation {
    pub(crate) fn faith_of(&self, lineage: &str) -> i32 {
        FavourRules::faith_of(self, lineage)
    }
    /// Every tribe has all the faith a miracle could cost.
    #[cfg(test)]
    pub(crate) fn make_all_faithful(&mut self) {
        for i in 0..self.organisms.len() {
            self.divine
                .set_faith(self.organisms[i].lineage_id.to_string(), 20);
        }
    }
    pub(crate) fn spend_faith(&mut self, lineage: &str, cost: i32) {
        FavourRules::spend_faith(self, lineage, cost)
    }
}
