//! What buildings and towns need from the rest of the world, in their own words.

use super::{buildings::BuildingKind, town::Town, Settlements};
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::world::tiles::Tile;
use std::collections::BTreeSet;

/// The size of the map and what its road layer holds. The numbers come from the adapter.
pub(crate) struct Map;

pub(crate) trait Dimensions {
    const WIDTH: usize;
    const HEIGHT: usize;
    const ROAD_NONE: u8;
    const ROAD_TRACK: u8;
    fn in_bounds(x: i32, y: i32) -> bool;
    fn idx(x: i32, y: i32) -> usize;
}

pub(crate) const WIDTH: usize = Map::WIDTH;
pub(crate) const HEIGHT: usize = Map::HEIGHT;
pub(crate) const ROAD_NONE: u8 = Map::ROAD_NONE;
pub(crate) const ROAD_TRACK: u8 = Map::ROAD_TRACK;

/// How far a tribe has come, which decides what it can build.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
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
    Space,
    Digital,
    Quantum,
    Solar,
    Fusion,
    Genetic,
    Orbital,
    Lunar,
    Martian,
    Cyber,
    Neural,
    Posthuman,
    Interstellar,
    Singularity,
    Galactic,
    Dyson,
    Kardashev2,
    Kardashev3,
    Stellar,
    Nebular,
    Universal,
    Multiverse,
    Transcendent,
    Eldritch,
    Voidborn,
    Chronal,
    Akashic,
    Entropic,
    Oneiric,
    Mythic,
    Demiurge,
    Pantheon,
    Omega,
    Rebirth,
    Bloom,
    Confluence,
    Starweave,
}

impl Age {
    pub(crate) const ALL: [Age; 48] = [
        Age::PreStone,
        Age::Stone,
        Age::Bronze,
        Age::Iron,
        Age::Classical,
        Age::Medieval,
        Age::Renaissance,
        Age::Industrial,
        Age::Modern,
        Age::Information,
        Age::Atomic,
        Age::Space,
        Age::Digital,
        Age::Quantum,
        Age::Solar,
        Age::Fusion,
        Age::Genetic,
        Age::Orbital,
        Age::Lunar,
        Age::Martian,
        Age::Cyber,
        Age::Neural,
        Age::Posthuman,
        Age::Interstellar,
        Age::Singularity,
        Age::Galactic,
        Age::Dyson,
        Age::Kardashev2,
        Age::Kardashev3,
        Age::Stellar,
        Age::Nebular,
        Age::Universal,
        Age::Multiverse,
        Age::Transcendent,
        Age::Eldritch,
        Age::Voidborn,
        Age::Chronal,
        Age::Akashic,
        Age::Entropic,
        Age::Oneiric,
        Age::Mythic,
        Age::Demiurge,
        Age::Pantheon,
        Age::Omega,
        Age::Rebirth,
        Age::Bloom,
        Age::Confluence,
        Age::Starweave,
    ];

    /// The age after this one, or this one when it is the last.
    pub(crate) fn next(self) -> Self {
        Self::ALL.get(self as usize + 1).copied().unwrap_or(self)
    }
}

/// How big a fight is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Fight {
    Skirmish,
    Raid,
    Siege,
    Battle,
    War,
}

/// What a tribe remembers another for.
#[derive(Clone, Copy)]
pub(crate) enum Memory {
    Relief,
    Gift,
    Betrayal,
}

/// A tribe that keeps village stores.
pub(crate) struct Tribe {
    pub lineage: String,
    /// Its living members, by index.
    pub members: Vec<usize>,
    /// Its standing homes.
    pub dwellings: Vec<(i32, i32)>,
}

/// A walk to plan: from a tile, to a tile.
pub(crate) type Trip = ((i32, i32), (i32, i32));
pub(crate) type Steps = Vec<(i32, i32)>;

/// The land that is built on.
pub(crate) trait Ground {
    fn tile(&self, x: i32, y: i32) -> Tile;
    fn road_at(&self, x: i32, y: i32) -> u8;
    fn fertility_at(&self, x: i32, y: i32) -> f32;
    fn is_wet(&self, x: i32, y: i32) -> bool;
    fn wooded(&self, x: i32, y: i32) -> bool;
    fn open_water_around(&self, x: i32, y: i32, width: u8, height: u8) -> usize;
    fn open_water_on_sides(&self, x: i32, y: i32, width: u8, height: u8) -> usize;
    fn drain(&mut self, x: i32, y: i32);
    fn make_barren(&mut self, x: i32, y: i32);
    fn lay_track(&mut self, x: i32, y: i32);
    fn wear_path(&mut self, x: i32, y: i32, strength: f32);
}

