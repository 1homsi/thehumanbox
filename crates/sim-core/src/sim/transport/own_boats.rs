//! Rafts and canoes. Whoever makes one leaves it on the bank where it was built, and it belongs to them and
//! their family, and to anyone of the tribe while its keeper is elsewhere. With one there they cross water
//! too wide or too deep to wade, a few tiles at a time, in any weather but a storm, and take someone along.
//! The boat stays on the bank where they landed: to use it again they must be there. Storms wreck boats,
//! and old ones rot.
//!
//! Path planning still treats water as closed. A crossing is one deliberate step from bank to bank, like a
//! ford (see `actions/exploration/crossing.rs`). Town ferries and harbour boats are separate.

use crate::organism::organism::Organism;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::simulation::Simulation;
use crate::sim::transport::transportation::{Keeper, TransportKind, Vehicle};
use crate::world::grid::TrailKind;
use crate::world::tiles::Tile;
use rand::RngExt;

/// Marks a turn spent on one's own boat: the person keeps the errand they are on.
pub(crate) const ORIGIN: &str = "own_boat";
/// Where a crossing lands, how wide the water is, and the food it is for, if any.
type Crossing = ((i32, i32), i32, Option<(i32, i32)>);
const SIDES: [(i32, i32); 4] = [(0, -1), (0, 1), (-1, 0), (1, 0)];
/// Widest water a raft and a canoe cross, in tiles, and how much a paddle adds.
const RAFT_RANGE: i32 = 3;
const CANOE_RANGE: i32 = 4;
const PADDLE_RANGE: i32 = 2;
/// How far someone walks to their boat.
const WALK: i32 = 6;
/// How far from the landing they look for food worth crossing for.
const FAR_BANK: i32 = 8;
const MOST_BOATS: usize = 64;
/// One boat for this many people of a tribe.
const PEOPLE_A_BOAT: usize = 6;
const LOOK_AFTER_EVERY: u64 = 300;
/// Chance each time that a storm takes a raft, or a canoe, off the bank.
const STORM_TAKES_RAFT: f32 = 0.08;
const STORM_TAKES_CANOE: f32 = 0.04;
const RAFT_LASTS: u64 = 2 * crate::sim::cosmos::YEAR_LENGTH_TICKS;
const CANOE_LASTS: u64 = 6 * crate::sim::cosmos::YEAR_LENGTH_TICKS;

