use rand::{Rng, RngExt};

use crate::sim::settlements::buildings::BuildingList;
use crate::world::{
    grid::{TrailKind, WorldGrid},
    tiles::Tile,
};

use super::decision_bias::{directive_action_boost, preferred_action_boost, Directive};
use super::lessons::Lesson;
use super::mind::{ticks_until_dawn, ticks_until_night, Intent, IntentOp, Purpose, Pursuit, DAY};
use super::organism::{generalization_key, Hot, Organism, ACTION_ID_SPACE, N_ACTIONS};
use super::people_index::PeopleIndex;
use super::skills::Skill;

/// Farthest a person walks home at night, in tiles (Manhattan). Routes to
/// farther homes outrun the route planner's window and search budget, so the
/// walk fell back to greedy steps and people paced in front of obstacles. Beyond
/// this, people sleep in the nearest shelter instead.
const NIGHT_HOME_REACH: f32 = 16.0;

/// Ticks in the water after which a wading crossing counts as stuck. A shallow
/// strip takes a few steps; someone still in it this long is going nowhere and
/// must get out before the cold and panic set in (from 12 ticks).
const CROSSING_PATIENCE: u32 = 8;
/// How much of what draws someone to a day's work also leans a single choice.
const TIMING_LEAN: f32 = 0.1;

const HUNGER_PER_TICK: f32 = 0.0022;
pub(crate) const THIRST_PER_TICK: f32 = 0.0014;
const KNOWN_SOURCE_REACH: f32 = 90.0;

/// A transferred estimate is uncertain: keep the novelty bonus for a locally
/// untried action and bound the positive advantage of hearsay. Negative
/// experience can still discourage dangerous choices. Exact Q wins later.
pub(crate) fn transferred_action_score(value: f32, novelty_seed: f32) -> f32 {
    novelty_seed + (value * 0.6).clamp(-0.05, novelty_seed * 0.5)
}

fn survival_relevant_action(
    action: usize,
    needs_food: bool,
    needs_water: bool,
    needs_recovery: bool,
) -> bool {
    match action {
        0..=7 => true,
        8 => needs_food,
        9 => needs_water,
        10 | 11 | 17 | 18 | 19 => true,
        26..=38 => needs_food || needs_water,
        107..=116 | 221..=225 => needs_recovery,
        141..=150 | 336..=355 | 1140..=1189 => needs_food,
        246..=260 | 1320..=1369 => needs_recovery,
        2160..=2212 => true,
        _ => false,
    }
}

fn context_actions(
    available: &[usize],
    energy: f32,
    hydration: f32,
    health: f32,
    sleep_debt: f32,
) -> Option<Vec<usize>> {
    let needs_food = energy < 0.34;
    let needs_water = hydration < 0.34;
    let needs_recovery = health < 0.48 || sleep_debt > 0.48;
    if !needs_food && !needs_water && !needs_recovery {
        return None;
    }

    let mut filtered: Vec<usize> = available
        .iter()
        .copied()
        .filter(|&action| survival_relevant_action(action, needs_food, needs_water, needs_recovery))
        .collect();

    if filtered.is_empty() {
        filtered.extend(0..=7);
        if needs_food {
            filtered.push(8);
            filtered.push(10);
        }
        if needs_water {
            filtered.push(9);
            filtered.push(18);
        }
        if needs_recovery {
            filtered.push(17);
        }
    }

    Some(filtered)
}

/// Learned values by action id for the state being decided, kept between
/// decisions (see `choose_action_with_neighbors`). Always all zero / false
/// outside a decision.
struct QValueScratch {
    dense: Vec<f32>,
    seen: Vec<bool>,
}

impl QValueScratch {
    fn tables(&mut self) -> (&mut [f32], &mut [bool]) {
        if self.dense.is_empty() {
            self.dense = vec![0.0; ACTION_ID_SPACE];
            self.seen = vec![false; ACTION_ID_SPACE];
        }
        (&mut self.dense, &mut self.seen)
    }
}

thread_local! {
    static QVALUES: std::cell::RefCell<QValueScratch> = const {
        std::cell::RefCell::new(QValueScratch { dense: Vec::new(), seen: Vec::new() })
    };
}

/// Only step away if the nearest healthy relative will be further away.
/// Walking away from the average position can lead straight to a child.
fn distancing_step(grid: &WorldGrid, o: &Organism, kin: &[(f32, f32)]) -> Option<usize> {
    if kin.is_empty() {
        return None;
    }
    let separation = |x: f32, y: f32| {
        kin.iter()
            .map(|&(a, b)| (a - x).abs() + (b - y).abs())
            .fold(f32::INFINITY, f32::min)
    };
    let mut best = separation(o.x, o.y);
    let mut step = None;
    for (action, &(dx, dy)) in super::organism::DIRECTIONS.iter().enumerate() {
        if dx.abs() + dy.abs() != 1 {
            continue;
        }
        let (x, y) = (o.x as i32 + dx, o.y as i32 + dy);
        let tile = grid.get(x, y);
        if !tile.walkable()
            || tile == Tile::Fire
            || grid.is_wet(tile, x, y)
            || grid.hazard_at(x, y) >= 0.45
            || o.danger_memory.get(&(x, y)).is_some_and(|&v| v >= 0.45)
        {
            continue;
        }
        let distance = separation(o.x + dx as f32, o.y + dy as f32);
        if distance > best {
            step = Some(action);
            best = distance;
        }
    }
    step
}

