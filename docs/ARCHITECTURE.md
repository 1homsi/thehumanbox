# Architecture

A map of the code for someone who has just cloned it: what runs where, how a
tick is put together, how one organism decides what to do, and where each kind
of change goes. For commands, checks and measuring performance see
[DEVELOPMENT.md](DEVELOPMENT.md); for adding an action see
[ADDING_ACTIONS.md](ADDING_ACTIONS.md).

## The picture

```
              ┌────────────────────────── crates/sim-core ──────────────────────────┐
              │  Simulation::tick(): world, civilisation, then every organism's turn │
              └───────────┬───────────────────────────────────────────┬─────────────┘
          native (Rust)   │                                           │   WebAssembly (wasm-pack)
   ┌──────────────────────┴───────────────┐                ┌──────────┴───────────────┐
   │ apps/server  (simulation-rs)         │                │ apps/web  (browser)       │
   │  tick loop, WebSocket/HTTP, saves    │                │  runs the sim in a Worker │
   └──────────────┬───────────────────────┘                │  and draws it             │
                  │ spawned by                              └──────────────────────────┘
   ┌──────────────┴───────────────┐
   │ apps/desktop  (Electron)     │  wraps apps/web and the native server
   └──────────────────────────────┘
   crates/headless: the same engine, no I/O: sweeps, profiles, the CI perf gate
```

The simulation is one library with no I/O. Everything else is a host for it:
the server keeps a world ticking and streams frames, the browser build runs a
private world in WebAssembly, `headless` runs it flat out for measurement.

## Repository map

| Path | What lives there |
|---|---|
| `crates/sim-core/src/sim/` | the simulation: one folder per domain (see below), plus `simulation/` (the `Simulation` struct and its tick), `actions/`, `command/` (what the player does), `storage/` (saves and frames), `pace/` (racing and level of detail), `calendar.rs`, `cosmos.rs`, `spatial.rs` |
| `crates/sim-core/src/organism/` | one person: `organism/` (state, perception, learning, movement, JSON view), `choose_action.rs`, `navigation.rs`, `traits.rs`, `vocabulary.rs`, animals |
| `crates/sim-core/src/world/` | the tile grid (`grid.rs`, `tiles.rs`) and its layers |
| `crates/sim-core/src/physics/` | fire, water and weather physics on the grid |
| `crates/headless/` | `headless` binary: deterministic runs, `--profile`, `--sweep-seeds`, gates |
| `apps/server/src/` | `main`, `config`, `tick_loop`, `broadcaster`, `router`/`routes`, `transport`, `world_store`/`world_archive`, `rollover`, `memory_watch` |
| `apps/web/src/` | `game/render` (the world view on xipjs layers, see below), `game/model`, `game/scenes`, `simulation` (wasm worker, frame decode, runtime controls), `ui/` (panels, modals, toolbar), `state`, `styles/app/*.css` |
| `apps/desktop/` | Electron main process (`main/`), preload, installer config |
| `scripts/` | perf gate, installer, helpers; `docs/` is this folder |

### Domains

Each domain folder holds its rules and its own state. The state is a struct in `state.rs`, kept as a field
of `Simulation`: `sim.war`, `sim.economy`.

| Folder | What it covers |
|---|---|
| `people/` | daily life, households, growing up, moods, social ties, ceremonies |
| `health/` | diseases, outbreaks, medicine |
| `tribes/` | tribes, eras, government, rulers, crime, customs, nations |
| `culture/` | religion, art, languages, books, graves |
| `knowledge/` | discoveries, the technology tree, how knowledge spreads and fades |
| `economy/` | goods, trade, work, supply, relief |
| `settlements/` | buildings, construction, migration, territory, refugees |
| `farming/` | fields, stores, livestock |
| `transport/` | roads, bridges, rail, boats |
| `war/` | battles, treaties, diplomacy |
| `nature/` | seasons, weather, disasters and the signs before them (`omens.rs`), water, the event log |
| `wildlife/` | animals and carcasses |
| `divine/` | prayers, blessings, goals, perils, what miracles cost (`favours.rs`), the gifts of a new age (`boons.rs`) |

What every domain needs stays directly on `Simulation`: the grid, physics, people, tick count, random
numbers, events, history and headlines.

Domains reach each other only through ports and adapters. A domain:

- keeps its state private, including what it knows about each person: `health::Sickness`,
  `economy::Belongings`, `transport::Travel` and the like are fields of `Organism` that only their own domain
  can look inside;
