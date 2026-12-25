//! The working day. An adult with a trade walks to the workplace of that trade
//! in the morning: the nearest working workshop of the tribe that pulls that
//! trade (a forge for a smith, a bakery for a baker, a ranch for a farmer, see
//! `workshop_pull`). At midday a worker who is away from home walks back to
//! eat, and at dusk the evening gatherings and the walk home take over.
//!
//! Each person looks once a minute, at their own minute of the hour, so a
//! tribe sets out in a trickle over the morning instead of all at once. The
//! walks are wander targets, the same hint every other walk uses, and only a
//! person who is free and fit is given one.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use super::routine::Group;
use crate::organism::mind::Purpose;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::civ_tick::workshop_pull;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::government::LawKind;

/// The morning walk to work starts at this fraction of the day and ends at the second.
const MORNING: (f32, f32) = (0.10, 0.25);
/// The midday walk home to eat falls between these fractions of the day.
const MIDDAY: (f32, f32) = (0.45, 0.55);
/// A workplace must be this close to home (in tiles) for the tribe's people to walk to it.
const WORK_REACH: i32 = 24;

/// The workplace directory measures from home. A worker returning from an
/// errand may actually be much farther away. Keep unprovisioned winter
/// walks within half the usual range; eating remains a separate action.
pub(crate) fn winter_commute(o: &crate::organism::organism::Organism, target: (i32, i32)) -> bool {
    let distance = chebyshev((o.x as i32, o.y as i32), target);
    distance <= WORK_REACH / 2
        || (distance <= WORK_REACH && (o.inv_food > 0 || o.has_tool("winter_provisions")))
}
/// Within this many tiles of home a person counts as being at home.
const HOME_REACH: i32 = 6;
/// A worker already this close to the workplace does not set out for it.
const AT_WORK: i32 = 2;
/// Children are at school from the first fraction of the day to the second.
const SCHOOL_HOURS: (f32, f32) = (0.10, 0.60);
/// Maximum walk from a child's own home or current position.
pub(crate) const SCHOOL_REACH: i32 = 24;

impl Simulation {
    /// Keep all local schools: a colony's children need not cross the map to
    /// attend the school nearest their original settlement.
    pub(crate) fn tick_school_places(&mut self) {
        self.people.school_places.clear();
        let phase = (self.tick_count % DAY_LENGTH) as f32 / DAY_LENGTH as f32;
        if !(SCHOOL_HOURS.0..SCHOOL_HOURS.1).contains(&phase) {
            return;
        }
        for b in self.settlements.buildings.iter() {
            if b.kind != BuildingKind::School || !b.is_operational() || b.damage >= 0.5 {
                continue;
            }
            let Some(lineage) = b.owner_lineage else {
                continue;
            };
            let (fw, fh) = b.kind.footprint();
            let p = (b.x + fw as i32 / 2, b.y + fh as i32 / 2);
            self.people.school_places.entry(lineage).or_default().push(p);
        }
    }

    pub(crate) fn local_school(&self, idx: usize) -> Option<(i32, i32)> {
        let o = &self.organisms[idx];
        let home = (o.home_x as i32, o.home_y as i32);
        let here = (o.x as i32, o.y as i32);
        self.people
            .school_places
            .get(&o.lineage_id)?
            .iter()
            .copied()
            .filter(|&p| {
                chebyshev(p, home) <= SCHOOL_REACH
                    && chebyshev(p, here) <= SCHOOL_REACH
                    && !o.route.borrow().recently_blocked(p)
            })
            .min_by_key(|&p| (chebyshev(p, home), p))
    }

    /// Whether the law keeps this person out of work: a teen of a tribe that has banned child labour. They
    /// keep a child's day instead, at the school when there is one.
    pub(crate) fn barred_from_work(&self, o: &crate::organism::organism::Organism) -> bool {
        o.age_stage() == AgeStage::Teen && self.has_law(&o.lineage_id, LawKind::ChildLabour)
    }

