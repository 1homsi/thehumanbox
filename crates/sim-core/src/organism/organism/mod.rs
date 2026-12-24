use super::traits::Traits;
use super::vocabulary::Vocabulary;
use crate::hashing::FxHashMap;
use crate::hashing::FxHashMap as HashMap;
use crate::sim::settlements::buildings::BuildingList;
use crate::world::{
    grid::{TrailKind, WorldGrid},
    tiles::Tile,
};
pub use discoveries::{
    discovery_id, discovery_name, known_ids, Discoveries, DiscoveryMask, Hot, KnownBits, DISCOVERY_MASK_WORDS,
};
use rand::{Rng, RngExt};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

mod basics;
mod discoveries;
mod helpers;
mod inner;
mod json;
mod learning;
mod mood;
mod movement;
mod perception;
mod records;
mod state;
#[cfg(test)]
mod tests;

pub use basics::*;
use helpers::*;
pub use json::*;
pub use records::*;

pub struct Organism {
    pub id: crate::intern::Sym,
    pub name: String,
    pub x: f32,
    pub y: f32,
    pub prev_x: f32,
    pub prev_y: f32,
    pub vx_smooth: f32,
    pub vy_smooth: f32,
    pub energy: f32,
    pub hydration: f32,
    pub health: f32,
    pub age: u32,
    pub alive: bool,
    pub thought: String,
    /// True when `thought` was set this tick. The SoA delta builder
    /// reads + clears this so we only ship a per-org thought string
    /// over the wire when it changed. Initialised to `true` so a
    /// freshly-spawned org's first thought reaches the client.
    pub thought_dirty: bool,
    /// The facts the last delta frame reported for this person (see `facts_mark`). Not saved.
    pub sent_facts: u64,
    pub generation: u32,
    pub parent_id: String,
    pub father_id: Option<String>,
    /// Family name. A child takes its father's (or else its mother's). Empty
    /// for people saved before families were tracked; `family_name()` derives
    /// a stable one from the id.
    pub surname: String,
    /// A name the player gave this person. Shown in place of the generated first name when set.
    pub custom_name: Option<String>,
    pub lineage_id: crate::intern::Sym,
    pub max_age: u32,

    pub food_memory: FxHashMap<(i32, i32), f32>,
    pub water_memory: FxHashMap<(i32, i32), f32>,
    pub danger_memory: FxHashMap<(i32, i32), f32>,

    pub thought_history: VecDeque<ThoughtEntry>,

    pub q_table: FxHashMap<String, QRow>,
    /// Recent state/action pairs for short-horizon temporal credit assignment.
    pub learning_trace: Vec<(String, u16)>,

    pub last_reproduced: u64,
    pub last_challenged: u64,

    pub lineage_attitudes: BTreeMap<crate::intern::Sym, f32>,
    pub org_trust: BTreeMap<String, f32>,

    pub traits: Traits,
    pub infection: f32,
    pub carrying: u32,
    pub carrying_type: u8,

    pub vocabulary: Vocabulary,
    /// How well this person speaks languages other than their own, 0 to 1. A newcomer to a tribe has
    /// that tribe's here too until they speak it (see `civ::society::tongues`).
    pub tongues: BTreeMap<crate::intern::Sym, f32>,
    /// Dead people normally lose their words when the world is saved. This
    /// stays true for a parent who was never alive in this world, so a
    /// child's word history can still read what they said.
    pub remember_speech: bool,
    pub last_story_tick: u64,
    pub bedtime_day: Option<u64>,
    pub life_log: VecDeque<LifeEvent>,
    pub discoveries: Discoveries,

    pub home_x: f32,
    pub home_y: f32,
    pub home_furniture: Vec<String>,
    pub home_style_seed: u32,

    pub is_elder: bool,
    pub last_experiment_tick: u64,
    pub tracking_lesson_day: Option<u64>,
    pub winter_circle_day: Option<u64>,
    pub last_coat_tick: Option<u64>,
    /// Water tile, placement tick and last inspection tick.
    pub fishing_weir: Option<(i32, i32, u64, u64)>,
    /// Where someone a flood caught is making for, until they stand on dry ground.
    pub flood_escape: Option<(i32, i32)>,
    /// How well they swim, 0 to 1, from time spent in the water (see `simulation/swimming.rs`).
    pub swim: f32,

    pub directive: String,
    pub directive_until: u64,

    pub loneliness: f32,
    pub boredom: f32,
    pub fear_level: f32,
    pub comfort: f32,
    pub mood: f32,
    pub hope: f32,
    pub awe: f32,
    pub gratitude: f32,
    pub jealousy: f32,
    pub anger: f32,
    pub regret: f32,
    pub curiosity_drive: f32,
    pub spiritual: f32,

