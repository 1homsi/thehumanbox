use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::{grass_patch, person};
use crate::sim::tribes::eras::Era;
use crate::sim::war::warfare::{Battle, BattleScale};

fn battle(attackers: &[&str], defenders: &[&str], ended: Option<u64>) -> Battle {
    Battle {
        id: "b".into(),
        attackers: attackers.iter().map(|s| s.to_string()).collect(),
        defenders: defenders.iter().map(|s| s.to_string()).collect(),
        attacker_orgs: Vec::new(),
        defender_orgs: Vec::new(),
        scale: BattleScale::Skirmish,
        location: (0, 0),
        started_tick: 1,
        ended_tick: ended,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 1,
        initial_d: 1,
    }
}

fn sim_with_battles(battles: Vec<Battle>) -> Simulation {
    let mut sim = Simulation::new(1);
    sim.war.clear_battles();
    sim.war.mobilize(battles);
    sim
}

#[test]
fn the_palisade_ring_is_a_closed_wall_of_touching_tiles() {
    let ring = palisade_ring(100, 100, 7.0);
    assert!(
        (40..=48).contains(&ring.len()),
        "{} tiles on the ring",
        ring.len()
    );
    for &(x, y) in &ring {
        let d = (((x - 100).pow(2) + (y - 100).pow(2)) as f32).sqrt();
        assert!((d - 7.0).abs() < 0.5, "tile at distance {d}");
    }
    // Taken in angle order, every tile touches the next, the last touching the first.
    for i in 0..ring.len() {
        let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
        assert!(
            (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1,
            "gap between {a:?} and {b:?}"
        );
    }
}

fn clansman(id: usize, x: f32, y: f32) -> crate::organism::organism::Organism {
    let mut org = person(format!("clan-{id}"), "Clansman", "clan", (x, y), 0, 20_000);
    org.alive = true;
    org.age = 10_000;
    org.energy = 0.8;
    org.loneliness = 0.85;
    org.belongings.set_wood(20);
    org.belongings.set_stone(20);
    org
}

/// A bronze-age clan at war with stone, a road running east and west through its ring.
fn stone_clan_sim() -> Simulation {
    use crate::world::grid::ROAD_TRACK;
    let mut sim = Simulation::new(0x57_0E);
    sim.organisms.clear();
    sim.settlements.buildings.clear();
    grass_patch(&mut sim.grid, 30..=70, 30..=70);
    for x in 30..=70 {
        sim.grid.road[crate::world::grid::WorldGrid::idx(x, 49)] = ROAD_TRACK;
    }
    for i in 0..12 {
        sim.organisms
            .push(clansman(i, 48.0 + (i % 4) as f32, 48.0 + (i / 4) as f32));
    }
    for org in sim.organisms.iter_mut() {
        org.belongings.set_wood(40);
    }
    sim.war.mobilize(vec![battle(&["clan"], &["raiders"], None)]);
    sim.tribes.enter_era("clan".into(), Era::Stone);
    sim
}

fn palisade_count(sim: &Simulation, kind: BuildingKind) -> usize {
    sim.settlements
        .buildings
        .iter()
        .filter(|b| b.kind == kind && b.owner_lineage.as_deref() == Some("clan"))
        .count()
}

#[test]
fn a_bronze_tribe_at_war_builds_stone_walls_with_gates_and_towers() {
    let mut sim = stone_clan_sim();
    // Stone age first: the ring is fences.
    for _ in 0..8 {
        tick_buildings_construct(&mut sim);
        for b in sim.settlements.buildings.iter_mut() {
            b.condition = 1.0;
        }
    }
    assert!(
        palisade_count(&sim, BuildingKind::Fence) > 0,
        "the stone-age ring is fences"
    );
    assert_eq!(palisade_count(&sim, BuildingKind::Wall), 0);
    // Bronze age: the fences become walls, the road crossings gates, and towers stand at the points.
    sim.tribes.enter_era("clan".into(), Era::Bronze);
    for _ in 0..60 {
        tick_buildings_construct(&mut sim);
        for b in sim.settlements.buildings.iter_mut() {
            b.condition = 1.0;
        }
    }
    assert!(
        palisade_count(&sim, BuildingKind::Wall) >= 10,
        "walls stand on the ring"
    );
    assert!(
        palisade_count(&sim, BuildingKind::Gate) >= 2,
        "the road through the ring has gates"
    );
    assert_eq!(
        palisade_count(&sim, BuildingKind::Tower),
        PALISADE_TOWERS,
        "four towers"
    );
    assert!(
        palisade_count(&sim, BuildingKind::Fence) < 4,
        "old fences were upgraded to walls, {} fences left",
        palisade_count(&sim, BuildingKind::Fence)
    );
}

#[test]
fn a_tribe_at_war_fences_a_ring_round_its_homes() {
    let mut sim = Simulation::new(0x9A11);
    sim.organisms.clear();
    sim.settlements.buildings.clear();
    grass_patch(&mut sim.grid, 30..=70, 30..=70);
    // Homes stand on and about the ring a palisade would take, as they do in a grown town.
    let homes = [
        (46, 46),
        (54, 46),
        (46, 54),
        (54, 54),
        (50, 42),
        (50, 58),
        (49, 44),
        (55, 49),
        (45, 50),
        (53, 56),
        (44, 46),
        (56, 53),
    ];
    for (id, (x, y)) in homes.into_iter().enumerate() {
        let hut = Building::new(id as u32 + 1, BuildingKind::Hut, x, y, Some("clan".into()), 0);
        sim.settlements.buildings.push(hut);
    }
    for i in 0..12 {
        sim.organisms
            .push(clansman(i, 48.0 + (i % 4) as f32, 48.0 + (i / 4) as f32));
    }
    sim.war.mobilize(vec![battle(&["clan"], &["raiders"], None)]);
    // A small batch goes up per pass, and builders finish it before the next pass.
    for _ in 0..40 {
        tick_buildings_construct(&mut sim);
        for b in sim.settlements.buildings.iter_mut() {
            b.condition = 1.0;
        }
    }
    let fences: Vec<(i32, i32)> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Fence)
        .map(|b| (b.x, b.y))
        .collect();
    // A ring round a town of this size is about 2 pi r tiles long.
    assert!(fences.len() >= 40, "only {} fences stand", fences.len());
    // Fences surround the centre: no direction is left open by more than 45 degrees.
    let mut angles: Vec<f32> = fences
        .iter()
        .map(|&(x, y)| ((y - 49) as f32).atan2((x - 49) as f32))
        .collect();
    angles.sort_by(|a, b| a.total_cmp(b));
    let mut widest = angles[0] + std::f32::consts::TAU - angles[angles.len() - 1];
    for pair in angles.windows(2) {
        widest = widest.max(pair[1] - pair[0]);
    }
    assert!(
        widest < std::f32::consts::FRAC_PI_4,
        "the widest gap is {widest} radians"
    );
}

