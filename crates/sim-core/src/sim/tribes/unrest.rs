//! Unrest. A tribe whose wealth is stark (see `inequality.rs`) and where most
//! people hold one piece of wealth or less builds unrest a little each day.
//! When it reaches the threshold the poor rise up: the richest person's
//! wealth is halved and shared among the poor, and the chronicle records it.
//! A tribe that is not stark (or no longer mostly poor) calms down.

use super::government::{Government, LawKind};
use crate::hashing::FxHashMap as HashMap;
use crate::sim::adapters::economy::wealth_gaps;
use crate::sim::economy::inequality::STARK_GINI;
use crate::sim::simulation::Simulation;

/// Unrest a stark, mostly-poor tribe builds up each day.
const UNREST_PER_DAY: f32 = 0.2;
/// Share of that unrest where the law gives everyone equal rights: the poor are heard, not only the rich.
const EQUAL_RIGHTS_UNREST: f32 = 0.7;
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
pub(crate) fn daily_unrest(sim: &Simulation, lid: &str) -> f32 {
    if sim.has_law(lid, LawKind::EqualRights) {
        UNREST_PER_DAY * EQUAL_RIGHTS_UNREST
    } else {
        UNREST_PER_DAY
    }
}

/// Once a day: builds or calms unrest in each tribe and rises up when it
/// reaches the threshold. Tribes are visited in id order, so the result is the
/// same on every run.
pub(crate) fn tick_unrest(sim: &mut Simulation, tick: u64) {
    let rows = wealth_gaps(&sim.organisms);
    let gap: HashMap<String, (f32, usize)> = rows
        .iter()
        .map(|(lid, gini, people)| (lid.clone(), (*gini, *people)))
        .collect();
    let mut lineages: Vec<String> = sim
        .tribes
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
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && o.lineage_id == lid && o.wealth <= 1)
            .map(|(i, _)| i)
            .collect();
        let mostly_poor = people >= MIN_PEOPLE_FOR_UNREST
            && gini >= STARK_GINI
            && poor.len() as f32 >= POOR_SHARE * people as f32;
        if !mostly_poor {
            if let Some(u) = sim.tribes.lineage_unrest.get_mut(&lid) {
                *u = (*u - UNREST_CALM_PER_DAY).max(0.0);
            }
            continue;
        }
        let rise = daily_unrest(sim, &lid);
        let u = sim.tribes.lineage_unrest.entry(lid.clone()).or_insert(0.0);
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
    sim.tribes.lineage_unrest.retain(|_, u| *u > 0.0);
}

