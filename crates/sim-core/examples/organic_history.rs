//! Read the same supported eras as the browser, without granting discoveries or buildings.
use sim_core::sim::{
    config::DAY_LENGTH,
    era::{history, Era, LADDER},
    simulation::Simulation,
};
use std::collections::BTreeSet;

fn main() {
    let seed = std::env::args().nth(1).unwrap().parse().unwrap();
    let mut sim = Simulation::new(seed);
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
    for day in 0..=10000 {
        if day > 0 {
            sim.tick_n(DAY_LENGTH as u32);
        }
        let leader = sim.lineage_eras.values().copied().max().unwrap_or(Era::PreStone);
        let stalled = day - last >= 500;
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
                            last = day;
                        }
                    }
                }
            }
            if missing.is_empty() {
                return;
            }
            if day % 50 == 0 || stalled {
                let alive = sim.organisms.iter().filter(|o| o.alive).count();
                println!("day={day} alive={alive} leader={leader:?} last_new={last}");
                assert!(alive > 0, "extinction on day {day}");
                if day - last >= 500 {
                    for row in rows.iter().filter(|r| r["era_name"] == leader.name()).take(3) {
                        println!("{row}");
                    }
                    sim.save_result("stall.save").unwrap();
                    break;
                }
            }
        }
    }
    panic!("unobserved eras: {missing:?}");
}
