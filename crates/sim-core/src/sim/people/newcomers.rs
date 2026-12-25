//! People the player sends into the world arrive ready to live:
//! adults, fed and rested, in couples when they come as a group, and of
//! whichever sex a tribe they join has run out of. Before this every
//! "new tribe" was five orphaned infants, and a single newcomer to a tribe
//! with no mothers left was as likely as not another man.

use crate::organism::organism::Sex;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;
use rand::RngExt;

/// Sexes for `n` newcomers to `lineage`: alternating for a group so it
/// pairs into couples; for one person joining a tribe, the sex its
/// adults lack, if it lacks one.
pub(crate) fn newcomer_sexes(world: &mut impl World, lineage: &str, n: u32) -> Vec<Option<Sex>> {
    if n != 1 {
        let first = Sex::random(world.rng());
        let other = match first {
            Sex::Male => Sex::Female,
            Sex::Female => Sex::Male,
        };
        return (0..n)
            .map(|i| Some(if i % 2 == 0 { first } else { other }))
            .collect();
    }
    let (mut women, mut men) = (0u32, 0u32);
    for o in world
        .people()
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage)
    {
        if AgeStage::from_age(o.age, o.max_age).can_reproduce() {
            match o.sex {
                Sex::Female => women += 1,
                Sex::Male => men += 1,
            }
        }
    }
    let needed = match (women, men) {
        (0, m) if m > 0 => Some(Sex::Female),
        (w, 0) if w > 0 => Some(Sex::Male),
        _ => None,
    };
    vec![needed]
}

/// The world's first people are a band, not a nursery: mostly young
/// adults who can raise families from the start, with some children and
/// youths among them.
pub(crate) fn grow_founders(world: &mut impl World, first: usize) {
    for i in first..world.people().len() {
        // Young adults, with their families still ahead of them.
        let span = if world.rng().random::<f32>() < 0.75 {
            world.rng().random_range(0.35f32..0.42)
        } else {
            world.rng().random_range(0.14f32..0.3)
        };
        let o = &mut world.people_mut()[i];
        o.age = (o.max_age as f32 * span) as u32;
    }
}

/// Ready everyone spawned from `first` on: grown, fed and healthy, and
/// tell the tribe they joined, if they joined one.
pub(crate) fn welcome_newcomers(world: &mut impl World, first: usize, lineage: &str) {
    if first < world.people().len() {
        world.accommodate_arrivals();
    }
    let now = world.now();
    let joined = world.people()[..first]
        .iter()
        .any(|o| o.alive && o.lineage_id == lineage);
    // A crowd represents a cross-section of adults. Keep single arrivals and
    // founding couples young enough to start a family. Sample inside the adult
    // boundaries to avoid rounding a new adult down to a teen.
    let crowd = world.people().len() - first > 4;
    for i in first..world.people().len() {
        let span = if crowd {
            world.rng().random_range(0.351f32..0.749)
        } else {
            world.rng().random_range(0.351f32..0.42)
        };
        let o = &mut world.people_mut()[i];
        o.age = (o.max_age as f32 * span) as u32;
        o.energy = o.energy.max(0.85);
        o.hydration = o.hydration.max(0.85);
        o.health = o.health.max(0.95);
        o.think(
            if joined {
                "sent by the gods to a new home"
            } else {
                "woke in a strange land, with the others"
            },
            now,
        );
    }
    let arrived = world.people().len() - first;
    if joined && arrived > 0 {
        let name = world
            .known_name(lineage)
            .cloned()
            .unwrap_or_else(|| "a tribe".to_string());
        let detail = if arrived == 1 {
            "welcomed a newcomer sent by the gods".to_string()
        } else {
            format!("welcomed {arrived} newcomers sent by the gods")
        };
        world.event("life", &name, &detail);
    }
}

#[cfg(test)]
#[path = "newcomers_tests.rs"]
mod tests;
