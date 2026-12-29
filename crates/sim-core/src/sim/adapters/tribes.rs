use crate::intern::Sym;
use crate::sim::tribes::government::LawKind;
use crate::sim::{
    simulation::Simulation,
    tribes::ports::*,
    war::{
        relations::MemoryKind,
        warfare::{self, BattleOutcome, CasusBelli, Treaty, TreatyKind},
        Exchange,
    },
};
use std::collections::BTreeMap;

impl Neighbours for Simulation {
    fn mood_of(&self, members: &[usize]) -> BTreeMap<Sym, f32> {
        warfare::tribe_mood(&self.organisms, members)
    }
    fn opinion_with_mood(&self, a: &str, b: &str, mood: f32) -> f32 {
        self.opinion_with_mood(a, b, mood)
    }
    fn public_influence() -> f32 {
        crate::sim::war::relations::MOOD_SHARE
    }
    fn standings_held(&self, holder: Sym) -> impl Iterator<Item = (Sym, f32)> + '_ {
        self.war.diplomacy().relations.standings_held(holder)
    }
    fn standing_of(&self, a: Sym, b: Sym) -> f32 {
        self.war.diplomacy().relations.standing_of(a, b)
    }
    fn standing(&self, a: &str, b: &str) -> f32 {
        self.war.diplomacy().relations.standing(a, b)
    }
    fn others_of<'a>(&'a self, a: &'a str) -> impl Iterator<Item = &'a str> + 'a {
        self.war.diplomacy().relations.others_of(a)
    }
    fn has_history(&self, a: &str, b: &str) -> bool {
        !self.war.diplomacy().relations.memories(a, b).is_empty()
    }
    fn remember_both(&mut self, a: &str, b: &str, cause: Goodwill, amount: f32) {
        self.remember_both(
            a,
            b,
            match cause {
                Goodwill::Marriage => MemoryKind::Marriage,
                Goodwill::Peace => MemoryKind::Peace,
                Goodwill::SharedFaith => MemoryKind::SharedFaith,
            },
            amount,
        );
    }
    fn mark(&mut self, event: Change) {
        self.war.record(match event {
            Change::NationsFormed => Exchange::NationsFormed,
            Change::NationsAnnexed => Exchange::NationsAnnexed,
            Change::NationsDissolved => Exchange::NationsDissolved,
            Change::Protected => Exchange::Protected,
            Change::Unions => Exchange::Unions,
            Change::Secessions => Exchange::Secessions,
            Change::CivilWars => Exchange::CivilWars,
            Change::Successions => Exchange::Successions,
            Change::NewDynasties => Exchange::NewDynasties,
            Change::ClaimsPressed => Exchange::ClaimsPressed,
            Change::RoyalMarriages => Exchange::RoyalMarriages,
            Change::FaithConverts => Exchange::FaithConverts,
        });
    }
    fn same_side(&self, a: &str, b: &str) -> bool {
        self.same_side(a, b)
    }
    fn pacts(&self) -> impl Iterator<Item = Pact> + '_ {
        self.war.treaties().iter().map(|t| Pact {
            lineage_a: t.lineage_a,
            lineage_b: t.lineage_b,
            kind: match t.kind {
                TreatyKind::NonAggression => Bond::Peace,
                TreatyKind::Alliance => Bond::Alliance,
                TreatyKind::Defensive => Bond::Defensive,
                TreatyKind::Trade => Bond::Trade,
                TreatyKind::Vassalage => Bond::Vassalage,
            },
            signed_tick: t.signed_tick,
            expires_tick: t.expires_tick,
        })
    }
    fn bound(&self, a: Sym, b: Sym, tick: u64) -> bool {
        warfare::has_active_treaty_between(self.war.treaties(), a, b, tick)
    }
    fn clashing(&self, a: &str, b: &str) -> bool {
        warfare::has_active_battle_between(self.war.battles(), a, b)
    }
    fn alliance(&mut self, a: &str, b: &str, tick: u64, until: u64) -> bool {
        warfare::establish_treaty_from(
            (&mut self.war, &mut self.organisms),
            a,
            b,
            TreatyKind::Alliance,
            tick,
            until,
        )
    }
    fn marriage_alliance(&mut self, pact: Pact) {
        self.war.record_treaty(Treaty {
            lineage_a: pact.lineage_a,
            lineage_b: pact.lineage_b,
            kind: TreatyKind::Alliance,
            signed_tick: pact.signed_tick,
            expires_tick: pact.expires_tick,
        });
    }
}

