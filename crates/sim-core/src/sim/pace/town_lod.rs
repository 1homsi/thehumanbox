use crate::hashing::{FxHashMap, FxHashMap as HashMap, FxHashSet as HashSet};
use crate::organism::gear::Gear;
use crate::organism::organism::{Organism, DIRECTIONS};
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::family_outings::chebyshev;
use crate::sim::people::routine::Activity;
use crate::sim::simulation::{carried, *};
use crate::sim::spatial::SpatialIndex;
use crate::world::tiles::Tile;
use rand::RngExt;

pub(crate) const TOWN_STEP: u64 = 8;

/// Longest closed step a region takes once it has been calm for a few days.
pub(crate) const COARSE_MAX: u64 = 64;

const CALM_EVERY: u64 = 60;

/// A town that has only just gone quiet keeps the 8-tick step. Longer quiet
/// stretches double it, up to a day-scale step, so a fresh calm patch still
/// resolves births on the old cadence.
pub(crate) fn step_for(calm_for: u64) -> u64 {
    if calm_for >= 1_800 {
        COARSE_MAX
    } else if calm_for >= 600 {
        32
    } else if calm_for >= 120 {
        16
    } else {
        TOWN_STEP
    }
}

const EVENT_REACH: i32 = 40;

const HOME_REACH: i32 = 30;

const FIRE_CELL: i32 = 16;

const WELL: f32 = 0.5;

const WORK_WELL: f32 = 0.6;

/// A coarse step only drains. The rates sit above a hard winter, and from 32
/// ticks up the person also needs a carried meal, so the granary trip is not
/// one of the ticks that got skipped.
const ENERGY_DRAIN_PER_TICK: f32 = 0.007;
const WATER_DRAIN_PER_TICK: f32 = 0.0035;
const CARRIED_MEAL: f32 = 0.30;
const CARRIED_DRINK: f32 = 0.18;
const STORE_FLOOR: f32 = 0.35;

fn stores_cover(o: &Organism, step: u64) -> bool {
    if step <= TOWN_STEP {
        return true;
    }
    let meals = u64::from(o.belongings.food())
        + u64::from(
            o.belongings
                .tools()
                .get("winter_provisions")
                .copied()
                .unwrap_or(0),
        );
    let drinks = u64::from(o.belongings.water());
    // 16 ticks can run on whatever still covers the drain. 32 wants a meal,
    // 64 wants two, and the longest step wants a drink as well.
    let need = step / 32;
    let drink_need = step / 64;
    if meals < need || drinks < drink_need {
        return false;
    }
    let span = step as f32;
    let energy = o.energy + meals as f32 * CARRIED_MEAL - ENERGY_DRAIN_PER_TICK * span;
    let hydration = o.hydration + drinks as f32 * CARRIED_DRINK - WATER_DRAIN_PER_TICK * span;
    energy > STORE_FLOOR && hydration > STORE_FLOOR
}

const NEEDY: f32 = 0.5;
const SEEK: i32 = 12;
const HUNGER_PER_TICK: f32 = 0.006;
const HUNGRY_AT_MOST: f32 = 0.8;
const GATHER_TICKS: u64 = 6;
const GATHER_MOST: u64 = 4;
const GATHER_REACH: i32 = 3;
const FORAGE_PATCHES: u32 = 3;
const WATER_LEGS: u32 = 4;
const FORDABLE: f32 = 0.18;
const SEEK_AT_MOST: i32 = 40;
const ROUTED_STEPS: u32 = 24;
const REACH_MOST: usize = 2500;
/// A meal lasts about this long in the cold.
const TICKS_PER_MEAL: u64 = 90;
const KIN_REACH: i32 = 24;
const CATCH_TICKS: u64 = 4;
/// How long a fish takes with a hook or a net.
const GEARED_CATCH_TICKS: u64 = 3;
const CATCH_MOST: u64 = 10;
const KIN_SPARE: u8 = 8;
const KIN_KEEPS: u8 = 4;
const KIN_MEALS: u8 = 6;

const UNITS_EVERY: u64 = 8;

const WAR_REACH: i32 = 48;

const HAMLET: i32 = 32;

const HAMLETS: u32 = 1 << 24;

type TownSpot = (u32, (i32, i32));

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Tier {
    Own,
    Idle,
    Step,
}

pub(crate) fn due(tick: u64, dt: u64, every: u64, phase: u64) -> bool {
    (tick + every - phase % every) % every < dt
}

/// How many of the `dt` ticks ending at `tick` land on `phase`. The window is
/// inclusive, so a 64-tick step does not drop the tick it lands on.
pub(crate) fn openings(tick: u64, dt: u64, every: u64, phase: u64) -> u64 {
    if dt == 0 || every == 0 {
        return 0;
    }
    let phase = phase % every;
    let start = tick.saturating_sub(dt - 1);
    let rem = start % every;
    let first = if rem <= phase {
        start + (phase - rem)
    } else {
        start + every - rem + phase
    };
    if first > tick {
        0
    } else {
        (tick - first) / every + 1
    }
}

pub(crate) fn chance(p: f32, dt: u64) -> f32 {
    if dt <= 1 {
        return p;
    }
    let mut miss = 1.0f32;
    for _ in 0..dt {
        miss *= 1.0 - p;
    }
    1.0 - miss
}

#[derive(Default)]
pub(crate) struct CalmMap {
    pub(crate) towns: HashSet<u32>,
    hot: Vec<(i32, i32)>,
    busy: HashSet<String>,
    foes: HashMap<String, Vec<(i32, i32)>>,
    /// Lineages in hunger, thirst or sickness. A hamlet of theirs is not calm.
    starving: HashSet<String>,
    /// Lineages whose granary spoiled empty. A granary that was simply used
    /// down to nothing is not a famine.
    famine: HashSet<crate::intern::Sym>,
    /// Tick when each calm town or hamlet last became quiet. The step length
    /// is derived from this, so it survives a refresh that finds the same region still calm.
    since: HashMap<u32, u64>,
    /// Fingerprint of the wake reasons. A change rebuilds the map on that tick
    /// instead of waiting out `CALM_EVERY`.
    stamp: u64,
}

/// One blocked resident clears the hamlet clock, whichever note is applied
/// last. A hamlet that is quiet all the way through keeps the start it had.
fn apply_since(since: &mut HashMap<u32, u64>, notes: impl Iterator<Item = (u32, bool)>, tick: u64) {
    let notes: Vec<(u32, bool)> = notes.collect();
    let mut blocked: Vec<u32> = notes
        .iter()
        .filter(|(_, quiet)| !quiet)
        .map(|(id, _)| *id)
        .collect();
    blocked.sort_unstable();
    blocked.dedup();
    for (id, quiet) in &notes {
        if *quiet && blocked.binary_search(id).is_err() {
            since.entry(*id).or_insert(tick);
        }
    }
    for id in &blocked {
        since.swap_remove(id);
    }
}

fn at_front(foes: &HashMap<String, Vec<(i32, i32)>>, lineage: &str, p: (i32, i32)) -> bool {
    foes.get(lineage)
        .is_some_and(|list| list.iter().any(|&f| chebyshev(f, p) <= WAR_REACH))
}

impl CalmMap {
    fn quiet_at(&self, p: (i32, i32)) -> bool {
        self.hot.iter().all(|&h| chebyshev(h, p) > EVENT_REACH)
    }
}

impl Simulation {
    /// How many ticks a calm town or hamlet skips between aggregate steps.
    pub(crate) fn coarse_step(&self, id: u32) -> u64 {
        let Some(calm) = self.pace.calm_towns.as_ref() else {
            return TOWN_STEP;
        };
        let Some(&since) = calm.since.get(&id) else {
            return TOWN_STEP;
        };
        step_for(self.tick_count.saturating_sub(since))
    }

