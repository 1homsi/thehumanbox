use super::simulation::Simulation;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::settlements::buildings::{BuildingFunction, BuildingKind};
use crate::sim::tribes::eras::Era;
use crate::world::tiles::Tile;
use ctx::ActionCtx;

#[macro_use]
mod band_types;
mod action_set;
mod available;
mod band_table;
mod base_bands;
mod bonus;
#[cfg(test)]
mod building_index_tests;
mod eligibility;
mod pastimes;
mod plain;
#[cfg(test)]
mod plan_tests;
mod registered;
mod registry;
mod reservation;
mod resolved;
mod sightings;
#[cfg(test)]
mod tests;

use action_set::ActionSet;
#[cfg(test)]
pub(crate) use available::available_actions;
pub use available::{available_actions_into, best_next_q};
use band_table::*;
use band_types::*;
use base_bands::*;
use bonus::*;
use eligibility::*;
use registry::ActionDef;
pub use registry::{FIRST_REGISTERED_ID, LAST_REGISTERED_ID};
use reservation::*;
pub(crate) use resolved::discovery_bit;
use resolved::{OrgGate, ResolvedBand, LAZY_BRIDGE_MATERIALS, LAZY_BRIDGE_SITE, LAZY_NEAR_HUT};

const ACTIONS_PER_BAND: usize = 8;

/// Return one stable nearby representative for each foreign lineage.
///
/// Spatial buckets are an implementation detail and must not decide who an
/// organism negotiates with. Prefer the closest living representative, then
/// use lineage, organism id, and index as deterministic tie breakers.
fn deterministic_foreign_partners(ctx: &ActionCtx) -> Vec<usize> {
    let mut partners: Vec<usize> = ctx
        .near
        .iter()
        .copied()
        .filter(|&index| {
            ctx.sim
                .organisms
                .get(index)
                .is_some_and(|organism| organism.alive && organism.lineage_id != ctx.lid)
        })
        .collect();

    partners.sort_unstable_by(|&left_index, &right_index| {
        let left = &ctx.sim.organisms[left_index];
        let right = &ctx.sim.organisms[right_index];
        let left_distance = (left.x - ctx.sx).abs() + (left.y - ctx.sy).abs();
        let right_distance = (right.x - ctx.sx).abs() + (right.y - ctx.sy).abs();

        left_distance
            .total_cmp(&right_distance)
            .then_with(|| left.lineage_id.cmp(&right.lineage_id))
            .then_with(|| left.id.cmp(&right.id))
            .then_with(|| left_index.cmp(&right_index))
    });

    let mut seen_lineages = std::collections::BTreeSet::new();
    partners.retain(|&index| seen_lineages.insert(ctx.sim.organisms[index].lineage_id));
    partners
}

pub(crate) const SWIM_ACROSS: usize = 211;

/// Actions that are one act, not a job: making a piece of gear, taking in a view, leaving a cairn, noting a
/// landmark, a swim across, a rite, a fast, an act of government, a ceremony.
/// They are done once when chosen. A dormant person neither repeats them over the ticks a turn covers nor
/// picks them up again as the work in hand.
pub(crate) fn once_per_decision(action: usize) -> bool {
    matches!(
        action,
        51..=53
            | 65
            | 118
            | 153
            | 154
            | 156
            | 201..=210
            | SWIM_ACROSS
            | 220
            | 254
            | 259
            | 296..=315
            | 456..=470
            | 486..=500
            | 521..=535
            | 1466
            | 1480
            | 1484
            | 1486
            | 1487
            | 1500..=1548
            | 2520..=2568
            | 2760..=2809
    )
}

fn records_experiment(action: usize) -> bool {
    registry::records_experiment(action)
        || matches!(
            action,
            67 | 421 | 427 | 431
                | 4145..=4147
                | 4150..=4169
                | 4180..=4185
                | 4320..=4323
                | 4326..=4328
                | 4330..=4332
                | 4335..=4339
                | 4343..=4348
                | 4360..=4366
                | 4870..=4875
                | 4883..=4884
        )
}

#[cfg(test)]
pub(crate) fn try_apply(
    sim: &mut Simulation,
    idx: usize,
    action: usize,
    ix: i32,
    iy: i32,
    spatial: &crate::sim::spatial::SpatialIndex,
) -> Option<f32> {
    try_apply_with(sim, idx, action, ix, iy, spatial, None)
}

