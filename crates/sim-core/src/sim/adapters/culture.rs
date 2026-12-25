use crate::hashing::FxHashSet;
use crate::intern::Sym;
use crate::organism::organism::{discovery_id, Hot, KnownBits, Organism};
use crate::organism::skills::Skill;
use crate::sim::culture::language_tech::Book;
use crate::sim::{
    adapters::knowledge::discovery_skill,
    culture::{self, ports::*, Culture, Heritage},
    knowledge::tech_progress::prerequisites_known,
    nature::world_events::push_event,
    people::age_stage::AgeStage as Stage,
    settlements::buildings::{Building, BuildingKind as Site},
    settlements::village_stores,
    simulation::{civ_tick, Simulation},
    tribes::{eras::Era as Age, government::LawKind},
    war::{relations::MemoryKind, Exchange},
};
use crate::world::tiles::Tile;
use std::collections::BTreeMap;
fn era(age: Age) -> Era {
    match age {
        Age::PreStone => Era::PreStone,
        Age::Stone => Era::Stone,
        Age::Bronze => Era::Bronze,
        Age::Iron => Era::Iron,
        Age::Classical | Age::Medieval => Era::Classical,
        Age::Renaissance => Era::Renaissance,
        Age::Industrial => Era::Industrial,
        Age::Modern => Era::Modern,
        _ => Era::Information,
    }
}

