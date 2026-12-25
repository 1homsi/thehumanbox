//! Lets the towns and buildings see the people, the land and the other domains.

use crate::{
    hashing::FxHashMap,
    intern::Sym,
    organism::{
        organism::{Harm, Organism, Sex},
        skills::Skill,
    },
    sim::{
        actions::construction::build_well,
        adapters::economy as market,
        culture::{gatherings, tongues},
        economy::trade_routes::CaravanKind,
        farming::village_livestock,
        nature::world_events::push_event,
        people::{age_stage::AgeStage, callings, lessons},
        settlements::{
            buildings::BuildingKind,
            infrastructure, migration,
            ports::*,
            refugees, territory,
            town::{self, Town},
            town_roles::{self, TownRole},
            Settlements,
        },
        simulation::{civ_tick, Simulation},
        transport::{
            networks,
            road_net::{self, Dest, NetKind},
            village_roads,
        },
        tribes::eras::Era,
        war::{
            diplomacy::Exchange,
            relations::MemoryKind,
            warfare::{BattleOutcome, BattleScale, TreatyKind},
        },
    },
    world::{
        grid::{self, TrailKind, WorldGrid},
        tiles::Tile,
    },
};
use rand::RngExt;
use std::collections::BTreeSet;

impl Dimensions for Map {
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    const ROAD_NONE: u8 = grid::ROAD_NONE;
    const ROAD_TRACK: u8 = grid::ROAD_TRACK;
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
    fn idx(x: i32, y: i32) -> usize {
        WorldGrid::idx(x, y)
    }
}

impl From<Era> for Age {
    fn from(era: Era) -> Self {
        Self::ALL[era as usize]
    }
}

impl From<Age> for Era {
    fn from(age: Age) -> Self {
        crate::sim::tribes::eras::LADDER[age as usize]
    }
}

impl BuildingKind {
    pub fn era_unlock(self) -> Era {
        self.unlocked_in().into()
    }
}

/// The work people of a town are drawn to.
impl TownRole {
    pub fn skill(self) -> Option<Skill> {
        match self {
            TownRole::Farming => Some(Skill::Farming),
            TownRole::Harbour => Some(Skill::Fishing),
            TownRole::Mining => Some(Skill::Quarrying),
            TownRole::Timber => Some(Skill::Woodcutting),
            _ => None,
        }
    }
}

impl Ground for WorldGrid {
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
    fn road_at(&self, x: i32, y: i32) -> u8 {
        self.road_at(x, y)
    }
    fn fertility_at(&self, x: i32, y: i32) -> f32 {
        self.fertility_at(x, y)
    }
    fn wooded(&self, x: i32, y: i32) -> bool {
        self.biome_at(x, y).wooded()
    }
    fn is_wet(&self, x: i32, y: i32) -> bool {
        self.is_wet(self.get(x, y), x, y)
    }
    fn open_water_around(&self, x: i32, y: i32, width: u8, height: u8) -> usize {
        self.open_water_around(x, y, width, height)
    }
    fn open_water_on_sides(&self, x: i32, y: i32, width: u8, height: u8) -> usize {
        self.open_water_on_sides(x, y, width, height)
    }
    fn drain(&mut self, x: i32, y: i32) {
        self.depth[WorldGrid::idx(x, y)] = 0.0;
    }
    fn make_barren(&mut self, x: i32, y: i32) {
        self.fertility[WorldGrid::idx(x, y)] = 0.0;
    }
    fn lay_track(&mut self, x: i32, y: i32) {
        self.road[WorldGrid::idx(x, y)] = grid::ROAD_TRACK;
    }
    fn wear_path(&mut self, x: i32, y: i32, strength: f32) {
        self.leave_trail(x, y, TrailKind::Path, strength);
    }
}