pub fn try_apply_with(
    sim: &mut Simulation,
    idx: usize,
    action: usize,
    ix: i32,
    iy: i32,
    spatial: &crate::sim::spatial::SpatialIndex,
    neighbours: Option<(Vec<usize>, Vec<usize>)>,
) -> Option<f32> {
    let semantic_requirement = if action_requires_semantic_validation(action) {
        Some(eligible_band_for_action(sim, idx, action, ix, iy, spatial)?)
    } else {
        None
    };
    if (456..=470).contains(&action) {
        let actor = sim.organisms.get(idx)?;
        let mut nearby_indices = Vec::with_capacity(16);
        spatial.query_into(actor.x as i32, actor.y as i32, 6, &mut nearby_indices);
        if !religion_expanded::action_is_possible(sim, idx, action, &nearby_indices, sim.tick_count) {
            return None;
        }
    }
    if matches!(action, 2220 | 2221) {
        let actor = sim.organisms.get(idx)?;
        let mut nearby_indices = Vec::with_capacity(16);
        spatial.query_into(actor.x as i32, actor.y as i32, 6, &mut nearby_indices);
        if !relationships_deep::action_is_possible(sim, idx, action, &nearby_indices) {
            return None;
        }
    }
    if !registry::is_possible(sim, idx, action, ix, iy) {
        return None;
    }
    let reservation = if action_uses_atomic_reservation(action) {
        let requirement = semantic_requirement?;
        Some(reserve_action_resource(sim, idx, requirement.resource)?)
    } else {
        None
    };
    let deferred_resource = if action_uses_deferred_resource_charge(action) {
        semantic_requirement.map(|requirement| requirement.resource)
    } else {
        None
    };
    let bonus = workshop_bonus(sim, ix, iy, action);
    let trade = sim.organisms[idx].belongings.specialty().map(str::to_owned);
    let trade_practice = trade
        .as_ref()
        .and_then(|t| sim.organisms[idx].practice.get(t).copied())
        .unwrap_or(0.0);
    let spec_bonus = specialty_bonus(trade.as_deref(), action, trade_practice);
    let asp_bonus = aspiration_bonus(&sim.organisms[idx].aspiration, action);
    if let Some(cat) = category_for(action) {
        *sim.action_counts.entry(cat).or_insert(0) += 1;
        if matches!(
            action,
            5340..=5449 | 5460..=5509 | 5520..=5569 | 5700..=5749 |
            5760..=5809 | 5820..=5869 | 5880..=5929
        ) {
            let entry = sim.workshop_hits.entry(cat).or_insert((0, 0));
            if bonus > 1.0 {
                entry.0 += 1;
            } else {
                entry.1 += 1;
            }
        }
    }
    let mut ctx = ActionCtx::with_neighbours(sim, idx, ix, iy, spatial, neighbours);
    let healing = matches!(action, 246..=260 | 1320..=1369);
    // Who a remedy could reach, and their health before it, so a practised
    // healer's extra good lands on whoever the remedy actually helped.
    let before_remedy: Vec<(usize, f32)> = if healing {
        std::iter::once(idx)
            .chain(ctx.near.iter().copied())
            .map(|i| (i, ctx.sim.organisms[i].health))
            .collect()
    } else {
        Vec::new()
    };
    let r = if let Some(def) = registry::find(action) {
        (def.apply)(&mut ctx)
    } else {
        match action {
            26..=38 => resources::apply(action, &mut ctx),
            39..=50 => construction::apply(action, &mut ctx),
            51..=65 => crafting::apply(action, &mut ctx),
            66..=79 => knowledge::apply(action, &mut ctx),
            80..=89 => social::apply(action, &mut ctx),
            90..=95 => diplomacy::apply(action, &mut ctx),
            96..=106 => warfare::apply(action, &mut ctx),
            107..=116 => self_care::apply(action, &mut ctx),
            117..=125 => exploration::apply(action, &mut ctx),
            126..=140 => knowledge::apply(action, &mut ctx),
            141..=150 => cooking::apply(action, &mut ctx),
            151..=165 => crafting::apply(action, &mut ctx),
            166..=180 => construction::apply(action, &mut ctx),
            181..=190 => diplomacy::apply(action, &mut ctx),
            191..=200 => warfare::apply(action, &mut ctx),
            201..=210 => spiritual::apply(action, &mut ctx),
            211..=220 => exploration::apply(action, &mut ctx),
            221..=225 => self_care::apply(action, &mut ctx),
            226..=245 => relationships::apply(action, &mut ctx),
            246..=260 => medicine::apply(action, &mut ctx),
            261..=275 => family::apply(action, &mut ctx),
            276..=295 => economy::apply(action, &mut ctx),
            296..=315 => governance::apply(action, &mut ctx),
            316..=335 => art_culture::apply(action, &mut ctx),
            336..=355 => agriculture::apply(action, &mut ctx),
            356..=370 => animal_husbandry::apply(action, &mut ctx),
            371..=385 => environment::apply(action, &mut ctx),
            386..=405 => emotion::apply(action, &mut ctx),
            406..=420 => communication::apply(action, &mut ctx),
            421..=435 => science::apply(action, &mut ctx),
            436..=455 => military_strategy::apply(action, &mut ctx),
            456..=470 => religion_expanded::apply(action, &mut ctx),
            471..=485 => seasonal::apply(action, &mut ctx),
            486..=500 => legacy_death::apply(action, &mut ctx),
            501..=520 => education::apply(action, &mut ctx),
            521..=535 => ceremony::apply(action, &mut ctx),
            536..=537 => construction::apply(action, &mut ctx),
            540..=589 => ctx.pastime(pastimes::DOMESTIC[action - 540]),
            600..=649 => ctx.pastime(pastimes::HOBBIES[action - 600]),
            660..=710 => ctx.pastime(pastimes::URBAN[action - 660]),
            720..=770 => ctx.pastime(pastimes::ENTERTAINMENT[action - 720]),
            780..=830 => profession::apply(action, &mut ctx),
            840..=889 => ctx.pastime(pastimes::MODERN_TECH[action - 840]),
            900..=949 => nature_walk::apply(action, &mut ctx),
            960..=1011 => ctx.pastime(pastimes::TRANSPORT[action - 960]),
            1020..=1070 => ctx.pastime(pastimes::FITNESS[action - 1020]),
            1080..=1131 => creative_make::apply(action, &mut ctx),
            1140..=1189 => ctx.pastime(pastimes::FOOD_DRINK[action - 1140]),
            1200..=1249 => ctx.pastime(pastimes::CRAFTS_ADVANCED[action - 1200]),
            1260..=1310 => social_play::apply(action, &mut ctx),
            1320..=1369 => ctx.pastime(pastimes::MEDICINE_CARE[action - 1320]),
            1380..=1428 => ctx.pastime(pastimes::LEARNING[action - 1380]),
            1440..=1489 => travel_explore::apply(action, &mut ctx),
            1500..=1548 => ctx.pastime(pastimes::SPIRITUAL_PRACTICE[action - 1500]),
            1560..=1608 => ctx.pastime(pastimes::COURT_POLITICS[action - 1560]),
            1620..=1668 => ctx.pastime(pastimes::CHILDCARE[action - 1620]),
            1680..=1729 => work_trade::apply(action, &mut ctx),
            1740..=1790 => ctx.pastime(pastimes::CRIME_LAW[action - 1740]),
            1800..=1849 => ctx.pastime(pastimes::SEAFARING[action - 1800]),
            1860..=1909 => arts_performance::apply(action, &mut ctx),
            1920..=1969 => agriculture_advanced::apply(action, &mut ctx),
            1980..=2029 => animal_handling::apply(action, &mut ctx),
            2040..=2089 => ctx.pastime(pastimes::INDUSTRY[action - 2040]),
            2100..=2149 => ctx.pastime(pastimes::TECH_USE[action - 2100]),
            2160..=2212 => survival::apply(action, &mut ctx),
            2220..=2269 => relationships_deep::apply(action, &mut ctx),
            2280..=2329 => ctx.pastime(pastimes::SELF_IMPROVEMENT[action - 2280]),
            2340..=2389 => ctx.pastime(pastimes::EMOTION_DEEP[action - 2340]),
            2400..=2449 => ctx.pastime(pastimes::COSMIC_ARTS[action - 2400]),
            2460..=2509 => ctx.pastime(pastimes::SHADOW_ARTS[action - 2460]),
            2520..=2568 => ctx.pastime(pastimes::RITUAL_ADVANCED[action - 2520]),
            2580..=2629 => ctx.pastime(pastimes::ARCHITECTURE_DESIGN[action - 2580]),
            2640..=2689 => ctx.pastime(pastimes::LEADERSHIP[action - 2640]),
            2700..=2749 => trade_advanced::apply(action, &mut ctx),
            2760..=2809 => ctx.pastime(pastimes::THEOLOGY[action - 2760]),
            2820..=2869 => cooking_world::apply(action, &mut ctx),
            2880..=2929 => ctx.pastime(pastimes::COMMUNITY[action - 2880]),
            2940..=2989 => ctx.pastime(pastimes::HOME_DECOR[action - 2940]),
            3000..=3049 => ctx.pastime(pastimes::SCHOLARLY[action - 3000]),
            3060..=3109 => celestial_work::apply(action, &mut ctx),
            3120..=3169 => ctx.pastime(pastimes::MYTHMAKING[action - 3120]),
            3180..=3229 => ctx.pastime(pastimes::LOGISTICS[action - 3180]),
            3240..=3289 => ctx.pastime(pastimes::ORAL_HISTORY[action - 3240]),
            3300..=3349 => ctx.pastime(pastimes::INFRASTRUCTURE_WORK[action - 3300]),
            3360..=3409 => ctx.pastime(pastimes::TEACHING_ADVANCED[action - 3360]),
            3420..=3469 => caretaking_advanced::apply(action, &mut ctx),
            3480..=3525 => ctx.pastime(pastimes::DEEP_CRAFT[action - 3480]),
            3540..=3589 => ctx.pastime(pastimes::GARDENING[action - 3540]),
            3600..=3649 => ctx.pastime(pastimes::FESTIVAL_PREP[action - 3600]),
            3660..=3709 => ctx.pastime(pastimes::MARTIAL[action - 3660]),
            3720..=3769 => ctx.pastime(pastimes::MASONRY_WORK[action - 3720]),
            3780..=3829 => ctx.pastime(pastimes::WOODWORK[action - 3780]),
            3840..=3889 => ctx.pastime(pastimes::METALWORK[action - 3840]),
            3900..=3949 => ctx.pastime(pastimes::GLASSWORK[action - 3900]),
            3960..=4009 => ctx.pastime(pastimes::TEXTILES[action - 3960]),
            4020..=4069 => ctx.pastime(pastimes::LEATHERWORK[action - 4020]),
            4080..=4124 => ctx.pastime(pastimes::CERAMICS_POTTERY[action - 4080]),
            4140..=4189 => ctx.pastime(pastimes::SCIENCE_LAB[action - 4140]),
            4200..=4249 => ctx.pastime(pastimes::FIELD_RESEARCH[action - 4200]),
            4260..=4309 => ctx.pastime(pastimes::CYBER_ACTION[action - 4260]),
            4320..=4369 => bio_action::apply(action, &mut ctx),
            4380..=4429 => ctx.pastime(pastimes::ECOLOGICAL[action - 4380]),
            4440..=4489 => ctx.pastime(pastimes::MOUNTAINEERING[action - 4440]),
            4500..=4549 => water_sports::apply(action, &mut ctx),
            4560..=4609 => ctx.pastime(pastimes::STARGAZING[action - 4560]),
            4620..=4669 => ctx.pastime(pastimes::EMERGENCY_RESPONSE[action - 4620]),
            4680..=4729 => ctx.pastime(pastimes::POLITICAL_ACTION[action - 4680]),
            4740..=4789 => ctx.pastime(pastimes::ORBITAL_ACT[action - 4740]),
            4800..=4849 => ctx.pastime(pastimes::MARTIAN_ACT[action - 4800]),
            4860..=4910 => ctx.pastime(pastimes::XENOBIOLOGY[action - 4860]),
            4920..=4969 => ctx.pastime(pastimes::SINGULARITY_ACT[action - 4920]),
            4980..=5029 => ctx.pastime(pastimes::COSMIC_ENGINEER[action - 4980]),
            5040..=5089 => ctx.pastime(pastimes::DREAMWORK[action - 5040]),
            5100..=5149 => ctx.pastime(pastimes::NEGOTIATION[action - 5100]),
            5160..=5209 => ctx.pastime(pastimes::HISTORICAL_RECORD[action - 5160]),
            5220..=5269 => ctx.pastime(pastimes::COURIER[action - 5220]),
            5280..=5329 => beekeeping::apply(action, &mut ctx),
            5340..=5389 => cafe_work::apply(action, &mut ctx) * 0.8 * bonus,
            5400..=5449 => barista_advanced::apply(action, &mut ctx) * 1.4 * bonus,
            5460..=5509 => retail::apply(action, &mut ctx) * 1.2 * bonus,
            5520..=5569 => tech_devops::apply(action, &mut ctx) * 1.8 * bonus,
            5580..=5629 => childhood::apply(action, &mut ctx) * 1.6,
            5640..=5689 => elder_life::apply(action, &mut ctx) * 1.5,
            5700..=5749 => journalism::apply(action, &mut ctx) * 1.3 * bonus,
            5760..=5809 => fashion::apply(action, &mut ctx) * 1.1 * bonus,
            5820..=5869 => butchery::apply(action, &mut ctx) * 1.7 * bonus,
            5880..=5929 => distillation::apply(action, &mut ctx) * 2.0 * bonus,
            _ => return None,
        }
    };
    if r > 0.0 && records_experiment(action) {
        ctx.sim.organisms[idx].knowledge.experimented(ctx.tick);
    }
    // Healers learn by tending, and a practised one does more good with each
    // remedy: whatever health it restored is raised by up to half again.
    // Only a remedy that restored someone's health is healing practice; care
    // that heals nobody (teaching a child to walk) teaches no healing, and a
    // medicine that healed nobody counts as a failed attempt, whatever its reward.
    let r = if healing {
        let level = ctx.org().skills.level(crate::organism::skills::Skill::Healing);
        let mut healed_anyone = false;
        for &(i, before) in &before_remedy {
            let o = &mut ctx.sim.organisms[i];
            let restored = o.health - before;
            if restored > 0.0 {
                healed_anyone = true;
                o.health = (o.health + restored * skilled_remedy_bonus(level)).min(1.0);
            }
        }
        if healed_anyone {
            ctx.practised(crate::organism::skills::Skill::Healing, true);
            r * (1.0 + level * 0.5)
        } else {
            if (246..=260).contains(&action) {
                ctx.practised(crate::organism::skills::Skill::Healing, false);
            }
            r
        }
    } else {
        r
    };
    if r <= 0.0 {
        if let Some(snapshot) = reservation {
            restore_action_resource(ctx.sim, idx, snapshot);
        }
    } else if let Some(resource) = deferred_resource {
        let _charged = reserve_action_resource(ctx.sim, idx, resource)
            .unwrap_or_else(|| panic!("validated action {action} lost its resource before commit"));
    }
    if spec_bonus > 1.0 {
        if let Some(t) = trade {
            // An apprentice (a teen with a trade) practises twice as fast.
            let teen = ctx.sim.organisms[idx].age_stage() == AgeStage::Teen;
            let p = ctx.sim.organisms[idx].practice.entry(t).or_insert(0.0);
            *p = bonus::grow_practice(*p);
            if teen {
                *p = bonus::grow_practice(*p);
            }
        }
    }
    Some(r * spec_bonus * asp_bonus)
}

