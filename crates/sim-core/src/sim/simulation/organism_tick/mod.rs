use super::*;
use crate::sim::actions::once_per_decision;
use crate::sim::pace::town_lod::{due, TOWN_STEP};

mod act;
mod ageing;
mod bonds;
pub(crate) mod decide;
mod observe;
mod ration_trip;
pub(super) use decide::Choice;
use observe::SenseLook;

mod home_heir;
mod insights;
mod learning;
mod mortality;
mod pairing;
mod routines;
mod setup;
mod threats;
mod vitals;
mod winter_help;

/// What a person sensed at the start of their turn (setup and threats), carried to the choosing, which runs
/// for everyone at once, and back into their turn.
pub(super) struct Sensed {
    pub(super) idx: usize,
    pub(super) epsilon: f32,
    pub(super) night: bool,
    pub(super) prev_energy: f32,
    pub(super) prev_hydration: f32,
    pub(super) prev_inv_food: u8,
    pub(super) prev_inv_water: u8,
    pub(super) animal_near: bool,
    pub(super) fear_trait: f32,
    pub(super) ox: f32,
    pub(super) oy: f32,
    pub(super) perception: String,
    pub(super) storm_build: Option<(usize, Option<String>)>,
    pub(super) threat_kind: AnimalKind,
    pub(super) wolf_threat: Option<(f32, f32, f32)>,
    pub(super) threat_summoned: bool,
    pub(super) summoned_threat: Option<(f32, f32, f32)>,
    pub(super) dormant: bool,
    pub(super) strangers_near: bool,
    pub(super) dt: u64,
}

impl OrgFrame<'_> {
    fn take_sensed(&mut self) -> Sensed {
        Sensed {
            idx: self.idx,
            epsilon: self.epsilon,
            night: self.night,
            prev_energy: self.prev_energy,
            prev_hydration: self.prev_hydration,
            prev_inv_food: self.prev_inv_food,
            prev_inv_water: self.prev_inv_water,
            animal_near: self.animal_near,
            fear_trait: self.fear_trait,
            ox: self.ox,
            oy: self.oy,
            perception: std::mem::take(&mut self.perception),
            storm_build: self.storm_build.take(),
            threat_kind: self.threat_kind,
            wolf_threat: self.wolf_threat,
            threat_summoned: self.threat_summoned,
            summoned_threat: self.summoned_threat,
            dormant: false,
            strangers_near: false,
            dt: 1,
        }
    }

    /// What the person sensed, as it stands in their turn.
    fn sensed_copy(&self) -> Sensed {
        Sensed {
            idx: self.idx,
            epsilon: self.epsilon,
            night: self.night,
            prev_energy: self.prev_energy,
            prev_hydration: self.prev_hydration,
            prev_inv_food: self.prev_inv_food,
            prev_inv_water: self.prev_inv_water,
            animal_near: self.animal_near,
            fear_trait: self.fear_trait,
            ox: self.ox,
            oy: self.oy,
            perception: self.perception.clone(),
            storm_build: self.storm_build.clone(),
            threat_kind: self.threat_kind,
            wolf_threat: self.wolf_threat,
            threat_summoned: self.threat_summoned,
            summoned_threat: self.summoned_threat,
            dormant: false,
            strangers_near: false,
            dt: 1,
        }
    }

    fn put_sensed(&mut self, s: Sensed) {
        self.epsilon = s.epsilon;
        self.night = s.night;
        self.prev_energy = s.prev_energy;
        self.prev_hydration = s.prev_hydration;
        self.prev_inv_food = s.prev_inv_food;
        self.prev_inv_water = s.prev_inv_water;
        self.animal_near = s.animal_near;
        self.fear_trait = s.fear_trait;
        self.ox = s.ox;
        self.oy = s.oy;
        self.perception = s.perception;
        self.storm_build = s.storm_build;
        self.threat_kind = s.threat_kind;
        self.wolf_threat = s.wolf_threat;
        self.threat_summoned = s.threat_summoned;
        self.summoned_threat = s.summoned_threat;
    }
}

pub(crate) struct DormantPlan {
    at: (f32, f32),
    neighbours: Option<(Vec<usize>, Vec<usize>)>,
    feeds_kin: Option<bool>,
}

pub(crate) use crate::sim::people::PendingLearn;

const LOD_EVERY: u64 = 64;

const LORE_EVERY: u64 = 60;

const LORE_CHANCE_PERCENT: u64 = 12;

const LORE_ROOM: usize = 48;

const MEDICINE_FOUND_PER_10K: u64 = 4;

const LORE: &[&str] = &[
    "fire",
    "shelter",
    "hunt",
    "woodcutting",
    "cooking",
    "foraging",
    "language",
    "farm",
    "agriculture",
    "writing",
    "fishing",
    "pottery",
    "smelting",
    "weaving",
    "barter",
    "currency",
    "animal_hides",
    "axe",
    "borders",
    "cartography",
    "food_preservation",
    "forestry",
    "herbalism",
    "knife",
    "leatherwork",
    "masonry",
    "ritual",
    "ritual_dance",
    "salt_harvesting",
    "spear",
    "star_charts",
    "stone_tools",
    "territory",
    "textiles",
    "tool_making",
    "torch",
    "trap",
    "medicine",
];

const FEW_BEASTS: usize = 24;

const COMMAND_FOCUS_REACH: i32 = 24;

const BATTLE_FOCUS_REACH: i32 = 8;

const BATTLE_CALM_REACH: i32 = 20;

const HOLD: usize = usize::MAX;

const FORD_PATIENCE: u32 = 8;

const FORD_DEPTH: f32 = 0.18;

const STORM_SHELTER: f32 = 0.5;

const STORM_SLOT: u64 = 4;

const CHALLENGE_COOLDOWN: u64 = 80;

const DORMANT_CHALLENGE_PER_MILLE: u64 = 3;

const UPKEEP_CHUNK: u64 = 8;
const CARRIED_WORK: [usize; 9] = [14, 27, 28, 29, 32, 34, 35, 121, 338];
const DRINK: usize = 9;
const FORD_RIVER: usize = 212;
const HERD_ANIMALS: usize = 120;
const DEEP_REST: usize = 108;
const NAP: usize = 221;
const WEIR: usize = 2183;
const RACING_DRINKS: u64 = 32;

fn drinks_spared(stride: u64, action: usize, repeats: u64) -> u64 {
    if stride > 1 && action == DRINK {
        repeats.saturating_sub(RACING_DRINKS)
    } else {
        0
    }
}

fn infection_after_drinks(mut infection: f32, drinks: u64) -> f32 {
    for _ in 0..drinks {
        if infection <= 0.01 {
            break;
        }
        infection *= 0.94;
    }
    infection
}

