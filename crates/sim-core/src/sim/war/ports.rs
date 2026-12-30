//! What a campaign needs, from a combatant to the peoples behind them.
use super::{Conflict, War as Campaigns};
use crate::hashing::{FxHashMap, FxHashSet};
use crate::intern::Sym;
use crate::world::tiles::Tile;
use std::collections::{BTreeMap, BTreeSet};
pub(crate) type Place = (i32, i32);
pub(crate) type Territory = FxHashMap<Sym, FxHashSet<Place>>;
pub(crate) type Owners = FxHashMap<Place, Sym>;
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Harm {
    Fight,
    Murder,
    War,
    Other,
}
pub(crate) struct Town<'a> {
    pub id: u32,
    pub lineage: &'a str,
    pub center: [i32; 2],
}

pub trait Combatant: Sized {
    fn alive(&self) -> bool;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    /// How hard their people hit, against 1 for most.
    fn might(&self) -> f32;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn health(&self) -> f32;
    fn energy(&self) -> f32;
    fn hydration(&self) -> f32;
    fn fear_level(&self) -> f32;
    fn home_x(&self) -> f32;
    fn home_y(&self) -> f32;
    fn is_leader(&self) -> bool;
    fn wealth(&self) -> u32;
    fn inv_food(&self) -> u8;
    fn age(&self) -> u32;
    fn aggression(&self) -> f32;
    fn social_tendency(&self) -> f32;
    fn fear(&self) -> f32;
    fn name(&self) -> &str;
    fn conflict(&self) -> &Conflict;
    fn can_combat(&self) -> bool;
    fn infant(&self) -> bool;
    fn close_kin(&self, other: &Self) -> bool;
    fn faith(&self) -> Option<&str>;
    fn specialty(&self) -> Option<&str>;
    fn knows(&self, what: &str) -> bool;
    fn has_tool(&self, what: &str) -> bool;
    fn on_journey(&self) -> bool;
    fn has_destination(&self) -> bool;
    fn attitude_toward(&self, other: &str) -> f32;
    fn update_attitude(&mut self, other: &str, delta: f32);
    fn think(&mut self, text: &str, tick: u64);
    fn log_life(&mut self, tick: u64, kind: &str, text: String);
    fn march_prepared(&mut self, steps: Option<Vec<Place>>, target: Place, thought: &str, tick: u64) -> bool;
    fn head_home(&mut self);
    fn join(&mut self, people: Sym);
    fn trust(&mut self, other: Sym, value: f32);
    fn pay(&mut self, amount: u32);
    fn receive(&mut self, amount: u32);
    fn wound(&mut self, health: f32, by: Sym, tick: u64, battle: bool);
    fn frighten(&mut self, level: f32);
    fn fall(&mut self);
    fn wear_weapon(&mut self);
    fn take_spoils(people: &mut [Self], fallen: usize, victor: usize, tick: u64);
}

pub trait Dispatches {
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str);
}

pub(crate) trait Casualties {
    fn combat_death(&mut self, tick: u64);
}

pub(crate) trait Defence {
    fn operational(&self) -> bool;
    fn kind(&self) -> DefenceKind;
    fn owner(&self) -> Option<&str>;
    fn footprint(&self) -> (i32, i32);
    fn position(&self) -> Place;
}
pub(crate) enum DefenceKind {
    Wall,
    Tower,
    Watchtower,
    Barracks,
    Castle,
    Gate,
    Fence,
    Other,
}

pub(crate) trait Earthworks {
    fn structure_at(&self, x: i32, y: i32) -> f32;
}

pub(crate) trait Military {
    fn requires_service(&self) -> bool;
    fn treasury(&self) -> u64;
}

pub(crate) trait Arms {
    fn modern(&self) -> bool;
}

pub(crate) trait Forces {
    type Fighter: Combatant;
    fn fighters(&self) -> &[Self::Fighter];
    fn fighters_mut(&mut self) -> &mut [Self::Fighter];
    fn muster(&mut self) -> (&[Self::Fighter], &mut rand_chacha::ChaCha8Rng);
    fn negotiators(&mut self) -> (&mut Campaigns, &mut [Self::Fighter]);
    fn refresh_lineages(&mut self);
    fn warded(&self, x: f32, y: f32) -> bool;
    fn understanding(&self, us: &str, them: &str) -> f32;
}

pub(crate) trait Chronicle {
    fn campaigns(&self) -> &Campaigns;
    fn campaigns_mut(&mut self) -> &mut Campaigns;
    fn now(&self) -> u64;
    fn chance(&self, p: f32, times: u64) -> f32;
    fn draws(&mut self) -> &mut rand_chacha::ChaCha8Rng;
    fn event(&mut self, tick: u64, kind: &str, who: &str, detail: &str);
    fn add_headline(&mut self, line: (u64, String));
    fn gifts(&mut self) -> Vec<(String, String)>;
    fn quarrels(&mut self) -> Vec<(String, String)>;
    /// What the way a tribe lives does to its name among its neighbours, each day.
    fn renown(&self, lineage: &str) -> f32;
}

pub(crate) trait Powers {
    fn tribe_name(&self, lid: &str) -> String;
    fn known_name(&self, lid: &str) -> Option<&String>;
    fn leader(&self, lid: &str) -> Option<&str>;
    fn councillor(&self, lid: &str, id: Sym) -> bool;
    fn governed(&self, lid: &str) -> bool;
    fn sides(&self) -> &BTreeMap<String, u32>;
    fn warlike(&self, lid: &str) -> bool;
    fn peaceful(&self, lid: &str) -> bool;
    fn ambition(&self) -> f32;
    fn pressed_claims(&self) -> BTreeSet<(String, String)>;
    fn drop_claim(&mut self, holder: &str, on: &str);
    fn annex(&mut self, winner: &str, loser: &str);
    fn forget_absorbed(&mut self, from: &str);
    fn faiths(&self) -> impl Iterator<Item = (&str, &'static str)>;
    fn carry_off_books(&mut self, loser: &str, winner: &str, front: [i32; 2]);
}

pub(crate) trait Frontiers {
    fn towns(&self) -> impl Iterator<Item = Town<'_>>;
    fn cede(&mut self, id: u32, to: &str) -> Option<[i32; 2]>;
    fn transfer_buildings(&mut self, town: Option<u32>, from: &str, to: &str);
    fn territory(&self) -> &Territory;
    fn owners(&self) -> &Owners;
    fn transfer_land(&mut self, from: &str, to: &str, tiles: &[Place]);
    fn tile(&self, x: i32, y: i32) -> Tile;
    fn area() -> usize;
    fn slot(x: i32, y: i32) -> Option<usize>;
    fn routes(&self, trips: &[(Place, Place)]) -> Vec<Option<Vec<Place>>>;
}
pub(crate) trait World: Forces + Chronicle + Powers + Frontiers + Sized {}
impl<T: Forces + Chronicle + Powers + Frontiers> World for T {}