impl ConflictHistory for Simulation {
    fn opponents(&self) -> impl Iterator<Item = (&str, &str)> {
        self.war
            .diplomacy()
            .wars
            .iter()
            .filter(|w| w.active())
            .flat_map(|w| w.foes())
    }
    fn war_weariness(&self, lid: &str) -> f32 {
        self.war_weariness(lid)
    }
    fn rise_up(&mut self, member: &str, ruler: &str, front: [i32; 2]) {
        self.declare_war(member, ruler, CasusBelli::Independence, front);
    }
    fn campaigns(&self) -> impl Iterator<Item = Campaign<'_>> {
        self.war.diplomacy().wars.iter().map(|w| Campaign {
            id: w.id,
            attacker: &w.attacker,
            defender: &w.defender,
            allies: &w.allies,
            reason: w.reason.name(),
            started_tick: w.started_tick,
            score: w.score,
            ended_tick: w.ended_tick,
            outcome: w.outcome.map(|o| o.name()),
            winner: w.winner.as_deref(),
            towns_ceded: w.towns_ceded,
            tiles_ceded: w.tiles_ceded,
        })
    }
    fn involvement<'a>(&'a self, lid: &'a str) -> impl Iterator<Item = Encounter> + 'a {
        self.war
            .diplomacy()
            .wars
            .iter()
            .filter(move |w| w.fights(lid))
            .map(move |w| Encounter {
                ended_tick: w.ended_tick,
                won: w.winner.as_ref().map(|_| w.won_by(lid)),
            })
    }
    fn engagements<'a>(&'a self, lid: &'a str) -> impl Iterator<Item = Encounter> + 'a {
        self.war.battles().iter().filter_map(move |b| {
            let attacking = b.attackers.iter().any(|l| l == lid);
            if !attacking && !b.defenders.iter().any(|l| l == lid) {
                return None;
            }
            Some(Encounter {
                ended_tick: b.ended_tick,
                won: match b.outcome {
                    Some(BattleOutcome::AttackerVictory) => Some(attacking),
                    Some(BattleOutcome::DefenderVictory) => Some(!attacking),
                    _ => None,
                },
            })
        })
    }
    fn recollections(&self) -> impl Iterator<Item = (&'static str, &'static str, Recollection)> + '_ {
        self.war.diplomacy().relations.rows().flat_map(|(a, b, ms)| {
            ms.iter().map(move |m| {
                (
                    a,
                    b,
                    Recollection {
                        kind: match m.kind {
                            MemoryKind::BattleWon | MemoryKind::BattleLost => Impression::Battle,
                            MemoryKind::Raid => Impression::Raid,
                            k => Impression::Other(k.name()),
                        },
                        weight: m.weight,
                        count: m.count,
                    },
                )
            })
        })
    }
}

use crate::organism::organism::{Harm as Injury, Organism, Sex as Gender};
use crate::sim::{
    nature::world_events::push_event,
    people::age_stage::AgeStage as Stage,
    settlements::{buildings::BuildingKind as Building, construction::try_start_building},
    simulation::{civ_tick, EraEntry},
    spatial::SpatialIndex,
    tribes::{
        self,
        customs::Customs,
        eras::{branches::Branch, Era},
        nations::Nation,
        rulers::RulerTrait,
        Office, Tribes,
    },
};
use crate::world::grid::WorldGrid;
use crate::world::tiles::{Biome as Terrain, Tile};
use serde_json::Value;
use std::collections::BTreeSet;

