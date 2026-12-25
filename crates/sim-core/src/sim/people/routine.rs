use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::config::SEASON_LENGTH;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;
use crate::sim::people::working_day::barred_from_work;
use crate::sim::people::working_day::local_school;
use crate::sim::people::working_day::stop_barred_work;
use crate::sim::people::working_day::workplace_for;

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
            _ => action < 8 || matches!(action, 10 | 11 | 17 | 21) || Self::done_once(action),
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

pub(crate) fn keep_routine(world: &mut impl World, idx: usize) {
    let tick = world.now();
    let day = tick / DAY_LENGTH;
    let phase = tick % DAY_LENGTH;
    let stale = world.people()[idx].routine.is_none_or(|r| r.day != day);
    let outlawed = stop_barred_work(world, idx);
    if !outlawed && (!stale || (world.people()[idx].routine.is_some() && phase < idx as u64 % 60)) {
        return;
    }
    let routine = plan_routine(world, idx, day);
    world.people_mut()[idx].routine = Some(routine);
}

fn plan_routine(world: &impl World, idx: usize, day: u64) -> Routine {
    let o = &world.people()[idx];
    let home = (o.home_x as i32, o.home_y as i32);
    let group = if barred_from_work(world, o) {
        Group::Child
    } else {
        group_of(o.age_stage())
    };
    let tribe = o.lineage_id;
    let lineage = tribe.as_str();
    let jitter = |salt: u64, range: i32| spread(idx, day, salt, range);
    let around = |p: (i32, i32), salt: u64, range: i32| {
        let q = (p.0 + jitter(salt, range), p.1 + jitter(salt + 1, range));
        if is_good_land_target(world, q.0, q.1) {
            q
        } else {
            p
        }
    };
    let workshop = match (group, o.specialty()) {
        (Group::Worker, Some(trade)) => workplace_for(world, lineage, trade, home).map(|p| around(p, 11, 1)),
        _ => None,
    };
    let play = {
        let (dx, dy) = (jitter(19, PLAY_OUT), jitter(20, PLAY_OUT));
        let out = |d: i32| if d >= 0 { d + PLAY_OUT } else { d - PLAY_OUT };
        let q = (home.0 + out(dx) / 2, home.1 + out(dy) / 2);
        if is_good_land_target(world, q.0, q.1) {
            q
        } else {
            home
        }
    };
    let work_spot = match (group, workshop) {
        (Group::Worker, None) => usual_work_spot(world, idx, home),
        _ => None,
    };
    let centre = world
        .towns(tribe)
        .map(|(_, centre, _)| centre)
        .min_by_key(|&c| (chebyshev(c, home), c))
        .map(|c| around(c, 13, 3));
    let gather = world.gathering_for(lineage).map(|p| around(p, 15, IN_CROWD));
    let school = match group {
        Group::Child => school_for(world, lineage, home),
        _ => None,
    };
    let festival = world.festival_for(lineage).map(|p| around(p, 17, 4));
    Routine {
        day,
        group,
        season: season_of(world.now()),
        home,
        play,
        workshop,
        work_spot,
        gather,
        school,
        festival,
        centre,
        water: water_near_home(world, home),
    }
}

fn water_near_home(world: &impl World, home: (i32, i32)) -> Option<(i32, i32)> {
    use crate::world::tiles::Tile;
    (1..=WATER_HOME_REACH).find_map(|r| {
        let ring = (-r..=r).flat_map(move |d| [(d, -r), (d, r), (-r, d), (r, d)]);
        ring.map(|(dx, dy)| (home.0 + dx, home.1 + dy))
            .filter(|&(x, y)| matches!(world.tile(x, y), Tile::Water | Tile::Ice))
            .min_by_key(|&(x, y)| ((x - home.0).abs() + (y - home.1).abs(), x, y))
    })
}

fn usual_work_spot(world: &impl World, idx: usize, home: (i32, i32)) -> Option<(i32, i32)> {
    use crate::organism::skills::Skill;
    let o = &world.people()[idx];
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
    let seasonal: &[Skill] = match season_of(world.now()) {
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
        return world
            .fields(&o.lineage_id)
            .map(|f| f.at)
            .filter(|&p| chebyshev(p, home) <= WORK_REACH)
            .min_by_key(|&p| (chebyshev(p, home), p));
    }
    o.skills
        .good_spot(usual)
        .map(|(p, _)| p)
        .filter(|&p| chebyshev(p, home) <= WORK_REACH && is_good_land_target(world, p.0, p.1))
}

