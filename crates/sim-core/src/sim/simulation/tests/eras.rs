//! Era advancement and the technological era boundary.

use super::*;

// Isolate major-tier gate tests from the intermediate stays.
fn finish_history(sim: &mut Simulation, id: crate::intern::Sym, era: crate::sim::tribes::eras::Era) {
    let progress = sim.tribes.historical_eras.entry(id).or_default();
    for tick in [0, 1, 2].map(|i| (i + 1) * (era.minimum_stay().div_ceil(4) + 600)) {
        progress.advance(era, 0, tick, |_| true).unwrap();
    }
}

#[test]
fn lineage_era_does_not_regress_when_population_dips() {
    use crate::organism::organism::Organism;
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0xaea);
    sim.organisms.clear();
    let mut survivor = Organism::new(
        "survivor".to_string(),
        "Survivor".to_string(),
        50.0,
        50.0,
        0,
        String::new(),
        "lineage-a".to_string(),
        20_000,
        crate::organism::traits::Traits::default(),
    );
    survivor.alive = true;
    survivor.knowledge.discoveries_mut().insert("fire".to_string());
    survivor
        .knowledge
        .discoveries_mut()
        .insert("stone_tools".to_string());
    survivor.knowledge.discoveries_mut().insert("shelter".to_string());
    sim.organisms.push(survivor);
    sim.tribes
        .lineage_eras
        .insert("lineage-a".to_string().into(), Era::Classical);
    sim.current_era = "classical".to_string();

    sim.update_lineage_eras();

    assert_eq!(sim.tribes.lineage_eras.get("lineage-a"), Some(&Era::Classical));
    assert_eq!(sim.current_era, "classical");
}

fn prepare_atomic_population_gate_world(
    sim: &mut Simulation,
    desired_world_population: usize,
) -> (String, usize) {
    use crate::sim::tribes::eras::Era;

    let lineage_id = sim
        .organisms
        .iter()
        .find(|org| org.alive)
        .expect("founder exists")
        .lineage_id;
    let lineage_population = sim
        .organisms
        .iter()
        .filter(|org| org.alive && org.lineage_id == lineage_id)
        .count();
    assert!(lineage_population < Era::Atomic.pop_threshold());
    assert!(lineage_population <= desired_world_population);

    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage_id)
    {
        for discovery in Era::Atomic.required_discoveries() {
            org.knowledge.discoveries_mut().insert((*discovery).to_string());
        }
    }

    let mut living = lineage_population;
    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id != lineage_id)
    {
        if living < desired_world_population {
            living += 1;
        } else {
            org.alive = false;
        }
    }
    assert_eq!(living, desired_world_population);

    sim.tribes.lineage_eras.clear();
    sim.tribes
        .lineage_eras
        .insert(lineage_id.to_string().into(), Era::Information);
    sim.tribes.lineage_era_since.clear();
    sim.tribes.lineage_era_since.insert(lineage_id, 0);
    finish_history(sim, lineage_id, Era::Information);
    sim.tick_count = Era::Information.minimum_stay() + 3000;
    sim.current_era = Era::Information.name().to_string();
    (lineage_id.to_string(), lineage_population)
}

#[test]
fn world_population_alone_cannot_replace_local_infrastructure() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0xa70a);
    let atomic_gate = Era::Atomic.pop_threshold();
    let (lineage_id, lineage_population) = prepare_atomic_population_gate_world(&mut sim, atomic_gate);

    sim.update_lineage_eras();

    assert!(lineage_population < atomic_gate);
    assert_eq!(
        sim.tribes.lineage_eras.get(lineage_id.as_str()),
        Some(&Era::Information)
    );
    equip_town(&mut sim, lineage_id.as_str().into(), Era::Atomic);
    sim.update_lineage_eras();
    let progress = sim.tribes.historical_eras[lineage_id.as_str()];
    assert_eq!(
        progress.current(Era::Information).unwrap().name,
        "Earth Observation"
    );
    sim.tick_count += progress.remaining(Era::Information, 0, sim.tick_count);
    sim.update_lineage_eras();
    assert_eq!(
        sim.tribes.lineage_eras.get(lineage_id.as_str()),
        Some(&Era::Atomic)
    );
    assert_eq!(sim.current_era, Era::Atomic.name());
    assert!(sim
        .tribes
        .lineage_eras
        .iter()
        .filter(|(other_id, _)| *other_id != &lineage_id)
        .all(|(_, era)| *era < Era::Atomic));
}

