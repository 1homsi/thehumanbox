//! cargo run --release -p sim-core --example era_probe -- 706 42 91
//! Set ERA_OUTPUT to an existing directory to capture the first full Space frame.
use sim_core::sim::{simulation::Simulation, tribes::eras::Era};
fn main() {
    for seed in std::env::args().skip(1) {
        let mut sim = Simulation::new_head_start(seed.parse().unwrap());
        sim.set_population_limit(sim_core::sim::config::BROWSER_POPULATION);
        let mut previous = Era::PreStone;
        let mut parties = std::collections::BTreeSet::new();
        for _ in 0..400 {
            sim.tick_n(600);
            for m in sim.settlements.migrations() {
                if m.cause.name() == "settlement" {
                    parties.insert(m.id);
                }
            }
            let Some((&owner, &era)) = sim.tribes.eras().iter().max_by_key(|(l, e)| (**e, l.as_str())) else {
                break;
            };
            if sim.tick_count.is_multiple_of(12_000) {
                if era >= Era::Modern {
                    let people = sim.organisms.iter().filter(|o| o.alive && o.lineage_id == owner);
                    let literacy = people.clone().map(|o| o.knowledge.literacy()).sum::<f32>()
                        / people.clone().count().max(1) as f32;
                    let specialists = people
                        .clone()
                        .filter(|o| {
                            matches!(
                                o.belongings.specialty(),
                                Some(
                                    "scholar"
                                        | "teacher"
                                        | "scribe"
                                        | "engineer"
                                        | "programmer"
                                        | "smith"
                                        | "builder"
                                        | "healer"
                                        | "doctor"
                                )
                            )
                        })
                        .count();
                    let sites = sim
                        .settlements
                        .buildings()
                        .iter()
                        .filter(|b| b.owner_lineage == Some(owner) && b.is_operational())
                        .map(|b| b.kind.name())
                        .filter(|k| {
                            matches!(
                                *k,
                                "school" | "university" | "observatory" | "research_lab" | "datacenter"
                            )
                        })
                        .collect::<Vec<_>>();
                    let missing = ["computer", "telephone", "rocketry", "satellite", "spaceflight"]
                        .into_iter()
                        .filter(|k| !people.clone().any(|o| o.knowledge.discoveries().contains(*k)))
                        .collect::<Vec<_>>();
                    println!("research day={} owner={owner} literacy={literacy:.4} specialists={specialists} sites={sites:?} missing={missing:?}", sim.tick_count / 600);
                    let frame = sim.state_json();
                    if let Some(rows) = frame["lineage_era_progress"].as_array() {
                        for row in rows.iter().filter(|r| r["lineage_id"] == owner.as_str()) {
                            println!("progress={row}");
                        }
                    }
                }
                let alive = sim.organisms.iter().filter(|o| o.alive).count();
                let plots = sim
                    .settlements
                    .buildings()
                    .iter()
                    .filter(|b| !b.decorative)
                    .count();
                let residents = sim
                    .organisms
                    .iter()
                    .filter(|o| o.alive && o.lineage_id == owner)
                    .count();
                let projects = sim
                    .settlements
                    .buildings()
                    .iter()
                    .filter(|b| !b.decorative && b.owner_lineage == Some(owner) && !b.is_complete())
                    .count();
                println!(
                    "day={} alive={alive} plots={plots} residents={residents} projects={projects} leader={owner} era={} gaps={:?}",
                    sim.tick_count / 600,
                    era.name(),
                    sim.infrastructure_gaps(owner, Era::Space)
                );
            }
            if era <= previous {
                continue;
            }
            previous = era;
            let roads = sim
                .transport
                .roads()
                .edges
                .iter()
                .filter(|r| {
                    r.owner == owner.as_str()
                        && r.grade == 2
                        && r.complete()
                        && r.path.len() >= 5
                        && r.path.iter().all(|&[x, y]| sim.grid.is_road(x, y))
                })
                .count();
            let tiles = sim.grid.road.iter().filter(|&&r| r == 1).count();
            println!("seed={seed} tick={} tribe={owner} era={} paved={roads} tracks={tiles} expeditions={} settlements={}",sim.tick_count,era.name(),parties.len(),sim.settlements.migration_stats().settled);
            if era == Era::Space {
                assert!(roads > 0);
                for k in [
                    "factory",
                    "power_plant",
                    "hospital",
                    "datacenter",
                    "airport",
                    "spaceport",
                ] {
                    assert!(
                        sim.settlements
                            .buildings()
                            .iter()
                            .any(|b| b.owner_lineage == Some(owner)
                                && b.is_operational()
                                && b.kind.name() == k),
                        "missing {k}"
                    );
                }
                let frame = sim.state_json();
                assert_eq!(frame["current_era"], "space");
                if let Ok(dir) = std::env::var("ERA_OUTPUT") {
                    std::fs::write(format!("{dir}/frame-{seed}.json"), frame.to_string()).unwrap();
                }
                break;
            }
        }
        assert!(previous >= Era::Space, "seed {seed} stalled at {previous:?}");
    }
}
