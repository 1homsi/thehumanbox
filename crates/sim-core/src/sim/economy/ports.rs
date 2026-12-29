//! What the economy needs from the rest of the world, in its own words.

use crate::intern::Sym;
use std::collections::BTreeMap;

/// How far trade and craft have come. Prices, money and equipment go by it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Age {
    PreStone,
    Stone,
    Bronze,
    Iron,
    Classical,
    Medieval,
    Renaissance,
    Industrial,
    Modern,
    Information,
    Atomic,
    Digital,
    Solar,
    Genetic,
    Cyber,
    Interstellar,
    Beyond,
}

/// Someone as the labour market sees them.
#[derive(Clone, Copy)]
pub(crate) struct Worker {
    pub tribe: Sym,
    pub has_trade: bool,
    /// Would rather wander than settle to a job.
    pub roams: bool,
    pub on_shift: bool,
    pub has_work: bool,
    pub health: f32,
    pub infection: f32,
}

/// Two grown partners, and how far apart they and the homes they keep are.
pub(crate) struct Couple {
    pub who: usize,
    pub partner: usize,
    pub apart: f32,
    pub homes_apart: f32,
}

/// Someone old enough to go to market.
pub(crate) struct MarketGoer {
    pub energy: f32,
    pub water: f32,
    pub health: f32,
    /// Not already on their way somewhere.
    pub free: bool,
}

/// A way between two towns that is road from end to end.
pub(crate) struct Way {
    /// Each stretch of road, and whether it is walked backwards.
    pub legs: Vec<(u32, bool)>,
    pub walk: u64,
    pub length: f64,
    pub grade: u8,
}

/// The people who work and buy, by index. An index holds for one call into the economy.
pub(crate) trait Workforce {
    fn count(&self) -> usize;
    /// `None` for anyone who is not a living adult.
    fn worker(&self, who: usize) -> Option<Worker>;
    /// Living adults whose partner, of the same tribe, counts them as theirs, by index of the first.
    fn couples(&self) -> Vec<Couple>;
    fn coins(&self, who: usize) -> u32;
    fn give_coins(&mut self, who: usize, coins: u32);
    fn take_coins(&mut self, who: usize, coins: u32);
    fn energy(&self, who: usize) -> f32;
    fn food(&self, who: usize) -> u8;
    fn think(&mut self, who: usize, thought: &str);
}

/// The people who trade.
pub(crate) trait Trader {
    fn alive(&self, who: usize) -> bool;
    fn id(&self, who: usize) -> Sym;
    fn name(&self, who: usize) -> String;
    fn tribe(&self, who: usize) -> Sym;
    /// The tile they stand on.
    fn spot(&self, who: usize) -> [i32; 2];
    fn is_merchant(&self, who: usize) -> bool;
    /// `None` for the very young.
    fn market_goer(&self, who: usize) -> Option<MarketGoer>;
    /// Sends someone to a free spot within `range` of `place`. Returns whether they set out.
    fn send_near(&mut self, who: usize, place: [i32; 2], range: i32) -> bool;
    /// How well two people understand each other, from none to one.
    fn speak_alike(&self, a: usize, b: usize) -> f32;
    fn warm_to(&mut self, who: usize, tribe: &str, amount: f32);
    /// The buyer and the seller, when there is one, talk and learn from each other over a sale.
    fn met_in_trade(&mut self, seller_tribe: &str, buyer: usize, seller: Option<usize>);
    /// Whoever sent a caravan learns how well it paid.
    fn credit_dispatch(&mut self, sender: &str, memory: &str, reward: f32);
}

/// What people carry.
pub(crate) trait Carrier {
    fn stock(&self, who: usize, good: &str) -> u32;
    fn room(&self, who: usize, good: &str) -> u32;
    /// Returns how much of it they had room for.
    fn add(&mut self, who: usize, good: &str, amount: u32) -> u32;
    /// All of `amount` or nothing. Returns whether they had it.
    fn take(&mut self, who: usize, good: &str, amount: u32) -> bool;
    fn land_goods(&self, who: usize) -> Vec<(String, u32)>;
    /// Tools they could part with, by name.
    fn spare_tools(&self, who: usize) -> Vec<(String, u32)>;
    fn sell_meal(&mut self, seller: usize, buyer: usize, price: u32);
}

pub(crate) trait Roads {
    fn way(&self, from: [i32; 2], to: [i32; 2]) -> Option<Way>;
    /// The share of the straight line between two places that is road.
    fn road_share(&self, from: [i32; 2], to: [i32; 2]) -> f32;
    /// The tile this far along a way, from none to one.
    fn point_along(&self, legs: &[(u32, bool)], progress: f64) -> Option<[i32; 2]>;
    fn wear_path(&mut self, x: i32, y: i32, amount: f32);
    fn travel(&mut self, way: &Way);
    /// A trade caravan set out, by road when there was a `way`, for a place this far off.
    fn caravan_left(&mut self, way: Option<&Way>, straight: f64);
    fn snowing(&self) -> bool;
}

