//! Lets people see the land, the buildings and the other domains.

use crate::{
    hashing::{FxHashMap, FxHashSet},
    intern::Sym,
    organism::{
        animal::AnimalKind,
        columns::OrganismColumns,
        gear::Gear,
        lessons::{Lesson, Lessons},
        organism::{Discoveries, Organism, Sex},
        skills::Skill,
        vocabulary::Vocabulary,
    },
    sim::{
        actions,
        adapters::economy as market,
        culture::tongues,
        nature::world_events::push_event,
        people::{
            self,
            ports::{self, *},
            routine::{Activity, RoutineStep},
            wander::KinCrowd,
            People,
        },
        settlements::{
            buildings::{BuildingFunction, BuildingKind},
            migration::MigrationCause,
            snapshots, village_stores,
        },
        simulation::{Event, History, Simulation},
        spatial::SpatialIndex,
        transport::{transportation::TransportKind, waymarks},
        tribes::{eras::Era, government::LawKind, hard_winters},
        war::{
            relations::MemoryKind,
            warfare::{self, TreatyKind},
        },
    },
    world::{
        grid::{self, WorldGrid},
        tiles::{self, Tile},
    },
};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, VecDeque};

impl Dimensions for Map {
    const WIDTH: usize = grid::WIDTH;
    const HEIGHT: usize = grid::HEIGHT;
    fn in_bounds(x: i32, y: i32) -> bool {
        WorldGrid::in_bounds(x, y)
    }
    fn clamp(x: i32, y: i32) -> Place {
        grid::clamp_to_map(x, y)
    }
}

impl From<Era> for ports::Era {
    fn from(era: Era) -> Self {
        Self::ALL[era as usize]
    }
}

impl From<ports::Era> for Era {
    fn from(era: ports::Era) -> Self {
        crate::sim::tribes::eras::LADDER[era as usize]
    }
}

impl From<BuildingKind> for ports::BuildingKind {
    fn from(kind: BuildingKind) -> Self {
        Self::ALL[kind as usize]
    }
}

#[cfg(test)]
impl From<ports::BuildingKind> for BuildingKind {
    fn from(kind: ports::BuildingKind) -> Self {
        BuildingKind::all()[kind as usize]
    }
}

fn law(law: Law) -> LawKind {
    match law {
        Law::ChildLabour => LawKind::ChildLabour,
        Law::Marriage => LawKind::Marriage,
        Law::SafetyNet => LawKind::SafetyNet,
        Law::FreedomOfSpeech => LawKind::FreedomOfSpeech,
    }
}

fn seen(b: &crate::sim::settlements::buildings::Building) -> Building {
    Building {
        id: b.id,
        kind: b.kind.into(),
        owner_lineage: b.owner_lineage,
        x: b.x,
        y: b.y,
        size: b.footprint(),
        stock: b.stock,
        damage: b.damage,
        decorative: b.decorative,
        complete: b.is_complete(),
        ruined: b.is_ruined(),
        opens: b.kind.era_unlock().into(),
        market: b.kind.function() == BuildingFunction::Trade,
    }
}