#[test]
fn small_lineage_cannot_advance_before_living_world_meets_population_gate() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0xa709);
    let below_atomic_gate = Era::Atomic.pop_threshold() - 1;
    let (lineage_id, _) = prepare_atomic_population_gate_world(&mut sim, below_atomic_gate);

    sim.update_lineage_eras();

    assert_eq!(
        sim.organisms.iter().filter(|org| org.alive).count(),
        below_atomic_gate
    );
    assert_eq!(
        sim.tribes.lineage_eras.get(lineage_id.as_str()),
        Some(&Era::Information)
    );
    assert_eq!(sim.current_era, Era::Information.name());
}

fn prepare_technological_era_boundary(sim: &mut Simulation, era: crate::sim::tribes::eras::Era) {
    let alive_lineages: crate::hashing::FxHashSet<String> = sim
        .organisms
        .iter()
        .filter(|org| org.alive)
        .map(|org| org.lineage_id.to_string())
        .collect();

    // The tick before an era pass (see `ERAS_PHASE`).
    sim.tick_count = 4800 + crate::sim::simulation::ERAS_PHASE - 1;
    sim.current_era = era.name().to_string();
    sim.tribes.lineage_eras.clear();
    sim.tribes.lineage_era_since.clear();
    for lineage_id in alive_lineages {
        sim.tribes.lineage_eras.insert(lineage_id.as_str().into(), era);
        sim.tribes.lineage_era_since.insert(lineage_id.into(), 0);
    }
    sim.events.clear();
    sim.headlines.clear();
    sim.history.era_history.clear();
}

const ECOLOGICAL_CONDITION_LABELS: [&str; 10] = [
    "extinction",
    "collapse",
    "drought",
    "abundance",
    "growth",
    "expansion",
    "decline",
    "equilibrium",
    "scarcity",
    "recovery",
];

fn is_ecological_condition(label: &str) -> bool {
    ECOLOGICAL_CONDITION_LABELS.contains(&label)
}

fn announces_ecological_era(text: &str) -> bool {
    let text = text.to_ascii_lowercase();
    ECOLOGICAL_CONDITION_LABELS
        .iter()
        .any(|label| text.contains(&format!("the {label} era begins")))
}

#[test]
fn twelve_hundred_tick_boundary_keeps_current_era_technological() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0xe12a);
    prepare_technological_era_boundary(&mut sim, Era::Classical);

    sim.tick();

    assert_eq!(sim.tick_count, 4800 + crate::sim::simulation::ERAS_PHASE);
    assert_eq!(sim.current_era, "classical");
    assert!(sim.history.era_history.is_empty());
    assert!(!sim.events.iter().any(|event| event.etype == "era"));
    assert!(!sim
        .headlines
        .iter()
        .any(|(_, headline)| announces_ecological_era(headline)));
}

#[test]
fn twelve_hundred_tick_boundary_emits_only_real_technological_era_advances() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x7ec4);
    for org in sim.organisms.iter_mut().filter(|org| org.alive) {
        org.knowledge.discoveries_mut().insert("fire".to_string());
        org.knowledge.discoveries_mut().insert("stone_tools".to_string());
        org.knowledge.discoveries_mut().insert("shelter".to_string());
    }
    prepare_technological_era_boundary(&mut sim, Era::PreStone);

    sim.tick();

    assert_eq!(sim.current_era, "stone");
    assert_eq!(
        sim.history
            .era_history
            .iter()
            .map(|entry| entry.era.as_str())
            .collect::<Vec<_>>(),
        vec!["stone"]
    );
    assert!(!sim
        .history
        .era_history
        .iter()
        .any(|entry| is_ecological_condition(&entry.era)));
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| event.etype == "era")
            .map(|event| event.detail.as_str())
            .collect::<Vec<_>>(),
        vec![format!("the stone era begins: {}", Era::Stone.flavour())]
    );
    assert!(!sim
        .headlines
        .iter()
        .any(|(_, headline)| announces_ecological_era(headline)));
}

