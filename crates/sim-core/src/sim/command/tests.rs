use crate::math::DetMath;
use crate::sim::simulation::Simulation;
use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
use crate::world::tiles::{Biome, Tile};

pub(crate) fn grass_world(sim: &mut Simulation, biome: Option<Biome>) {
    for x in 0..WIDTH as i32 {
        for y in 0..HEIGHT as i32 {
            sim.grid.set(x, y, Tile::Grass);
            if let Some(biome) = biome {
                sim.grid.biome[WorldGrid::idx(x, y)] = biome as u8;
            }
        }
    }
}

struct ZeroRng;

impl rand::TryRng for ZeroRng {
    type Error = core::convert::Infallible;

    fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
        Ok(0)
    }

    fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
        Ok(0)
    }

    fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
        dst.fill(0);
        Ok(())
    }
}

fn alive(sim: &Simulation) -> usize {
    sim.organisms.iter().filter(|o| o.alive).count()
}

#[test]
fn spawned_tribe_shares_one_generated_lineage() {
    let mut sim = Simulation::new(1);
    let before = sim.organisms.len();
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100.0,"y":100.0,"count":5}"#));

    let lineages: crate::hashing::FxHashSet<&str> = sim.organisms[before..]
        .iter()
        .map(|organism| organism.lineage_id.as_str())
        .collect();
    assert_eq!(lineages.len(), 1);
}

#[test]
fn sandbox_spawn_cannot_consume_a_pending_birth_slot() {
    let mut sim = Simulation::new(4);
    sim.set_population_limit(120);
    let mother_id = sim.organisms[1].id;
    sim.organisms[1].pregnant = true;
    sim.organisms[0].alive = false;
    sim.organisms[0].age = 0;
    sim.organisms[0].parent_id = mother_id.to_string();
    sim.organisms[0].father_id = Some("father".to_string());
    let alive_before = alive(&sim);

    assert_eq!(
        crate::sim::people::growth::population_slots_used(&sim.organisms),
        120
    );
    // Players can keep adding people past the natural limit, and the
    // pending birth keeps its slot.
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100.0,"y":100.0,"count":1}"#));
    assert_eq!(alive(&sim), alive_before + 1);
    assert!(sim.organisms[1].pregnant, "the pending birth is untouched");
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":100.0,"y":100.0,"count":50}"#));
    assert_eq!(
        crate::sim::people::growth::population_slots_used(&sim.organisms),
        171
    );
}

