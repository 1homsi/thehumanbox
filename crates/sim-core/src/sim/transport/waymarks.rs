//! Cairns that guide people. A traveller far from home stacks stones where
//! they stand, and the cairn tells whoever passes what its builder knew: where
//! home lies, and the food and water nearby. Anyone who passes adds a stone,
//! so a cairn on a travelled way stands for as long as it is of use, while one
//! nobody passes tumbles. People of the builder's tribe bring its news up to
//! date as they go by.
//!
//! There is at most one cairn to a patch of land and [`MOST`] in the world, so
//! the save stays small. Food gets eaten, so a cairn passes on only food its
//! teller walked through a short while before, and someone who finds it gone
//! believes that word no more; water stays put.
//!
//! High ground serves travellers too: [`impl World::look_over`] shows food,
//! water and danger further off the higher someone stands, and people back
//! from a scouting trip tell their kin what they saw, food only while the news is fresh.

use super::ports::*;
use serde::{Deserialize, Serialize};

use crate::hashing::FxHashMap;
use crate::sim::cosmos::DAY_LENGTH;
use crate::world::tiles::Tile;

/// The side of a patch of land, and the least distance between two cairns.
pub const SPACING: i32 = 16;
/// Most cairns standing in the world.
pub const MOST: usize = 384;
/// Someone this close to a cairn reads it.
const READ_WITHIN: i32 = 4;
/// Someone in need sees a cairn this far off and makes for it.
const SEEN_WITHIN: i32 = 14;
/// How far from a cairn the places it tells of may lie.
const TELLS_OF: i32 = 48;
/// How long word of food is trusted.
const FOOD_NEWS: u64 = 3 * DAY_LENGTH;
/// Food tiles together, counting the one underfoot, that make a patch.
const PATCH: usize = 4;
/// How long a cairn stands with nobody passing.
const STANDS: u64 = 60 * DAY_LENGTH;
/// Within this of home nobody needs a cairn.
pub(crate) const HOME_GROUND: i32 = 16;
/// Food or water known this close needs no help to find.
const FAIR_WALK: i32 = 40;
/// Hunger or thirst past which someone looks for help on the way.
const IN_NEED: f32 = 0.45;
/// How sure the reader of a cairn is of what it says.
const TOLD: f32 = 0.5;
/// People passing look out for cairns once every so many ticks.
const LOOK_EVERY: u64 = 4;

/// Someone this close to a place sees whether there is food.
const AT_HAND: i32 = 2;

/// How far someone sees from flat ground, and from the highest peak.
const FLAT_VIEW: i32 = 10;
const PEAK_VIEW: i32 = 30;
/// Ground this high gives a view.
pub(crate) const HIGH_GROUND: f32 = 0.6;
/// How far kin gather to hear a scout's news.
const NEWS_REACH: i32 = 8;

type Place = (i32, i32);

/// Food a cairn told of: where it is, the cairn, and when the food was seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FoodWord {
    pub place: Place,
    pub mark: Place,
    pub told: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Waymark {
    pub x: i32,
    pub y: i32,
    pub lineage: crate::intern::Sym,
    /// The builder's home.
    pub home: Place,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub water: Option<Place>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub food: Option<Place>,
    /// When the food it tells of was seen.
    #[serde(default)]
    pub told: u64,
    /// When someone last passed.
    #[serde(default)]
    pub passed: u64,
}

/// Counts since the world was started or loaded. Runtime only, for tests and probes.
#[derive(Clone, Copy, Debug, Default)]
pub struct WaymarkTally {
    pub raised: u64,
    /// People who learned a place from a cairn they had not known.
    pub read: u64,
    /// People in need who turned for a cairn, or for the home it points to.
    pub guided: u64,
    pub outlooks: u64,
    pub reports: u64,
}

pub fn patch(at: Place) -> Place {
    (at.0.div_euclid(SPACING), at.1.div_euclid(SPACING))
}

/// Remember `place` at least this well. Unlike [`Organism::remember`], being told twice does not make it surer.
fn learn(memory: &mut FxHashMap<Place, f32>, place: Place, sure: f32) -> bool {
    let known = memory.entry(place).or_insert(0.0);
    let news = *known < 0.04;
    *known = known.max(sure);
    news
}

/// The best remembered place within reach of a cairn at `at`.
fn worth_telling(memory: &FxHashMap<Place, f32>, at: Place) -> Option<Place> {
    memory
        .iter()
        .filter(|&(&place, &sure)| sure >= 0.3 && Map::chebyshev(place, at) <= TELLS_OF)
        .map(|(&place, _)| place)
        .min_by_key(|&place| (Map::chebyshev(place, at), place))
}