fn one_tribe_knowing_everything_up_to(
    sim: &mut Simulation,
    top: crate::sim::tribes::eras::Era,
) -> crate::intern::Sym {
    use crate::sim::tribes::eras::LADDER;

    let lineage_id = sim
        .organisms
        .iter()
        .find(|org| org.alive)
        .expect("founder exists")
        .lineage_id;
    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage_id)
    {
        for era in LADDER.iter().copied().filter(|era| *era <= top) {
            for discovery in era.required_discoveries() {
                org.knowledge.discoveries_mut().insert((*discovery).to_string());
            }
        }
    }
    let living = sim.organisms.iter().filter(|org| org.alive).count();
    assert!(living >= top.population_gate(sim.population_limit()));
    sim.tribes.lineage_eras.clear();
    sim.tribes.lineage_era_since.clear();
    lineage_id
}

#[test]
fn a_tribe_that_knows_far_ahead_still_enters_one_era_at_a_time() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x1305);
    let lineage_id = one_tribe_knowing_everything_up_to(&mut sim, Era::Classical);
    equip_town(&mut sim, lineage_id, Era::Classical);
    sim.tribes.lineage_eras.insert(lineage_id, Era::PreStone);
    sim.tribes.lineage_era_since.insert(lineage_id, 0);

    let mut entered = Vec::new();
    for _ in 0..90 {
        sim.tick_count += 600;
        let before = sim.tribes.lineage_eras[&lineage_id];
        sim.update_lineage_eras();
        let after = sim.tribes.lineage_eras[&lineage_id];
        if after != before {
            assert_eq!(Some(after), before.advance());
            entered.push((after, sim.tick_count));
        }
    }

    assert_eq!(
        entered.iter().map(|(era, _)| *era).collect::<Vec<_>>(),
        vec![Era::Stone, Era::Bronze, Era::Iron, Era::Classical]
    );
    assert_eq!(
        entered.iter().map(|(_, tick)| *tick).collect::<Vec<_>>(),
        vec![3_000, 9_600, 16_200, 25_200]
    );
    let lineage_name = sim.tribes.lineage_names[lineage_id.as_str()].clone();
    assert_eq!(
        sim.events
            .iter()
            .filter(|event| event.etype == "era_advance" && event.actor == lineage_name)
            .count(),
        16
    );
}

#[test]
fn a_ready_tribe_waits_out_the_minimum_stay_and_advances_the_moment_it_ends() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x1306);
    let lineage_id = one_tribe_knowing_everything_up_to(&mut sim, Era::Iron);
    sim.tribes.lineage_eras.insert(lineage_id, Era::Bronze);
    sim.tribes.lineage_era_since.insert(lineage_id, 1_000);
    assert_eq!(Era::Bronze.minimum_stay(), 4_500);

    for tick in [2125, 3850, 5575] {
        sim.tick_count = tick;
        sim.update_lineage_eras();
    }
    sim.tick_count = 6699;
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Bronze);
    assert_eq!(sim.tribes.lineage_era_since[&lineage_id], 1_000);

    sim.tick_count = 6700;
    sim.update_lineage_eras();
    assert_eq!(
        sim.tribes.historical_eras[&lineage_id]
            .current(Era::Bronze)
            .unwrap()
            .name,
        "Caravans"
    );
    sim.tick_count = 7299;
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Bronze);
    sim.tick_count += 1;
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Iron);
    assert_eq!(sim.tribes.lineage_era_since[&lineage_id], 7300);
}

#[test]
fn a_tribe_past_its_stay_waits_for_the_next_eras_discoveries() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x1307);
    let lineage_id = one_tribe_knowing_everything_up_to(&mut sim, Era::Bronze);
    for org in sim
        .organisms
        .iter_mut()
        .filter(|org| org.alive && org.lineage_id == lineage_id)
    {
        for discovery in Era::Classical.required_discoveries() {
            org.knowledge.discoveries_mut().insert((*discovery).to_string());
        }
    }
    sim.tribes.lineage_eras.insert(lineage_id, Era::Bronze);
    sim.tribes.lineage_era_since.insert(lineage_id, 0);
    sim.tick_count = 100_000;

    sim.update_lineage_eras();

    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Bronze);
    assert_eq!(sim.tribes.lineage_era_since[&lineage_id], 0);
}