    /// Ends the work a teen had in hand when their tribe banned child labour: the shift, with the walk
    /// to it, and the daily job. Whether the day they had planned was a worker's, and so needs planning again.
    pub(crate) fn stop_barred_work(&mut self, idx: usize) -> bool {
        if !self.barred_from_work(&self.organisms[idx]) {
            return false;
        }
        let o = &mut self.organisms[idx];
        o.work = None;
        if o.shift.take().is_some() && o.intent.is_some_and(|i| i.purpose == Purpose::Work) {
            o.intent = None;
        }
        o.routine.is_some_and(|r| r.group == Group::Worker)
    }

    /// The centre of the nearest working workshop of `lineage` that pulls `trade`, within `WORK_REACH` of `home`.
    pub(crate) fn workplace_for(&self, lineage: &str, trade: &str, home: (i32, i32)) -> Option<(i32, i32)> {
        let lineage = crate::intern::Sym::existing(lineage)?;
        self.settlements
            .buildings
            .iter()
            .filter(|b| b.owner_lineage == Some(lineage) && b.is_operational() && b.damage < 0.5)
            .filter(|b| {
                workshop_pull(b.kind)
                    .is_some_and(|s| s.name() == trade || (trade == "doctor" && s.name() == "healer"))
            })
            .map(|b| {
                let (fw, fh) = b.kind.footprint();
                (b.x + fw as i32 / 2, b.y + fh as i32 / 2)
            })
            .filter(|&p| chebyshev(p, home) <= WORK_REACH)
            .min_by_key(|&p| (chebyshev(p, home), p))
    }