impl Character for Organism {
    fn alive(&self) -> bool {
        self.alive
    }
    fn id(&self) -> Sym {
        self.id
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn lineage_id(&self) -> Sym {
        self.lineage_id
    }
    fn age(&self) -> u32 {
        self.age
    }
    fn grown(&self) -> bool {
        self.age_stage() == AgeStage::Adult
    }
    fn is_child(&self) -> bool {
        self.age_stage() == AgeStage::Child
    }
    fn is_woman(&self) -> bool {
        self.sex == Sex::Female
    }
    fn can_teach(&self) -> bool {
        self.age_stage().can_teach()
    }
    fn can_have_children(&self) -> bool {
        self.age_stage().can_reproduce()
    }
    fn is_leader(&self) -> bool {
        self.office.is_leader()
    }
    fn step_down(&mut self) {
        self.office.lead(false);
    }
    fn has_partner(&self) -> bool {
        self.partner_id.is_some()
    }
    fn child_of(&self, parent: Sym) -> bool {
        self.parent_id == parent || self.father_id.as_deref() == Some(parent.as_str())
    }
    fn aspiration(&self) -> &str {
        &self.aspiration
    }
    fn curiosity(&self) -> f32 {
        self.traits.curiosity
    }
    fn social_tendency(&self) -> f32 {
        self.traits.social_tendency
    }
    fn aggression(&self) -> f32 {
        self.traits.aggression
    }
    fn resilience(&self) -> f32 {
        self.traits.resilience
    }
}

impl Wellbeing for Organism {
    fn health(&self) -> f32 {
        self.health
    }
    fn set_health(&mut self, value: f32) {
        self.health = value;
    }
    fn energy(&self) -> f32 {
        self.energy
    }
    fn set_energy(&mut self, value: f32) {
        self.energy = value;
    }
    fn comfort(&self) -> f32 {
        self.comfort
    }
    fn set_comfort(&mut self, value: f32) {
        self.comfort = value;
    }
    fn hope(&self) -> f32 {
        self.hope
    }
    fn set_hope(&mut self, value: f32) {
        self.hope = value;
    }
    fn fear_level(&self) -> f32 {
        self.fear_level
    }
    fn set_fear_level(&mut self, value: f32) {
        self.fear_level = value;
    }
    fn boredom(&self) -> f32 {
        self.boredom
    }
    fn set_boredom(&mut self, value: f32) {
        self.boredom = value;
    }
    fn loneliness(&self) -> f32 {
        self.loneliness
    }
    fn set_loneliness(&mut self, value: f32) {
        self.loneliness = value;
    }
    fn grief_ticks(&self) -> u32 {
        self.grief_ticks
    }
    fn set_grief_ticks(&mut self, value: u32) {
        self.grief_ticks = value;
    }
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn ease_sickness(&mut self, amount: f32) {
        self.sickness.ease(amount);
    }
    fn hurt_in_disaster(&mut self, tick: u64) {
        self.mark_harm(Harm::Disaster, tick);
    }
}

impl Belongings for Organism {
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn pay(&mut self, coins: u32) {
        self.belongings.spend(coins);
    }
    fn earn(&mut self, coins: u32) {
        self.belongings.earn(coins);
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn take_food(&mut self, meals: u8) {
        self.belongings.take_food(meals);
    }
    fn add_food(&mut self, meals: u8) {
        self.belongings.add_food(meals);
    }
    fn hold_food(&mut self, meals: u8) {
        self.belongings.set_food(meals);
    }
    fn inv_wood(&self) -> u8 {
        self.belongings.wood()
    }
    fn take_wood(&mut self, amount: u8) {
        self.belongings.take_wood(amount);
    }
    fn add_wood(&mut self, amount: u8) {
        self.belongings.add_wood(amount);
    }
    fn inv_stone(&self) -> u8 {
        self.belongings.stone()
    }
    fn take_stone(&mut self, amount: u8) {
        self.belongings.take_stone(amount);
    }
    fn add_stone(&mut self, amount: u8) {
        self.belongings.add_stone(amount);
    }
    fn provisions(&self) -> u8 {
        self.belongings
            .tools()
            .get("winter_provisions")
            .copied()
            .unwrap_or(0)
    }
    fn has_tool(&self, tool: &str) -> bool {
        self.has_tool(tool)
    }
    fn furniture(&self) -> &[String] {
        &self.home_furniture
    }
    fn furnish(&mut self, piece: String) {
        self.home_furniture.push(piece);
    }
    fn choose_home_style(&mut self, seed: u32) {
        if self.home_style_seed == 0 {
            self.home_style_seed = seed;
        }
    }
}

impl Whereabouts for Organism {
    fn x(&self) -> f32 {
        self.x
    }
    fn y(&self) -> f32 {
        self.y
    }
    #[cfg(test)]
    fn stand_at(&mut self, x: f32, y: f32) {
        self.x = x;
        self.y = y;
    }
    fn home_x(&self) -> f32 {
        self.home_x
    }
    fn home_y(&self) -> f32 {
        self.home_y
    }
    fn move_home(&mut self, x: f32, y: f32) {
        self.home_x = x;
        self.home_y = y;
    }
    fn riding(&self) -> bool {
        self.travel.mounted_vehicle().is_some()
    }
    fn water_ticks(&self) -> u32 {
        self.water_ticks
    }
    fn travelling(&self) -> bool {
        self.journey.is_some()
    }
    fn destination(&self) -> Option<(i32, i32)> {
        self.journey.as_ref().map(|j| j.target)
    }
    fn errand(&self) -> Option<&str> {
        self.journey.as_ref().map(|j| j.description.as_str())
    }
    fn begin_journey(&mut self, to: (i32, i32), description: &str, tick: u64) {
        self.begin_journey(to, description, tick);
    }
    fn march_prepared(&mut self, steps: Option<Steps>, to: (i32, i32), description: &str, tick: u64) -> bool {
        self.march_prepared(steps, to, description, tick)
    }
    fn stop_journey(&mut self) {
        self.journey = None;
    }
    fn stop_wandering(&mut self) {
        self.wander_target = None;
    }
    fn under_orders(&self, now: u64) -> bool {
        self.directive_until > now
    }
}

impl Craft for Organism {
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn take_trade(&mut self, trade: &str) {
        self.belongings.set_specialty(Some(trade.to_owned()));
    }
    fn seeks_work(&self) -> bool {
        market::seeks_work(self)
    }
    fn leave_work(&mut self) {
        self.work = None;
    }
    fn fetch_stone_until(&mut self, tick: u64) {
        self.fetch_stone_until = tick;
    }
    fn forget_last_action(&mut self) {
        self.last_action = None;
    }
    fn knows(&self, what: &str) -> bool {
        self.knowledge.discoveries().contains(what)
    }
    fn discover(&mut self, what: &str) {
        self.discover(what);
    }
    fn literacy(&self) -> f32 {
        self.knowledge.literacy()
    }
    fn practise_reading(&mut self, amount: f32) {
        self.knowledge.practise_reading(amount, 1.0);
    }
    fn piety(&self) -> f32 {
        self.heritage.piety()
    }
    fn set_piety(&mut self, value: f32) {
        self.heritage.devotion(value);
    }
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick);
    }
    fn set_thought(&mut self, text: String) {
        self.thought = text;
    }
    fn log_life_rel(
        &mut self,
        tick: u64,
        kind: &str,
        text: String,
        other: Option<String>,
        other_name: Option<String>,
    ) {
        self.log_life_rel(tick, kind, text, other, other_name);
    }
}