/// Food that will outlast a meal: a patch, not a last bush.
fn is_patch(grid: &impl Ground, at: Place) -> bool {
    grid.get(at.0, at.1) == Tile::Food && food_around(grid, at, 1) >= PATCH
}

fn food_around(grid: &impl Ground, at: Place, reach: i32) -> usize {
    (-reach..=reach)
        .flat_map(|dx| (-reach..=reach).map(move |dy| (at.0 + dx, at.1 + dy)))
        .filter(|&(x, y)| grid.get(x, y) == Tile::Food)
        .count()
}

pub(crate) trait Scout: Traveller {
    /// Food they saw lately that is worth telling of at a cairn at `at`, and when they saw it.
    fn food_to_tell(&self, at: Place, tick: u64) -> Option<(Place, u64)> {
        self.travel()
            .food_seen()
            .filter(|&(x, y, seen)| tick <= seen + FOOD_NEWS && Map::chebyshev((x, y), at) <= TELLS_OF)
            .map(|(x, y, seen)| ((x, y), seen))
    }

    /// Take in what food is underfoot, and whether the food a cairn told of is there.
    fn look_for_food(&mut self, grid: &impl Ground, tick: u64) {
        let here = (self.x() as i32, self.y() as i32);
        if is_patch(grid, here) {
            self.travel_mut().set_food_seen(Some((here.0, here.1, tick)));
        }
        let Some(word) = self
            .travel()
            .cairn_food()
            .filter(|word| Map::chebyshev(word.place, here) <= AT_HAND)
        else {
            return;
        };
        self.travel_mut().set_cairn_food(None);
        if food_around(grid, word.place, 1) == 0 {
            self.food_mut().swap_remove(&word.place);
            self.travel_mut()
                .set_cairn_false(Some((word.mark.0, word.mark.1, word.told)));
            self.think("the cairn was wrong about food", tick);
        }
    }

    fn in_need(&self) -> bool {
        self.hydration() < IN_NEED || self.energy() < IN_NEED
    }

    /// The way a cairn shows, when it is nearer than `known`, the place someone in need would go to by
    /// memory. What they know within a fair walk comes first.
    fn cairn_before(&self, known: Option<Place>) -> Option<Place> {
        let way = self.travel().cairn_way()?;
        let here = (self.x() as i32, self.y() as i32);
        let left = Map::chebyshev(way, here);
        let nearer = known.is_none_or(|place| Map::chebyshev(place, here) > left.max(FAIR_WALK));
        (left > READ_WITHIN && nearer && !self.blocked(way)).then_some(way)
    }
}

impl<T: Traveller> Scout for T {}
pub(crate) trait WaymarksRules: World {
    /// The cairn nearest to `at`, no further than `reach` (at most [`SPACING`]) away.
    fn waymark_near(&self, at: Place, reach: i32) -> Option<&Waymark> {
        if self.network().waymarks.is_empty() {
            return None;
        }
        let (low, high) = (
            patch((at.0 - reach, at.1 - reach)),
            patch((at.0 + reach, at.1 + reach)),
        );
        (low.0..=high.0)
            .flat_map(|cx| (low.1..=high.1).map(move |cy| (cx, cy)))
            .filter_map(|cell| self.network().waymarks.get(&cell))
            .map(|mark| (Map::chebyshev((mark.x, mark.y), at), mark))
            .filter(|&(distance, _)| distance <= reach)
            .min_by_key(|&(distance, mark)| (distance, mark.x, mark.y))
            .map(|(_, mark)| mark)
    }

    /// Whether `idx` stands where a new cairn would help someone.
    fn wants_waymark(&self, idx: usize) -> bool {
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        Map::chebyshev(here, (o.home_x() as i32, o.home_y() as i32)) > HOME_GROUND
            && !self
                .land()
                .is_wet(self.land().get(here.0, here.1), here.0, here.1)
            && self.waymark_near(here, SPACING - 1).is_none()
    }