- names nothing outside its own folder, apart from a few shared basics (hashing, tiles, the calendar);
- lists what it needs as traits in its `ports.rs`, in its own words (`Patients`, `Healing`, `Chance`, `News`);
- takes its own state and those traits, never the whole `Simulation`.

`people/` is the one domain that also names `crate::organism`: the person is its own model. What other
domains keep on a person it reads through the `Facets` trait.

`sim/adapters/` answers the traits, one file per domain. It is the only place that sees both sides. Ports are
resolved at compile time, so they cost nothing at run time.

The layers above the domains (`simulation/`, `actions/`, `command/`, `storage/`, `pace/`) put them to work.
They call a domain's public methods and adapters, never its fields.

`crates/sim-core/tests/domains.rs` checks all of this: it fails when a domain names something outside its
folder, or when code outside changes a domain's state directly.

## One tick

`Simulation::tick` in `sim/simulation/tick.rs` runs, in order: bookkeeping and
strategy objectives; lineage aggregates; the civilisation pass (`civ_tick`);
seasons and physics; drought, outbreaks and weather; farms and fields; slow
world evolution (every 300 ticks); animals; then the organisms.

Each living organism takes a turn in `tick_organism`
(`sim/simulation/organism_tick/`), one module per phase:

| Phase | Does |
|---|---|
| `setup` | remember the vitals this tick is judged against, take stock of kin and hostile neighbours, territory pressure |
| `threats` | scan for dangerous animals, **perceive** the surroundings, note an emergency storm shelter |
| `decide` | list the available actions and choose one (learned policy, directives, storm needs), drop unreachable goals, retreat from danger |
| `act` | carry out the choice: a step, or a skill action through `actions::try_apply` |
| `vitals` | bodily upkeep and the environment: fire, carried goods, shelter, hunger, thirst, cold, infection |
| `ageing` | ageing and senescence, the base reward for how the body fared |
| `bonds` | kin, crowding, attitudes toward neighbours, the final shaped reward and next perception |
| `learning` | the reinforcement update, then sharing knowledge with kin |
| `routines` | feed and teach kin, remember places, seasonal migration, inventing new things |
| `pairing` | friend-seeking, courtship, partners, reproduction |
| `mortality` | death, graves, grief, effects on the living |

Everyone chooses from the same moment, then acts one at a time in an order
drawn anew every tick (`decide::turn_order`), so nobody in the list always has
first pick of what is scarce. Each turn rolls its own random numbers
(`decide::turn_rng`).

Values that outlive one phase travel in `OrgFrame`; a phase binds the ones it
needs on entry and writes back the ones it changed.

## Who takes a turn

Not everyone takes a full turn on every tick (`lod_awake` in
`organism_tick/mod.rs`, and `sim/pace/town_lod.rs`).

- **Awake**: a full turn through every phase. People are awake when they are
  in need (hungry, thirsty, hurt, sick), in water or a vehicle, near a battle,
  a player's command or a hostile animal, when an intent has just ended, and
  otherwise on a slow rota. On a typical tick that is about 3% of people.
- **Dormant**: a short turn. Follow the intent or the routine by one step, or
  repeat the job in hand, then upkeep. No perception and no learned choice.
  Rites, fasts and acts of government are not jobs to repeat: they happen once
  per decision (`actions::once_per_decision`).
- **Coarse time**: people settled in a calm region take one dormant turn per
  step instead of per tick. A region is a town, or a 32-tile hamlet for people
  with no town, and it is calm when no battle, fire, flood, outbreak, festival,
  famine, war front or followed person is near. The step is 8 ticks, then 16,
  32 and 64 once the region has been quiet for 120, 600 and 1,800 ticks.
  Between turns the glide walks people a tile a tick and the idle pass keeps
  their thought and pastime current. A turn covers the ticks since the last
  one: upkeep is integrated over them and a job is repeated once per tick.

Left out of coarse time:

- travellers, anyone below half energy or water, and in work hours anyone low
  on energy or on a job that feeds (the catch and the trip to the granary are
  single-tick business);
- on steps longer than 8, anyone whose pack does not cover the drain;
- a worker in work hours with no plan keeps the 8-tick step, so the next job
  is never a whole long step away.

Coarse time trades detail for speed, and the trade is easy to get wrong. Two
results from 64-seed comparisons: moving people without stores from single
ticks to the 8-tick step doubled starvation, and capping a step's job repeats
at 8 cut skills by up to 40%. Compare worlds before widening it
(`scripts/sim-compare.sh`).


