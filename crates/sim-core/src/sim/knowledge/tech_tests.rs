use super::*;
use crate::sim::settlements::buildings::{Building, BuildingKind};
use crate::{
    organism::organism::Organism,
    sim::{
        simulation::Simulation,
        tribes::government::{Government, LawKind},
    },
};
use rand_chacha::ChaCha8Rng;
use std::collections::VecDeque;
#[cfg(test)]
fn research_profile(
    tick: u64,
    lineage_id: &str,
    members: &[usize],
    organisms: &[Organism],
    buildings: &[Building],
    government: Option<&Government>,
) -> ResearchProfile {
    let owned: Vec<&Building> = buildings
        .iter()
        .filter(|building| building.owner_lineage.as_deref() == Some(lineage_id) && building.is_operational())
        .collect();
    owned_research_profile(tick, members, organisms, &owned, government)
}

use crate::sim::tribes::government::{GovernmentKind, Law};

#[test]
fn tribal_knowledge_spreads_to_members_who_lack_it() {
    let mut sim = Simulation::new(1);
    let lineage = sim.organisms[0].lineage_id;
    let members: Vec<usize> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.lineage_id == lineage)
        .map(|(i, _)| i)
        .collect();
    assert!(members.len() >= 2);
    for &m in &members {
        sim.organisms[m].age = 1000;
        sim.organisms[m].knowledge.discoveries_mut().remove("printing");
    }
    sim.organisms[members[0]]
        .knowledge
        .discoveries_mut()
        .insert("printing".to_string());
    let known = ["printing"];

    let mut rng = <ChaCha8Rng as rand::SeedableRng>::seed_from_u64(9);
    for _ in 0..200 {
        let with_ids = known
            .into_iter()
            .map(|name| (name, crate::organism::organism::discovery_id(name)));
        spread_tribal_knowledge(&mut rng, &mut sim.organisms, &members, with_ids, 1.0);
    }
    let knowers = members
        .iter()
        .filter(|&&m| sim.organisms[m].knowledge.discoveries().contains("printing"))
        .count();
    assert!(knowers >= 2, "the discovery reached another member");
}

#[test]
fn only_teaching_someone_keeps_a_discovery_fresh() {
    let mut sim = Simulation::new(1);
    sim.organisms.truncate(2);
    let id = crate::organism::organism::discovery_id("printing");
    for o in &mut sim.organisms {
        o.alive = true;
        o.age = 1000;
        o.knowledge.discoveries_mut().remove("printing");
    }
    sim.organisms[0]
        .knowledge
        .discoveries_mut()
        .insert("printing".to_string());
    sim.organisms[0].knowledge.discoveries_mut().pass_days(5);
    let mut rng = <ChaCha8Rng as rand::SeedableRng>::seed_from_u64(9);
    let mut spread = |sim: &mut Simulation, members: &[usize]| {
        for _ in 0..200 {
            let known = std::iter::once(("printing", id));
            spread_tribal_knowledge(&mut rng, &mut sim.organisms, members, known, 1.0);
        }
    };
    spread(&mut sim, &[0]);
    assert!(
        sim.organisms[0]
            .knowledge
            .discoveries()
            .unused_for(5)
            .contains(&id),
        "nobody to teach"
    );
    spread(&mut sim, &[0, 1]);
    assert!(sim.organisms[1].knowledge.discoveries().has_id(id));
    assert!(!sim.organisms[0]
        .knowledge
        .discoveries()
        .unused_for(5)
        .contains(&id));
}

#[test]
fn scholars_literacy_and_institutions_raise_research_capacity() {
    let mut sim = Simulation::new(91);
    let indices: Vec<usize> = sim
        .organisms
        .iter()
        .enumerate()
        .filter_map(|(index, org)| org.alive.then_some(index))
        .collect();
    let lineage = sim.organisms[indices[0]].lineage_id;
    let baseline = research_profile(10_000, &lineage, &indices, &sim.organisms, &[], None).capacity;

    for &index in &indices {
        sim.organisms[index].knowledge.set_literacy(0.85);
        sim.organisms[index].specialty = Some("scholar".into());
    }
    let mut library = Building::new(1, BuildingKind::Library, 5, 5, Some(lineage.to_string()), 1);
    library.condition = 1.0;
    let mut government = Government::new(lineage.to_string(), GovernmentKind::Republic, 1);
    government.treasury = 100;
    government.laws.push(Law {
        kind: LawKind::Education,
        enacted_tick: 2,
    });
    sim.organisms[indices[0]].knowledge.experimented(9_900);
    let developed = research_profile(
        10_000,
        &lineage,
        &indices,
        &sim.organisms,
        &[library],
        Some(&government),
    )
    .capacity;
    assert!(developed > baseline + 0.5);
}

