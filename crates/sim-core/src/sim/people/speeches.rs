//! Local assemblies. A leader can invite people, but a meeting only happens
//! when they reach the same plaza. The agenda comes from those present.

use super::{age_stage::AgeStage, family_outings::chebyshev};
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;

const INVITE: u64 = DAY_LENGTH * 3 / 10;
const SESSION: u64 = 60;
const PLAZA: i32 = 4;
const RESERVE: u64 = 5;

fn fit_for_assembly(world: &impl World, idx: usize) -> bool {
    let o = &world.people()[idx];
    o.alive
        && o.energy >= 0.35
        && o.hydration >= 0.35
        && o.fear_level <= 0.5
        && o.infection() < 0.4
        && o.water_ticks == 0
        && o.mounted_vehicle().is_none()
        && !matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
}

pub(crate) fn assign_speech(
    world: &mut impl World,
    idx: usize,
    ids: &FxHashMap<Sym, usize>,
    spatial: &impl Nearby,
) {
    let tick = world.now();
    let phase = tick % DAY_LENGTH;
    if (tick / DAY_LENGTH).is_multiple_of(2)
        || !(INVITE..INVITE + 2 * SESSION).contains(&phase)
        || !world.on_minute(SESSION, idx as u64)
        || !fit_for_assembly(world, idx)
    {
        return;
    }
    let o = &world.people()[idx];
    let lineage = o.lineage_id;
    let Some(&leader) = world.leader(lineage.as_str()).and_then(|id| ids.get(id)) else {
        return;
    };
    let speaking = phase >= INVITE + SESSION;
    if (speaking && idx != leader) || !fit_for_assembly(world, leader) {
        return;
    }
    let speaker = &world.people()[leader];
    if speaker.lineage_id != lineage {
        return;
    }
    let home = (speaker.home_x as i32, speaker.home_y as i32);
    let Some((_, _, center)) = world
        .towns(lineage)
        .filter(|&(_, _, planned)| planned)
        .map(|(id, centre, _)| (id, centre))
        .filter(|(_, p)| is_good_land_target(world, p.0, p.1))
        .map(|(id, p)| (chebyshev(home, p), id, p))
        .min()
    else {
        return;
    };
    let d = chebyshev((o.x as i32, o.y as i32), center);
    if speaking {
        if d <= PLAZA {
            hold_assembly(world, idx, center, spatial);
        }
        return;
    }
    if o.journey.is_some() || o.wander_target.is_some() || o.intent.is_some() || d <= PLAZA {
        return;
    }
    if idx == leader {
        if d > 64 {
            return;
        }
    } else if d > 16
        || (o.wealth() > 0
            && o.traits.social_tendency < 0.5
            && o.traits.curiosity < 0.6
            && o.fear_level < 0.25)
    {
        return;
    }
    let target = (
        center.0 + (idx % 3) as i32 - 1,
        center.1 + ((idx / 3) % 3) as i32 - 1,
    );
    let target = if is_good_land_target(world, target.0, target.1) {
        target
    } else {
        center
    };
    let thought = if idx == leader {
        "going to give a speech"
    } else {
        "going to the town meeting"
    };
    world.people_mut()[idx].begin_journey(target, thought, tick);
}

fn hold_assembly(world: &mut impl World, leader: usize, center: (i32, i32), spatial: &impl Nearby) {
    let speaker = &world.people()[leader];
    let lineage = speaker.lineage_id;
    let id = speaker.id.to_string();
    let here = (speaker.x as i32, speaker.y as i32);
    let mut audience: Vec<_> = spatial
        .query(center.0, center.1, PLAZA)
        .into_iter()
        .filter(|&j| {
            let p = &world.people()[j];
            let at = (p.x as i32, p.y as i32);
            j != leader
                && p.lineage_id == lineage
                && fit_for_assembly(world, j)
                && chebyshev(center, at) <= PLAZA
                && chebyshev(here, at) <= PLAZA
        })
        .collect();
    if audience.is_empty() {
        return;
    }
    // Hear those without savings first, then the hungriest households.
    audience.sort_by(|&a, &b| {
        let (a, b) = (&world.people()[a], &world.people()[b]);
        a.wealth()
            .cmp(&b.wealth())
            .then_with(|| a.energy.total_cmp(&b.energy))
            .then_with(|| a.id.as_str().cmp(b.id.as_str()))
    });
    let tick = world.now();
    let relief = world.has_law(&lineage, Law::SafetyNet);
    let debate = world.has_law(&lineage, Law::FreedomOfSpeech);
    let mut treasury = world.treasury(&lineage);
    let mut helped = 0;
    let mut petitions = 0;
    for j in audience {
        let p = &mut world.people_mut()[j];
        let need = p.wealth() == 0 && p.energy < 0.6 && p.food() == 0;
        let aid = need && relief && treasury > RESERVE && helped < 3;
        if need {
            petitions += 1;
        }
        let thought = if aid {
            treasury -= 1;
            p.earn(1);
            helped += 1;
            "received help for groceries"
        } else if need && debate {
            "asking for help with food"
        } else if debate && p.fear_level >= 0.25 {
            "asking about neighborhood safety"
        } else {
            "listening to a speech"
        };
        p.think(thought, tick);
        let change = if aid {
            0.08
        } else if need && !debate {
            -0.02
        } else if debate {
            0.01
        } else {
            0.
        };
        if change != 0. {
            let trust = p.org_trust.entry(id.clone()).or_default();
            *trust = (*trust + change).clamp(-1., 1.);
        }
    }
    world.spend_treasury(&lineage, helped);
    let topic = if helped > 0 {
        "the assembly granted emergency food aid"
    } else if petitions > 0 && debate {
        "residents petitioned the leader for food relief"
    } else if debate {
        "the leader took questions in the plaza"
    } else {
        "the leader addressed the town in the plaza"
    };
    world.people_mut()[leader].think(
        if petitions > 0 && debate {
            "hearing food petitions"
        } else {
            "addressing the town"
        },
        tick,
    );
    let name = world
        .known_name(lineage.as_str())
        .cloned()
        .unwrap_or_else(|| lineage.to_string());
    world.event("speech", &name, topic);
}

#[cfg(test)]
#[path = "speeches_tests.rs"]
mod tests;