impl Simulation {
    pub(super) fn lod_awake(
        &self,
        animal_spatial: &SpatialIndex,
        buf: &mut Vec<usize>,
        towns: &[Option<u32>],
    ) -> (Vec<bool>, Vec<bool>) {
        let storm = self.nature.weather().kind >= 2;
        let mut strangers = vec![false; self.organisms.len()];
        let riders: crate::hashing::FxHashSet<&str> = self
            .transport
            .vehicles()
            .iter()
            .flat_map(|v| v.occupants.iter().map(String::as_str))
            .collect();
        let ongoing: Vec<&crate::sim::war::warfare::Battle> = self
            .war
            .battles()
            .iter()
            .filter(|b| b.ended_tick.is_none())
            .collect();
        let hostile: Vec<(f32, f32)> = self
            .wildlife
            .animals()
            .iter()
            .filter(|a| a.alive && a.kind.hostile())
            .map(|a| (a.x, a.y))
            .collect();
        let mut tribes_by_cell: crate::hashing::FxHashMap<(i32, i32), (crate::intern::Sym, bool)> =
            Default::default();
        for o in self.organisms.iter().filter(|o| o.alive) {
            let cell = ((o.x as i32).div_euclid(10), (o.y as i32).div_euclid(10));
            let entry = tribes_by_cell.entry(cell).or_insert((o.lineage_id, false));
            if entry.0 != o.lineage_id {
                entry.1 = true;
            }
        }
        let awake = self
            .organisms
            .iter()
            .enumerate()
            .map(|(i, o)| {
                if !o.alive {
                    return false;
                }
                if !self.pace.lod_enabled()
                    || (storm
                        && !weathering_storm(o, &self.grid)
                        && crate::sim::beat::falls(self.tick_count + i as u64, STORM_SLOT))
                    || match towns[i] {
                        _ if o.intent.is_some_and(|intent| self.tick_count < intent.until) => false,
                        None => crate::sim::beat::falls(self.tick_count + i as u64, LOD_EVERY),
                        Some(town) => {
                            let step = self.own_step(i);
                            // A longer step is an aggregate update. Full turns wait for a
                            // wake reason (needs, a command, a battle, a storm) so a quiet
                            // region does not pay for a decision every minute.
                            step == TOWN_STEP
                                && crate::sim::beat::falls(self.tick_count + u64::from(town), step)
                                && due(self.tick_count, step, LOD_EVERY, LOD_EVERY - i as u64 % LOD_EVERY)
                        }
                    }
                    || o.energy < 0.35
                    || o.hydration < 0.35
                    || o.health < 0.6
                    || o.sickness.infection() > 0.3
                    || (o.water_ticks > 0 && !fording(o, &self.grid))
                    || o.travel.mounted_vehicle().is_some()
                    || riders.contains(o.id.as_str())
                    || o.last_action.is_none()
                    || o.rethink
                    || o.water.escape().is_some()
                {
                    return true;
                }
                let (x, y) = (o.x as i32, o.y as i32);
                if self
                    .pace
                    .focus_points()
                    .iter()
                    .any(|&(fx, fy, _)| (fx - x).abs().max((fy - y).abs()) <= COMMAND_FOCUS_REACH)
                    || ongoing
                        .iter()
                        .any(|b| (b.location.0 - x).abs().max((b.location.1 - y).abs()) <= BATTLE_FOCUS_REACH)
                {
                    return true;
                }
                let beast_near = if hostile.len() <= FEW_BEASTS {
                    hostile
                        .iter()
                        .any(|&(ax, ay)| (ax - o.x).abs() + (ay - o.y).abs() <= 14.0)
                } else {
                    animal_spatial.query_into(x, y, 12, buf);
                    buf.iter().any(|&a| {
                        let a = &self.wildlife.animals()[a];
                        a.alive && a.kind.hostile() && (a.x - o.x).abs() + (a.y - o.y).abs() <= 14.0
                    })
                };
                if beast_near {
                    return true;
                }
                // Off the coarse step a quiet neighbour stays asleep. Hunger, a
                // command, a battle and a hostile animal have already been able
                // to wake them on this tick.
                if towns[i].is_some_and(|town| {
                    !crate::sim::beat::falls(self.tick_count + u64::from(town), self.own_step(i))
                }) {
                    return false;
                }
                let war_near = ongoing
                    .iter()
                    .any(|b| (b.location.0 - x).abs().max((b.location.1 - y).abs()) <= BATTLE_CALM_REACH);
                strangers[i] = !war_near
                    && (-1..=1).any(|dy| {
                        (-1..=1).any(|dx| {
                            tribes_by_cell
                                .get(&(x.div_euclid(10) + dx, y.div_euclid(10) + dy))
                                .is_some_and(|&(first, mixed)| mixed || first != o.lineage_id.as_str())
                        })
                    });
                false
            })
            .collect();
        (awake, strangers)
    }