    pub grief_ticks: u32,
    /// Lingering emotional uplift. Bumped by partner / child / discovery /
    /// milestone. Decays naturally. Counterpart to grief_ticks.
    pub joy_ticks: u32,
    /// Long-term life aspiration assigned at adulthood. Biases action
    /// rewards toward the aspiration's category. Persists for life.
    pub aspiration: String,
    /// Tick at which this org last lost a parent (parent_id / father_id
    /// matched a death event). Used by kin in the social tick to bias
    /// share_food / groom toward newly-orphaned minors. 0 = never.
    pub orphaned_tick: u64,
    pub guardian_id: Option<String>,
    pub sleep_debt: f32,
    pub water_ticks: u32,
    /// What last hurt this person, and when: a death is told by its true
    /// cause instead of every wound counting as combat. Runtime only.
    pub last_harm: Option<(Harm, u64)>,
    /// Whose hand dealt that wound, when it was a person's. Runtime only.
    pub last_blow: Option<crate::intern::Sym>,
    pub area_ticks: u32,
    pub last_area_cell: (i32, i32),
    pub wander_target: Option<(i32, i32)>,
    pub journey: Option<Journey>,
    /// Today's stint of everyday work, if any (see `sim::people::daily_work`). Runtime only.
    pub work: Option<crate::sim::people::daily_work::WorkPlan>,
    pub routine: Option<crate::sim::people::routine::Routine>,
    pub lod_turn: u64,
    pub intent: Option<crate::organism::mind::Intent>,
    /// Partner in a short visit. Transient, like the walking intent itself.
    pub visiting: Option<crate::intern::Sym>,
    pub shift: Option<crate::sim::people::practice::Shift>,
    pub rethink: bool,
    pub settled_until: u64,
    pub work_sought: u64,
    /// Remembered route around obstacles; runtime only, never saved.
    pub route: super::navigation::RouteCell,
    pub last_groomed: u64,
    pub last_family_game: Option<u64>,
    /// Start and exclusive end of protection from a recent wash.
    pub washed: Option<(u64, u64)>,
    pub last_fed_kin: u64,
    pub last_received_care: u64,
    pub last_ancestral_thought: u64,

    pub partner_id: Option<String>,
    pub children_count: u32,
    pub sex: Sex,

    pub attracted_to: Option<String>,
    pub attraction_tick: u64,
    pub archived: bool,
    pub last_action: Option<u16>,

    pub pregnant: bool,
    pub pregnancy_start: u64,

    pub inv_water: u8,
    pub inv_food: u8,
    pub inv_wood: u8,
    /// One personal snare: site, placement tick, last inspection tick.
    pub snare: Option<((i32, i32), u64, u64)>,
    pub inv_stone: u8,

    pub nursing_until: u64,
    /// Until this tick, a lineage whose craft or civic project lacks stone sends
    /// its people further to the rock face. Set by the building scheduler.
    pub fetch_stone_until: u64,

    pub wealth: u32,
    pub literacy: f32,
    pub schooling_ticks: u32,
    pub university_ticks: u32,
    pub piety: f32,
    pub specialty: Option<String>,
    /// Practice in each trade this person has worked at, 0 to 1. Grows with
    /// every attempt at the trade's actions and is kept when they change job.
    pub practice: BTreeMap<String, f32>,
    /// What this person has learned to do by doing it or watching others (see `organism::skills`).
    pub skills: super::skills::Skills,
    /// What the deaths they have seen taught them (see `organism::lessons`).
    pub lessons: super::lessons::Lessons,
    pub religion_id: Option<String>,
    pub degrees: Vec<String>,
    pub tools: BTreeMap<String, u8>,
    /// Uses the piece of each kind of gear in hand has had (see `organism::gear`).
    pub gear_worn: [u8; super::gear::KINDS],
    /// The last cairn or landmark this person marked, to steer back by.
    pub last_mark: Option<(i32, i32)>,
    /// Where and when they last looked out over the land.
    pub outlook: Option<(i32, i32, u64)>,
    /// The last cairn they read, and when.
    pub cairn_read: Option<(i32, i32, u64)>,
    /// The cairn, or the home it points to, that someone in need is making for.
    pub cairn_way: Option<(i32, i32)>,
    /// Where they last walked through standing food, and when.
    pub food_seen: Option<(i32, i32, u64)>,
    /// Food a cairn told them of and they have not been to yet.
    pub cairn_food: Option<crate::sim::transport::waymarks::FoodWord>,
    /// The cairn whose word of food last proved false, and the day of that word.
    pub cairn_false: Option<(i32, i32, u64)>,
    /// Back from scouting with news not yet told at home.
    pub scouted: bool,
    /// Goods the land gave this person (clay, salt, ore, spice, ochre, fur), each
    /// held up to `LAND_GOOD_CAP`. They ride caravans between tribes; see
    /// `sim::economy::goods::LAND_GOODS`.
    pub goods: BTreeMap<String, u8>,
    pub diseases: Vec<(String, u64)>,
    pub disease_immunity: BTreeMap<String, u64>,
    pub mounted_vehicle: Option<u32>,
    pub is_leader: bool,
    /// What killed this person ("starvation", "combat", "old age", ...). Empty while alive.
    pub death_cause: String,

    pub conversations: VecDeque<ConversationEntry>,

    // Named friends: org_id → name. Forms from repeated positive interaction.
    // Unlike org_trust (which is anonymous and decays), friendships are recognized bonds.
    pub friends: BTreeMap<String, String>,