impl Facets for Organism {
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn set_infection(&mut self, level: f32) {
        self.sickness.set_infection(level);
    }
    fn ease_sickness(&mut self, by: f32) {
        self.sickness.ease(by);
    }
    fn shake_off_sickness(&mut self, keep: f32) {
        self.sickness.fade(keep);
    }
    fn piety(&self) -> f32 {
        self.heritage.piety()
    }
    fn set_piety(&mut self, level: f32) {
        self.heritage.devotion(level);
    }
    fn vocabulary(&self) -> &Vocabulary {
        self.heritage.vocabulary()
    }
    fn speech(&mut self) -> &mut Vocabulary {
        self.heritage.speech()
    }
    fn adopt_words(&mut self, words: Vocabulary) {
        self.heritage.adopt_words(words);
    }
    fn preserve_speech(&mut self) {
        self.heritage.preserve_speech();
    }
    fn raise_among(&mut self, mother: &Self, people: &[Self], tick: u64) {
        tongues::raise_among(self, mother, people, tick);
    }
    fn understands(&self, other: &Self) -> f32 {
        tongues::between(self, other)
    }
    fn found_people(&mut self, tribe: Sym) {
        tongues::found_people(self, tribe);
    }
    fn speak_as_one(people: &mut [Self]) {
        tongues::speak_as_one(people);
    }
    fn discoveries(&self) -> &Discoveries {
        self.knowledge.discoveries()
    }
    fn discoveries_mut(&mut self) -> &mut Discoveries {
        self.knowledge.discoveries_mut()
    }
    fn lessons(&self) -> &Lessons {
        self.knowledge.lessons()
    }
    fn lessons_mut(&mut self) -> &mut Lessons {
        self.knowledge.lessons_mut()
    }
    fn literacy(&self) -> f32 {
        self.knowledge.literacy()
    }
    fn set_literacy(&mut self, level: f32) {
        self.knowledge.set_literacy(level);
    }
    fn practise_reading(&mut self, by: f32, cap: f32) {
        self.knowledge.practise_reading(by, cap);
    }
    fn degrees(&self) -> &[String] {
        self.knowledge.degrees()
    }
    fn attend_school(&mut self, ticks: u32) {
        self.knowledge.attend_school(ticks);
    }
    fn study(&mut self, ticks: u32) {
        self.knowledge.study(ticks);
    }
    fn university_ticks(&self) -> u32 {
        self.knowledge.university_ticks()
    }
    fn graduate(&mut self) {
        self.knowledge.graduate();
    }
    fn attitudes(&self) -> &BTreeMap<Sym, f32> {
        self.conflict.attitudes()
    }
    fn feel(&mut self, tribe: Sym, attitude: f32) {
        self.conflict.feel(tribe, attitude);
    }
    fn resent(&mut self, tribe: Sym, by: f32) {
        self.conflict.resent(tribe, by);
    }
    fn challenged(&mut self, tick: u64) {
        self.conflict.challenged(tick);
    }
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn earn(&mut self, amount: u32) {
        self.belongings.earn(amount);
    }
    fn spend(&mut self, amount: u32) {
        self.belongings.spend(amount);
    }
    fn water(&self) -> u8 {
        self.belongings.water()
    }
    fn set_water(&mut self, amount: u8) {
        self.belongings.set_water(amount);
    }
    fn add_water(&mut self, amount: u8) {
        self.belongings.add_water(amount);
    }
    fn take_water(&mut self, amount: u8) {
        self.belongings.take_water(amount);
    }
    fn food(&self) -> u8 {
        self.belongings.food()
    }
    fn set_food(&mut self, amount: u8) {
        self.belongings.set_food(amount);
    }
    fn add_food(&mut self, amount: u8) {
        self.belongings.add_food(amount);
    }
    fn take_food(&mut self, amount: u8) {
        self.belongings.take_food(amount);
    }
    fn wood(&self) -> u8 {
        self.belongings.wood()
    }
    fn set_wood(&mut self, amount: u8) {
        self.belongings.set_wood(amount);
    }
    fn add_wood(&mut self, amount: u8) {
        self.belongings.add_wood(amount);
    }
    fn take_wood(&mut self, amount: u8) {
        self.belongings.take_wood(amount);
    }
    fn stone(&self) -> u8 {
        self.belongings.stone()
    }
    fn add_stone(&mut self, amount: u8) {
        self.belongings.add_stone(amount);
    }
    fn take_stone(&mut self, amount: u8) {
        self.belongings.take_stone(amount);
    }
    fn tools(&self) -> &BTreeMap<String, u8> {
        self.belongings.tools()
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn set_specialty(&mut self, trade: Option<String>) {
        self.belongings.set_specialty(trade);
    }
    fn mounted_vehicle(&self) -> Option<u32> {
        self.travel.mounted_vehicle()
    }
    fn seeks_work(&self) -> bool {
        market::seeks_work(self)
    }
    fn can_build(&self) -> bool {
        crate::sim::settlements::construction::can_work_on_construction(self)
    }
    fn is_elder(&self) -> bool {
        self.office.is_elder()
    }
    fn become_elder(&mut self) {
        self.office.serve_as_elder(true);
    }
    fn is_leader(&self) -> bool {
        self.office.is_leader()
    }
    fn done_once(action: usize) -> bool {
        actions::once_per_decision(action)
    }
}

impl Ground for WorldGrid {
    fn get(&self, x: i32, y: i32) -> Tile {
        self.get(x, y)
    }
    fn biome_at(&self, x: i32, y: i32) -> Biome {
        match self.biome_at(x, y) {
            tiles::Biome::Volcanic => Biome::Volcanic,
            tiles::Biome::Tundra => Biome::Tundra,
            tiles::Biome::Desert => Biome::Desert,
            tiles::Biome::Grassland => Biome::Grassland,
            tiles::Biome::Wetland => Biome::Wetland,
            tiles::Biome::Forest => Biome::Forest,
            tiles::Biome::Jungle => Biome::Jungle,
            tiles::Biome::Savanna => Biome::Savanna,
            tiles::Biome::Taiga => Biome::Taiga,
            tiles::Biome::Badlands => Biome::Badlands,
        }
    }
    fn fertility_at(&self, x: i32, y: i32) -> f32 {
        self.fertility_at(x, y)
    }
    fn hazard_at(&self, x: i32, y: i32) -> f32 {
        self.hazard_at(x, y)
    }
    fn depth_at(&self, x: i32, y: i32) -> f32 {
        self.depth_at(x, y)
    }
    fn temp_at(&self, x: i32, y: i32) -> f32 {
        self.temp_at(x, y)
    }
    fn is_wet(&self, tile: Tile, x: i32, y: i32) -> bool {
        self.is_wet(tile, x, y)
    }
    fn water_beside(&self, x: i32, y: i32) -> Option<Place> {
        self.water_beside(x, y)
    }
    fn nearest_visible(&self, who: &Organism, tile: Tile, reach: i32) -> Option<Place> {
        who.nearest_visible(self, tile, reach)
    }
    fn nearest_visible_where(
        &self,
        who: &Organism,
        tile: Tile,
        reach: i32,
        accept: impl Fn(Place) -> bool,
    ) -> Option<Place> {
        who.nearest_visible_where(self, tile, reach, accept)
    }
    fn toward(&self, who: &Organism, target: Place) -> usize {
        who.toward(target, self)
    }
    fn drinks_here(&self, who: &Organism) -> Option<Place> {
        who.drinks_here(self)
    }
    fn clean_water(&self, who: &Organism) -> Option<Place> {
        who.clean_water(self)
    }
    fn known_water(
        &self,
        who: &Organism,
        danger: &FxHashMap<Place, f32>,
        urgency: f32,
        accept: impl Fn(Place) -> bool,
    ) -> Option<Place> {
        who.known_water(self, danger, urgency, accept)
    }
}

impl Nearby for SpatialIndex {
    fn query(&self, x: i32, y: i32, radius: i32) -> Vec<usize> {
        self.query(x, y, radius)
    }
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>) {
        self.query_into(x, y, radius, out);
    }
    fn ordered_nearby<'a>(
        &self,
        people: &'a [Organism],
        x: f32,
        y: f32,
        radius: i32,
    ) -> impl Iterator<Item = (usize, &'a Organism)> {
        self.ordered_nearby(people, x, y, radius)
    }
}

