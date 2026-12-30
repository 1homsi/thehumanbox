//! Practising a skill: the practice itself, the milestones people remember,
//! and what kin and friends nearby pick up by watching. The learning curves
//! live in `organism::skills`.

use crate::organism::skills::{self, Milestone, Skill};
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::daily_work::note_work_outcome;
use crate::sim::people::ports::*;
use rand::RngExt;

/// People this close (tiles, Manhattan) see the work done.
const WATCH_REACH: f32 = 5.0;
/// At most this many people learn from one piece of work.
const MAX_WATCHERS: usize = 3;
/// A child watching their own parent learns this much faster.
const PARENT_BONUS: f32 = 2.0;

/// Record an attempt at `skill` by `idx`: the worker practises, and on a
/// success kin and friends among `nearby` learn a little by watching.
/// Returns the extra units a practised hand gets from a success (0 or 1).
pub(crate) fn practise_skill(
    world: &mut impl World,
    idx: usize,
    skill: Skill,
    succeeded: bool,
    nearby: &[usize],
) -> u8 {
    note_work_outcome(world, idx, skill, succeeded);
    learn_from_work(world, idx, skill, succeeded, nearby);
    if !succeeded {
        return 0;
    }
    let chance = skills::extra_yield_chance(world.people()[idx].skills.level(skill));
    u8::from(chance > 0.0 && world.rng().random::<f32>() < chance)
}

/// A lesson has the same learning and teaching effects as productive
/// work, without rolling for a bonus item the trainee cannot collect.
pub(crate) fn learn_from_work(
    world: &mut impl World,
    idx: usize,
    skill: Skill,
    succeeded: bool,
    nearby: &[usize],
) {
    let (before, after) = {
        let o = &mut world.people_mut()[idx];
        let aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity)
            * o.boons.learning();
        let before = o.skills.level(skill);
        o.skills
            .set(skill, before + skills::practice_gain(before, succeeded, aptitude));
        (before, o.skills.level(skill))
    };
    if let Some(milestone) = skills::milestone_crossed(before, after) {
        skill_milestone(world, idx, skill, milestone);
    }
    if !succeeded {
        return;
    }
    {
        // Work that keeps going well grows on a person.
        let o = &mut world.people_mut()[idx];
        let liked = o.skills.feeling(skill) + crate::organism::skills::LIKING_PER_SUCCESS;
        if o.skills.feeling(skill) >= 0.0 {
            o.skills.set_feeling(skill, liked);
        }
    }
    teach_by_example(world, idx, skill, after, nearby);
}

/// Kin and friends close enough to see the work learn from it.
pub(crate) fn teach_by_example(
    world: &mut impl World,
    idx: usize,
    skill: Skill,
    level: f32,
    nearby: &[usize],
) {
    let (wx, wy) = (world.people()[idx].x, world.people()[idx].y);
    let worker_id = world.people()[idx].id;
    let worker_lineage = world.people()[idx].lineage_id;
    let watchers: Vec<usize> = nearby
        .iter()
        .copied()
        .filter(|&i| i != idx)
        .filter(|&i| {
            let o = &world.people()[i];
            o.alive
                && (o.x - wx).abs() + (o.y - wy).abs() <= WATCH_REACH
                && o.age_stage() != AgeStage::Infant
                && o.skills.level(skill) + 0.05 < level
                // Their own child learns from them whichever line the child
                // was born into.
                && (o.lineage_id == worker_lineage
                    || o.friends.contains_key(worker_id.as_str())
                    || o.parent_id == worker_id
                    || o.father_id.as_deref() == Some(worker_id.as_str()))
        })
        .take(MAX_WATCHERS)
        .collect();
    for w in watchers {
        let (before, after) = {
            let o = &mut world.people_mut()[w];
            let mut aptitude = skills::aptitude(o.age_stage(), o.traits.memory_strength, o.traits.curiosity);
            if o.parent_id == worker_id || o.father_id.as_deref() == Some(worker_id.as_str()) {
                aptitude *= PARENT_BONUS;
            }
            let before = o.skills.level(skill);
            o.skills
                .set(skill, before + skills::watching_gain(before, level, aptitude));
            (before, o.skills.level(skill))
        };
        world.life_mut().lessons_watched += 1;
        if before < 0.01 && after >= 0.01 {
            let tick = world.now();
            let teacher = world.people()[idx].name.clone();
            world.people_mut()[w].log_life_rel(
                tick,
                "learned",
                format!("began to learn {} by watching {}", skill.name(), teacher),
                Some(worker_id.to_string()),
                Some(teacher),
            );
        }
        if let Some(milestone) = skills::milestone_crossed(before, after) {
            skill_milestone(world, w, skill, milestone);
        }
    }
}

fn skill_milestone(world: &mut impl World, idx: usize, skill: Skill, milestone: Milestone) {
    let now = world.now();
    let (people, news) = world.telling();
    record_milestone(&mut people[idx], skill, milestone, now, news);
}

pub(crate) fn record_milestone(
    o: &mut crate::organism::organism::Organism,
    skill: Skill,
    milestone: Milestone,
    tick: u64,
    events: &mut impl News,
) {
    let text = match milestone {
        Milestone::Handy => format!("got the hang of {}", skill.name()),
        Milestone::Skilled => format!("became a skilled {}", skill.worker()),
        Milestone::Master => format!("became a master {}", skill.worker()),
    };
    o.log_life(tick, "skill", text.clone());
    if milestone == Milestone::Master {
        o.attributes.insert(format!("master {}", skill.worker()));
        o.joy_ticks = (o.joy_ticks + 120).min(1200);
        let name = o.name.clone();
        events.event(tick, "life", &name, &text);
    }
}

#[cfg(test)]
#[path = "skills_tests.rs"]
mod tests;
