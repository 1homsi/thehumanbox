//! Pacts and conflicts as seen by the tribes.
use crate::intern::Sym;
use std::collections::BTreeMap;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bond {
    Peace,
    Alliance,
    Trade,
    Defensive,
    Vassalage,
}
pub(crate) struct Pact {
    pub lineage_a: Sym,
    pub lineage_b: Sym,
    pub kind: Bond,
    pub signed_tick: u64,
    pub expires_tick: u64,
}
pub(crate) struct Campaign<'a> {
    pub id: u32,
    pub attacker: &'a str,
    pub defender: &'a str,
    pub allies: &'a [String],
    pub reason: &'static str,
    pub started_tick: u64,
    pub score: i32,
    pub ended_tick: Option<u64>,
    pub outcome: Option<&'static str>,
    pub winner: Option<&'a str>,
    pub towns_ceded: u32,
    pub tiles_ceded: u32,
}
pub(crate) struct Encounter {
    pub ended_tick: Option<u64>,
    pub won: Option<bool>,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Impression {
    Battle,
    Raid,
    Other(&'static str),
}
pub(crate) struct Recollection {
    pub kind: Impression,
    pub weight: f32,
    pub count: u32,
}
pub(crate) enum Goodwill {
    Marriage,
    Peace,
    SharedFaith,
}
pub(crate) enum Change {
    NationsFormed,
    NationsAnnexed,
    NationsDissolved,
    Protected,
    Unions,
    Secessions,
    CivilWars,
    Successions,
    NewDynasties,
    ClaimsPressed,
    RoyalMarriages,
    FaithConverts,
}

pub(crate) trait Neighbours {
    fn mood_of(&self, members: &[usize]) -> BTreeMap<Sym, f32>;
    fn opinion_with_mood(&self, a: &str, b: &str, mood: f32) -> f32;
    fn public_influence() -> f32;
    fn standings_held(&self, holder: Sym) -> impl Iterator<Item = (Sym, f32)> + '_;
    fn standing_of(&self, a: Sym, b: Sym) -> f32;
    fn standing(&self, a: &str, b: &str) -> f32;
    fn others_of<'a>(&'a self, a: &'a str) -> impl Iterator<Item = &'a str> + 'a;
    fn has_history(&self, a: &str, b: &str) -> bool;
    fn remember_both(&mut self, a: &str, b: &str, cause: Goodwill, amount: f32);
    fn mark(&mut self, event: Change);
    fn same_side(&self, a: &str, b: &str) -> bool;
    fn pacts(&self) -> impl Iterator<Item = Pact> + '_;
    fn bound(&self, a: Sym, b: Sym, tick: u64) -> bool;
    fn clashing(&self, a: &str, b: &str) -> bool;
    fn alliance(&mut self, a: &str, b: &str, tick: u64, until: u64) -> bool;
    fn marriage_alliance(&mut self, pact: Pact);
}

pub(crate) trait ConflictHistory {
    fn opponents(&self) -> impl Iterator<Item = (&str, &str)>;
    fn war_weariness(&self, lid: &str) -> f32;
    fn rise_up(&mut self, member: &str, ruler: &str, front: [i32; 2]);
    fn campaigns(&self) -> impl Iterator<Item = Campaign<'_>>;
    fn involvement<'a>(&'a self, lid: &'a str) -> impl Iterator<Item = Encounter> + 'a;
    fn engagements<'a>(&'a self, lid: &'a str) -> impl Iterator<Item = Encounter> + 'a;
    fn recollections(&self) -> impl Iterator<Item = (&'static str, &'static str, Recollection)> + '_;
}

use super::{eras::Era, Office, Tribes};
use crate::world::tiles::Tile;
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum Sex {
    Male,
    Female,
}
#[derive(PartialEq, Eq, Clone, Copy)]
pub(crate) enum AgeStage {
    Infant,
    Child,
    Teen,
    Adult,
    Elder,
}
pub(crate) enum Harm {
    Murder,
    Execution,
}
pub(crate) struct Town {
    pub id: u32,
    pub center: [i32; 2],
    pub lineage: Sym,
}
pub(crate) struct Link {
    pub from: [i32; 2],
    pub to: [i32; 2],
}
pub(crate) struct Route<'a> {
    pub lineage_a: &'a str,
    pub lineage_b: &'a str,
    pub deliveries: u32,
    pub last_dispatch_tick: u64,
}
pub(crate) struct Fallout {
    pub x: f32,
    pub y: f32,
    pub radius: f32,
}
#[derive(PartialEq, Eq)]
pub(crate) enum Biome {
    Tundra,
    Volcanic,
    Desert,
    Badlands,
    Wetland,
    Savanna,
    Other,
}
pub(crate) struct StoryEntry {
    pub tick: u64,
    pub org_name: String,
    pub lineage_id: String,
    pub story: String,
}
pub(crate) struct Battle<'a> {
    pub raid: bool,
    pub location: (i32, i32),
    pub attackers: &'a [String],
    pub defenders: &'a [String],
}
pub(crate) enum Memory {
    Food,
    Water,
    Danger,
}