    /// Wake reasons that must drop a calm region on the tick they appear.
    /// Counts and places only: no walk over the people.
    fn hot_stamp(&self) -> u64 {
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: u64| {
            h = (h ^ v).wrapping_mul(0x0000_0100_0000_01b3);
        };
        for battle in self.war.battles().iter().filter(|b| b.ended_tick.is_none()) {
            mix(battle.location.0 as u64);
            mix(battle.location.1 as u64);
        }
        for &(x, y, _) in &self.pace.focus_points {
            mix(x as u64);
            mix(y as u64);
        }
        for &(x, y, _) in self.nature.flooding() {
            mix(x as u64);
            mix(y as u64);
        }
        for outbreak in self.health.ongoing(self.tick_count) {
            mix(outbreak.epicenter[0] as u64);
            mix(outbreak.epicenter[1] as u64);
            mix(outbreak.affected_count as u64);
        }
        let mut fires: Vec<(i32, i32)> = self
            .physics
            .fire_tiles()
            .filter(|&(x, y)| self.grid.get(x, y) == Tile::Fire)
            .map(|(x, y)| (x.div_euclid(FIRE_CELL), y.div_euclid(FIRE_CELL)))
            .collect();
        fires.sort_unstable();
        fires.dedup();
        for (cx, cy) in fires {
            mix(cx as u64);
            mix(cy as u64);
        }
        mix(self.culture.festivals().len() as u64);
        mix(self.war.diplomacy().wars.iter().filter(|w| w.active()).count() as u64);
        for (lineage, peril) in self.divine.perils() {
            mix(lineage
                .bytes()
                .fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(u64::from(b))));
            mix(peril.cause as u64);
        }
        for building in self.settlements.buildings() {
            if building.kind == crate::sim::settlements::buildings::BuildingKind::Granary
                && building.stock == 0
            {
                mix(u64::from(building.id));
                mix(building.spoiled_tick.unwrap_or(0));
            }
        }
        if let Some(id) = self.pace.followed.as_deref() {
            mix(id
                .bytes()
                .fold(0u64, |acc, b| acc.wrapping_mul(131).wrapping_add(u64::from(b))));
            // The wakes they stand in, not the tile. Walking inside that set
            // does not rebuild the map; crossing into a town or a hamlet does.
            if let Some(o) = self.organisms.iter().find(|o| o.alive && o.id == id) {
                let at = (o.x as i32, o.y as i32);
                let near = self
                    .settlements
                    .towns()
                    .iter()
                    .filter(|t| chebyshev((t.center[0], t.center[1]), at) <= EVENT_REACH)
                    .map(|t| t.id)
                    .min();
                mix(u64::from(near.unwrap_or(u32::MAX)));
                let (cx, cy) = (at.0.div_euclid(HAMLET), at.1.div_euclid(HAMLET));
                let mut cells = Vec::new();
                for dy in -2..=2 {
                    for dx in -2..=2 {
                        let (hx, hy) = (cx + dx, cy + dy);
                        if hx < 0 || hy < 0 {
                            continue;
                        }
                        let center = (hx * HAMLET + HAMLET / 2, hy * HAMLET + HAMLET / 2);
                        if chebyshev(center, at) <= EVENT_REACH {
                            cells.push((hx as u32, hy as u32));
                        }
                    }
                }
                cells.sort_unstable();
                for (hx, hy) in cells {
                    mix(u64::from(hx));
                    mix(u64::from(hy));
                }
            }
        }
        h
    }

    pub(crate) fn refresh_calm_towns(&mut self) {
        let stamp = self.hot_stamp();
        if self.pace.calm_towns.as_ref().is_some_and(|c| c.stamp == stamp)
            && !crate::sim::beat::falls(self.tick_count, CALM_EVERY)
        {
            return;
        }
        if !self.pace.lod {
            self.pace.calm_towns = Some(CalmMap::default());
            self.pace.lod_units.clear();
            return;
        }
        // A new wake reason drops cached homes on this tick. A periodic refresh
        // with the same reasons keeps them until the regular reassignment.
        let wake_changed = self.pace.calm_towns.as_ref().is_none_or(|c| c.stamp != stamp);
        let old_since = self.pace.calm_towns.take().map(|c| c.since).unwrap_or_default();
        if wake_changed {
            self.pace.lod_units.clear();
        }
        let fronts: Vec<(&str, &str)> = self
            .war
            .diplomacy()
            .wars
            .iter()
            .filter(|w| w.active())
            .flat_map(|w| w.foes().flat_map(|(a, d)| [(a, d), (d, a)]))
            .collect();
        let mut foes: HashMap<String, Vec<(i32, i32)>> = HashMap::default();
        for (side, foe) in &fronts {
            let list = foes.entry(side.to_string()).or_default();
            list.extend(
                self.settlements
                    .towns()
                    .iter()
                    .filter(|e| e.lineage == *foe)
                    .map(|e| (e.center[0], e.center[1])),
            );
        }
        let busy: std::collections::BTreeSet<String> = self
            .culture
            .festivals()
            .iter()
            .map(|f| f.lineage_id.clone())
            .collect();
        let mut hot: Vec<(i32, i32)> = self
            .war
            .battles()
            .iter()
            .filter(|b| b.ended_tick.is_none())
            .map(|b| b.location)
            .collect();
        hot.extend(self.pace.focus_points.iter().map(|&(x, y, _)| (x, y)));
        hot.extend(self.nature.flooding().iter().map(|&(x, y, _)| (x, y)));
        hot.extend(
            self.health
                .ongoing(self.tick_count)
                .map(|o| (o.epicenter[0], o.epicenter[1])),
        );
        let mut fires: Vec<(i32, i32)> = self
            .physics
            .fire_tiles()
            .filter(|&(x, y)| self.grid.get(x, y) == Tile::Fire)
            .map(|(x, y)| (x.div_euclid(FIRE_CELL), y.div_euclid(FIRE_CELL)))
            .collect();
        fires.sort_unstable();
        fires.dedup();
        hot.extend(
            fires
                .into_iter()
                .map(|(cx, cy)| (cx * FIRE_CELL + FIRE_CELL / 2, cy * FIRE_CELL + FIRE_CELL / 2)),
        );
        if let Some(id) = self.pace.followed.as_deref() {
            if let Some(o) = self.organisms.iter().find(|o| o.alive && o.id == id) {
                hot.push((o.x as i32, o.y as i32));
            }
        }
        let starving: HashSet<String> = self
            .divine
            .perils()
            .iter()
            .filter(|(_, peril)| {
                matches!(
                    peril.cause,
                    crate::sim::divine::peril::PerilCause::Hunger
                        | crate::sim::divine::peril::PerilCause::Thirst
                        | crate::sim::divine::peril::PerilCause::Sickness
                )
            })
            .map(|(lineage, _)| lineage.clone())
            .collect();
        let famine: HashSet<crate::intern::Sym> = self
            .settlements
            .buildings()
            .iter()
            .filter(|b| {
                b.kind == crate::sim::settlements::buildings::BuildingKind::Granary
                    && b.is_operational()
                    && b.stock == 0
                    && b.spoiled_tick.is_some()
            })
            .filter_map(|b| b.owner_lineage)
            .collect();
        let towns: HashSet<u32> = self
            .settlements
            .towns()
            .iter()
            .filter(|t| {
                !busy.contains(t.lineage.as_str())
                    && !starving.contains(t.lineage.as_str())
                    && !famine.contains(&t.lineage)
                    && !at_front(&foes, &t.lineage, (t.center[0], t.center[1]))
            })
            .filter(|t| {
                hot.iter()
                    .all(|&h| chebyshev(h, (t.center[0], t.center[1])) > EVENT_REACH)
            })
            .map(|t| t.id)
            .collect();
        let tick = self.tick_count;
        let mut since: HashMap<u32, u64> = HashMap::default();
        for (&id, &started) in &old_since {
            if id >= HAMLETS {
                since.insert(id, started);
            }
        }
        for &id in &towns {
            let started = old_since.get(&id).copied().unwrap_or(tick);
            since.insert(id, started);
        }
        let map = CalmMap {
            towns,
            hot,
            foes,
            busy: busy.into_iter().collect(),
            starving,
            famine,
            since,
            stamp,
        };
        self.pace.calm_towns = Some(map);
    }

    pub(crate) fn calm_town_of_each(&mut self) -> Vec<Option<u32>> {
        let n = self.organisms.len();
        if !self.pace.lod {
            return vec![None; n];
        }
        if self.pace.lod_units.len() != n
            || crate::sim::beat::falls(self.tick_count, UNITS_EVERY)
            || self.tick_count % 1200 == 1
        {
            self.pace.lod_units = self.home_units();
        }
        let riders: HashSet<&str> = self
            .transport
            .vehicles()
            .iter()
            .flat_map(|v| v.occupants.iter().map(String::as_str))
            .collect();
        let phase = self.tick_count % DAY_LENGTH;
        let placed: Vec<(Option<u32>, u64)> = self
            .organisms
            .iter()
            .zip(&self.pace.lod_units)
            .map(|(o, &unit)| {
                // Travellers stay on the per-tick path. Folding a journey into
                // the coarse step pulled people off the meetings where births
                // happen.
                let settled = o.alive
                    && o.journey.is_none()
                    && o.travel.mounted_vehicle().is_none()
                    && o.water_ticks == 0
                    && o.last_action.is_some()
                    && o.energy >= WELL
                    && o.hydration >= WELL
                    && !riders.contains(o.id.as_str())
                    && o.routine.is_some_and(|r| {
                        r.activity_at(phase) != Activity::Work
                            || (o.energy >= WORK_WELL && !o.work.is_some_and(|plan| plan.skill.feeds()))
                    });
                let Some(id) = unit.filter(|_| settled) else {
                    return (None, 0);
                };
                let looking_for_work = o.work.is_none()
                    && o.routine.is_some_and(|r| {
                        r.group == crate::sim::people::routine::Group::Worker
                            && r.workshop.is_none()
                            && r.activity_at(phase) == Activity::Work
                    });
                let step = if looking_for_work {
                    TOWN_STEP
                } else {
                    self.coarse_step(id)
                };
                // An empty pocket on a long step drains through the meal they
                // would have fetched. The 8-tick step is short enough that the
                // floor still holds; longer ones need the food in hand.
                if stores_cover(o, step) {
                    (Some(id), step)
                } else {
                    (None, 0)
                }
            })
            .collect();
        self.pace.lod_steps = placed.iter().map(|&(_, step)| step).collect();
        placed.into_iter().map(|(unit, _)| unit).collect()
    }

    pub(crate) fn own_step(&self, idx: usize) -> u64 {
        self.pace
            .lod_steps
            .get(idx)
            .copied()
            .filter(|&step| step > 0)
            .unwrap_or_else(|| {
                self.pace
                    .lod_units
                    .get(idx)
                    .copied()
                    .flatten()
                    .map_or(TOWN_STEP, |id| self.coarse_step(id))
            })
    }

    fn home_units(&mut self) -> Vec<Option<u32>> {
        let n = self.organisms.len();
        let assigned = {
            let Some(calm) = self.pace.calm_towns.as_ref() else {
                return vec![None; n];
            };
            let mut towns: HashMap<&str, Vec<TownSpot>> = HashMap::default();
            for t in self.settlements.towns() {
                towns
                    .entry(t.lineage.as_str())
                    .or_default()
                    .push((t.id, (t.center[0], t.center[1])));
            }
            let organisms = &self.organisms;
            crate::sim::par::map_with(
                n,
                n,
                || (),
                |_, i| {
                    let o = &organisms[i];
                    if !o.alive {
                        return (None, None);
                    }
                    let home = (o.home_x as i32, o.home_y as i32);
                    let town = towns.get(o.lineage_id.as_str()).and_then(|list| {
                        list.iter()
                            .filter(|&&(_, c)| chebyshev(c, home) <= HOME_REACH)
                            .min_by_key(|&&(id, c)| (chebyshev(c, home), id))
                    });
                    match town {
                        Some(&(id, _)) => (calm.towns.contains(&id).then_some(id), None),
                        None => {
                            let (cx, cy) = (home.0.div_euclid(HAMLET), home.1.div_euclid(HAMLET));
                            let id = HAMLETS + (cy.max(0) as u32) * 1024 + cx.max(0) as u32;
                            let blocked = calm.busy.contains(o.lineage_id.as_str())
                                || calm.starving.contains(o.lineage_id.as_str())
                                || calm.famine.contains(&o.lineage_id)
                                || at_front(
                                    &calm.foes,
                                    &o.lineage_id,
                                    (cx * HAMLET + HAMLET / 2, cy * HAMLET + HAMLET / 2),
                                );
                            if blocked {
                                // Drop the quiet clock so the hamlet restarts at
                                // the short step once the interruption ends.
                                return (None, Some((id, false)));
                            }
                            let quiet = calm.quiet_at((cx * HAMLET + HAMLET / 2, cy * HAMLET + HAMLET / 2));
                            (quiet.then_some(id), Some((id, quiet)))
                        }
                    }
                },
            )
        };
        let tick = self.tick_count;
        if let Some(calm) = self.pace.calm_towns.as_mut() {
            apply_since(
                &mut calm.since,
                assigned.iter().filter_map(|(_, note)| *note),
                tick,
            );
        }
        assigned.into_iter().map(|(unit, _)| unit).collect()
    }

    pub(crate) fn town_tiers(&self, towns: &[Option<u32>], awake: &[bool]) -> Vec<Tier> {
        let tick = self.tick_count;
        towns
            .iter()
            .zip(awake)
            .enumerate()
            .map(|(i, (town, &awake))| match town {
                Some(id) if !awake => {
                    if crate::sim::beat::falls(tick + u64::from(*id), self.own_step(i)) {
                        Tier::Step
                    } else {
                        Tier::Idle
                    }
                }
                _ => Tier::Own,
            })
            .collect()
    }

    pub(crate) fn on_minute(&self, every: u64, phase: u64) -> bool {
        due(self.tick_count, self.pace.turn_dt.max(1), every, phase)
    }

    pub(crate) fn turn_every(&self) -> u64 {
        crate::sim::beat::turn_ticks(self.pace.stride)
    }

    pub(crate) fn turn_gap(&self, idx: usize) -> u64 {
        let last = self.organisms[idx].lod_turn;
        if last == 0 || last >= self.tick_count {
            1
        } else {
            self.tick_count - last
        }
    }

    /// A long step skips the turn where someone with nothing to do would pick
    /// up a game. Hand the game out here and let the glide walk them. A
    /// finished game is dropped without asking for a full turn on the next tick.
    pub(crate) fn hand_out_pastimes(&mut self, tiers: &[Tier]) {
        use crate::organism::mind::Purpose;
        let night = self.is_night() || self.nature.weather().kind >= 2;
        let tick = self.tick_count;
        for (i, &tier) in tiers.iter().enumerate() {
            if tier != Tier::Idle {
                continue;
            }
            if self.pace.lod_units.get(i).copied().flatten().is_none() || self.own_step(i) <= TOWN_STEP {
                continue;
            }
            let o = &self.organisms[i];
            if !o.alive {
                continue;
            }
            let mut hold = false;
            if let Some(intent) = o.intent {
                if intent.purpose != Purpose::Play {
                    hold = true;
                } else {
                    let here = (o.x as i32, o.y as i32);
                    let done = night || tick >= intent.until || intent.arrived(here, &self.grid);
                    if !done {
                        hold = true;
                    } else {
                        self.organisms[i].intent = None;
                        hold = night;
                    }
                }
            } else if night {
                hold = true;
            }
            if !hold {
                let o = &self.organisms[i];
                let here = (o.x as i32, o.y as i32);
                let on_errand = o.journey.is_none()
                    && o.is_rooted()
                    && o.wander_target.is_some_and(|t| {
                        let gap = chebyshev(here, t);
                        gap > 3
                            && gap <= crate::organism::mind::ERRAND_REACH
                            && !o.route.borrow().recently_blocked(t)
                    });
                if !on_errand {
                    if let Some(game) = self.pastime(i) {
                        let thought = game.thought;
                        let o = &mut self.organisms[i];
                        o.intent = Some(game);
                        if o.thought != thought {
                            o.thought = thought.to_string();
                        }
                    }
                }
            }
            self.note_occupation(i);
        }
    }

    /// The step turn is what used to mark a game, or the job of someone who has
    /// reached their spot. Record that on the idle ticks so a long step does
    /// not leave them standing with nothing to do.
    fn note_occupation(&mut self, i: usize) {
        use crate::organism::mind::Purpose;
        let o = &self.organisms[i];
        let here = (o.x as i32, o.y as i32);
        let phase = self.tick_count % DAY_LENGTH;
        if let Some(plan) = o.work {
            if o.routine.is_some_and(|r| r.activity_at(phase) == Activity::Work) && plan.at_spot(here) {
                let (action, doing) = plan.action();
                let Ok(action) = u16::try_from(action) else {
                    return;
                };
                let o = &mut self.organisms[i];
                o.last_action = Some(action);
                if o.thought != doing {
                    o.thought = doing.to_string();
                }
                return;
            }
        }
        if o.intent.is_some_and(|intent| intent.purpose == Purpose::Play) {
            self.organisms[i].last_action = Some(113);
            return;
        }
        let resting = match o.intent {
            Some(intent) => {
                intent.stays
                    && intent.arrive == Some(17)
                    && self.tick_count < intent.until
                    && intent.arrived(here, &self.grid)
            }
            None => {
                o.journey.is_none()
                    && o.routine.is_some_and(|r| {
                        r.activity_at(phase) == Activity::Sleep
                            && r.place_of(Activity::Sleep)
                                .is_some_and(|home| chebyshev(here, home) <= 2)
                    })
            }
        };
        if resting && o.last_action != Some(17) {
            let o = &mut self.organisms[i];
            o.last_action = Some(17);
            if o.thought != "resting" {
                o.thought = "resting".to_string();
            }
        }
    }

    pub(crate) fn glide(&mut self, tiers: &[Tier]) {
        let phase = self.tick_count % DAY_LENGTH;
        for (i, &tier) in tiers.iter().enumerate() {
            if tier != Tier::Idle {
                continue;
            }
            let o = &self.organisms[i];
            let Some(r) = o.routine else {
                continue;
            };
            let activity = r.activity_at(phase);
            let here = (o.x as i32, o.y as i32);
            if o.hydration < crate::sim::people::routine::FETCH_WATER {
                continue;
            }
            let purpose = o.intent.filter(|intent| self.tick_count < intent.until);
            if purpose.is_none() && o.intent.is_some() {
                let o = &mut self.organisms[i];
                o.intent = None;
                o.rethink = true;
                continue;
            }
            let bound = o.wander_target.filter(|_| purpose.is_none());
            if bound.is_some() && o.journey.is_none() && !o.is_rooted() {
                continue;
            }
            let bound = bound.filter(|&t| {
                o.journey.is_some() || chebyshev(here, t) <= crate::organism::mind::ERRAND_REACH
            });
            if let Some(target) = bound {
                if chebyshev(here, target) > 2 {
                    if let Some(action) = o.dry_way(crate::organism::mind::Purpose::Roam, target, &self.grid)
                    {
                        let (dx, dy) = DIRECTIONS[action];
                        let o = &mut self.organisms[i];
                        o.x = (here.0 + dx) as f32;
                        o.y = (here.1 + dy) as f32;
                    }
                } else if o.journey.is_some() {
                    self.organisms[i].rethink = true;
                }
                continue;
            }
            let target = match (purpose, activity, o.work) {
                (Some(intent), _, _) => Some(intent.target),
                (None, Activity::Work, Some(plan)) => Some(plan.spot),
                _ => self.routine_post(i, activity).map(|(place, _)| place),
            };
            let Some(target) = target else {
                continue;
            };
            let gap = chebyshev(here, target);
            if let Some(intent) = purpose {
                if intent.arrived(here, &self.grid) {
                    if !intent.stays {
                        self.organisms[i].rethink = true;
                    }
                    continue;
                }
            } else {
                // A work spot is one tile. The usual two-tile settle leaves a
                // long step standing short of it, and the turn that would have
                // closed the gap is the one being skipped.
                let reach = if activity == Activity::Work && o.work.is_some() && self.own_step(i) > TOWN_STEP
                {
                    0
                } else if o.has_no_work(activity) || activity == Activity::Sit {
                    o.post(activity).map_or(2, |(_, reach)| reach)
                } else {
                    2
                };
                if self.organisms[i].route.get_mut().settles(target, gap, reach) {
                    continue;
                }
            }
            let planned = purpose.is_some() || self.organisms[i].route.get_mut().has_plan_for(target);
            if planned {
                let o = &self.organisms[i];
                let kind = purpose.map_or(crate::organism::mind::Purpose::Duty, |intent| intent.purpose);
                match o.dry_way(kind, target, &self.grid) {
                    Some(action) => {
                        let (dx, dy) = DIRECTIONS[action];
                        let o = &mut self.organisms[i];
                        o.x = (here.0 + dx) as f32;
                        o.y = (here.1 + dy) as f32;
                    }
                    None if purpose.is_some() => {
                        let o = &mut self.organisms[i];
                        o.intent = None;
                        o.rethink = true;
                    }
                    None => {}
                }
                continue;
            }
            let reach = |p: (i32, i32)| {
                (
                    chebyshev(p, target),
                    (p.0 - target.0).abs() + (p.1 - target.1).abs(),
                )
            };
            let best = DIRECTIONS
                .iter()
                .map(|&(dx, dy)| (here.0 + dx, here.1 + dy))
                .filter(|&(x, y)| {
                    let tile = self.grid.get(x, y);
                    tile.walkable() && !self.grid.is_wet(tile, x, y)
                })
                .min_by_key(|&p| reach(p));
            if let Some(p) = best.filter(|&p| reach(p) < reach(here)) {
                let o = &mut self.organisms[i];
                o.x += (p.0 - here.0) as f32;
                o.y += (p.1 - here.1) as f32;
            }
        }
    }

    /// Conception keeps the old 8-tick cadence while the rest of a long step is
    /// skipped. The step's own turn rolls as well; this covers the idle ticks,
    /// so a quiet stretch does not lower the birth rate.
    pub(crate) fn coarse_conceptions(
        &mut self,
        tiers: &[Tier],
        mut slots_used: usize,
        lineage_counts: &mut FxHashMap<crate::intern::Sym, usize>,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    ) {
        let tick = self.tick_count;
        // A region still on the 8-tick step rolls inside its own turn. Once the
        // step is longer, the idle ticks in between keep that same phase so the
        // quiet stretch does not drop a conception check.
        let due: Vec<usize> = (0..tiers.len())
            .filter(|&i| {
                tiers[i] == Tier::Idle
                    && crate::sim::beat::falls(tick + i as u64, TOWN_STEP)
                    && self.own_step(i) > TOWN_STEP
            })
            .filter(|&i| {
                self.organisms
                    .get(i)
                    .is_some_and(|o| o.alive && o.sex == crate::organism::organism::Sex::Female)
            })
            .collect();
        if due.is_empty() {
            return;
        }
        // In an order of their own each time, so a place in a full tribe is anyone's (see `turn_order`).
        let line = crate::sim::simulation::organism_tick::decide::turn_order(self.rng.random(), due.len());
        for idx in line.into_iter().map(|k| due[k]) {
            if slots_used >= self.population_limit {
                break;
            }
            let before = self.organisms.len();
            crate::sim::people::growth::try_reproduce(
                idx,
                &mut self.organisms,
                &self.grid,
                tick,
                &mut self.events,
                &mut self.rng,
                crate::sim::people::growth::ReproductionPopulation {
                    slots_used,
                    limit: self.population_limit,
                    lineage_counts,
                    org_idx_by_id,
                },
            );
            let added = self.organisms.len().saturating_sub(before);
            if added > 0 {
                for child in &self.organisms[before..] {
                    if crate::sim::simulation::growth::is_pending_birth(child) {
                        *lineage_counts.entry(child.lineage_id).or_insert(0) += 1;
                    }
                }
                slots_used += added;
            }
        }
    }

    /// Walk one person up to `steps` tiles along the routine they would have
    /// followed on the idle ticks a coarse step skipped.
    #[cfg(test)]
    pub(crate) fn stride(&mut self, idx: usize, steps: u64) {
        let phase = self.tick_count % DAY_LENGTH;
        let Some(target) = self.stride_target(idx, phase) else {
            return;
        };
        for _ in 0..steps {
            if !self.step_toward(idx, target, 2, false) {
                break;
            }
        }
    }

    /// A journey in progress is the walk the skipped ticks would have taken.
    /// Otherwise the person keeps to the routine place.
    #[cfg(test)]
    fn stride_target(&self, idx: usize, phase: u64) -> Option<(i32, i32)> {
        let o = &self.organisms[idx];
        if let Some(journey) = &o.journey {
            return Some(journey.target);
        }
        self.routine_target(idx, phase)
    }

    #[cfg(test)]
    fn routine_target(&self, idx: usize, phase: u64) -> Option<(i32, i32)> {
        let o = &self.organisms[idx];
        let r = o.routine?;
        let activity = r.activity_at(phase);
        match (activity, o.work) {
            (Activity::Work, Some(plan)) => Some(plan.spot),
            _ => self.routine_post(idx, activity).map(|(place, _)| place),
        }
    }

    pub(crate) fn carry_walks(&mut self, steps: u64, spatial: &SpatialIndex) {
        let phase = self.tick_count % DAY_LENGTH;
        let tick = self.tick_count;
        let hungry = (NEEDY + HUNGER_PER_TICK * steps as f32).min(HUNGRY_AT_MOST);
        let night = self.is_night();
        let seek = (SEEK + (steps / 2) as i32).min(SEEK_AT_MOST);
        let mut near = Vec::new();
        let voyagers: HashSet<String> = self
            .transport
            .vehicles()
            .iter()
            .filter(|v| {
                v.kind == crate::sim::transport::transportation::TransportKind::Boat && v.ferry.is_none()
            })
            .filter_map(|v| v.occupants.first().cloned())
            .collect();
        for idx in 0..self.organisms.len() {
            let o = &self.organisms[idx];
            if !o.alive || o.travel.mounted_vehicle().is_some() {
                continue;
            }
            let mut steps = steps;
            if voyagers.contains(o.id.as_str()) {
                steps -= self.sail(idx, steps);
                // Still aboard: the boat waits, and they wait with it unless they are out of food or water.
                let o = &self.organisms[idx];
                let needy = (o.hydration < NEEDY && o.belongings.water() == 0)
                    || (o.energy < hungry && o.belongings.food() == 0);
                if steps == 0 || (!needy && self.voyage_of(idx).is_some()) {
                    continue;
                }
            }
            let o = &self.organisms[idx];
            let at = (o.x as i32, o.y as i32);
            if o.water_ticks > 0 || self.grid.is_wet(self.grid.get(at.0, at.1), at.0, at.1) {
                let way = carried::way_to_nearest(
                    &self.grid,
                    at,
                    carried::Want::Land,
                    SEEK_AT_MOST,
                    REACH_MOST,
                    None,
                );
                if way.found {
                    let swum = way.steps.len().min(steps as usize);
                    steps -= swum as u64;
                    if let Some(&(x, y)) = swum.checked_sub(1).and_then(|last| way.steps.get(last)) {
                        let o = &mut self.organisms[idx];
                        (o.x, o.y) = (x as f32, y as f32);
                    }
                }
                let o = &mut self.organisms[idx];
                let here = (o.x as i32, o.y as i32);
                if self.grid.is_wet(self.grid.get(here.0, here.1), here.0, here.1) {
                    continue;
                }
                // Ashore with most of the call still ahead of them, they see to food and water like anyone.
                o.water_ticks = 0;
            }
            if self.organisms[idx].water.escape().is_some() {
                steps -= self.run_from_the_flood(idx, steps);
                if steps == 0 {
                    continue;
                }
            }
            let o = &self.organisms[idx];
            let here = (o.x as i32, o.y as i32);
            let thirsty = o.hydration < NEEDY && o.belongings.water() == 0 && o.hydration <= o.energy;
            let mut starving = o.energy < hungry && o.belongings.food() == 0;
            let fishes = o.knowledge.discoveries().contains("fishing");
            let want = if thirsty {
                Some((
                    carried::Want::Water,
                    o.known_water(&self.grid, &Default::default(), 0.5, |_| true),
                ))
            } else if starving {
                let want = if fishes {
                    carried::Want::Catch
                } else {
                    carried::Want::Food
                };
                Some((want, Organism::best_remembered(&o.food_memory, o.x, o.y)))
            } else {
                None
            };
            if starving && self.meal_from_kin(idx, spatial, &mut near) {
                if !thirsty {
                    continue;
                }
                starving = false;
            }
            let o = &self.organisms[idx];
            if let Some((want, remembered)) = want {
                let otherwise = o.cairn_before(remembered).or(o.wander_target).or(remembered);
                let way = if want == carried::Want::Water {
                    self.way_to_water(idx, seek, steps, otherwise)
                } else {
                    carried::way_to_nearest(&self.grid, here, want, seek, REACH_MOST, otherwise)
                };
                let taken = way.steps.len().min(steps as usize);
                let in_reach = way.found && taken == way.steps.len();
                if let Some(&(x, y)) = taken.checked_sub(1).and_then(|last| way.steps.get(last)) {
                    let o = &mut self.organisms[idx];
                    o.x = x as f32;
                    o.y = y as f32;
                }
                let mut left = steps - taken as u64;
                let o = &mut self.organisms[idx];
                if in_reach {
                    o.rethink = true;
                    o.wander_target = None;
                    if starving && fishes && self.grid.get(o.x as i32, o.y as i32) != Tile::Food {
                        left = self.carried_catch(idx, left);
                    }
                    left = self.carried_meal(idx, left, hungry, spatial);
                } else if way.found {
                    o.wander_target = way.steps.last().copied();
                } else if o
                    .wander_target
                    .is_some_and(|t| chebyshev((o.x as i32, o.y as i32), t) <= 3)
                {
                    o.wander_target = None;
                }
                if !way.found && self.heed_waymark(idx) {
                    left = self.go_by_the_cairn(idx, want, left, seek);
                }
                if thirsty {
                    left = self.find_water(idx, left, seek);
                }
                if starving {
                    left = self.forage_on(idx, left, steps, seek);
                    self.find_water(idx, left, seek);
                }
                continue;
            }
            let goal = match o.intent.filter(|intent| tick < intent.until) {
                Some(intent) if !intent.arrived(here, &self.grid) => {
                    Some((intent.target, intent.reach.max(0), true))
                }
                Some(_) => None,
                None => match (&o.journey, o.wander_target) {
                    (Some(journey), _) => Some((journey.target, 2, false)),
                    (None, Some(target))
                        if !night
                            && o.is_rooted()
                            && (4..=crate::organism::mind::ERRAND_REACH)
                                .contains(&chebyshev(here, target)) =>
                    {
                        Some((target, 3, false))
                    }
                    (None, _) => o.routine.and_then(|r| {
                        let activity = r.activity_at(phase);
                        match o.work {
                            Some(plan) if activity == Activity::Work => Some((plan.spot, 0, false)),
                            _ => self
                                .routine_post(idx, activity)
                                .map(|(place, reach)| (place, reach, false)),
                        }
                    }),
                },
            };
            let Some((target, reach, errand)) = goal else {
                continue;
            };
            let mut arrived = false;
            let mut routed = 0;
            for _ in 0..steps {
                let o = &self.organisms[idx];
                let here = (o.x as i32, o.y as i32);
                if chebyshev(here, target) <= reach {
                    arrived = true;
                    break;
                }
                let moved = if errand {
                    if routed == 0 && self.step_toward(idx, target, reach, true) {
                        continue;
                    }
                    if routed >= ROUTED_STEPS {
                        break;
                    }
                    routed += 1;
                    let o = &self.organisms[idx];
                    let action = o.toward(target, &self.grid);
                    let (dx, dy) = DIRECTIONS.get(action).copied().unwrap_or((0, 0));
                    let next = (here.0 + dx, here.1 + dy);
                    let tile = self.grid.get(next.0, next.1);
                    let ok = (dx, dy) != (0, 0)
                        && tile.walkable()
                        && tile != Tile::Fire
                        && !(self.grid.is_wet(tile, next.0, next.1)
                            && self.grid.depth_at(next.0, next.1) > FORDABLE);
                    if ok {
                        let o = &mut self.organisms[idx];
                        o.x = next.0 as f32;
                        o.y = next.1 as f32;
                    }
                    ok
                } else {
                    self.step_toward(idx, target, reach, false)
                };
                if !moved {
                    break;
                }
            }
            if errand && arrived {
                self.organisms[idx].rethink = true;
            }
            {
                let o = &mut self.organisms[idx];
                let at = (o.x as i32, o.y as i32);
                if o.journey.is_none()
                    && o.is_rooted()
                    && o.wander_target.is_some_and(|t| chebyshev(at, t) <= 3)
                {
                    o.wander_target = None;
                }
            }
            self.carried_meal(idx, steps, hungry, spatial);
        }
    }

    fn meal_from_kin(&mut self, idx: usize, spatial: &SpatialIndex, near: &mut Vec<usize>) -> bool {
        let o = &self.organisms[idx];
        let lineage = o.lineage_id;
        spatial.query_into(o.x as i32, o.y as i32, KIN_REACH, near);
        let giver = near
            .iter()
            .copied()
            .filter(|&i| {
                let kin = &self.organisms[i];
                i != idx
                    && kin.alive
                    && kin.belongings.food() >= KIN_SPARE
                    && kin.energy >= 0.35
                    && (kin.lineage_id == lineage || crate::sim::people::lessons::close_kin(o, kin))
                    && (kin.x - o.x).abs().max((kin.y - o.y).abs()) <= KIN_REACH as f32
            })
            .max_by_key(|&i| {
                let kin = &self.organisms[i];
                (
                    crate::sim::people::lessons::close_kin(o, kin),
                    kin.belongings.food(),
                    std::cmp::Reverse(i),
                )
            });
        let Some(giver) = giver else {
            return false;
        };
        let meals = (self.organisms[giver].belongings.food() - KIN_KEEPS)
            .min(KIN_MEALS)
            .min(o.room_for(crate::organism::organism::Carried::Food) as u8);
        if meals == 0 {
            return false;
        }
        self.organisms[giver].belongings.take_food(meals);
        let tick = self.tick_count;
        let o = &mut self.organisms[idx];
        o.belongings.add_food(meals);
        o.think("received food from kin", tick);
        true
    }

    /// Fish for the time left in the call, and say how much of it is over. Each fish is a use of the hook or
    /// net it was landed with.
    fn carried_catch(&mut self, idx: usize, ticks: u64) -> u64 {
        let gear = self.fishing_gear(idx);
        let mut each = CATCH_TICKS;
        let mut catch = (ticks / each).clamp(1, CATCH_MOST);
        if gear.is_some() {
            // The gear lands more only while there is room to carry it.
            let room = self.organisms[idx].room_for(crate::organism::organism::Carried::Food);
            each = GEARED_CATCH_TICKS;
            catch = (ticks / each)
                .clamp(1, CATCH_MOST)
                .min(u64::from(room))
                .max(catch);
        }
        if let Some(gear) = gear {
            for _ in 0..catch {
                self.use_gear(idx, gear);
            }
        }
        let tick = self.tick_count;
        let o = &mut self.organisms[idx];
        o.belongings.add_food(catch as u8);
        o.think("caught a fish", tick);
        ticks.saturating_sub(catch * each)
    }

    /// Picks up to `most` times from the patches around, and says how often. A basket holds two patches a pick,
    /// when there is room to carry the second.
    fn gather_around(&mut self, idx: usize, most: u64) -> u64 {
        for pick in 0..most {
            let basket = self.organisms[idx].holds(Gear::Basket);
            let room = self.organisms[idx].room_for(crate::organism::organism::Carried::Food);
            if self.pick_around(idx, 1 + u64::from(basket && room > 1)) == 0 {
                return pick;
            }
            if basket {
                self.use_gear(idx, Gear::Basket);
            }
        }
        most
    }

    fn pick_around(&mut self, idx: usize, most: u64) -> u64 {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        let mut spare = most;
        'gather: for dy in -GATHER_REACH..=GATHER_REACH {
            for dx in -GATHER_REACH..=GATHER_REACH {
                if spare == 0 {
                    break 'gather;
                }
                let at = (here.0 + dx, here.1 + dy);
                if self.grid.get(at.0, at.1) == Tile::Food {
                    self.grid.set(at.0, at.1, Tile::Grass);
                    self.grid.reduce_fertility(at.0, at.1, 0.05);
                    let o = &mut self.organisms[idx];
                    o.belongings.add_food(1);
                    spare -= 1;
                }
            }
        }
        most - spare
    }

    /// One patch rarely feeds a person for a whole stride. With time left they go on to the next, as they
    /// would at normal speed the next time they were hungry.
    fn forage_on(&mut self, idx: usize, mut left: u64, steps: u64, seek: i32) -> u64 {
        let enough = steps.div_ceil(TICKS_PER_MEAL) as f32 * CARRIED_MEAL;
        for _ in 0..FORAGE_PATCHES {
            let o = &self.organisms[idx];
            if o.energy + f32::from(o.belongings.food()) * CARRIED_MEAL >= enough {
                break;
            }
            let here = (o.x as i32, o.y as i32);
            let way = carried::way_to_nearest(&self.grid, here, carried::Want::Food, seek, REACH_MOST, None);
            if !way.found || way.steps.len() as u64 >= left {
                break;
            }
            left -= way.steps.len() as u64;
            if let Some(&(x, y)) = way.steps.last() {
                let o = &mut self.organisms[idx];
                (o.x, o.y) = (x as f32, y as f32);
            }
            let gathered = self.gather_around(idx, (left / GATHER_TICKS).min(GATHER_MOST));
            if gathered == 0 {
                break;
            }
            left -= gathered * GATHER_TICKS;
        }
        left
    }

    /// A boat sails a tile a tick, so in a raced call it goes on for the ticks the call covers, or until it
    /// lands or has to wait. Returns the ticks it took.
    fn sail(&mut self, idx: usize, ticks: u64) -> u64 {
        use crate::sim::transport::boats::{DRINK_ABOARD, TRAVEL};
        for sailed in 0..ticks {
            if self.voyage_of(idx).is_none() {
                return sailed;
            }
            let Some((action, thought, origin)) = self.boat_action(idx) else {
                return sailed;
            };
            match origin {
                TRAVEL => {
                    let (dx, dy) = DIRECTIONS[action];
                    let o = &mut self.organisms[idx];
                    o.x += dx as f32;
                    o.y += dy as f32;
                }
                DRINK_ABOARD => self.take_a_drink(idx),
                _ => return sailed,
            }
            if let Some(thought) = thought {
                self.organisms[idx].think(&thought, self.tick_count);
            }
        }
        ticks
    }

    /// The way to the nearest clean water they reach in this call or have the time to walk to, else to any.
    fn way_to_water(&self, idx: usize, seek: i32, left: u64, otherwise: Option<(i32, i32)>) -> carried::Way {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        if self.grid.has_foul_water() {
            let clean = carried::Want::CleanWater;
            let way = carried::way_to_nearest(&self.grid, here, clean, seek, REACH_MOST, None);
            let far = way.steps.len();
            let walks = far <= crate::organism::thirst::WATER_WALK as usize && o.has_time_to_walk(far as i32);
            if way.found && (far as u64 <= left || walks) {
                return way;
            }
        }
        carried::way_to_nearest(
            &self.grid,
            here,
            carried::Want::Water,
            seek,
            REACH_MOST,
            otherwise,
        )
    }

    /// Someone caught by a flood goes on to dry ground. Returns the steps it took.
    fn run_from_the_flood(&mut self, idx: usize, steps: u64) -> u64 {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        let want = carried::Want::Dry;
        let way = carried::way_to_nearest(&self.grid, here, want, SEEK_AT_MOST, REACH_MOST, o.water.escape());
        let taken = way.steps.len().min(steps as usize);
        let o = &mut self.organisms[idx];
        if let Some(&(x, y)) = taken.checked_sub(1).and_then(|last| way.steps.get(last)) {
            (o.x, o.y) = (x as f32, y as f32);
        }
        if way.found && taken == way.steps.len() {
            o.water.flee_to(None);
        }
        taken as u64
    }

    /// Walks on from a cairn just read, to the place it told of or the home it points to.
    fn go_by_the_cairn(&mut self, idx: usize, want: carried::Want, left: u64, seek: i32) -> u64 {
        let o = &self.organisms[idx];
        let known = if want == carried::Want::Water {
            o.known_water(&self.grid, &Default::default(), 0.5, |_| true)
        } else {
            Organism::best_remembered(&o.food_memory, o.x, o.y)
        };
        let Some(onward) = o.cairn_before(known).or(known) else {
            return left;
        };
        let here = (o.x as i32, o.y as i32);
        let way = if want == carried::Want::Water {
            self.way_to_water(idx, seek, left, Some(onward))
        } else {
            carried::way_to_nearest(&self.grid, here, want, seek, REACH_MOST, Some(onward))
        };
        let taken = way.steps.len().min(left as usize);
        if let Some(&(x, y)) = taken.checked_sub(1).and_then(|last| way.steps.get(last)) {
            let o = &mut self.organisms[idx];
            (o.x, o.y) = (x as f32, y as f32);
        }
        left - taken as u64
    }

    /// Goes on towards water until there is some to drink, or the call runs out.
    fn find_water(&mut self, idx: usize, mut left: u64, seek: i32) -> u64 {
        for _ in 0..WATER_LEGS {
            let o = &self.organisms[idx];
            if o.hydration >= NEEDY || o.belongings.water() > 0 {
                break;
            }
            let remembered = o.known_water(&self.grid, &Default::default(), 0.5, |_| true);
            let remembered = o.cairn_before(remembered).or(remembered);
            let way = self.way_to_water(idx, seek, left, remembered);
            if (!way.found && (remembered.is_none() || way.steps.is_empty())) || way.steps.len() as u64 > left
            {
                break;
            }
            left -= way.steps.len() as u64;
            if let Some(&(x, y)) = way.steps.last() {
                let o = &mut self.organisms[idx];
                (o.x, o.y) = (x as f32, y as f32);
            }
            if way.found {
                self.drink_at_hand(idx);
                break;
            }
        }
        left
    }

    /// Walks someone up to `target` inside the call, for errands shorter than a raced stride.
    /// Returns how many steps it took.
    pub(crate) fn walk_within_call(&mut self, idx: usize, target: (i32, i32), steps: u64) -> u64 {
        let mut walked = 0;
        while walked < steps && self.step_toward(idx, target, 1, false) {
            walked += 1;
        }
        let o = &mut self.organisms[idx];
        if o.wander_target == Some(target) && chebyshev((o.x as i32, o.y as i32), target) <= 1 {
            o.wander_target = None;
        }
        walked
    }

    /// Eats, gathers and drinks where they stand. Returns what is left of `left` ticks after the gathering.
    fn carried_meal(&mut self, idx: usize, mut left: u64, hungry: f32, spatial: &SpatialIndex) -> u64 {
        let o = &self.organisms[idx];
        if o.energy < hungry && o.belongings.food() == 0 && self.eat_food_here(idx, spatial) {
            left -= self.gather_around(idx, (left / GATHER_TICKS).min(GATHER_MOST)) * GATHER_TICKS;
        }
        self.drink_here(idx);
        left
    }

    fn drink_here(&mut self, idx: usize) {
        if self.organisms[idx].drinks_here(&self.grid).is_some() {
            self.drink_at_hand(idx);
        }
    }

    /// Drinks whatever water is here, foul or not.
    fn drink_at_hand(&mut self, idx: usize) {
        if self.organisms[idx].hydration < NEEDY {
            self.take_a_drink(idx);
        }
    }

    fn take_a_drink(&mut self, idx: usize) {
        let tick = self.tick_count;
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        if let Some((x, y)) = self.grid.drink_at(here.0, here.1) {
            let o = &mut self.organisms[idx];
            o.hydration = 1.0;
            let room = o.room_for(crate::organism::organism::Carried::Water).min(4) as u8;
            o.belongings.add_water(room);
            if self.drink_foul_water(idx, x, y) {
                return;
            }
            let o = &mut self.organisms[idx];
            let ms = o.traits.memory_strength;
            Organism::remember(&mut o.water_memory, here.0, here.1, 1.0, ms);
            o.think("water consumed here", tick);
        }
    }

    fn step_toward(&mut self, idx: usize, target: (i32, i32), near: i32, ford: bool) -> bool {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        if chebyshev(here, target) <= near {
            return false;
        }
        let reach = |p: (i32, i32)| {
            (
                chebyshev(p, target),
                (p.0 - target.0).abs() + (p.1 - target.1).abs(),
            )
        };
        let mut best: Option<((i32, i32), (i32, i32))> = None;
        for &(dx, dy) in DIRECTIONS.iter() {
            let (x, y) = (here.0 + dx, here.1 + dy);
            let r = reach((x, y));
            if r >= reach(here) || best.is_some_and(|(b, _)| b <= r) {
                continue;
            }
            let tile = self.grid.get(x, y);
            // Those the flood has reached wade on; nobody walks into it off dry ground.
            let into_the_flood = tile == Tile::Flooded && self.grid.get(here.0, here.1) != Tile::Flooded;
            if tile.walkable()
                && tile != Tile::Fire
                && !into_the_flood
                && (!self.grid.is_wet(tile, x, y) || (ford && self.grid.depth_at(x, y) <= FORDABLE))
            {
                best = Some((r, (x, y)));
            }
        }
        if let Some((_, p)) = best {
            let o = &mut self.organisms[idx];
            o.x += (p.0 - here.0) as f32;
            o.y += (p.1 - here.1) as f32;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_racing_world_moves_a_stride_a_turn_and_keeps_its_people() {
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        let living = |sim: &Simulation| sim.organisms.iter().filter(|o| o.alive).count();
        let before = living(&sim);
        let start = sim.tick_count;
        sim.pace.stride = 64;
        for _ in 0..40 {
            sim.tick();
        }
        assert_eq!(sim.tick_count, start + 40 * 64);
        assert!(
            living(&sim) * 10 >= before * 8,
            "{} of {before} left",
            living(&sim)
        );
        sim.pace.stride = 1;
        sim.tick();
        assert_eq!(sim.tick_count, start + 40 * 64 + 1);
    }

    #[test]
    fn a_window_of_one_tick_is_the_old_minute_check() {
        for tick in 0..200u64 {
            for phase in 0..7u64 {
                assert_eq!(due(tick, 1, 7, phase), tick % 7 == phase % 7);
            }
        }
    }

    #[test]
    fn a_long_window_counts_the_tick_it_lands_on() {
        assert_eq!(openings(128, 64, 7, 2), 10);
        assert_eq!(openings(129, 64, 7, 2), 9);
    }

    #[test]
    fn one_blocked_resident_clears_the_hamlet_clock() {
        let mut since = HashMap::default();
        since.insert(9, 10);
        apply_since(&mut since, [(9, false), (9, true), (8, true)].into_iter(), 100);
        assert!(!since.contains_key(&9));
        assert_eq!(since.get(&8), Some(&100));
        apply_since(&mut since, [(8, true)].into_iter(), 200);
        assert_eq!(since.get(&8), Some(&100));
    }

    #[test]
    fn a_window_of_several_ticks_catches_each_minute_once() {
        let hits = (0..800u64).filter(|&t| t % 8 == 0 && due(t, 8, 120, 37)).count();
        assert_eq!(hits, (0..800u64).filter(|&t| t % 120 == 37).count());
    }

    #[test]
    fn a_command_nearby_wakes_a_calm_town_and_the_debug_switch_wakes_them_all() {
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        sim.refresh_calm_towns();
        let calm = sim
            .pace
            .calm_towns
            .as_ref()
            .map(|c| c.towns.clone())
            .unwrap_or_default();
        let town = sim
            .settlements
            .towns()
            .iter()
            .find(|t| calm.contains(&t.id))
            .cloned()
            .expect("a calm town");
        sim.pace
            .focus_points
            .push((town.center[0], town.center[1], sim.tick_count + 100));
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        assert!(!sim
            .pace
            .calm_towns
            .as_ref()
            .is_some_and(|c| c.towns.contains(&town.id)));
        sim.pace.lod = false;
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        assert!(sim.calm_town_of_each().iter().all(Option::is_none));
    }

    #[test]
    fn a_calm_town_steps_its_rested_workers_but_not_those_who_bring_in_food() {
        use crate::organism::skills::Skill;
        use crate::sim::people::daily_work::WorkPlan;
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        while !(100..250).contains(&(sim.tick_count % DAY_LENGTH)) {
            sim.tick();
        }
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        sim.pace.lod_units = sim.home_units();
        let phase = sim.tick_count % DAY_LENGTH;
        let idx = (0..sim.organisms.len())
            .find(|&i| {
                sim.pace.lod_units[i].is_some()
                    && sim.organisms[i]
                        .routine
                        .is_some_and(|r| r.activity_at(phase) == Activity::Work)
            })
            .expect("a worker of a calm town");
        let unit = sim.pace.lod_units[idx];
        {
            let o = &mut sim.organisms[idx];
            o.journey = None;
            o.travel.set_mounted_vehicle(None);
            o.water_ticks = 0;
            o.last_action = Some(27);
            o.energy = 0.9;
            o.hydration = 0.9;
            o.work = Some(WorkPlan {
                skill: Skill::Woodcutting,
                spot: (o.x as i32, o.y as i32),
                until: sim.tick_count + 100,
                harvest: false,
                misses: 0,
            });
        }
        for vehicle in sim.transport.vehicles_mut() {
            vehicle.occupants.retain(|id| *id != sim.organisms[idx].id);
        }
        assert_eq!(sim.calm_town_of_each()[idx], unit);
        sim.organisms[idx].energy = 0.55;
        assert_eq!(sim.calm_town_of_each()[idx], None);
        sim.organisms[idx].energy = 0.9;
        for skill in [Skill::Foraging, Skill::Fishing, Skill::Hunting, Skill::Farming] {
            sim.organisms[idx].work.as_mut().expect("a work plan").skill = skill;
            assert_eq!(sim.calm_town_of_each()[idx], None, "{skill:?}");
        }
    }

    #[test]
    fn fast_meals_reach_family_across_lineages_without_overfilling() {
        let mut s = Simulation::new(813);
        s.organisms.truncate(3);
        for (i, o) in s.organisms.iter_mut().enumerate() {
            o.x = 100. + i as f32;
            o.y = 100.;
            o.lineage_id = "oak".into();
            o.energy = 0.9;
            o.belongings.set_food(10);
        }
        s.organisms[1].lineage_id = "elm".into();
        s.organisms[0].parent_id = s.organisms[1].id.to_string();
        let capacity = s.organisms[0].carry_max() as u8;
        s.organisms[0].belongings.set_food(capacity - 1);
        let spatial = SpatialIndex::build(&s.organisms, 10);
        assert!(s.meal_from_kin(0, &spatial, &mut Vec::new()));
        assert_eq!(s.organisms[0].belongings.food(), capacity);
        assert_eq!(s.organisms[1].belongings.food(), 9);
        assert_eq!(s.organisms[2].belongings.food(), 10);
        assert!(!s.meal_from_kin(0, &spatial, &mut Vec::new()));
    }

    #[test]
    fn a_worker_looking_for_work_keeps_the_short_step_in_a_long_calm() {
        use crate::organism::skills::Skill;
        use crate::sim::people::daily_work::WorkPlan;
        let mut sim = Simulation::new(42);
        sim.tick_n(2_200);
        while !(100..250).contains(&(sim.tick_count % DAY_LENGTH)) {
            sim.tick();
        }
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        sim.pace.lod_units = sim.home_units();
        if let Some(calm) = sim.pace.calm_towns.as_mut() {
            for started in calm.since.values_mut() {
                *started = sim.tick_count.saturating_sub(2_000);
            }
        }
        let phase = sim.tick_count % DAY_LENGTH;
        let idx = (0..sim.organisms.len())
            .find(|&i| {
                sim.pace.lod_units[i].is_some()
                    && sim.organisms[i].alive
                    && sim.organisms[i].routine.is_some_and(|r| {
                        r.group == crate::sim::people::routine::Group::Worker
                            && r.workshop.is_none()
                            && r.activity_at(phase) == Activity::Work
                    })
            })
            .expect("a worker of a calm town");
        let id = sim.pace.lod_units[idx].expect("a calm home");
        assert_eq!(sim.coarse_step(id), COARSE_MAX);
        {
            let o = &mut sim.organisms[idx];
            o.journey = None;
            o.travel.set_mounted_vehicle(None);
            o.water_ticks = 0;
            o.last_action = Some(27);
            o.energy = 0.95;
            o.hydration = 0.95;
            o.belongings.set_food(6);
            o.belongings.set_water(3);
            o.work = Some(WorkPlan {
                skill: Skill::Woodcutting,
                spot: (o.x as i32, o.y as i32),
                until: sim.tick_count + 100,
                harvest: false,
                misses: 0,
            });
        }
        for vehicle in sim.transport.vehicles_mut() {
            vehicle.occupants.retain(|id| *id != sim.organisms[idx].id);
        }
        assert_eq!(sim.calm_town_of_each()[idx], Some(id));
        assert_eq!(sim.own_step(idx), COARSE_MAX);
        sim.organisms[idx].work = None;
        assert_eq!(sim.calm_town_of_each()[idx], Some(id));
        assert_eq!(sim.own_step(idx), TOWN_STEP);
        sim.organisms[idx].belongings.set_food(0);
        sim.organisms[idx].belongings.set_water(0);
        assert_eq!(
            sim.calm_town_of_each()[idx],
            Some(id),
            "the short step needs nothing in the pack"
        );
    }

    #[test]
    fn an_empty_pocket_does_not_skip_a_long_step() {
        let mut sim = Simulation::new(42);
        sim.tick_n(2_200);
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        sim.pace.lod_units = sim.home_units();
        if let Some(calm) = sim.pace.calm_towns.as_mut() {
            for started in calm.since.values_mut() {
                *started = sim.tick_count.saturating_sub(2_000);
            }
        }
        let idx = (0..sim.organisms.len())
            .find(|&i| {
                sim.pace.lod_units[i].is_some()
                    && sim.organisms[i].alive
                    && sim.organisms[i].routine.is_some()
            })
            .expect("someone at home in a calm region");
        let id = sim.pace.lod_units[idx].expect("a calm home");
        assert!(sim.coarse_step(id) > TOWN_STEP);
        {
            let o = &mut sim.organisms[idx];
            o.journey = None;
            o.travel.set_mounted_vehicle(None);
            o.water_ticks = 0;
            o.last_action = Some(27);
            o.energy = 0.95;
            o.hydration = 0.95;
            o.belongings.set_food(4);
            o.belongings.set_water(4);
            o.belongings.tools_mut().remove("winter_provisions");
            o.work = Some(crate::sim::people::daily_work::WorkPlan {
                skill: crate::organism::skills::Skill::Woodcutting,
                spot: (o.x as i32, o.y as i32),
                until: sim.tick_count + 100,
                harvest: false,
                misses: 0,
            });
        }
        for vehicle in sim.transport.vehicles_mut() {
            vehicle.occupants.retain(|id| *id != sim.organisms[idx].id);
        }
        // A day-scale step needs the meals in hand. An empty pocket, or a
        // couple of meals, stays on the per-tick path and can walk to food.
        assert_eq!(sim.coarse_step(id), COARSE_MAX);
        let fed = sim.calm_town_of_each()[idx];
        assert!(fed.is_some());
        sim.organisms[idx].belongings.set_food(0);
        assert_eq!(sim.calm_town_of_each()[idx], None);
        sim.organisms[idx].belongings.set_food(4);
        sim.organisms[idx].energy = 0.62;
        assert_eq!(sim.calm_town_of_each()[idx], fed);
    }

    #[test]
    fn chances_add_up_over_a_step() {
        assert_eq!(chance(0.1, 1), 0.1);
        let p = chance(0.1, 8);
        assert!((p - (1.0 - 0.9f32.powi(8))).abs() < 1e-6);
    }

    #[test]
    fn a_quiet_stretch_lengthens_the_step_up_to_a_day() {
        assert_eq!(step_for(0), TOWN_STEP);
        assert_eq!(step_for(119), TOWN_STEP);
        assert_eq!(step_for(120), 16);
        assert_eq!(step_for(599), 16);
        assert_eq!(step_for(600), 32);
        assert_eq!(step_for(1_799), 32);
        assert_eq!(step_for(1_800), COARSE_MAX);
        assert_eq!(step_for(9_000), COARSE_MAX);
    }

    #[test]
    fn a_command_wakes_a_calm_town_on_the_tick_it_arrives() {
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        let town = sim
            .settlements
            .towns()
            .iter()
            .find(|t| {
                sim.pace
                    .calm_towns
                    .as_ref()
                    .is_some_and(|c| c.towns.contains(&t.id))
            })
            .cloned()
            .expect("a calm town");
        let step = sim.coarse_step(town.id);
        assert!((TOWN_STEP..=COARSE_MAX).contains(&step) && step.is_power_of_two());
        sim.refresh_calm_towns();
        assert!(sim
            .pace
            .calm_towns
            .as_ref()
            .is_some_and(|c| c.towns.contains(&town.id)));
        sim.pace
            .focus_points
            .push((town.center[0], town.center[1], sim.tick_count + 100));
        sim.refresh_calm_towns();
        assert!(
            !sim.pace
                .calm_towns
                .as_ref()
                .is_some_and(|c| c.towns.contains(&town.id)),
            "a command on the town waited for the calm refresh"
        );
    }

    #[test]
    fn a_plague_and_a_famine_keep_a_town_awake() {
        use crate::sim::divine::peril::{Peril, PerilCause};
        use crate::sim::health::{DiseaseKind, Outbreak};
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        let town = sim
            .settlements
            .towns()
            .iter()
            .find(|t| {
                sim.pace
                    .calm_towns
                    .as_ref()
                    .is_some_and(|c| c.towns.contains(&t.id))
            })
            .cloned()
            .expect("a calm town");
        sim.health.record(Outbreak {
            kind: DiseaseKind::Plague,
            epicenter: [town.center[0], town.center[1]],
            started_tick: sim.tick_count,
            affected_count: 3,
            deaths: 0,
        });
        sim.refresh_calm_towns();
        assert!(!sim
            .pace
            .calm_towns
            .as_ref()
            .is_some_and(|c| c.towns.contains(&town.id)));
        // Once the disease has run its course the town may rest, though the record stays.
        sim.tick_count += u64::from(DiseaseKind::Plague.duration_ticks());
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        assert!(sim
            .pace
            .calm_towns
            .as_ref()
            .is_some_and(|c| c.towns.contains(&town.id)));
        sim.divine.perils_mut().insert(
            town.lineage.to_string(),
            Peril {
                population: 4,
                peak: 20,
                cause: PerilCause::Hunger,
                since: sim.tick_count,
            },
        );
        sim.refresh_calm_towns();
        assert!(!sim
            .pace
            .calm_towns
            .as_ref()
            .is_some_and(|c| c.towns.contains(&town.id)));
    }

    #[test]
    fn a_journey_stays_on_the_per_tick_path_even_after_a_long_calm() {
        use crate::organism::organism::Journey;
        let mut sim = Simulation::new(42);
        sim.tick_n(1300);
        sim.pace.calm_towns = None;
        sim.refresh_calm_towns();
        sim.pace.lod_units = sim.home_units();
        if let Some(calm) = sim.pace.calm_towns.as_mut() {
            for started in calm.since.values_mut() {
                *started = sim.tick_count.saturating_sub(200);
            }
        }
        let idx = (0..sim.organisms.len())
            .find(|&i| {
                sim.pace.lod_units[i].is_some()
                    && sim.organisms[i].alive
                    && sim.organisms[i].routine.is_some()
                    && sim.organisms[i].journey.is_none()
            })
            .expect("someone at home in a calm region");
        let id = sim.pace.lod_units[idx].expect("a calm home");
        assert!(sim.coarse_step(id) > TOWN_STEP);
        let (x, y) = (sim.organisms[idx].x as i32, sim.organisms[idx].y as i32);
        let east = if x + 26 < crate::world::grid::WIDTH as i32 {
            1
        } else {
            -1
        };
        for step in 0..=26 {
            for dy in -2..=2 {
                sim.grid
                    .set(x + east * step, y + dy, crate::world::tiles::Tile::Sand);
            }
        }
        {
            let o = &mut sim.organisms[idx];
            o.journey = Some(Journey {
                wedding: None,
                target: (x + east * 24, y),
                description: "walking".to_string(),
                expires_at: sim.tick_count + 800,
            });
            o.energy = 0.9;
            o.hydration = 0.9;
            o.last_action = Some(1);
            o.water_ticks = 0;
            o.travel.set_mounted_vehicle(None);
            if let Some(plan) = o.work.as_mut() {
                plan.skill = crate::organism::skills::Skill::Woodcutting;
            }
        }
        assert_eq!(sim.calm_town_of_each()[idx], None);
        let x0 = sim.organisms[idx].x;
        sim.stride(idx, 16);
        let moved = (sim.organisms[idx].x - x0).abs();
        assert!(
            moved >= 10.0,
            "a 16-tick stride moved {moved} tiles toward the journey"
        );
    }

    #[test]
    fn a_long_step_hands_out_a_game_without_waking_a_turn() {
        use crate::organism::mind::Purpose;
        use crate::sim::people::routine::{Group, Routine};
        use crate::world::tiles::Tile;
        let mut sim = Simulation::new(5);
        sim.tick_count = 5 * DAY_LENGTH + 200;
        sim.nature.weather_mut().kind = 0;
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        let here = (100, 100);
        for x in 80..=120 {
            for y in 80..=120 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.organisms[idx].x = here.0 as f32;
        sim.organisms[idx].y = here.1 as f32;
        {
            let o = &mut sim.organisms[idx];
            o.journey = None;
            o.travel.set_mounted_vehicle(None);
            o.water_ticks = 0;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.health = 0.9;
            o.fear_level = 0.0;
            o.work = None;
            o.intent = None;
            o.last_action = Some(27);
            o.rethink = false;
            o.wander_target = None;
            o.routine = Some(Routine {
                day: 5,
                group: Group::Child,
                season: 0,
                home: here,
                play: (here.0 + 3, here.1),
                workshop: None,
                work_spot: None,
                gather: None,
                school: None,
                festival: None,
                centre: Some((here.0 + 4, here.1 + 4)),
                water: None,
            });
        }
        let mut calm = CalmMap::default();
        calm.since.insert(7, sim.tick_count - 2_000);
        sim.pace.calm_towns = Some(calm);
        sim.pace.lod_units = vec![None; sim.organisms.len()];
        sim.pace.lod_units[idx] = Some(7);
        assert!(sim.coarse_step(7) > TOWN_STEP);
        let mut tiers = vec![Tier::Own; sim.organisms.len()];
        tiers[idx] = Tier::Idle;
        sim.hand_out_pastimes(&tiers);
        let game = sim.organisms[idx].intent.expect("a game on an idle tick");
        assert_eq!(game.purpose, Purpose::Play);
        assert_eq!(sim.organisms[idx].last_action, Some(113));
        assert!(!sim.organisms[idx].rethink);
        sim.organisms[idx].x = game.target.0 as f32;
        sim.organisms[idx].y = game.target.1 as f32;
        sim.hand_out_pastimes(&tiers);
        assert!(
            !sim.organisms[idx].rethink,
            "finishing a game does not wake a turn"
        );
        sim.tick_count = 5 * DAY_LENGTH + 500;
        sim.organisms[idx].x = here.0 as f32;
        sim.organisms[idx].y = here.1 as f32;
        sim.organisms[idx].last_action = Some(113);
        sim.organisms[idx].intent = Some(game);
        sim.hand_out_pastimes(&tiers);
        assert!(sim.organisms[idx].intent.is_none());
        assert_eq!(sim.organisms[idx].last_action, Some(17));
        assert!(!sim.organisms[idx].rethink);
    }

    #[test]
    fn the_same_seed_takes_the_same_coarse_steps() {
        fn digest(sim: &Simulation) -> (u64, u64, u32) {
            let alive = sim.organisms.iter().filter(|o| o.alive).count() as u32;
            let hash = sim.organisms.iter().fold(sim.history.births, |acc, o| {
                acc.wrapping_mul(0x9E37_79B9_7F4A_7C15)
                    ^ u64::from(o.age)
                    ^ (o.x.to_bits() as u64)
                    ^ (o.y.to_bits() as u64).rotate_left(17)
                    ^ u64::from(o.alive)
            });
            (hash, sim.history.births, alive)
        }
        let mut a = Simulation::new(7);
        let mut b = Simulation::new(7);
        a.tick_n(180);
        b.tick_n(180);
        assert_eq!(digest(&a), digest(&b));
    }

    #[test]
    fn a_raced_swimmer_and_a_thirsty_person_still_eat_before_the_call_ends() {
        use crate::world::grid::WorldGrid;
        use crate::world::tiles::Tile;
        for (wet, hydration) in [(true, 0.9), (false, 0.1)] {
            let mut s = Simulation::new(81);
            s.organisms.truncate(1);
            s.settlements.buildings_mut().clear();
            for x in 55..=145 {
                for y in 55..=145 {
                    s.grid.set(x, y, Tile::Grass);
                    s.grid.depth[WorldGrid::idx(x, y)] = 0.;
                }
            }
            for y in 99..=101 {
                s.grid.set(100, y, Tile::Water);
                s.grid.depth[WorldGrid::idx(100, y)] = 0.5;
            }
            for x in [106, 114, 122] {
                s.grid.set(x, 100, Tile::Food);
            }
            let o = &mut s.organisms[0];
            (o.x, o.y) = (if wet { 100. } else { 102. }, 100.);
            (o.energy, o.hydration, o.water_ticks) = (0.15, hydration, u32::from(wet) as _);
            o.belongings.set_food(0);
            o.belongings.set_water(0);
            o.belongings.tools_mut().clear();
            o.knowledge.discoveries_mut().remove("fishing");
            let spatial = SpatialIndex::build(&s.organisms, 10);
            s.carry_walks(255, &spatial);
            let o = &s.organisms[0];
            assert!(o.hydration > 0.8, "wet {wet}");
            assert!(
                o.energy + 0.3 * f32::from(o.belongings.food()) > 0.8,
                "wet {wet}: {}",
                o.belongings.food()
            );
        }
    }

    #[test]
    fn gathering_uses_up_time_that_cannot_be_walked_again() {
        use crate::world::grid::WorldGrid;
        for (steps, drinks) in [(15, false), (40, true)] {
            let mut s = Simulation::new(81);
            s.organisms.truncate(1);
            s.settlements.buildings_mut().clear();
            for x in 50..=150 {
                for y in 50..=150 {
                    s.grid.set(x, y, Tile::Grass);
                    s.grid.depth[WorldGrid::idx(x, y)] = 0.;
                }
            }
            for x in 100..=102 {
                s.grid.set(x, 100, Tile::Food);
            }
            s.grid.set(110, 100, Tile::Water);
            s.grid.depth[WorldGrid::idx(110, 100)] = 0.5;
            let o = &mut s.organisms[0];
            (o.x, o.y, o.energy, o.hydration, o.water_ticks) = (100., 100., 0.1, 0.2, 0);
            o.belongings.set_food(0);
            o.belongings.set_water(0);
            o.belongings.tools_mut().clear();
            o.water_memory.clear();
            o.knowledge.discoveries_mut().remove("fishing");
            let spatial = SpatialIndex::build(&s.organisms, 10);
            s.carry_walks(steps, &spatial);
            let o = &s.organisms[0];
            assert_eq!(o.belongings.food(), 2, "gathers both patches in {steps}");
            assert_eq!(o.hydration > 0.5, drinks, "in {steps} ticks");
        }
    }

    #[test]
    fn a_racing_world_drinks_clean_water_first_and_sickens_on_foul() {
        use crate::sim::nature::waters::Fouled;
        for (clean, drinks_foul) in [(true, 0), (false, 1)] {
            let mut sim = Simulation::new(42);
            sim.organisms.truncate(1);
            for y in 50..=150 {
                for x in 50..=150 {
                    sim.grid.set(x, y, Tile::Grass);
                }
            }
            sim.grid.set(102, 100, Tile::Water);
            if clean {
                sim.grid.set(90, 100, Tile::Water);
            }
            sim.set_fouled(vec![Fouled {
                at: [102, 100],
                level: 0.8,
            }]);
            let o = &mut sim.organisms[0];
            (o.x, o.y, o.energy, o.hydration) = (100.0, 100.0, 0.9, 0.3);
            o.belongings.set_water(0);
            o.sickness.clear();
            (o.water_ticks, o.intent, o.journey) = (0, None, None);
            o.water_memory.clear();
            let spatial = SpatialIndex::build(&sim.organisms, 10);
            sim.carry_walks(256, &spatial);
            let o = &sim.organisms[0];
            assert!(o.hydration > 0.9, "they went thirsty");
            assert_eq!(sim.nature.waters().stats.foul_drinks, drinks_foul);
            assert_eq!(o.sickness.infection() > 0.1, drinks_foul > 0);
        }
    }

    /// Alone on open grass at (102, 100), hungry, with water two tiles west.
    fn by_the_water() -> Simulation {
        use crate::world::tiles::Tile;
        let mut s = Simulation::new(81);
        s.organisms.truncate(1);
        s.settlements.buildings_mut().clear();
        s.wildlife.clear_animals();
        for x in 55..=145 {
            for y in 55..=145 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        for y in 99..=101 {
            s.grid.set(100, y, Tile::Water);
        }
        let o = &mut s.organisms[0];
        (o.x, o.y) = (102.0, 100.0);
        (o.energy, o.hydration, o.water_ticks) = (0.15, 0.9, 0);
        o.belongings.set_food(0);
        o.belongings.set_water(0);
        o.belongings.tools_mut().clear();
        s
    }

    #[test]
    fn a_raced_fisher_wears_the_hook_once_for_every_fish() {
        let mut bare = by_the_water();
        bare.carried_catch(0, 12);
        assert_eq!(bare.organisms[0].belongings.food(), 3);

        let mut hooked = by_the_water();
        assert!(hooked.organisms[0].receive_gear(Gear::Hook, 0));
        hooked.carried_catch(0, 12);
        assert_eq!(hooked.organisms[0].belongings.food(), 4, "the hook was no help");
        assert_eq!(hooked.organisms[0].gear_worn[Gear::Hook as usize], 4);

        let mut raced = by_the_water();
        raced.organisms[0].discover("fishing");
        assert!(raced.organisms[0].receive_gear(Gear::Hook, 0));
        let spatial = SpatialIndex::build(&raced.organisms, 10);
        raced.carry_walks(255, &spatial);
        assert!(raced.organisms[0].belongings.food() >= Gear::Hook.uses());
        assert!(
            !raced.organisms[0].holds(Gear::Hook),
            "a whole day's fishing cost one use"
        );
    }

    #[test]
    fn a_raced_forager_fills_a_basket_and_wears_it_once_a_pick() {
        use crate::world::tiles::Tile;
        for (basket, berries, worn) in [(false, 4, 0), (true, 8, 4)] {
            let mut s = by_the_water();
            for x in 100..105 {
                for y in 102..104 {
                    s.grid.set(x, y, Tile::Food);
                }
            }
            if basket {
                assert!(s.organisms[0].receive_gear(Gear::Basket, 0));
            }
            assert_eq!(s.gather_around(0, 4), 4);
            assert_eq!(s.organisms[0].belongings.food(), berries);
            assert_eq!(s.organisms[0].gear_worn[Gear::Basket as usize], worn);
        }
    }

    #[test]
    fn a_racing_world_carries_the_flooded_to_dry_ground() {
        let mut sim = Simulation::new(42);
        sim.organisms.truncate(1);
        for y in 80..=120 {
            for x in 80..=120 {
                let tile = if x < 104 { Tile::Flooded } else { Tile::Grass };
                sim.grid.set(x, y, tile);
            }
        }
        let o = &mut sim.organisms[0];
        (o.x, o.y, o.energy, o.hydration) = (100.0, 100.0, 0.9, 0.9);
        (o.water_ticks, o.intent, o.journey, o.routine) = (0, None, None, None);
        o.wander_target = None;
        o.water.flee_to(Some((104, 100)));
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        sim.carry_walks(3, &spatial);
        assert_eq!(
            (sim.organisms[0].x, sim.organisms[0].water.escape()),
            (103.0, Some((104, 100)))
        );
        sim.carry_walks(1, &spatial);
        assert_eq!(
            (sim.organisms[0].x, sim.organisms[0].water.escape()),
            (104.0, None)
        );
    }

    #[test]
    fn a_racers_gear_adds_no_more_than_there_is_room_for() {
        use crate::world::tiles::Tile;
        // Catch in twelve ticks, then berries from four picks, with room for `room`.
        let day = |geared: bool, room: u8| {
            let mut s = by_the_water();
            for x in 100..105 {
                for y in 102..104 {
                    s.grid.set(x, y, Tile::Food);
                }
            }
            for gear in [Gear::Hook, Gear::Basket] {
                assert!(!geared || s.organisms[0].receive_gear(gear, 0));
            }
            let held = s.organisms[0].carry_max() as u8 - room;
            s.organisms[0].belongings.set_food(held);
            s.carried_catch(0, 12);
            let fish = s.organisms[0].belongings.food() - held;
            s.organisms[0].belongings.set_food(held);
            s.gather_around(0, 4);
            let worn = s.organisms[0].gear_worn;
            assert!(
                !geared || worn[Gear::Hook as usize] == fish,
                "wear for fish not landed"
            );
            (fish, s.organisms[0].belongings.food() - held)
        };
        assert_eq!((day(false, 3), day(true, 3)), ((3, 4), (3, 5)));
        assert_eq!((day(false, 8), day(true, 8)), ((3, 4), (4, 8)));
    }

    #[test]
    fn a_raced_thirsty_traveller_follows_the_cairn_and_not_a_far_memory() {
        use crate::world::tiles::Tile;
        let mut s = by_the_water();
        for x in 20..180 {
            for y in 60..140 {
                s.grid.set(x, y, Tile::Sand);
            }
        }
        s.grid.set(40, 102, Tile::Water);
        s.transport.place_mark(
            crate::sim::transport::waymarks::patch((100, 100)),
            crate::sim::transport::waymarks::Waymark {
                x: 100,
                y: 100,
                lineage: s.organisms[0].lineage_id,
                home: (40, 100),
                water: None,
                food: None,
                told: 0,
                passed: 0,
            },
        );
        let o = &mut s.organisms[0];
        (o.x, o.y) = (110.0, 100.0);
        (o.home_x, o.home_y) = (170.0, 60.0);
        (o.energy, o.hydration) = (0.9, 0.3);
        (o.journey, o.intent, o.wander_target) = (None, None, None);
        o.water_memory.clear();
        o.water_memory.insert((170, 100), 0.9);
        for _ in 0..4 {
            s.tick_count += 1;
            s.tick_waymarks(&[]);
        }
        let spatial = SpatialIndex::build(&s.organisms, 10);
        s.carry_walks(255, &spatial);
        let o = &s.organisms[0];
        assert!(o.x < 50.0 && o.hydration > 0.9, "at {} with {}", o.x, o.hydration);
    }
}