    pub(super) fn lineage_lore(&mut self, awake: &[bool]) {
        if !due(self.tick_count, self.pace.stride().max(1), LORE_EVERY, 0) {
            return;
        }
        let names = lore_in_order();
        let ids = lore_ids();
        let mut lore: FxHashMap<crate::intern::Sym, u64> = FxHashMap::default();
        let mut near: FxHashMap<(i32, i32), u64> = FxHashMap::default();
        let mut own: Vec<u64> = vec![0; self.organisms.len()];
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            let known = lore_known(ids, o.knowledge.discoveries());
            own[i] = known;
            *lore.entry(o.lineage_id).or_default() |= known;
            *near
                .entry(((o.x as i32).div_euclid(10), (o.y as i32).div_euclid(10)))
                .or_default() |= known;
        }
        let tick = self.tick_count;
        let bit = |name: &str| names.iter().position(|&n| n == name).map_or(0, |b| 1u64 << b);
        let (fire, medicine) = (bit("fire"), bit("medicine"));
        let mut founders: Vec<usize> = Vec::new();
        let mut founded: crate::hashing::FxHashSet<crate::intern::Sym> = Default::default();
        let mut learn: Vec<(usize, u64)> = Vec::new();
        for (i, o) in self.organisms.iter().enumerate() {
            if !o.alive || awake.get(i).copied().unwrap_or(true) {
                continue;
            }
            let tribe = lore.get(&o.lineage_id).copied().unwrap_or(0);
            if tribe & medicine == 0
                && own[i] & fire != 0
                && o.knowledge.discoveries().len() < LORE_ROOM
                && lore_roll(b"found medicine", tick, i) % 10_000 < MEDICINE_FOUND_PER_10K
                && founded.insert(o.lineage_id)
            {
                founders.push(i);
            }
            let (cx, cy) = ((o.x as i32).div_euclid(10), (o.y as i32).div_euclid(10));
            let mut known = lore.get(&o.lineage_id).copied().unwrap_or(0);
            for dy in -1..=1 {
                for dx in -1..=1 {
                    known |= near.get(&(cx + dx, cy + dy)).copied().unwrap_or(0);
                }
            }
            let unknown = known & !own[i];
            if unknown != 0 {
                learn.push((i, unknown));
            }
        }
        for i in founders {
            self.organisms[i].discover("medicine");
        }
        for (i, mut unknown) in learn {
            let o = &mut self.organisms[i];
            while unknown != 0 {
                if o.knowledge.discoveries().len() >= LORE_ROOM {
                    break;
                }
                let d = names[unknown.trailing_zeros() as usize];
                unknown &= unknown - 1;
                if lore_roll(d.as_bytes(), tick, i) % 100 < LORE_CHANCE_PERCENT {
                    o.discover(d);
                }
            }
        }
    }

    pub(super) fn dormant_sensed(&self, idx: usize, strangers_near: bool, dt: u64) -> Sensed {
        let o = &self.organisms[idx];
        Sensed {
            idx,
            epsilon: 0.0,
            night: self.is_night(),
            prev_energy: o.energy,
            prev_hydration: o.hydration,
            prev_inv_food: o.belongings.food(),
            prev_inv_water: o.belongings.water(),
            animal_near: false,
            fear_trait: o.traits.fear,
            ox: o.x,
            oy: o.y,
            perception: String::new(),
            storm_build: None,
            threat_kind: AnimalKind::Wolf,
            wolf_threat: None,
            threat_summoned: false,
            summoned_threat: None,
            dormant: true,
            strangers_near,
            dt,
        }
    }

    pub(super) fn dormant_choice(
        &self,
        s: &Sensed,
        rng: decide::ChoiceRng,
        spatial: &SpatialIndex,
        hungry: &SpatialIndex,
        buf: &mut Vec<usize>,
    ) -> Choice {
        let o = &self.organisms[s.idx];
        let mut mind = crate::organism::mind::IntentOp::Keep;
        let mut pursued: Option<(usize, &'static str)> = None;
        if let Some(intent) = o.intent {
            use crate::organism::mind::{arrival_thought, IntentOp, Pursuit};
            let at = (o.x as i32, o.y as i32);
            let in_water = o.water_ticks > 0 || self.grid.is_wet(self.grid.get(at.0, at.1), at.0, at.1);
            let stale = in_water
                || (self.is_night() && !intent.purpose.fits_night())
                || (self.nature.weather().kind >= 2 && !intent.purpose.fits_storm());
            let pursuit = if stale {
                Pursuit::Dropped
            } else {
                o.pursue(&intent, &self.grid, self.tick_count, true)
            };
            let water_here =
                o.hydration < crate::sim::people::routine::SIP && o.drinks_here(&self.grid).is_some();
            match pursuit {
                Pursuit::Step(_) if water_here => pursued = Some((9, "drinking at the water's edge")),
                Pursuit::Step(action) => {
                    pursued = Some((
                        action,
                        if o.shift.is_some() {
                            "walking to my shift"
                        } else {
                            intent.thought
                        },
                    ))
                }
                Pursuit::Arrived(Some(action)) if intent.stays => {
                    let settled = action == 17 && o.last_action.map(usize::from) == Some(action);
                    pursued = Some((if settled { HOLD } else { action }, intent.arrival_reason(action)));
                }
                Pursuit::Arrived(Some(action)) => {
                    pursued = Some((action, arrival_thought(action)));
                    mind = IntentOp::Rethink;
                }
                Pursuit::Arrived(None) | Pursuit::Dropped
                    if intent.purpose == crate::organism::mind::Purpose::Play =>
                {
                    mind = IntentOp::Done
                }
                Pursuit::Arrived(None) | Pursuit::Dropped => mind = IntentOp::Rethink,
            }
        }
        let step = if pursued.is_some() {
            None
        } else {
            self.routine_step(s.idx)
        };
        let has_errand = o.journey.is_none()
            && !self.is_night()
            && o.is_rooted()
            && o.wander_target.is_some_and(|t| {
                let gap = crate::organism::mind::chebyshev((o.x as i32, o.y as i32), t);
                gap > 3 && gap <= crate::organism::mind::ERRAND_REACH && !o.route.borrow().recently_blocked(t)
            });
        let at_a_loose_end = pursued.is_none()
            && !has_errand
            && step.as_ref().is_none_or(|r| r.action == usize::MAX)
            && o.last_action.is_none_or(|a| a < 8 || step.is_some());
        if at_a_loose_end {
            if let Some(game) = self.pastime(s.idx) {
                if let Some(action) = o.dry_way(game.purpose, game.target, &self.grid) {
                    pursued = Some((action, game.thought));
                    mind = crate::organism::mind::IntentOp::Set(game);
                }
            }
        }
        let ease = if at_a_loose_end && pursued.is_none() {
            self.at_ease(s.idx)
        } else {
            None
        };
        let thought = match pursued {
            Some((_, label)) => (o.thought != label).then(|| label.to_string()),
            None => step
                .as_ref()
                .and_then(|r| r.thought)
                .or(ease.filter(|&label| o.thought != label))
                .map(str::to_string),
        };
        let mut origin = "dormant";
        let action = match (step, o.last_action.map(usize::from)) {
            _ if pursued.is_some() => {
                origin = if o.intent.is_some() {
                    "dormant_intent"
                } else {
                    "dormant_pastime"
                };
                pursued.map_or(HOLD, |(action, _)| action)
            }
            (Some(step), _) if step.action != HOLD || !has_errand => {
                origin = "dormant_routine";
                step.action
            }
            (None, Some(a)) if a >= 8 && !stirs_others(a) && !once_per_decision(a) => a,
            _ => {
                let here = (o.x as i32, o.y as i32);
                let far = |t: (i32, i32)| crate::organism::mind::chebyshev(here, t) > 2;
                let bound = o.wander_target.filter(|&t| {
                    let route = o.route.borrow();
                    !route.recently_blocked(t)
                        && (o.journey.is_some()
                            || route.has_plan_for(t)
                            || (!self.is_night()
                                && o.is_rooted()
                                && crate::organism::mind::chebyshev(here, t)
                                    <= crate::organism::mind::ERRAND_REACH))
                });
                match bound {
                    Some(target) if far(target) => {
                        origin = "dormant_journey";
                        o.dry_way(crate::organism::mind::Purpose::Roam, target, &self.grid)
                            .unwrap_or(HOLD)
                    }
                    Some(_) if o.journey.is_some() => {
                        mind = crate::organism::mind::IntentOp::Rethink;
                        HOLD
                    }
                    _ if self.is_night() => 17,
                    _ => HOLD,
                }
            }
        };
        let tick = self.tick_count;
        let plan = DormantPlan {
            at: (o.x, o.y),
            neighbours: (action >= 26 && action != HOLD)
                .then(|| crate::sim::actions::ctx::near_and_kin(&self.organisms, s.idx, spatial)),
            feeds_kin: (o.energy > 0.82 && tick - o.last_fed_kin >= 180)
                .then(|| social::pick_food_recipient(s.idx, &self.organisms, hungry, tick, buf).is_some()),
        };
        Choice {
            action,
            thought,
            origin,
            at: (o.x as i32, o.y as i32),
            rng,
            flight: None,
            plan: Some(plan),
            mind,
        }
    }

    pub(super) fn perceive_all(
        &self,
        spatial: &SpatialIndex,
        animal_spatial: &SpatialIndex,
        awake: &[bool],
    ) -> Vec<Option<String>> {
        let night = self.is_night();
        let load = awake.iter().filter(|&&on| on).count() * crate::sim::par::HEAVY;
        crate::sim::par::map_with(
            self.organisms.len(),
            load,
            || (Vec::with_capacity(32), Vec::with_capacity(32)),
            |(perception_buf, animal_buf), i| {
                let org = &self.organisms[i];
                if !org.alive || !awake[i] {
                    return None;
                }
                let (ox, oy) = (org.x, org.y);
                animal_spatial.query_into(ox as i32, oy as i32, 8, animal_buf);
                let mut animal_near = false;
                let mut cursor = 0;
                while cursor < animal_buf.len() && !animal_near {
                    let count = (animal_buf.len() - cursor).min(4);
                    let mut xs = [0f32; 4];
                    let mut ys = [0f32; 4];
                    let mut alive = [false; 4];
                    for k in 0..count {
                        let animal = &self.wildlife.animals()[animal_buf[cursor + k]];
                        xs[k] = animal.x;
                        ys[k] = animal.y;
                        alive[k] = animal.alive;
                    }
                    let distance = crate::simd::l1_4(ox, oy, xs, ys);
                    animal_near = (0..count).any(|k| alive[k] && distance[k] <= 8.0);
                    cursor += count;
                }
                Some(
                    org.perceive_into(
                        &self.grid,
                        &self.organisms,
                        night,
                        animal_near,
                        spatial,
                        perception_buf,
                        self.organism_columns
                            .ready_for(self.organisms.len())
                            .then(|| self.organism_columns.neighbours()),
                        i,
                    ),
                )
            },
        )
    }

    pub(super) fn dormant_upkeep(
        &mut self,
        dormant: &[u64],
        spatial: &SpatialIndex,
        animal_spatial: &SpatialIndex,
    ) {
        let neighbours: Vec<(f32, f32, f32, bool)> = self
            .organisms
            .iter()
            .map(|o| (o.x, o.y, o.sickness.infection(), o.alive))
            .collect();
        let contagious = spatial.subset(|j| neighbours[j].3 && neighbours[j].2 >= 0.15);
        let climate = self.climate(self.is_night());
        let tick = self.tick_count;
        let racing = self.pace.stride() > 1;
        let grid = &self.grid;
        let animals = self.wildlife.animals();
        let load = dormant.iter().filter(|&&dt| dt > 0).count();
        let outcomes = crate::sim::par::map_mut(
            &mut self.organisms[..dormant.len()],
            load,
            || (Vec::with_capacity(32), Vec::with_capacity(32)),
            |(animal_buf, spatial_buf), i, o| {
                let dt = dormant[i];
                if dt == 0 || !o.alive {
                    return (false, false);
                }
                let (cx, cy) = (o.x as i32, o.y as i32);
                let tile = grid.get(cx, cy);
                verify_local_resource_memory(o, grid, cx, cy);
                verify_local_danger_memory(o, grid, animals, animal_spatial, animal_buf, cx, cy);
                let shelter = vitals::shelter_strength(grid, cx, cy);
                let in_water = tile == Tile::Water;
                if !in_water {
                    o.water_ticks = 0;
                }
                let mut fell_sick = false;
                if o.sickness.infection() < 0.8 || dt > 1 {
                    contagious.query_into(cx, cy, 2, spatial_buf);
                }
                let water_near = vitals::water_near(grid, cx, cy);
                let ritual = climate.night && o.knowledge.discoveries().has(Hot::Ritual);
                let fire_near = ritual && vitals::campfire_near(grid, cx, cy);
                let spread = if spatial_buf.is_empty() {
                    0.0
                } else {
                    vitals::caught_infection(o, i, tick, spatial_buf, |j| neighbours[j])
                        - o.sickness.infection()
                };
                let closed = spread == 0.0
                    && vitals::integrate_closed(
                        o,
                        dt,
                        tick,
                        shelter,
                        water_near,
                        tile == Tile::Fire,
                        ritual && fire_near,
                        &climate,
                        grid,
                        cx,
                        cy,
                    );
                if !closed && racing {
                    let mut left = dt;
                    while left > 0 {
                        let ticks = left.min(UPKEEP_CHUNK);
                        left -= ticks;
                        let at = tick - left;
                        vitals::upkeep_chunk(
                            o,
                            ticks,
                            at,
                            shelter,
                            water_near,
                            tile == Tile::Fire,
                            ritual && fire_near,
                            &climate.at(at),
                            grid,
                            cx,
                            cy,
                            upkeep_roll(at, i),
                        );
                        if !spatial_buf.is_empty() {
                            for back in (0..ticks).rev() {
                                if o.sickness.infection() >= 0.8 {
                                    break;
                                }
                                let caught =
                                    vitals::caught_infection(o, i, at - back, spatial_buf, |j| neighbours[j]);
                                fell_sick |= vitals::set_infection(o, caught);
                            }
                        }
                    }
                } else if !closed {
                    for back in (0..dt).rev() {
                        let at = tick - back;
                        let climate = climate.at(at);
                        vitals::shelter_comfort(o, shelter, || upkeep_roll(at, i));
                        vitals::drain_and_eat(o, water_near, &climate, shelter);
                        vitals::weather_and_sickness(o, grid, &climate, cx, cy, shelter);
                        if ritual {
                            vitals::ritual_warmth(o, fire_near);
                        }
                        if o.sickness.infection() < 0.8 {
                            let caught = vitals::caught_infection(o, i, at, spatial_buf, |j| neighbours[j]);
                            fell_sick |= vitals::set_infection(o, caught);
                        }
                        ageing::body_ageing(o, tile == Tile::Fire, at);
                    }
                }
                (in_water, fell_sick)
            },
        );
        for (i, (in_water, fell_sick)) in outcomes.into_iter().enumerate() {
            if fell_sick {
                self.history.sickness_events += 1;
            }
            if in_water {
                let (x, y) = (self.organisms[i].x as i32, self.organisms[i].y as i32);
                self.apply_water_fatigue(i, x, y);
            }
        }
    }

    pub(super) fn learn_from_the_tick(&mut self, spatial: &SpatialIndex) {
        let pending = self.people.take_pending_learning();
        let sim = &*self;
        let best = crate::sim::par::map_with(
            pending.len(),
            pending.len() * crate::sim::par::HEAVY,
            || (Vec::with_capacity(32), Vec::with_capacity(32)),
            |(perception_buf, spatial_buf), k| {
                let p = &pending[k];
                if p.terminal {
                    return 0.0;
                }
                let org = &sim.organisms[p.idx];
                let next = org.perceive_into(
                    &sim.grid,
                    &sim.organisms,
                    p.night,
                    p.animal_near,
                    spatial,
                    perception_buf,
                    None,
                    p.idx,
                );
                // What comes next is judged by the best they have to go on: this very situation, ones like it,
                // or what their tribe says of them.
                let general = crate::organism::organism::generalization_key(&next);
                let own = org.q_table.get(&next).map(|row| (row, 1.0));
                let like_it = || Some((org.q_table.get(general.as_ref()?)?, 0.8));
                let told = || {
                    let customs = sim.customs_of(org.lineage_id.as_str())?;
                    Some((customs.get(general.as_ref()?)?, 0.6))
                };
                // What only transfers counts when it promises something: an untried way is worth nothing yet.
                let promising = |&(row, trust): &(&crate::organism::organism::QRow, f32)| {
                    trust == 1.0 || row.iter().any(|&(_, v)| v > 0.0)
                };
                own.or_else(like_it)
                    .or_else(told)
                    .filter(promising)
                    .map_or(0.0, |(row, trust)| {
                        trust
                            * crate::sim::actions::best_next_q(
                                sim,
                                p.idx,
                                org.x as i32,
                                org.y as i32,
                                spatial,
                                spatial_buf,
                                row,
                            )
                    })
            },
        );
        for (p, best_next) in pending.into_iter().zip(best) {
            let lineage = self.organisms[p.idx].lineage_id;
            self.learn_custom(
                lineage.as_str(),
                &p.perception,
                p.action,
                p.reward,
                best_next,
                p.terminal,
            );
            let surprise = self.organisms[p.idx].learn_from_best_next(
                &p.perception,
                p.action,
                p.reward,
                best_next,
                Some(p.succeeded),
                p.terminal,
            );
            self.take_the_lesson(
                &p,
                p.reward + if p.terminal { 0.0 } else { 0.88 * best_next },
                surprise,
                spatial,
            );
        }
    }
}