pub(crate) trait Kin: Sized {
    fn alive(&self) -> bool;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn hydration(&self) -> f32;
    fn literacy(&self) -> f32;
    /// What their studies taught them of leading people.
    fn statecraft(&self) -> f32;
    fn energy(&self) -> f32;
    fn last_ancestral_thought(&self) -> u64;
    fn name(&self) -> &str;
    fn office(&self) -> Office;
    fn office_mut(&mut self) -> &mut Office;
    fn sex(&self) -> Sex;
    fn age_stage(&self) -> AgeStage;
    fn can_teach(&self) -> bool;
    fn parent_id(&self) -> &str;
    fn father_id(&self) -> Option<&str>;
    fn partner_id(&self) -> Option<&str>;
    fn marry(&mut self, id: String);
    fn settle(&mut self, at: [i32; 2]);
    fn close_kin(&self, other: &Self) -> bool;
    fn pending(&self) -> bool;
    fn death_cause(&self) -> &str;
    fn death_tick(&self) -> Option<u64>;
}

pub(crate) trait Citizenship {
    fn social_tendency(&self) -> f32;
    fn curiosity(&self) -> f32;
    fn memory_strength(&self) -> f32;
    fn aggression(&self) -> f32;
    fn resilience(&self) -> f32;
    fn friend(&self, id: &str) -> bool;
    fn trust(&self) -> &BTreeMap<String, f32>;
    fn trust_mut(&mut self, id: String) -> &mut f32;
    fn attitudes(&self) -> &BTreeMap<Sym, f32>;
    fn feel(&mut self, lid: Sym, value: f32);
    fn faith(&self) -> Option<&str>;
    fn piety(&self) -> f32;
    fn convert(&mut self, faith: String);
    fn log_life(&mut self, tick: u64, kind: &str, detail: String);
    fn think(&mut self, text: &str, tick: u64);
    fn recognize(&mut self, thought: &str, tick: u64);
    fn remember(&mut self, kind: Memory, x: i32, y: i32, strength: f32, ms: f32);
    fn knows(&self, name: &str) -> bool;
    fn knowledge(&self) -> &[u64];
}

pub(crate) trait Livelihood {
    fn wealth(&self) -> u32;
    fn health(&self) -> f32;
    fn comfort(&self) -> f32;
    fn fear_level(&self) -> f32;
    fn hope(&self) -> f32;
    fn boredom(&self) -> f32;
    fn curiosity_drive(&self) -> f32;
    fn joy_ticks(&self) -> u32;
    fn inv_food(&self) -> u8;
    fn inv_stone(&self) -> u8;
    fn inv_wood(&self) -> u8;
    fn set_wealth(&mut self, n: u32);
    fn set_health(&mut self, n: f32);
    fn set_comfort(&mut self, n: f32);
    fn set_fear_level(&mut self, n: f32);
    fn set_hope(&mut self, n: f32);
    fn set_boredom(&mut self, n: f32);
    fn set_curiosity_drive(&mut self, n: f32);
    fn set_joy_ticks(&mut self, n: u32);
    fn set_inv_food(&mut self, n: u8);
    fn set_inv_stone(&mut self, n: u8);
    fn set_inv_wood(&mut self, n: u8);
    fn has_journey(&self) -> bool;
    fn has_work(&self) -> bool;
    fn has_mounted_vehicle(&self) -> bool;
    fn has_intent(&self) -> bool;
    fn has_wander_target(&self) -> bool;
    fn specialty(&self) -> Option<&str>;
    fn infection(&self) -> f32;
    fn diseased(&self) -> bool;
    fn head_to(&mut self, at: (i32, i32));
    fn trail_maps(&mut self) -> &mut u8;
    fn attribute(&mut self, tag: String);
    fn slain_by(&mut self, killer: Sym, tick: u64);
    fn mark_harm(&mut self, harm: Harm, tick: u64);
}