impl News for VecDeque<Event> {
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str) {
        push_event(self, tick, kind, who, detail);
    }
}

impl Records for History {
    fn birth(&mut self, tick: u64) {
        self.births += 1;
        self.record_birth(tick);
    }
    fn alliance(&mut self) {
        self.alliances_formed += 1;
    }
    fn gift(&mut self, giver: String, receiver: String) {
        self.gifts_total += 1;
        self.tribe_gifts.push((giver, receiver));
    }
    fn challenge(&mut self) {
        self.challenges_total += 1;
    }
    fn quarrel(&mut self, struck: String, striker: String) {
        self.tribe_quarrels.push((struck, striker));
    }
}

impl Society for Simulation {
    type Index = SpatialIndex;
    type Events = VecDeque<Event>;
    fn people(&self) -> &[Organism] {
        &self.organisms
    }
    fn people_mut(&mut self) -> &mut Vec<Organism> {
        &mut self.organisms
    }
    fn life(&self) -> &People {
        &self.people
    }
    fn life_mut(&mut self) -> &mut People {
        &mut self.people
    }
    fn columns(&self) -> &OrganismColumns {
        &self.organism_columns
    }
    fn columns_mut(&mut self) -> &mut OrganismColumns {
        &mut self.organism_columns
    }
    fn telling(&mut self) -> (&mut [Organism], &mut VecDeque<Event>) {
        (&mut self.organisms, &mut self.events)
    }
    fn refresh_lineages(&mut self) {
        self.organism_columns.refresh_lineages(&self.organisms);
    }
    fn crowd_index(&self, size: i32) -> SpatialIndex {
        SpatialIndex::build_columns(&self.organism_columns, size)
    }
    fn around(&self, size: i32) -> SpatialIndex {
        SpatialIndex::build(&self.organisms, size)
    }
    fn population_limit(&self) -> usize {
        self.population_limit()
    }
    fn accommodate_arrivals(&mut self) {
        self.accommodate_arrivals();
    }
    fn pay_respects(&mut self, who: usize) {
        self.pay_respects(who);
    }
    fn reach_scouted_land(&mut self, who: usize) {
        self.reach_scouted_land(who);
    }
    fn is_scouting(&self, journey: &str) -> bool {
        waymarks::is_scouting(journey)
    }
    fn aboard(&self) -> FxHashSet<&str> {
        let vehicles = self.transport.vehicles().iter();
        vehicles
            .flat_map(|v| v.occupants.iter().map(String::as_str))
            .collect()
    }
    fn steers_boat_at(&self, who: Sym, x: i32, y: i32) -> bool {
        self.transport.vehicles().iter().any(|v| {
            v.kind == TransportKind::Boat
                && v.x == x
                && v.y == y
                && v.occupants.first().is_some_and(|id| who == *id)
        })
    }
    fn note_rescue(&mut self) {
        self.nature.waters_mut().stats.rescues += 1;
    }
}