impl Guest for Organism {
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
    fn home_x(&self) -> f32 {
        self.home_x
    }
    fn home_y(&self) -> f32 {
        self.home_y
    }
    fn curiosity(&self) -> f32 {
        self.traits.curiosity
    }
    fn social_tendency(&self) -> f32 {
        self.traits.social_tendency
    }
    fn name(&self) -> &str {
        &self.name
    }
    fn heritage(&self) -> &Heritage {
        &self.heritage
    }
    fn heritage_mut(&mut self) -> &mut Heritage {
        &mut self.heritage
    }
    fn join(&mut self, tribe: Sym) {
        self.lineage_id = tribe;
    }
    fn can_teach(&self) -> bool {
        self.age_stage().can_teach()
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
    fn think(&mut self, text: &str, tick: u64) {
        self.think(text, tick)
    }
    fn log_life(&mut self, tick: u64, kind: &str, text: String) {
        self.log_life(tick, kind, text)
    }
}
impl Needs for Organism {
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
    fn wealth(&self) -> u32 {
        self.belongings.wealth()
    }
    fn inv_food(&self) -> u8 {
        self.belongings.food()
    }
    fn grief_ticks(&self) -> u32 {
        self.grief_ticks
    }
    fn joy_ticks(&self) -> u32 {
        self.joy_ticks
    }
    fn water_ticks(&self) -> u32 {
        self.water_ticks
    }
    fn nursing_until(&self) -> u64 {
        self.nursing_until
    }
    fn comfort(&self) -> f32 {
        self.comfort
    }
    fn loneliness(&self) -> f32 {
        self.loneliness
    }
    fn set_energy(&mut self, value: f32) {
        self.energy = value;
    }
    fn set_fear_level(&mut self, value: f32) {
        self.fear_level = value;
    }
    fn set_wealth(&mut self, value: u32) {
        self.belongings.set_wealth(value);
    }
    fn set_inv_food(&mut self, value: u8) {
        self.belongings.set_food(value);
    }
    fn set_grief_ticks(&mut self, value: u32) {
        self.grief_ticks = value;
    }
    fn set_joy_ticks(&mut self, value: u32) {
        self.joy_ticks = value;
    }
    fn set_comfort(&mut self, value: f32) {
        self.comfort = value;
    }
    fn set_loneliness(&mut self, value: f32) {
        self.loneliness = value;
    }
    fn infection(&self) -> f32 {
        self.sickness.infection()
    }
    fn provisions(&self) -> u8 {
        self.belongings
            .tools()
            .get("winter_provisions")
            .copied()
            .unwrap_or(0)
    }
}
impl Household for Organism {
    fn wander_target(&self) -> Option<Place> {
        self.wander_target
    }
    fn has_journey(&self) -> bool {
        self.journey.is_some()
    }
    fn has_intent(&self) -> bool {
        self.intent.is_some()
    }
    fn has_work(&self) -> bool {
        self.work.is_some()
    }
    fn has_shift(&self) -> bool {
        self.shift.is_some()
    }
    fn has_mounted_vehicle(&self) -> bool {
        self.travel.mounted_vehicle().is_some()
    }
    fn close_kin(&self, other: &Self) -> bool {
        crate::sim::people::lessons::close_kin(self, other)
    }
    fn specialty(&self) -> Option<&str> {
        self.belongings.specialty()
    }
    fn work_as(&mut self, role: Option<String>) {
        self.belongings.set_specialty(role);
    }
    fn aspiration(&self) -> &str {
        &self.aspiration
    }
    fn seeking(&self) -> bool {
        crate::sim::adapters::economy::seeks_work(self)
    }
    fn dreads_crafting(&self) -> bool {
        self.skills.dreads(Skill::Crafting)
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
    fn friend(&self, id: &str) -> bool {
        self.friends.contains_key(id)
    }
    fn trust(&self) -> &BTreeMap<String, f32> {
        &self.org_trust
    }
    fn trust_mut(&mut self, id: String) -> &mut f32 {
        self.org_trust.entry(id).or_default()
    }
    fn add_friend(&mut self, id: &str, name: &str, tick: u64) {
        self.add_friend(id, name, tick)
    }
    fn begin_journey(&mut self, target: Place, description: &str, tick: u64) {
        self.begin_journey(target, description, tick)
    }
}
impl Reader for Organism {
    fn literacy(&self) -> f32 {
        self.knowledge.literacy()
    }
    fn set_literacy(&mut self, value: f32) {
        self.knowledge.set_literacy(value);
    }
    fn knows(&self, name: &str) -> bool {
        self.knowledge.discoveries().contains(name)
    }
    fn knows_writing(&self) -> bool {
        self.knowledge.discoveries().has(Hot::Writing)
    }
    fn subjects(&self) -> impl Iterator<Item = &String> {
        self.knowledge.discoveries().iter()
    }
    fn review(&mut self, name: &str) {
        self.knowledge.discoveries_mut().touch(discovery_id(name));
    }
    fn discover(&mut self, name: &str) {
        self.discover(name);
    }
}

impl Learning for KnownBits {
    fn knows(&self, name: &str) -> bool {
        self.knows(name)
    }
    fn learn(&mut self, name: &str) {
        self.learn(name);
    }
    fn ready(&self, name: &str) -> bool {
        prerequisites_known(name, self)
    }
}
fn site(kind: BuildingKind) -> Site {
    match kind {
        BuildingKind::Bakery => Site::Bakery,
        BuildingKind::BookStore => Site::BookStore,
        BuildingKind::Cafe => Site::Cafe,
        BuildingKind::Cathedral => Site::Cathedral,
        BuildingKind::Granary => Site::Granary,
        BuildingKind::GraveStone => Site::GraveStone,
        BuildingKind::Inn => Site::Inn,
        BuildingKind::Library => Site::Library,
        BuildingKind::Market => Site::Market,
        BuildingKind::MarketStall => Site::MarketStall,
        BuildingKind::Mosque => Site::Mosque,
        BuildingKind::Observatory => Site::Observatory,
        BuildingKind::Pagoda => Site::Pagoda,
        BuildingKind::Restaurant => Site::Restaurant,
        BuildingKind::School => Site::School,
        BuildingKind::Scribe => Site::Scribe,
        BuildingKind::Shrine => Site::Shrine,
        BuildingKind::Stadium => Site::Stadium,
        BuildingKind::Synagogue => Site::Synagogue,
        BuildingKind::Tavern => Site::Tavern,
        BuildingKind::Temple => Site::Temple,
        BuildingKind::University => Site::University,
        BuildingKind::Warehouse => Site::Warehouse,
        BuildingKind::Other => unreachable!(),
    }
}

impl Venue for Building {
    fn kind(&self) -> BuildingKind {
        match self.kind {
            Site::Bakery => BuildingKind::Bakery,
            Site::BookStore => BuildingKind::BookStore,
            Site::Cafe => BuildingKind::Cafe,
            Site::Cathedral => BuildingKind::Cathedral,
            Site::Granary => BuildingKind::Granary,
            Site::GraveStone => BuildingKind::GraveStone,
            Site::Inn => BuildingKind::Inn,
            Site::Library => BuildingKind::Library,
            Site::Market => BuildingKind::Market,
            Site::MarketStall => BuildingKind::MarketStall,
            Site::Mosque => BuildingKind::Mosque,
            Site::Observatory => BuildingKind::Observatory,
            Site::Pagoda => BuildingKind::Pagoda,
            Site::Restaurant => BuildingKind::Restaurant,
            Site::School => BuildingKind::School,
            Site::Scribe => BuildingKind::Scribe,
            Site::Shrine => BuildingKind::Shrine,
            Site::Stadium => BuildingKind::Stadium,
            Site::Synagogue => BuildingKind::Synagogue,
            Site::Tavern => BuildingKind::Tavern,
            Site::Temple => BuildingKind::Temple,
            Site::University => BuildingKind::University,
            Site::Warehouse => BuildingKind::Warehouse,
            _ => BuildingKind::Other,
        }
    }
    fn kind_name(&self) -> &'static str {
        self.kind.name()
    }
    fn footprint(&self) -> (u8, u8) {
        self.kind.footprint()
    }
    fn is_home(&self) -> bool {
        crate::sim::settlements::vacancy::is_home(self.kind)
    }
    fn is_operational(&self) -> bool {
        self.is_operational()
    }
    fn is_ruined(&self) -> bool {
        self.is_ruined()
    }
    fn closest_footprint_tile(&self, x: i32, y: i32) -> Place {
        self.closest_footprint_tile(x, y)
    }
    fn owner_lineage(&self) -> Option<Sym> {
        self.owner_lineage
    }
    fn id(&self) -> u32 {
        self.id
    }
    fn x(&self) -> i32 {
        self.x
    }
    fn y(&self) -> i32 {
        self.y
    }
    fn decorative(&self) -> bool {
        self.decorative
    }
    fn built_at_tick(&self) -> u64 {
        self.built_at_tick
    }
    fn damage(&self) -> f32 {
        self.damage
    }
    fn stock(&self) -> u32 {
        self.stock
    }
    fn serve(&mut self) {
        self.stock -= 1;
    }
    fn unsold_suppers(&self) -> u8 {
        self.unsold_suppers
    }
    fn leftovers(&mut self, n: u8) {
        self.unsold_suppers = n;
    }
}

impl Community for Simulation {
    type Person = Organism;
    type Knowledge = KnownBits;
    fn guests(&self) -> &[Self::Person] {
        &self.organisms
    }
    fn guests_mut(&mut self) -> &mut [Self::Person] {
        &mut self.organisms
    }
    fn readers(&mut self) -> (&Culture, &mut [Self::Person]) {
        (&self.culture, &mut self.organisms)
    }
    fn rival_trust() -> f32 {
        crate::sim::people::relations::RIVAL_TRUST
    }

