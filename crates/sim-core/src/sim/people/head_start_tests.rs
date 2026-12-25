use super::*;
use crate::organism::family_words::family_words;
use crate::sim::simulation::Simulation;
use std::collections::BTreeMap;

fn camps(sim: &Simulation) -> BTreeMap<String, Vec<usize>> {
    let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for (index, person) in sim.organisms.iter().enumerate() {
        if person.alive {
            members
                .entry(person.lineage_id.to_string())
                .or_default()
                .push(index);
        }
    }
    members
}

fn camp_home(sim: &Simulation, members: &[usize]) -> (f32, f32) {
    let person = &sim.organisms[members[0]];
    (person.home_x, person.home_y)
}

fn majority_word(sim: &Simulation, members: &[usize], concept: &str) -> Option<String> {
    let mut counts: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for (order, &index) in members.iter().enumerate() {
        if let Some(word) = sim.organisms[index].heritage.vocabulary().known_word(concept) {
            let entry = counts.entry(word).or_insert((0, order));
            entry.0 += 1;
            entry.1 = entry.1.min(order);
        }
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1 .0.cmp(&b.1 .0).then(b.1 .1.cmp(&a.1 .1)))
        .map(|(word, _)| word.to_string())
}

fn closest_camps(sim: &Simulation) -> (Vec<usize>, Vec<usize>) {
    let camps = camps(sim);
    let names: Vec<&String> = camps.keys().collect();
    let mut best: Option<(usize, usize)> = None;
    for left in 0..names.len() {
        for right in (left + 1)..names.len() {
            let closer = match best {
                Some((a, b)) => {
                    let (ax, ay) = camp_home(sim, &camps[names[a]]);
                    let (bx, by) = camp_home(sim, &camps[names[b]]);
                    let (cx, cy) = camp_home(sim, &camps[names[left]]);
                    let (dx, dy) = camp_home(sim, &camps[names[right]]);
                    let have = (ax - bx).det_hypot(ay - by);
                    let next = (cx - dx).det_hypot(cy - dy);
                    next.total_cmp(&have).is_lt()
                }
                None => true,
            };
            if closer {
                best = Some((left, right));
            }
        }
    }
    let (left, right) = best.expect("two tribes");
    (camps[names[left]].clone(), camps[names[right]].clone())
}

fn shows_drift(sim: &Simulation, index: usize) -> bool {
    let person = &sim.organisms[index];
    let rows = family_words(person, &sim.organisms);
    let Some(mother) = rows.iter().find(|row| row.relation == "mother" && row.remembered) else {
        return false;
    };
    FAMILY_WORD_CONCEPTS.iter().any(|concept| {
        let own = person.heritage.vocabulary().known_word(concept);
        let theirs = mother.vocabulary.get(*concept).map(String::as_str);
        matches!((own, theirs), (Some(child), Some(parent)) if child != parent)
    })
}

#[test]
fn a_head_start_keeps_the_same_people_and_moves_their_language_forward() {
    for seed in [1_u64, 42, 99, 2_026] {
        let plain = Simulation::new(seed);
        let head = Simulation::new_head_start(seed);
        assert_eq!(head.tick_count, 0, "seed {seed} left year one");
        let living: Vec<_> = head.organisms.iter().filter(|person| person.alive).collect();
        assert_eq!(living.len(), plain.organisms.len(), "seed {seed}");
        for (before, after) in plain.organisms.iter().zip(living) {
            assert_eq!(before.id, after.id, "seed {seed}");
            assert_eq!((before.x, before.y), (after.x, after.y), "seed {seed}");
            assert_eq!(before.lineage_id, after.lineage_id, "seed {seed}");
        }
        assert!(head.organisms.len() > plain.organisms.len(), "seed {seed}");

        let (left_members, right_members) = closest_camps(&head);
        let mut shared = 0;
        let mut apart = 0;
        for concept in FAMILY_WORD_CONCEPTS {
            let left = majority_word(&head, &left_members, concept);
            let right = majority_word(&head, &right_members, concept);
            if left.is_some() && left == right {
                shared += 1;
            } else if left.is_some() && right.is_some() {
                apart += 1;
            }
        }
        assert!(
            apart >= 1,
            "seed {seed}: neighbouring tribes still say every word the same"
        );
        assert!(shared >= 1, "seed {seed}: neighbouring tribes share no word");
        assert!(
            left_members
                .iter()
                .chain(right_members.iter())
                .all(|&index| shows_drift(&head, index)),
            "seed {seed}: word history does not show the drift"
        );
    }
}

#[test]
fn the_same_seed_plants_the_same_head_start_and_a_save_keeps_it() {
    let once = Simulation::new_head_start(42);
    let twice = Simulation::new_head_start(42);
    let words = |sim: &Simulation| {
        sim.organisms
            .iter()
            .map(|person| {
                (
                    person.id.to_string(),
                    person.alive,
                    person.parent_id.clone(),
                    FAMILY_WORD_CONCEPTS
                        .iter()
                        .map(|concept| {
                            person
                                .heritage
                                .vocabulary()
                                .word(concept)
                                .unwrap_or("")
                                .to_string()
                        })
                        .collect::<Vec<_>>(),
                )
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(words(&once), words(&twice));

    let restored = Simulation::from_save(once.world_seed, once.to_save_state());
    assert_eq!(words(&once), words(&restored));
    let child = restored
        .organisms
        .iter()
        .position(|person| person.alive && !person.parent_id.is_empty())
        .expect("a child");
    assert!(shows_drift(&restored, child));
}
