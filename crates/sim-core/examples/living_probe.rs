//! Unassisted world census. One row per simulated day, including day zero.
use sim_core::sim::{civ::land::road_net::NetKind, config::DAY_LENGTH, simulation::Simulation};
use std::{collections::BTreeSet, time::Instant};

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args.next().unwrap().parse().unwrap();
    let days: u64 = args.next().unwrap().parse().unwrap();
    let mut sim = Simulation::new(seed);
    sim.use_adaptive_population();
    let mut remembered = BTreeSet::new();
    println!("day,alive,births,age_deaths,hunger_deaths,combat_deaths,generation,knowledge,lost,lessons,skilled,towns,connected_towns,plots,deliveries,wealth,treasury,governments,religions,prayers,festivals,era,ms_per_tick");
    for day in 0..=days {
        let start = Instant::now();
        if day != 0 {
            sim.tick_n(DAY_LENGTH as u32);
        }
        let elapsed = start.elapsed().as_secs_f64() * 1000.0 / DAY_LENGTH as f64;
        let people = sim.organisms.iter().filter(|o| o.alive);
        let alive = people.clone().count();
        let generation = people.clone().map(|o| o.generation + 1).max().unwrap_or_default();
        let knowledge: BTreeSet<String> = people
            .clone()
            .flat_map(|o| o.discoveries.iter().cloned())
            .collect();
        remembered.extend(knowledge.iter().cloned());
        let skilled = people
            .clone()
            .filter(|o| {
                o.skills
                    .best()
                    .is_some_and(|(_, v)| v >= sim_core::organism::skills::SKILLED)
            })
            .count();
        let wealth: u64 = people.map(|o| u64::from(o.wealth)).sum();
        let mut connected = BTreeSet::new();
        for e in &sim.road_net.edges {
            if let Some(to) = e.to_town {
                if e.kind == NetKind::Road
                    && e.complete()
                    && !e.path.is_empty()
                    && e.path.iter().all(|&[x, y]| sim.grid.is_road(x, y))
                {
                    connected.extend([e.from_town, to]);
                }
            }
        }
        let towns = sim.towns.iter().filter(|t| t.planned);
        let plotted = sim.buildings.iter().filter(|b| b.is_operational()).count();
        let deliveries: u64 = sim.trade_routes.iter().map(|r| u64::from(r.deliveries)).sum();
        let treasury: u64 = sim.governments.values().map(|g| g.treasury).sum();
        let h = &sim.history;
        println!("{day},{alive},{},{},{},{},{generation},{},{},{},{skilled},{},{},{plotted},{deliveries},{wealth},{treasury},{},{},{},{},{},{elapsed:.4}",
            h.births,h.deaths_old_age,h.deaths_starvation,h.deaths_combat,
            knowledge.len(), remembered.len()-knowledge.len(),sim.lessons_watched,
            towns.clone().count(),towns.filter(|t|connected.contains(&t.id)).count(),
            sim.governments.len(),sim.religions.len(),sim.prayers.active.len(),sim.festivals.len(),sim.current_era);
        if alive == 0 {
            break;
        }
    }
}