## Racing at 5000×

At the top speed the engine stops running one tick per call. One call moves
the world 256 ticks (`Simulation::stride`, set by the worker when the speed
is 5000×), and what 5000× delivers is about ten times what it was.

- Schedules count the beats inside the stride (`sim/beat.rs`), so a system
  that runs every 600 ticks still runs every 600 ticks. Building work,
  research, crops, carts, trains, ferries, lava and weather run once for each
  of their beats in the stride. Other systems with a period shorter than the
  stride run once per call.
  Never test `tick_count % period` directly: with this stride most phases are
  never landed on. Use `beat::lands`, `beat::beats` when something fades or
  adds up per beat, `beat::ticks` when the tick of the beat matters, and
  `beat::lands_in_turn` inside a person's turn.
- Chances rolled every tick (rain, drought, a wave of sickness) are rolled
  once at the chance of the whole stride (`town_lod::chance`), and rain on a
  drought and wear on structures count every tick covered.
- Each person takes a full turn every 512 ticks, which at this stride is
  every second call. A job chosen on that turn is done for the whole time
  until the next one, and the chances rolled on a turn (pairing, teaching,
  falling ill) cover the whole gap.
  A drink is repeated at most 32 times, since by then the drinker's and
  the neighbours' memory of the water is full; the rest of the gap only
  adds to the count of water drawn there.
- On every call each person gets upkeep for the stride, in steps of eight
  ticks (hunger, thirst, meals from the pack, weather, sickness, age), and a
  carried walk
  (`carry_walks` in `town_lod.rs`): to water or food they can reach on foot
  (`simulation/carried.rs`), to a shore to fish if they know how, or to where
  their intent, journey or routine puts them. Someone with an empty pack is
  given a few meals by kin nearby who have plenty.
- Memories of food, water and danger, trust, attitudes and unused words fade
  once a day of a person's age, by a day's worth. Normal play fades them
  every hundred ticks.
- Plants grow for the whole stride in one pass. Cart spawning, the ferry
  survey, the colonization check, soil recovery and food rot run less often,
  the last two with their rates made up, and ice forms and thaws at the
  chance of all its beats in the stride.

At every other speed the stride is 1 and none of this runs: the same seed
gives the same world as before. A world that has raced does not match the
same seed played slowly. Over 96 seeds and 100,000 raced ticks, a world loses
about 2 people to hunger and 2 to thirst, and ends with 326 alive. Normal play
loses about 4 and 1 in 41,000 ticks and has 333 alive. Racing still differs in
three known ways: fights are rare, fevers hang on far longer, and diseases do
less harm per tick.

## How an organism decides

1. **Perceive** (`organism/organism/perception.rs`, called from the `threats`
   phase): look at the surroundings and build a short string key of the
   situation (hunger, thirst, nearest food and water, nearby kin, shelter,
   hazard …). This is the Q-table state.
2. **Available actions** (`sim/actions/available.rs`): the ids the organism may
   consider now. A fixed set of base ranges, plus *bands* (`band_table.rs`,
   `base_bands.rs`) that gate on era, age, who is nearby, place, resources and
   qualifications. `resolved.rs` turns each band's gates into bit masks;
   `eligibility.rs` evaluates them against a `ctx_bits` summary of the
   situation. Registered actions (`registered/`) join the same pipeline.
3. **Choose** (`organism/choose_action.rs`): survival needs first, then
   epsilon-greedy over learned Q values with novelty seeds and directives.
   A choice that sets off somewhere becomes an **intent** (`organism/mind.rs`):
   a purpose, a target, what to do on arrival and how long it is worth
   pursuing. The intent is kept on the person and followed on every later
   tick, awake or dormant, and by the calm-town glide, until it is reached,
   blocked, past its time or outranked (hunger, thirst, night, a storm, fear).
   Reaching it wakes the person to decide what comes next. The day's routine
   is one source of intents ("going to work"), so the routine and the choice
   no longer pull a person two ways. Forethought sits here too: a walk to
   remembered food or water starts while there is still time to arrive, and
   someone out late starts for home before dark and stays the night.
   Someone the routine leaves at a loose end gets a **pastime**
   (`people/routine.rs`): children run a game together on the village ground,
   elders take a turn round the square and sit, a worker with no work looks
   round the village while the work search (`people/daily_work.rs`) retries.
   A worker counts as having no work when they have no plan and the job they
   last did can give nothing more (felling with no room left for wood): their
   post is then the village ground, not the work spot, and they rest there
   between rounds. Water, wood, stone and food each have their own room in a
   pack.
   Someone whose partner is far off takes an intent to walk to them
   (`people/moments/mood.rs`), unless a need already has them on their way.
   Settled people ("rooted": a town, a workshop or a usual work spot, and all
   children and elders) no longer get the random far-off wander hint, and
   they walk a nearby errand (an outing, a friend, a parent) to the end.