    /// Stacks a cairn where `idx` stands, telling what they know.
    fn raise_waymark(&mut self, idx: usize) {
        if self.network().waymarks.len() >= MOST {
            let forgotten = self
                .network()
                .waymarks
                .iter()
                .map(|(&cell, mark)| (mark.passed, cell))
                .min()
                .map(|(_, cell)| cell);
            if let Some(cell) = forgotten {
                self.network_mut().waymarks.swap_remove(&cell);
            }
        }
        let tick = self.now();
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        let food = o.food_to_tell(here, tick);
        let mark = Waymark {
            x: here.0,
            y: here.1,
            lineage: o.lineage_id(),
            home: (o.home_x() as i32, o.home_y() as i32),
            water: worth_telling(o.water_memory(), here),
            food: food.map(|(place, _)| place),
            told: food.map_or(tick, |(_, seen)| seen),
            passed: tick,
        };
        self.network_mut().waymarks.insert(patch(here), mark);
        self.network_mut().waymark_tally.raised += 1;
    }

    /// `idx` stands at the cairn in `cell`: they learn what it says, and leave what they know.
    /// The same cairn has nothing to add the same day: `false` then.
    fn read_waymark(&mut self, idx: usize, cell: Place) -> bool {
        let tick = self.now();
        let (network, people) = self.riders();
        let Some(mark) = network.waymarks.get_mut(&cell) else {
            return false;
        };
        mark.passed = tick;
        let o = &mut people[idx];
        let at = (mark.x, mark.y);
        if o.travel().cairn_false() == Some((at.0, at.1, mark.told)) {
            // They went, and it was gone: they take that word down.
            mark.food = None;
        }
        if o.travel()
            .cairn_read()
            .is_some_and(|(x, y, when)| (x, y) == at && tick < when + DAY_LENGTH)
        {
            return false;
        }
        o.travel_mut().set_cairn_read(Some((at.0, at.1, tick)));
        let mut news = false;
        if let Some(water) = mark.water {
            news |= learn(o.water_mut(), water, TOLD);
        }
        let fresh = tick.saturating_sub(mark.told) <= FOOD_NEWS;
        if let Some(food) = mark.food.filter(|_| fresh) {
            if learn(o.food_mut(), food, TOLD) {
                news = true;
                o.travel_mut().set_cairn_food(Some(FoodWord {
                    place: food,
                    mark: at,
                    told: mark.told,
                }));
            }
        }
        if o.lineage_id() == mark.lineage {
            if mark.water.is_none() {
                mark.water = worth_telling(o.water_memory(), at);
            }
            if let Some((food, seen)) = o.food_to_tell(at, tick) {
                if mark.food.is_none() || seen > mark.told {
                    (mark.food, mark.told) = (Some(food), seen);
                }
            }
        }
        if news {
            o.set_fear_level((o.fear_level() - 0.1).max(0.0));
            o.think("reading a cairn", tick);
            network.waymark_tally.read += 1;
        }
        true
    }

    /// Someone hungry or thirsty who knows of nothing within a fair walk makes for the cairn they
    /// see, or, having just read it, for the home it points to, unless its people are their enemies.
    fn follow_waymark(&mut self, idx: usize, cell: Place, just_read: bool) {
        let tick = self.now();
        let mark = &self.network().waymarks[&cell];
        let o = &self.people()[idx];
        if o.journey().is_some() || o.intent().is_some() {
            return;
        }
        let here = (o.x() as i32, o.y() as i32);
        let memory = if o.hydration() < IN_NEED && o.inv_water() == 0 && o.hydration() <= o.energy() {
            o.water_memory()
        } else if o.energy() < IN_NEED && o.inv_food() == 0 {
            o.food_memory()
        } else {
            return;
        };
        let nearest = memory
            .iter()
            .filter(|&(place, &sure)| {
                sure >= 0.15
                    && !o.blocked(*place)
                    && o.danger_memory().get(place).copied().unwrap_or(0.0) < 0.45
            })
            .map(|(&place, _)| Map::chebyshev(place, here))
            .min()
            .unwrap_or(i32::MAX);
        if nearest <= FAIR_WALK {
            return;
        }
        let rested = o
            .travel()
            .cairn_read()
            .is_none_or(|(_, _, when)| tick >= when + DAY_LENGTH / 4);
        let (target, thought) = if just_read {
            if o.attitude_toward(&mark.lineage) <= -0.2 || Map::chebyshev(mark.home, here) >= nearest {
                return;
            }
            (mark.home, "following the way a cairn points")
        } else if rested {
            ((mark.x, mark.y), "making for a cairn")
        } else {
            return;
        };
        if o.travel().cairn_way() == Some(target) || o.blocked(target) {
            return;
        }
        let o = &mut self.people_mut()[idx];
        o.wander(Some(target));
        o.travel_mut().set_cairn_way(Some(target));
        o.think(thought, tick);
        self.network_mut().waymark_tally.guided += 1;
    }

