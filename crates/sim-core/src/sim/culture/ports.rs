//! People, places and knowledge as they matter to culture.
use super::{Culture, Heritage};
use crate::hashing::FxHashSet;
use crate::intern::Sym;
use crate::world::tiles::Tile;
use std::collections::BTreeMap;
pub(crate) type Place = (i32, i32);
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Era {
    PreStone,
    Stone,
    Bronze,
    Iron,
    Classical,
    Renaissance,
    Industrial,
    Modern,
    Information,
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AgeStage {
    Infant,
    Child,
    Teen,
    Adult,
    Elder,
}
pub(crate) struct Realm<'a> {
    pub name: &'a str,
    pub ruler: &'a str,
    pub members: &'a [String],
    pub capital: u32,
}
pub(crate) enum Subject {
    Healing,
    Building,
    Crafting,
    Quarrying,
    Other,
}

pub(crate) trait Guest: Needs + Household + Reader {
    fn alive(&self) -> bool;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn home_x(&self) -> f32;
    fn home_y(&self) -> f32;
    fn curiosity(&self) -> f32;
    fn social_tendency(&self) -> f32;
    fn name(&self) -> &str;
    fn heritage(&self) -> &Heritage;
    fn heritage_mut(&mut self) -> &mut Heritage;
    fn join(&mut self, tribe: Sym);
    fn can_teach(&self) -> bool;
    fn age_stage(&self) -> AgeStage;
    fn think(&mut self, text: &str, tick: u64);
    fn log_life(&mut self, tick: u64, kind: &str, text: String);
}
pub(crate) trait Needs {
    fn health(&self) -> f32;
    fn energy(&self) -> f32;
    fn hydration(&self) -> f32;
    fn fear_level(&self) -> f32;
    fn wealth(&self) -> u32;
    fn inv_food(&self) -> u8;
    fn grief_ticks(&self) -> u32;
    fn joy_ticks(&self) -> u32;
    fn water_ticks(&self) -> u32;
    fn nursing_until(&self) -> u64;
    fn comfort(&self) -> f32;
    fn loneliness(&self) -> f32;
    fn set_energy(&mut self, value: f32);
    fn set_fear_level(&mut self, value: f32);
    fn set_wealth(&mut self, value: u32);
    fn set_inv_food(&mut self, value: u8);
    fn set_grief_ticks(&mut self, value: u32);
    fn set_joy_ticks(&mut self, value: u32);
    fn set_comfort(&mut self, value: f32);
    fn set_loneliness(&mut self, value: f32);
    fn infection(&self) -> f32;
    fn provisions(&self) -> u8;
}
pub(crate) trait Household: Sized {
    fn wander_target(&self) -> Option<Place>;
    fn has_journey(&self) -> bool;
    fn has_intent(&self) -> bool;
    fn has_work(&self) -> bool;
    fn has_shift(&self) -> bool;
    fn has_mounted_vehicle(&self) -> bool;
    fn close_kin(&self, other: &Self) -> bool;
    fn specialty(&self) -> Option<&str>;
    fn work_as(&mut self, role: Option<String>);
    fn aspiration(&self) -> &str;
    fn seeking(&self) -> bool;
    fn dreads_crafting(&self) -> bool;
    fn parent_id(&self) -> &str;
    fn father_id(&self) -> Option<&str>;
    fn partner_id(&self) -> Option<&str>;
    fn friend(&self, id: &str) -> bool;
    fn trust(&self) -> &BTreeMap<String, f32>;
    fn trust_mut(&mut self, id: String) -> &mut f32;
    fn add_friend(&mut self, id: &str, name: &str, tick: u64);
    fn begin_journey(&mut self, target: Place, description: &str, tick: u64);
}
pub(crate) trait Reader {
    fn literacy(&self) -> f32;
    fn set_literacy(&mut self, value: f32);
    fn knows(&self, name: &str) -> bool;
    fn knows_writing(&self) -> bool;
    fn subjects(&self) -> impl Iterator<Item = &String>;
    fn review(&mut self, name: &str);
    fn discover(&mut self, name: &str);
}

