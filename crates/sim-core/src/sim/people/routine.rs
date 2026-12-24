use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::config::SEASON_LENGTH;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::simulation::Simulation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activity {
    Sleep,
    Work,
    Meal,
    Gather,
    Festival,
    School,
    Play,
    Sit,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Group {
    Infant,
    Child,
    Worker,
    Elder,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Routine {
    pub day: u64,
    pub group: Group,
    pub season: u8,
    pub home: (i32, i32),
    pub play: (i32, i32),
    pub workshop: Option<(i32, i32)>,
    pub work_spot: Option<(i32, i32)>,
    pub gather: Option<(i32, i32)>,
    pub school: Option<(i32, i32)>,
    pub festival: Option<(i32, i32)>,
    pub centre: Option<(i32, i32)>,
    pub water: Option<(i32, i32)>,
}

pub fn season_of(tick: u64) -> u8 {
    ((tick / SEASON_LENGTH) % 4) as u8
}

const HARVEST: u8 = 1;
const WINTER: u8 = 2;
const PLANTING: u8 = 3;

const AT_PLACE: i32 = 2;
const WORK_REACH: i32 = 26;
const PLAY_OUT: i32 = 6;
const IN_CROWD: i32 = 3;
pub(crate) const SIP: f32 = 0.7;
pub(crate) use crate::organism::thirst::THIRSTY as FETCH_WATER;
use crate::organism::thirst::{WATER_LOOK, WATER_WALK};
const WATER_HOME_REACH: i32 = 40;
const GAME_LASTS: u64 = 6;
const RING: [(i32, i32); 8] = [
    (4, 0),
    (3, 3),
    (0, 4),
    (-3, 3),
    (-4, 0),
    (-3, -3),
    (0, -4),
    (3, -3),
];
const GAME_GROUND: i32 = 5;
const PLAYGROUND_REACH: i32 = 18;
const TURN_LASTS: u64 = 150;
const SQUARE: i32 = 4;
const ROUND_LASTS: u64 = 40;
const VILLAGE: i32 = 7;
const GAMES: [&str; 4] = [
    "playing tag",
    "racing the others",
    "playing hide and seek",
    "chasing a hoop",
];

fn mix(a: u64, b: u64, c: u64) -> u64 {
    let mut h = a
        .wrapping_mul(0x9E37_79B9_7F4A_7C15)
        .wrapping_add(b.wrapping_mul(0xC2B2_AE3D_27D4_EB4F))
        .wrapping_add(c.wrapping_mul(0x1656_67B1_9E37_79F9));
    h ^= h >> 29;
    h = h.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h ^ (h >> 32)
}

fn within(h: u64, range: i32) -> i32 {
    (h % (2 * range as u64 + 1)) as i32 - range
}

const WORKDAY: (u64, u64, u64, u64) = (60, 270, 330, 420);
pub(crate) const SCHOOL_START: u64 = WORKDAY.0;
pub(crate) fn lunch_break(phase: u64) -> bool {
    (WORKDAY.1..WORKDAY.2).contains(&phase)
}

const EVENING: (u64, u64) = (420, 510);

impl Routine {
    pub fn activity_at(&self, phase: u64) -> Activity {
        let (start, meal, meal_end, end) = WORKDAY;
        let evening = if self.festival.is_some() {
            Activity::Festival
        } else {
            Activity::Gather
        };
        match self.group {
            Group::Infant => Activity::Sleep,
            Group::Worker => match phase {
                p if p < start => Activity::Sleep,
                p if p < meal => Activity::Work,
                p if p < meal_end => Activity::Meal,
                p if p < end => Activity::Work,
                p if p < EVENING.1 => evening,
                _ => Activity::Sleep,
            },
            Group::Child => match phase {
                p if p < start => Activity::Sleep,
                p if lunch_break(p) => Activity::Meal,
                p if p < 360 && self.school.is_some() => Activity::School,
                p if p < EVENING.0 => Activity::Play,
                p if p < 480 => evening,
                _ => Activity::Sleep,
            },
            Group::Elder => match phase {
                p if p < start + 30 => Activity::Sleep,
                p if p < meal => Activity::Sit,
                p if p < meal_end => Activity::Meal,
                p if p < EVENING.0 => Activity::Sit,
                p if p < EVENING.1 => evening,
                _ => Activity::Sleep,
            },
        }
    }

    pub fn place_of(&self, activity: Activity) -> Option<(i32, i32)> {
        match activity {
            Activity::Sleep => Some(self.home),
            Activity::Meal => None,
            Activity::Play => Some(self.play),
            Activity::Work => self.workshop.or(self.work_spot),
            Activity::Gather => self.gather.or(self.centre),
            Activity::Festival => self.festival.or(self.gather).or(self.centre),
            Activity::School => self.school,
            Activity::Sit => self.centre.or(self.gather).or(Some(self.home)),
        }
    }
}

impl crate::organism::organism::Organism {
    pub fn work_in_hand(&self) -> Option<usize> {
        use crate::organism::organism::Carried;
        let action = usize::from(self.last_action?);
        let pointless = match action {
            27 => self.room_for(Carried::Wood) == 0,
            26 => self.room_for(Carried::Stone) == 0,
            _ => {
                action < 8
                    || matches!(action, 10 | 11 | 17 | 21)
                    || crate::sim::actions::once_per_decision(action)
            }
        };
        (!pointless).then_some(action)
    }

    pub fn has_no_work(&self, activity: Activity) -> bool {
        activity == Activity::Work
            && self.work.is_none()
            && self.work_in_hand().is_none()
            && self
                .routine
                .is_some_and(|r| r.group == Group::Worker && r.workshop.is_none())
    }

    pub fn post(&self, activity: Activity) -> Option<((i32, i32), i32)> {
        let r = self.routine.as_ref()?;
        if r.group == Group::Child && matches!(activity, Activity::Gather | Activity::Festival) {
            let here = (self.x as i32, self.y as i32);
            let festival = r.festival.filter(|_| activity == Activity::Festival);
            let local = [festival, r.gather, r.centre].into_iter().flatten().find(|&p| {
                chebyshev(r.home, p) <= PLAYGROUND_REACH
                    && chebyshev(here, p) <= PLAYGROUND_REACH
                    && !self.route.borrow().recently_blocked(p)
            });
            return Some(local.map_or((r.home, AT_PLACE), |p| (p, IN_CROWD)));
        }
        if activity == Activity::Work
            && r.season == WINTER
            && self.work.is_none()
            && r.workshop
                .is_some_and(|p| !super::working_day::winter_commute(self, p))
        {
            return None;
        }
        if self.has_no_work(activity) {
            let ground = [r.centre, r.gather]
                .into_iter()
                .flatten()
                .find(|&p| chebyshev(r.home, p) <= PLAYGROUND_REACH)
                .unwrap_or(r.home);
            return Some((ground, VILLAGE + 1));
        }
        let reach = match activity {
            Activity::Gather | Activity::Festival | Activity::Play => IN_CROWD,
            Activity::Sit => SQUARE + 2,
            _ => AT_PLACE,
        };
        r.place_of(activity).map(|place| (place, reach))
    }
}

pub(crate) struct RoutineStep {
    pub action: usize,
    pub thought: Option<&'static str>,
}

fn setting_out(activity: Activity) -> &'static str {
    match activity {
        Activity::Sleep => "going home for the night",
        Activity::Work => "going to work",
        Activity::Meal => "taking the midday meal",
        Activity::Gather => "going to the evening gathering",
        Activity::Festival => "going to the festival",
        Activity::School => "going to school",
        Activity::Play => "playing near home",
        Activity::Sit => "going to sit at the town centre",
    }
}

fn group_of(stage: AgeStage) -> Group {
    match stage {
        AgeStage::Infant => Group::Infant,
        AgeStage::Child => Group::Child,
        AgeStage::Teen | AgeStage::Adult => Group::Worker,
        AgeStage::Elder => Group::Elder,
    }
}

impl Simulation {
    pub(crate) fn keep_routine(&mut self, idx: usize) {
        let tick = self.tick_count;
        let day = tick / DAY_LENGTH;
        let phase = tick % DAY_LENGTH;
        let stale = self.organisms[idx].routine.is_none_or(|r| r.day != day);
        let outlawed = self.stop_barred_work(idx);
        if !outlawed && (!stale || (self.organisms[idx].routine.is_some() && phase < idx as u64 % 60)) {
            return;
        }
        let routine = self.plan_routine(idx, day);
        self.organisms[idx].routine = Some(routine);
    }

    fn plan_routine(&self, idx: usize, day: u64) -> Routine {
        let o = &self.organisms[idx];
        let home = (o.home_x as i32, o.home_y as i32);
        let group = if self.barred_from_work(o) {
            Group::Child
        } else {
            group_of(o.age_stage())
        };
        let tribe = o.lineage_id;
        let lineage = tribe.as_str();
        let jitter = |salt: u64, range: i32| spread(idx, day, salt, range);
        let around = |p: (i32, i32), salt: u64, range: i32| {
            let q = (p.0 + jitter(salt, range), p.1 + jitter(salt + 1, range));
            if self.is_good_land_target(q.0, q.1) {
                q
            } else {
                p
            }
        };
        let workshop = match (group, o.specialty.as_deref()) {
            (Group::Worker, Some(trade)) => {
                self.workplace_for(lineage, trade, home).map(|p| around(p, 11, 1))
            }
            _ => None,
        };
        let play = {
            let (dx, dy) = (jitter(19, PLAY_OUT), jitter(20, PLAY_OUT));
            let out = |d: i32| if d >= 0 { d + PLAY_OUT } else { d - PLAY_OUT };
            let q = (home.0 + out(dx) / 2, home.1 + out(dy) / 2);
            if self.is_good_land_target(q.0, q.1) {
                q
            } else {
                home
            }
        };
        let work_spot = match (group, workshop) {
            (Group::Worker, None) => self.usual_work_spot(idx, home),
            _ => None,
        };
        let centre = self
            .settlements
            .towns
            .iter()
            .filter(|t| t.lineage == tribe)
            .map(|t| (t.center[0], t.center[1]))
            .min_by_key(|&c| (chebyshev(c, home), c))
            .map(|c| around(c, 13, 3));
        let gather = self
            .culture
            .evening_places
            .get(lineage)
            .copied()
            .map(|p| around(p, 15, IN_CROWD));
        let school = match group {
            Group::Child => self.school_for(lineage, home),
            _ => None,
        };
        let festival = self
            .culture
            .festivals
            .iter()
            .find(|f| f.lineage_id == lineage)
            .map(|f| around((f.center[0], f.center[1]), 17, 4));
        Routine {
            day,
            group,
            season: season_of(self.tick_count),
            home,
            play,
            workshop,
            work_spot,
            gather,
            school,
            festival,
            centre,
            water: self.water_near_home(home),
        }
    }

    fn water_near_home(&self, home: (i32, i32)) -> Option<(i32, i32)> {
        use crate::world::tiles::Tile;
        (1..=WATER_HOME_REACH).find_map(|r| {
            let ring = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]);
            ring.map(|(dx, dy)| (home.0 + dx, home.1 + dy))
                .filter(|&(x, y)| matches!(self.grid.get(x, y), Tile::Water | Tile::Ice))
                .min_by_key(|&(x, y)| ((x - home.0).abs() + (y - home.1).abs(), x, y))
        })
    }

    fn usual_work_spot(&self, idx: usize, home: (i32, i32)) -> Option<(i32, i32)> {
        use crate::organism::skills::Skill;
        let o = &self.organisms[idx];
        let known: Vec<Skill> = o
            .skills
            .known()
            .into_iter()
            .map(|(s, _)| s)
            .filter(|s| {
                matches!(
                    s,
                    Skill::Farming
                        | Skill::Fishing
                        | Skill::Woodcutting
                        | Skill::Quarrying
                        | Skill::Foraging
                        | Skill::Hunting
                )
            })
            .collect();
        let seasonal: &[Skill] = match season_of(self.tick_count) {
            HARVEST | PLANTING => &[Skill::Farming],
            WINTER => &[Skill::Woodcutting, Skill::Foraging],
            _ => &[],
        };
        let usual = seasonal
            .iter()
            .copied()
            .find(|s| known.contains(s) && (*s == Skill::Farming || o.skills.good_spot(*s).is_some()))
            .or_else(|| known.first().copied())?;
        if usual == Skill::Farming {
            return self
                .farming
                .farms
                .iter()
                .filter(|f| f.owner_lineage == o.lineage_id && !f.withered)
                .map(|f| (f.x, f.y))
                .filter(|&p| chebyshev(p, home) <= WORK_REACH)
                .min_by_key(|&p| (chebyshev(p, home), p));
        }
        o.skills
            .good_spot(usual)
            .map(|(p, _)| p)
            .filter(|&p| chebyshev(p, home) <= WORK_REACH && self.is_good_land_target(p.0, p.1))
    }

    fn school_for(&self, lineage: &str, home: (i32, i32)) -> Option<(i32, i32)> {
        self.settlements
            .buildings
            .iter()
            .filter(|b| {
                b.kind == crate::sim::settlements::buildings::BuildingKind::School
                    && b.is_operational()
                    && b.damage < 0.5
                    && b.owner_lineage.as_deref() == Some(lineage)
            })
            .map(|b| {
                let (fw, fh) = b.kind.footprint();
                (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
            })
            .filter(|&p| chebyshev(p, home) <= super::working_day::SCHOOL_REACH)
            .min_by_key(|&p| (chebyshev(p, home), p))
    }

    fn dry_step(&self, o: &crate::organism::organism::Organism, target: (i32, i32)) -> Option<usize> {
        let action = o.toward(target, &self.grid);
        let (dx, dy) = *crate::organism::organism::DIRECTIONS.get(action)?;
        let (x, y) = (o.x as i32 + dx, o.y as i32 + dy);
        let tile = self.grid.get(x, y);
        (tile.walkable() && !self.grid.is_wet(tile, x, y)).then_some(action)
    }

    fn water_stop(&self, o: &crate::organism::organism::Organism, here: (i32, i32)) -> Option<RoutineStep> {
        if o.hydration < SIP && o.drinks_here(&self.grid).is_some() {
            return Some(RoutineStep {
                action: 9,
                thought: Some("drinking at the water's edge"),
            });
        }
        if o.hydration < FETCH_WATER {
            use crate::world::tiles::Tile;
            let distance = |(x, y): (i32, i32)| (x - here.0).abs() + (y - here.1).abs();
            let in_range = |t| (WATER_LOOK + 1..=WATER_WALK).contains(&distance(t)) && o.may_fetch(t);
            // Bad water is better than none. Check both liquid and frozen sources before relying on
            // memory. A visible dry pond has already failed this search.
            let water = o
                .clean_water(&self.grid)
                .or_else(|| {
                    [Tile::Water, Tile::Ice]
                        .into_iter()
                        .filter_map(|tile| {
                            o.nearest_visible_where(&self.grid, tile, WATER_LOOK, |t| o.may_fetch(t))
                        })
                        .min_by_key(|&t| distance(t))
                })
                .or_else(|| {
                    let urgency = (FETCH_WATER - o.hydration) / FETCH_WATER;
                    o.known_water(&self.grid, &o.danger_memory, urgency, in_range)
                })
                .or_else(|| o.routine.and_then(|r| r.water).filter(|&t| in_range(t)));
            if let Some(t) = water {
                let step = self.dry_step(o, t);
                if step.is_none() {
                    o.route.borrow_mut().mark_blocked(t);
                }
                return step.map(|action| RoutineStep {
                    action,
                    thought: Some("fetching water"),
                });
            }
        }
        None
    }

    pub(crate) fn pastime(&self, idx: usize) -> Option<crate::organism::mind::Intent> {
        use crate::organism::mind::{Intent, Purpose};
        let tick = self.tick_count;
        if self.is_night() || self.nature.weather.kind >= 2 {
            return None;
        }
        let o = &self.organisms[idx];
        let r = o.routine.as_ref()?;
        if o.journey.is_some()
            || o.mounted_vehicle.is_some()
            || o.water_ticks > 0
            || o.energy < 0.5
            || o.hydration < FETCH_WATER
            || o.fear_level > 0.4
            || o.health < 0.5
        {
            return None;
        }
        let here = (o.x as i32, o.y as i32);
        let phase = tick % DAY_LENGTH;
        let close = |p: (i32, i32)| chebyshev(here, p) <= PLAYGROUND_REACH;
        let (ground, lasts, range, own, thought) = match (r.group, r.activity_at(phase)) {
            (Group::Child, Activity::Play) => {
                // A lost child should resume the walk home, not start a new
                // game around a moving point of reference.
                if !close(r.home) {
                    return None;
                }
                let ground = [r.centre, r.gather, Some(r.play), Some(r.home)]
                    .into_iter()
                    .flatten()
                    .find(|&p| close(p) && chebyshev(p, r.home) + GAME_GROUND <= PLAYGROUND_REACH)?;
                let game = mix(ground.0 as u64, ground.1 as u64, tick / (GAME_LASTS * 20));
                (ground, GAME_LASTS, GAME_GROUND, 0, GAMES[(game % 4) as usize])
            }
            (Group::Elder, Activity::Sit) => {
                let ground = [r.centre, r.gather, Some(r.home)]
                    .into_iter()
                    .flatten()
                    .find(|&p| close(p))?;
                (ground, TURN_LASTS, SQUARE, 1, "taking a turn round the square")
            }
            (Group::Worker, Activity::Work) if o.work.is_none() && r.workshop.is_none() => {
                let ground = [r.centre, r.gather, Some(r.home)]
                    .into_iter()
                    .flatten()
                    .find(|&p| close(p))?;
                (
                    ground,
                    ROUND_LASTS,
                    VILLAGE,
                    1,
                    "seeing what needs doing in the village",
                )
            }
            _ => return None,
        };
        let round = (tick + mix(ground.0 as u64, ground.1 as u64, 7) % lasts) / lasts;
        let target = if r.group != Group::Child {
            if r.group == Group::Elder && !(round + idx as u64).is_multiple_of(3) {
                return None;
            }
            let shared = mix(ground.0 as u64, ground.1 as u64, round);
            let mine = mix(idx as u64, round, 3);
            (
                ground.0 + within(shared, range) + within(mine, own),
                ground.1 + within(shared >> 20, range) + within(mine >> 20, own),
            )
        } else {
            let lap = mix(ground.0 as u64, ground.1 as u64, tick / (lasts * 20));
            let turn = if lap & 1 == 0 { round } else { u64::MAX / 2 - round };
            let (dx, dy) = RING[((turn + idx as u64 % 2) % RING.len() as u64) as usize];
            (ground.0 + dx * range / 4, ground.1 + dy * range / 4)
        };
        if chebyshev(here, target) <= 1
            || !self.is_good_land_target(target.0, target.1)
            || o.route.borrow().recently_blocked(target)
        {
            return None;
        }
        Some(Intent::new(Purpose::Play, here, target, 1, None, thought, tick))
    }

    pub(crate) fn at_ease(&self, idx: usize) -> Option<&'static str> {
        let o = &self.organisms[idx];
        let r = o.routine.as_ref()?;
        if self.is_night() || o.journey.is_some() || o.water_ticks > 0 {
            return None;
        }
        let here = (o.x as i32, o.y as i32);
        let activity = r.activity_at(self.tick_count % DAY_LENGTH);
        match (r.group, activity) {
            (Group::Infant, _) => Some("napping"),
            (_, Activity::Meal) => Some("taking the midday meal"),
            (Group::Elder, Activity::Sit) => r
                .place_of(activity)
                .filter(|&p| chebyshev(here, p) <= SQUARE + 2)
                .map(|_| "sitting in the square"),
            (Group::Worker, Activity::Work) if o.has_no_work(activity) => o
                .post(activity)
                .filter(|&(p, reach)| chebyshev(here, p) <= reach)
                .map(|_| "resting, the day's work done"),
            _ => None,
        }
    }

    /// Both ordinary and accelerated walks must recheck a cached school plan.
    pub(crate) fn routine_post(&self, idx: usize, activity: Activity) -> Option<((i32, i32), i32)> {
        let post = self.organisms[idx].post(activity)?;
        (activity != Activity::School || self.local_school(idx) == Some(post.0)).then_some(post)
    }

    pub(crate) fn routine_step(&self, idx: usize) -> Option<RoutineStep> {
        let o = &self.organisms[idx];
        let r = o.routine.as_ref()?;
        if r.group == Group::Infant || o.mounted_vehicle.is_some() {
            return None;
        }
        let tick = self.tick_count;
        let phase = tick % DAY_LENGTH;
        let here = (o.x as i32, o.y as i32);
        if o.water_ticks > 0 || self.grid.is_wet(self.grid.get(here.0, here.1), here.0, here.1) {
            let goal = {
                let route = o.route.borrow();
                (route.next < route.steps.len()).then_some(route.goal)
            };
            return goal.filter(|&g| g != here).map(|g| RoutineStep {
                action: o.toward(g, &self.grid),
                thought: None,
            });
        }
        if o.journey.is_some() {
            return self.water_stop(o, here);
        }
        if let Some(step) = self.water_stop(o, here) {
            return Some(step);
        }
        let activity = if self.nature.weather.kind >= 2 {
            Activity::Sleep
        } else {
            r.activity_at(phase)
        };
        let fresh = phase == 0 || r.activity_at(phase - 1) != activity;
        let thought = fresh.then(|| setting_out(activity));
        if activity == Activity::Meal {
            return Some(RoutineStep {
                action: usize::MAX,
                thought,
            });
        }
        if activity == Activity::Work {
            if let Some(plan) = o.work {
                let wet = self.grid.is_wet(self.grid.get(here.0, here.1), here.0, here.1);
                if plan.at_spot(here) && !wet {
                    let (action, doing) = plan.action();
                    return Some(RoutineStep {
                        action,
                        thought: fresh.then_some(doing),
                    });
                }
                if !o.route.borrow().recently_blocked(plan.spot) {
                    let step = self.dry_step(o, plan.spot);
                    if step.is_none() {
                        o.route.borrow_mut().mark_blocked(plan.spot);
                    }
                    return step.map(|action| RoutineStep {
                        action,
                        thought: fresh.then(|| plan.walking_thought()),
                    });
                }
            }
        }
        let (place, reach) = self.routine_post(idx, activity)?;
        let thought = if r.group == Group::Child && matches!(activity, Activity::Festival | Activity::Gather)
        {
            fresh.then(|| {
                if place == r.home {
                    "heading home for the evening"
                } else if Some(place) == r.festival {
                    setting_out(Activity::Festival)
                } else {
                    setting_out(Activity::Gather)
                }
            })
        } else {
            thought
        };
        if !o.route.borrow_mut().settles(place, chebyshev(here, place), reach) {
            if o.route.borrow().recently_blocked(place) {
                return None;
            }
            return self
                .dry_step(o, place)
                .map(|action| RoutineStep { action, thought });
        }
        let action = match activity {
            Activity::Work => o.work_in_hand().unwrap_or(usize::MAX),
            Activity::Gather | Activity::Festival => match o.last_action.map(usize::from) {
                Some(a) if keeps_company(a) => a,
                _ => usize::MAX,
            },
            _ => usize::MAX,
        };
        Some(RoutineStep { action, thought })
    }
}

