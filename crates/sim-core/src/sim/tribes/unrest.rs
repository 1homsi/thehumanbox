//! Unrest. A tribe whose wealth is stark (see `inequality.rs`) and where most
//! people hold one piece of wealth or less builds unrest a little each day.
//! When it reaches the threshold the poor rise up: the richest person's
//! wealth is halved and shared among the poor, and the chronicle records it.
//! A tribe that is not stark (or no longer mostly poor) calms down.

use super::government::Laws;
use super::government::{Government, LawKind};
use super::ports::*;
use crate::hashing::FxHashMap as HashMap;

/// Unrest a stark, mostly-poor tribe builds up each day.
const UNREST_PER_DAY: f32 = 0.2;
/// Share of that unrest where the law gives everyone equal rights: the poor are heard, not only the rich.
const EQUAL_RIGHTS_UNREST: f32 = 0.7;
/// How much of that unrest is left where slavery is banned.
const NO_SLAVERY_UNREST: f32 = 0.8;
/// Unrest at which the poor rise up.
pub const UNREST_THRESHOLD: f32 = 1.0;
/// Unrest at which the poor petition their government.
pub const PETITION_AT: f32 = 0.5;
/// Unrest a tribe calms by each day it is not stark and mostly poor.
const UNREST_CALM_PER_DAY: f32 = 0.1;
/// Share of people who must be poor for the poor to rise.
const POOR_SHARE: f32 = 0.5;
/// Fewest living people in a tribe for unrest to count.
const MIN_PEOPLE_FOR_UNREST: usize = 8;

/// Unrest the tribe `lid` builds up in a day while it is stark and mostly poor.
pub(crate) fn daily_unrest(sim: &impl World, lid: &str) -> f32 {
    let mut unrest = UNREST_PER_DAY;
    if sim.has_law(lid, LawKind::EqualRights) {
        unrest *= EQUAL_RIGHTS_UNREST;
    }
    // The poor of a free people cannot be made slaves for what they owe, so they fear their lot less.
    if sim.has_law(lid, LawKind::NoSlavery) {
        unrest *= NO_SLAVERY_UNREST;
    }
    unrest
}

/// Once a day: builds or calms unrest in each tribe and rises up when it
/// reaches the threshold. Tribes are visited in id order, so the result is the
/// same on every run.
pub(crate) fn tick_unrest(sim: &mut impl World, tick: u64) {
    let rows = sim.inequality();
    let gap: HashMap<String, (f32, usize)> = rows
        .iter()
        .map(|(lid, gini, people)| (lid.clone(), (*gini, *people)))
        .collect();
    let mut lineages: Vec<String> = sim
        .tribes()
        .lineage_unrest
        .keys()
        .cloned()
        .chain(gap.keys().cloned())
        .collect();
    lineages.sort();
    lineages.dedup();
    for lid in lineages {
        let (gini, people) = gap.get(&lid).copied().unwrap_or((0.0, 0));
        let poor: Vec<usize> = sim
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive() && o.lineage_id() == lid && o.wealth() <= 1)
            .map(|(i, _)| i)
            .collect();
        let mostly_poor = people >= MIN_PEOPLE_FOR_UNREST
            && gini >= sim.stark()
            && poor.len() as f32 >= POOR_SHARE * people as f32;
        if !mostly_poor {
            if let Some(u) = sim.tribes_mut().lineage_unrest.get_mut(&lid) {
                *u = (*u - UNREST_CALM_PER_DAY).max(0.0);
            }
            continue;
        }
        let rise = daily_unrest(sim, &lid);
        let u = sim.tribes_mut().lineage_unrest.entry(lid.clone()).or_insert(0.0);
        let before = *u;
        *u += rise;
        if before < PETITION_AT && *u >= PETITION_AT {
            petition(sim, &lid, &poor, tick);
            continue;
        }
        if *u >= UNREST_THRESHOLD {
            *u = 0.0;
            rise_up(sim, &lid, &poor, tick);
        }
    }
    sim.tribes_mut().lineage_unrest.retain(|_, u| *u > 0.0);
}

