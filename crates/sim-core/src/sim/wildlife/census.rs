//! The animal census: every 300 ticks the wild stock of each common kind is
//! counted, and the chronicle records when a kind is thinning, has died out,
//! or comes back. Recovery itself is up to the animals (see `wild_herds`).

use super::animal::AnimalKind;
use super::ports::*;

/// Ticks between two censuses.
pub(crate) const CENSUS_EVERY: u64 = 300;

/// The kinds that are counted: the wild and farm animals people share the land with.
const CENSUSED: [AnimalKind; 13] = [
    AnimalKind::Rabbit,
    AnimalKind::Deer,
    AnimalKind::Boar,
    AnimalKind::Bird,
    AnimalKind::Fish,
    AnimalKind::Wolf,
    AnimalKind::Bear,
    AnimalKind::Sheep,
    AnimalKind::Cow,
    AnimalKind::Horse,
    AnimalKind::Chicken,
    AnimalKind::Fox,
    AnimalKind::Cat,
];

/// Below this many, a kind is reported as nearly gone.
const FEW_LEFT: u32 = 3;

fn plural(kind: AnimalKind) -> &'static str {
    match kind {
        AnimalKind::Sheep => "sheep",
        AnimalKind::Deer => "deer",
        AnimalKind::Fish => "fish",
        AnimalKind::Wolf => "wolves",
        AnimalKind::Fox => "foxes",
        AnimalKind::Chicken => "chickens",
        AnimalKind::Rabbit => "rabbits",
        AnimalKind::Boar => "boars",
        AnimalKind::Bird => "birds",
        AnimalKind::Bear => "bears",
        AnimalKind::Cow => "cows",
        AnimalKind::Horse => "horses",
        AnimalKind::Cat => "cats",
        other => other.name(),
    }
}

impl<W: Habitat + People + Hunt> Turn<'_, W> {
    pub(crate) fn tick_animal_census(&mut self) {
        if self.tick_count == 0 || !crate::sim::beat::falls(self.tick_count, CENSUS_EVERY) {
            return;
        }
        let mut counts = vec![0u32; CENSUSED.len()];
        for a in self
            .wildlife
            .animals
            .iter()
            .filter(|a| a.alive && a.bonded_org.is_none())
        {
            if let Some(i) = CENSUSED.iter().position(|&k| k == a.kind) {
                counts[i] += 1;
            }
        }
        let prev = std::mem::take(&mut self.wildlife.animal_census);
        if prev.len() == counts.len() {
            for (i, &kind) in CENSUSED.iter().enumerate() {
                let (was, now) = (prev[i], counts[i]);
                let name = plural(kind);
                if was > 0 && now == 0 {
                    self.world.event(
                        "danger",
                        "world",
                        &format!("the last {} has died out", kind.name()),
                    );
                } else if was > FEW_LEFT && (1..=FEW_LEFT).contains(&now) {
                    self.world.event(
                        "danger",
                        "world",
                        &format!("only {now} {name} are left in the land"),
                    );
                } else if was == 0 && now >= FEW_LEFT {
                    self.world
                        .event("milestone", "world", &format!("{name} return to the land"));
                }
            }
        }
        self.wildlife.animal_census = counts;
    }
}

#[cfg(test)]
#[path = "census_tests.rs"]
mod tests;
