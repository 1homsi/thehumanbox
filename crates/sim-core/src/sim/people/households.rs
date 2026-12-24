//! Households: who lives where, and who looks after whom at home.
//!
//! Two people who become partners move into one home: the younger of them
//! goes to live where the older one already lives, so the couple sleeps under
//! one roof. A grown child whose parent is an elder and short of food walks to
//! them and brings what they need, so an old person is fed by the family.

use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::hashing::FxHashMap;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;

const HUNGRY: f32 = 0.45;
const RESERVE: f32 = 0.55;
const CARE_STEP: u64 = 15;
const DELIVERY: f32 = 0.12;
const CARE_RANGE: i32 = 25;

#[derive(Clone, Copy)]
enum Supply {
    Water,
    Meal,
    Ration(usize),
    Share(f32),
}

#[derive(Clone, Copy)]
struct Visit {
    giver: usize,
    recipient: usize,
    supply: Supply,
    urgency: f32,
    distance: i32,
    relation: &'static str,
}

impl Simulation {
    /// Partners move into one home: the younger one moves to the older one's home.
    pub(crate) fn share_home(&mut self, a: usize, b: usize) {
        let tick = self.tick_count;
        let (mover, host) = if self.organisms[a].age < self.organisms[b].age {
            (a, b)
        } else {
            (b, a)
        };
        let (hx, hy) = (self.organisms[host].home_x, self.organisms[host].home_y);
        if (hx, hy) == (self.organisms[mover].home_x, self.organisms[mover].home_y) {
            return;
        }
        let host_name = self.organisms[host].name.clone();
        let host_id = self.organisms[host].id;
        let mover_name = self.organisms[mover].name.clone();
        let mover_id = self.organisms[mover].id;
        let m = &mut self.organisms[mover];
        m.home_x = hx;
        m.home_y = hy;
        m.log_life_rel(
            tick,
            "household",
            format!("moved in with {host_name}"),
            Some(host_id.to_string()),
            Some(host_name.clone()),
        );
        self.organisms[host].log_life_rel(
            tick,
            "household",
            format!("{mover_name} moved in with me"),
            Some(mover_id.to_string()),
            Some(mover_name),
        );
    }

    /// Dependents ask either parent. Adults check on aging parents and partners.
    /// Only inspect family links, even in a crowded settlement.
    pub(crate) fn household_care(
        &mut self,
        idx: usize,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    ) {
        let tick = self.tick_count;
        if !self.on_minute(CARE_STEP, idx as u64) {
            return;
        }
        let o = &self.organisms[idx];
        let dependent = !AgeStage::from_age(o.age, o.max_age).can_teach();
        if dependent && o.energy >= HUNGRY && o.hydration >= 0.35 {
            return;
        }
        let family = [
            (Some(o.parent_id.as_str()), false),
            (o.father_id.as_deref(), false),
            (o.partner_id.as_deref(), true),
        ];
        let visit = family
            .into_iter()
            .filter_map(|(id, partner)| {
                let id = id.filter(|s| !s.is_empty())?;
                let other = *org_idx_by_id.get(id)?;
                if dependent {
                    return (!partner).then(|| self.plan_care(other, idx, "parent")).flatten();
                }
                let relative = &self.organisms[other];
                if partner {
                    self.plan_care(idx, other, "partner")
                } else if AgeStage::from_age(relative.age, relative.max_age) == AgeStage::Elder {
                    self.plan_care(idx, other, "child")
                } else {
                    None
                }
            })
            .max_by(|a, b| {
                a.urgency
                    .total_cmp(&b.urgency)
                    .then_with(|| b.distance.cmp(&a.distance))
            });
        let Some(v) = visit else {
            return;
        };
        let receiver = &self.organisms[v.recipient];
        let there = (receiver.x as i32, receiver.y as i32);
        let name = receiver.name.clone();
        if v.distance > 2 {
            let giver = &mut self.organisms[v.giver];
            giver.begin_journey(there, "visiting family", tick);
            giver.think(&format!("checking on {name}"), tick);
            return;
        }
        let giver = &mut self.organisms[v.giver];
        let (what, amount) = match v.supply {
            Supply::Water => {
                giver.inv_water -= 1;
                ("water", 0.45)
            }
            Supply::Meal => {
                giver.inv_food -= 1;
                ("food", 0.3)
            }
            Supply::Ration(store) => {
                self.settlements.buildings[store].stock -= 1;
                ("food", 0.3)
            }
            Supply::Share(amount) => {
                giver.energy -= amount;
                ("food", amount)
            }
        };
        giver.last_fed_kin = tick;
        giver.think(&format!("sharing {what} with {name}"), tick);
        let id = giver.id.to_string();
        let helper = giver.name.clone();
        let e = &mut self.organisms[v.recipient];
        e.last_received_care = tick;
        match v.supply {
            Supply::Water => e.hydration += amount,
            _ => e.energy += amount,
        }
        let trust = e.org_trust.entry(id.clone()).or_insert(0.0);
        *trust = (*trust + 0.05).min(1.0);
        match (v.supply, v.relation) {
            (Supply::Water, _) => e.log_life_rel(
                tick,
                "care",
                format!("{helper} brought me water"),
                Some(id),
                Some(helper),
            ),
            (_, "child") => e.log_life_rel(
                tick,
                "care",
                format!("fed by my child {helper}"),
                Some(id),
                Some(helper),
            ),
            _ => e.log_life_rel(
                tick,
                "care",
                format!("{helper} shared food with me"),
                Some(id),
                Some(helper),
            ),
        }
    }