/// Who someone is.
pub(crate) trait Character {
    fn alive(&self) -> bool;
    fn id(&self) -> Sym;
    fn name(&self) -> &str;
    fn lineage_id(&self) -> Sym;
    fn age(&self) -> u32;
    fn grown(&self) -> bool;
    fn is_child(&self) -> bool;
    fn is_woman(&self) -> bool;
    fn can_teach(&self) -> bool;
    fn can_have_children(&self) -> bool;
    fn is_leader(&self) -> bool;
    fn step_down(&mut self);
    fn has_partner(&self) -> bool;
    fn child_of(&self, parent: Sym) -> bool;
    fn aspiration(&self) -> &str;
    fn curiosity(&self) -> f32;
    fn social_tendency(&self) -> f32;
    fn aggression(&self) -> f32;
    fn resilience(&self) -> f32;
}

/// How someone is doing.
pub(crate) trait Wellbeing {
    fn health(&self) -> f32;
    fn set_health(&mut self, value: f32);
    fn energy(&self) -> f32;
    fn set_energy(&mut self, value: f32);
    fn comfort(&self) -> f32;
    fn set_comfort(&mut self, value: f32);
    fn hope(&self) -> f32;
    fn set_hope(&mut self, value: f32);
    fn fear_level(&self) -> f32;
    fn set_fear_level(&mut self, value: f32);
    fn boredom(&self) -> f32;
    fn set_boredom(&mut self, value: f32);
    fn loneliness(&self) -> f32;
    fn set_loneliness(&mut self, value: f32);
    fn grief_ticks(&self) -> u32;
    fn set_grief_ticks(&mut self, value: u32);
    fn infection(&self) -> f32;
    fn ease_sickness(&mut self, amount: f32);
    fn hurt_in_disaster(&mut self, tick: u64);
}

/// What someone carries and owns.
pub(crate) trait Belongings {
    fn wealth(&self) -> u32;
    fn pay(&mut self, coins: u32);
    fn earn(&mut self, coins: u32);
    fn inv_food(&self) -> u8;
    fn take_food(&mut self, meals: u8);
    fn add_food(&mut self, meals: u8);
    fn hold_food(&mut self, meals: u8);
    fn inv_wood(&self) -> u8;
    fn take_wood(&mut self, amount: u8);
    fn add_wood(&mut self, amount: u8);
    fn inv_stone(&self) -> u8;
    fn take_stone(&mut self, amount: u8);
    fn add_stone(&mut self, amount: u8);
    fn provisions(&self) -> u8;
    fn has_tool(&self, tool: &str) -> bool;
    fn furniture(&self) -> &[String];
    fn furnish(&mut self, piece: String);
    /// Gives a home its look, once.
    fn choose_home_style(&mut self, seed: u32);
}

/// Where someone is and where they are going.
pub(crate) trait Whereabouts {
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    #[cfg(test)]
    fn stand_at(&mut self, x: f32, y: f32);
    fn home_x(&self) -> f32;
    fn home_y(&self) -> f32;
    fn move_home(&mut self, x: f32, y: f32);
    fn riding(&self) -> bool;
    fn water_ticks(&self) -> u32;
    fn travelling(&self) -> bool;
    fn destination(&self) -> Option<(i32, i32)>;
    /// What they are travelling for.
    fn errand(&self) -> Option<&str>;
    fn begin_journey(&mut self, to: (i32, i32), description: &str, tick: u64);
    /// Sets out on a route already planned. Returns false when there is none.
    fn march_prepared(&mut self, steps: Option<Steps>, to: (i32, i32), description: &str, tick: u64) -> bool;
    fn stop_journey(&mut self);
    fn stop_wandering(&mut self);
    /// Whether they are carrying out an order.
    fn under_orders(&self, now: u64) -> bool;
}