4. **Apply** (`actions/mod.rs`, one module per action family): returns a reward.
5. **Learn** (`organism/organism/learning.rs`): Q-learning with a bounded
   four-decision trace. The temporal-difference error also updates recent
   state/action pairs with a decaying weight, allowing delayed outcomes to
   reinforce or discourage earlier steps. This is a short off-policy credit
   assignment heuristic, not a neural network or an exact Watkins Q(lambda)
   implementation. The trace is saved with the organism and cleared at a
   terminal transition; old saves start with an empty trace.
   A second sparse row groups perceptions with matching needs, nearby food and
   water, infection and hazards. Its slowly learned values seed choices in
   similar situations; positive transferred scores retain the local novelty
   bonus but have a capped advantage, while negative scores discourage risks.
   An exact learned value takes precedence. The first time something is done in
   an exact situation, its value starts from the grouped row rather than from
   nothing; a surprising outcome teaches up to twice as much as an expected
   one; and the value of what comes next is read from the grouped row, or the
   tribe's customs, when the exact next situation is new. These rows use
   the existing Q-table persistence and inheritance, so this is deliberately
   limited generalization rather than a neural network or learned world model.
   Each tribe also keeps **customs** (`sim/tribes/customs.rs`): one shared
   table, keyed by the same grouped perception, that every member's outcome
   feeds. A person who has not met a situation themselves weighs the tribe's
   values for it the way they weigh their own transferred scores, and their
   own experience still comes first. A person makes a few hundred waking
   choices in a lifetime, too few to fill a table alone; the tribe's table
   gathers all of them and outlives its members. A band that splits off
   takes a copy, and a tribe that dies out takes its customs with it. Customs
   are saved with the world.
   **Insights** (`organism/insight.rs`) are what a person has worked out, in a
   form that can be told: under this need, that kind of thing helps; at this
   hour, in this weather or season, that work goes well. An idea about a
   need is kept only for things that could bear on it (`Doing::bears_on`), and
   judged against how that need usually goes for them, so danger is not blamed
   on whatever they were doing. Each idea counts its
   evidence and becomes *known* only once there is enough of it, and is given
   up when experience turns against it. A known idea leans choices, narrows
   random trying and weighs heavily in choosing the day's work
   (`people/daily_work.rs`). People gain ideas by trying, by watching the
   people beside them, by going over the day's biggest surprises at night, by
   being shown, and from parents and partners at the day's end, which is how a
   discovery outlives whoever made it (`organism_tick/insights.rs`).
   What there is to find out about work is set per world by its seed
   (`world_ways.rs`): the hour or the rain, and the season, shift the
   odds of a try up and down by equal amounts, so ignorance costs nothing and
   knowledge pays. Credit is shared Rescorla-Wagner style: each circumstance
   learns only from what the others present do not already explain. The headless
   report's LEARNING section prints how many beliefs are true by generation and
   how well people time their work (0 is chance).
   Who someone is weighs in too: their sign and born nature lean their traits
   once, at birth, and their body and degrees shift the odds of a try
   (`organism/attributes.rs`). The card says what each word does
   (`apps/web/src/game/model/knacks.ts`, tested against the simulation's tables).
   Perception also distinguishes injured from healthy people, while healthy
   infection codes retain the old key format. Health lost during the person's
   own turn contributes a negative learning signal; modest recovery has a
   smaller positive signal so passive healing is not an easy reward exploit.

Action ids live in a space of 6144 (`ACTION_ID_SPACE`). Ids below 5930 are
dispatched by id range in `actions/mod.rs` and gated by the band tables; ids
5930..=6143 are *registered* actions that carry their own definition.

## The world view

The map in `apps/web/src/game/render/` runs on the [xipjs](https://github.com/1homsi/xip)
engine (WebGL2). `WorldView.tsx` mounts one `<Game mode="onDemand">`: the engine sleeps until a
layer asks for a frame, so a paused world costs nothing. Inside its `<World>` the map is a stack of
layers, bottom to top (z is the engine's `zIndex`):

| z | What | Lives in | Fed by |
|---|---|---|---|
| 0 | ground: one `TileLayer` tile per grid cell, tinted per tile | `terrain-tiles/` | `CfWorld` |
| 2.2 | roads and bridges, joined to their neighbours: the village roads the simulation sends and the trade routes, planned over the land on the client (`trade-paths.ts`: round water, rock and buildings, onto existing roads), in a track, cobbles or asphalt by era | `cf/roads/` | `CfWorld` registry |
| 2 to 4.5 | ground decor, shore banks and reeds, mountains, trees (and their wind) | `cf/vegetation/`, `cf/ground/` | `CfWorld` registry |
| 5 | day/night, season and weather tint (translucent quads: darkens the land, not what stands on it) | `cf/overlays/` | overlay renderer |
| 5.2 to 5.6 | shore foam, food and mineral patches, settlement marks | `cf/ground/` | `CfWorld` registry |
| 6, 10 | rain and snow; the heat map (one nearest-sampled sprite, 1 px per tile) | `cf/overlays/` | overlay renderer |
| 11 to 15 | territory borders, storm clouds, water glints (close zoom), cars and closed-road barriers on the trade roads, rails and trains, farms | `cf/overlays/`, `cf/landuse/` | |
| 18 to 20 | fires, huts, buildings (and a hidden layer of footprints for picking) | `cf/buildings/` | `CfWorld` registry |
| 25 | caravans, walking their route's planned road | `cf/overlays/` | |
| 29 to 31 | animals | `cf/animals/` | 60 Hz sprite clock |
| 39 to 41.5 | people: shadows and rings, bodies and boats, crowns and bars, thought bubbles | `cf/people/` | 60 Hz sprite clock |
| 45 | names, thoughts, work poses and prayer glyphs above the people | `cf/people/people-labels.ts` | overlay renderer |
| 50, 60 | battles, wards, festivals, smog, beacons; settlement names, prayers, world moments, grid | `cf/overlays/` | overlay renderer |

`cf/CfWorld.tsx` owns the terrain and every "static world" driver. A driver is a small class with
`update(frame)`; `CfRegistry` runs them at 30 Hz on the current world and each rewrites only what
changed (the terrain revision from `TerrainWatch`, the wire frame id, the camera window). Sprites
are baked once into atlas pages (`cf/atlas/cell-atlas.ts`) using the same canvas painters the old
renderer used (`building-draw/`, `decorations.ts`, `plantings.ts` ...), so the art has one source.
`cf/overlays/CfOverlays.tsx` runs `CfOverlayRenderer`: weather, heat, effects and labels are written
through `SpriteRecorder`, a stand-in `CanvasRenderingContext2D` that turns `fillRect`, arcs, lines,
gradients and text into sprites of a shape atlas and a glyph atlas, so painters such as
`battles.ts` or `wards.ts` still draw with canvas calls but the GPU draws the result.

People and animals are written from typed arrays by `cf/people/people-sprites.ts` and
`cf/animals/animal-sprites.ts`: `rebuild` when a simulation frame or the UI changes (about 10 Hz),
`animate` every display frame for interpolation, walk frame and depth sort. Everything stops when
the simulation pauses (`render-timing.ts` `isSettled`).

Depth: buildings, huts and trees keep their own layers under the walkers, so by layer order alone a person
would be drawn over every roof and treetop. `cf/depth/occluders.ts` fixes that at close zoom: each of those
layers registers as an occluder, and the people and animal body layers (already sorted by y) draw a second
copy of every occluder inside themselves, keyed by the line where it meets the ground. Someone north of
that line is covered; someone south of it is drawn after the copy and stays in front. The copies reuse the
source layer's atlas pages in reserved slots of the walker layer, carry id -1 so picking ignores them, and
are dropped at overview zoom, where people are dots. Flying animals sort above everything.

Input and picking: `cf/input/CfMapCameraController.tsx` wires xipjs's `useCameraPanZoom` to
the map (clamping, fit, focus, follow, keyboard) and keeps `cameraStateRef` for the HUD.
`cf/input/map-click.ts` holds the click rules; a tap asks `cf/picking.ts` for the person under the
pointer (`SpriteLayer.pick` on the body layer), then the nearest person in reach, then the building
under it (the footprint layer: it opens the home of someone who lives there), then the ground rules. Room and home
interiors are `cf/scenes/CfRoomView.tsx`. "Save a picture of the world" reads the canvas in the
frame that drew it (`cf/capture.ts`).

The only other path is `world-view/CanvasWorldFallback.tsx`, used when the browser has no WebGL2
(or the context is lost): a 2D canvas painter in `draw-world.ts` and `layers/` for the ground,
buildings, animals and people, with `CanvasCameraController`. It is not kept at parity: no
weather, heat maps, effects or labels. `?renderer=canvas` forces it.

Dev builds expose `window.__thbCf` (the engine and the driver registry) and `window.__thbDev`
(UI store, camera focus, current world) for checking the map in a browser.

Performance is measured with `apps/web/bench` (see its README): a production build in headless Chrome with
the GPU, on two fixed saved worlds (seed 42 at tick 9000, and the same with 3,000 more people), at three zooms,
paused and playing. It reports frames delivered, main-thread busy time, JS per frame, GPU process time, GC,
heap and GPU memory, and writes CPU and allocation profiles mapped back to `src/`. The address `?bench` makes
the app publish `window.__thbBench` so the script can place the camera at an exact zoom.

## Where does my change go?

| I want to … | Start here |
|---|---|
| add an action | [ADDING_ACTIONS.md](ADDING_ACTIONS.md): one file in `actions/registered/` plus one line |
| change when actions are available | the band for that id in `actions/band_table.rs` / `base_bands.rs` |
| add an era | `sim/tribes/eras/<era>.rs` (an `EraSpec`) and the `Era` enum and the `LADDER` array (its length is part of the type) in `eras/mod.rs`; the compiler lists every `match` that needs the new variant |
| add a building kind | `BuildingKind` in `sim/settlements/buildings/` (`kind.rs` lists it; `profile.rs` has footprint, function and era, `costs.rs` the material bill), then its sprite in `apps/web/src/game/render/building-sprites.ts` / `buildings2d.ts` |
| add a tile | `Tile` in `world/tiles.rs` (`from_i8`, `walkable`), grid rules in `world/grid`, palette in the web renderer |
| add a discovery or technology | `sim/knowledge/tech_tree/` (a node goes in the table module for its era span; table order feeds the discovery rolls), `tech_progress.rs`; era specs list the discoveries that open an era |
| add a world event or disaster | `sim/nature/world_events/` (weather, disasters, evolution, the event log); one that should be foretold is an `OmenKind` in `sim/nature/omens.rs`, struck or averted in `sim/omens.rs`; player-triggered ones in `sim/command/` |
| add a god power | `sim/command/` (`blessings`, `disasters`, `creation`, `tribes`), a price in `sim/divine/favours.rs` if it should cost faith, then the toolbar in `apps/web/src/ui/toolbar` |
| add a server route | `apps/server/src/routes.rs`, wired in `router.rs` |
| add a UI panel or modal | `apps/web/src/ui/panels` or `ui/modals`; lazy-load rarely used ones |
| draw something new on the map | a sprite layer or driver under `apps/web/src/game/render/cf/` (see [The world view](#the-world-view)), registered in `CfWorld`; the 2D fallback in `render/layers/` only draws the ground, buildings, animals and people |
| change what is saved | the `serialize` and `persistence` modules in `sim/storage/`; bump `SAVE_SCHEMA_VERSION` if old saves need migrating (unknown fields are ignored on load) |

## Rules that keep a world reproducible

The same seed must give the same world, on every machine and across native and
WebAssembly builds.

- Use the simulation's seeded RNG, in a fixed order. Adding or removing a draw
  changes everything after it.
- Do not depend on `HashMap`/`HashSet` iteration order unless the hasher is the
  fixed `FxHasher` the code already uses and the order cannot reach the result.
- Floats are compared and accumulated in a fixed order; do not "simplify"
  arithmetic in a way that changes rounding.
- No wall-clock time, threads or global mutable state in the simulation
  (thread-local scratch buffers that are cleared between uses are fine).

## Code conventions

- Big types are split into folders of small modules: a `mod.rs` that declares
  children and re-exports, children that `use super::*;` and expose items as
  `pub(super)`. Keep files under roughly 600 lines; split by responsibility, not
  by size.
- A new gameplay system is a module under the feature folder it belongs to, not
  a new section in a large file.
- Tests live next to the code (`tests.rs` or a `tests` module). A test that must
  run a long simulation should be deterministic and short; the CI suite runs in
  release mode.
