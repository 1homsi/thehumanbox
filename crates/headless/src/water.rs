//! `--water`: land and water tiles over time, and what the water does to people, farms and buildings.

use super::*;
use sim_core::sim::civ::smog::emission;
use sim_core::sim::transportation::TransportKind;
use std::collections::HashMap as Lookup;

const SEASONS: [&str; 4] = ["summer", "autumn", "winter", "spring"];
const DOWNSTREAM: i32 = 14;

#[derive(Default)]
pub(super) struct WaterLog {
    farms_wet: HashSet<u32>,
    farms_flooded: HashSet<u32>,
    buildings_wet: Lookup<u32, usize>,
    buildings_hit: HashSet<u32>,
    roads_lost: u64,
    sailing: HashMap<u32, (i32, i32)>,
    thoughts: Lookup<String, &'static str>,
    crossings: HashMap<&'static str, u64>,
    flooded: [u64; 4],
    flooded_peak: usize,
    samples: [u64; 4],
    last_day: u64,
    fish_near: u64,
    fish_far: u64,
    sick_near: [u64; 2],
    sick_far: [u64; 2],
    drinkers_near: u64,
}

fn crossing(thought: &str) -> Option<&'static str> {
    match thought {
        "fording the river" => Some("ford"),
        "swimming across" => Some("swim"),
        "paddling across" => Some("own_boat"),
        "a passenger in the boat" => Some("passenger"),
        "helping someone out of the water" => Some("rescue"),
        _ => None,
    }
}

impl WaterLog {
    pub(super) fn observe(&mut self, sim: &Simulation) {
        for o in sim.organisms.iter().filter(|o| o.alive) {
            let now = crossing(&o.thought);
            match now {
                Some(kind) if self.thoughts.get(o.id.as_str()) != Some(&kind) => {
                    *self.crossings.entry(kind).or_default() += 1;
                    self.thoughts.insert(o.id.to_string(), kind);
                }
                Some(_) => {}
                None => {
                    self.thoughts.remove(o.id.as_str());
                }
            }
        }
        for v in sim.vehicles.iter() {
            if v.kind != TransportKind::Boat || v.harbour.is_some() || v.ferry.is_some() {
                continue;
            }
            if !v.occupants.is_empty() {
                self.sailing.entry(v.id).or_insert((v.x, v.y));
            } else if let Some(from) = self.sailing.remove(&v.id) {
                if from != (v.x, v.y) {
                    *self.crossings.entry("sailed").or_default() += 1;
                }
            }
        }
        let day = sim.tick_count / 600;
        if day != self.last_day {
            self.last_day = day;
            self.daily(sim);
        }
    }

    fn daily(&mut self, sim: &Simulation) {
        let season = (sim.tick_count / 3000) as usize % 4;
        let flooded = sim
            .grid
            .tiles
            .iter()
            .filter(|&&t| t == Tile::Flooded as i8)
            .count();
        self.samples[season] += 1;
        self.flooded[season] += flooded as u64;
        self.flooded_peak = self.flooded_peak.max(flooded);
        for f in &sim.farms {
            match sim.grid.get(f.x, f.y) {
                Tile::Water | Tile::Ice => {
                    self.farms_wet.insert(f.id);
                }
                Tile::Flooded => {
                    self.farms_flooded.insert(f.id);
                }
                _ => {}
            }
        }
        for b in sim.buildings.iter() {
            let (w, h) = b.footprint();
            let wet = (b.y..b.y + i32::from(h))
                .flat_map(|y| (b.x..b.x + i32::from(w)).map(move |x| (x, y)))
                .filter(|&(x, y)| matches!(sim.grid.get(x, y), Tile::Water | Tile::Ice))
                .count();
            let before = *self.buildings_wet.entry(b.id).or_insert(wet);
            if wet > before && b.kind.name() != "well" && b.kind.name() != "fountain" {
                self.buildings_hit.insert(b.id);
            }
        }
        self.roads_lost = sim
            .grid
            .road
            .iter()
            .zip(&sim.grid.tiles)
            .filter(|&(&r, &t)| matches!(r, 1 | 3) && (t == Tile::Water as i8 || t == Tile::Ice as i8))
            .count() as u64;
        let works: Vec<(i32, i32)> = sim
            .buildings
            .iter()
            .filter(|b| b.is_operational())
            .filter(|b| {
                let era = b
                    .owner_lineage
                    .as_deref()
                    .map_or(sim::era::Era::Industrial, |l| sim.era(l));
                emission(b.kind, era) > 0.0
            })
            .map(|b| (b.x, b.y))
            .collect();
        if works.is_empty() {
            return;
        }
        let near = |x: f32, y: f32| {
            works
                .iter()
                .any(|&(wx, wy)| (wx - x as i32).abs().max((wy - y as i32).abs()) <= DOWNSTREAM)
        };
        for a in sim.animals.iter().filter(|a| a.alive && a.kind.name() == "fish") {
            if near(a.x, a.y) {
                self.fish_near += 1;
            } else {
                self.fish_far += 1;
            }
        }
        for o in sim.organisms.iter().filter(|o| o.alive) {
            let slot = if near(o.x, o.y) {
                &mut self.sick_near
            } else {
                &mut self.sick_far
            };
            slot[0] += 1;
            slot[1] += u64::from(o.infection >= 0.15);
            self.drinkers_near += u64::from(o.thought == "the water tastes foul");
        }
    }