fn keeps_company(action: usize) -> bool {
    matches!(action, 80..=106 | 181..=200 | 436..=455) && !matches!(action, 10 | 11 | 21)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn routine(group: Group, season: u8) -> Routine {
        Routine {
            day: 0,
            group,
            season,
            home: (10, 10),
            play: (14, 10),
            workshop: Some((20, 10)),
            work_spot: None,
            gather: Some((15, 15)),
            school: None,
            festival: None,
            centre: Some((12, 12)),
            water: None,
        }
    }

    #[test]
    fn a_working_day_runs_from_dawn_through_the_meal_to_the_evening_and_home() {
        let r = routine(Group::Worker, 0);
        let day: Vec<Activity> = [0, 100, 300, 400, 450, 550]
            .iter()
            .map(|&p| r.activity_at(p))
            .collect();
        assert_eq!(
            day,
            [
                Activity::Sleep,
                Activity::Work,
                Activity::Meal,
                Activity::Work,
                Activity::Gather,
                Activity::Sleep
            ]
        );
        assert_eq!(r.place_of(Activity::Work), Some((20, 10)));
        assert_eq!(r.place_of(Activity::Gather), Some((15, 15)));
        assert_eq!(r.place_of(Activity::Sleep), Some((10, 10)));
    }

    #[test]
    fn the_midday_meal_is_taken_where_people_are() {
        let r = routine(Group::Worker, WINTER);
        assert_eq!(r.activity_at(300), Activity::Meal);
        assert_eq!(r.place_of(Activity::Meal), None);
        assert_eq!(r.activity_at(400), Activity::Work);
        let mut child = routine(Group::Child, WINTER);
        for school in [None, Some((14, 14))] {
            child.school = school;
            let usual = if school.is_some() {
                Activity::School
            } else {
                Activity::Play
            };
            assert_eq!(child.activity_at(269), usual);
            assert_eq!(child.activity_at(270), Activity::Meal);
            assert_eq!(child.activity_at(329), Activity::Meal);
            assert_eq!(child.activity_at(330), usual);
        }
    }

    #[test]
    fn a_festival_takes_the_evening_and_children_without_a_school_play() {
        let mut r = routine(Group::Child, 0);
        assert_eq!(r.activity_at(200), Activity::Play);
        r.school = Some((30, 30));
        assert_eq!(r.activity_at(200), Activity::School);
        r.festival = Some((40, 40));
        assert_eq!(r.activity_at(450), Activity::Festival);
        assert_eq!(r.place_of(Activity::Festival), Some((40, 40)));
    }

    #[test]
    fn a_household_draws_water_from_the_nearest_well_or_river() {
        use crate::world::tiles::Tile;
        let mut sim = Simulation::new(3);
        for x in 60..=140 {
            for y in 60..=140 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.grid.set(130, 100, Tile::Water);
        sim.grid.set(100, 88, Tile::Water);
        assert_eq!(sim.water_near_home((100, 100)), Some((100, 88)));
        sim.grid.set(100, 88, Tile::Grass);
        assert_eq!(sim.water_near_home((100, 100)), Some((130, 100)));
        sim.grid.set(130, 100, Tile::Grass);
        assert_eq!(sim.water_near_home((100, 100)), None);
    }

    #[test]
    fn the_thirsty_pass_foul_water_for_clean_and_drink_it_when_there_is_no_other() {
        use crate::sim::nature::waters::Fouled;
        use crate::world::tiles::Tile;
        let mut sim = village(Group::Child);
        sim.organisms[0].hydration = 0.3;
        sim.organisms[0].routine = None;
        sim.organisms[0].water_memory.clear();
        sim.grid.set(101, 100, Tile::Water);
        sim.grid.set(94, 100, Tile::Water);
        let stop = |sim: &Simulation| {
            sim.water_stop(&sim.organisms[0], (100, 100))
                .map(|step| step.action)
        };
        assert_eq!(stop(&sim), Some(9), "clean water beside them");
        sim.set_fouled(vec![Fouled {
            at: [101, 100],
            level: 0.8,
        }]);
        let action = stop(&sim).expect("they go to the clean water");
        assert_eq!(crate::organism::organism::DIRECTIONS[action].0, -1);
        sim.grid.set(94, 100, Tile::Grass);
        assert_eq!(stop(&sim), Some(9), "bad water is better than none");
        // The same when what they stand beside is foul ice.
        sim.grid.set(101, 100, Tile::Ice);
        assert_eq!(stop(&sim), Some(9), "foul ice is better than nothing");
        sim.grid.set(94, 100, Tile::Water);
        let action = stop(&sim).expect("they leave the foul ice for clean water");
        assert_eq!(crate::organism::organism::DIRECTIONS[action].0, -1);
    }

    #[test]
    fn the_thirsty_go_to_the_clean_water_they_remember_not_the_foul_water_they_remember_better() {
        use crate::sim::nature::waters::Fouled;
        use crate::world::tiles::Tile;
        let mut sim = village(Group::Child);
        sim.organisms[0].hydration = 0.4;
        for (x, strength) in [(120, 1.0), (80, 0.6)] {
            sim.grid.set(x, 100, Tile::Water);
            sim.organisms[0].water_memory.insert((x, 100), strength);
        }
        let heads = |sim: &Simulation| {
            let step = sim
                .water_stop(&sim.organisms[0], (100, 100))
                .expect("they know of water");
            crate::organism::organism::DIRECTIONS[step.action].0
        };
        assert_eq!(heads(&sim), 1);
        let foul = |x| Fouled {
            at: [x, 100],
            level: 0.8,
        };
        sim.set_fouled(vec![foul(120)]);
        assert_eq!(heads(&sim), -1);
        sim.set_fouled(vec![foul(80), foul(120)]);
        assert_eq!(
            heads(&sim),
            1,
            "foul water is still fetched when there is no other"
        );
    }

    fn village(group: Group) -> Simulation {
        use crate::world::tiles::Tile;
        let mut sim = Simulation::new(3);
        for x in 60..=140 {
            for y in 60..=140 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.tick_count = 5 * DAY_LENGTH + 200;
        sim.nature.weather.kind = 0;
        let o = &mut sim.organisms[0];
        o.alive = true;
        o.x = 100.0;
        o.y = 100.0;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.health = 0.9;
        o.fear_level = 0.0;
        o.water_ticks = 0;
        o.journey = None;
        o.work = None;
        o.mounted_vehicle = None;
        o.routine = Some(Routine {
            day: 5,
            group,
            season: 0,
            home: (100, 100),
            play: (103, 100),
            workshop: None,
            work_spot: None,
            gather: None,
            school: None,
            festival: None,
            centre: Some((104, 104)),
            water: None,
        });
        sim
    }

    #[test]
    fn a_child_attends_the_local_school_and_stops_when_it_closes() {
        use crate::sim::settlements::buildings::{Building, BuildingKind};
        let mut sim = village(Group::Child);
        let o = &mut sim.organisms[0];
        o.age = 400;
        o.max_age = 4000;
        o.home_x = 100.;
        o.home_y = 100.;
        let lid = o.lineage_id;
        sim.tribes.lineage_homes.insert(lid.to_string(), [180, 100, 1]);
        for (id, x) in [(1, 180), (2, 110)] {
            let mut b = Building::new(id, BuildingKind::School, x, 100, Some(lid.to_string()), 0);
            b.condition = 1.;
            sim.settlements.buildings.push(b);
        }
        sim.tick_school_places();
        let plan = sim.plan_routine(0, 5);
        assert!(plan.school.is_some_and(|p| chebyshev(p, (110, 100)) <= 3));
        sim.organisms[0].routine = Some(plan);
        assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
        assert_eq!(sim.local_school(0), plan.school);
        sim.organisms[0].x = 70.;
        assert_eq!(sim.local_school(0), None);
        assert!(sim.routine_step(0).is_none());
        sim.organisms[0].x = 100.;
        sim.settlements.buildings[1].damage = 0.8;
        sim.tick_school_places();
        assert_eq!(sim.routine_post(0, Activity::School), None);
        assert!(sim.routine_step(0).is_none());
        assert_eq!(sim.plan_routine(0, 5).school, None);
    }

    #[test]
    fn a_separated_child_does_not_start_a_game_out_in_the_wilderness() {
        let mut sim = village(Group::Child);
        sim.organisms[0].x = 136.;
        for phase in 180..240 {
            sim.tick_count = 5 * DAY_LENGTH + phase;
            assert!(sim.pastime(0).is_none());
        }
        sim.organisms[0].x = 115.;
        sim.organisms[0].routine.as_mut().unwrap().centre = Some((132, 100));
        let mut games = 0;
        for phase in 180..240 {
            sim.tick_count = 5 * DAY_LENGTH + phase;
            if let Some(game) = sim.pastime(0) {
                assert!(chebyshev(game.target, (100, 100)) <= PLAYGROUND_REACH);
                games += 1;
            }
        }
        assert!(games > 0);
    }

    #[test]
    fn children_choose_a_local_evening_gathering_or_head_home() {
        let mut sim = village(Group::Child);
        let o = &mut sim.organisms[0];
        let r = o.routine.as_mut().unwrap();
        r.festival = Some((138, 100));
        r.gather = Some((109, 100));
        assert_eq!(o.post(Activity::Festival).unwrap().0, (109, 100));
        o.routine.as_mut().unwrap().festival = Some((106, 100));
        assert_eq!(o.post(Activity::Festival).unwrap().0, (106, 100));
        o.x = 136.;
        assert_eq!(o.post(Activity::Festival).unwrap().0, (100, 100));
        assert_eq!(o.post(Activity::Gather).unwrap().0, (100, 100));
        o.routine.as_mut().unwrap().group = Group::Worker;
        assert_eq!(o.post(Activity::Festival).unwrap().0, (106, 100));
    }

    #[test]
    fn a_traveler_uses_local_ice_instead_of_crossing_the_map_for_water() {
        use crate::world::tiles::Tile;
        let mut sim = village(Group::Worker);
        let o = &mut sim.organisms[0];
        o.hydration = 0.5;
        o.water_memory.clear();
        o.routine.as_mut().unwrap().water = Some((61, 100));
        sim.grid.set(61, 100, Tile::Water);
        let fetch = |s: &Simulation| s.water_stop(&s.organisms[0], (100, 100)).map(|step| step.action);
        assert_eq!(fetch(&sim), None);
        sim.grid.set(106, 100, Tile::Ice);
        sim.grid.set(90, 100, Tile::Water);
        sim.organisms[0].water_memory.insert((90, 100), 1.);
        let dx = |s: &Simulation| crate::organism::organism::DIRECTIONS[fetch(s).unwrap()].0;
        assert_eq!(dx(&sim), 1);
        sim.organisms[0].route.borrow_mut().mark_blocked((106, 100));
        assert_eq!(dx(&sim), -1);
        sim.grid.set(90, 100, Tile::Grass);
        sim.organisms[0].routine.as_mut().unwrap().water = Some((90, 100));
        assert_eq!(fetch(&sim), None);
        sim.grid.set(100, 101, Tile::Ice);
        assert_eq!(fetch(&sim), Some(9));
    }

    #[test]
    fn children_with_nothing_to_do_run_a_game_on_the_village_ground() {
        use crate::organism::mind::Purpose;
        let sim = village(Group::Child);
        let game = sim.pastime(0).expect("a child at play time finds a game");
        assert_eq!(game.purpose, Purpose::Play);
        assert!(GAMES.contains(&game.thought));
        assert!(chebyshev(game.target, (104, 104)) <= GAME_GROUND);
        assert!(Purpose::Play.is_leisure() && !Purpose::Play.fits_night());
    }

    #[test]
    fn nobody_plays_hungry_or_in_a_storm() {
        let mut sim = village(Group::Child);
        sim.organisms[0].energy = 0.3;
        assert!(sim.pastime(0).is_none());
        sim.organisms[0].energy = 0.9;
        sim.nature.weather.kind = 2;
        assert!(sim.pastime(0).is_none());
    }

    #[test]
    fn a_worker_with_no_work_looks_round_the_village_and_one_with_work_does_not() {
        let mut sim = village(Group::Worker);
        let round = sim.pastime(0).expect("someone with no work goes looking");
        assert_eq!(round.thought, "seeing what needs doing in the village");
        assert!(chebyshev(round.target, (104, 104)) <= VILLAGE + 1);
        sim.organisms[0].routine.as_mut().unwrap().workshop = Some((110, 100));
        assert!(sim.pastime(0).is_none());
    }

    #[test]
    fn an_elder_in_the_square_and_an_infant_are_at_ease_not_idle() {
        let mut sim = village(Group::Elder);
        sim.organisms[0].x = 104.0;
        sim.organisms[0].y = 104.0;
        assert_eq!(sim.at_ease(0), Some("sitting in the square"));
        sim.organisms[0].routine.as_mut().unwrap().group = Group::Infant;
        assert_eq!(sim.at_ease(0), Some("napping"));
        sim.organisms[0].routine.as_mut().unwrap().group = Group::Worker;
        sim.organisms[0].last_action = Some(28);
        assert_eq!(sim.at_ease(0), None);
    }

    #[test]
    fn a_worker_with_the_days_work_done_rests_in_the_village_and_is_not_called_back() {
        let mut sim = village(Group::Worker);
        sim.organisms[0].routine.as_mut().unwrap().work_spot = Some((120, 100));
        sim.organisms[0].last_action = Some(3);
        let o = &sim.organisms[0];
        assert!(o.has_no_work(Activity::Work));
        assert_eq!(o.post(Activity::Work), Some(((104, 104), VILLAGE + 1)));
        assert_eq!(sim.at_ease(0), Some("resting, the day's work done"));
        let step = sim.routine_step(0).expect("a worker has a routine");
        assert_eq!(step.action, usize::MAX);
        sim.organisms[0].x = 80.0;
        let step = sim.routine_step(0).expect("a worker has a routine");
        assert!(step.action < 8, "someone far from the village walks back to it");
        assert_eq!(sim.at_ease(0), None);
    }

    #[test]
    fn work_that_still_gives_something_goes_on_at_the_usual_spot() {
        use crate::organism::organism::Carried;
        let mut sim = village(Group::Worker);
        sim.organisms[0].routine.as_mut().unwrap().work_spot = Some((101, 100));
        sim.organisms[0].last_action = Some(28);
        let o = &sim.organisms[0];
        assert_eq!(o.work_in_hand(), Some(28));
        assert!(!o.has_no_work(Activity::Work));
        assert_eq!(o.post(Activity::Work), Some(((101, 100), AT_PLACE)));
        assert_eq!(sim.routine_step(0).map(|s| s.action), Some(28));

        let o = &mut sim.organisms[0];
        o.last_action = Some(27);
        o.inv_wood = 0;
        o.inv_stone = 200;
        assert!(
            o.room_for(Carried::Wood) > 0,
            "a heap of stone leaves room for wood"
        );
        assert_eq!(o.work_in_hand(), Some(27));
        o.inv_wood = o.carry_max() as u8;
        assert_eq!(o.room_for(Carried::Wood), 0);
        assert_eq!(
            o.work_in_hand(),
            None,
            "felling with no room for wood is not work"
        );
        assert!(o.has_no_work(Activity::Work));
    }

    #[test]
    fn a_rite_or_a_levy_is_not_work_to_go_on_with() {
        let mut sim = village(Group::Worker);
        for action in [204, 301, 464] {
            sim.organisms[0].last_action = Some(action);
            assert_eq!(sim.organisms[0].work_in_hand(), None, "action {action}");
            assert_ne!(sim.routine_step(0).map(|s| s.action), Some(usize::from(action)));
        }
    }

    #[test]
    fn settled_people_are_rooted_and_a_band_without_a_town_is_not() {
        let mut sim = village(Group::Worker);
        assert!(sim.organisms[0].is_rooted());
        sim.organisms[0].routine.as_mut().unwrap().centre = None;
        assert!(!sim.organisms[0].is_rooted());
        sim.organisms[0].routine.as_mut().unwrap().group = Group::Child;
        assert!(sim.organisms[0].is_rooted());
    }

    #[test]
    fn elders_sit_at_the_town_centre_by_day() {
        let r = routine(Group::Elder, 0);
        assert_eq!(r.activity_at(200), Activity::Sit);
        assert_eq!(r.place_of(Activity::Sit), Some((12, 12)));
    }
}