/// What someone does and knows.
pub(crate) trait Craft {
    fn specialty(&self) -> Option<&str>;
    fn take_trade(&mut self, trade: &str);
    fn seeks_work(&self) -> bool;
    fn leave_work(&mut self);
    fn fetch_stone_until(&mut self, tick: u64);
    fn forget_last_action(&mut self);
    fn knows(&self, what: &str) -> bool;
    fn discover(&mut self, what: &str);
    fn literacy(&self) -> f32;
    fn practise_reading(&mut self, amount: f32);
    fn piety(&self) -> f32;
    fn set_piety(&mut self, value: f32);
    fn think(&mut self, text: &str, tick: u64);
    fn set_thought(&mut self, text: String);
    fn log_life_rel(
        &mut self,
        tick: u64,
        kind: &str,
        text: String,
        other: Option<String>,
        other_name: Option<String>,
    );
}

/// How someone stands with others.
pub(crate) trait Ties: Sized {
    fn is_friend(&self, id: &str) -> bool;
    fn close_kin(&self, other: &Self) -> bool;
    fn trust_in(&self, id: &str) -> f32;
    fn trust_more(&mut self, id: &str, amount: f32);
    fn attitude_toward(&self, tribe: &str) -> f32;
    fn join_people(&mut self, tribe: Sym);
}

pub(crate) trait Resident: Character + Wellbeing + Belongings + Whereabouts + Craft + Ties {}

