//! Rafts and canoes. Whoever makes one leaves it on the bank where it was built, and it belongs to them and
//! their family, and to anyone of the tribe while its keeper is elsewhere. With one there they cross water
//! too wide or too deep to wade, a few tiles at a time, in any weather but a storm, and take someone along.
//! The boat stays on the bank where they landed: to use it again they must be there. Storms wreck boats,
//! and old ones rot.
//!
//! Path planning still treats water as closed. A crossing is one deliberate step from bank to bank, like a
//! ford (see `actions/exploration/crossing.rs`). Town ferries and harbour boats are separate.

use super::ports::*;

use super::transportation::{Keeper, TransportKind, Vehicle};
use crate::intern::Sym;
use crate::world::tiles::Tile;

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

/// Everyone with the id of a boat's keeper, as of `tick`, among the first `upto` people.
#[derive(Default)]
pub(crate) struct KeeperSeats {
    tick: u64,
    upto: usize,
    seats: Vec<usize>,
}

fn steps(a: (i32, i32), b: (i32, i32)) -> i32 {
    (a.0 - b.0).abs() + (a.1 - b.1).abs()
}

/// May use the boat of `keeper`: the keeper, their partner and their children.
fn family(o: &impl Traveller, keeper: &str) -> bool {
    o.id() == keeper || o.partner() == Some(keeper) || o.parent() == keeper || o.father() == Some(keeper)
}

/// Widest water this person crosses in a raft or a canoe.
fn range(o: &impl Traveller, raft: bool) -> i32 {
    let hull = if raft { RAFT_RANGE } else { CANOE_RANGE };
    let paddle = o.knows("paddle");
    hull + if paddle { PADDLE_RANGE } else { 0 }
}

/// What someone does with a boat they may use.
pub(crate) enum Trip {
    /// Walk a step nearer to it.
    Down(usize),
    Over(Crossing),
}

fn close(v: &Vehicle, at: (i32, i32), reach: i32) -> bool {
    (v.x - at.0).abs().max((v.y - at.1).abs()) <= reach
}

/// Where they are bound for, if anywhere.
fn bound_for(o: &impl Traveller) -> Option<(i32, i32)> {
    o.intent().or(o.journey().map(|j| j.target)).or(o.wander_target())
}