#[test]
fn a_tribe_with_no_recorded_entry_starts_its_stay_when_first_seen() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x1308);
    let lineage_id = one_tribe_knowing_everything_up_to(&mut sim, Era::Medieval);
    sim.tribes.lineage_eras.insert(lineage_id, Era::Bronze);
    sim.tick_count = 90_000;

    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Bronze);
    assert_eq!(sim.tribes.lineage_era_since[&lineage_id], 90_000);

    for tick in [91125, 92850, 94575] {
        sim.tick_count = tick;
        sim.update_lineage_eras();
    }
    sim.tick_count = 95700;
    sim.update_lineage_eras();
    sim.tick_count += 600;
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&lineage_id], Era::Iron);
}

#[test]
fn a_tribe_that_dies_out_leaves_no_entry_tick_behind() {
    use crate::sim::tribes::eras::Era;

    let mut sim = Simulation::new(0x1309);
    sim.tribes.lineage_eras.insert("gone".into(), Era::Iron);
    sim.tribes.lineage_era_since.insert("gone".into(), 5);

    sim.update_lineage_eras();

    assert!(!sim.tribes.lineage_eras.contains_key("gone"));
    assert!(!sim.tribes.lineage_era_since.contains_key("gone"));
}

fn equip_town(sim: &mut Simulation, owner: crate::intern::Sym, target: crate::sim::tribes::eras::Era) {
    use crate::sim::settlements::buildings::Building;
    use crate::sim::settlements::infrastructure::MILESTONES;
    use crate::sim::transport::road_net::NetEdge;
    for (i, &(era, kind)) in MILESTONES.iter().enumerate() {
        if era > target {
            break;
        }
        let mut b = Building::new(
            i as u32 + 1,
            kind,
            10 + i as i32 * 4,
            12,
            Some(owner.to_string()),
            0,
        );
        b.condition = 1.0;
        sim.settlements.buildings.push(b);
    }
    let path = vec![[10, 10], [11, 10], [12, 10], [13, 10], [14, 10]];
    for &[x, y] in &path {
        sim.grid.road[crate::world::grid::WorldGrid::idx(x, y)] = crate::world::grid::ROAD_TRACK;
    }
    sim.transport.road_net.edges.push(NetEdge {
        owner: owner.to_string(),
        path,
        built: 5,
        grade: 2,
        ..Default::default()
    });
}

#[test]
fn space_needs_a_full_flight_from_an_operational_local_pad_and_a_continuous_road() {
    use crate::sim::tribes::eras::Era;
    let mut sim = Simulation::new(706);
    sim.set_population_limit(120);
    let owner = one_tribe_knowing_everything_up_to(&mut sim, Era::Space);
    sim.tribes.lineage_eras.insert(owner, Era::Atomic);
    sim.tribes.lineage_era_since.insert(owner, 0);
    finish_history(&mut sim, owner, Era::Atomic);
    equip_town(&mut sim, owner, Era::Space);
    let pad = sim.settlements.buildings.len() - 1;
    let launch = 28800 - u64::from(sim.settlements.buildings[pad].id) * 7919 % 2400;
    sim.settlements.buildings[pad].last_work_tick = Some(launch - 1);
    sim.tick_count = launch + 259;
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&owner], Era::Atomic);
    sim.tick_count += 1;
    sim.settlements.buildings[pad].owner_lineage = Some("other".into());
    assert!(sim.infrastructure_gaps(owner, Era::Space).contains(&"spaceport"));
    sim.settlements.buildings[pad].owner_lineage = Some(owner);
    let mid = crate::world::grid::WorldGrid::idx(11, 10);
    sim.grid.road[mid] = 0;
    assert_eq!(sim.infrastructure_gaps(owner, Era::Space), ["paved_road"]);
    sim.grid.road[mid] = crate::world::grid::ROAD_TRACK;
    sim.update_lineage_eras();
    let progress = sim.tribes.historical_eras[&owner];
    assert_eq!(progress.current(Era::Atomic).unwrap().name, "Mission Control");
    sim.tick_count += progress.remaining(Era::Atomic, 0, sim.tick_count);
    sim.update_lineage_eras();
    assert_eq!(sim.tribes.lineage_eras[&owner], Era::Space);
}

