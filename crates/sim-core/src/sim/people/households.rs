//! Households: who lives where, and who looks after whom at home.
//!
//! Two people who become partners move into one home: the younger of them
//! goes to live where the older one already lives, so the couple sleeps under
//! one roof. A grown child whose parent is an elder and short of food walks to
//! them and brings what they need, so an old person is fed by the family.

use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::hashing::FxHashMap;
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;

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

/// Partners move into one home: the younger one moves to the older one's home.
pub(crate) fn share_home(world: &mut impl World, a: usize, b: usize) {
    let tick = world.now();
    let (mover, host) = if world.people()[a].age < world.people()[b].age {
        (a, b)
    } else {
        (b, a)
    };
    let (hx, hy) = (world.people()[host].home_x, world.people()[host].home_y);
    if (hx, hy) == (world.people()[mover].home_x, world.people()[mover].home_y) {
        return;
    }
    let host_name = world.people()[host].name.clone();
    let host_id = world.people()[host].id;
    let mover_name = world.people()[mover].name.clone();
    let mover_id = world.people()[mover].id;
    let m = &mut world.people_mut()[mover];
    m.home_x = hx;
    m.home_y = hy;
    m.log_life_rel(
        tick,
        "household",
        format!("moved in with {host_name}"),
        Some(host_id.to_string()),
        Some(host_name.clone()),
    );
    world.people_mut()[host].log_life_rel(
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
    world: &mut impl World,
    idx: usize,
    org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
) {
    let tick = world.now();
    if !world.on_minute(CARE_STEP, idx as u64) {
        return;
    }
    let o = &world.people()[idx];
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
                return (!partner)
                    .then(|| plan_care(world, other, idx, "parent"))
                    .flatten();
            }
            let relative = &world.people()[other];
            if partner {
                plan_care(world, idx, other, "partner")
            } else if AgeStage::from_age(relative.age, relative.max_age) == AgeStage::Elder {
                plan_care(world, idx, other, "child")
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
    let receiver = &world.people()[v.recipient];
    let there = (receiver.x as i32, receiver.y as i32);
    let name = receiver.name.clone();
    if v.distance > 2 {
        let giver = &mut world.people_mut()[v.giver];
        giver.begin_journey(there, "visiting family", tick);
        giver.think(&format!("checking on {name}"), tick);
        return;
    }
    if let Supply::Ration(store) = v.supply {
        world.take_stock(store, 1);
    }
    let giver = &mut world.people_mut()[v.giver];
    let (what, amount) = match v.supply {
        Supply::Water => {
            giver.take_water(1);
            ("water", 0.45)
        }
        Supply::Meal => {
            giver.take_food(1);
            ("food", 0.3)
        }
        Supply::Ration(_) => ("food", 0.3),
        Supply::Share(amount) => {
            giver.energy -= amount;
            ("food", amount)
        }
    };
    giver.last_fed_kin = tick;
    giver.think(&format!("sharing {what} with {name}"), tick);
    let id = giver.id.to_string();
    let helper = giver.name.clone();
    let e = &mut world.people_mut()[v.recipient];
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
fn fullest_store_beside(world: &impl World, at: (i32, i32), lineage: crate::intern::Sym) -> Option<usize> {
    let mut best: Option<(std::cmp::Reverse<u32>, u32, usize)> = None;
    world.visit_near(at.0, at.1, 2, |i, b| {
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
    });
    best.map(|(_, _, i)| i)
}

fn plan_care(world: &impl World, giver: usize, recipient: usize, relation: &'static str) -> Option<Visit> {
    let g = &world.people()[giver];
    let r = &world.people()[recipient];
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
        || (g.last_fed_kin != 0 && world.now().saturating_sub(g.last_fed_kin) < 60)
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
                || g.mounted_vehicle().is_some()
                || !is_good_land_target(world, there.0, there.1)
                || g.route.borrow().recently_blocked(there)))
    {
        return None;
    }
    let water =
        r.hydration < 0.35 && r.water() == 0 && g.water() > 0 && (g.water() > 1 || g.hydration >= 0.75);
    let hungry = r.energy < HUNGRY && r.food() == 0;
    let meal = g.food() > 1 || (g.food() == 1 && g.energy >= 0.8 && r.energy <= 0.25);
    let store = if hungry && !meal && distance <= 2 && r.energy <= 0.25 {
        fullest_store_beside(world, (g.x as i32, g.y as i32), g.lineage_id)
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

#[cfg(test)]
#[path = "households_tests.rs"]
mod tests;