impl Ties for Organism {
    fn is_friend(&self, id: &str) -> bool {
        self.friends.contains_key(id)
    }
    fn close_kin(&self, other: &Self) -> bool {
        lessons::close_kin(self, other)
    }
    fn trust_in(&self, id: &str) -> f32 {
        self.org_trust.get(id).copied().unwrap_or(0.0)
    }
    fn trust_more(&mut self, id: &str, amount: f32) {
        let trust = self.org_trust.entry(id.to_owned()).or_default();
        *trust = (*trust + amount).min(1.);
    }
    fn attitude_toward(&self, tribe: &str) -> f32 {
        self.attitude_toward(tribe)
    }
    fn join_people(&mut self, tribe: Sym) {
        tongues::join_people(self, tribe);
    }
}

impl Resident for Organism {}

impl Residents for Simulation {
    type Person = Organism;
    fn people(&self) -> &[Organism] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut [Organism] {
        &mut self.organisms
    }
    fn living(&self) -> impl Iterator<Item = (usize, &Organism)> {
        self.living()
    }
    fn population_limit(&self) -> usize {
        self.population_limit()
    }
    fn barred_from_work(&self, person: &Organism) -> bool {
        self.barred_from_work(person)
    }
    fn practise_building(&mut self, who: usize, crew: &[usize]) {
        self.practise_skill(who, Skill::Building, true, crew);
    }
    fn trade_at(&self, kind: BuildingKind) -> Option<(Age, &'static str)> {
        callings::workshop_pull(kind.into()).map(|trade| (Era::from(trade.era_unlock()).into(), trade.name()))
    }
    fn closes_after(&self) -> u8 {
        gatherings::CLOSE_AFTER
    }
}