/// How tribes stand with each other.
pub(crate) trait Relations {
    /// Whether two tribes are bound by a treaty that favours trade.
    fn trade_treaty(&self, a: &str, b: &str) -> bool;
    /// Whether two tribes are in battle, or were within this many ticks.
    fn fought_within(&self, a: &str, b: &str, ticks: u64) -> bool;
    /// How well two tribes understand each other, from none to one.
    fn understanding(&self, a: &str, b: &str) -> f32;
    fn traded(&mut self, tribe: &str);
}

/// Where tribes live.
pub(crate) trait Town {
    fn on_map(&self, at: [i32; 2]) -> bool;
    /// Every settled tribe's centre: its main town, or the middle of its people and buildings.
    fn settlements(&self, main_town: bool) -> BTreeMap<String, [i32; 2]>;
    /// Where each tribe's main town stands, `None` for one that has none. `fresh` counts again instead of
    /// using this tick's census.
    fn town_centres(&self, tribes: &[&str], fresh: bool) -> Vec<Option<[i32; 2]>>;
    /// The middle of every working market, with its tribe.
    fn working_markets(&self) -> Vec<(Sym, [i32; 2])>;
    /// `None` when nothing is known of the tribe.
    fn age(&self, tribe: &str) -> Option<Age>;
}

pub(crate) trait Treasury {
    /// `None` when the tribe has no government.
    fn treasury(&self, tribe: &str) -> Option<u64>;
    fn spend_treasury(&mut self, tribe: &str, coins: u64);
}