#[test]
fn evidence_connects_specialists_to_their_fields() {
    let base = ResearchProfile {
        capacity: 1.0,
        literacy: 0.5,
        ..ResearchProfile::default()
    };
    let mut medical = base;
    medical.healers = 4;
    assert!(
        evidence_multiplier("vaccine_research", &medical) > evidence_multiplier("vaccine_research", &base)
    );

    let mut engineering = base;
    engineering.makers = 4;
    engineering.research_sites = 1.0;
    assert!(
        evidence_multiplier("orbital_engineering", &engineering)
            > evidence_multiplier("orbital_engineering", &base)
    );
}

#[test]
fn the_skilled_hand_is_credited_with_the_discovery() {
    let traits = crate::organism::traits::Traits::default();
    let mut novice = Organism::new("a", "A".into(), 0.0, 0.0, 0, "".into(), "l", 5000, traits.clone());
    let mut master = Organism::new("b", "B".into(), 0.0, 0.0, 0, "".into(), "l", 5000, traits);
    novice.knowledge.set_literacy(0.3);
    master.knowledge.set_literacy(0.3);
    master.skills.set(crate::organism::skills::Skill::Quarrying, 0.9);
    assert!(researcher_score(&master, "masonry") > researcher_score(&novice, "masonry") + 0.3);
    credit_know_how(&mut master, "masonry", 10);
    assert!(master
        .life_log
        .iter()
        .any(|e| e.text == "worked out masonry after years of quarrying"));
    credit_know_how(&mut novice, "masonry", 10);
    assert!(novice.life_log.is_empty());
}

#[test]
fn formal_and_modern_research_have_real_readiness_gates() {
    use crate::sim::knowledge::tech_tree::Era;

    let empty = ResearchProfile::default();
    assert!(research_requirements_met(Era::Stone, &empty));
    assert!(!research_requirements_met(Era::Iron, &empty));
    assert!(!research_requirements_met(Era::Modern, &empty));

    let formal = ResearchProfile {
        literacy: 0.45,
        scholars: 1,
        research_sites: 0.2,
        ..ResearchProfile::default()
    };
    assert!(research_requirements_met(Era::Renaissance, &formal));
    assert!(!research_requirements_met(Era::Modern, &formal));

    let with_lab = ResearchProfile {
        laboratory_capacity: 0.2,
        ..formal
    };
    assert!(research_requirements_met(Era::Modern, &with_lab));
    assert!(research_requirements_met(Era::Eldritch, &with_lab));
    let unlettered = ResearchProfile {
        literacy: 0.1,
        ..with_lab
    };
    assert!(!research_requirements_met(Era::Eldritch, &unlettered));
}

/// Builds a mature tribe (lettered, specialised, with a lab and fresh
/// experiments) and returns the tick each era's secrets were all known.
fn era_timeline(
    seed: u64,
    members: usize,
    horizon: u64,
    literacy: f32,
    scholar_every: usize,
    experiment_every: usize,
) -> Vec<(crate::sim::tribes::eras::Era, u64)> {
    use crate::sim::tribes::eras::{determine_era_for_lineage, Era, LADDER};
    let mut sim = Simulation::new(seed);
    sim.organisms.truncate(members);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.lineage_id = "L".into();
        o.alive = true;
        o.knowledge.set_literacy(literacy);
        o.specialty = (i % scholar_every == 0).then(|| "scholar".to_string());
    }
    for o in sim.organisms.iter_mut() {
        for d in ["foraging", "fire", "shelter", "stone_tools"] {
            o.knowledge.discoveries_mut().insert(d.to_string());
        }
    }
    let lineage_names: HashMap<String, String> = HashMap::default();
    let mut lab = Building::new(1, BuildingKind::ResearchLab, 5, 5, Some("L".into()), 1);
    lab.condition = 1.0;
    let mut library = Building::new(2, BuildingKind::Library, 6, 6, Some("L".into()), 1);
    library.condition = 1.0;
    let buildings = [lab, library];
    let governments: HashMap<String, Government> = HashMap::default();
    let mut events = VecDeque::new();
    let mut rng = <ChaCha8Rng as rand::SeedableRng>::seed_from_u64(seed);
    let mut reached: Vec<(Era, u64)> = Vec::new();
    let mut best = Era::PreStone;
    let mut tick = 0;
    while tick < horizon && best < *LADDER.last().unwrap() {
        tick += TICK_INTERVAL;
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            if i % experiment_every == 0 {
                o.knowledge.experimented(tick);
            }
            o.age = 2_000;
        }
        tick_tech_progress(
            tick,
            &mut rng,
            &mut sim.organisms,
            &mut events,
            &lineage_names,
            &buildings,
            &governments,
        );
        events.clear();
        let known: HashSet<String> = sim
            .organisms
            .iter()
            .flat_map(|o| o.knowledge.discoveries().iter().cloned())
            .collect();
        let era = determine_era_for_lineage(&known, 10_000, 10_000);
        if era > best {
            best = era;
            reached.push((era, tick));
        }
    }
    reached
}

