//! What a tribe is known for. Once its grown members are, on average, handy at
//! one kind of work (fishing on the coast, woodcutting at the forest's edge),
//! the tribe becomes known for it. Its children grow up around that work and
//! start with a feel for it, and its people lean toward it when they choose
//! the day's work, so the craft passes down the generations. A tribe whose
//! people drift to other work loses the name in time.
//!
//! Worked out once a day from the people themselves, so nothing extra is saved.

use crate::organism::skills::Skill;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;

/// A tribe is known for a craft when its grown members average this much of it.
pub const KNOWN_FOR: f32 = 0.3;
/// Grown members a tribe needs before it is known for anything.
const MIN_GROWN: usize = 3;
/// A child growing up in such a tribe picks the craft up to this level by
/// being around it, a little each day.
pub const UPBRINGING: f32 = 0.15;
const UPBRINGING_PER_DAY: f32 = 0.01;

/// The craft `lineage` is known for, if any.
pub(crate) fn tribe_craft(world: &impl World, lineage: &str) -> Option<Skill> {
    world.life().lineage_crafts.get(lineage).copied()
}

/// Once a day: which craft each tribe is known for, and what its children pick up.
pub(crate) fn tick_tribe_crafts(world: &mut impl World) {
    for _ in 0..crate::sim::beat::beats(world.now(), DAY_LENGTH, DAY_LENGTH / 3) {
        tribe_crafts_day(world);
    }
}

fn tribe_crafts_day(world: &mut impl World) {
    let mut totals: std::collections::BTreeMap<&str, ([f32; Skill::ALL.len()], usize)> = Default::default();
    for o in world
        .people()
        .iter()
        .filter(|o| o.alive && !o.lineage_id.is_empty())
    {
        if !matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult | AgeStage::Elder) {
            continue;
        }
        let entry = totals.entry(o.lineage_id.as_str()).or_default();
        for (i, skill) in Skill::ALL.into_iter().enumerate() {
            entry.0[i] += o.skills.level(skill);
        }
        entry.1 += 1;
    }
    let mut crafts: Vec<(String, Option<Skill>)> = Vec::new();
    for (lineage, (sums, grown)) in totals {
        let best = (grown >= MIN_GROWN)
            .then(|| {
                Skill::ALL
                    .into_iter()
                    .zip(sums)
                    .map(|(s, sum)| (s, sum / grown as f32))
                    .filter(|&(_, mean)| mean >= KNOWN_FOR)
                    .max_by(|a, b| a.1.total_cmp(&b.1).then(b.0.cmp(&a.0)))
                    .map(|(s, _)| s)
            })
            .flatten();
        crafts.push((lineage.to_string(), best));
    }
    // The map is rebuilt from today's people, so a tribe with no grown
    // members left loses its craft too. The first pass after a world is
    // made or loaded fills it in quietly: those crafts are not news.
    let announce = world.life().lineage_crafts_ready;
    let before_all = std::mem::take(&mut world.life_mut().lineage_crafts);
    for (lineage, craft) in crafts {
        let before = before_all.get(&lineage).copied();
        if let Some(skill) = craft {
            world.life_mut().lineage_crafts.insert(lineage.clone(), skill);
            if announce && before != Some(skill) {
                let name = world
                    .known_name(&lineage)
                    .cloned()
                    .unwrap_or_else(|| "a tribe".to_string());
                world.event("life", &name, &format!("became known for their {}", skill.name()));
                let home = world.chronicle_home(&lineage);
                world.chronicle(&lineage, "craft", None, Some(skill.name()), home);
            }
        }
    }
    world.life_mut().lineage_crafts_ready = true;
    // Dread of a kind of work eases a little each day, as do the lessons
    // of deaths they saw, and children pick up the craft of the tribe they
    // grow up in.
    let crafts = std::mem::take(&mut world.life_mut().lineage_crafts);
    for o in world.people_mut().iter_mut().filter(|o| o.alive) {
        o.skills.ease_dread();
        o.lessons_mut().fade();
        if !matches!(o.age_stage(), AgeStage::Child | AgeStage::Teen) {
            continue;
        }
        let Some(&skill) = crafts.get(o.lineage_id.as_str()) else {
            continue;
        };
        let level = o.skills.level(skill);
        if level < UPBRINGING {
            o.skills.set(skill, (level + UPBRINGING_PER_DAY).min(UPBRINGING));
        }
    }
    world.life_mut().lineage_crafts = crafts;
}

#[cfg(test)]
#[path = "tribe_crafts_tests.rs"]
mod tests;