fn lore_roll(name: &[u8], tick: u64, i: usize) -> u64 {
    name.iter()
        .copied()
        .chain(tick.to_le_bytes())
        .chain((i as u64).to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
        })
}

fn lore_in_order() -> &'static [&'static str] {
    static NAMES: std::sync::OnceLock<Vec<&'static str>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        let mut names = LORE.to_vec();
        names.sort_unstable();
        names
    })
}

fn lore_ids() -> &'static [u32] {
    static IDS: std::sync::OnceLock<Vec<u32>> = std::sync::OnceLock::new();
    IDS.get_or_init(|| {
        lore_in_order()
            .iter()
            .map(|name| crate::organism::organism::discovery_id(name))
            .collect()
    })
}

fn lore_known(ids: &[u32], discoveries: &crate::organism::organism::Discoveries) -> u64 {
    ids.iter()
        .enumerate()
        .filter(|&(_, &id)| discoveries.has_id(id))
        .fold(0u64, |known, (bit, _)| known | 1 << bit)
}

fn weathering_storm(o: &Organism, grid: &WorldGrid) -> bool {
    o.routine.is_some() && vitals::shelter_strength(grid, o.x as i32, o.y as i32) >= STORM_SHELTER
}

fn fording(o: &Organism, grid: &WorldGrid) -> bool {
    let route = o.route.borrow();
    o.water_ticks <= FORD_PATIENCE
        && route.steps.len() > route.next
        && grid.depth_at(o.x as i32, o.y as i32) <= FORD_DEPTH
}

fn stirs_others(action: usize) -> bool {
    matches!(action, 10 | 11 | 21)
}

pub(super) const DORMANT_ROUTINE_EVERY: u64 = 8;

fn upkeep_roll(tick: u64, idx: usize) -> f32 {
    let mut z = tick.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (idx as u64).wrapping_add(0xD1B5_4A32_D192_ED03);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^= z >> 31;
    (z >> 40) as f32 / (1u64 << 24) as f32
}

/// Locals that outlive a single phase of one organism's tick. A phase binds the
/// ones it needs on entry and writes back the ones it changed on exit.
pub(super) struct OrgFrame<'a> {
    pub(super) idx: usize,
    pub(super) population_slots_used: usize,
    pub(super) lineage_counts: &'a FxHashMap<crate::intern::Sym, usize>,
    pub(super) spatial: &'a SpatialIndex,
    pub(super) animal_spatial: &'a SpatialIndex,
    pub(super) org_idx_by_id: &'a FxHashMap<crate::intern::Sym, usize>,
    pub(super) lineage_members: &'a mut FxHashMap<crate::intern::Sym, Vec<usize>>,
    pub(super) spatial_buf: &'a mut Vec<usize>,
    pub(super) perception_buf: &'a mut Vec<usize>,
    pub(super) action: usize,
    pub(super) action_succeeded: bool,
    pub(super) animal_near: bool,
    pub(super) boredom: f32,
    pub(super) comfort: f32,
    pub(super) current_tile: Tile,
    pub(super) decision_origin: &'static str,
    pub(super) epsilon: f32,
    pub(super) fear_trait: f32,
    pub(super) is_unpartnered_adult: bool,
    pub(super) dormant: bool,
    pub(super) kin_count_2: usize,
    pub(super) kin_sum: f32,
    pub(super) lineage: String,
    pub(super) loneliness: f32,
    pub(super) movement_reward: f32,
    pub(super) new_thought: Option<String>,
    pub(super) night: bool,
    pub(super) ox: f32,
    pub(super) ox_2: f32,
    pub(super) oy: f32,
    pub(super) oy_2: f32,
    pub(super) perception: String,
    pub(super) pre_perception: Option<String>,
    pub(super) prev_energy: f32,
    pub(super) prev_hydration: f32,
    pub(super) prev_health: f32,
    pub(super) prev_inv_food: u8,
    pub(super) prev_inv_water: u8,
    pub(super) resilience: f32,
    pub(super) reward: f32,
    pub(super) signal_reward: f32,
    pub(super) storm_build: Option<(usize, Option<String>)>,
    pub(super) tc: u64,
    pub(super) threat_kind: AnimalKind,
    pub(super) wolf_threat: Option<(f32, f32, f32)>,
    /// The nearest threat is a summoned wolf: people run for shelter from further off.
    pub(super) threat_summoned: bool,
    /// The nearest summoned wolf within the alarm radius, whatever else is near (see `flight_threat`).
    pub(super) summoned_threat: Option<(f32, f32, f32)>,
    pub(super) plan: Option<DormantPlan>,
    pub(super) dt: u64,
}

/// The shared values of one person's turn, with every per-phase local at its starting value.
#[allow(clippy::too_many_arguments)]
fn new_frame<'a>(
    idx: usize,
    population_slots_used: usize,
    lineage_counts: &'a FxHashMap<crate::intern::Sym, usize>,
    spatial: &'a SpatialIndex,
    animal_spatial: &'a SpatialIndex,
    buffers: &'a mut TickBuffers,
    org_idx_by_id: &'a FxHashMap<crate::intern::Sym, usize>,
    lineage_members: &'a mut FxHashMap<crate::intern::Sym, Vec<usize>>,
) -> OrgFrame<'a> {
    let TickBuffers {
        spatial: spatial_buf,
        perception: perception_buf,
        ..
    } = buffers;
    OrgFrame {
        idx,
        population_slots_used,
        lineage_counts,
        spatial,
        animal_spatial,
        org_idx_by_id,
        lineage_members,
        spatial_buf,
        perception_buf,
        action: 0,
        action_succeeded: false,
        animal_near: false,
        boredom: 0.0,
        comfort: 0.0,
        current_tile: Tile::Grass,
        decision_origin: "",
        epsilon: 0.0,
        fear_trait: 0.0,
        is_unpartnered_adult: false,
        dormant: false,
        kin_count_2: 0,
        kin_sum: 0.0,
        lineage: String::new(),
        loneliness: 0.0,
        movement_reward: 0.0,
        new_thought: None,
        night: false,
        ox: 0.0,
        ox_2: 0.0,
        oy: 0.0,
        oy_2: 0.0,
        perception: String::new(),
        pre_perception: None,
        prev_energy: 0.0,
        prev_hydration: 0.0,
        prev_health: 0.0,
        prev_inv_food: 0,
        prev_inv_water: 0,
        resilience: 0.0,
        reward: 0.0,
        signal_reward: 0.0,
        storm_build: None,
        tc: 0,
        threat_kind: AnimalKind::Wolf,
        wolf_threat: None,
        threat_summoned: false,
        summoned_threat: None,
        plan: None,
        dt: 1,
    }
}