impl Terrain for Simulation {
    type Ground = WorldGrid;
    fn ground(&self) -> &WorldGrid {
        &self.grid
    }
    fn ground_mut(&mut self) -> &mut WorldGrid {
        &mut self.grid
    }
    fn set(&mut self, x: i32, y: i32, tile: Tile) {
        self.grid.set(x, y, tile);
    }
    fn fire_intensity(&self, x: i32, y: i32) -> f32 {
        self.grid.fire_intensity(x, y)
    }
    fn hazard_at(&self, x: i32, y: i32) -> f32 {
        self.grid.hazard_at(x, y)
    }
    fn flood_ground(&self, kind: BuildingKind, x: i32, y: i32) -> bool {
        self.flood_ground(kind, x, y)
    }
    fn storm(&self) -> f32 {
        let weather = self.nature.weather();
        if weather.kind == 2 {
            weather.effective_intensity(self.tick_count)
        } else {
            0.0
        }
    }
    fn scarce_season(&self) -> bool {
        self.season() == "scarcity"
    }
    fn is_good_land_target(&self, x: i32, y: i32) -> bool {
        self.is_good_land_target(x, y)
    }
    fn nearest_land_from(&self, x: i32, y: i32, radius: i32) -> Option<(i32, i32)> {
        self.nearest_land_from(x, y, radius)
    }
    fn well_within_reach(&self, x: i32, y: i32) -> bool {
        build_well::well_within_reach(self, x, y)
    }
}

impl Ways for Simulation {
    fn plan_road(&self, from: [i32; 2], to: [i32; 2]) -> Option<Vec<[i32; 2]>> {
        village_roads::plan_road(&self.grid, from, to)
    }
    fn plan_routes(&self, trips: &[Trip]) -> Vec<Option<Steps>> {
        crate::sim::par::plan_routes(&self.grid, trips)
    }
    fn road_between(&self, from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]> {
        road_net::caravan_way(self, from, to)
            .map(|way| road_net::cells_along(self, &way.legs))
            .unwrap_or_default()
    }
    fn roads_at(&self, town: u32, centre: [i32; 2]) -> usize {
        self.transport
            .roads()
            .edges
            .iter()
            .filter(|e| {
                e.kind == NetKind::Road
                    && matches!(e.dest, Dest::Town | Dest::Partner)
                    && e.complete()
                    && (e.from_town == town || e.to_town == Some(town) || e.from == centre || e.to == centre)
            })
            .count()
    }
    fn has_long_road(&self, tribe: Sym, modern: bool) -> bool {
        self.transport.roads().edges.iter().any(|e| {
            e.kind == NetKind::Road
                && e.owner == tribe.as_str()
                && e.complete()
                && e.path.len() >= 5
                && (!modern || e.grade >= 2)
                && e.path
                    .iter()
                    .all(|&[x, y]| matches!(self.grid.road_at(x, y), grid::ROAD_TRACK | grid::ROAD_BRIDGE))
        })
    }
    fn wear_road(&mut self, tiles: &[[i32; 2]]) {
        road_net::wear_cells(self, tiles);
    }
    fn way_blocks(&self, kind: BuildingKind, road: u8) -> bool {
        networks::way_blocks(kind.into(), road)
    }
    fn orphans(&self) -> FxHashMap<u32, f32> {
        networks::orphans(self)
    }
}

