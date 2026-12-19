//! Read the same supported eras as the browser, without granting discoveries or buildings.
use sim_core::sim::{
    config::DAY_LENGTH,
    era::{history, Era, LADDER},
    simulation::Simulation,
};
use std::collections::BTreeSet;

const EXPECTED_ERAS: usize = 231;
const STAGES: u64 = 10;

fn required_eras() -> BTreeSet<&'static str> {
    let mut names = BTreeSet::new();
    for era in LADDER {
        assert!(names.insert(era.name()));
        let mut progress = history::Progress::default();
        while let Some(age) = progress.next(era) {
            assert!(names.insert(age.name), "duplicate era {}", age.name);
            progress.index += 1;
            assert_eq!(progress.current(era).map(|a| a.name), Some(age.name));
        }
    }
    assert_eq!(names.len(), EXPECTED_ERAS);
    names
}

#[test]
fn browser_history_includes_every_intermediate_stage() {
    assert_eq!(required_eras().len(), EXPECTED_ERAS);
}

#[test]
fn every_long_age_matches_the_catalog_and_has_its_own_residence() {
    let mut unique = BTreeSet::new();
    let mut days = 0;
    for row in include_str!("../../../scripts/long-ages.txt").lines() {
        let mut columns = row.split('|');
        let base = columns.next().unwrap();
        let era = LADDER.into_iter().find(|e| format!("{e:?}") == base).unwrap();
        let mut progress = history::Progress::default();
        for name in columns {
            assert!(unique.insert(name));
            assert_eq!(progress.next(era).unwrap().name, name);
            progress.index += 1;
            let duration = progress.remaining(era, 0, 0);
            assert!(duration >= 40 * DAY_LENGTH, "{name} ends too early");
            days += duration / DAY_LENGTH;
        }
        assert!(progress.next(era).is_none());
    }
    assert_eq!(unique.len(), 100);
    assert!(days >= 4000);
    println!("{} new stages spanning {days} simulation days", unique.len());
}