pub(crate) trait Learning: Default {
    fn knows(&self, name: &str) -> bool;
    fn learn(&mut self, name: &str);
    fn ready(&self, name: &str) -> bool;
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum BuildingKind {
    Bakery,
    BookStore,
    Cafe,
    Cathedral,
    Granary,
    GraveStone,
    Inn,
    Library,
    Market,
    MarketStall,
    Mosque,
    Observatory,
    Pagoda,
    Restaurant,
    School,
    Scribe,
    Shrine,
    Stadium,
    Synagogue,
    Tavern,
    Temple,
    University,
    Warehouse,
    Other,
}

pub(crate) trait Venue {
    fn kind(&self) -> BuildingKind;
    fn kind_name(&self) -> &'static str;
    fn footprint(&self) -> (u8, u8);
    fn is_home(&self) -> bool;
    fn is_operational(&self) -> bool;
    fn is_ruined(&self) -> bool;
    fn closest_footprint_tile(&self, x: i32, y: i32) -> Place;
    fn owner_lineage(&self) -> Option<Sym>;
    fn id(&self) -> u32;
    fn x(&self) -> i32;
    fn y(&self) -> i32;
    fn decorative(&self) -> bool;
    fn built_at_tick(&self) -> u64;
    fn damage(&self) -> f32;
    fn stock(&self) -> u32;
    fn serve(&mut self);
    fn unsold_suppers(&self) -> u8;
    fn leftovers(&mut self, n: u8);
}

pub(crate) trait Community {
    type Person: Guest;
    type Knowledge: Learning;
    fn guests(&self) -> &[Self::Person];
    fn guests_mut(&mut self) -> &mut [Self::Person];
    fn readers(&mut self) -> (&Culture, &mut [Self::Person]);
    fn rival_trust() -> f32;

    fn congregation(&mut self) -> (&[Self::Person], &mut Culture);
    fn barred_from_work(&self, o: &Self::Person) -> bool;
    fn set_outing_target(&mut self, idx: usize, target: Place) -> bool;
    fn walk_within_call(&mut self, idx: usize, target: Place, steps: u64);
    fn spread(idx: usize, tick: u64, salt: u64, range: i32) -> i32;
    fn collect_knowledge(known: &mut Self::Knowledge, o: &Self::Person);
    fn subject(name: &str) -> Subject;
}

pub(crate) trait Venues: Community {
    type Site: Venue;
    fn venues(&self) -> &[Self::Site];
    fn venues_mut(&mut self) -> &mut [Self::Site];
    fn supper_guests(&mut self) -> (&mut [Self::Person], &mut [Self::Site]);
    fn shelves(&mut self) -> (&mut Culture, &[Self::Site]);
    fn occupied(&self) -> FxHashSet<Place>;
    fn clear(&self, occupied: &FxHashSet<Place>, kind: BuildingKind, x: i32, y: i32) -> bool;
    fn cells(kind: BuildingKind, x: i32, y: i32) -> impl Iterator<Item = Place>;
    fn next_site(&mut self) -> u32;
    fn monument(&mut self, id: u32, kind: BuildingKind, x: i32, y: i32, owner: String, tick: u64);
    fn remove_monument(&mut self, id: u32);
    fn changed(&mut self);
    fn tile(&self, x: i32, y: i32) -> Tile;
    fn is_good_land_target(&self, x: i32, y: i32) -> bool;
    fn center(&self, id: u32) -> Option<[i32; 2]>;
}

pub(crate) trait Traditions {
    fn culture(&self) -> &Culture;
    fn culture_mut(&mut self) -> &mut Culture;
    fn now(&self) -> u64;
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng;
    fn event(&mut self, tick: u64, kind: &str, who: Who<'_>, detail: &str);
    fn add_headline(&mut self, line: (u64, String));
    fn homes(&self) -> &crate::hashing::FxHashMap<String, [i32; 3]>;
    fn tribe_name(&self, lid: &str) -> String;
    fn realm(&self, lid: &str) -> Option<Realm<'_>>;
    fn same_side(&self, a: &str, b: &str) -> bool;
    fn shared_festival(&mut self);
    fn shared_joy(&mut self, a: &str, b: &str, delta: f32);
    fn population(&self, lid: &str) -> usize;
    fn era(&self, lid: &str) -> Era;
    fn known_era(&self, lid: &str) -> Option<Era>;
    fn state_religion(&self, lid: &str) -> bool;
    fn release_land(&mut self, living: &FxHashSet<String>);
}

pub(crate) trait Provisions {
    fn stock(&self, lid: &str) -> u32;
    fn bread(&self, lid: &str) -> u32;
    fn take_loaf(&mut self, lid: &str) -> bool;
    fn scarcity(&self) -> bool;
    fn recession(&self, lid: &str) -> bool;
    fn safety_net(&self, lid: &str) -> Option<u64>;
    fn subsidize(&mut self, lid: &str);
    fn sale(&mut self, lid: &str, price: u32);
}
pub(crate) trait World: Venues + Traditions + Provisions + Sized {}
impl<T: Venues + Traditions + Provisions> World for T {}

pub(crate) enum Who<'a> {
    Named(&'a str),
    Person(usize),
}