impl Surroundings for Simulation {
    type Land = WorldGrid;
    fn land(&self) -> &WorldGrid {
        &self.grid
    }
    fn dry_way(&self, from: (i32, i32), to: (i32, i32)) -> Option<Vec<(i32, i32)>> {
        let way = crate::organism::plan_route(&self.grid, from, to)?;
        let &(x, y) = way.last()?;
        let there = x.abs_diff(to.0).max(y.abs_diff(to.1)) <= 2;
        let dry = |&(x, y): &(i32, i32)| !self.grid.is_wet(self.grid.get(x, y), x, y);
        (there && way.iter().all(dry)).then_some(way)
    }
    fn scorch(&mut self, x: i32, y: i32) {
        self.grid.set(x, y, Tile::Ash);
        *self.grid.fire_intensity_mut(x, y) = 0.0;
    }
    fn settling(&mut self) -> (&WorldGrid, &mut Vec<Organism>, &mut ChaCha8Rng) {
        (&self.grid, &mut self.organisms, &mut self.rng)
    }
    fn weather_kind(&self) -> u8 {
        self.nature.weather().kind
    }
    fn hard_winter(&self) -> bool {
        self.nature.hard_winter()
    }
    fn season(&self) -> &'static str {
        self.season()
    }
    fn is_night(&self) -> bool {
        self.is_night()
    }
    fn season_temperature_now(&self) -> f32 {
        self.season_temperature_now()
    }
    fn game(&self) -> impl Iterator<Item = Place> {
        let animals = self.wildlife.animals().iter();
        animals
            .filter(|a| a.alive && a.bonded_org.is_none() && !a.away)
            .filter(|a| {
                matches!(
                    a.kind,
                    AnimalKind::Rabbit | AnimalKind::Bird | AnimalKind::Boar | AnimalKind::Deer
                )
            })
            .map(|a| (a.x as i32, a.y as i32))
    }
    fn fish_school_near(&self, x: f32, y: f32) -> usize {
        self.fish_school_near(x, y)
    }
    fn fields(&self, tribe: &str) -> impl Iterator<Item = Field> {
        let farms = self.farming.farms().iter();
        farms
            .filter(move |f| f.owner_lineage == tribe && !f.withered)
            .map(|f| Field {
                at: (f.x, f.y),
                ripe: f.is_mature(self.tick_count),
                harvested: f.harvested,
            })
    }
}