impl Kin for Organism {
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
    fn hydration(&self) -> f32 {
        self.hydration
    }
    fn literacy(&self) -> f32 {
        self.knowledge.literacy()
    }
    fn statecraft(&self) -> f32 {
        self.knowledge.statecraft()
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn last_ancestral_thought(&self) -> u64 {
        self.last_ancestral_thought
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn office(&self) -> Office {
        self.office
    }
    fn office_mut(&mut self) -> &mut Office {
        &mut self.office
    }
    fn sex(&self) -> Sex {
        match self.sex {
            Gender::Male => Sex::Male,
            Gender::Female => Sex::Female,
        }
    }
    fn age_stage(&self) -> AgeStage {
        match self.age_stage() {
            Stage::Infant => AgeStage::Infant,
            Stage::Child => AgeStage::Child,
            Stage::Teen => AgeStage::Teen,
            Stage::Adult => AgeStage::Adult,
            Stage::Elder => AgeStage::Elder,
        }
    }
    fn can_teach(&self) -> bool {
        self.age_stage().can_teach()
    }
    fn parent_id(&self) -> &str {
        &self.parent_id
    }
    fn father_id(&self) -> Option<&str> {
        self.father_id.as_deref()
    }
    fn partner_id(&self) -> Option<&str> {
        self.partner_id.as_deref()
    }
    fn marry(&mut self, id: String) {
        self.partner_id = Some(id);
    }
    fn settle(&mut self, at: [i32; 2]) {
        self.home_x = at[0] as f32;
        self.home_y = at[1] as f32;
    }
    fn close_kin(&self, other: &Self) -> bool {
        crate::sim::people::lessons::close_kin(self, other)
    }
    fn pending(&self) -> bool {
        crate::sim::people::growth::is_pending_birth(self)
    }
    fn death_cause(&self) -> &str {
        &self.death_cause
    }
    fn death_tick(&self) -> Option<u64> {
        self.life_log
            .iter()
            .rev()
            .find(|e| e.category == "death")
            .map(|e| e.tick)
    }
}

impl Citizenship for Organism {
    fn social_tendency(&self) -> f32 {
        self.traits.social_tendency
    }
    fn curiosity(&self) -> f32 {
        self.traits.curiosity
    }
    fn memory_strength(&self) -> f32 {
        self.traits.memory_strength
    }
    fn aggression(&self) -> f32 {
        self.traits.aggression
    }
    fn resilience(&self) -> f32 {
        self.traits.resilience
    }
    fn friend(&self, id: &str) -> bool {
        self.friends.contains_key(id)
    }
    fn trust(&self) -> &BTreeMap<String, f32> {
        &self.org_trust
    }
    fn trust_mut(&mut self, id: String) -> &mut f32 {
        self.org_trust.entry(id).or_default()
    }
    fn attitudes(&self) -> &BTreeMap<Sym, f32> {
        self.conflict.attitudes()
    }
    fn feel(&mut self, lid: Sym, value: f32) {
        self.conflict.feel(lid, value)
    }
    fn faith(&self) -> Option<&str> {
        self.heritage.faith()
    }
    fn piety(&self) -> f32 {
        self.heritage.piety()
    }
    fn convert(&mut self, faith: String) {
        self.heritage.follow(Some(faith));
    }
    fn log_life(&mut self, tick: u64, kind: &str, detail: String) {
        self.log_life(tick, kind, detail)
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick)
    }
    fn recognize(&mut self, thought: &str, tick: u64) {
        self.thought = thought.to_string();
        self.last_ancestral_thought = tick;
    }
    fn remember(&mut self, kind: Memory, x: i32, y: i32, strength: f32, ms: f32) {
        let map = match kind {
            Memory::Food => &mut self.food_memory,
            Memory::Water => &mut self.water_memory,
            Memory::Danger => &mut self.danger_memory,
        };
        Organism::remember(map, x, y, strength, ms)
    }
    fn knows(&self, name: &str) -> bool {
        self.knowledge.discoveries().contains(name)
    }
    fn knowledge(&self) -> &[u64] {
        self.knowledge.discoveries().known()
    }
}

impl Livelihood for Organism {
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn health(&self) -> f32 {
        self.health
    }
    fn comfort(&self) -> f32 {
        self.comfort
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn hope(&self) -> f32 {
        self.hope
    }
    fn boredom(&self) -> f32 {
        self.boredom
    }
    fn curiosity_drive(&self) -> f32 {
        self.curiosity_drive
    }
    fn joy_ticks(&self) -> u32 {
        self.joy_ticks
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn inv_stone(&self) -> u8 {
        self.belongings.stone()
    }
    fn inv_wood(&self) -> u8 {
        self.belongings.wood()
    }
    fn set_wealth(&mut self, n: u32) {
        self.belongings.set_wealth(n);
    }
    fn set_health(&mut self, n: f32) {
        self.health = n;
    }
    fn set_comfort(&mut self, n: f32) {
        self.comfort = n;
    }
    fn set_fear_level(&mut self, n: f32) {
        self.fear_level = n;
    }
    fn set_hope(&mut self, n: f32) {
        self.hope = n;
    }
    fn set_boredom(&mut self, n: f32) {
        self.boredom = n;
    }
    fn set_curiosity_drive(&mut self, n: f32) {
        self.curiosity_drive = n;
    }
    fn set_joy_ticks(&mut self, n: u32) {
        self.joy_ticks = n;
    }
    fn set_inv_food(&mut self, n: u8) {
        self.belongings.set_food(n);
    }
    fn set_inv_stone(&mut self, n: u8) {
        self.belongings.set_stone(n);
    }
    fn set_inv_wood(&mut self, n: u8) {
        self.belongings.set_wood(n);
    }
    fn has_journey(&self) -> bool {
        self.journey.is_some()
    }
    fn has_work(&self) -> bool {
        self.work.is_some()
    }
    fn has_mounted_vehicle(&self) -> bool {
        self.travel.mounted_vehicle().is_some()
    }
    fn has_intent(&self) -> bool {
        self.intent.is_some()
    }
    fn has_wander_target(&self) -> bool {
        self.wander_target.is_some()
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn diseased(&self) -> bool {
        self.sickness.has_disease()
    }
    fn head_to(&mut self, at: (i32, i32)) {
        self.wander_target = Some(at);
    }
    fn trail_maps(&mut self) -> &mut u8 {
        self.belongings
            .tools_mut()
            .entry("trail_map".to_string())
            .or_insert(0)
    }
    fn attribute(&mut self, tag: String) {
        self.attributes.insert(tag);
    }
    fn slain_by(&mut self, killer: Sym, tick: u64) {
        self.struck_by(Injury::Murder, killer, tick);
    }
    fn mark_harm(&mut self, harm: Harm, tick: u64) {
        self.mark_harm(
            match harm {
                Harm::Murder => Injury::Murder,
                Harm::Execution => Injury::Execution,
            },
            tick,
        );
    }
}

impl Nearby for SpatialIndex {
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>) {
        self.query_into(x, y, radius, out);
    }
}

impl Population for Simulation {
    type Citizen = Organism;
    fn people(&self) -> &[Self::Citizen] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Self::Citizen] {
        &mut self.organisms
    }
    fn living(&mut self) -> (&mut Tribes, impl Iterator<Item = &Self::Citizen>) {
        (
            &mut self.tribes,
            self.pace.living(&self.organisms).map(|(_, o)| o),
        )
    }
    fn population_limit(&self) -> usize {
        self.population_limit()
    }
    fn tribes(&self) -> &Tribes {
        &self.tribes
    }
    fn tribes_mut(&mut self) -> &mut Tribes {
        &mut self.tribes
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn seed(&self) -> u64 {
        self.world_seed
    }
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng {
        &mut self.rng
    }
    fn new_name(rng: &mut rand_chacha::ChaCha8Rng) -> String {
        crate::organism::organism::generate_tribe_name(rng)
    }
    fn tribe_name(&self, lid: &str) -> String {
        self.tribe_name(lid)
    }
    fn lineage_center(&self, lid: &str) -> (i32, i32) {
        civ_tick::lineage_center(self, lid)
    }
    fn lineage_pop(&self, lid: &str) -> usize {
        civ_tick::lineage_pop(self, lid)
    }
    fn lineage_literacy(&self, lid: &str) -> f32 {
        civ_tick::lineage_literacy(self, lid)
    }
    fn lineage_era(&self, lid: &str) -> Era {
        civ_tick::lineage_era(self, lid)
    }
    fn era(&self, lid: &str) -> Era {
        self.era(lid)
    }
    fn understanding(&self, a: &str, b: &str) -> f32 {
        crate::sim::culture::tongues::understanding(self, a, b)
    }
    fn inequality(&self) -> Vec<(String, f32, usize)> {
        crate::sim::adapters::economy::wealth_gaps(&self.organisms)
    }
    fn stark(&self) -> f32 {
        crate::sim::economy::inequality::STARK_GINI
    }
    fn knowledge_id(name: &str) -> u32 {
        crate::organism::organism::discovery_id(name)
    }
}

impl News for Simulation {
    fn event(&mut self, tick: u64, kind: &str, who: Who<'_>, detail: &str) {
        let name = match who {
            Who::Named(n) => n,
            Who::Person(i) => &self.organisms[i].name,
        };
        push_event(&mut self.events, tick, kind, name, detail)
    }

    fn add_headline(&mut self, line: (u64, String)) {
        self.add_headline(line)
    }
    fn headline(&mut self, line: String) {
        self.headline(line)
    }
    fn story(&mut self, entry: StoryEntry) {
        self.story_history.push_back(crate::sim::simulation::StoryEntry {
            tick: entry.tick,
            org_name: entry.org_name,
            lineage_id: entry.lineage_id,
            story: entry.story,
        });
    }
    fn story_count(&self) -> usize {
        self.story_history.len()
    }
    fn forget_story(&mut self) {
        self.story_history.pop_front();
    }
    fn current_era(&self) -> &str {
        &self.current_era
    }
    fn begin_era(&mut self, name: String) {
        self.current_era = name;
    }
    fn record_era(&mut self, tick: u64, era: String) {
        self.history.era_history.push_back(EraEntry { tick, era });
    }
    fn era_count(&self) -> usize {
        self.history.era_history.len()
    }
    fn forget_era(&mut self) {
        self.history.era_history.pop_front();
    }
    fn first(&mut self, key: String) -> bool {
        self.milestones_achieved.insert(key)
    }
    fn has_books(&self) -> bool {
        !self.culture.books().is_empty()
    }
    fn has_religions(&self) -> bool {
        !self.culture.religions().is_empty()
    }
    fn has_outbreaks(&self) -> bool {
        !self.health.outbreaks().is_empty()
    }
    fn has_battles(&self) -> bool {
        !self.war.battles().is_empty()
    }
}
fn building(site: BuildingKind) -> Building {
    match site {
        BuildingKind::Castle => Building::Castle,
        BuildingKind::CityHall => Building::CityHall,
        BuildingKind::Temple => Building::Temple,
        BuildingKind::OfficeTower => Building::OfficeTower,
        BuildingKind::GuildHall => Building::GuildHall,
        BuildingKind::School => Building::School,
        BuildingKind::University => Building::University,
        BuildingKind::Factory => Building::Factory,
        BuildingKind::Hospital => Building::Hospital,
        BuildingKind::TrainStation => Building::TrainStation,
        BuildingKind::Airport => Building::Airport,
    }
}

impl Homelands for Simulation {
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.grid.get(x, y)
    }
    fn biome(&self, x: i32, y: i32) -> Biome {
        match self.grid.biome_at(x, y) {
            Terrain::Tundra => Biome::Tundra,
            Terrain::Volcanic => Biome::Volcanic,
            Terrain::Desert => Biome::Desert,
            Terrain::Badlands => Biome::Badlands,
            Terrain::Wetland => Biome::Wetland,
            Terrain::Savanna => Biome::Savanna,
            _ => Biome::Other,
        }
    }
    fn wooded(&self, x: i32, y: i32) -> bool {
        self.grid.biome_at(x, y).wooded()
    }
    fn elevation(&self, x: i32, y: i32) -> Option<f32> {
        WorldGrid::in_bounds(x, y).then(|| self.grid.elevation[WorldGrid::idx(x, y)])
    }
    fn season(&self) -> &str {
        self.season()
    }
    fn fallout(&self, now: u64) -> impl Iterator<Item = Fallout> + '_ {
        self.nature
            .fallout()
            .iter()
            .filter(move |f| f.strength(now) > 0.)
            .map(|f| Fallout {
                x: f.x,
                y: f.y,
                radius: f.radius,
            })
    }
    fn towns(&self) -> impl Iterator<Item = Town> + '_ {
        self.settlements.towns().iter().map(|t| Town {
            id: t.id,
            lineage: t.lineage,
            center: t.center,
        })
    }
    fn settlement_tier(&self, lid: &str) -> u8 {
        self.settlements.settlement_tiers().get(lid).copied().unwrap_or(0)
    }
    fn roads(&self) -> impl Iterator<Item = Link> + '_ {
        self.transport
            .roads()
            .edges
            .iter()
            .filter(|e| e.complete())
            .map(|e| Link {
                from: e.from,
                to: e.to,
            })
    }
    fn routes(&self) -> impl Iterator<Item = Route<'_>> {
        self.economy.trade_routes().iter().map(|r| Route {
            lineage_a: &r.lineage_a,
            lineage_b: &r.lineage_b,
            deliveries: r.deliveries,
            last_dispatch_tick: r.last_dispatch_tick,
        })
    }
    fn embargoed(&self, a: &str, b: &str) -> bool {
        crate::sim::adapters::economy::road_closed_by_war(self, a, b)
    }
    fn infrastructure_gaps(&self, lid: Sym, target: Era) -> Vec<&'static str> {
        self.infrastructure_gaps(lid, target)
    }
    fn seat_exists(&self, site: BuildingKind, lid: &str) -> bool {
        self.settlements
            .buildings()
            .iter()
            .any(|b| b.kind == building(site) && b.owner_lineage.as_deref() == Some(lid))
    }
    fn start_seat(&mut self, lid: &str, site: BuildingKind, x: i32, y: i32) {
        try_start_building(self, lid, building(site), x, y);
    }
    fn operating(&self, kind: BuildingKind) -> bool {
        self.settlements
            .buildings()
            .iter()
            .any(|b| b.is_operational() && b.kind == building(kind))
    }
}
pub(crate) fn custom_for<'a>(
    customs: Option<&'a Customs>,
    perception: &str,
) -> Option<&'a crate::organism::organism::QRow> {
    customs?.get(&crate::organism::organism::generalization_key(perception)?)
}
use crate::organism::{organism::QRowExt, skills::Skill};
pub fn leanings(customs: &Customs) -> (Option<Skill>, Option<Skill>) {
    tribes::customs::leanings(customs, Skill::ALL, Skill::of_action)
}