fn main() {
    let seed = std::env::args().nth(1).unwrap().parse().unwrap();
    if std::env::args().nth(2).as_deref() == Some("replay") {
        let owner = std::env::args().nth(3).unwrap();
        let mut sim = Simulation::load_strict(seed, "stall.save").unwrap();
        sim.use_adaptive_population();
        let mut previous = String::new();
        for day in 0..=120 {
            if day > 0 {
                sim.tick_n(DAY_LENGTH as u32);
            }
            let frame = sim.state_json();
            let row = frame["lineage_era_progress"]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["lineage_id"] == owner)
                .expect("lineage died out");
            let signature = format!(
                "{} {} {}",
                row["era_name"], row["supported_era"], row["infrastructure_missing"]
            );
            if previous != signature || day % 20 == 0 {
                println!("tick={} {row}", sim.tick_count);
                previous = signature;
            }
        }
        return;
    }
    let resume = std::env::args().nth(2).as_deref() == Some("resume");
    let stage: u64 = if resume {
        0
    } else {
        std::env::args()
            .nth(2)
            .unwrap_or_else(|| "1".into())
            .parse()
            .unwrap()
    };
    const DAYS: u64 = 1800;
    assert!(resume || (1..=STAGES).contains(&stage));
    let mut sim = if resume {
        Simulation::load_strict(seed, "stall.save").unwrap()
    } else if stage == 1 {
        Simulation::new(seed)
    } else {
        Simulation::load_strict(seed, "world.save").unwrap()
    };
    let start = if resume {
        sim.tick_count / DAY_LENGTH
    } else {
        (stage - 1) * DAYS
    };
    assert_eq!(sim.tick_count, start * DAY_LENGTH);
    sim.use_adaptive_population();
    let mut missing = required_eras();
    let mut last = 0;
    let mut observed = Vec::new();
    if resume || stage > 1 {
        let prior = std::fs::read_to_string("observations.txt").unwrap();
        for line in prior.lines() {
            let (when, name) = line.split_once(' ').unwrap();
            last = when.parse::<u64>().unwrap();
            assert!(last <= start && missing.remove(name));
            observed.push(line.to_string());
        }
    }
    let mut high = LADDER
        .into_iter()
        .rev()
        .find(|e| !missing.contains(e.name()))
        .unwrap_or(Era::PreStone);
    // A new diagnostic run has a fresh timeout but keeps every real observation.
    let mut recovered = if resume { start } else { last };
    let mut previous = sim.lineage_eras.clone();
    let mut prior_sites = std::collections::BTreeMap::new();
    let duration = if resume { 2400 } else { DAYS };
    for day in start..=start + duration {
        if day > start {
            sim.tick_n(DAY_LENGTH as u32);
        }
        let mut sites = std::collections::BTreeMap::new();
        for b in sim.buildings.iter().filter(|b| {
            b.owner_lineage.is_some_and(|owner| owner.as_str() == "34dbf135")
                && matches!(b.kind.name(), "factory" | "airport")
        }) {
            let state = (
                b.is_complete(),
                b.is_operational(),
                b.is_ruined(),
                (b.damage_fraction() * 10.) as u8,
            );
            if prior_sites.get(&b.id) != Some(&state) || day % 20 == 0 {
                println!(
                    "day={day} site={} id={} at={},{} state={state:?} damage={} repaired={:?} hit={:?}",
                    b.kind.name(),
                    b.id,
                    b.x,
                    b.y,
                    b.damage_fraction(),
                    b.last_repair_tick,
                    b.last_damage_tick
                );
            }
            sites.insert(b.id, state);
        }
        for id in prior_sites.keys().filter(|id| !sites.contains_key(*id)) {
            let owner = sim
                .buildings
                .iter()
                .find(|b| b.id == *id)
                .map(|b| b.owner_lineage);
            println!("day={day} lost_site={id} owner_after={owner:?}");
        }
        prior_sites = sites;
        for (&owner, &era) in &sim.lineage_eras {
            if let Some(&before) = previous.get(&owner) {
                if era < before {
                    println!(
                        "day={day} owner={owner} decline={before:?}->{era:?} gaps_at_sample={:?}",
                        sim.infrastructure_gaps(owner, before)
                    );
                }
            }
        }
        previous.clone_from(&sim.lineage_eras);
        let leader = sim.lineage_eras.values().copied().max().unwrap_or(Era::PreStone);
        if leader > high {
            high = leader;
            recovered = day;
        }
        // Report a reversal separately from a world making no forward progress.
        let stalled = day >= last + 500 && (day - last).is_multiple_of(100);
        // Sample daily even after the first lineage reaches Starweave.
        // Slower towns can still supply a missing observation.
        {
            let frame = sim.state_json();
            let rows = frame["lineage_era_progress"]
                .as_array()
                .expect("missing browser data");
            for row in rows {
                if row["era_name"] != row["supported_era"] {
                    continue;
                }
                for key in ["era_name", "historical_era"] {
                    if let Some(name) = row[key].as_str() {
                        if missing.remove(name) {
                            println!(
                                "seed={seed} day={day} era={name} owner={} population={} \
                                 stay_ticks_left={} next_discovery={} remaining={}",
                                row["lineage_id"],
                                row["lineage_population"],
                                row["stay_remaining"],
                                row["next_discovery"],
                                missing.len()
                            );
                            observed.push(format!("{day} {name}"));
                            last = day;
                        }
                    }
                }
            }
            if missing.is_empty() {
                std::fs::write("observations.txt", observed.join("\n")).unwrap();
                std::fs::write(
                    "complete.txt",
                    format!("seed={seed} day={day} eras={EXPECTED_ERAS}"),
                )
                .unwrap();
                return;
            }
            if day % 50 == 0 || stalled {
                let alive = sim.organisms.iter().filter(|o| o.alive).count();
                println!("day={day} alive={alive} leader={leader:?} last_new={last}");
                assert!(alive > 0, "extinction on day {day}");
                if stalled {
                    for row in rows.iter().filter(|r| r["era_name"] == leader.name()).take(3) {
                        println!("{row}");
                    }
                    if day - recovered.max(last) >= 1000 {
                        std::fs::write("observations.txt", observed.join("\n")).unwrap();
                        sim.save_result("stall.save").unwrap();
                        panic!("no forward progress for 1000 days: {missing:?}");
                    }
                }
            }
        }
    }
    std::fs::write("observations.txt", observed.join("\n")).unwrap();
    sim.save_result("world.save").unwrap();
    assert!(!resume && stage < STAGES, "unobserved eras: {missing:?}");
}