    fn congregation(&mut self) -> (&[Self::Person], &mut Culture) {
        (&self.organisms, &mut self.culture)
    }
    fn barred_from_work(&self, o: &Self::Person) -> bool {
        self.barred_from_work(o)
    }
    fn set_outing_target(&mut self, idx: usize, target: Place) -> bool {
        self.set_outing_target(idx, target)
    }
    fn walk_within_call(&mut self, idx: usize, target: Place, steps: u64) {
        self.walk_within_call(idx, target, steps);
    }
    fn spread(idx: usize, tick: u64, salt: u64, range: i32) -> i32 {
        crate::sim::people::family_outings::spread(idx, tick, salt, range)
    }
    fn collect_knowledge(known: &mut Self::Knowledge, o: &Self::Person) {
        known.add(o.knowledge.discoveries());
    }
    fn subject(name: &str) -> Subject {
        match discovery_skill(name) {
            Some(Skill::Healing) => Subject::Healing,
            Some(Skill::Building) => Subject::Building,
            Some(Skill::Crafting) => Subject::Crafting,
            Some(Skill::Quarrying) => Subject::Quarrying,
            _ => Subject::Other,
        }
    }
}

impl Venues for Simulation {
    type Site = Building;
    fn venues(&self) -> &[Self::Site] {
        self.settlements.buildings()
    }
    fn venues_mut(&mut self) -> &mut [Self::Site] {
        self.settlements.buildings_mut()
    }
    fn supper_guests(&mut self) -> (&mut [Self::Person], &mut [Self::Site]) {
        (&mut self.organisms, self.settlements.buildings_mut())
    }
    fn shelves(&mut self) -> (&mut Culture, &[Self::Site]) {
        (&mut self.culture, self.settlements.buildings())
    }
    fn occupied(&self) -> FxHashSet<Place> {
        civ_tick::footprint_set(self.settlements.buildings().iter())
    }
    fn clear(&self, occupied: &FxHashSet<Place>, kind: BuildingKind, x: i32, y: i32) -> bool {
        civ_tick::prop_site_is_clear(&self.grid, occupied, site(kind), x, y)
    }
    fn cells(kind: BuildingKind, x: i32, y: i32) -> impl Iterator<Item = Place> {
        civ_tick::footprint_cells(site(kind), x, y)
    }
    fn next_site(&mut self) -> u32 {
        let id = self.settlements.next_building_id();
        *self.settlements.next_building_id_mut() += 1;
        id
    }
    fn monument(&mut self, id: u32, kind: BuildingKind, x: i32, y: i32, owner: String, tick: u64) {
        let mut b = Building::new(id, site(kind), x, y, Some(owner), tick);
        b.condition = 1.;
        b.decorative = true;
        self.settlements.buildings_mut().push(b);
    }
    fn remove_monument(&mut self, id: u32) {
        self.settlements.buildings_mut().retain(|b| b.id != id);
    }
    fn changed(&mut self) {
        self.settlements.buildings_changed();
    }
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.grid.get(x, y)
    }
    fn is_good_land_target(&self, x: i32, y: i32) -> bool {
        self.is_good_land_target(x, y)
    }
    fn center(&self, id: u32) -> Option<[i32; 2]> {
        self.settlements
            .towns()
            .iter()
            .find(|t| t.id == id)
            .map(|t| t.center)
    }
}