#[test]
fn smite_and_heal_report_whether_anyone_was_in_range() {
    let mut sim = Simulation::new(1);
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    let (x, y) = (sim.organisms[target].x, sim.organisms[target].y);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        if i != target {
            o.alive = false;
        }
    }

    let far = format!(
        r#"{{"cmd":"heal","x":{},"y":{},"radius":2.0}}"#,
        x + 50.0,
        y + 50.0
    );
    assert!(!sim.apply_command_json(&far));
    let near = format!(r#"{{"cmd":"heal","x":{x},"y":{y},"radius":2.0}}"#);
    assert!(sim.apply_command_json(&near));

    let miss = format!(
        r#"{{"cmd":"smite","x":{},"y":{},"radius":2.0}}"#,
        x + 50.0,
        y + 50.0
    );
    assert!(!sim.apply_command_json(&miss));
    assert!(sim.organisms[target].alive);
    let hit = format!(r#"{{"cmd":"smite","x":{x},"y":{y},"radius":2.0}}"#);
    assert!(sim.apply_command_json(&hit));
    assert!(sim.organisms[target].health < 0.0);
    let (deaths, combat) = (sim.history.deaths_disaster, sim.history.deaths_combat);
    sim.tick();
    assert!(!sim.organisms[target].alive, "dies through the normal death path");
    assert_eq!(
        sim.history.deaths_disaster,
        deaths + 1,
        "and is counted as the gods' lightning"
    );
    assert_eq!(sim.history.deaths_combat, combat, "not as combat");
}

#[test]
fn poison_infects_only_people_in_range() {
    let mut sim = Simulation::new(1);
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    let (x, y) = (sim.organisms[target].x, sim.organisms[target].y);
    sim.organisms[target].sickness.set_infection(0.0);

    let miss = format!(
        r#"{{"cmd":"poison","x":{},"y":{},"radius":0.5}}"#,
        x + 90.0,
        y + 90.0
    );
    let reached_far = sim
        .organisms
        .iter()
        .any(|o| o.alive && (o.x - x - 90.0).det_hypot(o.y - y - 90.0) <= 0.5);
    assert_eq!(sim.apply_command_json(&miss), reached_far);

    let hit = format!(r#"{{"cmd":"poison","x":{x},"y":{y},"radius":0.5}}"#);
    assert!(sim.apply_command_json(&hit));
    assert!(sim.organisms[target].sickness.infection() >= 0.85);
}

#[test]
fn meteor_kills_in_range_and_leaves_a_burning_crater() {
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(1);
    let (cx, cy) = (100, 100);
    for dx in -8..=8 {
        for dy in -8..=8 {
            sim.grid.set(cx + dx, cy + dy, Tile::Grass);
        }
    }
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    sim.organisms[target].x = cx as f32 + 1.0;
    sim.organisms[target].y = cy as f32;
    assert!(sim.apply_command_json(&format!(r#"{{"cmd":"meteor","x":{cx},"y":{cy},"radius":4}}"#)));
    assert!(sim.organisms[target].health < 0.0);
    assert_eq!(sim.grid.get(cx, cy), Tile::Rock);
    assert_eq!(sim.grid.get(cx + 3, cy), Tile::Ash);
    assert_eq!(sim.grid.get(cx + 5, cy), Tile::Fire);
    assert_eq!(sim.grid.get(cx + 8, cy), Tile::Grass);
    assert!(!sim.apply_command_json(r#"{"cmd":"meteor","x":-50,"y":-50,"radius":4}"#));
}

#[test]
fn guiding_a_lineage_to_explore_sends_adults_on_one_shared_journey() {
    let mut sim = Simulation::new(3);
    let lineage = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .map(|o| o.lineage_id)
        .expect("a living lineage");
    for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
        o.age = 1000;
    }
    let cmd =
        format!(r#"{{"cmd":"guide","lineage":"{lineage}","strategy":"explore","duration_ticks":1200}}"#);
    assert!(sim.apply_command_json(&cmd));
    let targets: crate::hashing::FxHashSet<(i32, i32)> = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage && o.age >= 700)
        .filter_map(|o| o.journey.as_ref().map(|j| j.target))
        .collect();
    let travellers = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == lineage && o.journey.is_some())
        .count();
    assert!(travellers > 0, "someone set out");
    assert_eq!(targets.len(), 1, "adults share one destination");
}

#[test]
fn smite_strikes_the_nearest_animal_when_no_one_is_closer() {
    let mut sim = Simulation::new(1);
    for o in sim.organisms.iter_mut() {
        o.x = 10.0;
        o.y = 10.0;
    }
    assert!(sim.apply_command_json(r#"{"cmd":"spawn_animal","x":150.0,"y":150.0,"kind":"deer"}"#));
    let deer = sim.wildlife.animals().len() - 1;
    sim.wildlife.animals_mut()[deer].x = 150.0;
    sim.wildlife.animals_mut()[deer].y = 150.0;
    assert!(sim.apply_command_json(r#"{"cmd":"smite","x":150.0,"y":150.0,"radius":3.0}"#));
    assert!(!sim.wildlife.animals()[deer].alive);
}

#[test]
fn a_spawned_tribe_gets_a_name() {
    let mut sim = Simulation::new(1);
    let before = sim.organisms.len();
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":300.0,"y":200.0,"count":5}"#));
    let lid = sim.organisms[before].lineage_id;
    assert!(sim
        .tribes
        .names()
        .get(lid.as_str())
        .is_some_and(|n| !n.is_empty()));
}

#[test]
fn one_new_person_joins_the_nearest_tribe() {
    let mut sim = Simulation::new(1);
    let host = sim.organisms.iter().position(|o| o.alive).unwrap();
    let (x, y) = (sim.organisms[host].x, sim.organisms[host].y);
    let lineage = sim.organisms[host].lineage_id;
    let before = sim.organisms.len();
    let cmd = format!(r#"{{"cmd":"spawn","x":{x},"y":{y},"count":1}}"#);
    assert!(sim.apply_command_json(&cmd));
    assert_eq!(sim.organisms.len(), before + 1);
    assert_eq!(sim.organisms[before].lineage_id, lineage);
}

#[test]
fn bless_and_inspire_change_people_in_range() {
    let mut sim = Simulation::new(1);
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    let (x, y) = (sim.organisms[target].x, sim.organisms[target].y);
    sim.organisms[target].health = 0.3;
    sim.organisms[target].hope = 0.1;
    assert!(sim.apply_command_json(&format!(r#"{{"cmd":"bless","x":{x},"y":{y},"radius":1.0}}"#)));
    assert_eq!(sim.organisms[target].health, 1.0);
    assert!(sim.organisms[target].hope > 0.4);

    let known = sim.organisms[target].knowledge.discoveries().len();
    let literacy = sim.organisms[target].knowledge.literacy();
    assert!(sim.apply_command_json(&format!(r#"{{"cmd":"inspire","x":{x},"y":{y},"radius":1.0}}"#)));
    assert!(sim.organisms[target].knowledge.literacy() > literacy);
    assert_eq!(sim.organisms[target].knowledge.discoveries().len(), known + 1);
}

#[test]
fn earthquake_cracks_land_and_hurts_people() {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(1);
    for dx in -6..=6 {
        for dy in -6..=6 {
            sim.grid.set(100 + dx, 100 + dy, Tile::Grass);
        }
    }
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    sim.organisms[target].x = 100.0;
    sim.organisms[target].y = 100.0;
    sim.organisms[target].health = 1.0;
    assert!(sim.apply_command_json(r#"{"cmd":"earthquake","x":100,"y":100,"radius":5}"#));
    assert!(sim.organisms[target].health < 0.5);
    let cracked = (-5..=5)
        .flat_map(|dx| (-5..=5).map(move |dy| (dx, dy)))
        .filter(|&(dx, dy)| sim.grid.get(100 + dx, 100 + dy) != Tile::Grass)
        .count();
    assert!(cracked > 5, "the ground cracked ({cracked} tiles)");
}

#[test]
fn war_and_peace_set_attitudes_between_the_nearest_tribes() {
    let mut sim = Simulation::new(1);
    let a = sim.organisms[0].lineage_id;
    let other = sim
        .organisms
        .iter()
        .position(|o| o.alive && o.lineage_id != a)
        .unwrap();
    let b = sim.organisms[other].lineage_id;
    for o in sim.organisms.iter_mut() {
        if o.lineage_id == a || o.lineage_id == b {
            o.x = 50.0;
            o.y = 50.0;
        } else {
            o.x = 300.0;
            o.y = 200.0;
        }
    }
    assert!(sim.apply_command_json(r#"{"cmd":"war","x":50.0,"y":50.0}"#));
    assert_eq!(
        sim.organisms[0].conflict.attitudes().get(b.as_str()).copied(),
        Some(-1.0)
    );
    assert!(sim.apply_command_json(r#"{"cmd":"peace","x":50.0,"y":50.0}"#));
    assert_eq!(
        sim.organisms[other].conflict.attitudes().get(a.as_str()).copied(),
        Some(1.0)
    );
}

/// Two crowds of eight, side by side at (50, 50), with everyone else far away. Returns their tribes.
fn two_tribes(sim: &mut Simulation) -> (String, String) {
    for o in sim.organisms.iter_mut() {
        o.alive = false;
    }
    for (lid, x) in [("oak", 48.0), ("ash", 54.0)] {
        let spawn = format!(r#"{{"cmd":"spawn","x":{x},"y":50.0,"count":8,"lineage":"{lid}"}}"#);
        assert!(sim.apply_command_json(&spawn));
    }
    ("oak".to_string(), "ash".to_string())
}

#[test]
fn war_declares_one_and_peace_ends_it() {
    let mut sim = Simulation::new(1);
    let (a, b) = two_tribes(&mut sim);
    let active = |sim: &Simulation| sim.war.diplomacy().wars.iter().filter(|w| w.active()).count();
    assert!(sim.apply_command_json(r#"{"cmd":"war","x":48.0,"y":50.0}"#));
    assert_eq!(active(&sim), 1);
    // Asking again does not start a second one.
    assert!(sim.apply_command_json(r#"{"cmd":"war","x":48.0,"y":50.0}"#));
    assert_eq!(active(&sim), 1);
    // A third tribe stands nearer to the first than its enemy does: the war is still the one that ends.
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":44.0,"y":50.0,"count":8,"lineage":"elm"}"#));
    assert!(sim.apply_command_json(r#"{"cmd":"peace","x":48.0,"y":50.0}"#));
    assert_eq!(active(&sim), 0);
    let now = sim.tick_count;
    assert!(crate::sim::war::warfare::has_active_treaty(
        sim.war.treaties(),
        &a,
        &b,
        now
    ));
}

#[test]
fn war_can_name_a_foe_that_is_not_the_nearest() {
    let mut sim = Simulation::new(1);
    two_tribes(&mut sim);
    assert!(sim.apply_command_json(r#"{"cmd":"spawn","x":120.0,"y":50.0,"count":8,"lineage":"elm"}"#));
    assert!(sim.apply_command_json(r#"{"cmd":"war","x":48.0,"y":50.0,"foe":[120.0,50.0]}"#));
    let war = sim.war.diplomacy().wars.last().unwrap();
    assert!(war.between("oak", "elm"));
}

#[test]
fn blessing_and_healing_end_disease_for_good() {
    for cmd in ["heal", "bless"] {
        let mut sim = Simulation::new(1);
        let (x, y) = (sim.organisms[0].x, sim.organisms[0].y);
        sim.organisms[0].sickness.inflict("fever", 0);
        assert!(sim.apply_command_json(&format!(r#"{{"cmd":"{cmd}","x":{x},"y":{y},"radius":2}}"#)));
        assert!(!sim.organisms[0].sickness.has_disease(), "{cmd}");
    }
}

#[test]
fn polar_bears_hunt() {
    use crate::organism::animal::AnimalKind;
    assert!(AnimalKind::PolarBear.predator());
}

#[test]
fn every_animal_kind_can_be_spawned_by_name() {
    use crate::organism::animal::AnimalKind;
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(1);
    sim.grid.set(120, 90, Tile::Grass);
    sim.grid.set(121, 90, Tile::Water);
    for kind in AnimalKind::ALL {
        let cmd = format!(
            r#"{{"cmd":"spawn_animal","x":120.0,"y":90.0,"kind":"{}"}}"#,
            kind.name()
        );
        assert!(sim.apply_command_json(&cmd), "{}", kind.name());
        assert!(
            sim.wildlife.animals().last().unwrap().kind == kind,
            "{} spawned as itself",
            kind.name()
        );
    }
}

#[test]
fn bad_command_rejected() {
    let mut sim = Simulation::new(1);
    assert!(!sim.apply_command_json(r#"{"cmd":"definitely_not_a_command"}"#));
    assert!(!sim.apply_command_json("not even json"));
}

#[test]
fn spawn_animal_still_works_in_a_crowded_mature_world() {
    let mut sim = Simulation::new(1);
    sim.grid.set(80, 80, crate::world::tiles::Tile::Grass);
    while sim.wildlife.animals().iter().filter(|a| a.alive).count() < 700 {
        assert!(sim.apply_command_json(r#"{"cmd":"spawn_animal","x":80.0,"y":80.0,"kind":"deer"}"#));
    }
    assert!(sim.apply_command_json(r#"{"cmd":"spawn_animal","x":80.0,"y":80.0,"kind":"wolf"}"#));
}

#[test]
fn sandbox_can_place_shelter_and_campfire() {
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(1);
    sim.grid.set(100, 100, Tile::Fire);
    *sim.grid.fire_intensity_mut(100, 100) = 0.8;
    sim.physics.register_fire(100, 100);
    assert!(sim.apply_command_json(r#"{"cmd":"paint","x":100,"y":100,"tile":"hut","radius":0}"#));
    assert_eq!(sim.grid.get(100, 100), Tile::Hut);
    assert_eq!(sim.grid.fire_intensity(100, 100), 0.0);

    assert!(sim.apply_command_json(r#"{"cmd":"paint","x":102,"y":100,"tile":"campfire","radius":0}"#));
    assert_eq!(sim.grid.get(102, 100), Tile::Campfire);
    assert_eq!(sim.grid.fire_intensity(102, 100), 1.0);
}

#[test]
fn sandbox_ignite_registers_fire_with_physics() {
    use crate::world::tiles::Tile;

    let mut sim = Simulation::new(2);
    for dx in -1..=1 {
        for dy in -1..=1 {
            sim.grid.set(100 + dx, 100 + dy, Tile::Grass);
        }
    }
    assert!(sim.apply_command_json(r#"{"cmd":"ignite","x":100,"y":100,"radius":0}"#));
    assert_eq!(sim.grid.fire_intensity(100, 100), 1.0);

    sim.physics.tick(&mut sim.grid, &mut ZeroRng, 0, false);
    assert!(sim.grid.fire_intensity(100, 100) < 1.0);
    assert_eq!(sim.grid.get(101, 100), Tile::Fire);
}

#[test]
fn guide_accepts_only_living_lineages_allowed_strategies_and_bounded_duration() {
    let mut sim = Simulation::new(3);
    sim.tick_count = 500;
    let lineage = sim
        .organisms
        .iter()
        .find(|organism| organism.alive)
        .unwrap()
        .lineage_id;

    let guide =
        format!(r#"{{"cmd":"guide","lineage":"{lineage}","strategy":"explore","duration_ticks":600}}"#);
    let guided_index = sim
        .organisms
        .iter()
        .position(|organism| organism.alive && organism.lineage_id == lineage)
        .unwrap();
    let protected_index = sim
        .organisms
        .iter()
        .enumerate()
        .find(|(index, organism)| *index != guided_index && organism.alive && organism.lineage_id == lineage)
        .map(|(index, _)| index);
    if let Some(index) = protected_index {
        sim.organisms[index].directive = "flee".to_string();
        sim.organisms[index].directive_until = 550;
    }
    assert!(sim.apply_command_json(&guide));
    assert_eq!(
        sim.tribes.strategies().get(lineage.as_str()),
        Some(&("explore".to_string(), 1100))
    );
    let objective = sim.tribes.objectives().get(lineage.as_str()).unwrap();
    assert_eq!(objective.strategy, "explore");
    assert_eq!(objective.started_tick, 500);
    assert_eq!(objective.expires_tick, 1100);
    assert_eq!(objective.progress, 0);
    assert_eq!(objective.target, 300);
    assert_eq!(objective.completed_tick, None);
    assert_eq!(sim.organisms[guided_index].directive, "explore");
    assert_eq!(sim.organisms[guided_index].directive_until, 1100);
    if let Some(index) = protected_index {
        assert_eq!(sim.organisms[index].directive, "flee");
        assert_eq!(sim.organisms[index].directive_until, 550);
    }

    let alias =
        format!(r#"{{"cmd":"set_strategy","lineage":"{lineage}","strategy":"defend","duration":60}}"#);
    assert!(sim.apply_command_json(&alias));
    assert_eq!(
        sim.tribes.strategies().get(lineage.as_str()),
        Some(&("defend".to_string(), 560))
    );
    let objective = sim.tribes.objectives().get(lineage.as_str()).unwrap();
    assert_eq!(objective.strategy, "defend");
    assert_eq!(objective.started_tick, 500);
    assert_eq!(objective.expires_tick, 560);
    assert_eq!(objective.target, 30);
    assert_eq!(sim.tribes.campaigns().len(), 1);
    let redirected = sim.tribes.campaigns().back().unwrap();
    assert_eq!(redirected.lineage_id, lineage);
    assert_eq!(redirected.strategy, "explore");
    assert_eq!(redirected.outcome, "redirected");
    assert_eq!(sim.organisms[guided_index].directive, "defend");
    assert_eq!(sim.organisms[guided_index].directive_until, 560);
    if let Some(index) = protected_index {
        assert_eq!(sim.organisms[index].directive, "flee");
        assert_eq!(sim.organisms[index].directive_until, 550);
        sim.tick_count = 551;
        sim.refresh_lineage_guidance(index);
        assert_eq!(sim.organisms[index].directive, "defend");
        assert_eq!(sim.organisms[index].directive_until, 560);
    }

    for invalid in [
        format!(r#"{{"cmd":"guide","lineage":"{lineage}","strategy":"conquer","duration_ticks":600}}"#),
        format!(r#"{{"cmd":"guide","lineage":"{lineage}","strategy":"hunt","duration_ticks":59}}"#),
        r#"{"cmd":"guide","lineage":"missing","strategy":"hunt","duration_ticks":600}"#.to_string(),
    ] {
        assert!(!sim.apply_command_json(&invalid));
    }
}

/// A sim with one living adult standing on open grass at (100, 100).
fn sim_with_person_at_100() -> (Simulation, usize) {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(7);
    for dx in -10..=10 {
        for dy in -10..=10 {
            sim.grid.set(100 + dx, 100 + dy, Tile::Grass);
        }
    }
    let target = sim.organisms.iter().position(|o| o.alive).unwrap();
    let o = &mut sim.organisms[target];
    o.x = 100.0;
    o.y = 100.0;
    o.age = 2_000;
    o.health = 1.0;
    o.energy = 1.0;
    (sim, target)
}

#[test]
fn helpful_powers_heal_feed_arm_and_protect() {
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::world::tiles::Tile;
    let (mut sim, target) = sim_with_person_at_100();

    assert!(sim.apply_command_json(r#"{"cmd":"harvest","x":100.0,"y":100.0,"radius":5.0}"#));
    let food = (95..=105)
        .flat_map(|x| (95..=105).map(move |y| (x, y)))
        .filter(|&(x, y)| sim.grid.get(x, y) == Tile::Food)
        .count();
    assert!(food > 10, "harvest grew {food} food tiles");

    sim.organisms[target].sickness.set_infection(0.9);
    sim.organisms[target].sickness.inflict("plague", 0);
    assert!(sim.apply_command_json(r#"{"cmd":"cure","x":100.0,"y":100.0}"#));
    assert_eq!(sim.organisms[target].sickness.infection(), 0.0);
    assert!(!sim.organisms[target].sickness.has_disease());
    assert!(sim.organisms[target].sickness.immune_to("plague", sim.tick_count));

    assert!(sim.apply_command_json(r#"{"cmd":"arm","x":100.0,"y":100.0,"radius":1.0}"#));
    assert!(sim.organisms[target].knowledge.discoveries().contains("spear"));

    sim.organisms[target].belongings.set_food(0);
    assert!(sim.apply_command_json(r#"{"cmd":"bounty","x":100.0,"y":100.0,"radius":1.0}"#));
    assert!(sim.organisms[target].belongings.food() >= 5 && sim.organisms[target].belongings.wood() >= 5);

    sim.grid.set(102, 100, Tile::Fire);
    assert!(sim.apply_command_json(r#"{"cmd":"douse","x":100,"y":100,"radius":4}"#));
    assert_eq!(sim.grid.get(102, 100), Tile::Ash);

    let id = sim.wildlife.allocate_id();
    sim.wildlife
        .release(Animal::new(id, 103.0, 100.0, AnimalKind::Dragon));
    sim.wildlife
        .release(Animal::new(id + 1, 104.0, 100.0, AnimalKind::Deer));
    assert!(sim.apply_command_json(r#"{"cmd":"banish","x":100.0,"y":100.0,"radius":6.0}"#));
    assert!(!sim
        .wildlife
        .animals()
        .iter()
        .any(|a| a.alive && a.kind == AnimalKind::Dragon));
    assert!(sim
        .wildlife
        .animals()
        .iter()
        .any(|a| a.alive && a.kind == AnimalKind::Deer));
}

#[test]
fn harmful_powers_spoil_flood_freeze_and_hurt() {
    use crate::world::tiles::Tile;
    let (mut sim, target) = sim_with_person_at_100();

    sim.grid.set(101, 100, Tile::Food);
    sim.organisms[target].belongings.set_food(6);
    assert!(sim.apply_command_json(r#"{"cmd":"blight","x":100,"y":100,"radius":3}"#));
    assert_ne!(sim.grid.get(101, 100), Tile::Food);
    assert_eq!(sim.organisms[target].belongings.food(), 0);

    assert!(sim.apply_command_json(r#"{"cmd":"frenzy","x":100.0,"y":100.0,"radius":1.0}"#));
    assert!(sim.organisms[target].health < 1.0);

    let energy = sim.organisms[target].energy;
    assert!(sim.apply_command_json(r#"{"cmd":"blizzard","x":100,"y":100,"radius":4}"#));
    assert_eq!(sim.grid.get(103, 100), Tile::Snow);
    assert!(sim.organisms[target].energy < energy);

    assert!(sim.apply_command_json(r#"{"cmd":"flood","x":100,"y":100,"radius":4}"#));
    assert_eq!(sim.grid.get(100, 100), Tile::Water);
    assert_eq!(sim.grid.get(103, 100), Tile::Flooded);
}

#[test]
fn a_meteor_leaves_ore_in_its_crater_but_not_at_the_centre() {
    use crate::world::tiles::Tile;
    let mut sim = Simulation::new(3);
    for y in 80..120 {
        for x in 80..120 {
            sim.grid.set(x, y, Tile::Grass);
        }
    }
    sim.events.clear();
    assert!(sim.apply_command_json(r#"{"cmd":"meteor","x":100,"y":100,"radius":8}"#));
    let ore: Vec<(i32, i32)> = (80..120)
        .flat_map(|y| (80..120).map(move |x| (x, y)))
        .filter(|&(x, y)| sim.grid.get(x, y) == Tile::Mineral)
        .collect();
    assert!(!ore.is_empty(), "the crater has no ore");
    assert!(ore
        .iter()
        .all(|&(x, y)| (x - 100) * (x - 100) + (y - 100) * (y - 100) <= 8 * 8 / 4 + 1));
    assert_ne!(sim.grid.get(100, 100), Tile::Mineral);
    assert!(sim
        .events
        .iter()
        .any(|e| e.detail.contains("tiles of ore in its crater")));
}

#[test]
fn thunder_strikes_someone_in_range() {
    let (mut sim, target) = sim_with_person_at_100();
    // Pack everyone else far away so the strikes have one target.
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        if i != target {
            o.x = 10.0;
            o.y = 10.0;
        }
    }
    sim.wildlife.clear_animals();
    let mut struck = false;
    for _ in 0..20 {
        sim.apply_command_json(r#"{"cmd":"thunder","x":100.0,"y":100.0,"radius":1.0}"#);
        if sim.organisms[target].health < 0.0 {
            struck = true;
            break;
        }
    }
    assert!(struck);
}

#[test]
fn zombies_turn_their_victims() {
    use crate::organism::animal::{Animal, AnimalKind};
    let (mut sim, target) = sim_with_person_at_100();
    sim.wildlife.clear_animals();
    let mut risen = false;
    for _ in 0..400 {
        if !sim
            .wildlife
            .animals()
            .iter()
            .any(|a| a.alive && a.kind == AnimalKind::Zombie)
        {
            let id = sim.wildlife.allocate_id();
            let (x, y) = (sim.organisms[target].x, sim.organisms[target].y);
            sim.wildlife.release(Animal::new(id, x, y, AnimalKind::Zombie));
        }
        if sim.organisms[target].alive {
            sim.organisms[target].health = sim.organisms[target].health.min(0.05);
        }
        sim.tick();
        if sim.events.iter().any(|e| e.detail.contains("rose as a zombie")) {
            risen = true;
            break;
        }
    }
    assert!(risen);
}

#[test]
fn biome_brush_volcano_love_and_tame() {
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::world::tiles::{Biome, Tile};
    let (mut sim, target) = sim_with_person_at_100();

    assert!(sim.apply_command_json(r#"{"cmd":"paint_biome","x":100,"y":100,"radius":3,"biome":"badlands"}"#));
    assert_eq!(sim.grid.biome_at(101, 100), Biome::Badlands);
    assert_eq!(sim.grid.get(101, 100), Tile::Sand);
    assert!(!sim.apply_command_json(r#"{"cmd":"paint_biome","x":100,"y":100,"biome":"candy"}"#));

    sim.wildlife.clear_animals();
    sim.wildlife
        .release(Animal::new(1, 101.0, 100.0, AnimalKind::Wolf));
    assert!(sim.apply_command_json(r#"{"cmd":"tame","x":100.0,"y":100.0,"radius":4.0}"#));
    assert!(sim.wildlife.animals()[0].kind == AnimalKind::Dog);
    assert!(sim.wildlife.animals()[0].bonded_org.is_some());

    sim.organisms[target].last_reproduced = 999;
    assert!(sim.apply_command_json(r#"{"cmd":"love","x":100.0,"y":100.0,"radius":2.0}"#));
    assert_eq!(sim.organisms[target].last_reproduced, 0);

    assert!(sim.apply_command_json(r#"{"cmd":"volcano","x":100,"y":100,"radius":6}"#));
    assert_eq!(sim.grid.get(100, 100), Tile::Lava);
    assert_eq!(sim.grid.get(102, 100), Tile::Rock);
    assert_eq!(sim.grid.biome_at(105, 100), Biome::Volcanic);
    assert!(sim.organisms[target].health < 0.0);

    assert!(sim.apply_command_json(r#"{"cmd":"meteor_shower","x":150.0,"y":150.0,"radius":8.0}"#));
}

#[test]
fn a_zombie_outbreak_grows_only_by_its_victims() {
    use crate::organism::animal::{Animal, AnimalKind};
    let mut sim = Simulation::new(42);
    for _ in 0..300 {
        sim.tick();
    }
    let (x, y) = sim
        .organisms
        .iter()
        .find(|o| o.alive)
        .map(|o| (o.x, o.y))
        .unwrap();
    let id = sim.wildlife.allocate_id();
    sim.wildlife.release(Animal::new(id, x, y, AnimalKind::Zombie));
    let mut risen = 0usize;
    for _ in 0..400 {
        sim.tick();
        risen += sim
            .events
            .iter()
            .filter(|e| e.tick == sim.tick_count && e.detail == "rose as a zombie")
            .count();
        let zombies = sim
            .wildlife
            .animals()
            .iter()
            .filter(|a| a.alive && a.kind == AnimalKind::Zombie)
            .count();
        // The first zombie plus one per victim who rose, never a runaway.
        assert!(
            zombies <= risen + 1,
            "{zombies} zombies but only {risen} victims rose"
        );
    }
}

#[test]
fn monsters_are_never_born_or_hunted_for_meat() {
    use crate::organism::animal::{Animal, AnimalKind};
    let mut sim = Simulation::new(3);
    sim.wildlife.clear_animals();
    for (i, kind) in AnimalKind::MONSTERS.into_iter().enumerate() {
        let mut a = Animal::new(i, 60.0 + i as f32 * 20.0, 60.0, kind);
        a.energy = 1.0;
        sim.wildlife.release(a);
    }
    sim.wildlife.start_ids_at(100);
    for _ in 0..1_000 {
        sim.tick();
    }
    for kind in AnimalKind::MONSTERS {
        let count = sim
            .wildlife
            .animals()
            .iter()
            .filter(|a| a.alive && a.kind == kind)
            .count();
        assert!(
            count <= 1 || kind == AnimalKind::Zombie,
            "{} multiplied to {count}",
            kind.name()
        );
    }
}

#[test]
fn a_volcano_leaves_a_cone_on_the_map_that_a_save_keeps() {
    use crate::world::grid::{Volcano, MAX_PLACED_VOLCANOES};
    let mut sim = Simulation::new(42);
    let generated = sim.grid.volcanoes.clone();
    assert!(sim.apply_command_json(r#"{"cmd":"volcano","x":120,"y":110,"radius":6}"#));
    assert_eq!(sim.grid.placed_volcanoes, vec![Volcano { x: 120, y: 110, r: 6 }]);
    // Another raised on top of the first replaces its cone; one elsewhere stands beside it.
    assert!(sim.apply_command_json(r#"{"cmd":"volcano","x":122,"y":111,"radius":5}"#));
    assert!(sim.apply_command_json(r#"{"cmd":"volcano","x":300,"y":150,"radius":7}"#));
    assert_eq!(
        sim.grid.placed_volcanoes,
        vec![Volcano { x: 122, y: 111, r: 5 }, Volcano { x: 300, y: 150, r: 7 }]
    );
    // A volcano raised over a generated one replaces it; the rest of the generated ones stand.
    let replaced = generated
        .iter()
        .filter(|v| !sim.grid.volcanoes.contains(v))
        .count();
    assert_eq!(sim.grid.all_volcanoes().count(), generated.len() - replaced + 2);

    let frame = sim.state_frame().into_value();
    let cones = frame["volcanoes"]
        .as_array()
        .expect("the frame lists the volcanoes");
    assert!(cones.contains(&serde_json::json!([300, 150, 7])));

    let loaded = Simulation::from_save(sim.world_seed, sim.to_save_state());
    assert_eq!(loaded.grid.placed_volcanoes, sim.grid.placed_volcanoes);
    assert_eq!(loaded.grid.volcanoes, sim.grid.volcanoes);

    for i in 0..MAX_PLACED_VOLCANOES as i32 + 5 {
        sim.grid.raise_volcano(20 + i * 10, 20, 3);
    }
    assert_eq!(
        sim.grid.placed_volcanoes.len(),
        MAX_PLACED_VOLCANOES,
        "the oldest cones are forgotten"
    );
}

/// Squared distances to a clamped coordinate exceed `i32`: 65536 tiles away wraps to
/// zero in release and panics in debug, so a far-off click must not reach anything.
#[test]
fn far_off_command_points_do_not_overflow_or_alias_onto_nearby_things() {
    use crate::sim::farming::plantings::{PlantKind, Planting};
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::world::grid::WorldGrid;

    let mut sim = Simulation::new(3);
    sim.settlements.buildings_mut().clear();
    sim.farming.clear_plantings();
    let tick = sim.tick_count;
    sim.settlements.buildings_mut().push(Building::new(
        1,
        BuildingKind::Hut,
        100,
        100,
        Some("tribe".into()),
        tick,
    ));
    sim.settlements.buildings_mut()[0].damage = 0.5;
    let key = WorldGrid::idx(100, 100) as u32;
    sim.farming.add_planting(key, Planting::new(PlantKind::Crop));

    for cmd in [
        r#"{"cmd":"demolish","x":65636,"y":100,"radius":3}"#,
        r#"{"cmd":"repair","x":65636,"y":100,"radius":3}"#,
        r#"{"cmd":"blight","x":-65436,"y":100,"radius":5}"#,
        r#"{"cmd":"blizzard","x":-65436,"y":100,"radius":5}"#,
    ] {
        assert!(!sim.apply_command_json(cmd), "{cmd} reaches nothing");
    }
    assert_eq!(sim.settlements.buildings().len(), 1, "the hut was not demolished");
    assert!(
        sim.settlements.buildings()[0].is_damaged(),
        "the hut was not repaired"
    );
    assert!(
        sim.farming.plantings().contains_key(&key),
        "the crop was not withered"
    );

    // None of the extremes may panic (debug builds check overflow).
    for cmd in [
        r#"{"cmd":"demolish","x":100000,"y":100,"radius":100}"#,
        r#"{"cmd":"repair","x":100000,"y":100,"radius":100}"#,
        r#"{"cmd":"volcano","x":100000,"y":100,"radius":100}"#,
        r#"{"cmd":"blight","x":100000,"y":100,"radius":5}"#,
        r#"{"cmd":"smite","x":-1e10,"y":-1e10,"radius":5}"#,
        r#"{"cmd":"thunder","x":-1e10,"y":-1e10,"radius":5}"#,
        r#"{"cmd":"bless_forest","x":1e10,"y":1e10,"radius":5}"#,
        r#"{"cmd":"bless_river","x":1e10,"y":1e10,"radius":5}"#,
        r#"{"cmd":"clear_region","x":1e10,"y":1e10,"radius":5}"#,
        r#"{"cmd":"harvest","x":1e10,"y":1e10,"radius":5}"#,
        r#"{"cmd":"rain_patch","x":1e10,"y":1e10,"radius":5}"#,
    ] {
        sim.apply_command_json(cmd);
    }
}

#[test]
fn a_volcano_off_the_map_is_refused_and_leaves_no_cone() {
    use crate::world::grid::Volcano;

    let mut sim = Simulation::new(1);
    let before = sim.grid.placed_volcanoes.clone();
    for cmd in [
        r#"{"cmd":"volcano","x":50000,"y":50000,"radius":5}"#,
        r#"{"cmd":"volcano","x":-3,"y":10,"radius":5}"#,
    ] {
        assert!(!sim.apply_command_json(cmd), "{cmd} is refused");
    }
    assert_eq!(sim.grid.placed_volcanoes, before, "no cone is registered");

    // A save from before the refusal may carry stray cones; loading drops them.
    sim.grid.placed_volcanoes.push(Volcano {
        x: 50000,
        y: 50000,
        r: 5,
    });
    sim.grid.placed_volcanoes.push(Volcano { x: 120, y: 110, r: 6 });
    let loaded = Simulation::from_save(sim.world_seed, sim.to_save_state());
    assert_eq!(
        loaded.grid.placed_volcanoes,
        vec![Volcano { x: 120, y: 110, r: 6 }]
    );
}