/// The shared, read-only part of a tick that every person's turn looks at.
pub(super) struct TurnContext<'a> {
    pub(super) lineage_counts: &'a FxHashMap<crate::intern::Sym, usize>,
    pub(super) spatial: &'a SpatialIndex,
    pub(super) animal_spatial: &'a SpatialIndex,
    pub(super) org_idx_by_id: &'a FxHashMap<crate::intern::Sym, usize>,
}

impl Simulation {
    /// The first part of a person's turn, run in order for everyone before anyone chooses: setup (their
    /// inner state, territory and grudges) and threats (what they perceive and what they flee).
    pub(super) fn org_sense(
        &mut self,
        idx: usize,
        population_slots_used: usize,
        cx: &TurnContext<'_>,
        buffers: &mut TickBuffers,
        lineage_members: &mut FxHashMap<crate::intern::Sym, Vec<usize>>,
        perception: Option<String>,
        look: &SenseLook,
        crowd: Option<crate::sim::people::wander::KinCrowd>,
    ) -> Sensed {
        let mut f = new_frame(
            idx,
            population_slots_used,
            cx.lineage_counts,
            cx.spatial,
            cx.animal_spatial,
            buffers,
            cx.org_idx_by_id,
            lineage_members,
        );
        f.pre_perception = perception;
        self.org_setup(&mut f, look);
        self.org_threats(&mut f, look, crowd);
        let sensed = f.take_sensed();
        self.org_ready_to_choose(&sensed);
        sensed
    }

    /// Everyone's choice, on all cores (see `sim::par`), from the world as the choosing begins. Each
    /// person draws on their own random numbers (see [`decide::choice_rng`]), so the choices do not
    /// depend on how the work is split.
    pub(super) fn choose_all(
        &self,
        sensed: &[Option<Sensed>],
        spatial: &SpatialIndex,
        tick_seed: u64,
    ) -> Vec<Option<Choice>> {
        let people = crate::organism::people_index::PeopleIndex::build(&self.organisms);
        let hungry = spatial.subset(|i| self.organisms[i].energy < social::FOOD_RECIPIENT_ENERGY);
        let load: usize = sensed
            .iter()
            .flatten()
            .map(|s| if s.dormant { 1 } else { crate::sim::par::HEAVY })
            .sum();
        crate::sim::par::map_with(
            sensed.len(),
            load,
            || (Vec::with_capacity(256), Vec::with_capacity(32)),
            |(available, nearby), i| {
                let s = sensed[i].as_ref()?;
                if s.dormant {
                    return Some(self.dormant_choice(
                        s,
                        decide::choice_rng(tick_seed, s.idx),
                        spatial,
                        &hungry,
                        nearby,
                    ));
                }
                Some(self.org_choose(
                    s,
                    spatial,
                    available,
                    nearby,
                    decide::choice_rng(tick_seed, s.idx),
                    people.as_ref(),
                ))
            },
        )
    }