pub(crate) trait News {
    fn now(&self) -> u64;
    /// Zero up to one.
    fn roll(&mut self) -> f32;
    /// The tribe's name, or `unnamed` when it has none.
    fn named(&self, tribe: &str, unnamed: &str) -> String;
    /// The tribe's name, or its id when it has none.
    fn tribe_name(&self, tribe: &str) -> String {
        self.named(tribe, tribe)
    }
    fn headline(&mut self, line: String);
    fn event_at(&mut self, tick: u64, kind: &str, who: &str, what: &str);
    fn event(&mut self, kind: &str, who: &str, what: &str) {
        self.event_at(self.now(), kind, who, what);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Stage {
    Child,
    Teen,
    Adult,
    Elder,
}

/// What a tribe's laws say about pay and public services.
pub(crate) struct Policy {
    pub tax_rate: f32,
    pub education: bool,
    pub healthcare: bool,
    pub safety_net: bool,
    pub military_service: bool,
    pub child_labour_ban: bool,
    pub age: Age,
}

pub(crate) struct Earner {
    pub tribe: Sym,
    pub stage: Stage,
    pub trade: Option<String>,
    pub at: (f32, f32),
    /// They studied economics, and know what to ask for their work.
    pub economist: bool,
}

/// A working shop. One without a tribe serves everybody.
pub(crate) struct Workplace {
    pub at: (f32, f32),
    pub kind: &'static str,
    pub tribe: Option<Sym>,
}

pub(crate) trait Payroll {
    fn policies(&self) -> Vec<(String, Policy)>;
    /// Moves the taxes every government has withheld into its treasury.
    fn remit_all_taxes(&mut self);
    fn withhold_taxes(&mut self, tribe: &str, coins: u64);
    fn keep_army(&mut self, tribe: &str, keep: bool);
    fn workplaces(&self) -> Vec<Workplace>;
    /// `None` for the dead.
    fn earner(&self, who: usize) -> Option<Earner>;
    fn ticks_lived(&self, who: usize) -> u32;
    fn tire(&mut self, who: usize, energy: f32);
    /// Hands someone a weapon. Returns false when they have one.
    fn issue(&mut self, who: usize, weapon: &str) -> bool;
    fn schooled(&mut self, who: usize, literacy: f32);
    fn treated(&mut self, who: usize, health: f32, illness: f32);
}

/// What someone has with them to trade.
pub(crate) struct Pack {
    pub who: usize,
    pub tribe: Sym,
    pub x: f32,
    pub y: f32,
    pub food: u8,
    pub water: u8,
    pub wood: u8,
    pub stone: u8,
    pub tools: BTreeMap<String, u8>,
    pub coins: u32,
    pub barters: bool,
    /// Keeps one serving more than others do.
    pub plans_ahead: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Standing {
    Poor,
    Middling,
    Rich,
}

/// People trading face to face.
pub(crate) trait Bazaar {
    /// Everybody alive who has lived longer than this many ticks.
    fn packs(&self, older_than: u32) -> Vec<Pack>;
    fn pack(&self, who: usize) -> Pack;
    /// Moves one of a good.
    fn hand_over(&mut self, from: usize, to: usize, good: &str);
    /// Two people bartered. Returns whether that was new to either.
    fn first_barter(&mut self, a: usize, b: usize) -> bool;
    /// Two people traded for coin. Returns whether that was new to either.
    fn first_coin(&mut self, seller: usize, buyer: usize) -> bool;
    fn set_standing(&mut self, who: usize, standing: Standing);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum StoreKind {
    Granary,
    Warehouse,
    Bakery,
    Mill,
}

/// A working building that keeps or makes food.
pub(crate) struct Store {
    /// Its place in the list, for `stock_in`, `draw` and `put`.
    pub index: usize,
    pub id: u32,
    pub kind: StoreKind,
    pub at: [i32; 2],
    pub tribe: Option<Sym>,
    pub town: Option<u32>,
    pub stock: u32,
}

pub(crate) trait Stores {
    /// Loaves a bakery has room for.
    const SHELF: u32;
    /// Grain a bakery takes at a time.
    const BATCH: u32;
    fn stores(&self) -> Vec<Store>;
    fn stock_in(&self, store: usize) -> u32;
    fn draw(&mut self, store: usize, amount: u32);
    fn put(&mut self, store: usize, amount: u32);
}

/// Someone who might rob a store, or guard it.
pub(crate) struct Resident {
    pub who: usize,
    pub at: [i32; 2],
    pub stage: Stage,
    pub energy: f32,
    pub health: f32,
    pub infection: f32,
    pub fear: f32,
    pub without_food: bool,
    /// On dry land with nothing to do.
    pub idle: bool,
    pub strolling: bool,
    /// Trained to keep watch.
    pub patrols: bool,
}

#[derive(Clone, Copy)]
pub(crate) enum Law {
    FeedsTheHungry,
    ForbidsTheft,
}

pub(crate) trait Security {
    fn population(&self, tribe: Sym) -> usize;
    fn residents(&self, tribe: Sym) -> Vec<Resident>;
    fn law(&self, tribe: &str, law: Law) -> bool;
    fn carry_max(&self, who: usize) -> u32;
    /// Leaves someone with exactly this much food in hand.
    fn serve(&mut self, who: usize, food: u8);
    fn frighten(&mut self, who: usize, fear: f32);
    fn open_ground(&self, at: [i32; 2]) -> bool;
    fn set_out(&mut self, who: usize, to: [i32; 2], thought: &str, tick: u64);
    fn think_at(&mut self, who: usize, thought: &str, tick: u64);
}

pub(crate) struct Settlement {
    pub id: u32,
    pub tribe: Sym,
    pub centre: [i32; 2],
    /// What the town lives by.
    pub role: &'static str,
}

pub(crate) struct Household {
    pub who: usize,
    pub tribe: Sym,
    pub at: (f32, f32),
    pub home: [i32; 2],
    pub energy: f32,
    pub health: f32,
    /// Food, wood and stone.
    pub held: [u8; 3],
    pub without_food: bool,
    pub fetches_stone: bool,
}

pub(crate) trait Households {
    /// A home this close to a town's centre belongs to the town.
    const TOWN_REACH: i32;
    /// Everybody alive.
    fn households(&self) -> Vec<Household>;
    fn towns(&self) -> Vec<Settlement>;
    /// Which goods a town is short of and has to spare, one bit each.
    fn mark_supply(&mut self, town: u32, short: u8, spare: u8);
    fn scarce_season(&self) -> bool;
    fn give_back(&mut self, who: usize, good: &str, amount: u32);
}

/// What a tribe remembers another for.
#[derive(Clone, Copy)]
pub(crate) enum Memory {
    Trade,
    Relief,
    Gift,
    Tribute,
}

/// A shipment to count.
pub(crate) enum Tally {
    Relief {
        food: u32,
    },
    Tribute,
    Supply {
        good: usize,
        amount: u32,
        on_road: bool,
        within: bool,
    },
    SupplyArrived,
}

pub(crate) trait Diplomacy {
    fn same_side(&self, a: &str, b: &str) -> bool;
    /// Whether a treaty obliges two tribes to help each other.
    fn pledged_help(&self, a: &str, b: &str) -> bool;
    fn opinion(&self, holder: &str, other: &str, mood: f32) -> f32;
    /// How each tribe's people feel about other tribes.
    fn moods(&self) -> BTreeMap<String, BTreeMap<Sym, f32>>;
    /// Every vassal and its overlord.
    fn vassals(&self) -> Vec<(String, String)>;
    fn remember(&mut self, holder: &str, other: &str, what: Memory, change: f32);
    fn remember_both(&mut self, a: &str, b: &str, what: Memory, change: f32);
    fn tally(&mut self, shipment: Tally);
}
