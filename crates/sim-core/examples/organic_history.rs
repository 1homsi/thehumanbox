//! Read the same supported eras as the browser, without granting discoveries or buildings.
use sim_core::sim::{
    config::DAY_LENGTH,
    era::{history, Era, LADDER},
    simulation::Simulation,
};
use std::collections::BTreeSet;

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
    let stage: u64 = std::env::args()
        .nth(2)
        .unwrap_or_else(|| "1".into())
        .parse()
        .unwrap();
    const DAYS: u64 = 1800;
    assert!((1..=6).contains(&stage));
    let start = (stage - 1) * DAYS;
    let mut sim = if stage == 1 {
        Simulation::new(seed)
    } else {
        Simulation::load_strict(seed, "world.save").unwrap()
    };
    assert_eq!(sim.tick_count, start * DAY_LENGTH);
    sim.use_adaptive_population();
    let mut missing = BTreeSet::new();
    for era in LADDER {
        missing.insert(era.name());
        if let Some(ages) = history::ages(era) {
            missing.extend(ages.map(|age| age.name));
        }
        if let Some(age) = history::city_age(era) {
            missing.insert(age.name);
        }
    }
    assert_eq!(missing.len(), 81);
    let mut last = 0;
    let mut observed = Vec::new();
    if stage > 1 {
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
    let mut recovered = last;
    let mut previous = sim.lineage_eras.clone();
    for day in start..=start + DAYS {
        if day > start {
            sim.tick_n(DAY_LENGTH as u32);
        }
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
        if leader < Era::Space || missing.contains(leader.name()) || day % 50 == 0 || stalled {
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
                                "seed={seed} day={day} era={name} owner={} remaining={}",
                                row["lineage_id"],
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
                std::fs::write("complete.txt", format!("seed={seed} day={day} eras=81")).unwrap();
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
                        sim.save_result("stall.save").unwrap();
                        panic!("no forward progress for 1000 days: {missing:?}");
                    }
                }
            }
        }
    }
    std::fs::write("observations.txt", observed.join("\n")).unwrap();
    sim.save_result("world.save").unwrap();
    assert!(stage < 6, "unobserved eras: {missing:?}");
}