    /// The rest of a person's turn, in order: their choice counts, then act, vitals, ageing, bonds,
    /// learning, routines, pairing and mortality. Values that outlive a phase travel in [`OrgFrame`].
    #[allow(clippy::too_many_arguments)]
    pub(super) fn org_turn(
        &mut self,
        sensed: Sensed,
        mut choice: Choice,
        population_slots_used: usize,
        cx: &TurnContext<'_>,
        buffers: &mut TickBuffers,
        lineage_members: &mut FxHashMap<crate::intern::Sym, Vec<usize>>,
    ) {
        let mut f = new_frame(
            sensed.idx,
            population_slots_used,
            cx.lineage_counts,
            cx.spatial,
            cx.animal_spatial,
            buffers,
            cx.org_idx_by_id,
            lineage_members,
        );
        let sensed_dormant = sensed.dormant;
        let sensed_strangers = sensed.strangers_near;
        f.dt = sensed.dt;
        f.dormant = sensed_dormant;
        f.put_sensed(sensed);
        // Others may have acted since sensing. Attribute only health changes
        // during this person's own turn to their decision.
        f.prev_health = self.organisms[f.idx].health;
        // Health below zero is a death already dealt (a meteor, a lightning strike, a bomb): it goes
        // straight to mortality, before a hurt clamped to zero and a little rest could undo it.
        if self.organisms[f.idx].health < 0.0 {
            self.org_mortality(&mut f);
            return;
        }
        let dormant = sensed_dormant;
        // Follow an assigned shift between labour beats instead of wandering
        // off each tick. Danger, urgent needs and player orders take priority.
        let worker = &self.organisms[f.idx];
        let destination = worker
            .journey
            .as_ref()
            .filter(|j| {
                j.description == crate::sim::settlements::migration::SETTLING
                    && j.expires_at >= self.tick_count
            })
            .map(|j| j.target);
        if let Some(target) = destination.or_else(|| {
            self.settlements
                .construction_shift()
                .get(&worker.id)
                .map(|&(_, target)| target)
        }) {
            if choice.flight.is_none()
                && worker.directive_until <= self.tick_count
                && worker.energy > 0.30
                && worker.hydration > 0.30
                && worker.health > 0.35
                && worker.fear_level < 0.5
                && !decide::retreating(choice.thought.as_deref())
                && worker
                    .journey
                    .as_ref()
                    .is_none_or(|j| destination.is_some() || j.description.starts_with("going to build a "))
            {
                let at_site = (worker.x - target.0 as f32).abs() + (worker.y - target.1 as f32).abs() <= 1.5;
                let action = if at_site {
                    Some(HOLD)
                } else {
                    worker.dry_way(crate::organism::mind::Purpose::Roam, target, &self.grid)
                };
                if let Some(action) = action {
                    choice.action = action;
                    choice.thought = None;
                    choice.origin = if destination.is_some() {
                        "settlement"
                    } else {
                        "construction"
                    };
                    choice.plan = None;
                    choice.mind = crate::organism::mind::IntentOp::Keep;
                }
            }
        }
        let f_holds = choice.action == HOLD;
        let mut fled = choice.flight.is_some();
        f.plan = choice.plan.take();
        if f_holds {
            self.apply_mind(f.idx, choice.mind, dormant);
        }
        if !f_holds {
            if self.pace.stride() > 1 && self.voyage_of(f.idx).is_none() {
                self.finish_round(f.idx, &mut choice);
            }
            self.org_apply_choice(&mut f, choice);
            fled |= decide::retreating(f.new_thought.as_deref());
            self.org_act(&mut f);
            // Breaking ice and filling a canteen is one visit, and so is a drink that tastes foul. Clean
            // open water retains the existing repeated-drink and infection accounting.
            let source = (f.action == DRINK)
                .then(|| {
                    let o = &self.organisms[f.idx];
                    self.grid.drink_at(o.x as i32, o.y as i32)
                })
                .flatten();
            let one_visit =
                source.is_some_and(|(x, y)| self.grid.get(x, y) == Tile::Ice || self.grid.looks_foul(x, y));
            let repeats = if one_visit {
                1
            } else if !dormant && self.pace.stride() > 1 && CARRIED_WORK.contains(&f.action) {
                self.turn_every()
            } else {
                f.dt
            };
            let spared = drinks_spared(self.pace.stride(), f.action, repeats);
            // Crossings and sleep are single decisions. Recheck the person's
            // surroundings before another crossing or rest period.
            if f.action >= 8
                && !once_per_decision(f.action)
                && !matches!(f.action, FORD_RIVER | HERD_ANIMALS | DEEP_REST | NAP | WEIR)
            {
                for _ in 1..repeats - spared {
                    self.org_act(&mut f);
                }
            }
            if spared > 0 {
                if let Some(water) = source {
                    self.nature.draw_water(water, spared as u32);
                    let o = &mut self.organisms[f.idx];
                    o.sickness
                        .set_infection(infection_after_drinks(o.sickness.infection(), spared));
                }
            }
        } else if let Some(thought) = choice.thought.as_deref() {
            self.organisms[f.idx].think(thought, self.tick_count);
        }
        if self.pace.stride() > 1 {
            // Nobody carries wood home off a boat.
            fled |= self.voyage_of(f.idx).is_some();
            self.use_up_armful(f.idx, fled);
            if !dormant {
                f.dt = self.turn_every();
            }
        }
        if self.organisms[f.idx].energy < 0.28
            && (self.organisms[f.idx].energy < 0.12
                || crate::sim::pace::town_lod::due(self.tick_count, f.dt, 60, f.idx as u64))
        {
            crate::sim::settlements::village_stores::emergency_pickup(self, f.idx);
        }
        self.org_vitals(&mut f);
        if dormant {
            let tick = self.tick_count;
            let roll = (tick ^ (f.idx as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                .wrapping_mul(0xBF58_476D_1CE4_E5B9)
                >> 32;
            if sensed_strangers
                && tick.saturating_sub(self.organisms[f.idx].conflict.last_challenged()) >= CHALLENGE_COOLDOWN
                && roll % 1000 < DORMANT_CHALLENGE_PER_MILLE * f.dt
            {
                crate::sim::people::social::challenge_stranger(
                    f.idx,
                    &mut self.organisms,
                    f.spatial,
                    tick,
                    &mut self.events,
                    &mut self.history,
                );
            }
            self.org_routines(&mut f);
            self.org_pairing(&mut f);
            self.org_mortality(&mut f);
            return;
        }
        self.org_ageing(&mut f);
        self.org_bonds(&mut f);
        self.org_learning(&mut f);
        self.org_routines(&mut f);
        self.org_pairing(&mut f);
        self.org_mortality(&mut f);
    }

    /// One person's whole turn on its own: sense, choose and act. The tick runs these parts for everyone
    /// in three passes instead (see `Simulation::tick`); this is for tests of a single turn.
    #[cfg(test)]
    #[allow(clippy::too_many_arguments)]
    pub(super) fn tick_organism(
        &mut self,
        idx: usize,
        population_slots_used: usize,
        lineage_counts: &FxHashMap<crate::intern::Sym, usize>,
        spatial: &SpatialIndex,
        animal_spatial: &SpatialIndex,
        buffers: &mut TickBuffers,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
        lineage_members: &mut FxHashMap<crate::intern::Sym, Vec<usize>>,
    ) {
        let cx = TurnContext {
            lineage_counts,
            spatial,
            animal_spatial,
            org_idx_by_id,
        };
        let mut awake = vec![false; self.organisms.len()];
        awake[idx] = true;
        let looks = self.sense_looks(&awake, spatial, animal_spatial, org_idx_by_id);
        let crowds = self.kin_crowds(spatial, lineage_members, &awake);
        let sensed = self.org_sense(
            idx,
            population_slots_used,
            &cx,
            buffers,
            lineage_members,
            None,
            &looks[idx],
            crowds[idx],
        );
        let rng = decide::choice_rng(self.rng.random(), idx);
        let choice = {
            let mut available = Vec::new();
            self.org_choose(&sensed, spatial, &mut available, &mut buffers.spatial, rng, None)
        };
        self.org_turn(
            sensed,
            choice,
            population_slots_used,
            &cx,
            buffers,
            lineage_members,
        );
        self.learn_from_the_tick(spatial);
    }
}

#[cfg(test)]
mod lore_tests {
    use super::*;

    #[test]
    fn the_lore_mask_holds_exactly_the_core_discoveries_known_in_name_order() {
        let names = lore_in_order();
        assert!(names.windows(2).all(|w| w[0] < w[1]));
        let known: crate::organism::organism::Discoveries = [
            "aaa",
            "fire",
            "medicine",
            "zzz",
            "language",
            "trap",
            "fishing_net",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        let mask = lore_known(lore_ids(), &known);
        let from_mask: Vec<&str> = (0..names.len())
            .filter(|&b| mask & (1 << b) != 0)
            .map(|b| names[b])
            .collect();
        let plain: Vec<&str> = known
            .iter()
            .map(String::as_str)
            .filter(|d| LORE.contains(d))
            .collect();
        assert_eq!(from_mask, plain);
    }
}

#[cfg(test)]
mod drink_tests {
    use super::*;

    #[test]
    fn only_a_racing_drink_past_the_limit_is_spared() {
        assert_eq!(drinks_spared(1, DRINK, 512), 0);
        assert_eq!(drinks_spared(256, DRINK, 512), 512 - RACING_DRINKS);
        assert_eq!(drinks_spared(256, DRINK, RACING_DRINKS), 0);
        assert_eq!(drinks_spared(256, DRINK, 8), 0);
        assert_eq!(drinks_spared(256, CARRIED_WORK[0], 512), 0);
    }

    #[test]
    fn spared_drinks_still_clear_an_infection_down_to_its_floor() {
        let mut one_by_one = 0.3f32;
        for _ in 0..480 {
            if one_by_one > 0.01 {
                one_by_one *= 0.94;
            }
        }
        let cleared = infection_after_drinks(0.3, 480);
        assert_eq!(cleared.to_bits(), one_by_one.to_bits());
        assert!(cleared <= 0.01 && cleared > 0.0094);
        assert_eq!(infection_after_drinks(0.3, 2), 0.3 * 0.94 * 0.94);
        assert_eq!(infection_after_drinks(0.005, 480), 0.005);
        assert_eq!(infection_after_drinks(0.3, 0), 0.3);
    }
}

#[cfg(test)]
mod mind_tests {
    use super::*;
    use crate::sim::actions::SWIM_ACROSS;
    use crate::sim::tribes::eras::Era;
    use crate::world::tiles::Tile;

    #[test]
    fn washing_only_reduces_new_exposure_during_the_wash_window() {
        let mut sim = Simulation::new(42);
        let o = &mut sim.organisms[0];
        o.sickness.set_infection(0.3);
        o.washed = Some((100, 175));
        let exposed = |at| vitals::caught_infection(o, 0, at, &[1], |_| (o.x, o.y, 0.8, true));
        let baseline = exposed(99) - o.sickness.infection();
        assert!(baseline > 0.);
        assert!((exposed(100) - o.sickness.infection() - baseline * 0.75).abs() < 1e-6);
        assert_eq!(exposed(174), exposed(100));
        assert_eq!(exposed(175), exposed(99));
    }

    #[test]
    fn a_dormant_person_keeps_walking_to_their_goal_and_wakes_when_an_errand_is_done() {
        use crate::organism::mind::{Intent, IntentOp, Purpose};
        let mut sim = Simulation::new(5);
        sim.tick_n(50);
        while sim.is_night() || sim.nature.weather().kind >= 2 {
            sim.tick_count += 1;
            sim.nature.weather_mut().kind = 0;
        }
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        for x in 100..=130 {
            for y in 95..=105 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        let tick = sim.tick_count;
        {
            let o = &mut sim.organisms[idx];
            o.x = 105.0;
            o.y = 100.0;
            o.water_ticks = 0;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.intent = Some(Intent::new(
                Purpose::Roam,
                (105, 100),
                (120, 100),
                1,
                None,
                "taking a walk",
                tick,
            ));
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let hungry = spatial.subset(|_| false);
        let choose = |sim: &Simulation| {
            let sensed = sim.dormant_sensed(idx, false, 1);
            sim.dormant_choice(
                &sensed,
                decide::choice_rng(1, idx),
                &spatial,
                &hungry,
                &mut Vec::new(),
            )
        };
        let walking = choose(&sim);
        assert_eq!(walking.action, 3);
        assert_eq!(walking.mind, IntentOp::Keep);
        sim.organisms[idx].x = 119.0;
        let there = choose(&sim);
        assert_eq!(there.mind, IntentOp::Rethink);
        sim.apply_mind(idx, there.mind, true);
        assert!(sim.organisms[idx].intent.is_none());
        assert!(sim.organisms[idx].rethink);
    }

    fn perform(sim: &mut Simulation, idx: usize, action: usize, dt: u64, energy: f32, meals: u8) -> u64 {
        {
            let o = &mut sim.organisms[idx];
            o.x = 105.0;
            o.y = 100.0;
            o.water_ticks = 0;
            o.energy = energy;
            o.belongings.set_food(meals);
            o.belongings.tools_mut().remove("winter_provisions");
            o.hydration = 0.9;
            o.health = 1.0;
            o.belongings.set_stone(0);
            o.intent = None;
            o.wander_target = Some((109, 100));
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let animal_spatial = SpatialIndex::build_animals(sim.wildlife.animals(), 10);
        let lineage_counts = growth::lineage_population_slots(&sim.organisms);
        let org_idx_by_id = crate::sim::test_support::living_index(&sim.organisms);
        let mut lineage_members = lineage_member_index(&sim.organisms);
        let mut buffers = TickBuffers::new();
        let cx = TurnContext {
            lineage_counts: &lineage_counts,
            spatial: &spatial,
            animal_spatial: &animal_spatial,
            org_idx_by_id: &org_idx_by_id,
        };
        let sensed = sim.dormant_sensed(idx, false, dt);
        let choice = Choice {
            action,
            thought: None,
            origin: "dormant_routine",
            at: (105, 100),
            rng: decide::choice_rng(1, idx),
            flight: None,
            plan: None,
            mind: crate::organism::mind::IntentOp::Keep,
        };
        let slots = growth::population_slots_used(&sim.organisms);
        sim.org_turn(sensed, choice, slots, &cx, &mut buffers, &mut lineage_members);
        u64::from(sim.organisms[idx].belongings.stone())
    }

    #[test]
    fn a_long_step_repeats_quarry_work_but_only_attempts_one_swim() {
        let mut sim = Simulation::new(5);
        sim.tick_n(50);
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        for x in 100..=110 {
            for y in 95..=105 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        sim.grid.set(106, 100, Tile::Rock);
        let quarried = |sim: &mut Simulation, dt, energy, meals| perform(sim, idx, 29, dt, energy, meals);
        let one = quarried(&mut sim, 1, 0.9, 0);
        assert!(one >= 1, "nothing was quarried");
        let long = quarried(&mut sim, 48, 0.9, 0);
        assert!(long >= 48, "a 48-tick step quarried {long} stone");
        quarried(&mut sim, 48, 0.10, 1);
        assert_eq!(
            sim.organisms[idx].belongings.food(),
            1,
            "a safe shift spent a meal"
        );
        quarried(&mut sim, 48, 0.05, 1);
        assert!(sim.organisms[idx].alive, "starved while carrying a meal");
        assert_eq!(sim.organisms[idx].belongings.food(), 0);
        assert!(sim.organisms[idx].energy > 0.2);
        quarried(&mut sim, 48, 0.001, 1);
        assert!(sim.organisms[idx].alive, "the first action exhausted the worker");
        assert_eq!(sim.organisms[idx].belongings.food(), 0);

        sim.grid.set(106, 100, Tile::Water);
        sim.grid.depth[WorldGrid::idx(106, 100)] = 0.1;
        sim.organisms[idx].age = sim.organisms[idx].max_age / 2;
        sim.organisms[idx].sickness.set_infection(0.);
        sim.organisms[idx].journey = None;
        perform(&mut sim, idx, SWIM_ACROSS, 1, 0.9, 1);
        let after_swim = sim.organisms[idx].energy;
        assert!(
            (0.85..0.87).contains(&after_swim),
            "expected one swim, got {after_swim}"
        );
        perform(&mut sim, idx, SWIM_ACROSS, 64, 0.9, 1);
        assert!(
            sim.organisms[idx].alive,
            "one swim decision exhausted a rested swimmer"
        );
        assert_eq!(sim.organisms[idx].belongings.food(), 1);
        assert_eq!(sim.organisms[idx].energy, after_swim);
        assert_eq!(sim.organisms[idx].x, 107.);
        perform(&mut sim, idx, FORD_RIVER, 64, 0.9, 1);
        assert_eq!(sim.organisms[idx].x, 107.);
        assert!((0.88..0.89).contains(&sim.organisms[idx].energy));

        sim.grid.set(106, 100, Tile::Hut);
        for (action, relief) in [(NAP, 0.15), (DEEP_REST, 0.20)] {
            sim.organisms[idx].fear_level = 0.;
            sim.organisms[idx].sleep_debt = 0.9;
            perform(&mut sim, idx, action, 64, 0.6, 1);
            assert!((sim.organisms[idx].sleep_debt - (0.9 - relief)).abs() < 1e-5);
            assert_eq!(sim.organisms[idx].belongings.food(), 1);
        }

        sim.grid.set(106, 100, Tile::Ice);
        sim.nature.water_use_mut().clear();
        sim.organisms[idx].belongings.set_water(0);
        let capacity = sim.organisms[idx].carry_max().min(255) as u8;
        perform(&mut sim, idx, DRINK, 64, 0.9, 1);
        assert_eq!(sim.organisms[idx].belongings.water(), capacity.min(4));
        assert_eq!(sim.nature.water_use().get(&(106, 100)), Some(&1));
        assert_eq!(sim.grid.get(106, 100), Tile::Ice);
        sim.organisms[idx].belongings.set_water(capacity - 1);
        perform(&mut sim, idx, DRINK, 1, 0.9, 1);
        assert_eq!(sim.organisms[idx].belongings.water(), capacity);
        assert_eq!(sim.nature.water_use().get(&(106, 100)), Some(&2));
        sim.grid.set(105, 101, Tile::Water);
        perform(&mut sim, idx, DRINK, 1, 0.9, 1);
        assert_eq!(sim.nature.water_use().get(&(105, 101)), Some(&1));
        assert_eq!(sim.nature.water_use().get(&(106, 100)), Some(&2));

        // Nobody digs a well through the road; on open sand they strike water in the end.
        for (road, strikes) in [
            (crate::world::grid::ROAD_TRACK, false),
            (crate::world::grid::ROAD_NONE, true),
        ] {
            sim.grid.set(105, 100, Tile::Sand);
            sim.grid.road[WorldGrid::idx(105, 100)] = road;
            for _ in 0..200 {
                if sim.grid.get(105, 100) == Tile::Sand {
                    perform(&mut sim, idx, 18, 1, 0.9, 1);
                }
            }
            assert_eq!(sim.grid.get(105, 100) == Tile::Water, strikes, "road {road}");
        }
    }

    #[test]
    fn a_priest_fasts_and_sacrifices_once_in_a_64_tick_step() {
        use crate::sim::settlements::buildings::{Building, BuildingKind};
        let mut sim = Simulation::new(5);
        sim.tick_n(50);
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        crate::sim::test_support::grass_patch(&mut sim.grid, 100..=110, 95..=105);
        let lineage = sim.organisms[idx].lineage_id;
        sim.tribes.enter_era(lineage, Era::Stone);
        let mut shrine = Building::new(
            9_001,
            BuildingKind::Shrine,
            105,
            100,
            Some(lineage.to_string()),
            0,
        );
        shrine.condition = 1.0;
        sim.settlements.buildings_mut().push(shrine);
        {
            let o = &mut sim.organisms[idx];
            o.age = 2000;
            o.max_age = 4000;
            o.belongings.set_specialty(Some("priest".into()));
            o.discover("ritual");
        }
        let fast = 464;
        let sacrifice = 204;

        perform(&mut sim, idx, fast, 1, 0.9, 0);
        let one_fast = sim.organisms[idx].energy;
        assert!(
            (0.84..0.86).contains(&one_fast),
            "expected one fast, got {one_fast}"
        );
        perform(&mut sim, idx, fast, 64, 0.9, 0);
        assert!(
            sim.organisms[idx].alive,
            "one decision to fast starved a fed priest"
        );
        assert!(
            sim.organisms[idx].energy > 0.7,
            "fasted more than once: {}",
            sim.organisms[idx].energy
        );

        perform(&mut sim, idx, sacrifice, 64, 0.9, 6);
        assert_eq!(
            sim.organisms[idx].belongings.food(),
            5,
            "one offering takes one meal"
        );

        perform(&mut sim, idx, fast, 1, 0.2, 0);
        assert!(sim.organisms[idx].energy > 0.19, "someone weak does not fast");
    }

    #[test]
    fn an_errand_waits_for_morning() {
        use crate::sim::people::routine::{Group, Routine};
        let mut sim = Simulation::new(5);
        sim.nature.weather_mut().kind = 0;
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        for x in 90..=130 {
            for y in 90..=110 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        {
            let o = &mut sim.organisms[idx];
            o.x = 100.0;
            o.y = 100.0;
            o.home_x = 100.0;
            o.home_y = 100.0;
            o.water_ticks = 0;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.intent = None;
            o.journey = None;
            o.work = None;
            o.last_action = Some(17);
            o.wander_target = Some((112, 100));
            o.routine = Some(Routine {
                day: 5,
                group: Group::Worker,
                season: 0,
                home: (100, 100),
                play: (103, 100),
                workshop: None,
                work_spot: None,
                gather: None,
                school: None,
                festival: None,
                centre: Some((100, 100)),
                water: None,
            });
        }
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let hungry = spatial.subset(|_| false);
        let choose = |sim: &Simulation| {
            let sensed = sim.dormant_sensed(idx, false, 1);
            sim.dormant_choice(
                &sensed,
                decide::choice_rng(1, idx),
                &spatial,
                &hungry,
                &mut Vec::new(),
            )
            .action
        };
        sim.tick_count = 5 * crate::sim::cosmos::DAY_LENGTH + 560;
        assert!(sim.is_night());
        assert!(choose(&sim) >= 8, "set out on an errand in the night");
        sim.tick_count = 5 * crate::sim::cosmos::DAY_LENGTH + 200;
        assert!(!sim.is_night());
        assert_eq!(choose(&sim), 3, "the errand is walked by day");
    }

    /// Sand with one person at (105, 100), foul water at (106, 100) and, when asked, clean water at (98, 100).
    fn by_foul_water(tile: Tile, clean: bool) -> (Simulation, usize) {
        use crate::sim::nature::waters::Fouled;
        let mut sim = Simulation::new(5);
        sim.tick_n(50);
        sim.nature.weather_mut().kind = 0;
        sim.tick_count = 5 * 600 + 200;
        for x in 80..=130 {
            for y in 80..=120 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        sim.grid.set(106, 100, tile);
        if clean {
            sim.grid.set(98, 100, Tile::Water);
        }
        sim.set_fouled(vec![Fouled {
            at: [106, 100],
            level: 0.8,
        }]);
        let o = &mut sim.organisms[idx];
        (o.x, o.y, o.water_ticks) = (105.0, 100.0, 0);
        o.belongings.set_water(0);
        o.sickness.set_infection(0.0);
        (o.routine, o.journey, o.work) = (None, None, None);
        o.water_memory.clear();
        o.danger_memory.clear();
        (sim, idx)
    }

    #[test]
    fn someone_on_an_errand_does_not_stop_for_foul_water_with_clean_water_in_sight() {
        use crate::organism::mind::{Intent, Purpose};
        for (clean, drinks) in [(true, false), (false, true)] {
            let (mut sim, idx) = by_foul_water(Tile::Water, clean);
            let tick = sim.tick_count;
            let o = &mut sim.organisms[idx];
            (o.energy, o.hydration) = (0.9, 0.5);
            let walk = Intent::new(
                Purpose::Roam,
                (105, 100),
                (105, 115),
                1,
                None,
                "taking a walk",
                tick,
            );
            o.intent = Some(walk);
            let spatial = SpatialIndex::build(&sim.organisms, 10);
            let hungry = spatial.subset(|_| false);
            let sensed = sim.dormant_sensed(idx, false, 1);
            let rng = decide::choice_rng(1, idx);
            let choice = sim.dormant_choice(&sensed, rng, &spatial, &hungry, &mut Vec::new());
            assert_eq!(choice.action == DRINK, drinks, "clean water in sight: {clean}");
        }
    }

    #[test]
    fn foul_water_sickens_through_the_ice_too_and_counts_once_a_drink() {
        for tile in [Tile::Water, Tile::Ice] {
            let (mut sim, idx) = by_foul_water(tile, false);
            perform(&mut sim, idx, DRINK, 64, 0.9, 1);
            assert_eq!(sim.nature.waters().stats.foul_drinks, 1, "{tile:?}");
            assert!(sim.organisms[idx].sickness.infection() > 0.1, "{tile:?}");
            assert!(sim.organisms[idx].hydration > 0.9, "{tile:?}");
            // Clean water beside it is the one they drink.
            sim.organisms[idx].sickness.set_infection(0.0);
            sim.grid.set(105, 101, Tile::Water);
            perform(&mut sim, idx, DRINK, 64, 0.9, 1);
            assert_eq!(sim.nature.waters().stats.foul_drinks, 1, "{tile:?}");
        }
    }

    #[test]
    fn a_flood_drives_people_all_the_way_to_dry_ground() {
        let (mut sim, idx) = by_foul_water(Tile::Sand, false);
        sim.set_fouled(Vec::new());
        // Back to when they were last seen to, or the days between are all taken from them at once.
        sim.tick_count = 50;
        sim.wildlife.clear_animals();
        for i in 0..sim.organisms.len() {
            if i != idx {
                sim.organisms[i].alive = false;
            }
        }
        // Dry ground is three tiles off, nearer than a wander target is kept for.
        for x in 100..=107 {
            for y in 80..=120 {
                sim.grid.set(x, y, Tile::Flooded);
                sim.nature.flood((x, y, u64::MAX));
            }
        }
        let o = &mut sim.organisms[idx];
        (o.energy, o.hydration, o.health, o.fear_level) = (0.9, 0.9, 0.9, 0.3);
        (o.age, o.max_age) = (6_000, 20_000);
        o.intent = None;
        o.water.flee_to(Some((108, 100)));
        for _ in 0..5 {
            if sim.organisms[idx].x < 108.0 {
                sim.tick();
            }
        }
        let o = &sim.organisms[idx];
        assert!(o.alive, "died of {}", o.death_cause);
        assert_eq!(
            sim.grid.get(o.x as i32, o.y as i32),
            Tile::Sand,
            "{} {}",
            o.x,
            o.y
        );
        sim.tick();
        assert_eq!(sim.organisms[idx].water.escape(), None);
    }

    #[test]
    fn a_quiet_traveller_who_left_a_cairn_walks_on() {
        let mut sim = Simulation::new(5);
        sim.nature.weather_mut().kind = 0;
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        for x in 90..=150 {
            for y in 90..=110 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        sim.tick_count = 5 * crate::sim::cosmos::DAY_LENGTH + 200;
        let tick = sim.tick_count;
        let o = &mut sim.organisms[idx];
        (o.x, o.y) = (100.0, 100.0);
        (o.home_x, o.home_y) = (30.0, 100.0);
        o.water_ticks = 0;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.intent = None;
        o.work = None;
        o.routine = None;
        o.begin_journey((140, 100), "exploring distant land", tick);
        o.last_action = Some(1486);
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let hungry = spatial.subset(|_| false);
        let sensed = sim.dormant_sensed(idx, false, 1);
        let next = sim.dormant_choice(
            &sensed,
            decide::choice_rng(1, idx),
            &spatial,
            &hungry,
            &mut Vec::new(),
        );
        assert_eq!(next.action, 3, "still leaving a cairn");
    }

    #[test]
    fn a_long_step_makes_one_spear_and_wears_an_axe_once_for_every_tree() {
        use crate::organism::gear::Gear;
        let mut sim = Simulation::new(5);
        sim.tick_n(50);
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        crate::sim::test_support::grass_patch(&mut sim.grid, 100..=110, 95..=105);
        let o = &mut sim.organisms[idx];
        o.age = o.max_age / 2;
        o.belongings.tools_mut().clear();
        o.discover("spear");
        o.belongings.set_wood(9);
        perform(&mut sim, idx, 51, 64, 0.9, 0);
        assert_eq!(
            sim.organisms[idx].belongings.tools().get("spear"),
            Some(&1),
            "one decision, one spear"
        );
        assert_eq!(sim.organisms[idx].belongings.wood(), 8);

        let o = &mut sim.organisms[idx];
        o.belongings.set_wood(0);
        assert!(o.receive_gear(Gear::Axe, 0));
        *sim.people.gear_tally_mut() = Default::default();
        perform(&mut sim, idx, 27, 64, 0.9, 0);
        let axe = Gear::Axe as usize;
        let felled = sim.people.gear_tally().work[2][1].landed;
        let worn = u64::from(sim.organisms[idx].gear_worn[axe])
            + sim.people.gear_tally().broken[axe] * u64::from(Gear::Axe.uses());
        assert!(felled >= 4, "a 64-tick step felled {felled} trees");
        assert_eq!(worn, felled);
        assert!([1480, 1484, 1486, 1487, 118, 220]
            .into_iter()
            .all(once_per_decision));
    }

    #[test]
    fn a_craft_is_done_once_in_a_long_working_day_and_not_taken_up_again() {
        use crate::organism::skills::Skill;
        use crate::sim::people::daily_work::WorkPlan;
        use crate::sim::people::routine::{Group, Routine};
        let mut sim = Simulation::new(5);
        sim.nature.weather_mut().kind = 0;
        sim.tick_count = 5 * crate::sim::cosmos::DAY_LENGTH + 200;
        let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
        for x in 100..=110 {
            for y in 95..=105 {
                sim.grid.set(x, y, Tile::Sand);
            }
        }
        let until = sim.tick_count + 400;
        let o = &mut sim.organisms[idx];
        o.age = o.max_age / 2;
        o.belongings.tools_mut().clear();
        o.discover("spear");
        o.journey = None;
        o.belongings.set_wood(9);
        o.routine = Some(Routine {
            day: 5,
            group: Group::Worker,
            season: 0,
            home: (105, 100),
            play: (105, 100),
            workshop: None,
            work_spot: Some((105, 100)),
            gather: None,
            school: None,
            festival: None,
            centre: Some((105, 100)),
            water: None,
        });
        for skill in [
            Skill::Fishing,
            Skill::Woodcutting,
            Skill::Quarrying,
            Skill::Hunting,
            Skill::Farming,
            Skill::Foraging,
        ] {
            let plan = WorkPlan {
                skill,
                spot: (105, 100),
                until,
                harvest: false,
                misses: 0,
            };
            assert!(!once_per_decision(plan.action().0), "{skill:?} is a job");
            sim.organisms[idx].work = Some(plan);
        }
        perform(&mut sim, idx, 51, 64, 0.9, 0);
        assert_eq!(sim.organisms[idx].belongings.tools().get("spear"), Some(&1));
        assert_eq!(
            sim.organisms[idx].belongings.wood(),
            8,
            "wood went into more than one spear"
        );

        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let hungry = spatial.subset(|_| false);
        for at_work in [true, false] {
            let o = &mut sim.organisms[idx];
            o.last_action = Some(51);
            o.wander_target = None;
            if !at_work {
                (o.work, o.routine) = (None, None);
            }
            let sensed = sim.dormant_sensed(idx, false, 64);
            let next = sim.dormant_choice(
                &sensed,
                decide::choice_rng(1, idx),
                &spatial,
                &hungry,
                &mut Vec::new(),
            );
            assert_ne!(next.action, 51, "at work: {at_work}");
        }
    }
}
