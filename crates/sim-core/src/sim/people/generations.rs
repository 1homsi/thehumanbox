//! Generations. The founders of a tribe are generation 1; a child is one more
//! than its parent (the generation a person is in is stored as 0 for the
//! founders, so the number people see is `generation + 1`). The chronicle
//! marks the first great-grandchild and each fifth generation after.

use crate::sim::people::ports::*;
/// The generation a person is shown as: founders are the first.
pub fn shown_generation(stored: u32) -> u32 {
    stored + 1
}

/// The chronicle line for a tribe reaching a shown generation, if it is one of
/// the milestones.
pub fn milestone_line(tribe: &str, shown: u32) -> Option<String> {
    match shown {
        4 => Some(format!("the first great-grandchild of {tribe} is born")),
        n if n >= 5 && n % 5 == 0 => Some(format!("the {} generation of {tribe} is born", ordinal(n))),
        _ => None,
    }
}

fn ordinal(n: u32) -> String {
    let suffix = match (n % 100, n % 10) {
        (11..=13, _) => "th",
        (_, 1) => "st",
        (_, 2) => "nd",
        (_, 3) => "rd",
        _ => "th",
    };
    format!("{n}{suffix}")
}

/// Records each newborn's generation and marks the milestones a tribe
/// reaches for the first time.
pub(crate) fn note_generations(world: &mut impl World, born: &[(String, u32)]) {
    for (lineage, stored) in born {
        let shown = shown_generation(*stored);
        let reached = world.generations_reached(lineage);
        if shown <= reached {
            continue;
        }
        world.reach_generation(lineage, shown);
        // Every generation between the old and the new is reached, so a
        // milestone counts when this birth passes it.
        let tribe = world
            .known_name(lineage)
            .cloned()
            .unwrap_or_else(|| "a tribe".into());
        for passed in (reached + 1)..=shown {
            if let Some(line) = milestone_line(&tribe, passed) {
                world.event("generation", &tribe, &line);
                world.headline(format!("\u{1F9EC} {}", line[..1].to_uppercase() + &line[1..]));
            }
        }
    }
}

#[cfg(test)]
#[path = "generations_tests.rs"]
mod tests;