    /// `idx` has come to the cairn they made for: they read it, and see where it sends them. `false` when
    /// it has nothing for them.
    fn heed_waymark(&mut self, idx: usize) -> bool {
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        if o.travel()
            .cairn_way()
            .is_none_or(|way| Map::chebyshev(way, here) > READ_WITHIN)
        {
            return false;
        }
        self.people_mut()[idx].travel_mut().set_cairn_way(None);
        let Some(mark) = self.waymark_near(here, READ_WITHIN) else {
            return false;
        };
        let cell = patch((mark.x, mark.y));
        let read = self.read_waymark(idx, cell);
        if read {
            self.follow_waymark(idx, cell, true);
        }
        read
    }

    /// Where everyone stood before a long step, when there are cairns they might pass on the way.
    fn before_walking(&self) -> Vec<Place> {
        if self.stride() <= 1 || self.network().waymarks.is_empty() {
            return Vec::new();
        }
        self.people()
            .iter()
            .map(|o| (o.x() as i32, o.y() as i32))
            .collect()
    }

    /// People away from home read the cairns they pass, and those back from scouting tell their news.
    /// `before` holds where each person stood when a long step began (empty for a single tick).
    fn tick_waymarks(&mut self, before: &[Place]) {
        let tick = self.now();
        if crate::sim::beat::falls(tick, DAY_LENGTH) {
            self.network_mut()
                .waymarks
                .retain(|_, mark| tick.saturating_sub(mark.passed) <= STANDS);
        }
        for idx in 0..self.people().len() {
            if !crate::sim::beat::lands(tick, LOOK_EVERY, idx as u64) {
                continue;
            }
            let (grid, people) = self.travellers();
            let o = &mut people[idx];
            if !o.alive() {
                continue;
            }
            o.look_for_food(grid, tick);
            let here = (o.x() as i32, o.y() as i32);
            let home = (o.home_x() as i32, o.home_y() as i32);
            if o.travel()
                .cairn_way()
                .is_some_and(|way| Map::chebyshev(way, here) <= READ_WITHIN || !o.in_need())
            {
                o.travel_mut().set_cairn_way(None);
            }
            if o.travel().scouted() && Map::chebyshev(here, home) <= NEWS_REACH {
                self.tell_scouting_news(idx);
            }
            if self.network().waymarks.is_empty() {
                continue;
            }
            // On a long step they pass every cairn along the way they walked.
            if let Some(&from) = before.get(idx) {
                let way = (here.0 - from.0, here.1 - from.1);
                let looks = way.0.abs().max(way.1.abs()) / READ_WITHIN;
                for look in 0..looks {
                    let at = (from.0 + way.0 * look / looks, from.1 + way.1 * look / looks);
                    if Map::chebyshev(at, home) <= HOME_GROUND {
                        continue;
                    }
                    if let Some(mark) = self.waymark_near(at, READ_WITHIN) {
                        let cell = patch((mark.x, mark.y));
                        self.read_waymark(idx, cell);
                    }
                }
            }
            if Map::chebyshev(here, home) <= HOME_GROUND {
                continue;
            }
            let Some(mark) = self.waymark_near(here, SEEN_WITHIN) else {
                continue;
            };
            let (at, cell) = ((mark.x, mark.y), patch((mark.x, mark.y)));
            let just_read = Map::chebyshev(here, at) <= READ_WITHIN && self.read_waymark(idx, cell);
            self.follow_waymark(idx, cell, just_read);
        }
    }

    /// How far someone sees from (`x`, `y`): further the higher the ground.
    fn view_from(&self, x: i32, y: i32) -> i32 {
        let height = self
            .land()
            .elevation()
            .get(Map::idx(x, y))
            .copied()
            .unwrap_or(0.0);
        let climb = ((height - HIGH_GROUND) / (1.0 - HIGH_GROUND)).clamp(0.0, 1.0);
        if height > HIGH_GROUND {
            // Any height already sees well over the flat.
            let least = FLAT_VIEW + (PEAK_VIEW - FLAT_VIEW) / 2;
            least + ((PEAK_VIEW - least) as f32 * climb) as i32
        } else {
            FLAT_VIEW
        }
    }