pub(crate) trait Residents {
    type Person: Resident;
    fn people(&self) -> &[Self::Person];
    fn people_mut(&mut self) -> &mut [Self::Person];
    /// Everybody alive, with their place in `people`.
    fn living(&self) -> impl Iterator<Item = (usize, &Self::Person)>;
    fn population_limit(&self) -> usize;
    /// Whether the law keeps someone out of work.
    fn barred_from_work(&self, person: &Self::Person) -> bool;
    /// A pass of building work is practice, and the crew learn from each other.
    fn practise_building(&mut self, who: usize, crew: &[usize]);
    /// The trade a building needs, and the age that trade starts in.
    fn trade_at(&self, kind: BuildingKind) -> Option<(Age, &'static str)>;
    /// Suppers a tavern can fail to sell before it closes.
    fn closes_after(&self) -> u8;
}

pub(crate) trait Terrain {
    type Ground: Ground;
    fn ground(&self) -> &Self::Ground;
    fn ground_mut(&mut self) -> &mut Self::Ground;
    fn tile(&self, x: i32, y: i32) -> Tile {
        self.ground().tile(x, y)
    }
    fn road_at(&self, x: i32, y: i32) -> u8 {
        self.ground().road_at(x, y)
    }
    fn set(&mut self, x: i32, y: i32, tile: Tile);
    fn fire_intensity(&self, x: i32, y: i32) -> f32;
    fn hazard_at(&self, x: i32, y: i32) -> f32;
    /// Whether a building here would stand in water that floods.
    fn flood_ground(&self, kind: BuildingKind, x: i32, y: i32) -> bool;
    /// How hard a storm is blowing, zero when there is none.
    fn storm(&self) -> f32;
    fn scarce_season(&self) -> bool;
    fn is_good_land_target(&self, x: i32, y: i32) -> bool;
    fn nearest_land_from(&self, x: i32, y: i32, radius: i32) -> Option<(i32, i32)>;
    fn well_within_reach(&self, x: i32, y: i32) -> bool;
}

pub(crate) trait Ways {
    fn plan_road(&self, from: [i32; 2], to: [i32; 2]) -> Option<Vec<[i32; 2]>>;
    fn plan_routes(&self, trips: &[Trip]) -> Vec<Option<Steps>>;
    /// The tiles of the road that joins two places, none when no road does.
    fn road_between(&self, from: [i32; 2], to: [i32; 2]) -> Vec<[i32; 2]>;
    /// How many finished roads lead to a town.
    fn roads_at(&self, town: u32, centre: [i32; 2]) -> usize;
    /// Whether a tribe has a whole road worth the name, paved for traffic when `modern`.
    fn has_long_road(&self, tribe: Sym, modern: bool) -> bool;
    /// Lets the paving of an abandoned town wear away.
    fn wear_road(&mut self, tiles: &[[i32; 2]]);
    fn way_blocks(&self, kind: BuildingKind, road: u8) -> bool;
    /// Buildings no network reaches, and how long they have gone without.
    fn orphans(&self) -> FxHashMap<u32, f32>;
}

pub(crate) trait Tribes {
    fn age(&self, tribe: &str) -> Age;
    /// When a tribe entered its age.
    fn age_since(&self, tribe: Sym) -> u64;
    /// The highest age a fallen tribe once reached.
    fn recovery_goal(&self, tribe: Sym) -> Option<Age>;
    fn recovering(&self) -> Vec<Sym>;
    fn population(&self, tribe: &str) -> usize;
    fn peak_population(&self, tribe: &str) -> u32;
    fn lineage_center(&self, tribe: &str) -> (i32, i32);
    fn known_name(&self, tribe: &str) -> Option<&str>;
    /// The tribe's name, or `unnamed` when it has none.
    fn tribe_name(&self, tribe: &str, unnamed: &str) -> String {
        self.known_name(tribe).unwrap_or(unnamed).to_owned()
    }
    /// The towns that are capitals.
    fn capitals(&self) -> BTreeSet<u32>;
    /// `None` when the tribe has no government.
    fn treasury(&self, tribe: &str) -> Option<u64>;
    fn spend_treasury(&mut self, tribe: &str, coins: u64);
    /// How far a tribe believes, `None` when it does not pray.
    fn faith(&self, tribe: &str) -> Option<i32>;
    /// How well two tribes understand each other, from none to one.
    fn understanding(&self, a: &str, b: &str) -> f32;
    /// A tribe lives on among another, so its end is no dynasty's death.
    fn taken_in(&mut self, tribe: &str);
}

pub(crate) trait Peace {
    fn same_side(&self, a: &str, b: &str) -> bool;
    fn at_war_with(&self, a: &str, b: &str) -> bool;
    fn friendly_treaty(&self, a: &str, b: &str) -> bool;
    fn standing(&self, holder: &str, other: &str) -> f32;
    fn remember(&mut self, holder: &str, other: &str, what: Memory, change: f32);
    fn road_closed_by_war(&self, a: &str, b: &str) -> bool;
    /// Whether a tribe is fighting, or did within this many ticks.
    fn fought_within(&self, tribe: &str, ticks: u64) -> bool;
    /// Fights going on this close to a place.
    fn battles_near(&self, at: (i32, i32), reach: i32) -> Vec<Fight>;
    /// Whether a tribe is losing on its own ground here, or lost within this many ticks.
    fn losing_near(&self, tribe: &str, centre: [i32; 2], reach: i32, ticks: u64) -> bool;
    /// Battles decided this tick: who lost, who won, and where.
    fn conquests(&self) -> Vec<(String, String, (i32, i32))>;
}

pub(crate) trait Livelihood {
    fn in_recession(&self, tribe: &str) -> bool;
    fn earn_market(&mut self, tribe: &str, coins: u32);
    /// Where carts of food are heading, and the tribes relief is on its way to.
    fn food_on_the_way(&self) -> (BTreeSet<[i32; 2]>, BTreeSet<String>);
    /// How many trade routes with at least this many deliveries end here.
    fn trade_routes_at(&self, centre: [i32; 2], deliveries: u32, reach: i32) -> usize;
    fn has_fields(&self, tribe: &str) -> bool;
    fn fields_of(&self, tribe: &str) -> usize;
    /// The tile of every field.
    fn fields(&self) -> impl Iterator<Item = (i32, i32)>;
    /// The nearest ruined town within reach.
    fn ruin_near(&self, at: [i32; 2], reach: i32) -> Option<[i32; 2]>;
    /// Takes over a ruined town near here, and returns where it stood.
    fn resettle_ruin(&mut self, tribe: &str, at: [i32; 2]) -> Option<[i32; 2]>;
    /// Animals a tribe keeps.
    fn herd(&self, tribe: &str) -> usize;
    fn note_abandoned_towns(&mut self, dropped: &[Town]);
}

pub(crate) trait Chronicle {
    fn now(&self) -> u64;
    /// Zero up to one.
    fn roll(&mut self) -> f32;
    fn pick(&mut self, count: usize) -> usize;
    fn event(&mut self, kind: &str, who: &str, what: &str);
    fn headline(&mut self, line: String);
    fn count_gift(&mut self);
    fn count_role_building(&mut self);
    fn count_role_change(&mut self);
}

pub(crate) trait World: Residents + Terrain + Ways + Tribes + Peace + Livelihood + Chronicle {
    fn settlements(&self) -> &Settlements;
    fn settlements_mut(&mut self) -> &mut Settlements;
    /// Buildings to change while reading the people and the land.
    fn split(&mut self) -> (&mut Settlements, &[Self::Person], &Self::Ground);
}