impl Traditions for Simulation {
    fn culture(&self) -> &Culture {
        &self.culture
    }
    fn culture_mut(&mut self) -> &mut Culture {
        &mut self.culture
    }
    fn now(&self) -> u64 {
        self.tick_count
    }
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng {
        &mut self.rng
    }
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
    fn homes(&self) -> &crate::hashing::FxHashMap<String, [i32; 3]> {
        self.tribes.homes()
    }
    fn tribe_name(&self, lid: &str) -> String {
        self.tribe_name(lid)
    }
    fn realm(&self, lid: &str) -> Option<Realm<'_>> {
        self.nation_of(lid).map(|n| Realm {
            name: &n.name,
            ruler: &n.ruler,
            members: &n.members,
            capital: n.capital,
        })
    }
    fn same_side(&self, a: &str, b: &str) -> bool {
        self.same_side(a, b)
    }
    fn shared_festival(&mut self) {
        self.war.record(Exchange::SharedFestivals);
    }
    fn shared_joy(&mut self, a: &str, b: &str, delta: f32) {
        self.remember_both(a, b, MemoryKind::Festival, delta);
    }
    fn population(&self, lid: &str) -> usize {
        civ_tick::lineage_pop(self, lid)
    }
    fn era(&self, lid: &str) -> Era {
        era(civ_tick::lineage_era(self, lid))
    }
    fn known_era(&self, lid: &str) -> Option<Era> {
        self.tribes.eras().get(lid).copied().map(era)
    }
    fn state_religion(&self, lid: &str) -> bool {
        self.tribes
            .governments()
            .get(lid)
            .is_some_and(|g| g.has_law(LawKind::Religion))
    }
    fn release_land(&mut self, living: &FxHashSet<String>) {
        let before = self.settlements.territory().len();
        self.settlements
            .territory_mut()
            .retain(|lid, _| living.contains(lid.as_str()));
        self.tribes.retain_homes(|lid| living.contains(lid));
        if self.settlements.territory().len() != before {
            self.wire.slow_compute_tick = 0;
        }
    }
}