    /// `idx` looks over the land from where they stand and remembers the nearest food, water and
    /// danger in view. Looking again from the same place the same day shows nothing new, unless they have
    /// climbed to a wider view.
    fn look_over(&mut self, idx: usize) -> bool {
        let tick = self.now();
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        let view = self.view_from(here.0, here.1);
        if o.travel().outlook().is_some_and(|(x, y, at)| {
            Map::chebyshev((x, y), here) <= FLAT_VIEW
                && tick < at + DAY_LENGTH
                && view <= self.view_from(x, y)
        }) {
            return false;
        }
        let (mut food, mut water, mut danger) = (Vec::new(), Vec::new(), Vec::new());
        // Every other tile is enough to find a patch or a pool.
        for dy in (-view..=view).step_by(2) {
            for dx in (-view..=view).step_by(2) {
                let place = (here.0 + dx, here.1 + dy);
                if !Map::in_bounds(place.0, place.1) {
                    continue;
                }
                let found = match self.land().get(place.0, place.1) {
                    Tile::Food => &mut food,
                    Tile::Water => &mut water,
                    Tile::Fire | Tile::Lava => &mut danger,
                    _ => continue,
                };
                found.push((dx.abs().max(dy.abs()), place));
            }
        }
        danger.extend(
            self.threats()
                .map(|place| (Map::chebyshev(place, here), place))
                .filter(|&(distance, _)| distance <= view),
        );
        food.sort_unstable();
        let patch = food
            .iter()
            .map(|&(_, at)| at)
            .find(|&at| is_patch(self.land(), at));
        let o = &mut self.people_mut()[idx];
        if let Some((x, y)) = patch {
            o.travel_mut().set_food_seen(Some((x, y, tick)));
        }
        let (fm, wm, dm) = o.memories();
        for (memory, seen, most) in [(fm, &mut food, 6), (wm, &mut water, 3), (dm, &mut danger, 3)] {
            seen.sort_unstable();
            for &(_, place) in seen.iter().take(most) {
                learn(memory, place, 0.6);
            }
        }
        o.travel_mut().set_outlook(Some((here.0, here.1, tick)));
        self.network_mut().waymark_tally.outlooks += 1;
        true
    }

    /// A scout has come to the end of the way out: they look around, with news to bring home.
    fn reach_scouted_land(&mut self, idx: usize) {
        self.look_over(idx);
        self.people_mut()[idx].travel_mut().set_scouted(true);
    }

    /// A scout tells the kin around them of water, and of food seen a short while before. With nobody there to hear it, the news keeps.
    fn tell_scouting_news(&mut self, idx: usize) {
        let tick = self.now();
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        let food = o
            .travel()
            .food_seen()
            .filter(|&(_, _, seen)| tick <= seen + FOOD_NEWS)
            .map(|(x, y, _)| (x, y));
        let mut water: Vec<(Place, f32)> = o.water_memory().iter().map(|(&p, &sure)| (p, sure)).collect();
        water.sort_unstable_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        water.truncate(2);
        if food.is_none() && water.is_empty() {
            self.people_mut()[idx].travel_mut().set_scouted(false);
            return;
        }
        let lineage = o.lineage_id();
        let mut told = false;
        for (i, kin) in self.people_mut().iter_mut().enumerate() {
            if i == idx
                || !kin.alive()
                || kin.lineage_id() != lineage
                || Map::chebyshev((kin.x() as i32, kin.y() as i32), here) > NEWS_REACH
            {
                continue;
            }
            if let Some(place) = food {
                learn(kin.food_mut(), place, TOLD);
            }
            for &(place, sure) in &water {
                learn(kin.water_mut(), place, sure * 0.8);
            }
            told = true;
        }
        if told {
            self.people_mut()[idx].travel_mut().set_scouted(false);
            self.people_mut()[idx].think("telling what I saw out there", tick);
            self.network_mut().waymark_tally.reports += 1;
        }
    }
}

/// Whether a journey was made to see what lies out there.
pub(crate) fn is_scouting(description: &str) -> bool {
    description.starts_with("scouting ") || description.starts_with("exploring ")
}

/// The place a person steers back by: the last cairn or landmark they marked, if it lies on their way home.
pub(crate) fn way_back(o: &impl Traveller) -> Option<Place> {
    let here = (o.x() as i32, o.y() as i32);
    let home = (o.home_x() as i32, o.home_y() as i32);
    let left = Map::chebyshev(here, home);
    if left <= HOME_GROUND {
        return None;
    }
    Some(
        o.travel()
            .last_mark()
            .filter(|&mark| Map::chebyshev(mark, here) > READ_WITHIN && Map::chebyshev(mark, home) < left)
            .unwrap_or(home),
    )
}

#[cfg(test)]
mod tests;
