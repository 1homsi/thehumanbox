use crate::hashing::FxHashSet as HashSet;
use crate::intern::Sym;
use crate::organism::organism::{Harm as Injury, Organism};
use crate::sim::{
    nature::world_events::push_event,
    settlements::buildings::{Building, BuildingKind},
    simulation::{Event, History, Simulation},
    tribes::{
        eras::Era,
        government::{Government, LawKind},
        rulers::{RulerTrait, WARLIKE_AMBITION},
    },
    war::{
        self,
        ports::*,
        relations::MemoryKind,
        vengeance::Answer,
        warfare::{Battle, CasusBelli, TribeFacts},
        Conflict, War as Campaigns,
    },
};
use crate::world::{
    grid::{WorldGrid, HEIGHT, WIDTH},
    tiles::Tile,
};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

impl Combatant for Organism {
    fn might(&self) -> f32 {
        self.boons.might()
    }
    fn alive(&self) -> bool {
        self.alive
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
    fn health(&self) -> f32 {
        self.health
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn hydration(&self) -> f32 {
        self.hydration
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn home_x(&self) -> f32 {
        self.home_x
    }
    fn home_y(&self) -> f32 {
        self.home_y
    }
    fn is_leader(&self) -> bool {
        self.office.is_leader()
    }
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn age(&self) -> u32 {
        self.age
    }
    fn aggression(&self) -> f32 {
        self.traits.aggression
    }
    fn social_tendency(&self) -> f32 {
        self.traits.social_tendency
    }
    fn fear(&self) -> f32 {
        self.traits.fear
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn conflict(&self) -> &Conflict {
        &self.conflict
    }
    fn can_combat(&self) -> bool {
        self.age_stage().can_combat()
    }
    fn infant(&self) -> bool {
        self.age_stage() == crate::sim::people::age_stage::AgeStage::Infant
    }
    fn close_kin(&self, other: &Self) -> bool {
        crate::sim::people::lessons::close_kin(self, other)
    }
    fn faith(&self) -> Option<&str> {
        self.heritage.faith()
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn knows(&self, what: &str) -> bool {
        self.knowledge.discoveries().contains(what)
    }
    fn has_tool(&self, what: &str) -> bool {
        self.has_tool(what)
    }
    fn on_journey(&self) -> bool {
        self.journey.is_some()
    }
    fn has_destination(&self) -> bool {
        self.wander_target.is_some()
    }
    fn attitude_toward(&self, other: &str) -> f32 {
        self.attitude_toward(other)
    }
    fn update_attitude(&mut self, other: &str, delta: f32) {
        self.update_attitude(other, delta)
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick)
    }
    fn log_life(&mut self, tick: u64, kind: &str, text: String) {
        self.log_life(tick, kind, text)
    }
    fn march_prepared(&mut self, steps: Option<Vec<Place>>, target: Place, thought: &str, tick: u64) -> bool {
        self.march_prepared(steps, target, thought, tick)
    }
    fn head_home(&mut self) {
        self.wander_target = Some((self.home_x as i32, self.home_y as i32));
    }
    fn join(&mut self, people: Sym) {
        crate::sim::culture::tongues::join_people(self, people)
    }
    fn trust(&mut self, other: Sym, value: f32) {
        self.org_trust.insert(other.to_string(), value);
    }
    fn pay(&mut self, amount: u32) {
        self.belongings.spend(amount);
    }
    fn receive(&mut self, amount: u32) {
        self.belongings.earn(amount);
    }
    fn wound(&mut self, health: f32, by: Sym, tick: u64, battle: bool) {
        self.health = health;
        self.struck_by(if battle { Injury::War } else { Injury::Fight }, by, tick);
    }
    fn frighten(&mut self, level: f32) {
        self.fear_level = level;
    }
    fn fall(&mut self) {
        self.alive = false;
        self.death_cause = "war".to_string();
    }
    fn wear_weapon(&mut self) {
        if let Some(weapon) = self.own_weapon() {
            self.wear_gear(weapon);
        }
    }
    fn take_spoils(people: &mut [Self], fallen: usize, victor: usize, tick: u64) {
        crate::sim::people::gear::take_from_the_fallen(people, fallen, victor, tick);
    }
}

impl Dispatches for VecDeque<Event> {
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str) {
        push_event(self, tick, kind, who, detail);
    }
}

impl Casualties for History {
    fn combat_death(&mut self, tick: u64) {
        self.deaths_combat += 1;
        self.record_death(tick);
    }
}

impl Defence for Building {
    fn operational(&self) -> bool {
        self.is_operational()
    }
    fn kind(&self) -> DefenceKind {
        match self.kind {
            BuildingKind::Wall => DefenceKind::Wall,
            BuildingKind::Tower => DefenceKind::Tower,
            BuildingKind::Watchtower => DefenceKind::Watchtower,
            BuildingKind::Barracks => DefenceKind::Barracks,
            BuildingKind::Castle => DefenceKind::Castle,
            BuildingKind::Gate => DefenceKind::Gate,
            BuildingKind::Fence => DefenceKind::Fence,
            _ => DefenceKind::Other,
        }
    }
    fn owner(&self) -> Option<&str> {
        self.owner_lineage.as_deref()
    }
    fn footprint(&self) -> (i32, i32) {
        let (w, h) = self.footprint();
        (i32::from(w), i32::from(h))
    }
    fn position(&self) -> Place {
        (self.x, self.y)
    }
}

impl Earthworks for WorldGrid {
    fn structure_at(&self, x: i32, y: i32) -> f32 {
        self.structure_at(x, y)
    }
}

impl Military for Government {
    fn requires_service(&self) -> bool {
        self.has_law(LawKind::MilitaryService)
    }
    fn treasury(&self) -> u64 {
        self.treasury
    }
}

impl Arms for Era {
    fn modern(&self) -> bool {
        *self >= Era::Modern
    }
}

impl Forces for Simulation {
    type Fighter = Organism;
    fn fighters(&self) -> &[Self::Fighter] {
        &self.organisms
    }
    fn fighters_mut(&mut self) -> &mut [Self::Fighter] {
        &mut self.organisms
    }
    fn muster(&mut self) -> (&[Self::Fighter], &mut rand_chacha::ChaCha8Rng) {
        (&self.organisms, &mut self.rng)
    }
    fn negotiators(&mut self) -> (&mut Campaigns, &mut [Self::Fighter]) {
        (&mut self.war, &mut self.organisms)
    }
    fn refresh_lineages(&mut self) {
        self.organism_columns.refresh_lineages(&self.organisms)
    }
    fn warded(&self, x: f32, y: f32) -> bool {
        self.warded(x, y)
    }
    fn understanding(&self, us: &str, them: &str) -> f32 {
        crate::sim::culture::tongues::understanding(self, us, them)
    }
}

impl Chronicle for Simulation {
    fn campaigns(&self) -> &Campaigns {
        &self.war
    }
    fn campaigns_mut(&mut self) -> &mut Campaigns {
        &mut self.war
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn chance(&self, p: f32, times: u64) -> f32 {
        crate::sim::pace::town_lod::chance(p, times)
    }
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng {
        &mut self.rng
    }
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str) {
        push_event(&mut self.events, tick, kind, who, detail)
    }
    fn add_headline(&mut self, line: (u64, String)) {
        self.add_headline(line)
    }
    fn gifts(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.history.tribe_gifts)
    }
    fn quarrels(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.history.tribe_quarrels)
    }
    fn renown(&self, lineage: &str) -> f32 {
        self.divine.boons().of(lineage).standing()
    }
}

impl Powers for Simulation {
    fn tribe_name(&self, lid: &str) -> String {
        self.tribe_name(lid)
    }
    fn known_name(&self, lid: &str) -> Option<&String> {
        self.tribes.names().get(lid)
    }
    fn leader(&self, lid: &str) -> Option<&str> {
        self.tribes
            .governments()
            .get(lid)
            .and_then(|g| g.leader_id.as_deref())
    }
    fn councillor(&self, lid: &str, id: Sym) -> bool {
        self.tribes
            .governments()
            .get(lid)
            .is_some_and(|g| g.council_ids.iter().any(|c| *c == id))
    }
    fn governed(&self, lid: &str) -> bool {
        self.tribes.governments().contains_key(lid)
    }
    fn sides(&self) -> &BTreeMap<String, u32> {
        self.tribes.crowns().membership()
    }
    fn warlike(&self, lid: &str) -> bool {
        self.ruled_by(lid, RulerTrait::Warlike)
    }
    fn peaceful(&self, lid: &str) -> bool {
        self.ruled_by(lid, RulerTrait::Peaceful)
    }
    fn ambition(&self) -> f32 {
        WARLIKE_AMBITION
    }
    fn pressed_claims(&self) -> BTreeSet<(String, String)> {
        self.pressed_claims()
    }
    fn drop_claim(&mut self, holder: &str, on: &str) {
        self.drop_claim(holder, on)
    }
    fn annex(&mut self, winner: &str, loser: &str) {
        self.annex(winner, loser)
    }
    fn forget_absorbed(&mut self, from: &str) {
        self.tribes.forget_peak(from);
        self.divine.lift_warning(from);
    }
    fn faiths(&self) -> impl Iterator<Item = (&str, &'static str)> {
        self.culture
            .religions()
            .iter()
            .map(|r| (r.id.as_str(), r.kind.name()))
    }
    fn carry_off_books(&mut self, loser: &str, winner: &str, front: [i32; 2]) {
        self.carry_off_books(loser, winner, front)
    }
}

impl Frontiers for Simulation {
    fn towns(&self) -> impl Iterator<Item = Town<'_>> {
        self.settlements.towns().iter().map(|t| Town {
            id: t.id,
            lineage: t.lineage.as_str(),
            center: t.center,
        })
    }
    fn cede(&mut self, id: u32, to: &str) -> Option<[i32; 2]> {
        let town = self.settlements.towns_mut().iter_mut().find(|t| t.id == id)?;
        town.lineage = to.to_string().into();
        Some(town.center)
    }
    fn transfer_buildings(&mut self, town: Option<u32>, from: &str, to: &str) {
        for b in self.settlements.buildings_mut() {
            if (town.is_none() || b.town == town) && b.owner_lineage.as_deref() == Some(from) {
                b.owner_lineage = Some(to.to_string().into());
            }
        }
        self.settlements.buildings_changed();
    }
    fn territory(&self) -> &Territory {
        self.settlements.territory()
    }
    fn owners(&self) -> &Owners {
        self.settlements.tile_owner()
    }
    fn transfer_land(&mut self, from: &str, to: &str, tiles: &[Place]) {
        if let Some(set) = self.settlements.territory_mut().get_mut(from) {
            for t in tiles {
                set.swap_remove(t);
            }
        }
        let set = self
            .settlements
            .territory_mut()
            .entry(to.to_string().into())
            .or_default();
        for &t in tiles {
            set.insert(t);
        }
        for &t in tiles {
            self.settlements.tile_owner_mut().insert(t, to.to_string().into());
        }
    }
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.grid.get(x, y)
    }
    fn area() -> usize {
        WIDTH * HEIGHT
    }
    fn slot(x: i32, y: i32) -> Option<usize> {
        WorldGrid::in_bounds(x, y).then(|| WorldGrid::idx(x, y))
    }
    fn routes(&self, trips: &[(Place, Place)]) -> Vec<Option<Vec<Place>>> {
        crate::sim::par::plan_routes(&self.grid, trips)
    }
}
impl Simulation {
    pub(crate) fn mourn_war_dead(&mut self, lineage: &str) {
        war::war_weariness::Weariness::mourn_war_dead(self, lineage)
    }
    pub(crate) fn war_weariness(&self, lineage: &str) -> f32 {
        war::war_weariness::Weariness::war_weariness(self, lineage)
    }
    pub(crate) fn weary_stay_home(&mut self, battles: Vec<Battle>) -> Vec<Battle> {
        war::war_weariness::Weariness::weary_stay_home(self, battles)
    }
    pub(crate) fn make_weary_peace(&mut self) {
        war::war_weariness::Weariness::make_weary_peace(self)
    }
    pub(crate) fn tick_war_weariness(&mut self) {
        war::war_weariness::Weariness::tick_war_weariness(self)
    }
    pub(crate) fn remember(&mut self, holder: &str, other: &str, kind: MemoryKind, delta: f32) {
        war::relations::Diplomacy::remember(self, holder, other, kind, delta)
    }
    pub(crate) fn remember_both(&mut self, a: &str, b: &str, kind: MemoryKind, delta: f32) {
        war::relations::Diplomacy::remember_both(self, a, b, kind, delta)
    }
    pub(crate) fn opinion_with_mood(&self, holder: &str, other: &str, mood: f32) -> f32 {
        war::relations::Diplomacy::opinion_with_mood(self, holder, other, mood)
    }
    pub(crate) fn tick_relations(&mut self) {
        war::relations::Diplomacy::tick_relations(self)
    }
    pub(crate) fn seed_relations_from_treaties(&mut self) {
        war::relations::Diplomacy::seed_relations_from_treaties(self)
    }
    pub(crate) fn record_killing(&mut self, dead: usize, harm: Injury) {
        war::vengeance::Vengeance::record_killing(
            self,
            dead,
            match harm {
                Injury::Fight => Harm::Fight,
                Injury::War => Harm::War,
                Injury::Murder => Harm::Murder,
                _ => Harm::Other,
            },
        )
    }
    /// The killings this person has not let go of (see `war::vengeance`).
    pub fn mourned_by(&self, mourner: Sym) -> Vec<crate::organism::organism::MournedJson> {
        let losses = self.war.diplomacy().losses.iter();
        losses
            .filter(|l| l.mourner == mourner)
            .map(|l| crate::organism::organism::MournedJson {
                dead: l.dead.clone(),
                lineage_id: l.by.to_string(),
                killer: l
                    .killer
                    .and_then(|k| self.organisms.iter().find(|o| o.id == k))
                    .map(|o| o.name.clone()),
                tick: l.tick,
            })
            .collect()
    }