pub(crate) trait OwnBoatsRules: World {
    /// The far banks a boat of this range reaches from `from`, straight across.
    fn landings(&self, from: (i32, i32), range: i32) -> impl Iterator<Item = ((i32, i32), i32)> + '_ {
        SIDES.into_iter().filter_map(move |(dx, dy)| {
            let mut width = 0;
            loop {
                let (x, y) = (from.0 + dx * (width + 1), from.1 + dy * (width + 1));
                let tile = self.land().get(x, y);
                if tile == Tile::Water && self.land().hazard_at(x, y) < 0.45 {
                    width += 1;
                    if width > range {
                        return None;
                    }
                } else {
                    let lands = width > 0 && tile.road_ground() && self.land().hazard_at(x, y) < 0.45;
                    return lands.then_some(((x, y), width));
                }
            }
        })
    }

    /// Someone has made a raft or a canoe: it lies on the bank beside them. False when their family has one
    /// already, or there is no far bank here to reach with it.
    fn leave_boat(&mut self, idx: usize, raft: bool) -> bool {
        let o = &self.people()[idx];
        let (tribe, here) = (o.lineage_id(), (o.x() as i32, o.y() as i32));
        let mut kept = 0;
        let mut of_tribe = 0;
        for v in &self.network().vehicles {
            let Some(keeper) = &v.keeper else { continue };
            // One left far away is as good as gone to the person who made it.
            if o.id() == keeper.id && !close(v, here, 2 * WALK) {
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
        // Only whether the tribe has more people than its boats carry matters, so stop at the first one over.
        let enough = self
            .people()
            .iter()
            .filter(|o| o.lineage_id() == tribe && o.alive())
            .nth(of_tribe * PEOPLE_A_BOAT)
            .is_none();
        if enough {
            return false;
        }
        let range = range(o, raft);
        let slip = std::iter::once((0, 0))
            .chain(DIRECTIONS)
            .map(|(dx, dy)| (here.0 + dx, here.1 + dy))
            .find(|&(x, y)| {
                self.land().get(x, y).road_ground() && self.landings((x, y), range).next().is_some()
            });
        let Some((x, y)) = slip else {
            return false;
        };
        let me = self.people()[idx].id().to_string();
        self.network_mut()
            .vehicles
            .retain(|v| v.keeper.as_ref().is_none_or(|k| k.id != me));
        let keeper = Keeper {
            id: self.people()[idx].id().to_string(),
            raft,
            built: self.now(),
        };
        let vehicle = Vehicle {
            id: self.network().next_vehicle_id,
            kind: TransportKind::Boat,
            owner_lineage: tribe.to_string(),
            x,
            y,
            occupants: Vec::new(),
            cargo: 0,
            route: Vec::new(),
            ready_tick: self.now(),
            harbour: None,
            bound_for: None,
            ferry: None,
            rail_line: None,
            keeper: Some(keeper),
        };
        self.network_mut().vehicles.push(vehicle);
        self.network_mut().next_vehicle_id += 1;
        self.boats_made();
        true
    }

    /// Food near the landing, for someone hungry with nothing to eat on their own side.
    fn food_over_there(&self, idx: usize, o: &impl Traveller, landing: (i32, i32)) -> Option<(i32, i32)> {
        if o.energy() >= 0.6 || o.inv_food() > 0 || self.sees_food(idx, FAR_BANK) {
            return None;
        }
        (-FAR_BANK..=FAR_BANK)
            .flat_map(|dx| (-FAR_BANK..=FAR_BANK).map(move |dy| (landing.0 + dx, landing.1 + dy)))
            .filter(|&(x, y)| self.land().get(x, y) == Tile::Food)
            .min_by_key(|&at| (steps(at, landing), at))
    }

    /// May take this boat, which is near: it is their family's, or their tribe's and its keeper is not about.
    /// A tribe shares its boats.
    fn may_take(&mut self, idx: usize, boat: usize) -> bool {
        let (o, v) = (&self.people()[idx], &self.network().vehicles[boat]);
        let Some(keeper) = &v.keeper else {
            return false;
        };
        if family(o, &keeper.id) {
            return true;
        }
        o.lineage_id() == v.owner_lineage.as_str() && !self.keeper_about(boat)
    }

    /// The keeper of this boat is alive and within a walk of it. Asked on most turns near a boat, so everyone
    /// with the keeper's id is found once a tick; ids are short, and two people can share one.
    fn keeper_about(&mut self, boat: usize) -> bool {
        let (now, people) = (self.now(), self.people().len());
        let v = &self.network().vehicles[boat];
        let id = v.id;
        let known = self.network().keeper_seats.get(&id);
        // Within a tick people are only added, at the end of the list.
        let current = known.filter(|k| k.tick == now && k.upto <= people);
        let from = current.map_or(0, |k| k.upto);
        if current.is_none() || from < people {
            let keeper = v.keeper.as_ref().and_then(|k| Sym::existing(&k.id));
            let found: Vec<usize> = (from..people)
                .filter(|&i| Some(self.people()[i].id()) == keeper)
                .collect();
            let known = self.network_mut().keeper_seats.entry(id).or_default();
            if from == 0 {
                known.seats.clear();
            }
            known.seats.extend(found);
            (known.tick, known.upto) = (now, people);
        }
        let v = &self.network().vehicles[boat];
        self.network().keeper_seats[&id].seats.iter().any(|&i| {
            let k = &self.people()[i];
            k.alive() && close(v, (k.x() as i32, k.y() as i32), WALK)
        })
    }

    /// Someone who knows the craft and carries wood, stopped by water with their errand on the far side,
    /// builds the boat that gets them there.
    fn build_to_cross(&mut self, idx: usize) -> bool {
        let o = &self.people()[idx];
        if o.inv_wood() == 0 {
            return false;
        }
        let here = (o.x() as i32, o.y() as i32);
        let Some(goal) = bound_for(o) else {
            return false;
        };
        // Most people are nowhere near water, which is quicker to see than what they know.
        let by_water = SIDES
            .iter()
            .any(|&(dx, dy)| self.land().get(here.0 + dx, here.1 + dy) == Tile::Water);
        if !by_water {
            return false;
        }
        let raft = !o.knows("canoe");
        if raft && !o.knows("raft") {
            return false;
        }
        let worth_it = self
            .landings(here, range(o, raft))
            .any(|(landing, width)| steps(here, goal) - steps(landing, goal) > width);
        if !worth_it || !self.leave_boat(idx, raft) {
            return false;
        }
        let left = self.people()[idx].inv_wood() - 1;
        self.people_mut()[idx].set_inv_wood(left);
        true
    }

    /// Already aboard a ferry or another boat.
    fn aboard(&self, o: &impl Traveller) -> bool {
        self.network()
            .vehicles
            .iter()
            .any(|v| v.occupants.iter().any(|id| o.id() == id.as_str()))
    }

    /// What this boat is good for to them now: None when it is not ready, takes them nowhere they want to
    /// go, or lies where they cannot walk to it.
    fn trip_in(&self, idx: usize, boat: usize) -> Option<Trip> {
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        let v = &self.network().vehicles[boat];
        if self.now() < v.ready_tick {
            return None;
        }
        let from = (v.x, v.y);
        let raft = v.keeper.as_ref().is_some_and(|k| k.raft);
        let goal = bound_for(o);
        let home = (o.home_x() as i32, o.home_y() as i32);
        let homeward = self.night() || o.inv_food() > 0 || goal.is_none();
        // Worth it only when the far bank is nearer by more than the water between.
        let nearer =
            |to: (i32, i32), landing: (i32, i32), width: i32| steps(here, to) - steps(landing, to) > width;
        let mut best: Option<Crossing> = None;
        for (landing, width) in self.landings(from, range(o, raft)) {
            let food = self.food_over_there(idx, o, landing);
            let wanted = food.is_some()
                || goal.is_some_and(|g| nearer(g, landing, width))
                || (homeward && nearer(home, landing, width));
            if wanted && best.as_ref().is_none_or(|b| width < b.1) {
                best = Some((landing, width, food));
            }
        }
        let crossing = best?;
        if (from.0 - here.0).abs().max((from.1 - here.1).abs()) > 1 {
            if o.blocked(from) {
                return None;
            }
            let action = self.toward(idx, from);
            let (dx, dy) = *DIRECTIONS.get(action)?;
            let next = (here.0 + dx, here.1 + dy);
            let tile = self.land().get(next.0, next.1);
            let dry = tile.walkable() && !self.land().is_wet(tile, next.0, next.1);
            return dry.then_some(Trip::Down(action));
        }
        Some(Trip::Over(crossing))
    }

    /// A turn on one's own boat: down to it, or across the water in it. None when they have no boat here or
    /// no reason to cross.
    fn own_boat_action(&mut self, idx: usize) -> Option<(usize, Option<String>, &'static str)> {
        let o = &self.people()[idx];
        let here = (o.x() as i32, o.y() as i32);
        if self.storm()
            || o.child()
            || o.travel().mounted_vehicle().is_some()
            || o.water_ticks() > 0
            || o.energy() < 0.25
            || o.health() < 0.35
            || o.fear_level() > 0.6
            || o.escaping()
        {
            return None;
        }
        if self.aboard(o) {
            return None;
        }
        let mut ours: Vec<usize> = (0..self.network().vehicles.len())
            .filter(|&i| {
                let v = &self.network().vehicles[i];
                v.keeper.is_some() && close(v, here, WALK)
            })
            .collect();
        ours.retain(|&i| self.may_take(idx, i));
        let (boat, trip) = if ours.is_empty() && self.build_to_cross(idx) {
            let boat = self.network().vehicles.len() - 1;
            (boat, self.trip_in(idx, boat)?)
        } else {
            ours.into_iter()
                .find_map(|boat| Some((boat, self.trip_in(idx, boat)?)))?
        };
        let (landing, width, food) = match trip {
            Trip::Down(action) => return Some((action, Some("going down to the boat".into()), ORIGIN)),
            Trip::Over(crossing) => crossing,
        };
        let from = (self.network().vehicles[boat].x, self.network().vehicles[boat].y);
        let passenger = self.passenger(idx, from, landing);
        let now = self.now();
        for i in std::iter::once(idx).chain(passenger) {
            let o = &mut self.people_mut()[i];
            o.set_x(landing.0 as f32);
            o.set_y(landing.1 as f32);
            o.reset_route();
            o.set_water_ticks(0);
        }
        if let Some(i) = passenger {
            self.people_mut()[i].think("a passenger in the boat", now);
            self.passengers();
        }
        let o = &mut self.people_mut()[idx];
        o.set_energy(o.energy() - 0.006 * width as f32);
        if food.is_some() {
            o.wander(food);
        }
        let v = &mut self.network_mut().vehicles[boat];
        (v.x, v.y) = landing;
        v.ready_tick = now + 10 * width as u64;
        self.land_mut().leave_trail(landing.0, landing.1, 0.8);
        self.boat_crossings();
        Some((22, Some("paddling across".into()), ORIGIN))
    }

    /// Someone of the same tribe waiting at the boat who is better off on the far bank: a small child of the
    /// paddler, or a person whose own errand lies over there.
    fn passenger(&self, idx: usize, from: (i32, i32), landing: (i32, i32)) -> Option<usize> {
        let me = &self.people()[idx];
        self.people()
            .iter()
            .enumerate()
            .find(|(i, o)| {
                let at = (o.x() as i32, o.y() as i32);
                if *i == idx
                    || !o.alive()
                    || o.lineage_id() != me.lineage_id()
                    || o.travel().mounted_vehicle().is_some()
                    || (at.0 - from.0).abs().max((at.1 - from.1).abs()) > 2
                {
                    return false;
                }
                let small = o.child();
                let goal = bound_for(*o);
                let better_off = (small && family(*o, &me.id()))
                    || goal.is_some_and(|g| steps(at, g) - steps(landing, g) > steps(from, landing));
                better_off && !self.aboard(*o)
            })
            .map(|(i, _)| i)
    }

    /// Storms take boats off the bank, old ones rot, and a dead keeper's boat goes to their family.
    fn tick_own_boats(&mut self) {
        let now = self.now();
        let beats = crate::sim::beat::beats(now, LOOK_AFTER_EVERY, 0);
        if beats == 0 {
            return;
        }
        self.network_mut().keeper_seats.clear();
        if self.network().vehicles.iter().all(|v| v.keeper.is_none()) {
            return;
        }
        for i in (0..self.network().vehicles.len()).rev() {
            let v = &self.network().vehicles[i];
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
            let lost = self.storm() && self.roll() < Map::chance(takes, beats);
            let alive = self.people().iter().find(|o| o.alive() && o.id() == keeper.id);
            if lost {
                if let Some(o) = self
                    .people_mut()
                    .iter_mut()
                    .find(|o| o.alive() && o.id() == keeper.id)
                {
                    o.think("the storm took our boat", now);
                    o.log_event("lost a boat to a storm".into());
                }
                self.boats_wrecked();
                self.network_mut().vehicles.remove(i);
                continue;
            }
            let stranded = !self.land().get(at.0, at.1).walkable();
            if stranded || now.saturating_sub(keeper.built) > lasts {
                self.network_mut().vehicles.remove(i);
                continue;
            }
            if alive.is_some() {
                continue;
            }
            let heir = self
                .people()
                .iter()
                .filter(|o| o.alive() && tribe == o.lineage_id().as_str() && family(*o, &keeper.id))
                .max_by_key(|o| (o.partner() == Some(keeper.id.as_str()), o.age()))
                .map(|o| o.id().to_string());
            match heir {
                Some(id) => self.network_mut().vehicles[i].keeper = Some(Keeper { id, ..keeper }),
                None => {
                    self.network_mut().vehicles.remove(i);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "own_boats_tests.rs"]
mod tests;
