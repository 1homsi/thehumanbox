//! A raced call covers many ticks: what runs on a beat must run as often as it does a tick at a time.

use super::*;
use crate::organism::skills::Skill;
use crate::sim::beat::set_span;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::settlements::town::Town;
use crate::sim::tribes::government::{Government, GovernmentKind};
use crate::sim::tribes::nations::Nation;
use crate::sim::war::relations::MemoryKind;
use crate::sim::war::warfare::{Treaty, TreatyKind};

const STRIDE: u64 = 256;
const STRETCH: u64 = 47 * STRIDE;
const STARTS: [u64; 4] = [1_500, 1_537, 2_048, 3_001];

fn world() -> Simulation {
    let mut sim = Simulation::new(43);
    sim.organisms.truncate(24);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        let (lineage, x) = [("hill", 70.0), ("ford", 90.0)][i / 12];
        o.alive = true;
        o.age = o.max_age / 3;
        o.lineage_id = lineage.into();
        (o.x, o.y) = (x + (i % 3) as f32, 50.0);
        (o.home_x, o.home_y) = (o.x, o.y);
    }
    *sim.settlements.towns_mut() = [(1, "hill", 70), (2, "ford", 90)]
        .map(|(id, lineage, x)| Town {
            id,
            lineage: lineage.into(),
            center: [x, 50],
            ..Default::default()
        })
        .into();
    sim.settlements.buildings_mut().clear();
    sim.war.clear_battles();
    sim.war.clear_treaties();
    sim.transport.reset_roads();
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim
}

fn treaty(kind: TreatyKind) -> Treaty {
    Treaty {
        lineage_a: "hill".into(),
        lineage_b: "ford".into(),
        kind,
        signed_tick: 0,
        expires_tick: u64::MAX,
    }
}

fn fired(probe: fn(&mut Simulation) -> u64, start: u64, stride: u64) -> u64 {
    let mut sim = world();
    set_span(stride);
    let mut fired = 0;
    for call in 1..=STRETCH / stride {
        sim.tick_count = start + call * stride;
        fired += probe(&mut sim);
    }
    set_span(1);
    fired
}

fn war_weariness(sim: &mut Simulation) -> u64 {
    sim.war
        .staged_weariness()
        .entry("hill".into())
        .or_default()
        .weariness = 1.0;
    sim.tick_war_weariness();
    u64::from(sim.war_weariness("hill") < 1.0)
}

fn game_wariness(sim: &mut Simulation) -> u64 {
    sim.wildlife.set_wariness((0, 0), 1.0);
    sim.tick_game_wariness();
    u64::from(sim.game_wariness(0.0, 0.0) < 1.0)
}

fn relations(sim: &mut Simulation) -> u64 {
    sim.war.scenario().relations = Default::default();
    sim.remember("hill", "ford", MemoryKind::Raid, -0.3);
    let before = sim
        .war
        .diplomacy()
        .relations
        .weight("hill", "ford", MemoryKind::Raid);
    sim.tick_relations();
    u64::from(
        sim.war
            .diplomacy()
            .relations
            .weight("hill", "ford", MemoryKind::Raid)
            != before,
    )
}

fn tribe_crafts(sim: &mut Simulation) -> u64 {
    sim.people.recount_crafts();
    sim.organisms[0].skills.set(Skill::Fishing, 0.5);
    sim.tick_tribe_crafts();
    u64::from(sim.people.crafts_counted())
}

fn land_memory(sim: &mut Simulation) -> u64 {
    sim.nature.set_smoke(vec![]);
    sim.farming.land_mut().warming = 200;
    sim.tick_land_memory();
    u64::from(200 - sim.farming.land().warming)
}

fn winter_memory(sim: &mut Simulation) -> u64 {
    sim.tribes
        .seed_winters()
        .entry("hill".into())
        .or_default()
        .strength = 1.0;
    sim.tick_winter_memories();
    u64::from(sim.winter_memory("hill") < 1.0)
}

fn supply(sim: &mut Simulation) -> u64 {
    let towns = sim.settlements.towns_mut();
    let town = &mut towns[0];
    (town.short, town.spare) = (7, 7);
    sim.economy.clear_caravans();
    sim.tick_supply();
    u64::from((sim.settlements.towns()[0].short, sim.settlements.towns()[0].spare) != (7, 7))
}