impl Provisions for Simulation {
    fn stock(&self, lid: &str) -> u32 {
        village_stores::stock_of(self, lid)
    }
    fn bread(&self, lid: &str) -> u32 {
        village_stores::bread_of(self, lid)
    }
    fn take_loaf(&mut self, lid: &str) -> bool {
        village_stores::take_loaf(self, lid)
    }
    fn scarcity(&self) -> bool {
        self.season() == "scarcity"
    }
    fn recession(&self, lid: &str) -> bool {
        self.economy.in_recession(lid)
    }
    fn safety_net(&self, lid: &str) -> Option<u64> {
        self.tribes
            .governments()
            .get(lid)
            .filter(|g| g.has_law(LawKind::SafetyNet))
            .map(|g| g.treasury)
    }
    fn subsidize(&mut self, lid: &str) {
        self.tribes.spend(lid, 1);
    }
    fn sale(&mut self, lid: &str, price: u32) {
        self.economy.earn(lid, u64::from(price));
    }
}
impl Simulation {
    pub fn knowledge_figures(&self) -> Vec<(&'static str, u64)> {
        culture::library::Library::knowledge_figures(self)
    }
    pub(crate) fn write_books(&mut self, authors: &[usize]) {
        culture::library::Library::write_books(self, authors)
    }
    pub(crate) fn practise_letters(&mut self) {
        culture::library::Library::practise_letters(self)
    }
    pub(crate) fn tick_library(&mut self) {
        culture::library::Library::tick_library(self)
    }
    pub(crate) fn book_at_hand(&self, reader: usize, fit: impl Fn(&Book) -> bool) -> Option<usize> {
        culture::library::Library::book_at_hand(self, reader, fit)
    }
    pub(crate) fn study_book(&mut self, reader: usize, book: usize) -> Option<String> {
        culture::library::Library::study_book(self, reader, book)
    }
    pub(crate) fn wants_copying(book: &Book) -> bool {
        <Self as culture::library::Library>::wants_copying(book)
    }
    pub(crate) fn copy_book(&mut self, book: usize) {
        culture::library::Library::copy_book(self, book)
    }
    pub(crate) fn burn_book(&mut self, book: usize) {
        culture::library::Library::burn_book(self, book)
    }
    pub(crate) fn carry_off_books(&mut self, loser: &str, winner: &str, front: [i32; 2]) {
        culture::library::Library::carry_off_books(self, loser, winner, front)
    }
    pub fn tribes_understand(&self, a: &str, b: &str) -> Option<f32> {
        culture::tongues::Speech::tribes_understand(self, a, b)
    }
    pub(crate) fn loan_word(&mut self, from: &str, to: &str) -> bool {
        culture::tongues::Speech::loan_word(self, from, to)
    }
    pub(crate) fn talk_over_trade(&mut self, buyer: usize, seller: usize) {
        culture::tongues::Speech::talk_over_trade(self, buyer, seller)
    }
    pub(crate) fn tick_tongues(&mut self) {
        culture::tongues::Speech::tick_tongues(self)
    }
    pub(crate) fn tick_festivals(&mut self) {
        culture::festivals::Festivals::tick_festivals(self)
    }
    pub(crate) fn pay_respects(&mut self, idx: usize) {
        culture::graves::Burial::pay_respects(self, idx)
    }
    pub(crate) fn tick_graves(&mut self) {
        culture::graves::Burial::tick_graves(self)
    }
    pub(crate) fn tick_evening_gatherings(&mut self) {
        culture::gatherings::Gatherings::tick_evening_gatherings(self)
    }
}