#[test]
fn a_single_available_worker_opens_at_most_one_section() {
    let mut sim = stone_clan_sim();
    for worker in sim.organisms.iter_mut().skip(1) {
        worker.energy = 0.0;
    }
    assert_eq!(raise_palisade(&mut sim, "clan"), 1);
    assert_eq!(raise_palisade(&mut sim, "clan"), 0);
}

#[test]
fn a_tribe_at_war_keeps_a_small_batch_and_drops_pieces_nobody_builds() {
    let mut sim = stone_clan_sim();
    sim.tribes.enter_era("clan".into(), Era::Bronze);
    // Nobody works on the pieces here, so each one waits until it is abandoned.
    let mut peak = 0;
    for _ in 0..30 {
        sim.tick_count += BUILD_PASS_TICKS;
        tick_buildings_construct(&mut sim);
        let unfinished = sim
            .settlements
            .buildings
            .iter()
            .filter(|b| is_palisade_piece(b.kind) && !b.is_complete())
            .count();
        peak = peak.max(unfinished);
    }
    assert!(peak >= 1, "the tribe started no palisade piece");
    assert!(
        peak <= PALISADE_ACTIVE_PIECES,
        "{peak} palisade pieces wait for builders at once"
    );
}

fn clan_stone(sim: &Simulation) -> u32 {
    sim.organisms
        .iter()
        .filter(|o| o.alive && o.lineage_id == "clan")
        .map(|o| u32::from(o.belongings.stone()))
        .sum()
}

#[test]
fn a_dropped_palisade_piece_returns_its_stone_to_the_tribe() {
    let mut sim = stone_clan_sim();
    sim.organisms[0].belongings.set_stone(0);
    let before = clan_stone(&sim);
    refund_palisade_piece(&mut sim, "clan", BuildingKind::Wall);
    assert_eq!(clan_stone(&sim), before + 2, "a wall costs two stone");
}

#[test]
fn a_tribe_is_at_war_while_it_fights_and_for_a_while_after() {
    let battles = vec![
        battle(&["river"], &["hill"], None),
        battle(&["sea"], &["lake"], Some(950)),
        battle(&["old"], &["ruin"], Some(100)),
    ];
    let mut sim = sim_with_battles(battles);
    sim.tick_count = 1000;
    assert!(at_war(&sim, "river"));
    assert!(at_war(&sim, "hill"));
    // A battle that ended recently keeps its tribes at war a while; an old one does not.
    assert!(at_war(&sim, "sea"));
    assert!(!at_war(&sim, "old"));
    assert!(!at_war(&sim, "forest"));
}

#[test]
fn a_fence_beside_rock_stays_when_no_wall_or_tower_fits_there() {
    use crate::world::tiles::Tile;
    let mut sim = stone_clan_sim();
    for _ in 0..8 {
        tick_buildings_construct(&mut sim);
        for b in sim.settlements.buildings.iter_mut() {
            b.condition = 1.0;
        }
    }
    let fences: Vec<(i32, i32)> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| b.kind == BuildingKind::Fence)
        .map(|b| (b.x, b.y))
        .collect();
    assert!(!fences.is_empty());
    // The fences come from an older save, where they could stand on rock: nothing can replace them now.
    for &(x, y) in &fences {
        sim.grid.set(x, y, Tile::Rock);
    }
    sim.tribes.enter_era("clan".into(), Era::Bronze);
    for _ in 0..20 {
        raise_palisade(&mut sim, "clan");
        for b in sim.settlements.buildings.iter_mut() {
            b.condition = 1.0;
        }
    }
    for (x, y) in fences {
        assert!(
            sim.settlements
                .buildings
                .iter()
                .any(|b| b.kind == BuildingKind::Fence && (b.x, b.y) == (x, y)),
            "the fence at {x},{y} was taken down for nothing"
        );
    }
}