fn relief(sim: &mut Simulation) -> u64 {
    sim.war.replace_treaties(vec![treaty(TreatyKind::Alliance)]);
    sim.economy.clear_caravans();
    for o in &mut sim.organisms {
        let (food, energy) = if o.lineage_id == "hill" {
            (0, 0.1)
        } else {
            (9, 0.9)
        };
        o.belongings.set_food(food);
        o.energy = energy;
    }
    let before = sim.war.diplomacy().stats.relief_shipments;
    sim.tick_relief();
    u64::from(sim.war.diplomacy().stats.relief_shipments - before)
}

fn tribute(sim: &mut Simulation) -> u64 {
    sim.war.replace_treaties(vec![treaty(TreatyKind::Vassalage)]);
    sim.economy.clear_caravans();
    for o in &mut sim.organisms {
        o.energy = 0.9;
        o.belongings.set_food(8);
    }
    let before = sim.war.diplomacy().stats.tribute_shipments;
    sim.tick_relief();
    u64::from(sim.war.diplomacy().stats.tribute_shipments - before)
}

fn nation(members: Vec<String>) -> Nation {
    Nation {
        id: 1,
        name: "Ovarra".into(),
        capital: 1,
        ruler: "hill".into(),
        members,
        colour: 0,
        founded_tick: 0,
        cohesion: 1.0,
        sovereign: None,
    }
}

fn nations(sim: &mut Simulation) -> u64 {
    sim.tribes.seed_crowns().replace_nations(vec![nation(Vec::new())]);
    let before = sim.war.diplomacy().stats.nations_dissolved;
    sim.tick_nations();
    u64::from(sim.war.diplomacy().stats.nations_dissolved - before)
}

fn rulers(sim: &mut Simulation) -> u64 {
    let mut g = Government::new("hill".into(), GovernmentKind::Monarchy, 0);
    g.leader_id = Some(sim.organisms[0].id.to_string());
    sim.tribes.establish("hill".into(), g);
    sim.tribes
        .seed_crowns()
        .replace_nations(vec![nation(vec!["hill".into()])]);
    sim.tick_rulers();
    u64::from(sim.tribes.crowns().nations()[0].sovereign.is_some())
}