impl Buildings for Simulation {
    fn buildings(&self) -> impl Iterator<Item = Building> {
        self.settlements.buildings().iter().map(seen)
    }
    fn no_buildings(&self) -> bool {
        self.settlements.buildings().is_empty()
    }
    fn visit_near(&self, x: i32, y: i32, reach: i32, mut visit: impl FnMut(usize, &Building)) {
        self.settlements.buildings().visit_near(x, y, reach, |i, b| {
            visit(i, &seen(b));
            false
        });
    }
    fn any_near(&self, x: i32, y: i32, reach: i32, mut test: impl FnMut(&Building) -> bool) -> bool {
        self.settlements
            .buildings()
            .any_near(x, y, reach, |b| test(&seen(b)))
    }
    fn take_stock(&mut self, building: usize, meals: u32) {
        self.settlements.buildings_mut()[building].stock -= meals;
    }
    fn stores(&self, tribe: &str) -> u32 {
        village_stores::stock_of(self, tribe)
    }
    fn rations_per_pass(&self) -> u32 {
        village_stores::RATIONS_PER_PASS as u32
    }
    fn on_construction(&self, who: Sym) -> bool {
        self.settlements.construction_shift().contains_key(&who)
    }
    fn travelling_for_work(&self, who: &str) -> bool {
        let migrations = self.settlements.migrations().iter();
        migrations
            .filter(|m| m.cause == MigrationCause::Work)
            .any(|m| m.members.iter().any(|member| member == who))
    }
    fn towns(&self, tribe: Sym) -> impl Iterator<Item = (u32, Place, bool)> {
        let towns = self.settlements.towns().iter();
        towns
            .filter(move |t| t.lineage == tribe)
            .map(|t| (t.id, (t.center[0], t.center[1]), t.planned))
    }
    fn villages(&self) -> Vec<(Place, String)> {
        snapshots::snapshots(self)
            .into_iter()
            .filter(|s| s.tier >= 1)
            .map(|s| ((s.center[0], s.center[1]), s.lineage_id))
            .collect()
    }
    fn work_circumstances(&self) -> Vec<crate::organism::insight::When> {
        self.work_circumstances()
    }
    fn town_skill(&self, who: usize) -> Option<Skill> {
        self.home_town_role(who).skill()
    }
}

impl Tribes for Simulation {
    fn known_name(&self, tribe: &str) -> Option<&String> {
        self.tribes.names().get(tribe)
    }
    fn tribe_name(&self, tribe: &str) -> String {
        self.tribe_name(tribe)
    }
    fn tribe_count(&self) -> usize {
        self.tribes.names().len()
    }
    fn tribe_ids(&self) -> Vec<String> {
        self.tribes.names().keys().cloned().collect()
    }
    fn name_tribe(&mut self, tribe: String, name: String) {
        self.tribes.name_tribe(tribe, name);
    }
    fn era(&self, tribe: &str) -> ports::Era {
        self.era(tribe).into()
    }
    fn known_era(&self, tribe: &str) -> Option<ports::Era> {
        self.tribes.eras().get(tribe).map(|&era| era.into())
    }
    fn city_age(&self, tribe: Sym, era: ports::Era) -> Option<&'static str> {
        let progress = self.tribes.historical_eras().get(&tribe)?;
        progress.current(era.into()).map(|age| age.name)
    }
    fn inherit_era(&mut self, parent: &str, child: &str) {
        self.inherit_era(parent, child);
    }
    fn generations_reached(&self, tribe: &str) -> u32 {
        self.tribes.generations().get(tribe).copied().unwrap_or(0)
    }
    fn reach_generation(&mut self, tribe: &str, generation: u32) {
        self.tribes.record_generation(tribe.to_owned(), generation);
    }
    fn has_law(&self, tribe: &str, wanted: Law) -> bool {
        self.has_law(tribe, law(wanted))
    }
    fn leader(&self, tribe: &str) -> Option<&str> {
        self.tribes.governments().get(tribe)?.leader_id.as_deref()
    }
    fn treasury(&self, tribe: &str) -> u64 {
        self.tribes.governments().get(tribe).map_or(0, |g| g.treasury)
    }
    fn spend_treasury(&mut self, tribe: &str, coins: u64) {
        self.tribes.pay_from_treasury(tribe, coins);
    }
    fn pay_for_training(&mut self, tribe: Sym) -> bool {
        let governments = self.tribes.governments();
        let pays = governments
            .get(tribe.as_str())
            .is_some_and(|g| g.treasury > 5 && g.has_law(LawKind::Education));
        if pays {
            self.tribes.spend(&tribe, 1);
        }
        pays
    }
    fn remembers_hard_winter(&self, tribe: &str) -> bool {
        self.winter_memory(tribe) >= hard_winters::REMEMBERED
    }
    fn in_recession(&self, tribe: &str) -> bool {
        self.economy.in_recession(tribe)
    }
}

