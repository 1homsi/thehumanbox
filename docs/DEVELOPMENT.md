# Development

## Setup

You need Rust (stable, kept up to date: newer toolchains lint more strictly), Node 24 with `pnpm`, and for the browser build `wasm-pack`
(`rustup target add wasm32-unknown-unknown`).

```bash
make install        # pnpm install for web and desktop, cargo fetch, and the pre-push hook
make sim            # native simulation server on ws://localhost:8000
make client         # Vite dev server for the web client
make desktop-dev    # Electron app from source
make help           # every target
```

`make wasm` rebuilds the WebAssembly engine into
`apps/web/src/wasm/sim-core`; the client runs a private world on it without a
server. Server options are in `apps/server/.env.example`.

## Linting

CI does not lint. The pre-push hook (`.githooks/pre-push`) does: rustfmt and clippy when a push changes
Rust, eslint and prettier when it changes the web app. `make install` or `make hooks` turns it on, `make
lint` runs the same checks by hand, and `make fmt` fixes the formatting.

## The checks CI runs

Run these before opening a PR. CI groups the suites in three areas (sim,
client, desktop) and keys each area by its inputs with `scripts/source-key.sh`,
which ignores the release bot's version stamps. Any run, PR or `main`, skips an
area whose key an earlier run already passed, and a PR also skips the areas it
did not change. A merge therefore reruns only what no run has checked yet, and
when the client area already passed, `main` deploys that run's frontend within
about a minute. A manual run (`workflow_dispatch`) runs everything. The desktop
installers build in their own run (`desktop-release.yml`) after the release is
cut.

| Area | Commands |
|---|---|
| Rust | `cargo nextest run --release --locked --workspace` (CI splits it over three runners) and `cargo test --release --locked --workspace --doc`; plain `cargo test` works too, only slower |
| Web (`apps/web`) | `pnpm exec tsc -b --noEmit`, `pnpm exec vitest run`, `pnpm run build` |
| Desktop (`apps/desktop`) | `pnpm exec tsc -p tsconfig.json --noEmit` and `pnpm run test:main` |
| Performance budget | `make perf-gate` (`scripts/perf-gate.sh`): three seeds at 8,000 ticks and one 25,000-tick run; max, p99 and mean time per tick, and memory |

The long simulations do not run on a pull request. `living-world.yml` compares `main` with `main` a day
earlier every night; `world-probes.yml`, `organic-history.yml` and `living-browser.yml` run when you start
them from the Actions tab. Start `living-world.yml` on your branch when a change should shift how worlds
turn out.

Run prettier and `cargo fmt` last, after every edit.

A shard lasts as long as its longest test, so `.config/nextest.toml` starts the tests that run for
minutes first. A new test that takes most of a minute belongs on that list. A test that only needs a
moment late in a run (a year boundary, an old enough world) should move the clock or the state there
rather than simulate the time in between.

## Running the engine without a server

```bash
cargo run --release -p headless -- --seed 42 --ticks 6000 --every 1000
make profile OUT=profile.csv TICKS=12000      # time per tick and RSS over a run
cargo run --release -p headless -- --sweep-seeds 8   # world-health sweep
cargo run --release -p headless -- --seed 42 --ticks 40000 --every 10000 --water   # land, floods, boats and foul water
```

Runs are deterministic: the same seed and tick count give the same world.

## Measuring performance

Wall-clock time is a poor guide on a shared or busy machine. Use hardware
counters, and compare against a baseline binary built from the same base commit:

```bash
/usr/bin/time -l ./target/release/headless --seed 42 --ticks 2500 --every 2500
#   ... instructions retired / cycles elapsed ...
```

- Take the minimum of several runs and interleave A and B so load affects both.
- A lower instruction count is not enough: confirm cycles drop too. Code layout
  can move cycles by a few percent, so treat changes under ~3% with suspicion.
- To find hot spots, build with line tables and sample a running process:

```bash
CARGO_PROFILE_RELEASE_DEBUG=line-tables-only CARGO_TARGET_DIR=/tmp/prof \
  cargo build --release -p headless
/tmp/prof/release/headless --seed 42 --ticks 9000 --every 9000 &
sample $! 25 -file sample.txt          # macOS; use perf on Linux
```

  Look at *inclusive* time per function first; most of the cost of a tick is
  the per-organism pipeline (see [ARCHITECTURE.md](ARCHITECTURE.md)), not any
  single leaf.

Dense crowds are the worst case for the per-person pipeline. The bench's crowd world (3,000 more people spawned
in 60 clusters around the busiest spot at tick 9000) takes a tick from about 3.5 ms to 300 to 600 ms; measure it
by running to tick 9000 without the spawn, then to 9020 with it, and taking the difference in instructions. The
headless runner has no spawn flag: add the same `{"cmd":"spawn",...}` commands `apps/web/bench/gen-world.mjs` sends.

## Proving a refactor or optimisation changed nothing

For anything in `crates/sim-core` that must not change behaviour, compare saved
worlds before and after: run `Simulation::new(seed)` for a few seeds, save at a
few tick counts (for example 1500, 4000, 9000), and hash the saved JSON, on
`main` and on your branch (use a `git worktree` with its own `CARGO_TARGET_DIR`
for the baseline). Every hash must match. Keep that test local: the hashes
change legitimately whenever gameplay does, so it does not belong in the suite.

When a function is rewritten for speed, keep the old version as a
`#[cfg(test)]` reference and add a test that compares the two over a lived-in
world; the band eligibility masks (`actions/resolved.rs`, `eligibility.rs`) and
the spatial index (`sim/spatial.rs`) are examples.

For the web renderer, render fixed scenes with `Date.now` and `Math.random`
stubbed and compare canvas hashes; for server changes, start the real binary and
compare responses per endpoint.

## Pull requests

- One feature or fix per PR, complete with tests; no half-done branches.
- Say what you compared to show behaviour is unchanged, and for performance work
  include before/after counter numbers.
- Squash-merge once every CI check is green.
