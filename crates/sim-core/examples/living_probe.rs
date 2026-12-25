//! Unassisted world census. One row per simulated day, including day zero.
use sim_core::sim::{config::DAY_LENGTH, simulation::Simulation, transport::road_net::NetKind};
use sim_core::{
    sim::{nature::smog::emission, people::age_stage::AgeStage, tribes::eras::Era},
    world::tiles::Biome,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    time::Instant,
};

/// Daily observations, never inferred causes of death. Distance measures
/// proximity only: a river or a queue can still separate a person from food.
fn food_access(sim: &Simulation) -> BTreeMap<String, [usize; 4]> {
    use sim_core::sim::settlements::buildings::BuildingKind;
    let mut stores = BTreeMap::<&str, Vec<(i32, i32)>>::new();
    for b in sim.settlements.buildings.iter().filter(|b| {
        b.stock > 0
            && b.is_operational()
            && matches!(
                b.kind,
                BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
            )
    }) {
        if let Some(owner) = b.owner_lineage.as_deref() {
            stores.entry(owner).or_default().push((b.x, b.y));
        }
    }
    let mut result = BTreeMap::<String, [usize; 4]>::new();
    for o in sim.organisms.iter().filter(|o| o.alive && o.energy < 0.25) {
        let category = if o.inv_food > 0 || o.tools.get("winter_provisions").copied().unwrap_or_default() > 0
        {
            0
        } else if let Some(sites) = stores.get(o.lineage_id.as_str()) {
            if sites
                .iter()
                .any(|&(x, y)| (x - o.x as i32).abs().max((y - o.y as i32).abs()) <= 12)
            {
                1
            } else {
                2
            }
        } else {
            3
        };
        result.entry(o.lineage_id.to_string()).or_default()[category] += 1;
    }
    result
}

#[test]
fn food_access_distinguishes_personal_near_distant_and_empty_stores() {
    use sim_core::sim::settlements::buildings::{Building, BuildingKind};
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(5);
    sim.buildings.clear();
    for o in &mut sim.organisms {
        o.alive = true;
        o.energy = 0.2;
        o.inv_food = 0;
        o.tools.remove("winter_provisions");
        o.lineage_id = "oak".into();
        o.x = 112.;
        o.y = 100.;
    }
    sim.organisms[0].inv_food = 1;
    sim.organisms[1].tools.insert("winter_provisions".into(), 1);
    sim.organisms[2].x = 113.;
    sim.organisms[3].lineage_id = "pine".into();
    let mut b = Building::new(1, BuildingKind::Bakery, 100, 100, Some("oak".into()), 0);
    b.stock = 1;
    b.condition = 1.;
    sim.buildings.push(b);
    let counts = food_access(&sim);
    assert_eq!(counts["oak"], [2, 1, 1, 0]);
    assert_eq!(counts["pine"], [0, 0, 0, 1]);
    sim.buildings[0].stock = 0;
    assert_eq!(food_access(&sim)["oak"], [2, 0, 0, 2]);
}