/// Protest before rebellion. A solvent government can spend two coins per
/// petitioner to move households above subsistence before the next census.
fn petition(sim: &mut impl World, lid: &str, poor: &[usize], tick: u64) {
    let home = sim.tribes().lineage_homes.get(lid).copied();
    let cost = poor.len() as u64 * 2;
    let funded = sim
        .tribes_mut()
        .governments
        .get_mut(lid)
        .is_some_and(|government| {
            if government.treasury < cost {
                return false;
            }
            government.treasury -= cost;
            true
        });
    for &i in poor {
        let o = &mut sim.people_mut()[i];
        if funded {
            o.set_wealth(o.wealth() + 2);
        }
        if o.energy() < 0.5
            || o.hydration() < 0.5
            || o.has_journey()
            || o.has_intent()
            || o.fear_level() > 0.4
            || o.has_wander_target()
        {
            continue;
        }
        if let Some([x, y, _]) = home {
            if (o.x() - x as f32).abs() + (o.y() - y as f32).abs() <= 24. {
                o.head_to((x, y));
                o.think(
                    if funded {
                        "our petition won relief"
                    } else {
                        "we need a fair share"
                    },
                    tick,
                );
            }
        }
    }
    let detail = if funded {
        format!("{} petitioners won {cost} coins in relief", poor.len())
    } else {
        format!("{} protesters demand relief from poverty", poor.len())
    };
    sim.event(tick, "protest", Who::Named(lid), &detail);
}

/// The poor of a tribe take half of the richest person's wealth and share it.
fn rise_up(sim: &mut impl World, lid: &str, poor: &[usize], tick: u64) {
    let richest = sim
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive() && o.lineage_id() == lid)
        .max_by(|(ai, a), (bi, b)| a.wealth().cmp(&b.wealth()).then(bi.cmp(ai)))
        .map(|(i, _)| i);
    let Some(rich) = richest else { return };
    let taken = sim.people()[rich].wealth() / 2;
    if taken == 0 || poor.is_empty() {
        return;
    }
    {
        let member = &mut sim.people_mut()[rich];
        member.set_wealth(member.wealth() - taken);
    }
    let share = (taken / poor.len() as u32).max(1);
    let mut left = taken;
    for &p in poor {
        if left == 0 {
            break;
        }
        let give = share.min(left);
        {
            let member = &mut sim.people_mut()[p];
            member.set_wealth(member.wealth().saturating_add(give));
        }
        left -= give;
    }
    let rich_name = sim.people()[rich].name().to_string();
    let tribe = sim
        .tribes()
        .lineage_names
        .get(lid)
        .cloned()
        .unwrap_or_else(|| "a tribe".into());
    let rich_id = sim.people()[rich].id();
    let new_leader = reform_after_rising(sim, lid, &rich_id, poor);
    let detail = match new_leader {
        Some(name) => format!(
            "the poor of {tribe} rose up, shared out the wealth of {rich_name}, and raised {name} to lead"
        ),
        None => format!("the poor of {tribe} rose up and shared out the wealth of {rich_name}"),
    };
    sim.event(tick, "rebellion", Who::Named(&tribe), &detail);
    sim.add_headline((tick, format!("\u{270A} {detail}.")));
}

/// The first reform after a rising: the tax is cut by a quarter, and if the person whose wealth was
/// taken was the tribe's leader, one of the poor who rose takes the post (the most suited by the same
/// personal score the leader election uses). Returns that person's name when the leader changed.
fn reform_after_rising<W: World>(sim: &mut W, lid: &str, deposed_id: &str, poor: &[usize]) -> Option<String> {
    let government: &mut Government = sim.tribes_mut().governments.get_mut(lid)?;
    government.tax_rate *= 0.75;
    if government.leader_id.as_deref() != Some(deposed_id) {
        return None;
    }
    let suited = |o: &W::Citizen| {
        o.social_tendency() + o.memory_strength() + o.curiosity() + o.literacy() * 0.5 + o.statecraft()
    };
    let next = poor
        .iter()
        .copied()
        .filter(|&i| sim.people()[i].alive() && sim.people()[i].id() != deposed_id)
        .max_by(|&a, &b| {
            suited(&sim.people()[a])
                .partial_cmp(&suited(&sim.people()[b]))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.cmp(&a))
        })?;
    let next_id = sim.people()[next].id();
    let next_name = sim.people()[next].name().to_string();
    sim.tribes_mut().governments.get_mut(lid)?.leader_id = Some(next_id.to_string());
    let tick = sim.now();
    if let Some(old) = sim.people_mut().iter_mut().find(|o| o.id() == deposed_id) {
        old.office_mut().lead(false);
    }
    let next_org = &mut sim.people_mut()[next];
    next_org.office_mut().lead(true);
    next_org.log_life(tick, "leadership", "raised to lead by the rising".to_string());
    Some(next_name)
}

#[cfg(test)]
#[path = "unrest_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "unrest_reform_tests.rs"]
mod reform_tests;
