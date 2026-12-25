#![allow(clippy::needless_range_loop, clippy::explicit_counter_loop)]

// Sim core comes from the shared `sim-core` crate now (no more #[path]
// includes that recompiled the core into this binary separately).
// Re-export at the crate root so both bare (`world::grid`) and qualified
// (`crate::world::grid`) paths in this file keep resolving.
pub use sim_core::{organism, physics, sim, world};

use serde_json::json;
use sim::simulation::Simulation;
// Ordered maps: the report sorts by count, and ties then list by name
// instead of hash order, so two runs of one seed print identically.
use std::collections::{BTreeMap as HashMap, BTreeSet as HashSet};
use std::fs::File;
use std::io::{BufWriter, Write};
use world::grid::{WorldGrid, HEIGHT, WIDTH};
use world::tiles::{Biome, Tile};

mod args;
mod crowd;
mod learning;
mod motion;
mod report;
mod rows;
mod rss;
mod sweep;
#[cfg(test)]
mod tests;
mod trace;
mod water;
mod world_report;

use args::Args;
use report::*;
use rows::*;
use rss::*;
use sweep::*;
use trace::*;
use world_report::*;

fn main() {
    let Args {
        seed,
        max_ticks,
        print_every,
        sweep_seeds,
        trace_out,
        trace_every,
        trace_limit,
        world_report,
        world_gate,
        gate,
        coverage_every,
        growth_every,
        profile_out,
        profile_every,
        summon_wolves,
        summon_at,
        load,
        save,
        stride,
        stride_at,
        crowd,
        crowd_at,
        full,
        frames,
        biomes,
        water,
        branches,
    } = args::parse();

    if world_report {
        if sweep_seeds > 0 {
            let unhealthy = run_world_report_sweep(seed, sweep_seeds);
            if world_gate && unhealthy > 0 {
                eprintln!("\nWORLD GATE FAILED: {} low-quality seed(s)", unhealthy);
                std::process::exit(1);
            }
        } else {
            print_world_report(seed);
        }
        return;
    }

    if sweep_seeds > 0 {
        // The seed sweep runs its own worlds, which never see the summon command: refuse rather than
        // report worlds without the requested wolves.
        if summon_wolves > 0 || crowd > 0 {
            eprintln!(
                "--summon-wolves and --crowd are not supported with --sweep-seeds; run one seed at a time"
            );
            std::process::exit(2);
        }
        let unhealthy = run_seed_sweep(seed, sweep_seeds, max_ticks);
        if gate && unhealthy > 0 {
            eprintln!("\nVIABILITY GATE FAILED: {} unhealthy seed(s)", unhealthy);
            std::process::exit(1);
        }
        return;
    }

    println!(
        "headless  seed={}  max_ticks={}  print_every={}",
        seed, max_ticks, print_every
    );
    println!(
        "{:<10} {:>5} {:>7} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6} {:>6}",
        "tick", "alive", "births", "animals", "fire", "shelter", "lineages", "starv", "dehy", "sick"
    );
    println!("{}", "-".repeat(80));

    // A run from a saved world (see scripts/sim-compare.sh) skips the ticks every comparison shares.
    let mut sim = match load.as_deref() {
        Some(path) => Simulation::load_strict(seed, path).unwrap_or_else(|err| {
            eprintln!("--load {path}: {err}");
            std::process::exit(2);
        }),
        None => Simulation::new(seed),
    };
    sim.pace.set_lod(!full);
    let mut peak_pop = 0usize;
    let mut thought_freq: HashMap<String, u64> = HashMap::new();
    let mut trace_writer = trace_out.as_ref().map(|path| {
        let file = File::create(path).unwrap_or_else(|err| {
            panic!("failed to create trace file {}: {}", path, err);
        });
        BufWriter::new(file)
    });

    let mut tick_times_us: Vec<u64> = Vec::new();
    let mut motion = motion::Motion::default();
    let mut branch_log = BranchLog::default();
    let mut water_log = water.then(water::WaterLog::default);
    let mut json_sizes_bytes: Vec<usize> = Vec::new();
    let mut profile_writer = profile_out.as_ref().map(|path| {
        let mut w = BufWriter::new(File::create(path).unwrap_or_else(|err| {
            panic!("failed to create profile file {}: {}", path, err);
        }));
        use std::io::Write as _;
        writeln!(w, "tick,alive,ms_tick,rss_kb,frame_ms,frame_kb").ok();
        w
    });

    // THB_DEATHS=<cause> prints the last thoughts of everyone who dies of it.
    let death_probe = std::env::var("THB_DEATHS").ok();
    let wet_probe = std::env::var("THB_WET").is_ok();
    let split_probe = std::env::var("THB_SPLIT").is_ok();
    let mut reported: std::collections::HashSet<String> = std::collections::HashSet::new();
    while sim.tick_count < max_ticks {
        if crowd > 0 && sim.tick_count == crowd_at {
            let placed = crowd::spawn_crowd(&mut sim, crowd);
            println!("crowd: {placed} people spawned at tick {crowd_at}");
        }
        let t0 = std::time::Instant::now();
        if summon_wolves > 0 && sim.tick_count == summon_at {
            // The player summons wolves beside the first living person (the same command as the sandbox
            // tool). One command spawns at most 12, so larger counts go as several commands.
            if let Some(p) = sim.organisms.iter().find(|o| o.alive) {
                let (x, y) = (p.x, p.y);
                let mut left = summon_wolves;
                while left > 0 {
                    let batch = left.min(12);
                    let cmd = format!(
                        r#"{{"cmd":"spawn_animal","x":{},"y":{},"kind":"wolf","count":{},"radius":4}}"#,
                        x, y, batch
                    );
                    if !sim.apply_command_json(&cmd) {
                        eprintln!("summon: no wolves placed at tick {}", sim.tick_count);
                    }
                    left -= batch;
                }
            }
        }
        if stride > 1 && sim.tick_count >= stride_at {
            sim.pace.set_stride(stride);
        }
        let ticks_before = sim.tick_count;
        sim.tick();
        if let Some(cause) = death_probe.as_deref() {
            for o in sim
                .organisms
                .iter()
                .filter(|o| !o.alive && o.death_cause == cause)
            {
                if !reported.insert(o.id.to_string()) {
                    continue;
                }
                let last: Vec<&str> = o
                    .thought_history
                    .iter()
                    .rev()
                    .take(8)
                    .map(|t| t.text.as_str())
                    .collect();
                println!(
                    "DEATH t{} {} age {} at ({:.0},{:.0}): {:?}",
                    sim.tick_count, o.name, o.age, o.x, o.y, last
                );
            }
        }
        let tick_us = t0.elapsed().as_micros() as u64;
        if let Some(log) = water_log.as_mut() {
            log.observe(&sim);
            if sim.tick_count / print_every != ticks_before / print_every {
                log.row(&sim);
            }
        }
        if branches {
            branch_log.observe(&sim);
        }
        tick_times_us.push(tick_us);
        // The page is sent a delta frame after every tick at 1x; timed apart from the tick.
        let (frame_us, frame_bytes) = if frames {
            let t1 = std::time::Instant::now();
            let frame = sim::serialize::frame_codec::encode(&sim.state_frame_incremental())
                .expect("a frame always encodes");
            (t1.elapsed().as_micros() as u64, frame.len())
        } else {
            (0, 0)
        };
        let t = sim.tick_count;
        motion.observe(&sim);

        let alive = sim.organisms.iter().filter(|o| o.alive).count();
        if alive > peak_pop {
            peak_pop = alive;
        }

        // Profile CSV: every `profile_every` ticks. Reads RSS via
        // /proc/self/status on Linux; falls back to 0 elsewhere.
        if let Some(w) = profile_writer.as_mut() {
            if profile_every > 0 && t.is_multiple_of(profile_every) {
                use std::io::Write as _;
                let rss_kb = read_self_rss_kb();
                let _ = writeln!(
                    w,
                    "{},{},{},{},{},{:.1}",
                    t,
                    alive,
                    tick_us as f64 / 1000.0,
                    rss_kb,
                    frame_us as f64 / 1000.0,
                    frame_bytes as f64 / 1024.0
                );
            }
        }

        if let Some(writer) = trace_writer.as_mut() {
            if trace_every > 0 && t.is_multiple_of(trace_every) {
                write_trace_rows(&sim, writer, trace_limit);
            }
        }

        if coverage_every > 0 && t.is_multiple_of(coverage_every) {
            print_coverage_row(t, &sim);
        }

        if growth_every > 0 && t.is_multiple_of(growth_every) {
            print_growth_row(t, &sim);
        }

        for org in sim.organisms.iter().filter(|o| o.alive) {
            *thought_freq.entry(org.thought.clone()).or_insert(0) += 1;
            // THB_WET lists what people standing in water are doing.
            if wet_probe {
                let (x, y) = (org.x as i32, org.y as i32);
                if sim.grid.get(x, y) == world::tiles::Tile::Water {
                    *thought_freq
                        .entry(format!("[in water] {}", org.thought))
                        .or_insert(0) += 1;
                }
            }
            if split_probe {
                let tag = if sim.is_night() { "[night] " } else { "[day] " };
                *thought_freq.entry(format!("{tag}{}", org.thought)).or_insert(0) += 1;
            }
        }

        if t.is_multiple_of(print_every) {
            let fire_count = sim
                .organisms
                .iter()
                .filter(|o| o.alive && o.knowledge.discoveries().contains("fire"))
                .count();
            let shelter_count = sim
                .organisms
                .iter()
                .filter(|o| o.alive && o.knowledge.discoveries().contains("shelter"))
                .count();
            let animal_count = sim.wildlife.animals().iter().filter(|a| a.alive).count();
            let lineage_count: std::collections::HashSet<&str> = sim
                .organisms
                .iter()
                .filter(|o| o.alive)
                .map(|o| o.lineage_id.as_str())
                .collect();
            let h = &sim.history;
            println!(
                "{:<10} {:>5} {:>7} {:>7} {:>7} {:>7} {:>7} {:>6} {:>6} {:>6}",
                t,
                alive,
                h.births,
                animal_count,
                fire_count,
                shelter_count,
                lineage_count.len(),
                h.deaths_starvation,
                h.deaths_dehydration,
                h.deaths_sickness,
            );

            if biomes {
                println!("{}", biome_line(&sim));
            }

            let json_bytes = sim.state_json().to_string().len();
            json_sizes_bytes.push(json_bytes);
        }
    }

    if let Some(path) = save.as_deref() {
        if let Err(err) = sim.save_result(path) {
            eprintln!("--save {path}: {err}");
            std::process::exit(2);
        }
    }

    println!("\n=== SUMMARY ===");
    println!("ticks run:   {}", sim.tick_count);
    println!("peak pop:    {}", peak_pop);
    println!(
        "final alive: {}",
        sim.organisms.iter().filter(|o| o.alive).count()
    );
    motion.print();
    println!(
        "markets:     {} standing, {} trade coin earned",
        sim.settlements
            .buildings()
            .iter()
            .filter(
                |b| b.kind == sim_core::sim::settlements::buildings::BuildingKind::Market
                    && b.is_operational()
            )
            .count(),
        sim.economy.trade_income().values().sum::<u64>()
    );
    println!(
        "bakeries:    {} standing, {} started",
        sim.settlements
            .buildings()
            .iter()
            .filter(
                |b| b.kind == sim_core::sim::settlements::buildings::BuildingKind::Bakery
                    && b.is_operational()
            )
            .count(),
        sim.settlements
            .buildings()
            .iter()
            .filter(
                |b| b.kind == sim_core::sim::settlements::buildings::BuildingKind::Bakery
                    && !b.decorative
                    && !b.is_ruined()
            )
            .count(),
    );
    println!(
        "roads:       {} cells, {} village links",
        sim.grid.road.iter().filter(|&&k| k != 0).count(),
        sim.transport.village_roads().len()
    );
    println!(
        "markets:     {} standing, {} started, {} towns with a plaza",
        sim.settlements
            .buildings()
            .iter()
            .filter(|b| b.kind.name() == "market" && b.is_operational())
            .count(),
        sim.settlements
            .buildings()
            .iter()
            .filter(|b| b.kind.name() == "market" && !b.decorative && !b.is_ruined())
            .count(),
        sim.settlements.towns().len()
    );
    if let Some(log) = water_log.as_ref() {
        log.print(&sim);
    }
    print_history(&sim, thought_freq);
    print_economy(&sim);
    print_coverage(&sim);
    print_mood(&sim);
    learning::print_learning(&sim);
    print_institutions(&sim);
    print_society(&sim);
    print_progress(&sim);
    print_performance(tick_times_us, json_sizes_bytes);
    if let Some(writer) = trace_writer.as_mut() {
        writer.flush().ok();
    }
}