    pub(crate) fn lay_to_rest_losses_to(&mut self, killer: Sym) {
        war::vengeance::Vengeance::lay_to_rest_losses_to(self, killer)
    }
    pub(crate) fn who_answers(&self, mourner: usize, near: &[usize]) -> Option<Answer> {
        war::vengeance::Vengeance::who_answers(self, mourner, near)
    }
    pub(crate) fn take_vengeance(&mut self, mourner: usize, answer: Answer) -> String {
        war::vengeance::Vengeance::take_vengeance(self, mourner, answer)
    }
    pub(crate) fn owed_blood_price(&self, payer: usize, near: &[usize]) -> Option<usize> {
        war::vengeance::Vengeance::owed_blood_price(self, payer, near)
    }
    pub(crate) fn pay_blood_price(&mut self, payer: usize, mourner: usize) -> bool {
        war::vengeance::Vengeance::pay_blood_price(self, payer, mourner)
    }
    pub(crate) fn tick_reckonings(&mut self) {
        war::vengeance::Vengeance::tick_reckonings(self)
    }
    pub(crate) fn tick_losses(&mut self) {
        war::vengeance::Vengeance::tick_losses(self)
    }
    pub(crate) fn tribe_facts(&self) -> BTreeMap<String, TribeFacts> {
        war::warfare::Campaign::tribe_facts(self)
    }
    pub(crate) fn lineages_at_war(&self) -> BTreeSet<String> {
        war::warfare::Campaign::lineages_at_war(self)
    }
    pub(crate) fn war_battle_ids(&self) -> HashSet<String> {
        war::warfare::Campaign::war_battle_ids(self)
    }
    pub(crate) fn same_side(&self, a: &str, b: &str) -> bool {
        war::warfare::Campaign::same_side(self, a, b)
    }
    pub(crate) fn enter_wars(
        &mut self,
        battles: Vec<Battle>,
        reasons: &[(String, CasusBelli)],
        declares: bool,
    ) -> Vec<Battle> {
        war::warfare::Campaign::enter_wars(self, battles, reasons, declares)
    }
    pub(crate) fn declare_war(&mut self, a: &str, d: &str, reason: CasusBelli, front: [i32; 2]) -> usize {
        war::warfare::Campaign::declare_war(self, a, d, reason, front)
    }
    pub(crate) fn headline(&mut self, line: String) {
        war::warfare::Campaign::headline(self, line)
    }
    pub(crate) fn tick_wars(&mut self) -> Vec<Battle> {
        war::warfare::Campaign::tick_wars(self)
    }
    pub(crate) fn settle_wars(&mut self) {
        war::warfare::Campaign::settle_wars(self)
    }
    #[cfg(test)]
    pub(crate) fn end_war(&mut self, wi: usize, winner: Option<String>) {
        war::warfare::Campaign::end_war(self, wi, winner)
    }
    #[cfg(test)]
    pub(crate) fn join_allies(&mut self, battle: &mut Battle, wi: usize) {
        war::warfare::Coalitions::join_allies(self, battle, wi)
    }
    pub(crate) fn proclaim_war(&mut self, idx: usize, them: &str) -> Result<usize, &'static str> {
        war::warfare::Parley::proclaim_war(self, idx, them)
    }
    pub(crate) fn conclude_peace(&mut self, idx: usize, them: &str) -> Result<(), &'static str> {
        war::warfare::Parley::conclude_peace(self, idx, them)
    }
    pub(crate) fn tick_councils(&mut self) {
        war::warfare::Councils::tick_councils(self)
    }
    pub(crate) fn march_warbands(&mut self, battles: &[Battle]) {
        war::warfare::March::march_warbands(self, battles)
    }

    pub(crate) fn fight_battles(&mut self, in_war: &HashSet<String>) {
        self.war.resolve_battles(
            self.tick_count,
            &mut self.rng,
            &mut self.organisms,
            &mut self.events,
            &mut self.history,
            crate::sim::war::warfare::BattleInstitutions {
                lineage_eras: self.tribes.eras(),
                governments: self.tribes.governments(),
                buildings: self.settlements.buildings(),
                grid: &self.grid,
                in_war,
            },
        );
    }
}