#[test]
fn a_modest_tribe_with_a_lab_climbs_every_age_to_the_last() {
    use crate::sim::tribes::eras::{Era, LADDER};
    let last = *LADDER.last().unwrap();
    assert_eq!(last, Era::Starweave);
    // Fifteen people, a tenth of them readers, a few scholars and the odd
    // experiment: nothing like an ideal tribe, and still it must get there.
    for seed in [5, 6] {
        let reached = era_timeline(seed, 15, 400_000, 0.35, 8, 4);
        let (era, tick) = *reached.last().expect("it climbed at all");
        assert_eq!(
            era,
            last,
            "seed {seed} stalled at {} after {tick} ticks",
            era.name()
        );
        // The later ages are worth waiting for, not skipped in a blink.
        let space = reached.iter().find(|(e, _)| *e >= Era::Space).unwrap().1;
        assert!(tick > space + 5_000, "the far future arrived too cheaply");
    }
}

mod farming_neighbour_tests {
    use super::*;
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    fn hut(id: u32, x: i32, y: i32, owner: &str) -> Building {
        let mut b = Building::new(id, BuildingKind::Hut, x, y, Some(owner.to_string()), 0);
        b.condition = 1.0;
        b
    }

    fn tribe(lineage: &str, farms: bool) -> (&str, bool) {
        (lineage, farms)
    }

    #[test]
    fn a_tribe_within_reach_of_a_farming_tribe_is_near_farming_and_a_far_one_is_not() {
        let tribes = vec![tribe("a", true), tribe("b", false), tribe("c", false)];
        let buildings = vec![
            hut(1, 100, 100, "a"),
            hut(2, 110, 100, "b"),
            hut(3, 300, 300, "c"),
        ];
        let near = farming_neighbours(&tribes, &buildings);
        assert!(near.contains("b"), "ten tiles from a farming tribe");
        assert!(!near.contains("c"), "far beyond the reach");
        assert!(!near.contains("a"), "a farming tribe does not learn from itself");
    }

    fn brute_force(tribes: &[(&str, bool)], buildings: &[Building]) -> HashSet<String> {
        let dwellings = |lid: &str| -> Vec<(i32, i32)> {
            buildings
                .iter()
                .filter(|b| b.is_operational() && b.owner_lineage.is_some_and(|o| o == lid))
                .map(|b| (b.x, b.y))
                .collect()
        };
        let mut near = HashSet::default();
        for &(lid, farms) in tribes {
            if farms {
                continue;
            }
            let mine = dwellings(lid);
            let touches = tribes
                .iter()
                .filter(|&&(f, farms)| farms && f != lid)
                .any(|&(f, _)| {
                    dwellings(f).iter().any(|&(tx, ty)| {
                        mine.iter()
                            .any(|&(mx, my)| (tx - mx).abs().max((ty - my).abs()) <= FARMING_NEIGHBOUR_REACH)
                    })
                });
            if touches {
                near.insert(lid.to_string());
            }
        }
        near
    }

    #[test]
    fn the_cell_search_finds_the_same_neighbours_as_comparing_every_pair_of_dwellings() {
        let names = ["t0", "t1", "t2", "t3", "t4", "t5", "t6", "t7"];
        let mut state = 0x9E37_79B9_7F4A_7C15u64;
        let mut next = |n: u64| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state % n
        };
        for _ in 0..200 {
            let tribes: Vec<(&str, bool)> = names.iter().map(|&n| (n, next(3) == 0)).collect();
            let buildings: Vec<Building> = (0..40)
                .map(|id| {
                    let x = next(160) as i32 - 80;
                    let y = next(160) as i32 - 80;
                    hut(id, x, y, names[next(names.len() as u64) as usize])
                })
                .collect();
            let near = farming_neighbours(&tribes, &buildings);
            let expected = brute_force(&tribes, &buildings);
            let mut near: Vec<&String> = near.iter().collect();
            let mut expected: Vec<&String> = expected.iter().collect();
            near.sort();
            expected.sort();
            assert_eq!(near, expected);
        }
    }
}