#[test]
fn repairs_reset_the_year_before_decline() {
    use crate::sim::cosmos::YEAR_LENGTH_TICKS;
    use crate::sim::tribes::eras::Era;
    let mut s = Simulation::new(706);
    let owner = one_tribe_knowing_everything_up_to(&mut s, Era::Modern);
    equip_town(&mut s, owner, Era::Modern);
    s.tribes.lineage_eras.insert(owner, Era::Modern);
    let idx = s.settlements.buildings.len() - 1;
    s.settlements.buildings[idx].damage = 1.;
    s.update_lineage_eras();
    s.tick_count = YEAR_LENGTH_TICKS - 1;
    s.settlements.buildings[idx].damage = 0.;
    s.update_lineage_eras();
    assert_eq!(s.tribes.lineage_eras[&owner], Era::Modern);
    s.settlements.buildings[idx].damage = 1.;
    s.tick_count += 1;
    s.update_lineage_eras();
    assert_eq!(s.tribes.lineage_eras[&owner], Era::Modern);
    s.tick_count += YEAR_LENGTH_TICKS;
    s.update_lineage_eras();
    assert_eq!(s.tribes.lineage_eras[&owner], Era::Industrial);
}

#[test]
fn historical_world_reaches_space_in_order_with_all_evidence() {
    use crate::sim::tribes::eras::Era;
    let mut sim = Simulation::new(706);
    sim.set_population_limit(120);
    let owner = one_tribe_knowing_everything_up_to(&mut sim, Era::Space);
    equip_town(&mut sim, owner, Era::Space);
    sim.tribes.lineage_eras.insert(owner, Era::PreStone);
    sim.tribes.lineage_era_since.insert(owner, 0);
    let mut seen = Vec::new();
    for day in 1..=600 {
        sim.tick_count = day * 600;
        sim.update_lineage_eras();
        let base = sim.tribes.lineage_eras[&owner];
        let age = sim
            .tribes
            .historical_eras
            .get(&owner)
            .and_then(|p| p.current(base))
            .map(|a| a.name)
            .unwrap_or(base.name());
        if seen.last() != Some(&age) {
            seen.push(age);
            eprintln!("day {day} {age}");
        }
        if base == Era::Space {
            break;
        }
    }
    assert_eq!(seen.len(), 55);
    for city in ["Commerce", "Public Works", "Power Grid"] {
        assert!(seen.contains(&city));
    }
    assert_eq!(seen.last(), Some(&"space"));
    let frame = sim.state_json();
    let row = frame["lineage_era_progress"]
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["lineage_id"] == owner.as_str())
        .unwrap();
    assert_eq!(row["supported_era"], "space");
}

#[test]
fn breakaway_town_cannot_inherit_a_spaceport_or_roads() {
    use crate::sim::tribes::eras::Era;
    let mut sim = Simulation::new(42);
    sim.tick_count = 183_000;
    sim.tribes.lineage_eras.insert("parent".into(), Era::Space);
    sim.tribes.lineage_era_since.insert("parent".into(), 1);
    sim.inherit_era("parent", "colony");
    let colony = crate::intern::Sym::from("colony");
    assert_eq!(sim.tribes.lineage_eras[&colony], Era::Iron);
    assert_eq!(sim.tribes.lineage_era_since[&colony], sim.tick_count);
    assert_eq!(sim.era("parent"), Era::Space);
}

