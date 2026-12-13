//! Reproduce a player adding 3,000 people to a new world, with optional
//! natural growth limit. Run with cargo run --release -p sim-core --example population_probe
use sim_core::sim::simulation::Simulation;

fn main() {
    let mut sim = Simulation::new(706);
    let arg = std::env::args().nth(1);
    let auto = arg.as_deref() == Some("auto");
    if auto {
        sim.use_adaptive_population();
    } else if let Some(cap) = arg {
        sim.set_population_limit(cap.parse().expect("provide an integer population limit"));
    }
    let sites: Vec<_> = sim
        .organisms
        .iter()
        .step_by(2)
        .take(60)
        .map(|o| (o.x, o.y))
        .collect();
    assert_eq!(sites.len(), 60);
    for (x, y) in sites {
        let command = format!(r#"{{"cmd":"spawn","x":{x},"y":{y},"count":50}}"#);
        assert!(sim.apply_command_json(&command));
    }
    println!("tick,alive,limit,births,hunger,thirst,age,disease,combat,beasts,drowning,fire,disaster");
    let mut lowest = usize::MAX;
    for day in 0..=60 {
        if day > 0 {
            sim.tick_n(600);
        }
        let h = &sim.history;
        let alive = sim.organisms.iter().filter(|o| o.alive).count();
        lowest = lowest.min(alive);
        println!(
            "{},{alive},{},{},{},{},{},{},{},{},{},{},{}",
            sim.tick_count,
            sim.population_limit(),
            h.births,
            h.deaths_starvation,
            h.deaths_dehydration,
            h.deaths_old_age,
            h.deaths_sickness,
            h.deaths_combat,
            h.deaths_beasts,
            h.deaths_drowning,
            h.deaths_fire,
            h.deaths_disaster
        );
    }
    if auto {
        assert_eq!(sim.population_limit(), 3500);
        assert!(lowest >= 2500, "population collapsed to {lowest}");
        assert!(sim.organisms.iter().filter(|o| o.alive).count() >= 3000);
    }
}