// CI copies this probe into older baselines without the recipient clock.
// The inherent method takes precedence on versions that record deliveries.
#[allow(dead_code)]
trait LegacyCare {
    fn received_care_since(&self, tick: u64) -> bool;
}
impl LegacyCare for sim_core::organism::organism::Organism {
    fn received_care_since(&self, tick: u64) -> bool {
        self.life_log
            .iter()
            .any(|e| e.category == "care" && e.tick > tick)
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    let seed = args.next().unwrap().parse().unwrap();
    let days: u64 = args.next().unwrap().parse().unwrap();
    let mut trace = args
        .next()
        .map(|path| std::fs::File::create(path).expect("create labor trace"));
    let mut sim = Simulation::new(seed);
    sim.use_adaptive_population();
    let mut remembered = BTreeSet::new();
    let mut jobs = BTreeMap::<String, String>::new();
    let mut switches = 0;
    let mut downturns = BTreeSet::<String>::new();
    println!("day,alive,births,age_deaths,hunger_deaths,combat_deaths,generation,knowledge,lost,lessons,skilled,towns,connected_towns,plots,deliveries,wealth,treasury,governments,religions,prayers,festivals,era,ms_per_tick,adults,unassigned,career_changes,care_gaps,build_gaps,empty_purses,food_units,woodland,wildlife,emissions,unrest,piety,workers,seeking,sales,active_markets,recessions,recoveries,dependents,hungry_dependents,thirsty_dependents,care_recipients");
    for day in 0..=days {
        let start = Instant::now();
        if day != 0 {
            sim.tick_n(DAY_LENGTH as u32);
        }
        let elapsed = start.elapsed().as_secs_f64() * 1000.0 / DAY_LENGTH as f64;
        // Exercise the same snapshot a player receives, outside the tick timer.
        let frame = sim.state_json();
        let markets = frame["labor"].as_object().expect("missing market snapshot");
        if let Some(file) = &mut trace {
            let row = serde_json::json!({"day": day, "markets": markets, "food_access": food_access(&sim)});
            writeln!(file, "{row}").expect("write labor trace");
        }
        let mut workers = 0u64;
        let mut seeking = 0u64;
        let mut sales = 0u64;
        let mut active = 0;
        let mut recoveries = 0;
        let mut current_downturns = BTreeSet::new();
        for (name, market) in markets {
            let workforce = market["workers"].as_u64().unwrap();
            let searching = market["seeking"].as_u64().unwrap();
            assert!(searching <= workforce);
            workers += workforce;
            seeking += searching;
            let revenue = market["sales"][6].as_u64().unwrap();
            sales += revenue;
            active += usize::from(revenue > 0);
            if market["recession"].as_bool().unwrap() {
                current_downturns.insert(name.clone());
            } else if downturns.contains(name) {
                recoveries += 1;
            }
        }
        downturns = current_downturns;
        let recessions = downturns.len();
        let people = sim.organisms.iter().filter(|o| o.alive);
        let alive = people.clone().count();
        let generation = people.clone().map(|o| o.generation + 1).max().unwrap_or_default();
        let knowledge: BTreeSet<String> = people
            .clone()
            .flat_map(|o| o.knowledge.discoveries().iter().cloned())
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
        let mut adults = 0;
        let mut unassigned = 0;
        let mut builders = BTreeSet::new();
        let mut care = BTreeSet::new();
        let mut sick = BTreeSet::new();
        let mut current = BTreeMap::new();
        let mut dependents = 0;
        let mut hungry = 0;
        let mut thirsty = 0;
        let mut recipients = 0;
        for o in people.clone() {
            if o.age_stage() != AgeStage::Adult {
                dependents += 1;
                hungry += usize::from(o.energy < 0.45);
                thirsty += usize::from(o.hydration < 0.35);
            }
            // Count surviving recipients once per day, even after multiple visits.
            if o.received_care_since(sim.tick_count.saturating_sub(DAY_LENGTH)) {
                recipients += 1;
            }
            if o.sickness.infection() > 0.2 {
                sick.insert(o.lineage_id.as_str());
            }
            if o.age_stage() != AgeStage::Adult {
                continue;
            }
            adults += 1;
            let Some(job) = &o.specialty else {
                if o.aspiration != "wanderer" {
                    unassigned += 1;
                }
                continue;
            };
            if jobs.get(o.id.as_str()).is_some_and(|old| old != job) {
                switches += 1;
            }
            current.insert(o.id.to_string(), job.clone());
            match job.as_str() {
                "builder" | "carpenter" | "mason" | "engineer" => {
                    builders.insert(o.lineage_id.as_str());
                }
                "healer" | "doctor" => {
                    care.insert(o.lineage_id.as_str());
                }
                _ => {}
            }
        }
        jobs = current;
        let care_gaps = sick.difference(&care).count();
        let mut projects = BTreeSet::new();
        let mut emissions = 0.;
        for b in &sim.settlements.buildings {
            if b.is_operational() {
                emissions += emission(
                    b.kind.into(),
                    b.owner_lineage
                        .as_deref()
                        .map_or(Era::Industrial, |l| sim.era(l))
                        .into(),
                );
            }
            if !b.decorative && !b.is_complete() && !b.is_ruined() {
                if let Some(l) = b.owner_lineage {
                    projects.insert(l.as_str());
                }
            }
        }
        let build_gaps = projects.difference(&builders).count();
        let empty = people.clone().filter(|o| o.wealth == 0).count();
        let food: u64 = people.clone().map(|o| u64::from(o.inv_food)).sum();
        let piety = people.clone().map(|o| o.heritage.piety()).sum::<f32>() / alive.max(1) as f32;
        let woodland = sim
            .grid
            .biome
            .iter()
            .filter(|&&v| Biome::from_u8(v).wooded())
            .count();
        let wildlife = sim
            .wildlife
            .animals()
            .iter()
            .filter(|a| a.alive && !a.is_tame() && !a.kind.monster())
            .count();
        let unrest = sim.tribes.lineage_unrest.len();
        let wealth: u64 = people.map(|o| u64::from(o.wealth)).sum();
        let mut connected = BTreeSet::new();
        for e in &sim.transport.road_net.edges {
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
        let towns = sim.settlements.towns.iter().filter(|t| t.planned);
        let plotted = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| b.is_operational())
            .count();
        let deliveries: u64 = sim
            .economy
            .trade_routes()
            .iter()
            .map(|r| u64::from(r.deliveries))
            .sum();
        let treasury: u64 = sim.tribes.governments.values().map(|g| g.treasury).sum();
        let h = &sim.history;
        println!("{day},{alive},{},{},{},{},{generation},{},{},{},{skilled},{},{},{plotted},{deliveries},{wealth},{treasury},{},{},{},{},{},{elapsed:.4},{adults},{unassigned},{switches},{care_gaps},{build_gaps},{empty},{food},{woodland},{wildlife},{emissions:.2},{unrest},{piety:.4},{workers},{seeking},{sales},{active},{recessions},{recoveries},{dependents},{hungry},{thirsty},{recipients}",
            h.births,h.deaths_old_age,h.deaths_starvation,h.deaths_combat,
            knowledge.len(), remembered.len()-knowledge.len(),sim.people.lessons_watched,
            towns.clone().count(),towns.filter(|t|connected.contains(&t.id)).count(),
            sim.tribes.governments.len(),sim.culture.religions().len(),sim.divine.prayers.active.len(),sim.culture.festivals().len(),sim.current_era);
        if alive == 0 {
            break;
        }
    }
}
