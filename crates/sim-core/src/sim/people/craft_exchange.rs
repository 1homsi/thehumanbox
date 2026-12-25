//! Crafts travel with trade. When a caravan arrives from a tribe known for a
//! craft, the buyer and a few of their people around them pick up something of
//! it from the trader: how the river tribe sets its nets, how the hill tribe
//! splits stone. Half what watching their own kin would teach, and never past
//! what the trader's tribe knows. So the skills of one people spread along the
//! roads they trade on.

use crate::organism::skills::{self, Skill};
use crate::sim::people::ports::*;
use crate::sim::people::tribe_crafts::tribe_craft;
use crate::sim::people::tribe_crafts::KNOWN_FOR;

/// How many of the buyer's people, besides the buyer, gather round the trader.
const ONLOOKERS: usize = 3;
/// How close they must be to the buyer to see the trader's ways.
const ONLOOKER_REACH: i32 = 6;

fn ready(o: &crate::organism::organism::Organism, skill: Skill) -> bool {
    o.alive
        && o.age_stage() != crate::sim::people::age_stage::AgeStage::Infant
        && o.health >= 0.4
        && o.fear_level < 0.6
        && o.energy >= 0.25
        && o.hydration >= 0.25
        && !o.skills.dreads(skill)
}

/// A caravan from `sender_lineage` was received by `buyer`; `trader` is the
/// sender's person who made the trade, if they are still about.
pub(crate) fn share_craft_by_trade(
    world: &mut impl World,
    sender_lineage: &str,
    buyer: usize,
    trader: Option<usize>,
) {
    let Some(skill) = tribe_craft(world, sender_lineage) else {
        return;
    };
    let customer = &world.people()[buyer];
    if !customer.alive || customer.lineage_id == sender_lineage {
        return;
    }
    let at = (customer.x as i32, customer.y as i32);
    let distance =
        |o: &crate::organism::organism::Organism| (o.x as i32 - at.0).abs() + (o.y as i32 - at.1).abs();
    // A shipment carries examples of the regional craft. Demonstrating
    // advanced techniques requires the actual artisan at the market.
    let present = trader.filter(|&i| {
        world.people().get(i).is_some_and(|o| {
            o.lineage_id == sender_lineage && ready(o, skill) && distance(o) <= ONLOOKER_REACH
        })
    });
    let shown = present
        .map(|t| world.people()[t].skills.level(skill))
        .unwrap_or(0.0)
        .max(KNOWN_FOR);
    let tribe_name = world.tribe_name(sender_lineage);
    let buyer_lineage = world.people()[buyer].lineage_id;
    let mut nearby: Vec<_> = world
        .people()
        .iter()
        .enumerate()
        .filter(|&(i, o)| {
            i != buyer
                && o.lineage_id == buyer_lineage
                && distance(o) <= ONLOOKER_REACH
                && ready(o, skill)
                && o.journey.is_none()
                && o.skills.level(skill) + 0.05 < shown
        })
        .map(|(i, o)| {
            let score = o.traits.curiosity + o.skills.feeling(skill) + 0.5 * (shown - o.skills.level(skill));
            (i, score, distance(o))
        })
        .collect();
    nearby.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    let mut learners: Vec<_> = nearby.into_iter().take(ONLOOKERS).map(|(i, _, _)| i).collect();
    if ready(customer, skill) {
        learners.push(buyer);
    }
    if let Some(t) = present {
        if let Some(local) = tribe_craft(world, buyer_lineage.as_str()).filter(|&s| s != skill) {
            if ready(customer, local) && ready(&world.people()[t], local) {
                let before = world.people()[t].skills.level(local);
                let gain = skills::watching_gain(before, customer.skills.level(local), 1.) * 0.5;
                if gain > 0. {
                    world.people_mut()[t].skills.set(local, before + gain);
                    world.life_mut().lessons_watched += 1;
                }
            }
        }
    }
    let tick = world.now();
    for i in learners {
        let (before, after) = {
            let o = &mut world.people_mut()[i];
            let aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
            let before = o.skills.level(skill);
            o.skills.set(
                skill,
                before + skills::watching_gain(before, shown, aptitude) * 0.5,
            );
            (before, o.skills.level(skill))
        };
        if after > before {
            world.life_mut().lessons_watched += 1;
            if let Some(t) = present {
                let id = world.people()[t].id.to_string();
                let bond = world.people_mut()[i].org_trust.entry(id).or_default();
                *bond = (*bond + 0.01).min(1.);
            }
        }
        if before < 0.01 && after >= 0.01 {
            world.people_mut()[i].log_life(tick, "learned", way_of(&tribe_name, skill));
        }
    }
}

/// "learned the Ash way of fishing from a trader"
fn way_of(tribe: &str, skill: Skill) -> String {
    format!("learned the {tribe} way of {} from a trader", skill.name())
}

#[cfg(test)]
#[path = "craft_exchange_tests.rs"]
mod tests;