pub(crate) trait Nearby {
    fn query_into(&self, x: i32, y: i32, radius: i32, out: &mut Vec<usize>);
}

pub(crate) trait Population {
    type Citizen: Kin + Citizenship + Livelihood;
    fn people(&self) -> &[Self::Citizen];
    fn people_mut(&mut self) -> &mut [Self::Citizen];
    fn living(&mut self) -> (&mut Tribes, impl Iterator<Item = &Self::Citizen>);
    fn population_limit(&self) -> usize;
    fn tribes(&self) -> &Tribes;
    fn tribes_mut(&mut self) -> &mut Tribes;
    fn now(&self) -> u64;
    fn seed(&self) -> u64;
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng;
    fn new_name(rng: &mut rand_chacha::ChaCha8Rng) -> String;
    fn tribe_name(&self, lid: &str) -> String;
    fn lineage_center(&self, lid: &str) -> (i32, i32);
    fn lineage_pop(&self, lid: &str) -> usize;
    fn lineage_literacy(&self, lid: &str) -> f32;
    fn lineage_era(&self, lid: &str) -> Era;
    fn era(&self, lid: &str) -> Era;
    fn understanding(&self, a: &str, b: &str) -> f32;
    fn inequality(&self) -> Vec<(String, f32, usize)>;
    fn stark(&self) -> f32;
    fn knowledge_id(name: &str) -> u32;
}

pub(crate) trait News {
    fn event(&mut self, tick: u64, kind: &str, who: Who<'_>, detail: &str);

    fn add_headline(&mut self, line: (u64, String));
    fn headline(&mut self, line: String);
    fn story(&mut self, entry: StoryEntry);
    fn story_count(&self) -> usize;
    fn forget_story(&mut self);
    fn current_era(&self) -> &str;
    fn begin_era(&mut self, name: String);
    fn record_era(&mut self, tick: u64, era: String);
    fn era_count(&self) -> usize;
    fn forget_era(&mut self);
    fn first(&mut self, key: String) -> bool;
    fn has_books(&self) -> bool;
    fn has_religions(&self) -> bool;
    fn has_outbreaks(&self) -> bool;
    fn has_battles(&self) -> bool;
}
#[derive(Clone, Copy)]
pub(crate) enum BuildingKind {
    Castle,
    CityHall,
    Temple,
    OfficeTower,
    GuildHall,
    School,
    University,
    Factory,
    Hospital,
    TrainStation,
    Airport,
}

pub(crate) trait Homelands {
    fn tile(&self, x: i32, y: i32) -> Tile;
    fn biome(&self, x: i32, y: i32) -> Biome;
    fn wooded(&self, x: i32, y: i32) -> bool;
    fn elevation(&self, x: i32, y: i32) -> Option<f32>;
    fn season(&self) -> &str;
    fn fallout(&self, now: u64) -> impl Iterator<Item = Fallout> + '_;
    fn towns(&self) -> impl Iterator<Item = Town> + '_;
    fn settlement_tier(&self, lid: &str) -> u8;
    fn roads(&self) -> impl Iterator<Item = Link> + '_;
    fn routes(&self) -> impl Iterator<Item = Route<'_>>;
    fn embargoed(&self, a: &str, b: &str) -> bool;
    fn infrastructure_gaps(&self, lid: Sym, target: Era) -> Vec<&'static str>;
    fn seat_exists(&self, site: BuildingKind, lid: &str) -> bool;
    fn start_seat(&mut self, lid: &str, site: BuildingKind, x: i32, y: i32);
    fn operating(&self, kind: BuildingKind) -> bool;
}
pub(crate) trait World:
    Learning + Neighbours + ConflictHistory + Population + News + Homelands + Sized
{
}
impl<T: Learning + Neighbours + ConflictHistory + Population + News + Homelands> World for T {}

pub(crate) trait Learning {
    fn situation(perception: &str) -> Option<String>;
    fn prior(row: &Practice, action: u16) -> f32;
    fn teach(row: &mut Practice, action: u16, value: f32);
}
pub(crate) type Practice = Vec<(u16, f32)>;

pub(crate) enum Who<'a> {
    Named(&'a str),
    Person(usize),
}