    // Accumulated descriptors: birth traits (handsome, curious) + earned ones (builder, sage).
    pub attributes: BTreeSet<String>,

    pub anchor_events: Vec<(u64, String, f32)>,

    pub memories: super::memory::MemoryStore,

    pub birth_tick: u64,
    pub zodiac: String,
}

impl Organism {
    pub fn received_care_since(&self, tick: u64) -> bool {
        self.last_received_care > tick
    }

    pub fn new(
        id: impl Into<crate::intern::Sym>,
        name: String,
        x: f32,
        y: f32,
        generation: u32,
        parent_id: String,
        lineage_id: impl Into<crate::intern::Sym>,
        max_age: u32,
        traits: Traits,
    ) -> Self {
        Organism {
            id: id.into(),
            name,
            x,
            y,
            prev_x: x,
            prev_y: y,
            vx_smooth: 0.0,
            vy_smooth: 0.0,
            energy: 1.0,
            hydration: 1.0,
            health: 1.0,
            age: 0,
            alive: true,
            thought: "observing".to_string(),
            thought_dirty: true,
            sent_facts: 0,
            generation,
            parent_id,
            father_id: None,
            surname: String::new(),
            custom_name: None,
            lineage_id: lineage_id.into(),
            max_age,
            food_memory: FxHashMap::default(),
            water_memory: FxHashMap::default(),
            danger_memory: FxHashMap::default(),
            thought_history: VecDeque::new(),
            q_table: FxHashMap::default(),
            learning_trace: Vec::new(),
            last_reproduced: 0,
            last_challenged: 0,
            lineage_attitudes: BTreeMap::new(),
            org_trust: BTreeMap::new(),
            traits,
            infection: 0.0,
            carrying: 0,
            carrying_type: 0,
            vocabulary: Vocabulary::from_hashmap(&crate::hashing::FxHashMap::default()),
            remember_speech: false,
            last_story_tick: 0,
            bedtime_day: None,
            life_log: VecDeque::new(),
            tongues: BTreeMap::new(),
            discoveries: Discoveries::new(),
            home_x: x,
            home_y: y,
            home_furniture: Vec::new(),
            home_style_seed: 0,
            is_elder: false,
            last_experiment_tick: 0,
            tracking_lesson_day: None,
            winter_circle_day: None,
            last_coat_tick: None,
            fishing_weir: None,
            flood_escape: None,
            swim: 0.0,
            directive: String::new(),
            directive_until: 0,
            loneliness: 0.0,
            boredom: 0.0,
            fear_level: 0.0,
            comfort: 0.5,
            mood: 0.0,
            hope: 0.5,
            awe: 0.0,
            gratitude: 0.0,
            jealousy: 0.0,
            anger: 0.0,
            regret: 0.0,
            curiosity_drive: 0.0,
            spiritual: 0.0,
            grief_ticks: 0,
            joy_ticks: 0,
            aspiration: String::new(),
            orphaned_tick: 0,
            guardian_id: None,
            sleep_debt: 0.0,
            water_ticks: 0,
            last_harm: None,
            last_blow: None,
            area_ticks: 0,
            last_area_cell: (x as i32, y as i32),
            wander_target: None,
            journey: None,
            work: None,
            routine: None,
            lod_turn: 0,
            intent: None,
            visiting: None,
            shift: None,
            rethink: false,
            settled_until: 0,
            work_sought: 0,
            route: Default::default(),
            last_groomed: 0,
            last_family_game: None,
            washed: None,
            last_fed_kin: 0,
            last_received_care: 0,
            last_ancestral_thought: 0,
            partner_id: None,
            children_count: 0,
            sex: Sex::Male,
            attracted_to: None,
            attraction_tick: 0,
            archived: false,
            last_action: None,
            pregnant: false,
            pregnancy_start: 0,
            inv_water: 0,
            inv_food: 0,
            inv_wood: 0,
            snare: None,
            inv_stone: 0,
            nursing_until: 0,
            fetch_stone_until: 0,
            wealth: 5,
            literacy: 0.0,
            schooling_ticks: 0,
            university_ticks: 0,
            piety: 0.0,
            specialty: None,
            practice: BTreeMap::new(),
            skills: Default::default(),
            lessons: Default::default(),
            religion_id: None,
            degrees: Vec::new(),
            tools: BTreeMap::new(),
            gear_worn: [0; super::gear::KINDS],
            last_mark: None,
            outlook: None,
            cairn_read: None,
            cairn_way: None,
            food_seen: None,
            cairn_food: None,
            cairn_false: None,
            scouted: false,
            goods: BTreeMap::new(),
            diseases: Vec::new(),
            disease_immunity: BTreeMap::new(),
            mounted_vehicle: None,
            is_leader: false,
            death_cause: String::new(),
            conversations: VecDeque::new(),
            friends: BTreeMap::new(),
            attributes: BTreeSet::new(),
            anchor_events: Vec::new(),
            memories: {
                let mut m = super::memory::MemoryStore::default();
                for entry in super::memory::seed_core_memories(0) {
                    m.insert(entry);
                }
                m
            },
            birth_tick: 0,
            zodiac: String::new(),
        }
    }
}