#[test]
fn every_post_space_era_requires_two_live_towns_and_reaches_the_frame() {
    use crate::sim::settlements::town::Town;
    use crate::sim::tribes::eras::{Era, LADDER};
    let mut sim = Simulation::new(706);
    sim.set_population_limit(120);
    let owner = one_tribe_knowing_everything_up_to(&mut sim, Era::Universal);
    sim.settlements.buildings.clear();
    sim.settlements.towns.clear();
    equip_town(&mut sim, owner, Era::Space);
    for (i, x) in [10, 42].into_iter().enumerate() {
        let id = i as u32 + 1;
        sim.settlements.towns.push(Town {
            id,
            lineage: owner,
            center: [x, 12],
            planned: true,
            ..Default::default()
        });
        sim.settlements
            .buildings
            .iter_mut()
            .find(|b| b.x == x)
            .unwrap()
            .town = Some(id);
        for o in sim.organisms.iter_mut().skip(i * 3).take(3) {
            o.lineage_id = owner;
            o.home_x = x as f32;
            o.home_y = 12.;
        }
    }
    sim.tribes.lineage_eras.insert(owner, Era::Space);
    sim.tribes.lineage_era_since.insert(owner, 0);
    let mut prev = Era::Space;
    let mut count = 0;
    for target in LADDER.into_iter().filter(|e| *e > Era::Space) {
        let entered = sim.tick_count;
        if let Some(ages) = crate::sim::tribes::eras::history::ages(prev) {
            for (i, age) in ages.enumerate() {
                let progress = sim
                    .tribes
                    .historical_eras
                    .get(&owner)
                    .copied()
                    .unwrap_or_default();
                sim.tick_count += progress.remaining(prev, entered, sim.tick_count);
                if prev >= Era::Universal {
                    // Introduce discoveries only as needed. In particular, index
                    // three doesn't require the entire next tier here.
                    for org in sim.organisms.iter_mut().filter(|o| o.lineage_id == owner) {
                        org.knowledge.discoveries_mut().insert(age.discovery.to_string());
                    }
                    if i == 4 {
                        sim.settlements.towns[1].planned = false;
                        sim.update_lineage_eras();
                        assert_eq!(sim.tribes.historical_eras[&owner].index, 4);
                        sim.settlements.towns[1].planned = true;
                    }
                }
                if prev == Era::Space && i == 1 {
                    sim.settlements.towns[1].planned = false;
                    sim.update_lineage_eras();
                    assert_eq!(sim.tribes.historical_eras[&owner].index, 1);
                    sim.settlements.towns[1].planned = true;
                }
                sim.update_lineage_eras();
                assert_eq!(sim.tribes.lineage_eras[&owner], prev);
                let frame = sim.state_json();
                let row = frame["lineage_era_progress"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|r| r["lineage_id"] == owner.as_str())
                    .unwrap();
                assert_eq!(row["historical_era"], age.name);
                assert_eq!(row["era_rank"], prev as u16 * 8 + i as u16 + 1);
                assert_eq!(row["next_era"], target.name());
                assert_eq!(row["ready"], false);
            }
        }
        let progress = sim
            .tribes
            .historical_eras
            .get(&owner)
            .copied()
            .unwrap_or_default();
        sim.tick_count += progress.remaining(prev, entered, sim.tick_count) - 1;
        sim.update_lineage_eras();
        assert_eq!(sim.tribes.lineage_eras[&owner], prev);
        sim.tick_count += 1;
        sim.settlements.towns[1].planned = false;
        sim.update_lineage_eras();
        assert_eq!(sim.tribes.lineage_eras[&owner], prev);
        assert!(sim
            .infrastructure_gaps(owner, target)
            .contains(&"two_inhabited_towns"));
        sim.settlements.towns[1].planned = true;
        sim.update_lineage_eras();
        assert_eq!(sim.tribes.lineage_eras[&owner], target);
        let frame = sim.state_json();
        assert_eq!(frame["current_era"], target.name());
        let row = frame["lineage_era_progress"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["lineage_id"] == owner.as_str())
            .unwrap();
        assert_eq!(row["supported_era"], target.name());
        if target == Era::Akashic {
            // Seed 706 lost its lead despite retaining its discoveries.
            sim.settlements.towns[1].planned = false;
            sim.update_lineage_eras();
            sim.tick_count += crate::sim::cosmos::YEAR_LENGTH_TICKS;
            sim.update_lineage_eras();
            assert_eq!(sim.tribes.lineage_eras[&owner], Era::Space);
            assert_eq!(sim.tribes.recovery_ceiling[&owner], target);
            let season = crate::sim::config::SEASON_LENGTH;
            sim.tick_count += season;
            sim.update_lineage_eras();
            assert_eq!(sim.tribes.lineage_eras[&owner], Era::Space);
            sim.settlements.towns[1].planned = true;
            let mut restored = Era::Space;
            while restored < target {
                sim.update_lineage_eras();
                restored = restored.advance().unwrap();
                assert_eq!(sim.tribes.lineage_eras[&owner], restored);
                if restored < target {
                    sim.tick_count += season - 1;
                    sim.update_lineage_eras();
                    assert_eq!(sim.tribes.lineage_eras[&owner], restored);
                    sim.tick_count += 1;
                }
            }
            assert!(!sim.tribes.recovery_ceiling.contains_key(&owner));
        }
        eprintln!("{} tick={}", target.name(), sim.tick_count);
        count += 1;
        prev = target;
    }
    assert_eq!(count, 36);
    assert_eq!(prev, Era::Starweave);
}