    /// Sends an idle, fit adult to work in the morning, or home to eat at midday, depending on the hour.
    pub(crate) fn assign_working_day(&mut self, idx: usize) {
        let tick = self.tick_count;
        if !self.on_minute(60, idx as u64) {
            return;
        }
        let phase = (tick % DAY_LENGTH) as f32 / DAY_LENGTH as f32;
        let in_morning = (MORNING.0..MORNING.1).contains(&phase);
        let at_midday = (MIDDAY.0..MIDDAY.1).contains(&phase);
        if !in_morning && !at_midday {
            return;
        }
        {
            let o = &self.organisms[idx];
            if !o.alive
                || o.shift.is_some()
                || o.visiting.is_some()
                || o.journey.is_some()
                || o.wander_target.is_some()
                || o.fear_level > 0.5
                || matches!(
                    o.age_stage(),
                    AgeStage::Infant | AgeStage::Child | AgeStage::Elder
                )
                || self.barred_from_work(o)
            {
                return;
            }
        }
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let home = (
            self.organisms[idx].home_x as i32,
            self.organisms[idx].home_y as i32,
        );
        let Some(trade) = self.organisms[idx].specialty.clone() else {
            let o = &self.organisms[idx];
            if in_morning && o.aspiration == "wanderer" && o.energy >= 0.6 && o.hydration >= 0.6 {
                let destination = (
                    home.0 + spread(idx, tick, 11, 12),
                    home.1 + spread(idx, tick, 12, 12),
                );
                if self.set_outing_target(idx, destination) {
                    self.organisms[idx].think("exploring", tick);
                }
            }
            return;
        };
        if in_morning {
            // Only someone fed and watered goes to work; a hungry or thirsty person looks for food first.
            if self.organisms[idx].energy < 0.6 || self.organisms[idx].hydration < 0.6 {
                return;
            }
            let lineage = self.organisms[idx].lineage_id;
            if matches!(trade.as_str(), "doctor" | "healer")
                && self.organisms[idx].sickness.infection() < 0.10
            {
                let patient = self
                    .organisms
                    .iter()
                    .filter(|p| p.alive && p.lineage_id == lineage && p.sickness.infection() > 0.2)
                    .map(|p| (p.x as i32, p.y as i32))
                    .filter(|&pos| chebyshev(here, pos) <= WORK_REACH)
                    .min_by_key(|&pos| chebyshev(here, pos));
                if let Some(pos) = patient {
                    if chebyshev(here, pos) <= 1 {
                        return;
                    }
                    if self.set_outing_target(idx, pos) {
                        self.organisms[idx].think("visiting a sick neighbor", tick);
                        return;
                    }
                }
            }
            let Some(place) = self.workplace_for(&lineage, &trade, home) else {
                return;
            };
            if chebyshev(here, place) <= AT_WORK {
                return;
            }
            let target = (
                place.0 + spread(idx, tick, 5, 1),
                place.1 + spread(idx, tick, 6, 1),
            );
            if self.season() == "scarcity" && !winter_commute(&self.organisms[idx], target) {
                return;
            }
            if self.set_outing_target(idx, target) {
                self.organisms[idx].think("going to work", tick);
            }
        } else if self.organisms[idx].energy < 0.5 && chebyshev(here, home) > HOME_REACH {
            // At midday only the hungry walk home to eat; the fed stay where they are.
            let target = (home.0 + spread(idx, tick, 7, 2), home.1 + spread(idx, tick, 8, 2));
            if self.set_outing_target(idx, target) {
                self.organisms[idx].think("going home to eat", tick);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::world::tiles::Tile;

    /// Four adults of one tribe on open grass at (100, 100), the first of them a smith with a forge at (110, 100).
    fn smith_town() -> Simulation {
        let mut sim = Simulation::new(91);
        sim.organisms.truncate(4);
        for x in 85..=125 {
            for y in 85..=115 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
        for o in sim.organisms.iter_mut() {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.energy = 0.9;
            o.hydration = 0.9;
            o.health = 0.9;
            o.age = 2000;
            o.max_age = 4000;
            o.journey = None;
            o.wander_target = None;
            o.home_x = 100.0;
            o.home_y = 100.0;
            o.x = 100.0;
            o.y = 100.0;
            o.specialty = None;
        }
        sim.organisms[0].specialty = Some("smith".into());
        sim
    }

    /// A tick in the morning window whose minute matches person `idx`.
    fn morning_tick(idx: usize) -> u64 {
        let base = 3 * DAY_LENGTH + (DAY_LENGTH as f32 * MORNING.0) as u64;
        base + (idx as u64 + 60 - base % 60) % 60
    }

    #[test]
    fn children_use_their_own_neighborhood_school() {
        let mut s = smith_town();
        s.tick_count = DAY_LENGTH / 2;
        for (id, x) in [(10, 100), (11, 180)] {
            let mut school = Building::new(id, BuildingKind::School, x, 100, Some("clan".into()), 0);
            school.condition = 1.;
            s.settlements.buildings.push(school);
        }
        s.organisms[1].home_x = 185.;
        s.tick_school_places();
        assert!(s.local_school(0).unwrap().0 < 110);
        assert!(s.local_school(1).is_none());
        s.organisms[1].x = 185.;
        assert!(s.local_school(1).unwrap().0 >= 180);
        s.settlements.buildings.last_mut().unwrap().damage = 0.7;
        s.tick_school_places();
        assert!(s.local_school(1).is_none());
    }

    #[test]
    fn a_displaced_smith_checks_the_walk_from_here_before_leaving_in_winter() {
        let mut sim = smith_town();
        let mut forge = Building::new(1, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
        forge.condition = 1.;
        sim.settlements.buildings.push(forge);
        sim.tick_count = 10 * DAY_LENGTH + 60;
        let o = &mut sim.organisms[0];
        o.x = 70.;
        o.inv_food = 0;
        o.tools.clear();
        sim.keep_routine(0);
        sim.assign_working_day(0);
        assert!(sim.organisms[0].wander_target.is_none());
        assert!(sim.routine_step(0).is_none());
        sim.organisms[0].inv_food = 1;
        sim.assign_working_day(0);
        assert!(sim.organisms[0].wander_target.is_none());
        sim.organisms[0].x = 90.;
        sim.assign_working_day(0);
        assert!(sim.organisms[0].wander_target.take().is_some());
        assert_eq!(sim.organisms[0].inv_food, 1);
        sim.organisms[0].inv_food = 0;
        sim.organisms[0].tools.insert("winter_provisions".into(), 1);
        assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
        sim.organisms[0].tools.clear();
        assert!(sim.routine_step(0).is_none());
        sim.organisms[0].x = 105.;
        assert!(sim.routine_step(0).is_some_and(|s| s.action < 8));
    }

    #[test]
    fn a_retired_smith_keeps_the_trade_without_a_morning_shift() {
        let mut sim = smith_town();
        let mut forge = Building::new(1, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
        forge.condition = 1.;
        sim.settlements.buildings.push(forge);
        sim.tick_count = morning_tick(0);
        sim.organisms[0].age = 3500;
        sim.assign_working_day(0);
        assert!(sim.organisms[0].wander_target.is_none());
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("smith"));
        sim.organisms[0].age = 2000;
        sim.assign_working_day(0);
        assert!(sim.organisms[0].wander_target.is_some());
    }

    #[test]
    fn doctor_walks_to_a_sick_neighbor() {
        let mut sim = smith_town();
        sim.organisms[0].specialty = Some("doctor".into());
        sim.organisms[1].sickness.set_infection(0.6);
        sim.organisms[1].x = 110.0;
        sim.tick_count = morning_tick(0);
        sim.assign_working_day(0);
        assert_eq!(sim.organisms[0].wander_target, Some((110, 100)));
    }

    #[test]
    fn a_smith_walks_to_the_forge_in_the_morning_and_others_stay() {
        let mut sim = smith_town();
        let mut forge = Building::new(900, BuildingKind::Forge, 110, 100, Some("clan".into()), 0);
        forge.condition = 1.0;
        sim.settlements.buildings.push(forge);
        sim.tick_count = morning_tick(0);
        sim.assign_working_day(0);
        let target = sim.organisms[0].wander_target.expect("the smith sets out");
        assert!(chebyshev(target, (110, 100)) <= 2, "target {target:?}");
        sim.tick_count = morning_tick(1);
        sim.assign_working_day(1);
        assert!(
            sim.organisms[1].wander_target.is_none(),
            "a person with no trade stays put"
        );
    }

    #[test]
    fn at_midday_a_worker_away_from_home_walks_back() {
        let mut sim = smith_town();
        sim.organisms[0].x = 120.0;
        sim.organisms[0].energy = 0.3;
        let base = 3 * DAY_LENGTH + (DAY_LENGTH as f32 * MIDDAY.0) as u64;
        sim.tick_count = base + (60 - base % 60) % 60;
        sim.assign_working_day(0);
        let target = sim.organisms[0]
            .wander_target
            .expect("the smith walks home to eat");
        assert!(chebyshev(target, (100, 100)) <= HOME_REACH);
    }

    #[test]
    fn a_child_labour_ban_sends_a_teen_to_school_instead_of_the_forge() {
        use crate::sim::tribes::government::{Government, GovernmentKind, Law};
        for banned in [false, true] {
            let mut sim = smith_town();
            for (id, kind, y) in [(1, BuildingKind::Forge, 100), (2, BuildingKind::School, 108)] {
                let mut b = Building::new(id, kind, 110, y, Some("clan".into()), 0);
                b.condition = 1.0;
                sim.settlements.buildings.push(b);
            }
            let mut government = Government::new("clan".into(), GovernmentKind::Democracy, 0);
            if banned {
                government.laws.push(Law {
                    kind: LawKind::ChildLabour,
                    enacted_tick: 0,
                });
            }
            sim.tribes.governments.insert("clan".into(), government);
            sim.organisms[0].age = 1200;
            assert_eq!(sim.organisms[0].age_stage(), AgeStage::Teen);
            sim.tick_count = morning_tick(0);
            sim.assign_working_day(0);
            assert_eq!(sim.organisms[0].wander_target.is_none(), banned);
            sim.organisms[0].routine = None;
            sim.keep_routine(0);
            let day = sim.organisms[0].routine.expect("a plan for the day");
            assert_eq!(day.group == Group::Child, banned);
            assert_eq!(day.school.is_some(), banned);
            assert_eq!(day.workshop.is_none(), banned);
            sim.organisms[0].age = 2000;
            assert!(!sim.barred_from_work(&sim.organisms[0]), "grown people work on");
        }
    }
}