fn steps(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// May use the boat of `keeper`: the keeper, their partner and their children.
fn family(o: &Organism, keeper: &str) -> bool {
    o.id == keeper
        || o.partner_id.as_deref() == Some(keeper)
        || o.parent_id == keeper
        || o.father_id.as_deref() == Some(keeper)
}

/// Widest water this person crosses in a raft or a canoe.
fn range(o: &Organism, raft: bool) -> i32 {
    let hull = if raft { RAFT_RANGE } else { CANOE_RANGE };
    let paddle = o.knowledge.discoveries().contains("paddle");
    hull + if paddle { PADDLE_RANGE } else { 0 }
}

/// What someone does with a boat they may use.
enum Trip {
    /// Walk a step nearer to it.
    Down(usize),
    Over(Crossing),
}

fn close(v: &Vehicle, at: (i32, i32), reach: i32) -> bool {
    (v.x - at.0).abs().max((v.y - at.1).abs()) <= reach
}

/// Where they are bound for, if anywhere.
fn bound_for(o: &Organism) -> Option<(i32, i32)> {
    o.intent
        .as_ref()
        .map(|i| i.target)
        .or(o.journey.as_ref().map(|j| j.target))
        .or(o.wander_target)
}

impl Simulation {
    /// The far banks a boat of this range reaches from `from`, straight across.
    fn landings(&self, from: (i32, i32), range: i32) -> impl Iterator<Item = ((i32, i32), i32)> + '_ {
        SIDES.into_iter().filter_map(move |(dx, dy)| {
            let mut width = 0;
            loop {
                let (x, y) = (from.0 + dx * (width + 1), from.1 + dy * (width + 1));
                let tile = self.grid.get(x, y);
                if tile == Tile::Water && self.grid.hazard_at(x, y) < 0.45 {
                    width += 1;
                    if width > range {
                        return None;
                    }
                } else {
                    let lands = width > 0 && tile.road_ground() && self.grid.hazard_at(x, y) < 0.45;
                    return lands.then_some(((x, y), width));
                }
            }
        })
    }

    /// Someone has made a raft or a canoe: it lies on the bank beside them. False when their family has one
    /// already, or there is no far bank here to reach with it.
    pub(crate) fn leave_boat(&mut self, idx: usize, raft: bool) -> bool {
        let o = &self.organisms[idx];
        let (tribe, here) = (o.lineage_id, (o.x as i32, o.y as i32));
        let mut kept = 0;
        let mut of_tribe = 0;
        for v in &self.transport.vehicles {
            let Some(keeper) = &v.keeper else { continue };
            // One left far away is as good as gone to the person who made it.
            if o.id == keeper.id && !close(v, here, 2 * WALK) {
                continue;
            }
            if family(o, &keeper.id) {
                return false;
            }
            kept += 1;
            of_tribe += usize::from(tribe == v.owner_lineage.as_str());
        }
        if kept >= MOST_BOATS {
            return false;
        }
        let people = self
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == tribe)
            .count();
        if of_tribe * PEOPLE_A_BOAT >= people {
            return false;
        }
        let range = range(o, raft);
        let slip = std::iter::once((0, 0))
            .chain(crate::organism::organism::DIRECTIONS)
            .map(|(dx, dy)| (here.0 + dx, here.1 + dy))
            .find(|&(x, y)| {
                self.grid.get(x, y).road_ground() && self.landings((x, y), range).next().is_some()
            });
        let Some((x, y)) = slip else {
            return false;
        };
        let me = self.organisms[idx].id.to_string();
        self.transport
            .vehicles
            .retain(|v| v.keeper.as_ref().is_none_or(|k| k.id != me));
        let keeper = Keeper {
            id: self.organisms[idx].id.to_string(),
            raft,
            built: self.tick_count,
        };
        self.transport.vehicles.push(Vehicle {
            id: self.transport.next_vehicle_id,
            kind: TransportKind::Boat,
            owner_lineage: tribe.to_string(),
            x,
            y,
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: self.tick_count,
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: Some(keeper),
        });
        self.transport.next_vehicle_id += 1;
        self.nature.waters_mut().stats.boats_made += 1;
        true
    }

    /// Food near the landing, for someone hungry with nothing to eat on their own side.
    fn food_over_there(&self, o: &Organism, landing: (i32, i32)) -> Option<(i32, i32)> {
        if o.energy >= 0.6 || o.inv_food > 0 || o.nearest_visible(&self.grid, Tile::Food, FAR_BANK).is_some()
        {
            return None;
        }
        (-FAR_BANK..=FAR_BANK)
            .flat_map(|dx| (-FAR_BANK..=FAR_BANK).map(move |dy| (landing.0 + dx, landing.1 + dy)))
            .filter(|&(x, y)| self.grid.get(x, y) == Tile::Food)
            .min_by_key(|&at| (steps(at, landing), at))
    }

    /// A tribe shares its boats: one whose keeper is not about is there for anyone of theirs to take.
    fn lent(&self, o: &Organism, v: &Vehicle, keeper: &str) -> bool {
        o.lineage_id == v.owner_lineage.as_str()
            && !self
                .organisms
                .iter()
                .any(|k| k.alive && k.id == keeper && close(v, (k.x as i32, k.y as i32), WALK))
    }

    /// Someone who knows the craft and carries wood, stopped by water with their errand on the far side,
    /// builds the boat that gets them there.
    fn build_to_cross(&mut self, idx: usize) -> bool {
        let o = &self.organisms[idx];
        if o.inv_wood == 0 {
            return false;
        }
        let here = (o.x as i32, o.y as i32);
        let raft = !o.knowledge.discoveries().contains("canoe");
        if raft && !o.knowledge.discoveries().contains("raft") {
            return false;
        }
        let Some(goal) = bound_for(o) else {
            return false;
        };
        let worth_it = self
            .landings(here, range(o, raft))
            .any(|(landing, width)| steps(here, goal) - steps(landing, goal) > width);
        if !worth_it || !self.leave_boat(idx, raft) {
            return false;
        }
        self.organisms[idx].inv_wood -= 1;
        true
    }

    /// Already aboard a ferry or another boat.
    fn aboard(&self, o: &Organism) -> bool {
        self.transport
            .vehicles
            .iter()
            .any(|v| v.occupants.iter().any(|id| o.id == id.as_str()))
    }

    /// What this boat is good for to them now: None when it is not ready, takes them nowhere they want to
    /// go, or lies where they cannot walk to it.
    fn trip_in(&self, idx: usize, boat: usize) -> Option<Trip> {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        let v = &self.transport.vehicles[boat];
        if self.tick_count < v.ready_tick {
            return None;
        }
        let from = (v.x, v.y);
        let raft = v.keeper.as_ref().is_some_and(|k| k.raft);
        let goal = bound_for(o);
        let home = (o.home_x as i32, o.home_y as i32);
        let homeward = self.is_night() || o.inv_food > 0 || goal.is_none();
        // Worth it only when the far bank is nearer by more than the water between.
        let nearer =
            |to: (i32, i32), landing: (i32, i32), width: i32| steps(here, to) - steps(landing, to) > width;
        let mut best: Option<Crossing> = None;
        for (landing, width) in self.landings(from, range(o, raft)) {
            let food = self.food_over_there(o, landing);
            let wanted = food.is_some()
                || goal.is_some_and(|g| nearer(g, landing, width))
                || (homeward && nearer(home, landing, width));
            if wanted && best.as_ref().is_none_or(|b| width < b.1) {
                best = Some((landing, width, food));
            }
        }
        let crossing = best?;
        if (from.0 - here.0).abs().max((from.1 - here.1).abs()) > 1 {
            if o.route.borrow().recently_blocked(from) {
                return None;
            }
            let action = o.toward(from, &self.grid);
            let (dx, dy) = *crate::organism::organism::DIRECTIONS.get(action)?;
            let next = (here.0 + dx, here.1 + dy);
            let tile = self.grid.get(next.0, next.1);
            let dry = tile.walkable() && !self.grid.is_wet(tile, next.0, next.1);
            return dry.then_some(Trip::Down(action));
        }
        Some(Trip::Over(crossing))
    }

    /// A turn on one's own boat: down to it, or across the water in it. None when they have no boat here or
    /// no reason to cross.
    pub(crate) fn own_boat_action(&mut self, idx: usize) -> Option<(usize, Option<String>, &'static str)> {
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        if self.nature.weather().kind == 2
            || matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
            || o.mounted_vehicle.is_some()
            || o.water_ticks > 0
            || o.energy < 0.25
            || o.health < 0.35
            || o.fear_level > 0.6
            || o.water.escape().is_some()
        {
            return None;
        }
        if self.aboard(o) {
            return None;
        }
        let ours: Vec<usize> = (0..self.transport.vehicles.len())
            .filter(|&i| {
                let v = &self.transport.vehicles[i];
                v.keeper
                    .as_ref()
                    .is_some_and(|k| close(v, here, WALK) && (family(o, &k.id) || self.lent(o, v, &k.id)))
            })
            .collect();
        let (boat, trip) = if ours.is_empty() && self.build_to_cross(idx) {
            let boat = self.transport.vehicles.len() - 1;
            (boat, self.trip_in(idx, boat)?)
        } else {
            ours.into_iter()
                .find_map(|boat| Some((boat, self.trip_in(idx, boat)?)))?
        };
        let (landing, width, food) = match trip {
            Trip::Down(action) => return Some((action, Some("going down to the boat".into()), ORIGIN)),
            Trip::Over(crossing) => crossing,
        };
        let from = (self.transport.vehicles[boat].x, self.transport.vehicles[boat].y);
        let passenger = self.passenger(idx, from, landing);
        let now = self.tick_count;
        for i in std::iter::once(idx).chain(passenger) {
            let o = &mut self.organisms[i];
            o.x = landing.0 as f32;
            o.y = landing.1 as f32;
            o.route = Default::default();
            o.water_ticks = 0;
        }
        if let Some(i) = passenger {
            self.organisms[i].think("a passenger in the boat", now);
            self.nature.waters_mut().stats.passengers += 1;
        }
        let o = &mut self.organisms[idx];
        o.energy -= 0.006 * width as f32;
        if food.is_some() {
            o.wander_target = food;
        }
        let v = &mut self.transport.vehicles[boat];
        (v.x, v.y) = landing;
        v.ready_tick = now + 10 * width as u64;
        self.grid.leave_trail(landing.0, landing.1, TrailKind::Path, 0.8);
        self.nature.waters_mut().stats.boat_crossings += 1;
        Some((22, Some("paddling across".into()), ORIGIN))
    }

    /// Someone of the same tribe waiting at the boat who is better off on the far bank: a small child of the
    /// paddler, or a person whose own errand lies over there.
    fn passenger(&self, idx: usize, from: (i32, i32), landing: (i32, i32)) -> Option<usize> {
        let me = &self.organisms[idx];
        self.organisms
            .iter()
            .enumerate()
            .find(|(i, o)| {
                let at = (o.x as i32, o.y as i32);
                if *i == idx
                    || !o.alive
                    || o.lineage_id != me.lineage_id
                    || o.mounted_vehicle.is_some()
                    || (at.0 - from.0).abs().max((at.1 - from.1).abs()) > 2
                {
                    return false;
                }
                let small = matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child);
                let goal = bound_for(o);
                let better_off = (small && family(o, &me.id))
                    || goal.is_some_and(|g| steps(at, g) - steps(landing, g) > steps(from, landing));
                better_off && !self.aboard(o)
            })
            .map(|(i, _)| i)
    }

    /// Storms take boats off the bank, old ones rot, and a dead keeper's boat goes to their family.
    pub(crate) fn tick_own_boats(&mut self) {
        let now = self.tick_count;
        let beats = crate::sim::beat::beats(now, LOOK_AFTER_EVERY, 0);
        if beats == 0 || self.transport.vehicles.iter().all(|v| v.keeper.is_none()) {
            return;
        }
        for i in (0..self.transport.vehicles.len()).rev() {
            let v = &self.transport.vehicles[i];
            let Some(keeper) = v.keeper.clone() else {
                continue;
            };
            let (at, tribe) = ((v.x, v.y), v.owner_lineage.clone());
            let lasts = if keeper.raft { RAFT_LASTS } else { CANOE_LASTS };
            let takes = if keeper.raft {
                STORM_TAKES_RAFT
            } else {
                STORM_TAKES_CANOE
            };
            let lost = self.nature.weather().kind == 2
                && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(takes, beats);
            let alive = self.organisms.iter().find(|o| o.alive && o.id == keeper.id);
            if lost {
                if let Some(o) = self.organisms.iter_mut().find(|o| o.alive && o.id == keeper.id) {
                    o.think("the storm took our boat", now);
                    o.log_event("lost a boat to a storm".into());
                }
                self.nature.waters_mut().stats.boats_wrecked += 1;
                self.transport.vehicles.remove(i);
                continue;
            }
            let stranded = !self.grid.get(at.0, at.1).walkable();
            if stranded || now.saturating_sub(keeper.built) > lasts {
                self.transport.vehicles.remove(i);
                continue;
            }
            if alive.is_some() {
                continue;
            }
            let heir = self
                .organisms
                .iter()
                .filter(|o| o.alive && tribe == o.lineage_id.as_str() && family(o, &keeper.id))
                .max_by_key(|o| (o.partner_id.as_deref() == Some(keeper.id.as_str()), o.age))
                .map(|o| o.id.to_string());
            match heir {
                Some(id) => self.transport.vehicles[i].keeper = Some(Keeper { id, ..keeper }),
                None => {
                    self.transport.vehicles.remove(i);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::grid::WorldGrid;

    /// Grass with a river `width` tiles across from x = 101, and one person on its west bank who is bound
    /// for the far side.
    fn riverside(width: i32) -> Simulation {
        let mut sim = Simulation::new(42);
        sim.wildlife.clear_animals();
        sim.transport.vehicles.clear();
        sim.settlements.buildings.clear();
        sim.nature.weather_mut().kind = 0;
        sim.tick_count = 1_000;
        for y in 80..=120 {
            for x in 80..=130 {
                let i = WorldGrid::idx(x, y);
                sim.grid.set(x, y, Tile::Grass);
                (sim.grid.hazard[i], sim.grid.depth[i]) = (0.0, 0.0);
            }
            for x in 101..101 + width {
                sim.grid.set(x, y, Tile::Water);
                sim.grid.depth[WorldGrid::idx(x, y)] = 0.8;
            }
        }
        sim.organisms.truncate(8);
        let tribe = sim.organisms[0].lineage_id;
        for o in &mut sim.organisms {
            (o.x, o.y, o.home_x, o.home_y) = (90.0, 90.0, 90.0, 90.0);
            (o.age, o.max_age, o.lineage_id) = (6_000, 20_000, tribe);
            (o.energy, o.health, o.hydration, o.fear_level) = (0.9, 1.0, 1.0, 0.0);
            (o.wander_target, o.intent, o.journey) = (None, None, None);
        }
        (sim.organisms[0].x, sim.organisms[0].y) = (100.0, 100.0);
        sim.organisms[0].wander_target = Some((118, 100));
        sim
    }

    #[test]
    fn someone_with_a_canoe_crosses_a_river_and_someone_without_does_not() {
        let mut sim = riverside(3);
        assert!(sim.own_boat_action(0).is_none());
        assert!(sim.leave_boat(0, false));
        let (_, thought, origin) = sim.own_boat_action(0).expect("they have a boat here");
        assert_eq!((thought.as_deref(), origin), (Some("paddling across"), ORIGIN));
        assert_eq!((sim.organisms[0].x, sim.organisms[0].y), (104.0, 100.0));
        let boat = &sim.transport.vehicles[0];
        assert_eq!((boat.x, boat.y), (104, 100), "the boat is on the far bank now");
        // A neighbour may take it only while its keeper is away, and a stranger never.
        sim.tick_count += 1_000;
        let o = &mut sim.organisms[1];
        (o.x, o.y, o.wander_target) = (104.0, 100.0, Some((82, 100)));
        assert!(sim.own_boat_action(1).is_none());
        (sim.organisms[0].x, sim.organisms[0].y) = (120.0, 100.0);
        let tribe = sim.organisms[1].lineage_id;
        sim.organisms[1].lineage_id = "strangers".into();
        assert!(sim.own_boat_action(1).is_none());
        sim.organisms[1].lineage_id = tribe;
        assert!(sim.own_boat_action(1).is_some());
        assert_eq!(sim.organisms[1].x, 100.0);
    }

    #[test]
    fn a_boatbuilder_stopped_by_a_river_builds_and_crosses() {
        for (wood, knows, crosses) in [(1, true, true), (0, true, false), (1, false, false)] {
            let mut sim = riverside(2);
            let o = &mut sim.organisms[0];
            *o.knowledge.discoveries_mut() = Default::default();
            o.inv_wood = wood;
            if knows {
                o.discover("raft");
            }
            assert_eq!(sim.own_boat_action(0).is_some(), crosses, "{wood} wood, {knows}");
            assert_eq!(sim.transport.vehicles.len(), usize::from(crosses));
            assert_eq!(sim.organisms[0].inv_wood, wood - u8::from(crosses));
        }
        let mut sim = riverside(2);
        sim.organisms[0].discover("raft");
        sim.organisms[0].inv_wood = 1;
        sim.organisms[0].wander_target = Some((90, 100));
        assert!(sim.own_boat_action(0).is_none(), "nothing over there for them");
    }

    #[test]
    fn a_boat_waits_out_a_storm_and_does_not_reach_across_a_lake() {
        let mut sim = riverside(3);
        assert!(sim.leave_boat(0, false));
        sim.nature.weather_mut().kind = 2;
        assert!(sim.own_boat_action(0).is_none(), "nobody paddles in a storm");
        let mut lake = riverside(9);
        assert!(!lake.leave_boat(0, false), "no far bank to reach");
    }

    #[test]
    fn a_child_at_the_boat_comes_along() {
        let mut sim = riverside(2);
        assert!(sim.leave_boat(0, true));
        let id = sim.organisms[0].id.to_string();
        let child = &mut sim.organisms[1];
        (child.x, child.y, child.age, child.parent_id) = (99.0, 100.0, 1_200, id);
        assert!(sim.own_boat_action(0).is_some());
        assert_eq!(sim.organisms[1].x, 103.0);
    }

    #[test]
    fn storms_wreck_boats_and_a_family_inherits_one() {
        let mut sim = riverside(3);
        assert!(sim.leave_boat(0, true));
        let id = sim.organisms[0].id.to_string();
        sim.organisms[1].parent_id = id;
        sim.organisms[0].alive = false;
        sim.tick_count = 1_200;
        sim.tick_own_boats();
        let keeper = sim.transport.vehicles[0].keeper.clone().expect("still kept");
        assert_eq!(keeper.id, sim.organisms[1].id.to_string());
        sim.nature.weather_mut().kind = 2;
        for _ in 0..400 {
            sim.tick_count += LOOK_AFTER_EVERY;
            sim.transport.vehicles.iter_mut().for_each(|v| {
                if let Some(k) = &mut v.keeper {
                    k.built = sim.tick_count;
                }
            });
            sim.tick_own_boats();
        }
        assert!(sim.transport.vehicles.is_empty(), "no boat outlasts every storm");
        assert_eq!(sim.nature.waters().stats.boats_wrecked, 1);
    }

    #[test]
    fn a_boat_and_its_keeper_survive_a_save() {
        let mut sim = riverside(3);
        assert!(sim.leave_boat(0, false));
        let saved = serde_json::to_string(&sim.to_save_state()).unwrap();
        let loaded = Simulation::from_save(42, serde_json::from_str(&saved).unwrap());
        assert_eq!(
            loaded.transport.vehicles[0].keeper,
            sim.transport.vehicles[0].keeper
        );
    }

    #[test]
    fn a_paddle_counts_when_a_boat_is_built() {
        for (width, paddle, crosses) in [(5, true, true), (5, false, false), (7, true, false)] {
            let mut sim = riverside(width);
            let o = &mut sim.organisms[0];
            *o.knowledge.discoveries_mut() = Default::default();
            o.discover("canoe");
            o.inv_wood = 1;
            if paddle {
                o.discover("paddle");
            }
            assert_eq!(
                sim.own_boat_action(0).is_some(),
                crosses,
                "{width} wide, paddle {paddle}"
            );
        }
    }

    #[test]
    fn a_boat_that_cannot_make_the_crossing_does_not_hide_one_that_can() {
        let mut sim = riverside(4);
        assert!(sim.leave_boat(0, false));
        let mut raft = sim.transport.vehicles[0].clone();
        raft.id += 1;
        raft.keeper = Some(Keeper {
            id: "someone far away".into(),
            raft: true,
            built: 0,
        });
        sim.transport.vehicles.insert(0, raft);
        assert!(
            sim.own_boat_action(0).is_some(),
            "the raft is too short for this river"
        );
        assert_eq!(sim.organisms[0].x, 105.0);

        let mut sim = riverside(3);
        assert!(sim.leave_boat(0, false));
        let mut wet = sim.transport.vehicles[0].clone();
        wet.id += 1;
        wet.ready_tick = sim.tick_count + 100;
        sim.transport.vehicles.insert(0, wet);
        assert!(sim.own_boat_action(0).is_some(), "the first boat is not ready");
    }

    #[test]
    fn nobody_leaves_a_ferry_for_a_boat_beside_it() {
        let mut sim = riverside(2);
        assert!(sim.leave_boat(0, true));
        let (parent, id) = (sim.organisms[0].id.to_string(), sim.organisms[1].id.to_string());
        let child = &mut sim.organisms[1];
        (child.x, child.y, child.age, child.parent_id) = (99.0, 100.0, 1_200, parent.clone());
        let mut ferry = sim.transport.vehicles[0].clone();
        (ferry.id, ferry.keeper, ferry.occupants) = (ferry.id + 1, None, vec![id]);
        sim.transport.vehicles.push(ferry);
        sim.transport.vehicles[1].occupants.push(parent);
        assert!(sim.own_boat_action(0).is_none(), "they are aboard themselves");
        sim.transport.vehicles[1].occupants.pop();
        assert!(sim.own_boat_action(0).is_some());
        assert_eq!(sim.organisms[1].x, 99.0, "the child stays aboard the ferry");
        assert_eq!(sim.nature.waters().stats.passengers, 0);
    }
}