impl Organism {
    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(crate) fn choose_action(
        &self,
        grid: &WorldGrid,
        buildings: &BuildingList,
        tick: u64,
        epsilon: f32,
        organisms: &[Organism],
        night: bool,
        weather_kind: u8,
        rng: &mut impl Rng,
        _animal_near: bool,
        cached_perception: &str,
        available: &[usize],
    ) -> (usize, Option<String>) {
        self.choose_action_with_neighbors(
            grid,
            buildings,
            tick,
            epsilon,
            organisms,
            night,
            weather_kind,
            rng,
            _animal_near,
            cached_perception,
            available,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    #[cfg(test)]
    pub(crate) fn choose_action_with_neighbors(
        &self,
        grid: &WorldGrid,
        buildings: &BuildingList,
        tick: u64,
        epsilon: f32,
        organisms: &[Organism],
        night: bool,
        weather_kind: u8,
        rng: &mut impl Rng,
        _animal_near: bool,
        cached_perception: &str,
        available: &[usize],
        nearby: Option<&[usize]>,
        people: Option<&PeopleIndex>,
    ) -> (usize, Option<String>) {
        let mut mind = IntentOp::Keep;
        self.decide(
            grid,
            buildings,
            tick,
            epsilon,
            organisms,
            night,
            weather_kind,
            rng,
            _animal_near,
            cached_perception,
            available,
            nearby,
            people,
            &mut mind,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn decide(
        &self,
        grid: &WorldGrid,
        buildings: &BuildingList,
        tick: u64,
        epsilon: f32,
        organisms: &[Organism],
        night: bool,
        weather_kind: u8,
        rng: &mut impl Rng,
        _animal_near: bool,
        cached_perception: &str,
        available: &[usize],
        nearby: Option<&[usize]>,
        people: Option<&PeopleIndex>,
        mind: &mut IntentOp,
        customs: Option<&crate::sim::tribes::customs::Customs>,
    ) -> (usize, Option<String>) {
        // Use the tick's spatial index for bounded local checks, retaining the
        // full population for long-distance partners, friends, and kin.
        let nearby_people = || {
            nearby.into_iter().flatten().map(|&i| &organisms[i]).chain(
                organisms
                    .iter()
                    .take(if nearby.is_some() { 0 } else { organisms.len() }),
            )
        };
        let kin_people = || {
            let listed = people.map(|p| p.kin(&self.lineage_id));
            listed.into_iter().flatten().map(|&i| &organisms[i]).chain(
                organisms
                    .iter()
                    .take(if listed.is_some() { 0 } else { organisms.len() }),
            )
        };
        let alive_with_id = |id: &str| -> Option<&Organism> {
            match people {
                Some(p) => p.alive_with_id(id).map(|i| &organisms[i]),
                None => organisms.iter().find(|o| o.alive && o.id == id),
            }
        };
        let (ix, iy) = (self.x as i32, self.y as i32);
        let tile = grid.get(ix, iy);
        let mut thought: Option<String> = None;
        let at_the_water = |(x, y): (i32, i32)| match grid.get(x, y) {
            Tile::Ice => "breaking the ice to drink",
            _ => "drinking at the water's edge",
        };
        macro_rules! set_thought {
            ($t:expr) => {
                thought = Some($t.to_string());
            };
        }
        let activity = self.routine.map(|r| (r, r.activity_at(tick % DAY)));
        let duty_place = activity.and_then(|(_, a)| {
            use crate::sim::people::routine::Activity;
            matches!(
                a,
                Activity::Work | Activity::School | Activity::Gather | Activity::Festival
            )
            .then(|| self.post(a).map(|(place, _)| place))
            .flatten()
        });
        let free = duty_place.is_none();
        macro_rules! go {
            ($purpose:expr, $target:expr, $reach:expr, $arrive:expr, $t:expr) => {{
                let target: (i32, i32) = $target;
                let label: &'static str = $t;
                let purpose: Purpose = $purpose;
                if let Some(action) = self.dry_way(purpose, target, grid) {
                    *mind = IntentOp::Set(Intent::new(
                        purpose,
                        (ix, iy),
                        target,
                        $reach,
                        $arrive,
                        label,
                        tick,
                    ));
                    thought = Some(label.to_string());
                    return (action, thought);
                }
            }};
        }
        macro_rules! stay {
            ($purpose:expr, $target:expr, $reach:expr, $arrive:expr, $t:expr, $ticks:expr) => {{
                let target: (i32, i32) = $target;
                let label: &'static str = $t;
                let purpose: Purpose = $purpose;
                if let Some(action) = self.dry_way(purpose, target, grid) {
                    *mind = IntentOp::Set(
                        Intent::new(
                            purpose,
                            (ix, iy),
                            target,
                            $reach,
                            Some($arrive),
                            label,
                            tick,
                        )
                        .staying($ticks),
                    );
                    thought = Some(label.to_string());
                    return (action, thought);
                }
            }};
        }
        macro_rules! errand {
            ($purpose:expr, $target:expr, $reach:expr, $arrive:expr, $t:expr) => {{
                if free {
                    go!($purpose, $target, $reach, $arrive, $t);
                } else {
                    let label: &'static str = $t;
                    thought = Some(label.to_string());
                    return (self.toward($target, grid), thought);
                }
            }};
        }

        if tile == Tile::Water && self.hydration < 0.95 && self.drinks_here(grid).is_some() {
            set_thought!("drinking");
            return (9, thought);
        }
        if self.intent.is_some() {
            *mind = IntentOp::Done;
        }
        // Wading through shallows is part of a route: `toward` only steps into
        // them when no dry step makes progress. Sending every hydrated wader
        // straight back ashore made people bounce between shore and water.
        let deep = grid.depth_at(ix, iy) > 0.18;
        // A planned route that wades a shallow strip is a crossing, not an
        // accident: pulling out of it every tick walked people back and forth
        // along the bank. Deep water still gets people out.
        let crossing = {
            let route = self.route.borrow();
            !deep && route.steps.len() > route.next && self.water_ticks <= CROSSING_PATIENCE
        };
        // Someone who saw a drowning gets out of the water sooner.
        let water_wary = self.knowledge.lessons().heeds(Lesson::Water);
        if grid.is_wet(tile, ix, iy)
            && !crossing
            && ((deep && self.hydration >= 0.75 - 0.35 * water_wary)
                || self.water_ticks > 5 - (3.0 * water_wary) as u32
                || self.energy < 0.55
                || self.health < 0.90)
        {
            if let Some(land) = self.nearest_land(grid, 14) {
                set_thought!("swimming ashore");
                return (self.toward(land, grid), thought);
            }
        }
        if tile == Tile::Food && self.energy < 0.95 {
            *mind = IntentOp::Keep;
            set_thought!("eating");
            return (8, thought);
        }

        // Fear makes people keep further from fire, and so does having seen someone burn.
        let flee_r =
            (2.0 + 2.0 * self.traits.fear + 2.0 * self.knowledge.lessons().heeds(Lesson::Fire)) as i32;
        let fire_tile = self.nearest_visible(grid, Tile::Fire, flee_r);
        // By night a fire is for warmth, unless they have seen someone burn.
        let fire_dangerous = tile == Tile::Fire
            || (fire_tile.is_some() && (!night || self.knowledge.lessons().heeds(Lesson::Fire) > 0.0));
        let critical = self.energy < 0.2 || self.hydration < 0.2;
        // Heat hurts only on the fire itself. A hungry person turns back from a
        // fire's ring only when standing on the fire: turning back at the edge of
        // the ring walked them out of it and straight back in, until they starved.
        let hungry = self.energy < 0.42;
        if !critical && fire_dangerous && (tile == Tile::Fire || !hungry) {
            set_thought!("heat dangerous");
            if let Some((fx, fy)) = fire_tile {
                if !night || self.knowledge.lessons().heeds(Lesson::Fire) > 0.0 {
                    let tdx = ix - fx;
                    let tdy = iy - fy;
                    return (self.toward((ix + tdx * 3, iy + tdy * 3), grid), thought);
                }
            }
            return (rng.random_range(0..8), thought);
        }

        // Resume distancing once the food and water searches below are satisfied.
        if self.sickness.infection() > 0.30 && !hungry && self.hydration >= 0.38 {
            let healthy_kin_nearby: Vec<(f32, f32)> = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && o.sickness.infection() < 0.10
                        && o.lineage_id == self.lineage_id
                })
                .filter(|o| (o.x - self.x).abs() + (o.y - self.y).abs() <= 4.0)
                .map(|o| (o.x, o.y))
                .collect();
            if let Some(action) = distancing_step(grid, self, &healthy_kin_nearby) {
                set_thought!("isolating (sick)");
                return (action, thought);
            }
        }

        if let Some(intent) = self.intent {
            let danger_reach = (3.0 + 2.0 * self.traits.fear) as i32;
            let danger_close = self.danger_memory.iter().any(|(&(cx, cy), &v)| {
                v > 0.4 && (cx, cy) != (ix, iy) && (cx - ix).abs() + (cy - iy).abs() < danger_reach
            }) || grid.hazard_at(ix, iy) > 0.60 - self.traits.fear * 0.25;
            let outranked = self.hydration < 0.38
                || self.energy < 0.42
                || danger_close
                || (!free && intent.purpose.is_leisure())
                || (night && !intent.purpose.fits_night())
                || (weather_kind >= 2 && !intent.purpose.fits_storm())
                || self.fear_level > 0.65
                || (self.health < 0.5 && !intent.purpose.fits_storm());
            let pursuit = if outranked {
                Pursuit::Dropped
            } else {
                self.pursue(&intent, grid, tick, true)
            };
            match pursuit {
                Pursuit::Step(action) => {
                    *mind = IntentOp::Keep;
                    set_thought!(if self.shift.is_some() {
                        "walking to my shift"
                    } else {
                        intent.thought
                    });
                    return (action, thought);
                }
                Pursuit::Arrived(Some(action)) => {
                    *mind = if intent.stays {
                        IntentOp::Keep
                    } else {
                        IntentOp::Done
                    };
                    set_thought!(intent.arrival_reason(action));
                    return (action, thought);
                }
                Pursuit::Arrived(None) | Pursuit::Dropped => {
                    *mind = IntentOp::Done;
                }
            }
        }

        let needs_ok = self.hydration > 0.62 && self.energy > 0.50;
        if needs_ok
            && !self.pregnant
            && (self.health < 0.80 || self.sleep_debt > 0.12)
            && !self.near_shelter(grid, buildings)
        {
            if let Some(s) = self
                .find_shelter_tile(grid, buildings, 14)
                .filter(|&s| !self.route.borrow().recently_blocked(s))
            {
                go!(Purpose::Shelter, s, 2, None, "returning to shelter");
            }
        }

        if self.hydration < 0.38 {
            let scan_r = if self.hydration < 0.20 {
                24
            } else if night {
                8
            } else {
                14
            };
            // At the bank: kneel and drink. Wading in for it left people dying of
            // thirst a step from deep water they would not step into.
            // In winter the lake freezes over; they break the ice.
            if let Some(source) = self.drinks_here(grid) {
                set_thought!(at_the_water(source));
                return (9, thought);
            }
            // Open water and frozen water are one source. Looked for as two kinds, the goal flipped
            // from ice to open water at the edge of the search radius and back again on the next step,
            // so people paced between two tiles beside a frozen lake until they died of thirst.
            let open = self.nearest_visible(grid, Tile::Water, scan_r);
            let frozen = self.nearest_visible(grid, Tile::Ice, scan_r);
            let clean = grid.has_foul_water().then(|| self.clean_water(grid)).flatten();
            let nearest = match (open, frozen) {
                _ if clean.is_some() => clean.map(|t| match grid.get(t.0, t.1) {
                    Tile::Water => (t, "moving to water"),
                    Tile::Ice => (t, "heading for the frozen water"),
                    _ => (t, "moving to known water"),
                }),
                (Some(w), Some(i)) => {
                    if i.0.abs_diff(ix) + i.1.abs_diff(iy) < w.0.abs_diff(ix) + w.1.abs_diff(iy) {
                        Some((i, "heading for the frozen water"))
                    } else {
                        Some((w, "moving to water"))
                    }
                }
                (Some(w), None) => Some((w, "moving to water")),
                (None, Some(i)) => Some((i, "heading for the frozen water")),
                (None, None) => None,
            };
            if let Some((v, label)) = nearest {
                set_thought!(label);
                return (self.toward(v, grid), thought);
            }
            let urgency = (0.38 - self.hydration) / 0.38;
            let known = self.known_water(grid, &self.danger_memory, urgency, |t| {
                !self.route.borrow().recently_blocked(t)
            });
            // A cairn is nearer help than water remembered a long way off.
            if let Some(way) = self.cairn_before(known) {
                set_thought!("following the cairns");
                return (self.toward(way, grid), thought);
            }
            if let Some(t) = known {
                set_thought!("moving to known water");
                return (self.toward(t, grid), thought);
            }
            let kin_at_water = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && (o.x - self.x).abs() + (o.y - self.y).abs() <= 14.0
                        && o.lineage_id == self.lineage_id
                })
                .find(|o| matches!(grid.get(o.x as i32, o.y as i32), Tile::Water));
            if let Some(k) = kin_at_water {
                set_thought!("following kin to water");
                return (self.toward((k.x as i32, k.y as i32), grid), thought);
            }
            if let Some(t) = self.find_trail_target(grid, TrailKind::Water, 12) {
                set_thought!("following water trail");
                return (self.toward(t, grid), thought);
            }
            set_thought!("thirsty - searching");
        } else if self.energy < 0.42 {
            let scan_r = if self.energy < 0.20 {
                16
            } else if night {
                6
            } else {
                9
            };
            // Food across water is out of reach for someone this weak: the
            // first step would put them in the water, and being too tired to
            // swim sends them straight back to the bank. They went back and
            // forth like that until they starved. Such food is passed over
            // for the next, and set aside for a while when nothing else is
            // within reach. A crossing already planned along a route still goes
            // ahead: once wading, they keep to it.
            let on_land = !grid.is_wet(tile, ix, iy);
            let rejected: std::cell::RefCell<Vec<(i32, i32)>> = std::cell::RefCell::new(Vec::new());
            let step_dry = |target: (i32, i32)| {
                let planned = {
                    let route = self.route.borrow();
                    route.goal == target && route.steps.len() > route.next
                };
                let action = self.toward(target, grid);
                let (dx, dy) = crate::organism::organism::DIRECTIONS[action % 8];
                let next = (ix + dx, iy + dy);
                let wades = action < 8 && grid.is_wet(grid.get(next.0, next.1), next.0, next.1);
                if on_land && wades && self.energy < 0.55 && !planned {
                    // `toward` may just have planned this very crossing; drop
                    // it, or the next look would take it for one under way.
                    let mut route = self.route.borrow_mut();
                    if route.goal == target {
                        route.steps.clear();
                        route.next = 0;
                    }
                    drop(route);
                    rejected.borrow_mut().push(target);
                    None
                } else {
                    Some(action)
                }
            };
            let open =
                |t: (i32, i32)| !self.route.borrow().recently_blocked(t) && !rejected.borrow().contains(&t);
            let mut choice = None;
            for _ in 0..3 {
                let Some(t) = self.nearest_visible_where(grid, Tile::Food, scan_r, open) else {
                    break;
                };
                if let Some(action) = step_dry(t) {
                    choice = Some(action);
                    break;
                }
            }
            if let Some(action) = choice {
                set_thought!("moving to food");
                return (action, thought);
            }
            // When nearly exhausted, try a nearby root patch before pursuing
            // hearsay or an old trail. Digging still has to succeed normally.
            if self.energy < 0.12
                && self.belongings.food() == 0
                && !self.has_tool("winter_provisions")
                && on_land
                && self.travel.mounted_vehicle().is_none()
            {
                let safe_grass = |x, y| {
                    grid.get(x, y) == Tile::Grass
                        && !grid.is_wet(Tile::Grass, x, y)
                        && grid.hazard_at(x, y) < 0.45
                        && self.danger_memory.get(&(x, y)).copied().unwrap_or_default() < 0.45
                };
                if safe_grass(ix, iy) {
                    set_thought!("digging for roots");
                    return (32, thought);
                }
                // A single cardinal step cannot cut across a blocked corner.
                if let Some(dir) = crate::organism::organism::DIRECTIONS
                    .iter()
                    .position(|&(dx, dy)| {
                        dx.abs() + dy.abs() == 1 && open((ix + dx, iy + dy)) && safe_grass(ix + dx, iy + dy)
                    })
                {
                    set_thought!("looking for roots");
                    return (dir, thought);
                }
            }
            let urgency = (0.42 - self.energy) / 0.42;
            // Each rejected crossing is excluded by `open` on the next try.
            for _ in 0..3 {
                let known = Self::best_remembered_where(
                    &self.food_memory,
                    self.x,
                    self.y,
                    &self.danger_memory,
                    urgency,
                    open,
                );
                let way = self.cairn_before(known).filter(|&way| open(way));
                if let Some(action) = way.and_then(step_dry) {
                    set_thought!("following the cairns");
                    return (action, thought);
                }
                let Some(site) = known else {
                    break;
                };
                if let Some(action) = step_dry(site) {
                    set_thought!("moving to known food");
                    return (action, thought);
                }
            }
            let kin_eating = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && (o.x - self.x).abs() + (o.y - self.y).abs() <= 14.0
                        && o.lineage_id == self.lineage_id
                })
                .map(|o| (o.x as i32, o.y as i32))
                .filter(|&at| matches!(grid.get(at.0, at.1), Tile::Food) && open(at))
                .find_map(step_dry);
            if let Some(action) = kin_eating {
                set_thought!("following kin to food");
                return (action, thought);
            }
            // Eating leaves a strong trail on the emptied patch. Visible food
            // was checked above: only investigate clues beyond that search.
            // Reject before ranking so a spent trail cannot mask a useful one.
            for _ in 0..3 {
                let Some(site) = self.find_trail_target_where(grid, TrailKind::Food, 12, |t| {
                    (t.0 - ix).abs() + (t.1 - iy).abs() > scan_r
                        && open(t)
                        && self.danger_memory.get(&t).copied().unwrap_or_default() < 0.45
                }) else {
                    break;
                };
                if let Some(action) = step_dry(site) {
                    set_thought!("following food trail");
                    return (action, thought);
                }
            }
            // Nothing within reach on dry land: what lay across the water is
            // set aside for a while, so they stop turning back toward it.
            if let Some(&first) = rejected.borrow().first() {
                self.route.borrow_mut().mark_blocked(first);
            }
            // No food in sight, in memory or on a trail. Roots are under any
            // grass: they dig where they stand or walk to the nearest green
            // ground, instead of drifting off to look for ore or stack cairns
            // while they starve.
            set_thought!("hungry - searching");
            if tile == Tile::Grass {
                set_thought!("digging for roots");
                return (32, thought);
            }
            // Grass across the water is as far out of reach as food across it.
            if let Some(action) = self
                .nearest_visible_where(grid, Tile::Grass, 8, open)
                .and_then(step_dry)
            {
                set_thought!("looking for roots");
                return (action, thought);
            }
        }

        let needs_easy = self.hydration > 0.55 && self.energy > 0.50 && self.health > 0.55;
        let dist_home = (self.x - self.home_x).abs() + (self.y - self.home_y).abs();
        let at_home_zone = dist_home < 6.0;
        let in_shelter = self.near_shelter(grid, buildings);

        // Someone mid-journey skips optional chores (wood, saplings) so the
        // trip actually arrives; quick food and water top-ups still happen.
        let journeying = self.journey.as_ref().is_some_and(|journey| {
            tick < journey.expires_at && (journey.target.0 - ix).abs().max((journey.target.1 - iy).abs()) > 2
        });

        // A stint of everyday work (`sim::people::daily_work`): walk out to
        // the spot, then do the work there until the stint ends.
        if let Some(plan) = self
            .work
            .filter(|p| needs_easy && !night && !fire_dangerous && !journeying && tick < p.until)
        {
            // Work is done from dry land: someone who waded in on the way walks out first.
            if plan.at_spot((ix, iy)) && !grid.is_wet(tile, ix, iy) {
                let (action, doing) = plan.action();
                set_thought!(doing);
                return (action, thought);
            }
            if !self.route.borrow().recently_blocked(plan.spot) {
                set_thought!(plan.walking_thought());
                return (self.toward(plan.spot, grid), thought);
            }
        }

        if let Some(place) = duty_place.filter(|&p| {
            needs_easy
                && !fire_dangerous
                && !journeying
                && !(self.belongings.load() > 0 && self.belongings.load_type() != 2)
                && weather_kind < 2
                && self.fear_level < 0.65
                && !self
                    .route
                    .borrow_mut()
                    .settles(p, (p.0 - ix).abs().max((p.1 - iy).abs()), 3)
                && !self.route.borrow().recently_blocked(p)
        }) {
            use crate::sim::people::routine::Activity;
            let label = match activity.map(|(_, a)| a) {
                Some(Activity::School) => "going to school",
                Some(Activity::Gather) => "going to the evening gathering",
                Some(Activity::Festival) => "going to the festival",
                _ => "going to work",
            };
            go!(Purpose::Duty, place, 3, None, label);
        }

        let dusk_in = ticks_until_night(tick);
        let (home_tx, home_ty) = (self.home_x as i32, self.home_y as i32);
        // Even a straight diagonal walk cannot get home before nightfall.
        // Unprovisioned winter travelers look for cover before committing.
        if free
            && !night
            && needs_easy
            && !journeying
            && !fire_dangerous
            && dusk_in <= 60
            && ix.abs_diff(home_tx).max(iy.abs_diff(home_ty)) as u64 > dusk_in
            && dist_home >= NIGHT_HOME_REACH
            && self.belongings.food() == 0
            && !self.has_tool("winter_provisions")
            && crate::sim::people::routine::season_of(tick) == 2
        {
            let radius = dusk_in.min(16) as i32;
            if let Some(site) = self.find_shelter_where(grid, buildings, radius, |(x, y)| {
                !self.route.borrow().recently_blocked((x, y))
                    && self.danger_memory.get(&(x, y)).copied().unwrap_or_default() < 0.45
                    && grid.hazard_at(x, y) < 0.45
                    && !grid.is_wet(grid.get(x, y), x, y)
                    && !(-1..=1).any(|dx| (-1..=1).any(|dy| grid.get(x + dx, y + dy) == Tile::Fire))
            }) {
                if ix.abs_diff(site.0).max(iy.abs_diff(site.1)) <= 1 {
                    *mind = IntentOp::Set(
                        Intent::new(
                            Purpose::Shelter,
                            (ix, iy),
                            site,
                            1,
                            Some(17),
                            "resting under cover before dark",
                            tick,
                        )
                        .staying(dusk_in + ticks_until_dawn(tick + dusk_in)),
                    );
                    set_thought!("resting under cover before dark");
                    return (17, thought);
                }
                stay!(
                    Purpose::Shelter,
                    site,
                    1,
                    17,
                    "taking shelter before dark",
                    dusk_in + ticks_until_dawn(tick + dusk_in)
                );
            }
        }
        if free
            && !night
            && needs_easy
            && !journeying
            && dist_home > 6.0
            && dist_home < 160.0
            && dist_home as u64 + 20 >= dusk_in
            && !self.route.borrow().recently_blocked((home_tx, home_ty))
        {
            stay!(
                Purpose::Home,
                (home_tx, home_ty),
                2,
                17,
                "heading home before dark",
                dusk_in + ticks_until_dawn(tick + dusk_in)
            );
        }

        if needs_easy && !night && !fire_dangerous {
            // A home no route reaches (walled in by other huts or water) is not worth carrying wood toward.
            let home_unreachable = self
                .route
                .borrow()
                .recently_blocked((self.home_x as i32, self.home_y as i32));
            if self.belongings.load() > 0 && self.belongings.load_type() != 2 && !home_unreachable {
                if at_home_zone {
                    let hx = self.home_x as i32;
                    let hy = self.home_y as i32;
                    // Next to home counts: a hut on the home tile can't be
                    // walked onto, which left builders circling it forever.
                    let on_home = (ix - hx).abs() <= 2 && (iy - hy).abs() <= 2;
                    // Nobody packs a shelter standing in the water: a home on
                    // the shore had builders packing in the shallows until they
                    // drowned. Off the water first.
                    if !on_home || grid.is_wet(tile, ix, iy) {
                        set_thought!("building shelter");
                        return (self.toward((hx, hy), grid), thought);
                    }
                    set_thought!("packing shelter");
                    return (17, thought);
                }
                if dist_home < 60.0 {
                    go!(
                        Purpose::Home,
                        (self.home_x as i32, self.home_y as i32),
                        2,
                        None,
                        "carrying wood home"
                    );
                }
            }
            if self.belongings.load() == 0
                && !journeying
                && !in_shelter
                && self.energy > 0.55
                && self.hydration > 0.55
                && rng.random::<f32>() < 0.25 + 0.20 * self.traits.curiosity
            {
                let gather_target = self
                    .nearest_visible(grid, Tile::Grass, 10)
                    .or_else(|| self.nearest_visible(grid, Tile::Food, 10));
                if let Some(t) = gather_target {
                    let on_it = t == (ix, iy);
                    if on_it {
                        set_thought!("gathering wood");
                        return (14, thought);
                    }
                    errand!(Purpose::Wood, t, 0, Some(14), "seeking wood");
                }
            }
            // Someone who saw a death by hunger eats sooner and goes further for it.
            let hunger_wary = self.knowledge.lessons().heeds(Lesson::Hunger);
            if self.energy < 0.78 + 0.12 * hunger_wary && self.energy > 0.42 {
                if let Some(v) = self.nearest_visible(grid, Tile::Food, 8) {
                    let dist = (v.0 - ix).abs() + (v.1 - iy).abs();
                    if dist <= 6 + (2.0 * hunger_wary) as i32 {
                        go!(Purpose::Food, v, 0, Some(8), "topping up food");
                    }
                }
            }
            // And one who saw a death by thirst drinks sooner and goes further for it.
            let thirst_wary = self.knowledge.lessons().heeds(Lesson::Thirst);
            if self.hydration < 0.82 + 0.1 * thirst_wary && self.hydration > 0.45 {
                if let Some(source) = self.drinks_here(grid) {
                    set_thought!(at_the_water(source));
                    return (9, thought);
                }
                let look = 6 + (2.0 * thirst_wary) as i32;
                let clean = |(x, y): (i32, i32)| !grid.looks_foul(x, y);
                if let Some(v) = self.nearest_visible_where(grid, Tile::Water, look, clean) {
                    let dist = (v.0 - ix).abs() + (v.1 - iy).abs();
                    if dist <= 4 + (2.0 * thirst_wary) as i32 {
                        go!(Purpose::Water, v, 1, Some(9), "topping up water");
                    }
                }
            }
            if !journeying {
                let away = |t: (i32, i32)| (t.0 - ix).abs().max((t.1 - iy).abs()) as f32;
                let in_time = |left: f32, t: (i32, i32)| left < away(t) * 1.5 + 30.0;
                let thirsty_in = ((self.hydration - 0.38) / THIRST_PER_TICK).max(0.0);
                let hungry_in = ((self.energy - 0.42) / HUNGER_PER_TICK).max(0.0);
                if self.belongings.water() == 0
                    && self.hydration < 0.75
                    && self.nearest_visible(grid, Tile::Water, 6).is_none()
                {
                    let known = self.known_water(grid, &self.danger_memory, 0.3, |t| {
                        away(t) <= KNOWN_SOURCE_REACH
                            && in_time(thirsty_in, t)
                            && !self.route.borrow().recently_blocked(t)
                    });
                    if let Some(t) = known {
                        go!(
                            Purpose::Water,
                            t,
                            1,
                            Some(9),
                            "setting off for water in good time"
                        );
                    }
                }
                if self.belongings.food() == 0
                    && self.energy < 0.75
                    && self.nearest_visible(grid, Tile::Food, 8).is_none()
                {
                    let known = Self::best_remembered_where(
                        &self.food_memory,
                        self.x,
                        self.y,
                        &self.danger_memory,
                        0.3,
                        |t| away(t) <= KNOWN_SOURCE_REACH && !self.route.borrow().recently_blocked(t),
                    );
                    // A nearby source that can wait should not trigger a longer trip.
                    if let Some(t) = known.filter(|&t| in_time(hungry_in, t)) {
                        go!(Purpose::Food, t, 0, Some(8), "setting off for food in good time");
                    }
                }
            }
            let has_blade = self.knowledge.discoveries().has(Hot::StoneTools)
                || self.knowledge.discoveries().has(Hot::Axe)
                || self.knowledge.discoveries().has(Hot::ToolMaking);
            if has_blade
                && !journeying
                && self.belongings.wood() < 3
                && self.energy > 0.55
                // Someone hurt felling trees leaves the trees alone for a while;
                // someone who likes the work goes more often.
                && !self.skills.dreads(Skill::Woodcutting)
                // A started trip continues; re-rolling every tick made people
                // zig-zag between this and their other targets.
                && (matches!(self.thought.as_str(), "heading to the trees" | "chopping wood")
                    || rng.random::<f32>() < 0.30 + self.skills.feeling(Skill::Woodcutting).max(0.0) * 0.5)
            {
                if tile == Tile::Grass {
                    set_thought!("chopping wood");
                    return (27, thought);
                }
                if let Some(t) = self.nearest_visible(grid, Tile::Grass, 8) {
                    errand!(Purpose::Wood, t, 0, Some(27), "heading to the trees");
                }
            }
            // Stone only comes from quarrying next to rock, and nothing sent
            // people there, so tribes on grassland held no stone and could
            // build nothing but huts. Toolmakers now fetch some. A lineage whose
            // craft or civic project waits on stone sends its people further
            // and more often, and they carry more back.
            let fetching_stone = self.fetch_stone_until > tick;
            if has_blade
                && !journeying
                && self.belongings.stone() < if fetching_stone { 4 } else { 2 }
                && self.energy > 0.55
                // Dread keeps them from the quarry unless the tribe is waiting on stone.
                && (fetching_stone || !self.skills.dreads(Skill::Quarrying))
                // As with the trees, someone who likes the quarry goes more often.
                && (matches!(self.thought.as_str(), "heading to the quarry" | "quarrying stone")
                    || rng.random::<f32>()
                        < if fetching_stone { 0.55 } else { 0.15 }
                            + self.skills.feeling(Skill::Quarrying).max(0.0) * 0.5)
            {
                let rock_adjacent = crate::organism::organism::DIRECTIONS
                    .iter()
                    .any(|&(dx, dy)| matches!(grid.get(ix + dx, iy + dy), Tile::Rock | Tile::Mineral));
                if rock_adjacent {
                    set_thought!("quarrying stone");
                    return (29, thought);
                }
                let reach = if fetching_stone { 28 } else { 14 };
                // A rock no route reaches (over a cliff or water) is no quarry.
                if let Some(t) = self
                    .nearest_visible(grid, Tile::Rock, reach)
                    .filter(|&t| !self.route.borrow().recently_blocked(t))
                {
                    if fetching_stone {
                        go!(Purpose::Stone, t, 1, Some(29), "heading to the quarry");
                    }
                    errand!(Purpose::Stone, t, 1, Some(29), "heading to the quarry");
                }
            }
            if self.knowledge.discoveries().has(Hot::Forestry)
                && !journeying
                && self.belongings.wood() == 0
                && dist_home < 8.0
                && self.energy > 0.50
                && rng.random::<f32>() < 0.08
                && tile == Tile::Grass
            {
                set_thought!("planting a sapling");
                return (30, thought);
            }
        }

        if !self.danger_memory.is_empty() {
            let danger_thresh = (3.0 + 2.0 * self.traits.fear) as i32;
            // Fleeing a danger remembered on the very tile someone stands on
            // aims at that same tile, so they stood still. That froze people
            // in the shallows, where struggling marks the water as dangerous,
            // until they drowned. Flee the nearest danger elsewhere instead.
            if let Some((&(cx, cy), _)) = self
                .danger_memory
                .iter()
                .filter(|(&p, v)| **v > 0.4 && p != (ix, iy))
                .min_by_key(|(&(cx, cy), _)| (cx - ix).abs() + (cy - iy).abs())
            {
                let dist = (cx - ix).abs() + (cy - iy).abs();
                if dist < danger_thresh {
                    set_thought!("avoiding danger");
                    return (
                        self.toward((ix + (ix - cx) * 3, iy + (iy - cy) * 3), grid),
                        thought,
                    );
                }
            }
        }

        {
            let hz = grid.hazard_at(ix, iy);
            let hz_flee_thresh = 0.60 - self.traits.fear * 0.25;
            if hz > hz_flee_thresh {
                set_thought!("cursed land");
                let best = (0..8usize)
                    .min_by_key(|&d| {
                        let (dx, dy) = crate::organism::organism::DIRECTIONS[d];
                        let (nx, ny) = (ix + dx, iy + dy);
                        (grid.hazard_at(nx, ny) * 1000.0) as i32
                    })
                    .unwrap_or_else(|| rng.random_range(0..8));
                return (best, thought);
            }
        }

        if weather_kind >= 2 {
            if !self.near_shelter(grid, buildings) {
                if let Some(v) = self.find_shelter_tile(grid, buildings, 14) {
                    stay!(Purpose::Shelter, v, 1, 17, "sheltering from storm", 60);
                }
            } else {
                // Under cover: stay until the storm passes. Going back to the
                // journey stepped people just out of cover, and the storm
                // walked them straight back in, one tick at a time.
                set_thought!("sheltering from storm");
                return (17, thought);
            }
        }

        if night {
            let ns = self.near_shelter(grid, buildings);
            // The family home comes first at night: a person walks home when it is
            // within reach and rests there, rather than taking any shelter nearby.
            let (hx, hy) = (self.home_x as i32, self.home_y as i32);
            let at_home = (ix - hx).abs() <= 2 && (iy - hy).abs() <= 2;
            if !at_home && dist_home < NIGHT_HOME_REACH && self.hydration > 0.25 && self.energy > 0.2 {
                if free {
                    stay!(
                        Purpose::Home,
                        (hx, hy),
                        2,
                        17,
                        "going home for the night",
                        ticks_until_dawn(tick)
                    );
                } else {
                    set_thought!("going home for the night");
                    return (self.toward((hx, hy), grid), thought);
                }
            }
            if at_home && free && ns && self.sleep_debt <= 0.35 && weather_kind < 2 {
                use crate::sim::actions::family::tell_bedtime_story::{can_listen, can_tell};
                let day = tick / DAY;
                if can_tell(self, day) && nearby_people().any(|child| can_listen(self, child, day)) {
                    set_thought!("telling a bedtime story");
                    return (264, thought);
                }
            }
            if at_home && self.sleep_debt > 0.08 && self.energy > 0.25 && rng.random::<f32>() < 0.65 {
                set_thought!("sleeping at home");
                return (17, thought);
            }
            if ns && self.sleep_debt > 0.08 && self.energy > 0.25 && rng.random::<f32>() < 0.65 {
                set_thought!("resting");
                return (17, thought);
            }
            if !ns && self.hydration > 0.25 {
                if let Some(s) = self.find_shelter_tile(grid, buildings, 16) {
                    if free {
                        stay!(
                            Purpose::Shelter,
                            s,
                            1,
                            17,
                            "finding shelter",
                            ticks_until_dawn(tick)
                        );
                    } else {
                        set_thought!("finding shelter");
                        return (self.toward(s, grid), thought);
                    }
                }
                if let Some(camp) = self.nearest_visible(grid, Tile::Campfire, 12) {
                    if (camp.0 - ix).abs() + (camp.1 - iy).abs() > 2 {
                        errand!(Purpose::Shelter, camp, 2, Some(17), "heading to campfire");
                    }
                }
                let dist_home = (self.x - self.home_x).abs() + (self.y - self.home_y).abs();
                if dist_home > 25.0 && rng.random::<f32>() < 0.03 {
                    set_thought!("heading home");
                    return (
                        self.toward((self.home_x as i32, self.home_y as i32), grid),
                        thought,
                    );
                }
            }
        }

        if self.grief_ticks > 40 && rng.random::<f32>() < 0.45 {
            set_thought!("mourning kin");
            return (17, thought);
        }

        let should_rest = self.health < 0.65
            || self.sleep_debt > 0.30
            || (self.grief_ticks > 0 && self.near_shelter(grid, buildings));
        if should_rest && self.near_shelter(grid, buildings) && rng.random::<f32>() < 0.52 {
            set_thought!("resting");
            return (17, thought);
        }

        // A chosen journey is a short-lived commitment, not a tiny Q-score
        // bonus that loses to every rewarding stationary activity. Survival,
        // shelter and rest above still interrupt it, and nights remain local.
        if !night && needs_easy && !should_rest && self.fear_level < 0.65 {
            if let Some(journey) = &self.journey {
                let distance = (journey.target.0 - ix).abs().max((journey.target.1 - iy).abs());
                if tick < journey.expires_at && distance > 2 {
                    set_thought!(&journey.description);
                    return (self.toward(journey.target, grid), thought);
                }
            }
        }

        if self.age < 900 && self.energy > 0.6 && self.hydration > 0.6 && !night {
            let kin_nearby = nearby_people().any(|o| {
                !std::ptr::eq(o, self)
                    && o.alive
                    && (o.x - self.x).abs() + (o.y - self.y).abs() <= 8.0
                    && o.lineage_id == self.lineage_id
            });
            let play_prob = if kin_nearby { 0.04 } else { 0.015 };
            if rng.random::<f32>() < play_prob * self.traits.curiosity {
                let play_thoughts = [
                    "playing",
                    "chasing",
                    "exploring with curiosity",
                    "bounding around",
                ];
                set_thought!(play_thoughts[rng.random_range(0..play_thoughts.len())]);
                return (rng.random_range(0..8), thought);
            }
        }

        {
            let near_fire = (-3i32..=3)
                .any(|dx| (-3i32..=3).any(|dy| matches!(grid.get(ix + dx, iy + dy), Tile::Campfire)));
            let kin_nearby = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && (o.x - self.x).abs() + (o.y - self.y).abs() <= 6.0
                        && o.lineage_id == self.lineage_id
                })
                .count();
            if near_fire
                && kin_nearby >= 1
                && self.energy > 0.5
                && self.hydration > 0.5
                && rng.random::<f32>() < 0.12 * self.traits.social_tendency
            {
                let roll = rng.random::<f32>();
                if roll < 0.30 {
                    set_thought!("dancing by the fire");
                    return (20, thought);
                } else if roll < 0.55 {
                    set_thought!("singing by the fire");
                    return (21, thought);
                }
                let s = [
                    "socialising by the fire",
                    "warming by the fire",
                    "telling stories",
                    "resting with kin",
                    "tending the fire",
                    "sharing a meal",
                ];
                set_thought!(s[rng.random_range(0..s.len())]);
                return (17, thought);
            }
        }

        if self.energy > 0.82 && needs_ok {
            let hungry_kin_nearby = nearby_people().any(|o| {
                !std::ptr::eq(o, self)
                    && o.alive
                    && o.energy < 0.30
                    && (o.x - self.x).abs() + (o.y - self.y).abs() <= 14.0
                    && o.lineage_id == self.lineage_id
            });
            if hungry_kin_nearby {
                if let Some(f) = self.nearest_visible(grid, Tile::Food, 12) {
                    set_thought!("leading kin to food");
                    return (self.toward(f, grid), thought);
                }
            }
        }

        if self.age < 350 {
            let elder_pos: Option<(i32, i32)> = kin_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && o.lineage_id == self.lineage_id
                        && o.office.is_elder()
                })
                .min_by(|a, b| {
                    let da = (a.x - self.x).abs() + (a.y - self.y).abs();
                    let db = (b.x - self.x).abs() + (b.y - self.y).abs();
                    da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|o| (o.x as i32, o.y as i32));
            if let Some(ep) = elder_pos {
                let dist = (ep.0 - ix).abs() + (ep.1 - iy).abs();
                if dist > 4 && dist < 30 {
                    set_thought!("following elder");
                    return (self.toward(ep, grid), thought);
                }
            }
        }
        if needs_easy && self.age > 600 && rng.random::<f32>() < 0.025 {
            let mut sum_x = 0.0f32;
            let mut sum_y = 0.0f32;
            let mut n = 0usize;
            let mut nearest = f32::INFINITY;
            for o in kin_people() {
                if std::ptr::eq(o, self) || !o.alive || o.lineage_id != self.lineage_id {
                    continue;
                }
                let d = (o.x - self.x).abs() + (o.y - self.y).abs();
                if d < nearest {
                    nearest = d
                }
                sum_x += o.x;
                sum_y += o.y;
                n += 1;
            }
            if n > 0 && nearest > 45.0 && nearest.is_finite() {
                let cx_kin = (sum_x / n as f32) as i32;
                let cy_kin = (sum_y / n as f32) as i32;
                go!(Purpose::Company, (cx_kin, cy_kin), 6, None, "rejoining the tribe");
            }
        }

        if let Some(ref aid) = self.attracted_to {
            // Someone across water or walls: no way there, so no pull toward them.
            let target = alive_with_id(aid)
                .map(|o| (o.x as i32, o.y as i32))
                .filter(|&tp| !self.route.borrow().recently_blocked(tp));
            if let Some(tp) = target {
                let dist = (tp.0 - ix).abs() + (tp.1 - iy).abs();
                // Hysteresis: set out only from a little way off, then keep
                // going until close. A single threshold had people step in,
                // drift out past it, and turn back every few ticks.
                let start = if self.thought == "drawn to someone" { 2 } else { 6 };
                if dist > start && dist < 60 {
                    errand!(Purpose::Company, tp, 2, None, "drawn to someone");
                }
            }
        }

        if let Some(ref pid) = self.partner_id {
            if needs_ok && self.fear_level < 0.5 {
                let partner = alive_with_id(pid).map(|o| (o.x as i32, o.y as i32));
                if let Some(pp) = partner.filter(|&pp| !self.route.borrow().recently_blocked(pp)) {
                    let dist = (pp.0 - ix).abs() + (pp.1 - iy).abs();
                    let walking = self.thought == "walking with partner";
                    if dist > if walking { 2 } else { 6 }
                        && dist < 40
                        && (walking || rng.random::<f32>() < 0.30)
                    {
                        errand!(Purpose::Company, pp, 2, None, "walking with partner");
                    }
                }
            }
        }

        if !self.friends.is_empty()
            && needs_ok
            && self.fear_level < 0.4
            && self.loneliness > 0.40
            && rng.random::<f32>() < 0.20
        {
            let mut friend_idx: Vec<usize> = Vec::new();
            if let Some(p) = people {
                friend_idx.extend(self.friends.keys().filter_map(|id| p.alive_with_id(id)));
                friend_idx.sort_unstable();
            }
            let friends_listed = people.is_some();
            let friend_pos: Option<(i32, i32)> = friend_idx
                .iter()
                .map(|&i| &organisms[i])
                .chain(
                    organisms
                        .iter()
                        .take(if friends_listed { 0 } else { organisms.len() }),
                )
                .filter(|o| !std::ptr::eq(*o, self) && o.alive && self.friends.contains_key(o.id.as_str()))
                .map(|o| {
                    let d = ((o.x - self.x).abs() + (o.y - self.y).abs()) as i32;
                    (o.x as i32, o.y as i32, d)
                })
                .filter(|&(_, _, d)| d > 4 && d < 60)
                .min_by_key(|&(_, _, d)| d)
                .map(|(x, y, _)| (x, y));
            if let Some(tp) = friend_pos {
                errand!(Purpose::Company, tp, 3, None, "visiting a friend");
            }
        }

        if self.loneliness > 0.60
            && needs_ok
            && self.fear_level < 0.5
            && self.wander_target.is_none()
            && rng.random::<f32>() < 0.35
        {
            let kin_pos: Option<(i32, i32)> = kin_people()
                .filter(|o| !std::ptr::eq(*o, self) && o.alive && o.lineage_id == self.lineage_id)
                .map(|o| {
                    let d = ((o.x - self.x).abs() + (o.y - self.y).abs()) as i32;
                    (o.x as i32, o.y as i32, d)
                })
                .filter(|&(_, _, d)| d > 5 && d < 100)
                .min_by_key(|&(_, _, d)| d)
                .map(|(x, y, _)| (x, y));
            if let Some(tp) = kin_pos {
                errand!(Purpose::Company, tp, 4, None, "seeking kin");
            }
            if self.traits.social_tendency > 0.4 {
                let social_pos: Option<(i32, i32)> = organisms
                    .iter()
                    .filter(|o| !std::ptr::eq(*o, self) && o.alive)
                    .filter(|o| self.attitude_toward(&o.lineage_id) >= -0.1)
                    .map(|o| {
                        let d = ((o.x - self.x).abs() + (o.y - self.y).abs()) as i32;
                        (o.x as i32, o.y as i32, d)
                    })
                    .filter(|&(_, _, d)| d > 5 && d < 70)
                    .min_by_key(|&(_, _, d)| d)
                    .map(|(x, y, _)| (x, y));
                if let Some(tp) = social_pos {
                    errand!(Purpose::Company, tp, 4, None, "seeking company");
                }
            }
        }

        if self.pregnant && !self.near_shelter(grid, buildings) && self.energy > 0.3 {
            if let Some(s) = self.find_shelter_tile(grid, buildings, 18) {
                go!(Purpose::Shelter, s, 1, Some(17), "nesting");
            }
        }
        if self.pregnant && rng.random::<f32>() < 0.08 {
            set_thought!("expecting");
        }

        if self.traits.social_tendency > 0.5
            && self.energy > 0.55
            && self.hydration > 0.55
            && rng.random::<f32>() < self.traits.social_tendency * 0.06
        {
            if let Some(t) = self.find_trail_target(grid, TrailKind::Path, 14) {
                let dist = (t.0 - ix).abs() + (t.1 - iy).abs();
                if dist > 5 {
                    errand!(Purpose::Roam, t, 1, None, "following migration path");
                }
            }
        }

        if tick >= self.directive_until
            && self.energy > 0.45
            && self.hydration > 0.45
            && self.wander_target.is_none()
        {
            let dist_home = (self.x - self.home_x).abs() + (self.y - self.home_y).abs();
            let pull_prob = if dist_home > 200.0 {
                0.0015
            } else if dist_home > 100.0 {
                0.0006
            } else if dist_home > 50.0 {
                0.0002
            } else {
                0.0
            };
            if pull_prob > 0.0 && rng.random::<f32>() < pull_prob {
                set_thought!("heading home");
                return (
                    self.toward((self.home_x as i32, self.home_y as i32), grid),
                    thought,
                );
            }
        }

        {
            if self.hydration < 0.45 && tile == Tile::Sand {
                set_thought!("digging for water");
                return (18, thought);
            }
            if self.energy < 0.50
                && tile == Tile::Grass
                && self.nearest_visible(grid, Tile::Food, 8).is_none()
                && rng.random::<f32>() < 0.30
            {
                set_thought!("foraging the brush");
                return (19, thought);
            }
            if self.boredom > 0.55
                && needs_ok
                && self.near_shelter(grid, buildings)
                && rng.random::<f32>() < 0.25
            {
                set_thought!("taking a quiet moment");
                return (22, thought);
            }
            if self.traits.curiosity > 0.6
                && needs_ok
                && !night
                && rng.random::<f32>() < 0.05 * self.traits.curiosity
            {
                set_thought!("surveying the land");
                return (24, thought);
            }
            if needs_ok
                && self.comfort > 0.5
                && (self.x - self.home_x).abs() + (self.y - self.home_y).abs() < 10.0
                && rng.random::<f32>() < 0.04
            {
                set_thought!("marking the homeland");
                return (25, thought);
            }

            let kin_nearby_n = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && (o.x - self.x).abs() + (o.y - self.y).abs() <= 6.0
                        && o.lineage_id == self.lineage_id
                })
                .count();

            let fire_adj =
                self.belongings.water() > 0 && crate::sim::actions::cooking::safe_hearth(grid, ix, iy);

            if self.hydration <= 0.82 && fire_adj && rng.random::<f32>() < 0.18 {
                set_thought!("boiling water clean");
                return (141, thought);
            }

            if crate::sim::actions::cooking::stockpile_food::destination(self, buildings).is_some()
                && rng.random::<f32>() < 0.06
            {
                set_thought!("putting spare food in the granary");
                return (146, thought);
            }

            if self.energy > 0.7
                && crate::sim::actions::cooking::share_meal::can_host(self, tick)
                && nearby_people().any(|o| crate::sim::actions::cooking::share_meal::guest(self, o))
                && rng.random::<f32>() < 0.08
            {
                set_thought!("sharing a meal");
                return (147, thought);
            }

            if self.belongings.water() > 1
                && self.has_tool("dried_herbs")
                && self.hydration <= 0.82
                && fire_adj
                && self.energy > 0.55
                && self.boredom > 0.40
                && rng.random::<f32>() < 0.05
            {
                set_thought!("brewing tea");
                return (148, thought);
            }

            let has_blade = self.knowledge.discoveries().has(Hot::Knife)
                || self.knowledge.discoveries().has(Hot::Axe)
                || self.knowledge.discoveries().has(Hot::Spear);
            if has_blade
                && self.boredom > 0.50
                && self.near_shelter(grid, buildings)
                && rng.random::<f32>() < 0.04
            {
                set_thought!("sharpening a blade");
                return (157, thought);
            }

            if self.hydration < 0.30 && tile == Tile::Sand && rng.random::<f32>() < 0.10 {
                set_thought!("digging deeper");
                return (166, thought);
            }

            let kin_afraid = nearby_people()
                .filter(|o| {
                    !std::ptr::eq(*o, self)
                        && o.alive
                        && o.fear_level > 0.55
                        && (o.x - self.x).abs() + (o.y - self.y).abs() <= 8.0
                        && o.lineage_id == self.lineage_id
                })
                .count();
            if kin_afraid >= 1 && self.belongings.wood() > 0 && rng.random::<f32>() < 0.10 {
                set_thought!("lighting a signal fire");
                return (179, thought);
            }

            let far_from_home = (self.x - self.home_x).abs() + (self.y - self.home_y).abs() > 40.0;
            if far_from_home && self.belongings.stone() > 0 && rng.random::<f32>() < 0.05 {
                set_thought!("stacking a cairn");
                return (216, thought);
            }

            if self.comfort > 0.55
                && self.nearest_visible(grid, Tile::Water, 2).is_some()
                && rng.random::<f32>() < 0.05
            {
                set_thought!("sitting by the water");
                return (225, thought);
            }

            if night && kin_nearby_n >= 1 && rng.random::<f32>() < 0.04 {
                set_thought!("howling at the moon");
                return (223, thought);
            }

            if self.energy > 0.5
                && nearby_people().any(|o| {
                    crate::sim::actions::self_care::play_with_kids::playmate(self, o, tick).is_some()
                })
                && rng.random::<f32>() < 0.06
            {
                set_thought!("playing with the kids");
                return (224, thought);
            }

            if self.office.is_elder()
                && kin_nearby_n >= 1
                && self.comfort > 0.55
                && rng.random::<f32>() < 0.06
            {
                set_thought!("reciting a proverb");
                return (135, thought);
            }

            if self.office.is_elder()
                && kin_nearby_n == 0
                && self.sleep_debt > 0.20
                && self.comfort > 0.40
                && rng.random::<f32>() < 0.05
            {
                set_thought!("on a vision quest");
                return (205, thought);
            }

            if matches!(tile, Tile::Food) && self.comfort > 0.50 && rng.random::<f32>() < 0.04 {
                set_thought!("blessing the field");
                return (210, thought);
            }

            if self.sleep_debt > 0.35 && self.near_shelter(grid, buildings) && rng.random::<f32>() < 0.12 {
                set_thought!("taking a nap");
                return (221, thought);
            }
        }

        let context_pool = context_actions(
            available,
            self.energy,
            self.hydration,
            self.health,
            self.sleep_debt,
        );
        let decision_pool = context_pool.as_deref().unwrap_or(available);
        // Work that cannot be done where they stand is not chosen: mining or
        // quarrying with no rock beside them, fishing with no water near,
        // digging roots off the grass. Before, a good share of everyone's day
        // went on "looking for ore" and "looking for water to fish" in open
        // country, learning nothing and gathering nothing.
        let rock_beside = crate::organism::organism::DIRECTIONS
            .iter()
            .any(|&(dx, dy)| matches!(grid.get(ix + dx, iy + dy), Tile::Rock | Tile::Mineral));
        let water_near =
            (-2i32..=2).any(|dx| (-2i32..=2).any(|dy| grid.get(ix + dx, iy + dy) == Tile::Water));
        let shuns_the_water = grid.has_foul_water()
            && grid.drink_at(ix, iy).is_some_and(|(x, y)| grid.looks_foul(x, y))
            && self.drinks_here(grid).is_none();
        let workable = |a: usize| match a {
            9 => !shuns_the_water,
            26 | 29 => rock_beside,
            28 => water_near,
            32 => tile == Tile::Grass,
            _ => true,
        };
        let q_row = self.q_table.get(cached_perception);
        let general_row = generalization_key(cached_perception).and_then(|key| self.q_table.get(&key));
        let custom_row = crate::sim::adapters::tribes::custom_for(customs, cached_perception);
        let active_directive = if tick < self.directive_until {
            self.directive.as_str()
        } else {
            ""
        };
        let directive = Directive::parse(active_directive);

        let age_decay = 1.0 / (1.0 + self.age as f32 / 2000.0);
        let need = crate::organism::insight::When::of(cached_perception);
        let insight = need.map_or_else(crate::organism::insight::Leanings::none, |n| {
            self.insights.leanings(n)
        });
        // What they believe about work at this hour and in this weather, lightly: it is one choice, not a day's work.
        let now = crate::sim::knowledge::world_ways::circumstances(tick, matches!(weather_kind, 1 | 2), "");
        let timing = Skill::ALL.map(|s| self.insights.work_pull(s, &now) * TIMING_LEAN);
        let timely = |a: usize| Skill::of_action(a).map_or(0.0, |s| timing[s as usize]);
        // Someone who knows what helps has less reason to try things at random.
        let sure = need.is_some_and(|n| self.insights.knows_what_helps(n));
        let eff_eps = (epsilon * (0.5 + self.traits.curiosity) * age_decay * if sure { 0.6 } else { 1.0 })
            .clamp(0.02, 0.80);
        if rng.random::<f32>() < eff_eps {
            if rng.random::<f32>() < 0.10 {
                if let Some(p) = self.find_trail_target(grid, TrailKind::Path, 5) {
                    return (self.toward(p, grid), thought);
                }
            }
            let explore_thought = if night {
                let opts = [
                    "watching the stars",
                    "listening to the dark",
                    "patrolling at night",
                    "restless",
                ];
                opts[rng.random_range(0..opts.len())]
            } else if self.traits.curiosity > 0.65 {
                let opts = [
                    "scouting ahead",
                    "investigating",
                    "searching for something new",
                    "following a scent",
                    "pushing further out",
                ];
                opts[rng.random_range(0..opts.len())]
            } else {
                let opts = [
                    "foraging",
                    "wandering",
                    "looking around",
                    "exploring",
                    "checking the area",
                    "roaming",
                ];
                opts[rng.random_range(0..opts.len())]
            };
            set_thought!(explore_thought);
            // prev_x is reset after everyone moves, so it always equals x
            // here; the smoothed velocity is the real last direction.
            let sign = |v: f32| {
                if v > 0.3 {
                    1
                } else if v < -0.3 {
                    -1
                } else {
                    0
                }
            };
            let last_dx = sign(self.vx_smooth);
            let last_dy = sign(self.vy_smooth);
            if (last_dx != 0 || last_dy != 0) && rng.random::<f32>() < 0.75 {
                let target = (ix + last_dx * 5, iy + last_dy * 5);
                if free && !night && needs_easy {
                    let far = (
                        (ix + last_dx * 9).clamp(2, crate::world::grid::WIDTH as i32 - 3),
                        (iy + last_dy * 9).clamp(2, crate::world::grid::HEIGHT as i32 - 3),
                    );
                    if grid.get(far.0, far.1).walkable() && !grid.is_wet(grid.get(far.0, far.1), far.0, far.1)
                    {
                        go!(Purpose::Roam, far, 1, None, explore_thought);
                    }
                }
                return (self.toward(target, grid), thought);
            }
            let on_food = tile == Tile::Food;
            let on_water = tile == Tile::Water;
            let filtered: Vec<usize> = decision_pool
                .iter()
                .copied()
                .filter(|&a| match a {
                    8 => on_food,
                    9 => on_water && !shuns_the_water,
                    15 => self.belongings.load() > 0 && self.belongings.load_type() != 2,
                    14 => self.belongings.load() == 0,
                    // Trying things out never means going back to work that hurt them.
                    _ => {
                        workable(a)
                            && insight.of(a) >= 0.0
                            && timely(a) >= 0.0
                            && !Skill::of_action(a).is_some_and(|s| self.skills.dreads(s))
                    }
                })
                .collect();
            // Nothing in the pool can be done here: they walk on instead of
            // trying what cannot work.
            const STEPS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
            let pool: &[usize] = if !filtered.is_empty() {
                &filtered
            } else if decision_pool.iter().any(|&a| !workable(a)) {
                &STEPS
            } else {
                decision_pool
            };
            // Guidance should shape experimentation as well as exploitation.
            // Previously epsilon exploration ignored the player's strategy,
            // making guided lineages look unresponsive exactly while they
            // were trying new behavior.
            let directed: Vec<usize> = if active_directive.is_empty() {
                Vec::new()
            } else {
                pool.iter()
                    .copied()
                    .filter(|&action| directive.is_some_and(|d| d.aligns(action)))
                    .collect()
            };
            let guided_pool: &[usize] = if directed.is_empty() { pool } else { &directed };

            // Curious organisms prefer choices they have not tried in this
            // situation. The fallback stays seeded and random, so worlds
            // remain deterministic without converging on numeric action IDs.
            let untried: Vec<usize> = guided_pool
                .iter()
                .copied()
                .filter(|&action| {
                    !q_row.is_some_and(|row| row.iter().any(|&(known, _)| known as usize == action))
                })
                .collect();
            let seek_novelty = !untried.is_empty()
                && rng.random::<f32>() < (0.25 + self.traits.curiosity * 0.65).clamp(0.25, 0.90);
            let exploration_pool: &[usize] = if seek_novelty { &untried } else { guided_pool };
            let pick = if exploration_pool.is_empty() {
                rng.random_range(0..N_ACTIONS)
            } else {
                exploration_pool[rng.random_range(0..exploration_pool.len())]
            };
            if pick < 8 && free && !night && needs_easy {
                if let Some(far) = self.stroll_target(pick, grid) {
                    go!(Purpose::Roam, far, 1, None, explore_thought);
                }
            }
            return (pick, thought);
        }

        // At night (or pregnant) near shelter, stay put. Following the wander
        // target out of shelter range, then being sent back by "finding
        // shelter", was the largest source of back-and-forth steps.
        let settled = (night || self.pregnant) && self.has_shelter_within(grid, buildings, 3);
        let active_wander_action = self.wander_target.filter(|_| !settled).and_then(|wt| {
            let dist = (wt.0 - ix).abs() + (wt.1 - iy).abs();
            if dist > 4 && self.energy > 0.20 && self.hydration > 0.20 {
                Some(self.toward(wt, grid))
            } else {
                None
            }
        });
        let has_directive = !active_directive.is_empty();
        let novelty_seed = 0.006 + self.traits.curiosity.clamp(0.0, 1.0) * 0.012;
        // The learned values of this state, spread over a table indexed by action
        // id. The table is kept between decisions and only the entries this state
        // set are cleared again, instead of zeroing 30 KB for every choice.
        let (best_avail, _) = QVALUES.with_borrow_mut(|scratch| {
            let (dense, seen) = scratch.tables();
            if let Some(r) = custom_row {
                for &(a, v) in r.iter() {
                    let ai = a as usize;
                    if ai < ACTION_ID_SPACE {
                        dense[ai] = transferred_action_score(v, novelty_seed);
                        seen[ai] = true;
                    }
                }
            }
            if let Some(r) = general_row {
                for &(a, v) in r.iter() {
                    let ai = a as usize;
                    if ai < ACTION_ID_SPACE {
                        dense[ai] = transferred_action_score(v, novelty_seed);
                        seen[ai] = true;
                    }
                }
            }
            if let Some(r) = q_row {
                for &(a, v) in r.iter() {
                    let ai = a as usize;
                    if ai < ACTION_ID_SPACE {
                        dense[ai] = v;
                        seen[ai] = true;
                    }
                }
            }
            let lookup = |a: usize| -> f32 {
                let (v, tried) = if a < ACTION_ID_SPACE {
                    (dense[a], seen[a])
                } else {
                    (
                        q_row
                            .and_then(|r| r.iter().find(|&&(id, _)| id as usize == a))
                            .map(|&(_, v)| v)
                            .or_else(|| {
                                general_row
                                    .and_then(|r| r.iter().find(|&&(id, _)| id as usize == a))
                                    .or_else(|| {
                                        custom_row.and_then(|r| r.iter().find(|&&(id, _)| id as usize == a))
                                    })
                                    .map(|&(_, v)| transferred_action_score(v, novelty_seed))
                            })
                            .unwrap_or(0.0),
                        q_row.is_some_and(|r| r.iter().any(|&(known, _)| known as usize == a))
                            || general_row.is_some_and(|r| r.iter().any(|&(known, _)| known as usize == a))
                            || custom_row.is_some_and(|r| r.iter().any(|&(known, _)| known as usize == a)),
                    )
                };
                let learned = if tried { v } else { novelty_seed };
                let directed = if has_directive {
                    directive_action_boost(directive, a)
                } else {
                    0.0
                };
                if !workable(a) {
                    return f32::NEG_INFINITY;
                }
                learned
                    + directed
                    + preferred_action_boost(active_wander_action, a)
                    + self.skills.pull(a)
                    + insight.of(a)
                    + timely(a)
            };
            let mut best_avail: Option<usize> = None;
            let mut best_score = f32::NEG_INFINITY;
            let mut equal_best_seen = 0u32;
            for &a in decision_pool {
                // Work that cannot be done here is never the pick, even when nothing else is on offer.
                if !workable(a) {
                    continue;
                }
                let s = lookup(a);
                if best_avail.is_none() || s > best_score + f32::EPSILON {
                    best_score = s;
                    best_avail = Some(a);
                    equal_best_seen = 1;
                } else if (s - best_score).abs() <= f32::EPSILON {
                    // Reservoir-sample exact ties. Previously `>=` always chose
                    // the final (usually highest-ID) action, so large generated
                    // families looked diverse on paper but converged on one
                    // deterministic tail action. The simulation RNG remains
                    // seeded, preserving reproducible worlds while allowing
                    // different organisms/ticks to make different tied choices.
                    equal_best_seen += 1;
                    if rng.random_range(0..equal_best_seen) == 0 {
                        best_avail = Some(a);
                    }
                }
            }
            if let Some(r) = q_row {
                for &(a, _) in r.iter() {
                    let ai = a as usize;
                    if ai < ACTION_ID_SPACE {
                        dense[ai] = 0.0;
                        seen[ai] = false;
                    }
                }
            }
            for r in [general_row, custom_row].into_iter().flatten() {
                for &(a, _) in r.iter() {
                    let ai = a as usize;
                    if ai < ACTION_ID_SPACE {
                        dense[ai] = 0.0;
                        seen[ai] = false;
                    }
                }
            }
            (best_avail, best_score)
        });
        // Commit to the best available action even when best_val ≤ 0.
        // The previous gate (`if best_val > 0.0`) silently fell through
        // to a uniform-random pick whenever every learned Q was negative,
        // so the agent kept re-trying punished actions instead of
        // settling on the least-bad. Greedy-on-best is the right policy
        // here; exploration is already gated by `eff_eps` upstream.
        if let Some(best_idx) = best_avail {
            if active_wander_action == Some(best_idx) && thought.is_none() {
                set_thought!("wandering");
            }
            if best_idx < 8 && free && !settled && needs_easy {
                if let Some(far) = self.stroll_target(best_idx, grid) {
                    let label = if active_wander_action == Some(best_idx) {
                        "wandering"
                    } else {
                        "taking a walk"
                    };
                    go!(Purpose::Roam, far, 1, None, label);
                }
            }
            return (best_idx, thought);
        }
        // Nothing on offer can be done here: they walk on.
        const STEPS: [usize; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
        let pool = if decision_pool.is_empty() {
            &[][..]
        } else if decision_pool.iter().any(|&a| workable(a)) {
            decision_pool
        } else {
            &STEPS
        };
        let pick = if pool.is_empty() {
            rng.random_range(0..N_ACTIONS)
        } else {
            pool[rng.random_range(0..pool.len())]
        };
        (pick, thought)
    }
}