impl Tribes for Simulation {
    fn age(&self, tribe: &str) -> Age {
        self.era(tribe).into()
    }
    fn age_since(&self, tribe: Sym) -> u64 {
        self.tribes.era_starts().get(&tribe).copied().unwrap_or(0)
    }
    fn recovery_goal(&self, tribe: Sym) -> Option<Age> {
        self.tribes.recovery_ceiling().get(&tribe).map(|&era| era.into())
    }
    fn recovering(&self) -> Vec<Sym> {
        self.tribes.recovery_ceiling().keys().copied().collect()
    }
    fn population(&self, tribe: &str) -> usize {
        civ_tick::lineage_pop(self, tribe)
    }
    fn peak_population(&self, tribe: &str) -> u32 {
        self.tribes.peaks().get(tribe).copied().unwrap_or(0)
    }
    fn lineage_center(&self, tribe: &str) -> (i32, i32) {
        civ_tick::lineage_center(self, tribe)
    }
    fn known_name(&self, tribe: &str) -> Option<&str> {
        self.tribes.names().get(tribe).map(String::as_str)
    }
    fn capitals(&self) -> BTreeSet<u32> {
        self.tribes.crowns().nations().iter().map(|n| n.capital).collect()
    }
    fn treasury(&self, tribe: &str) -> Option<u64> {
        self.tribes.governments().get(tribe).map(|g| g.treasury)
    }
    fn spend_treasury(&mut self, tribe: &str, coins: u64) {
        self.tribes.pay_from_treasury(tribe, coins);
    }
    fn faith(&self, tribe: &str) -> Option<i32> {
        self.divine.prayers().faith.get(tribe).copied()
    }
    fn understanding(&self, a: &str, b: &str) -> f32 {
        tongues::understanding(self, a, b)
    }
    fn taken_in(&mut self, tribe: &str) {
        self.tribes.forget_peak(tribe);
        self.divine.lift_warning(tribe);
    }
}