/// Protest before rebellion. A solvent government can spend two coins per
/// petitioner to move households above subsistence before the next census.
fn petition(sim: &mut Simulation, lid: &str, poor: &[usize], tick: u64) {
    let home = sim.tribes.lineage_homes.get(lid).copied();
    let cost = poor.len() as u64 * 2;
    let funded = sim.tribes.governments.get_mut(lid).is_some_and(|government| {
        if government.treasury < cost {
            return false;
        }
        government.treasury -= cost;
        true
    });
    for &i in poor {
        let o = &mut sim.organisms[i];
        if funded {
            o.wealth += 2;
        }
        if o.energy < 0.5
            || o.hydration < 0.5
            || o.journey.is_some()
            || o.intent.is_some()
            || o.fear_level > 0.4
            || o.wander_target.is_some()
        {
            continue;
        }
        if let Some([x, y, _]) = home {
            if (o.x - x as f32).abs() + (o.y - y as f32).abs() <= 24. {
                o.wander_target = Some((x, y));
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
    crate::sim::nature::world_events::push_event(&mut sim.events, tick, "protest", lid, &detail);
}

/// The poor of a tribe take half of the richest person's wealth and share it.
fn rise_up(sim: &mut Simulation, lid: &str, poor: &[usize], tick: u64) {
    let richest = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.lineage_id == lid)
        .max_by(|(ai, a), (bi, b)| a.wealth.cmp(&b.wealth).then(bi.cmp(ai)))
        .map(|(i, _)| i);
    let Some(rich) = richest else { return };
    let taken = sim.organisms[rich].wealth / 2;
    if taken == 0 || poor.is_empty() {
        return;
    }
    sim.organisms[rich].wealth -= taken;
    let share = (taken / poor.len() as u32).max(1);
    let mut left = taken;
    for &p in poor {
        if left == 0 {
            break;
        }
        let give = share.min(left);
        sim.organisms[p].wealth = sim.organisms[p].wealth.saturating_add(give);
        left -= give;
    }
    let rich_name = sim.organisms[rich].name.clone();
    let tribe = sim
        .tribes
        .lineage_names
        .get(lid)
        .cloned()
        .unwrap_or_else(|| "a tribe".into());
    let rich_id = sim.organisms[rich].id;
    let new_leader = reform_after_rising(sim, lid, &rich_id, poor);
    let detail = match new_leader {
        Some(name) => format!(
            "the poor of {tribe} rose up, shared out the wealth of {rich_name}, and raised {name} to lead"
        ),
        None => format!("the poor of {tribe} rose up and shared out the wealth of {rich_name}"),
    };
    crate::sim::nature::world_events::push_event(&mut sim.events, tick, "rebellion", &tribe, &detail);
    sim.add_headline((tick, format!("\u{270A} {detail}.")));
}

/// The first reform after a rising: the tax is cut by a quarter, and if the person whose wealth was
/// taken was the tribe's leader, one of the poor who rose takes the post (the most suited by the same
/// personal score the leader election uses). Returns that person's name when the leader changed.
fn reform_after_rising(sim: &mut Simulation, lid: &str, deposed_id: &str, poor: &[usize]) -> Option<String> {
    let government: &mut Government = sim.tribes.governments.get_mut(lid)?;
    government.tax_rate *= 0.75;
    if government.leader_id.as_deref() != Some(deposed_id) {
        return None;
    }
    let suited = |o: &crate::organism::organism::Organism| {
        o.traits.social_tendency
            + o.traits.memory_strength
            + o.traits.curiosity
            + o.knowledge.literacy() * 0.5
    };
    let next = poor
        .iter()
        .copied()
        .filter(|&i| sim.organisms[i].alive && sim.organisms[i].id != deposed_id)
        .max_by(|&a, &b| {
            suited(&sim.organisms[a])
                .partial_cmp(&suited(&sim.organisms[b]))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then(b.cmp(&a))
        })?;
    let next_id = sim.organisms[next].id;
    let next_name = sim.organisms[next].name.clone();
    government.leader_id = Some(next_id.to_string());
    let tick = sim.tick_count;
    if let Some(old) = sim.organisms.iter_mut().find(|o| o.id == deposed_id) {
        old.is_leader = false;
    }
    let next_org = &mut sim.organisms[next];
    next_org.is_leader = true;
    next_org.log_life_rel(
        tick,
        "leadership",
        "raised to lead by the rising".to_string(),
        None,
        None,
    );
    Some(next_name)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::organism::Organism;
    use crate::organism::traits::Traits;

    fn person(id: &str, lid: &str, wealth: u32) -> Organism {
        let mut o = Organism::new(
            id,
            "x".into(),
            0.0,
            0.0,
            0,
            String::new(),
            lid,
            9000,
            Traits::default(),
        );
        o.alive = true;
        o.wealth = wealth;
        o
    }

    #[test]
    fn a_stark_tribe_with_a_poor_majority_rises_and_shares_the_wealth() {
        let mut sim = Simulation::new(4);
        sim.organisms.clear();
        sim.events.clear();
        sim.organisms.push(person("rich", "stark", 40));
        for i in 0..9 {
            sim.organisms.push(person(&format!("poor{i}"), "stark", 0));
        }
        let mut day = 0u64;
        while !sim.events.iter().any(|e| e.etype == "rebellion") && day < 50 {
            day += 1;
            tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
        }
        assert!(
            sim.events.iter().any(|e| e.etype == "rebellion"),
            "the poor rise after {day} days"
        );
        assert!(
            sim.organisms[0].wealth < 40,
            "the richest person lost some wealth"
        );
        let poor_total: u32 = sim.organisms[1..].iter().map(|o| o.wealth).sum();
        assert!(poor_total > 0, "the poor received a share");
        assert!(day >= 5, "unrest builds over days, not at once");
    }

    #[test]
    fn equal_rights_slow_the_rise_of_unrest() {
        use crate::sim::tribes::government::{GovernmentKind, Law};
        let days_to_rise = |equal: bool| {
            let mut sim = Simulation::new(4);
            sim.organisms.clear();
            sim.events.clear();
            sim.organisms.push(person("rich", "stark", 40));
            for i in 0..9 {
                sim.organisms.push(person(&format!("poor{i}"), "stark", 0));
            }
            let mut government = Government::new("stark".into(), GovernmentKind::Democracy, 0);
            if equal {
                government.laws.push(Law {
                    kind: LawKind::EqualRights,
                    enacted_tick: 0,
                });
            }
            sim.tribes.governments.insert("stark".into(), government);
            (1..50u64)
                .find(|day| {
                    tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
                    sim.events.iter().any(|e| e.etype == "rebellion")
                })
                .expect("a stark tribe rises in the end")
        };
        assert_eq!((days_to_rise(false), days_to_rise(true)), (5, 8));
    }

    #[test]
    fn an_even_tribe_never_rises() {
        let mut sim = Simulation::new(4);
        sim.organisms.clear();
        sim.events.clear();
        for i in 0..9 {
            sim.organisms.push(person(&format!("p{i}"), "even", 3));
        }
        for day in 1..=60u64 {
            tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
        }
        assert!(!sim.events.iter().any(|e| e.etype == "rebellion"));
        assert!(sim.tribes.lineage_unrest.is_empty());
    }
}

#[cfg(test)]
mod reform_tests {
    use super::*;
    use crate::sim::simulation::Simulation;
    use crate::sim::tribes::government::GovernmentKind;

    #[test]
    fn petition_draws_on_real_reserves_and_heads_off_rebellion() {
        for treasury in [13, 14] {
            let mut sim = Simulation::new(107);
            sim.organisms.truncate(8);
            for (i, o) in sim.organisms.iter_mut().enumerate() {
                o.alive = true;
                o.lineage_id = "clan".into();
                o.wealth = if i == 0 { 40 } else { 0 };
            }
            let mut gov = Government::new("clan".into(), GovernmentKind::Republic, 0);
            gov.treasury = treasury;
            sim.tribes.governments.insert("clan".into(), gov);
            for day in 1..=6 {
                tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
            }
            assert_eq!(sim.events.iter().filter(|e| e.etype == "protest").count(), 1);
            assert_eq!(sim.events.iter().any(|e| e.etype == "rebellion"), treasury < 14);
            assert_eq!(
                sim.tribes.governments["clan"].treasury,
                if treasury == 14 { 0 } else { 13 }
            );
        }
    }

    #[test]
    fn a_rising_deposes_a_rich_leader_for_one_of_the_poor_and_cuts_the_tax() {
        let mut sim = Simulation::new(107);
        sim.organisms.truncate(8);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.age = 2000;
            o.max_age = 4000;
            o.wealth = if i == 0 { 40 } else { 0 };
        }
        let rich_id = sim.organisms[0].id;
        sim.organisms[0].is_leader = true;
        let mut government = Government::new("clan".into(), GovernmentKind::Republic, 0);
        government.leader_id = Some(rich_id.to_string());
        government.tax_rate = 0.2;
        sim.tribes.governments.insert("clan".into(), government);
        let poor: Vec<usize> = (1..8).collect();

        rise_up(&mut sim, "clan", &poor, 500);

        let government = &sim.tribes.governments["clan"];
        let new_leader = government.leader_id.clone().expect("a new leader is raised");
        assert_ne!(new_leader, rich_id);
        assert!(poor.iter().any(|&i| sim.organisms[i].id == new_leader));
        assert!((government.tax_rate - 0.15).abs() < 1e-6);
        assert!(!sim.organisms[0].is_leader);
        assert!(sim.events.iter().any(|e| e.detail.contains("raised")));
    }
}
