//! Command-line options.

pub(super) struct Args {
    pub(super) seed: u64,
    pub(super) max_ticks: u64,
    pub(super) print_every: u64,
    pub(super) sweep_seeds: usize,
    pub(super) trace_out: Option<String>,
    pub(super) trace_every: u64,
    pub(super) trace_limit: usize,
    pub(super) world_report: bool,
    pub(super) world_gate: bool,
    pub(super) gate: bool,
    pub(super) coverage_every: u64,
    pub(super) growth_every: u64,
    pub(super) profile_out: Option<String>,
    pub(super) profile_every: u64,
    /// `--summon-wolves N --summon-at T`: at tick T the player summons N wolves beside the first living person.
    pub(super) summon_wolves: u32,
    pub(super) summon_at: u64,
    /// `--load <path>`: start from a saved world instead of a new one (`--ticks` is still the tick to stop at).
    pub(super) load: Option<String>,
    /// `--save <path>`: write the world there when the run ends, to start later runs from.
    pub(super) save: Option<String>,
    pub(super) stride: u64,
    pub(super) stride_at: u64,
    pub(super) crowd: u32,
    pub(super) crowd_at: u64,
    pub(super) full: bool,
    /// `--frames`: after every tick, build and encode the delta frame the browser worker posts, and put its
    /// cost and size in the `--profile` CSV (the perf gate's crowd run checks them).
    pub(super) frames: bool,
    pub(super) biomes: bool,
    /// `--water`: every `--every` ticks and at the end, print land and water tiles and what the water did.
    pub(super) water: bool,
    pub(super) branches: bool,
}

pub(super) fn parse() -> Args {
    let args: Vec<String> = std::env::args().collect();
    let seed: u64 = args
        .iter()
        .position(|a| a == "--seed")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(42);
    let max_ticks: u64 = args
        .iter()
        .position(|a| a == "--ticks")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(60_000);
    let print_every: u64 = args
        .iter()
        .position(|a| a == "--every")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(6_000);
    let sweep_seeds: usize = args
        .iter()
        .position(|a| a == "--sweep-seeds")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let trace_out = args
        .iter()
        .position(|a| a == "--trace-out")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let trace_every: u64 = args
        .iter()
        .position(|a| a == "--trace-every")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(200);
    let trace_limit: usize = args
        .iter()
        .position(|a| a == "--trace-limit")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let world_report = args.iter().any(|a| a == "--world-report");
    let world_gate = args.iter().any(|a| a == "--world-gate");
    let gate = args.iter().any(|a| a == "--gate");
    let coverage_every: u64 = args
        .iter()
        .position(|a| a == "--coverage-every")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let growth_every: u64 = args
        .iter()
        .position(|a| a == "--growth-every")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    // --profile <path>: write a CSV of per-100-tick sim performance
    // (tick, alive, ms_tick, rss_kb). Lets us A/B perf work by
    // diffing CSVs between two runs at the same seed.
    let profile_out: Option<String> = args
        .iter()
        .position(|a| a == "--profile")
        .and_then(|i| args.get(i + 1))
        .cloned();
    let profile_every: u64 = args
        .iter()
        .position(|a| a == "--profile-every")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(100);
    let summon_wolves: u32 = args
        .iter()
        .position(|a| a == "--summon-wolves")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let summon_at: u64 = args
        .iter()
        .position(|a| a == "--summon-at")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(6_000);
    let path_after = |flag: &str| {
        args.iter()
            .position(|a| a == flag)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let crowd: u32 = args
        .iter()
        .position(|a| a == "--crowd")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let crowd_at: u64 = args
        .iter()
        .position(|a| a == "--crowd-at")
        .and_then(|i| args.get(i + 1))
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    let number_after =
        |flag: &str, fallback: u64| path_after(flag).and_then(|s| s.parse().ok()).unwrap_or(fallback);
    let stride = number_after("--stride", 1);
    let stride_at = number_after("--stride-at", 0);
    let load = path_after("--load");
    let save = path_after("--save");
    let full = args.iter().any(|a| a == "--full");
    let frames = args.iter().any(|a| a == "--frames");
    let biomes = args.iter().any(|a| a == "--biomes");
    let water = args.iter().any(|a| a == "--water");
    let branches = args.iter().any(|a| a == "--branches");
    Args {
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
    }
}