impl Peace for Simulation {
    fn same_side(&self, a: &str, b: &str) -> bool {
        self.same_side(a, b)
    }
    fn at_war_with(&self, a: &str, b: &str) -> bool {
        self.war
            .diplomacy()
            .wars
            .iter()
            .any(|w| w.active() && w.opposes(a, b))
    }
    fn friendly_treaty(&self, a: &str, b: &str) -> bool {
        self.war.treaties().iter().any(|t| {
            t.signed_tick <= self.tick_count
                && t.expires_tick > self.tick_count
                && matches!(
                    t.kind,
                    TreatyKind::Alliance | TreatyKind::Defensive | TreatyKind::Trade
                )
                && ((t.lineage_a == a && t.lineage_b == b) || (t.lineage_a == b && t.lineage_b == a))
        })
    }
    fn standing(&self, holder: &str, other: &str) -> f32 {
        self.war.diplomacy().relations.standing(holder, other)
    }
    fn remember(&mut self, holder: &str, other: &str, what: Memory, change: f32) {
        let kind = match what {
            Memory::Relief => MemoryKind::Relief,
            Memory::Gift => MemoryKind::Gift,
            Memory::Betrayal => MemoryKind::Betrayal,
        };
        self.remember(holder, other, kind, change);
    }
    fn road_closed_by_war(&self, a: &str, b: &str) -> bool {
        market::road_closed_by_war(self, a, b)
    }
    fn fought_within(&self, tribe: &str, ticks: u64) -> bool {
        self.war.battles().iter().any(|battle| {
            battle.ended_tick.unwrap_or(self.tick_count) + ticks >= self.tick_count
                && (battle.attackers.iter().any(|l| l == tribe)
                    || battle.defenders.iter().any(|l| l == tribe))
        })
    }
    fn battles_near(&self, at: (i32, i32), reach: i32) -> Vec<Fight> {
        self.war
            .battles()
            .iter()
            .filter(|battle| {
                battle.ended_tick.is_none()
                    && (at.0 - battle.location.0).abs() + (at.1 - battle.location.1).abs() <= reach
            })
            .map(|battle| match battle.scale {
                BattleScale::Skirmish => Fight::Skirmish,
                BattleScale::Raid => Fight::Raid,
                BattleScale::Siege => Fight::Siege,
                BattleScale::Battle => Fight::Battle,
                BattleScale::War => Fight::War,
            })
            .collect()
    }
    fn losing_near(&self, tribe: &str, centre: [i32; 2], reach: i32, ticks: u64) -> bool {
        self.war.battles().iter().any(|b| {
            let lost = b
                .ended_tick
                .is_some_and(|t| self.tick_count.saturating_sub(t) <= ticks)
                && b.outcome == Some(BattleOutcome::AttackerVictory);
            let losing = b.ended_tick.is_none() && b.initial_a > b.initial_d.saturating_mul(2);
            (lost || losing)
                && b.defenders.iter().any(|d| d == tribe)
                && (b.location.0 - centre[0])
                    .abs()
                    .max((b.location.1 - centre[1]).abs())
                    <= reach
        })
    }
    fn conquests(&self) -> Vec<(String, String, (i32, i32))> {
        self.war
            .battles()
            .iter()
            .filter(|b| b.ended_tick == Some(self.tick_count))
            .filter_map(|b| {
                let (loser, winner) = match b.outcome {
                    Some(BattleOutcome::AttackerVictory) => (b.defenders.first()?, b.attackers.first()?),
                    Some(BattleOutcome::DefenderVictory) => (b.attackers.first()?, b.defenders.first()?),
                    _ => return None,
                };
                (loser != winner).then(|| (loser.clone(), winner.clone(), b.location))
            })
            .collect()
    }
}

impl Livelihood for Simulation {
    fn in_recession(&self, tribe: &str) -> bool {
        self.economy.in_recession(tribe)
    }
    fn earn_market(&mut self, tribe: &str, coins: u32) {
        self.economy.earn(tribe, u64::from(coins));
    }
    fn food_on_the_way(&self) -> (BTreeSet<[i32; 2]>, BTreeSet<String>) {
        let caravans = self.economy.caravans();
        let carts = caravans
            .iter()
            .filter(|c| c.cargo == "food" && matches!(c.kind, CaravanKind::Relief | CaravanKind::Supply))
            .map(|c| c.to)
            .collect();
        let relief = caravans
            .iter()
            .filter(|c| c.kind == CaravanKind::Relief)
            .map(|c| c.receiver_lineage.clone())
            .collect();
        (carts, relief)
    }
    fn trade_routes_at(&self, centre: [i32; 2], deliveries: u32, reach: i32) -> usize {
        let near = |end: [i32; 2]| (end[0] - centre[0]).abs().max((end[1] - centre[1]).abs()) <= reach;
        self.economy
            .trade_routes()
            .iter()
            .filter(|r| r.deliveries >= deliveries && (near(r.a_center) || near(r.b_center)))
            .count()
    }
    fn has_fields(&self, tribe: &str) -> bool {
        self.farming.farms().iter().any(|f| f.owner_lineage == tribe)
    }
    fn fields_of(&self, tribe: &str) -> usize {
        self.farming
            .farms()
            .iter()
            .filter(|f| f.owner_lineage == tribe)
            .count()
    }
    fn fields(&self) -> impl Iterator<Item = (i32, i32)> {
        self.farming.farms().iter().map(|f| (f.x, f.y))
    }
    fn ruin_near(&self, at: [i32; 2], reach: i32) -> Option<[i32; 2]> {
        let distance = |r: [i32; 2]| (r[0] - at[0]).abs().max((r[1] - at[1]).abs());
        self.farming
            .land()
            .ruins
            .iter()
            .filter(|r| distance(r.center) <= reach)
            .min_by_key(|r| (distance(r.center), r.id))
            .map(|r| r.center)
    }
    fn resettle_ruin(&mut self, tribe: &str, at: [i32; 2]) -> Option<[i32; 2]> {
        self.resettle_ruin(tribe, at)
    }
    fn herd(&self, tribe: &str) -> usize {
        village_livestock::head_of(self, tribe)
    }
    fn note_abandoned_towns(&mut self, dropped: &[Town]) {
        self.note_abandoned_towns(dropped);
    }
}