impl Learning for Simulation {
    fn situation(perception: &str) -> Option<String> {
        crate::organism::organism::generalization_key(perception)
    }
    fn prior(row: &Practice, action: u16) -> f32 {
        row.get_q(action)
    }
    fn teach(row: &mut Practice, action: u16, value: f32) {
        row.set_q(action, value);
    }
}
impl Simulation {
    pub(crate) fn rebuild_lineage_aggregates(&mut self) {
        tribes::lineage::Lineage::rebuild_lineage_aggregates(self)
    }
    pub(crate) fn broadcast_discovery(
        &mut self,
        actor_idx: usize,
        x: i32,
        y: i32,
        rtype: &str,
        radius: i32,
        spatial: &SpatialIndex,
    ) {
        tribes::lineage::Lineage::broadcast_discovery(self, actor_idx, x, y, rtype, radius, spatial)
    }
    pub(crate) fn tick_ancestral_recognition(&mut self) {
        tribes::lineage::Lineage::tick_ancestral_recognition(self)
    }
    pub(crate) fn sample_lineage_centroids(&mut self) {
        tribes::lineage::Lineage::sample_lineage_centroids(self)
    }
    pub(crate) fn inherit_era(&mut self, parent: &str, child: &str) {
        tribes::lineage::Lineage::inherit_era(self, parent, child)
    }
    pub(crate) fn recovering_era(&self, owner: crate::intern::Sym, current: Era) -> bool {
        tribes::lineage::Lineage::recovering_era(self, owner, current)
    }
    pub(crate) fn update_lineage_eras(&mut self) {
        tribes::lineage::Lineage::update_lineage_eras(self)
    }
    pub(crate) fn update_lineage_branches(&mut self) {
        tribes::era_branches::Branches::update_lineage_branches(self)
    }
    pub fn lineage_branch(&self, lineage: &str) -> Option<&'static Branch> {
        tribes::era_branches::Branches::lineage_branch(self, lineage)
    }
    pub(crate) fn index_nations(&mut self) {
        tribes::nations::Nations::index_nations(self)
    }
    pub fn nation_of(&self, lineage: &str) -> Option<&Nation> {
        tribes::nations::Nations::nation_of(self, lineage)
    }
    pub(crate) fn annex(&mut self, winner: &str, loser: &str) {
        tribes::nations::Nations::annex(self, winner, loser)
    }
    pub(crate) fn tick_nations(&mut self) {
        tribes::nations::Nations::tick_nations(self)
    }
    pub(crate) fn nations_json(&self) -> serde_json::Value {
        tribes::nations::Nations::nations_json(self)
    }
    pub(crate) fn ruled_by(&self, lineage: &str, t: RulerTrait) -> bool {
        tribes::rulers::Rulers::ruled_by(self, lineage, t)
    }
    pub(crate) fn tick_rulers(&mut self) {
        tribes::rulers::Rulers::tick_rulers(self)
    }
    pub(crate) fn pressed_claims(&self) -> BTreeSet<(String, String)> {
        tribes::rulers::Rulers::pressed_claims(self)
    }
    pub(crate) fn drop_claim(&mut self, holder: &str, on: &str) {
        tribes::rulers::Rulers::drop_claim(self, holder, on)
    }
    pub(crate) fn remember_hungry_winter(&mut self, lineage: &str) {
        tribes::hard_winters::Winters::remember_hungry_winter(self, lineage)
    }
    pub(crate) fn winter_memory(&self, lineage: &str) -> f32 {
        tribes::hard_winters::Winters::winter_memory(self, lineage)
    }
    pub(crate) fn tick_winter_memories(&mut self) {
        tribes::hard_winters::Winters::tick_winter_memories(self)
    }
    pub(crate) fn start_strategy_objective(&mut self, lineage_id: &str, strategy: &str, expires_tick: u64) {
        tribes::strategy::Strategies::start_strategy_objective(self, lineage_id, strategy, expires_tick)
    }
    pub(crate) fn record_strategy_progress(&mut self, lineage_id: &str, strategy: &str) {
        tribes::strategy::Strategies::record_strategy_progress(self, lineage_id, strategy)
    }
    pub(crate) fn resolve_strategy_objective_expirations(&mut self) {
        tribes::strategy::Strategies::resolve_strategy_objective_expirations(self)
    }
    pub(crate) fn resolve_extinct_strategy_objectives(&mut self) {
        tribes::strategy::Strategies::resolve_extinct_strategy_objectives(self)
    }
    pub(crate) fn relation_reasons_json(&self) -> Value {
        tribes::standing_json::Standings::relation_reasons_json(self)
    }
    pub(crate) fn wars_json(&self) -> Value {
        tribes::standing_json::Standings::wars_json(self)
    }
    pub(crate) fn unrest_json(&self) -> Value {
        tribes::standing_json::Standings::unrest_json(self)
    }
    pub(crate) fn has_law(&self, lineage: &str, kind: LawKind) -> bool {
        tribes::government::Laws::has_law(self, lineage, kind)
    }
    pub(crate) fn chronicle(
        &mut self,
        lineage: &str,
        kind: &'static str,
        other: Option<&str>,
        word: Option<&str>,
        place: Option<(i32, i32)>,
    ) {
        tribes::tribe_chronicle::Chronicles::chronicle(self, lineage, kind, other, word, place)
    }
    pub(crate) fn chronicle_home(&self, lineage: &str) -> Option<(i32, i32)> {
        tribes::tribe_chronicle::Chronicles::chronicle_home(self, lineage)
    }
    pub(crate) fn record_fallen_leaders(&mut self, standing: &[bool]) {
        tribes::tribe_chronicle::Chronicles::record_fallen_leaders(self, standing)
    }
    pub(crate) fn chronicle_battle(&mut self, battle: &warfare::Battle) {
        tribes::tribe_chronicle::Chronicles::chronicle_battle(
            self,
            &Battle {
                raid: matches!(battle.scale, warfare::BattleScale::Raid),
                location: battle.location,
                attackers: &battle.attackers,
                defenders: &battle.defenders,
            },
        )
    }
    pub(crate) fn customs_of(&self, lineage: &str) -> Option<&Customs> {
        tribes::customs::Traditions::customs_of(self, lineage)
    }
    pub(crate) fn learn_custom(
        &mut self,
        lineage: &str,
        perception: &str,
        action: usize,
        reward: f32,
        best_next: f32,
        terminal: bool,
    ) {
        tribes::customs::Traditions::learn_custom(
            self, lineage, perception, action, reward, best_next, terminal,
        )
    }
    pub(crate) fn hand_down_customs(&mut self, from: &str, to: &str) {
        tribes::customs::Traditions::hand_down_customs(self, from, to)
    }
    #[cfg(test)]
    pub(crate) fn forget_customs(&mut self, lineage: &str) {
        tribes::customs::Traditions::forget_customs(self, lineage)
    }
}