impl Customs for Simulation {
    fn gathering_for(&self, tribe: &str) -> Option<Place> {
        self.culture.gathering_for(tribe)
    }
    fn festival_for(&self, tribe: &str) -> Option<Place> {
        let mut festivals = self.culture.festivals().iter();
        festivals
            .find(|f| f.lineage_id == tribe)
            .map(|f| (f.center[0], f.center[1]))
    }
    fn loan_word(&mut self, from: &str, to: &str) -> bool {
        self.loan_word(from, to)
    }
    fn hand_down_customs(&mut self, from: &str, to: &str) {
        self.hand_down_customs(from, to);
    }
    fn sky_story(&self, tribe: &str, before: u64) -> Option<String> {
        let mut stories = self.divine.prayers().encounters.get(tribe)?.iter();
        stories
            .find(|(when, _)| *when < before)
            .map(|(_, kind)| kind.clone())
    }
    fn misfortune(&self) -> f32 {
        self.divine.goals().difficulty.disaster_mult()
    }
    fn mood_toward(&self, people: &[usize], tribe: &str) -> f32 {
        let moods = warfare::tribe_mood(&self.organisms, people);
        moods.get(tribe).copied().unwrap_or(0.0)
    }
    fn remember_marriage(&mut self, a: &str, b: &str, warmth: f32) {
        self.remember_both(a, b, MemoryKind::Marriage, warmth);
    }
    fn make_peace(&mut self, a: &str, b: &str, until: u64) -> bool {
        let now = self.tick_count;
        !warfare::has_active_treaty(self.war.treaties(), a, b, now)
            && warfare::establish_treaty_from(
                (&mut self.war, &mut self.organisms),
                a,
                b,
                TreatyKind::NonAggression,
                now,
                until,
            )
    }
}

impl Story for Simulation {
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn rng(&mut self) -> &mut ChaCha8Rng {
        &mut self.rng
    }
    fn on_minute(&self, every: u64, phase: u64) -> bool {
        self.on_minute(every, phase)
    }
    fn turn_every(&self) -> u64 {
        self.turn_every()
    }
    fn event(&mut self, kind: &str, who: &str, detail: &str) {
        push_event(&mut self.events, self.tick_count, kind, who, detail);
    }
    fn headline(&mut self, line: String) {
        self.add_headline((self.tick_count, line));
    }
    fn news_since(&self, tick: u64, wanted: impl Fn(&str) -> bool) -> Vec<(u64, String, String, String)> {
        let events = self.events.iter();
        events
            .filter(|e| e.tick >= tick && wanted(e.etype.as_str()))
            .map(|e| (e.tick, e.etype.clone(), e.actor.clone(), e.detail.clone()))
            .collect()
    }
    fn chronicle(
        &mut self,
        tribe: &str,
        kind: &'static str,
        other: Option<&str>,
        detail: Option<&str>,
        at: Option<Place>,
    ) {
        self.chronicle(tribe, kind, other, detail, at);
    }
    fn chronicle_home(&self, tribe: &str) -> Option<Place> {
        self.chronicle_home(tribe)
    }
}

impl World for Simulation {}