    pub(super) fn row(&self, sim: &Simulation) {
        let mut n = [0usize; 16];
        for &t in &sim.grid.tiles {
            n[t.clamp(0, 15) as usize] += 1;
        }
        let (water, ice, flooded) = (n[2], n[15], n[9]);
        println!(
            "water t={} land={} water={} ice={} flooded={} sand={} farms={} farms_wet={} farms_flooded={} buildings_hit={} roads_under={} drowned={}",
            sim.tick_count,
            sim.grid.tiles.len() - water - ice - flooded - n[0],
            water,
            ice,
            flooded,
            n[13],
            sim.farms.len(),
            self.farms_wet.len(),
            self.farms_flooded.len(),
            self.buildings_hit.len(),
            self.roads_lost,
            sim.history.deaths_drowning,
        );
    }

    pub(super) fn print(&self, sim: &Simulation) {
        self.row(sim);
        let mean = |i: usize| self.flooded[i] as f64 / self.samples[i].max(1) as f64;
        println!(
            "floods       peak={} {}",
            self.flooded_peak,
            (0..4)
                .map(|i| format!("{}={:.1}", SEASONS[i], mean(i)))
                .collect::<Vec<_>>()
                .join(" ")
        );
        let count = |k: &str| self.crossings.get(k).copied().unwrap_or(0);
        println!(
            "crossings    ford={} swim={} sailed={} own_boat={} passenger={} rescue={}",
            count("ford"),
            count("swim"),
            count("sailed"),
            count("own_boat"),
            count("passenger"),
            count("rescue")
        );
        let w = &sim.waters;
        println!("water did    {:?}", w.stats);
        println!(
            "water holds  dry_beds={} high_water={} dykes={} fouled={} rivers_over={}",
            w.dry_beds.len(),
            w.high_water.len(),
            w.dykes.len(),
            w.fouled.len(),
            w.rivers.iter().filter(|&&level| level > 1.0).count()
        );
        let mut swim: Vec<f32> = sim.organisms.iter().filter(|o| o.alive).map(|o| o.swim).collect();
        swim.sort_by(f32::total_cmp);
        let good = swim.iter().filter(|&&s| s >= 0.45).count();
        println!(
            "swimmers     people={} mean={:.3} good={}",
            swim.len(),
            swim.iter().sum::<f32>() / swim.len().max(1) as f32,
            good
        );
        let share = |s: [u64; 2]| 1000.0 * s[1] as f64 / s[0].max(1) as f64;
        println!(
            "foul water   people_near={} sick_near={:.2} people_far={} sick_far={:.2} fish_near={} fish_far={} foul_drinks={} sickness_events={}",
            self.sick_near[0],
            share(self.sick_near),
            self.sick_far[0],
            share(self.sick_far),
            self.fish_near,
            self.fish_far,
            self.drinkers_near,
            sim.history.sickness_events
        );
    }
}