/// Extra share of the health a remedy restores, for a healer at `level`.
pub(crate) fn skilled_remedy_bonus(level: f32) -> f32 {
    level.clamp(0.0, 1.0) * 0.5
}

pub mod agriculture;

pub mod agriculture_advanced;

pub mod animal_handling;

pub mod animal_husbandry;

pub mod art_culture;

pub mod arts_performance;

pub mod barista_advanced;

pub mod beekeeping;

pub mod bio_action;

pub mod butchery;

pub mod cafe_work;

pub mod caretaking_advanced;

pub mod celestial_work;

pub mod ceremony;

pub mod childhood;

pub mod communication;

pub mod construction;

pub mod cooking;

pub mod cooking_world;

pub mod crafting;

pub mod creative_make;

pub mod ctx;

pub mod diplomacy;

pub mod distillation;

pub mod economy;

pub mod education;

pub mod elder_life;

pub mod emotion;

pub mod environment;

pub mod exploration;

pub mod family;

pub mod fashion;

pub mod governance;

pub mod journalism;

pub mod knowledge;

pub mod legacy_death;

pub mod medicine;

pub mod military_strategy;

pub mod nature_walk;

pub mod profession;

pub mod relationships;

pub mod relationships_deep;

pub mod religion_expanded;

pub mod resources;

pub mod retail;

pub mod science;

pub mod seasonal;

pub mod self_care;

pub mod social;

pub mod social_play;

pub mod spiritual;

pub mod survival;

pub mod tech_devops;

pub mod trade_advanced;

pub mod travel_explore;

pub mod warfare;

pub mod water_sports;

pub mod work_trade;