fn school_for(world: &impl World, lineage: &str, home: (i32, i32)) -> Option<(i32, i32)> {
    world
        .buildings()
        .filter(|b| {
            b.kind == BuildingKind::School
                && b.is_operational()
                && b.damage < 0.5
                && b.owner_lineage.as_deref() == Some(lineage)
        })
        .map(|b| {
            let (fw, fh) = b.footprint();
            (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
        })
        .filter(|&p| chebyshev(p, home) <= super::working_day::SCHOOL_REACH)
        .min_by_key(|&p| (chebyshev(p, home), p))
}

fn dry_step(
    world: &impl World,
    o: &crate::organism::organism::Organism,
    target: (i32, i32),
) -> Option<usize> {
    let action = world.land().toward(o, target);
    let (dx, dy) = *crate::organism::organism::DIRECTIONS.get(action)?;
    let (x, y) = (o.x as i32 + dx, o.y as i32 + dy);
    let tile = world.tile(x, y);
    (tile.walkable() && !world.land().is_wet(tile, x, y)).then_some(action)
}

fn water_stop(
    world: &impl World,
    o: &crate::organism::organism::Organism,
    here: (i32, i32),
) -> Option<RoutineStep> {
    if o.hydration < SIP && world.land().drinks_here(o).is_some() {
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
        let water = world
            .land()
            .clean_water(o)
            .or_else(|| {
                [Tile::Water, Tile::Ice]
                    .into_iter()
                    .filter_map(|tile| {
                        world
                            .land()
                            .nearest_visible_where(o, tile, WATER_LOOK, |t| o.may_fetch(t))
                    })
                    .min_by_key(|&t| distance(t))
            })
            .or_else(|| {
                let urgency = (FETCH_WATER - o.hydration) / FETCH_WATER;
                world.land().known_water(o, &o.danger_memory, urgency, in_range)
            })
            .or_else(|| o.routine.and_then(|r| r.water).filter(|&t| in_range(t)));
        if let Some(t) = water {
            let step = dry_step(world, o, t);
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

pub(crate) fn pastime(world: &impl World, idx: usize) -> Option<crate::organism::mind::Intent> {
    use crate::organism::mind::{Intent, Purpose};
    let tick = world.now();
    if world.is_night() || world.weather_kind() >= 2 {
        return None;
    }
    let o = &world.people()[idx];
    let r = o.routine.as_ref()?;
    if o.journey.is_some()
        || o.mounted_vehicle().is_some()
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
        || !is_good_land_target(world, target.0, target.1)
        || o.route.borrow().recently_blocked(target)
    {
        return None;
    }
    Some(Intent::new(Purpose::Play, here, target, 1, None, thought, tick))
}

pub(crate) fn at_ease(world: &impl World, idx: usize) -> Option<&'static str> {
    let o = &world.people()[idx];
    let r = o.routine.as_ref()?;
    if world.is_night() || o.journey.is_some() || o.water_ticks > 0 {
        return None;
    }
    let here = (o.x as i32, o.y as i32);
    let activity = r.activity_at(world.now() % DAY_LENGTH);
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
pub(crate) fn routine_post(world: &impl World, idx: usize, activity: Activity) -> Option<((i32, i32), i32)> {
    let post = world.people()[idx].post(activity)?;
    (activity != Activity::School || local_school(world, idx) == Some(post.0)).then_some(post)
}

pub(crate) fn routine_step(world: &impl World, idx: usize) -> Option<RoutineStep> {
    let o = &world.people()[idx];
    let r = o.routine.as_ref()?;
    if r.group == Group::Infant || o.mounted_vehicle().is_some() {
        return None;
    }
    let tick = world.now();
    let phase = tick % DAY_LENGTH;
    let here = (o.x as i32, o.y as i32);
    if o.water_ticks > 0 || world.land().is_wet(world.tile(here.0, here.1), here.0, here.1) {
        let goal = {
            let route = o.route.borrow();
            (route.next < route.steps.len()).then_some(route.goal)
        };
        return goal.filter(|&g| g != here).map(|g| RoutineStep {
            action: world.land().toward(o, g),
            thought: None,
        });
    }
    if o.journey.is_some() {
        return water_stop(world, o, here);
    }
    if let Some(step) = water_stop(world, o, here) {
        return Some(step);
    }
    let activity = if world.weather_kind() >= 2 {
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
            let wet = world.land().is_wet(world.tile(here.0, here.1), here.0, here.1);
            if plan.at_spot(here) && !wet {
                let (action, doing) = plan.action();
                return Some(RoutineStep {
                    action,
                    thought: fresh.then_some(doing),
                });
            }
            if !o.route.borrow().recently_blocked(plan.spot) {
                let step = dry_step(world, o, plan.spot);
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
    let (place, reach) = routine_post(world, idx, activity)?;
    let thought = if r.group == Group::Child && matches!(activity, Activity::Festival | Activity::Gather) {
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
        return dry_step(world, o, place).map(|action| RoutineStep { action, thought });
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

fn keeps_company(action: usize) -> bool {
    matches!(action, 80..=106 | 181..=200 | 436..=455) && !matches!(action, 10 | 11 | 21)
}

#[cfg(test)]
#[path = "routine_tests.rs"]
mod tests;