#[test]
fn a_raced_world_runs_each_daily_and_yearly_pass_as_often_as_a_walked_one() {
    type Probe = (&'static str, fn(&mut Simulation) -> u64, u64);
    let probes: [Probe; 11] = [
        ("war weariness", war_weariness, 600),
        ("game wariness", game_wariness, 600),
        ("relations", relations, 600),
        ("tribe crafts", tribe_crafts, 600),
        ("land memory", land_memory, 600),
        ("winter memory", winter_memory, 4 * SEASON_LENGTH),
        ("supply", supply, 600),
        ("relief", relief, 300),
        ("tribute", tribute, 1200),
        ("nations", nations, 1200),
        ("rulers", rulers, 1200),
    ];
    for (name, probe, period) in probes {
        for start in STARTS {
            let walked = fired(probe, start, 1);
            assert!(
                (STRETCH / period..=STRETCH / period + 1).contains(&walked),
                "{name} ran {walked} times from {start}"
            );
            assert_eq!(fired(probe, start, STRIDE), walked, "{name} from {start}");
        }
    }
}

#[test]
fn a_stride_of_several_days_fades_by_each_of_them() {
    let mut sim = world();
    sim.war
        .staged_weariness()
        .entry("hill".into())
        .or_default()
        .weariness = 1.0;
    sim.wildlife.set_wariness((0, 0), 1.0);
    sim.farming.land_mut().warming = 200;
    sim.nature.set_smoke(vec![]);
    set_span(5 * DAY_LENGTH);
    sim.tick_count = 20 * DAY_LENGTH;
    sim.tick_war_weariness();
    sim.tick_game_wariness();
    sim.tick_land_memory();
    set_span(1);
    assert!((sim.war_weariness("hill") - 0.95).abs() < 1e-5);
    assert!((sim.game_wariness(0.0, 0.0) - 0.8).abs() < 1e-5);
    assert_eq!(sim.farming.land().warming, 195);
}

#[test]
fn a_raced_year_tells_of_every_day_and_season() {
    let mut sim = Simulation::new(42);
    sim.tick_n(301);
    sim.pace.set_stride(STRIDE);
    let (mut days, mut seasons) = (Vec::new(), 0);
    while sim.tick_count < 301 + 4 * SEASON_LENGTH {
        // The log makes room by dropping everyday lines, so read each call from an empty one.
        sim.events.clear();
        sim.tick();
        for e in &sim.events {
            if let Some(day) = e.detail.strip_prefix("day ").filter(|_| e.etype == "daily") {
                days.push(day.split(' ').next().unwrap().parse::<u64>().unwrap());
            }
            seasons += u32::from(e.etype == "season");
        }
    }
    assert_eq!(seasons, 4);
    assert_eq!(days, (1..(sim.tick_count + 1) / DAY_LENGTH).collect::<Vec<_>>());
}

#[test]
fn a_raced_call_wears_structures_down_by_every_tick_it_covers() {
    let worn = |stride: u64| {
        let mut sim = Simulation::new(42);
        sim.organisms.clear();
        sim.wildlife.clear_animals();
        let (x, y) = (100, 100);
        flatten_test_area(&mut sim, x, y);
        sim.grid.structure[WorldGrid::idx(x, y)] = 0.5;
        sim.settlements.active_structure_tiles_mut().insert((x, y));
        sim.nature.weather_mut().wet_until = 10_000;
        sim.pace.set_stride(stride);
        for _ in 0..STRIDE / stride {
            sim.tick();
        }
        0.5 - sim.grid.structure[WorldGrid::idx(x, y)]
    };
    let (walked, raced) = (worn(1), worn(STRIDE));
    assert!((raced - 0.0064).abs() < 1e-4, "{raced}");
    assert!((walked - raced).abs() < 1e-4, "{walked} against {raced}");
}

/// The strongest shelter by a home after `turns` of 512 ticks. Each turn someone there comes by an armful
/// ten tiles off, unless the home stands `empty`.
fn shelter_after(stride: u64, turns: u64, start: f32, empty: bool) -> f32 {
    // One person's walk home varies a lot from seed to seed (0.4 to 0.8 of a shelter); this one is typical.
    let mut sim = Simulation::new(1);
    sim.organisms.truncate(1);
    sim.wildlife.clear_animals();
    sim.settlements.buildings_mut().clear();
    sim.settlements.active_structure_tiles_mut().clear();
    sim.grid.structure.fill(0.0);
    let (x, y) = (100, 100);
    flatten_test_area(&mut sim, x, y);
    if start > 0.0 {
        sim.grid.structure[WorldGrid::idx(x, y)] = start;
        sim.settlements.active_structure_tiles_mut().insert((x, y));
    }
    if empty {
        sim.organisms.clear();
    }
    sim.nature.weather_mut().wet_until = 100_000;
    (sim.tick_count, sim.population_limit) = (1536, 1);
    sim.settlements.towns_mut().clear();
    sim.tribes.seed_homes().clear();
    sim.pace.set_stride(stride);
    // A calm town walked slowly packs once in eight ticks: keep the slow one awake.
    sim.pace.set_lod(stride > 1);
    for _ in 0..turns {
        if let Some(o) = sim.organisms.first_mut() {
            (o.x, o.y) = (110.0, 100.0);
            o.belongings.set_load(250);
            o.belongings.set_load_type(1);
            (o.intent, o.journey, o.wander_target) = (None, None, None);
        }
        for _ in 0..512 / stride {
            if let Some(o) = sim.organisms.first_mut() {
                (o.home_x, o.home_y, o.age) = (100.0, 100.0, o.max_age / 3);
                (o.energy, o.hydration, o.health) = (1.0, 1.0, 1.0);
            }
            sim.tick();
        }
    }
    let near = |d| (-2..=2).map(move |e| (x + d, y + e));
    (-2..=2)
        .flat_map(near)
        .map(|(x, y)| sim.grid.structure_at(x, y))
        .fold(0.0, f32::max)
}

#[test]
fn a_lived_in_shelter_is_built_and_kept_up_as_well_raced_as_walked() {
    for (turns, start) in [(1, 0.0), (1, 0.4), (4, 0.0)] {
        let (walked, raced) = (
            shelter_after(1, turns, start, false),
            shelter_after(STRIDE, turns, start, false),
        );
        assert!(
            (walked - raced).abs() < 0.2 && walked.min(raced) > 0.6,
            "{turns} turns from {start}: walked {walked}, raced {raced}"
        );
    }
}

/// Someone with an armful of `ticks` ten tiles from home, with a pond in between that adds nine steps.
fn carrier_past_a_pond(ticks: u32) -> Simulation {
    let mut sim = Simulation::new(42);
    sim.organisms.truncate(1);
    sim.grid.structure.fill(0.0);
    flatten_test_area(&mut sim, 100, 100);
    for y in 100..=109 {
        sim.grid.set(109, y, Tile::Water);
    }
    let o = &mut sim.organisms[0];
    (o.x, o.y, o.home_x, o.home_y) = (110.0, 109.0, 100.0, 100.0);
    o.belongings.set_load(ticks);
    o.belongings.set_load_type(1);
    o.knowledge.discoveries_mut().clear();
    sim
}

#[test]
fn every_step_of_the_walk_home_comes_off_the_armful() {
    let mut sim = carrier_past_a_pond(250);
    let steps = sim.walk_within_call(0, (100, 100), 250);
    assert!(steps >= 17, "round the pond in {steps}");
    let mut sim = carrier_past_a_pond(steps as u32 + 10);
    sim.use_up_armful(0, false);
    let packed: f32 = sim.grid.structure.iter().sum();
    assert!(
        (packed - 0.035).abs() < 1e-3,
        "ten ticks of packing, not {packed}"
    );
    assert_eq!(sim.organisms[0].belongings.load(), 0);
}

#[test]
fn someone_who_fled_with_an_armful_is_not_walked_back() {
    let mut sim = carrier_past_a_pond(250);
    sim.use_up_armful(0, true);
    let o = &sim.organisms[0];
    assert_eq!((o.x, o.y, o.belongings.load()), (110.0, 109.0, 0));
}

#[test]
fn an_armful_is_not_carried_home_into_a_flood() {
    let mut sim = carrier_past_a_pond(250);
    for y in 90..=112 {
        for x in 98..=107 {
            sim.grid.set(x, y, Tile::Flooded);
        }
    }
    sim.use_up_armful(0, false);
    let o = &sim.organisms[0];
    let here = sim.grid.get(o.x as i32, o.y as i32);
    assert!(
        o.x < 110.0 && here != Tile::Flooded,
        "{here:?} at {},{}",
        o.x,
        o.y
    );
    // Someone the water already stands around can still wade towards home.
    (sim.organisms[0].x, sim.organisms[0].y) = (105.0, 100.0);
    assert!(sim.walk_within_call(0, (100, 100), 3) > 0);
}

#[test]
fn a_raced_carrier_who_backs_away_from_fire_is_not_walked_past_it() {
    let mut sim = carrier_past_a_pond(250);
    flatten_test_area(&mut sim, 100, 100);
    sim.wildlife.clear_animals();
    sim.settlements.buildings_mut().clear();
    sim.nature.weather_mut().wet_until = 100_000;
    (sim.tick_count, sim.population_limit) = (1280, 1);
    sim.pace.set_stride(STRIDE);
    for y in 99..=101 {
        sim.grid.set(107, y, Tile::Fire);
    }
    let o = &mut sim.organisms[0];
    (o.x, o.y, o.age) = (108.0, 100.0, o.max_age / 3);
    (o.energy, o.hydration, o.health) = (1.0, 1.0, 1.0);
    (o.intent, o.journey, o.wander_target) = (None, None, None);
    sim.tick();
    assert!(!sim.is_night(), "by night a fire is for warmth");
    let o = &sim.organisms[0];
    assert!(o.alive && o.x >= 108.0, "back at {} after \"{}\"", o.x, o.thought);
}

#[test]
fn the_last_of_an_armful_at_a_solid_shelter_goes_to_the_woodpile() {
    for ticks in [1, 2] {
        let mut sim = carrier_past_a_pond(ticks);
        sim.grid.structure[WorldGrid::idx(100, 100)] = 1.0;
        let o = &mut sim.organisms[0];
        (o.x, o.y) = (100.0, 100.0);
        o.belongings.set_wood(0);
        sim.use_up_armful(0, false);
        assert_eq!(sim.organisms[0].belongings.wood(), 1, "{ticks} left");
    }
}

#[test]
fn an_abandoned_shelter_wears_down_as_fast_raced_as_walked() {
    let (walked, raced) = (
        shelter_after(1, 16, 0.9, true),
        shelter_after(STRIDE, 16, 0.9, true),
    );
    assert!((walked - 0.695).abs() < 2e-3, "{walked}");
    assert!((walked - raced).abs() < 2e-3, "walked {walked}, raced {raced}");
}