impl Simulation {
    #[cfg(test)]
    pub(crate) fn pick_a_walk(&mut self, idx: usize) {
        people::wander::validate_or_assign_wander_target(self, idx, None::<(&SpatialIndex, _)>, None);
    }
    pub(crate) fn share_craft_by_trade(&mut self, sender_lineage: &str, buyer: usize, trader: Option<usize>) {
        people::craft_exchange::share_craft_by_trade(self, sender_lineage, buyer, trader)
    }
    pub(crate) fn assign_daily_work(&mut self, idx: usize) {
        people::daily_work::assign_daily_work(self, idx)
    }
    pub(crate) fn assign_family_outing(
        &mut self,
        idx: usize,
        spatial: &SpatialIndex,
        org_idx_by_id: &FxHashMap<Sym, usize>,
    ) {
        people::family_outings::assign_family_outing(self, idx, spatial, org_idx_by_id)
    }
    pub(crate) fn set_outing_target(&mut self, idx: usize, target: (i32, i32)) -> bool {
        people::family_outings::set_outing_target(self, idx, target)
    }
    pub(crate) fn make_gear(&mut self, maker: usize, wearer: usize, gear: Gear) -> bool {
        people::gear::make_gear(self, maker, wearer, gear)
    }
    pub(crate) fn fishing_gear(&self, idx: usize) -> Option<Gear> {
        people::gear::fishing_gear(self, idx)
    }
    pub(crate) fn note_work(&mut self, idx: usize, skill: Skill, gear: Option<Gear>, units: u8) {
        people::gear::note_work(self, idx, skill, gear, units)
    }
    pub(crate) fn use_gear(&mut self, idx: usize, gear: Gear) {
        people::gear::use_gear(self, idx, gear)
    }
    pub(crate) fn leave_gear_behind(&mut self, dead: usize) {
        people::gear::leave_gear_behind(self, dead)
    }
    pub(crate) fn outfit_everyone(&mut self) {
        people::gear::outfit_everyone(self)
    }
    pub(crate) fn note_generations(&mut self, born: &[(String, u32)]) {
        people::generations::note_generations(self, born)
    }
    pub(crate) fn plant_language_head_start(&mut self) {
        people::head_start::plant_language_head_start(self)
    }
    pub(crate) fn share_home(&mut self, a: usize, b: usize) {
        people::households::share_home(self, a, b)
    }
    pub(crate) fn household_care(&mut self, idx: usize, org_idx_by_id: &FxHashMap<Sym, usize>) {
        people::households::household_care(self, idx, org_idx_by_id)
    }
    pub(crate) fn take_lesson(&mut self, witness: usize, dead: usize, lesson: Lesson, at: (i32, i32)) {
        people::lessons::take_lesson(self, witness, dead, lesson, at)
    }
    pub(crate) fn newcomer_sexes(&mut self, lineage: &str, n: u32) -> Vec<Option<Sex>> {
        people::newcomers::newcomer_sexes(self, lineage, n)
    }
    pub(crate) fn welcome_newcomers(&mut self, first: usize, lineage: &str) {
        people::newcomers::welcome_newcomers(self, first, lineage)
    }
    pub(crate) fn tick_orphans(&mut self) {
        people::orphans::tick_orphans(self)
    }
    pub(crate) fn practice_trade(&mut self, idx: usize, spatial: &SpatialIndex) {
        people::practice::practice_trade(self, idx, spatial)
    }
    pub(crate) fn keep_away_from_rivals(&mut self, idx: usize, org_idx_by_id: &FxHashMap<Sym, usize>) {
        people::relations::keep_away_from_rivals(self, idx, org_idx_by_id)
    }
    pub(crate) fn walk_to_a_friend(&mut self, idx: usize, ids: &FxHashMap<Sym, usize>) {
        people::relations::walk_to_a_friend(self, idx, ids)
    }
    pub(crate) fn mark_mate_rivals(&mut self, idx: usize, mate_at: (i32, i32), spatial: &SpatialIndex) {
        people::relations::mark_mate_rivals(self, idx, mate_at, spatial)
    }
    pub(crate) fn respond_locally(&mut self, i: usize, spatial: &SpatialIndex) {
        people::responders::respond_locally(self, i, spatial)
    }
    pub(crate) fn keep_routine(&mut self, idx: usize) {
        people::routine::keep_routine(self, idx)
    }
    pub(crate) fn pastime(&self, idx: usize) -> Option<crate::organism::mind::Intent> {
        people::routine::pastime(self, idx)
    }
    pub(crate) fn at_ease(&self, idx: usize) -> Option<&'static str> {
        people::routine::at_ease(self, idx)
    }
    pub(crate) fn routine_post(&self, idx: usize, activity: Activity) -> Option<((i32, i32), i32)> {
        people::routine::routine_post(self, idx, activity)
    }
    pub(crate) fn routine_step(&self, idx: usize) -> Option<RoutineStep> {
        people::routine::routine_step(self, idx)
    }
    pub(crate) fn separate_crowds_indexed(&mut self) {
        people::separation::separate_crowds_indexed(self)
    }
    pub(crate) fn assign_service(&mut self, idx: usize, spatial: &SpatialIndex) {
        people::service::assign_service(self, idx, spatial)
    }
    pub fn practise_skill(&mut self, idx: usize, skill: Skill, succeeded: bool, nearby: &[usize]) -> u8 {
        people::skills::practise_skill(self, idx, skill, succeeded, nearby)
    }
    pub(crate) fn teach_by_example(&mut self, idx: usize, skill: Skill, level: f32, nearby: &[usize]) {
        people::skills::teach_by_example(self, idx, skill, level, nearby)
    }
    pub(crate) fn spawn_founders(&mut self) {
        people::spawn::spawn_founders(self)
    }
    pub(crate) fn spawn_immigrant_tribe(&mut self) {
        people::spawn::spawn_immigrant_tribe(self)
    }
    pub(crate) fn assign_speech(&mut self, idx: usize, ids: &FxHashMap<Sym, usize>, spatial: &SpatialIndex) {
        people::speeches::assign_speech(self, idx, ids, spatial)
    }
    pub(crate) fn water_is_cold(&self, x: i32, y: i32) -> bool {
        people::swimming::water_is_cold(self, x, y)
    }
    pub(crate) fn practise_swimming(&mut self, idx: usize, spells: f32) {
        people::swimming::practise_swimming(self, idx, spells)
    }
    pub(crate) fn apply_water_fatigue(&mut self, idx: usize, x: i32, y: i32) {
        people::swimming::apply_water_fatigue(self, idx, x, y)
    }
    pub(crate) fn fall_in_behind_leader(&mut self, idx: usize, spatial: &SpatialIndex) {
        people::travel_groups::fall_in_behind_leader(self, idx, spatial)
    }
    pub fn tribe_craft(&self, lineage: &str) -> Option<Skill> {
        people::tribe_crafts::tribe_craft(self, lineage)
    }
    pub(crate) fn tick_tribe_crafts(&mut self) {
        people::tribe_crafts::tick_tribe_crafts(self)
    }
    pub(crate) fn kin_crowds(
        &self,
        spatial: &SpatialIndex,
        lineage_members: &FxHashMap<Sym, Vec<usize>>,
        need: &[bool],
    ) -> Vec<Option<KinCrowd>> {
        people::wander::kin_crowds(self, spatial, lineage_members, need)
    }
    pub(crate) fn refill_kin_crowds(
        &self,
        from: usize,
        crowds: &mut [Option<KinCrowd>],
        spatial: &SpatialIndex,
        lineage_members: &FxHashMap<Sym, Vec<usize>>,
        need: &[bool],
    ) {
        people::wander::refill_kin_crowds(self, from, crowds, spatial, lineage_members, need)
    }
    pub(crate) fn validate_or_assign_wander_target_indexed(
        &mut self,
        idx: usize,
        spatial: &SpatialIndex,
        lineage_members: &FxHashMap<Sym, Vec<usize>>,
        crowd: Option<KinCrowd>,
    ) {
        people::wander::validate_or_assign_wander_target_indexed(self, idx, spatial, lineage_members, crowd)
    }
    pub(crate) fn find_distant_land_target(
        &mut self,
        x: i32,
        y: i32,
        min_dist: i32,
        max_dist: i32,
    ) -> Option<(i32, i32)> {
        people::wander::find_distant_land_target(self, x, y, min_dist, max_dist)
    }
    pub(crate) fn is_good_land_target(&self, x: i32, y: i32) -> bool {
        people::wander::is_good_land_target(self, x, y)
    }
    pub(crate) fn nearest_land_from(&self, x: i32, y: i32, radius: i32) -> Option<(i32, i32)> {
        people::wander::nearest_land_from(self, x, y, radius)
    }
    pub(crate) fn join_tribes_by_marriage(&mut self, a: usize, b: usize) {
        people::weddings::join_tribes_by_marriage(self, a, b)
    }
    pub(crate) fn gather_wedding(&mut self, a: usize, b: usize) {
        people::weddings::gather_wedding(self, a, b)
    }
    pub(crate) fn tick_school_places(&mut self) {
        people::working_day::tick_school_places(self)
    }
    pub(crate) fn barred_from_work(&self, o: &Organism) -> bool {
        people::working_day::barred_from_work(self, o)
    }
    pub(crate) fn assign_working_day(&mut self, idx: usize) {
        people::working_day::assign_working_day(self, idx)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn people_know_every_building_and_age_by_its_own_name() {
        for kind in BuildingKind::all() {
            assert_eq!(
                format!("{kind:?}"),
                format!("{:?}", ports::BuildingKind::from(*kind))
            );
        }
        for era in crate::sim::tribes::eras::LADDER {
            assert_eq!(format!("{era:?}"), format!("{:?}", ports::Era::from(era)));
        }
    }
}