    /// The family's fullest store within two tiles, the lowest id on a tie.
    fn fullest_store_beside(&self, at: (i32, i32), lineage: crate::intern::Sym) -> Option<usize> {
        let mut best: Option<(std::cmp::Reverse<u32>, u32, usize)> = None;
        self.settlements.buildings.visit_near(at.0, at.1, 2, |i, b| {
            if b.owner_lineage == Some(lineage)
                && b.stock > 0
                && matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                && b.is_operational()
                && b.damage < 0.5
                && chebyshev(at, (b.x, b.y)) <= 2
            {
                let key = (std::cmp::Reverse(b.stock), b.id, i);
                if best.is_none_or(|old| key < old) {
                    best = Some(key);
                }
            }
            false
        });
        best.map(|(_, _, i)| i)
    }

    fn plan_care(&self, giver: usize, recipient: usize, relation: &'static str) -> Option<Visit> {
        let g = &self.organisms[giver];
        let r = &self.organisms[recipient];
        if giver == recipient
            || !g.alive
            || !r.alive
            || g.journey.is_some()
            || r.journey.is_some()
            || g.fear_level >= 0.4
            || g.health < 0.5
            || g.water_ticks > 0
            || g.energy < RESERVE
            || g.hydration < 0.5
            || !AgeStage::from_age(g.age, g.max_age).can_teach()
            || (g.last_fed_kin != 0 && self.tick_count.saturating_sub(g.last_fed_kin) < 60)
        {
            return None;
        }
        let there = (r.x as i32, r.y as i32);
        let distance = chebyshev((g.x as i32, g.y as i32), there);
        // Children already follow a guardian. Don't send a working parent
        // after a moving child, or pull partners across town for a snack.
        if distance > 2
            && (relation == "parent"
                || (relation == "partner" && (distance > 8 || r.energy.min(r.hydration) >= 0.25)))
        {
            return None;
        }
        if distance > CARE_RANGE
            || (distance > 2
                && (g.wander_target.is_some()
                    || g.intent.is_some()
                    || g.mounted_vehicle.is_some()
                    || !self.is_good_land_target(there.0, there.1)
                    || g.route.borrow().recently_blocked(there)))
        {
            return None;
        }
        let water = r.hydration < 0.35
            && r.inv_water == 0
            && g.inv_water > 0
            && (g.inv_water > 1 || g.hydration >= 0.75);
        let hungry = r.energy < HUNGRY && r.inv_food == 0;
        let meal = g.inv_food > 1 || (g.inv_food == 1 && g.energy >= 0.8 && r.energy <= 0.25);
        let store = if hungry && !meal && distance <= 2 && r.energy <= 0.25 {
            self.fullest_store_beside((g.x as i32, g.y as i32), g.lineage_id)
        } else {
            None
        };
        let reserve = if relation == "child" { RESERVE } else { 0.75 };
        let food = hungry && (meal || store.is_some() || g.energy >= reserve + 0.05);
        let (supply, urgency) = if water && (!food || r.hydration <= r.energy) {
            (Supply::Water, 1.0 - r.hydration)
        } else if food {
            let supply = if let Some(i) = store {
                Supply::Ration(i)
            } else if meal {
                Supply::Meal
            } else {
                Supply::Share(DELIVERY.min(g.energy - reserve))
            };
            (supply, 1.0 - r.energy)
        } else {
            return None;
        };
        Some(Visit {
            giver,
            recipient,
            supply,
            urgency,
            distance,
            relation,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    fn person(sim: &mut Simulation, i: usize, x: f32, y: f32, age: u32) {
        let o = &mut sim.organisms[i];
        o.alive = true;
        o.x = x;
        o.y = y;
        o.age = age;
        o.max_age = 4000;
        o.home_x = x;
        o.home_y = y;
        o.energy = 0.9;
        o.inv_food = 0;
        o.inv_water = 0;
        o.last_fed_kin = 0;
        o.health = 1.;
        o.intent = None;
        o.hydration = 0.9;
        o.fear_level = 0.0;
        o.journey = None;
        o.wander_target = None;
    }

    fn index_of(sim: &Simulation) -> FxHashMap<crate::intern::Sym, usize> {
        sim.organisms.iter().enumerate().map(|(i, o)| (o.id, i)).collect()
    }

    fn family() -> Simulation {
        let mut s = Simulation::new(99);
        s.organisms.truncate(3);
        person(&mut s, 0, 100., 100., 2000);
        person(&mut s, 1, 101., 100., 3200);
        person(&mut s, 2, 102., 100., 3200);
        s.organisms[0].parent_id = s.organisms[1].id.to_string();
        s.organisms[0].father_id = Some(s.organisms[2].id.to_string());
        s.tick_count = 4500;
        s
    }

    #[test]
    fn reachable_need_beats_family_order_and_sharing_conserves_energy() {
        let mut s = family();
        s.organisms[1].energy = 0.05;
        s.organisms[1].x = 150.;
        s.organisms[2].energy = 0.2;
        s.organisms[0].energy = 0.62;
        let ids = index_of(&s);
        s.household_care(0, &ids);
        assert_eq!(s.organisms[1].energy, 0.05);
        assert_eq!(s.organisms[0].energy, RESERVE);
        assert!((s.organisms[2].energy - 0.27).abs() < 1e-6);
    }

    #[test]
    fn the_store_beside_a_family_is_the_same_one_a_full_scan_finds() {
        // The search as it was before it used the position index.
        fn scan(s: &Simulation, at: (i32, i32), lineage: crate::intern::Sym) -> Option<usize> {
            s.settlements
                .buildings
                .iter()
                .enumerate()
                .filter(|(_, b)| {
                    b.owner_lineage == Some(lineage)
                        && b.stock > 0
                        && matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                        && b.is_operational()
                        && b.damage < 0.5
                        && chebyshev(at, (b.x, b.y)) <= 2
                })
                .min_by_key(|(_, b)| (std::cmp::Reverse(b.stock), b.id))
                .map(|(i, _)| i)
        }
        let mut s = family();
        s.settlements.buildings.clear();
        for n in 0..60u32 {
            let kind = [
                BuildingKind::Granary,
                BuildingKind::Warehouse,
                BuildingKind::Bakery,
            ][n as usize % 3];
            let (x, y) = (100 + (n * 7 % 20) as i32, 100 + (n * 11 % 18) as i32);
            let owner = if n % 5 == 0 { "elm" } else { "oak" };
            let mut b =
                crate::sim::settlements::buildings::Building::new(200 - n, kind, x, y, Some(owner.into()), 0);
            b.condition = 1.;
            b.damage = if n % 8 == 0 { 0.6 } else { 0. };
            b.stock = n % 4;
            s.settlements.buildings.push(b);
        }
        let mut found = 0;
        for x in 95..125 {
            for y in 95..122 {
                let store = s.fullest_store_beside((x, y), "oak".into());
                assert_eq!(store, scan(&s, (x, y), "oak".into()), "at {x},{y}");
                found += usize::from(store.is_some());
            }
        }
        assert!(found > 100, "a store was beside them {found} times");
    }

    #[test]
    fn child_asks_the_parent_who_has_water_then_waits_for_food() {
        let mut s = family();
        s.organisms[0].age = 300;
        s.organisms[0].energy = 0.25;
        s.organisms[0].hydration = 0.1;
        s.organisms[2].inv_water = 1;
        s.organisms[2].inv_food = 1;
        let ids = index_of(&s);
        s.household_care(0, &ids);
        assert_eq!(s.organisms[2].inv_water, 0);
        assert!(s.organisms[0].hydration > 0.5);
        assert_eq!(s.organisms[0].energy, 0.25);
        s.organisms[1].alive = false;
        s.tick_count += CARE_STEP;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[2].inv_food, 1);
        s.tick_count += 60;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[2].inv_food, 0);
        assert!(s.organisms[0].energy > HUNGRY);
        assert!(s.organisms[0].life_log.iter().any(|e| e.category == "care"));
    }

    #[test]
    fn a_local_emergency_ration_protects_the_last_meal() {
        use crate::sim::settlements::buildings::Building;
        let mut s = family();
        s.organisms[0].age = 650;
        s.organisms[0].energy = 0.2;
        s.organisms[1].energy = 0.65;
        s.organisms[1].inv_food = 1;
        s.organisms[2].alive = false;
        let owner = s.organisms[1].lineage_id.to_string();
        let mut store = Building::new(810, BuildingKind::Granary, 101, 101, Some(owner), 0);
        store.stock = 1;
        store.condition = 1.;
        s.settlements.buildings.clear();
        s.settlements.buildings.push(store);
        let ids = index_of(&s);
        s.settlements.buildings[0].damage = 0.8;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[0].energy, 0.2);
        s.settlements.buildings[0].damage = 0.;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[0].energy, 0.5);
        assert_eq!(s.settlements.buildings[0].stock, 0);
        assert_eq!(s.organisms[1].inv_food, 1);
        assert_eq!(s.organisms[1].energy, 0.65);
    }

    #[test]
    fn partner_care_respects_danger_and_personal_supplies() {
        let mut s = family();
        s.organisms[0].partner_id = Some(s.organisms[2].id.to_string());
        s.organisms[0].father_id = None;
        s.organisms[2].age = 1900;
        s.organisms[2].hydration = 0.1;
        s.organisms[0].inv_water = 1;
        s.organisms[0].fear_level = 0.8;
        let ids = index_of(&s);
        s.household_care(0, &ids);
        assert_eq!(s.organisms[0].inv_water, 1);
        s.organisms[0].fear_level = 0.;
        s.organisms[2].inv_water = 1;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[0].inv_water, 1);
        s.organisms[2].inv_water = 0;
        s.household_care(0, &ids);
        assert_eq!(s.organisms[0].inv_water, 0);
        assert!(s.organisms[2].hydration > 0.5);
    }

    #[test]
    fn the_younger_partner_moves_in_with_the_older_one() {
        let mut sim = Simulation::new(97);
        sim.organisms.truncate(2);
        person(&mut sim, 0, 100.0, 100.0, 1500);
        person(&mut sim, 1, 130.0, 100.0, 2600);

        sim.share_home(0, 1);

        assert_eq!((sim.organisms[0].home_x, sim.organisms[0].home_y), (130.0, 100.0));
        assert_eq!((sim.organisms[1].home_x, sim.organisms[1].home_y), (130.0, 100.0));
        assert!(sim.organisms[0]
            .life_log
            .iter()
            .any(|e| e.category == "household"));
    }

    #[test]
    fn a_grown_child_walks_to_a_hungry_elder_parent_and_brings_food() {
        let mut sim = Simulation::new(99);
        sim.organisms.truncate(2);
        for x in 95..=110 {
            for y in 95..=105 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        let (elder, child) = (0, 1);
        person(&mut sim, elder, 100.0, 100.0, 3200);
        person(&mut sim, child, 104.0, 100.0, 2000);
        sim.organisms[elder].energy = 0.2;
        let elder_id = sim.organisms[elder].id;
        sim.organisms[child].parent_id = elder_id.to_string();
        let ids = index_of(&sim);
        // A tick on the child's care cadence.
        sim.tick_count = 15 * 300 + child as u64;

        sim.household_care(child, &ids);
        assert_eq!(sim.organisms[child].wander_target, Some((100, 100)));

        sim.tick_count += 1;
        sim.validate_or_assign_wander_target(child, None, None);
        assert_eq!(sim.organisms[child].wander_target, Some((100, 100)));
        sim.organisms[child].x = 102.0;
        sim.validate_or_assign_wander_target(child, None, None);
        assert!(sim.organisms[child].journey.is_none());
        sim.tick_count += CARE_STEP - 1;
        sim.household_care(child, &ids);
        assert!(sim.organisms[elder].energy > 0.2, "the elder is fed");
        sim.organisms[elder].life_log.clear();
        assert!(sim.organisms[elder].received_care_since(sim.tick_count - 1));
        assert!(!sim.organisms[elder].received_care_since(sim.tick_count));
    }
}