impl Chronicle for Simulation {
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn roll(&mut self) -> f32 {
        self.rng.random()
    }
    fn pick(&mut self, count: usize) -> usize {
        self.rng.random_range(0..count)
    }
    fn event(&mut self, kind: &str, who: &str, what: &str) {
        push_event(&mut self.events, self.tick_count, kind, who, what);
    }
    fn headline(&mut self, line: String) {
        self.add_headline((self.tick_count, line));
    }
    fn count_gift(&mut self) {
        self.history.gifts_total += 1;
    }
    fn count_role_building(&mut self) {
        self.war.record(Exchange::RoleBuildings);
    }
    fn count_role_change(&mut self) {
        self.war.record(Exchange::RoleChanges);
    }
}

impl World for Simulation {
    fn settlements(&self) -> &Settlements {
        &self.settlements
    }
    fn settlements_mut(&mut self) -> &mut Settlements {
        &mut self.settlements
    }
    fn split(&mut self) -> (&mut Settlements, &[Organism], &WorldGrid) {
        (&mut self.settlements, &self.organisms, &self.grid)
    }
}

impl Simulation {
    pub fn infrastructure_gaps(&self, owner: Sym, target: Era) -> Vec<&'static str> {
        infrastructure::infrastructure_gaps(self, owner, target.into())
    }
    /// How many towns there are and how they are laid out.
    pub fn town_counts(&self) -> town::TownCounts {
        town::town_counts(self)
    }
    pub fn town_centres(&self) -> Vec<(u32, [i32; 2])> {
        town::town_centres(self)
    }
    pub fn lineage_centres(&self) -> Vec<(String, [i32; 2])> {
        town::lineage_centres(self)
    }
    pub(crate) fn tick_migrations(&mut self) {
        migration::tick_migrations(self);
    }
    pub(crate) fn tick_refugees(&mut self) {
        refugees::tick_refugees(self);
    }
    pub(crate) fn tick_settlements(&mut self) {
        territory::tick_settlements(self);
    }
    pub(crate) fn claim_territory(&mut self, tribe: &str, x: i32, y: i32, radius: i32) {
        territory::claim_territory(self, tribe, x, y, radius);
    }
    pub(crate) fn apply_conquests(&mut self) {
        territory::apply_conquests(self);
    }
    #[cfg(test)]
    pub(crate) fn score_town_roles(&mut self) {
        town_roles::score_town_roles(self);
    }
    pub(crate) fn home_town_role(&self, who: usize) -> TownRole {
        town_roles::home_town_role(self, who)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ages_match_the_eras_by_name() {
        for (age, era) in Age::ALL.iter().zip(crate::sim::tribes::eras::LADDER) {
            assert_eq!(format!("{age:?}"), format!("{era:?}"));
            assert_eq!(Age::from(era), *age);
            assert_eq!(Era::from(*age), era);
        }
    }
}
