//! An optional year-one world where language has already started to drift.
//!
//! A few hundred simulated years would be millions of ticks before the
//! player sees anything. Instead the tribes share one parent language, then
//! each one changes the words that match the land it lives on. The people
//! the player meets say the new words; their parents, still remembered, say
//! the old ones. A normal world never comes through here.

use crate::sim::people::ports::*;
use std::collections::BTreeMap;

use crate::math::DetMath;
use crate::organism::family_words::FAMILY_WORD_CONCEPTS;
use crate::organism::organism::{generate_name, Organism, Sex};
use crate::organism::vocabulary::Vocabulary;
use crate::sim::cosmos::YEAR_LENGTH_TICKS;

use super::spawn::seeded_id;

/// How many years older a remembered parent is than their child.
const PARENT_YEARS: u32 = 25;

struct Tribe {
    members: Vec<usize>,
    x: f32,
    y: f32,
    biome: Biome,
}

pub(crate) fn plant_language_head_start(world: &mut impl World) {
    let tribes = head_start_tribes(world);
    if tribes.len() < 2 {
        return;
    }
    let proto = Vocabulary::generate(world.rng());
    let mut spoken = drifted_vocabularies(&proto, &tribes, world.rng());
    let (left, right) = neighbour_pair(&tribes);
    separate_neighbours(&mut spoken, left, right, world.rng());
    assign_tribal_words(world, &tribes, &spoken);
    remember_parents(world, &tribes, &proto);
}

fn head_start_tribes(world: &impl World) -> Vec<Tribe> {
    let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, person) in world.people().iter().enumerate() {
        if person.alive {
            members
                .entry(person.lineage_id.to_string())
                .or_default()
                .push(index);
        }
    }
    members
        .into_values()
        .filter_map(|indexes| tribe_from_members(world, indexes))
        .collect()
}

fn tribe_from_members(world: &impl World, members: Vec<usize>) -> Option<Tribe> {
    let first = *members.first()?;
    let person = &world.people()[first];
    let x = person.home_x;
    let y = person.home_y;
    Some(Tribe {
        members,
        x,
        y,
        biome: world.land().biome_at(x as i32, y as i32),
    })
}

fn assign_tribal_words(world: &mut impl World, tribes: &[Tribe], spoken: &[Vocabulary]) {
    for (tribe, words) in tribes.iter().zip(spoken) {
        for &index in &tribe.members {
            let person = &mut world.people_mut()[index];
            person.adopt_words(words.clone());
            if person.generation == 0 {
                person.generation = 1;
            }
        }
    }
}

fn remember_parents(world: &mut impl World, tribes: &[Tribe], proto: &Vocabulary) {
    let children: Vec<usize> = tribes
        .iter()
        .flat_map(|tribe| tribe.members.iter().copied())
        .collect();
    for child in children {
        attach_remembered_parent(world, child, proto);
    }
}

fn attach_remembered_parent(world: &mut impl World, child: usize, proto: &Vocabulary) {
    let person = &world.people()[child];
    let (x, y, home_x, home_y) = (person.x, person.y, person.home_x, person.home_y);
    let lineage = person.lineage_id;
    let age = person.age;
    let max_age = person.max_age;
    let traits = person.traits.clone();
    let years = YEAR_LENGTH_TICKS as u32;
    let id = seeded_id(world.rng(), 8);
    let name = generate_name(world.rng(), Sex::Female);
    let mut mother = Organism::new(
        id,
        name,
        x,
        y,
        0,
        String::new(),
        lineage,
        max_age.saturating_add(years.saturating_mul(PARENT_YEARS + 15)),
        traits,
    );
    mother.age = age.saturating_add(years.saturating_mul(PARENT_YEARS));
    mother.alive = false;
    mother.health = 0.0;
    mother.sex = Sex::Female;
    mother.home_x = home_x;
    mother.home_y = home_y;
    mother.adopt_words(proto.clone());
    mother.preserve_speech();
    let mother_id = mother.id.to_string();
    world.people_mut().push(mother);
    world.people_mut()[child].parent_id = mother_id;
}

/// One shared language, then each tribe changes the words for the land it
/// stands on, plus one more so two tribes on the same land still differ.
fn drifted_vocabularies(proto: &Vocabulary, tribes: &[Tribe], rng: &mut impl rand::Rng) -> Vec<Vocabulary> {
    tribes
        .iter()
        .enumerate()
        .map(|(index, tribe)| {
            let mut words = proto.clone();
            for concept in drift_concepts(tribe.biome, index) {
                words.drift_concept(concept, rng);
            }
            words
        })
        .collect()
}

fn drift_concepts(biome: Biome, salt: usize) -> Vec<&'static str> {
    let mut concepts = biome_words(biome);
    let extra = FAMILY_WORD_CONCEPTS[salt % FAMILY_WORD_CONCEPTS.len()];
    if !concepts.contains(&extra) {
        concepts.push(extra);
    } else {
        let next = FAMILY_WORD_CONCEPTS[(salt + 3) % FAMILY_WORD_CONCEPTS.len()];
        if !concepts.contains(&next) {
            concepts.push(next);
        }
    }
    concepts
}

/// The words a tribe is likely to reshape because of where it lives.
fn biome_words(biome: Biome) -> Vec<&'static str> {
    match biome {
        Biome::Wetland => vec!["water", "river"],
        Biome::Desert | Biome::Badlands => vec!["fire", "sun"],
        Biome::Tundra | Biome::Taiga => vec!["fire", "home"],
        Biome::Forest | Biome::Jungle => vec!["home", "friend"],
        Biome::Volcanic => vec!["fire", "danger"],
        Biome::Grassland | Biome::Savanna => vec!["food", "home"],
    }
}

/// The closest camps, preferring two that live on different land when one
/// such pair sits near that closest distance.
fn neighbour_pair(tribes: &[Tribe]) -> (usize, usize) {
    let mut pairs = Vec::new();
    for left in 0..tribes.len() {
        for right in (left + 1)..tribes.len() {
            let distance = (tribes[left].x - tribes[right].x).det_hypot(tribes[left].y - tribes[right].y);
            let different_land = tribes[left].biome != tribes[right].biome;
            pairs.push((left, right, distance, different_land));
        }
    }
    pairs.sort_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)));
    let closest = pairs[0].2;
    let nearby = closest * 1.35 + 8.0;
    pairs
        .iter()
        .filter(|pair| pair.3 && pair.2 <= nearby)
        .min_by(|a, b| a.2.total_cmp(&b.2).then(a.0.cmp(&b.0)).then(a.1.cmp(&b.1)))
        .map(|pair| (pair.0, pair.1))
        .unwrap_or((pairs[0].0, pairs[0].1))
}

fn separate_neighbours(spoken: &mut [Vocabulary], left: usize, right: usize, rng: &mut impl rand::Rng) {
    if family_words_differ(&spoken[left], &spoken[right]) {
        return;
    }
    for _ in 0..8 {
        spoken[right].drift_concept("food", rng);
        if spoken[left].word("food") != spoken[right].word("food") {
            return;
        }
    }
}

fn family_words_differ(left: &Vocabulary, right: &Vocabulary) -> bool {
    FAMILY_WORD_CONCEPTS
        .iter()
        .any(|concept| left.word(concept) != right.word(concept))
}

#[cfg(test)]
#[path = "head_start_tests.rs"]
mod tests;
