use super::*;
use crate::organism::organism::Organism;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::hard_winters::WinterMemory;
use crate::world::tiles::Biome;

const CLAN: &str = "clan";

fn desert_clan(seed: u64) -> Simulation {
    let mut sim = Simulation::new(seed);
    sim.organisms.clear();
    let (cx, cy) = (200, 200);
    for x in (cx - 12)..=(cx + 12) {
        for y in (cy - 12)..=(cy + 12) {
            sim.grid.set(x, y, Tile::Sand);
            let i = WorldGrid::idx(x, y);
            sim.grid.biome[i] = Biome::Desert as u8;
            sim.grid.elevation[i] = 0.4;
        }
    }
    for n in 0..8 {
        let mut org = Organism::new(
            format!("p{n}"),
            format!("P{n}"),
            (cx + n % 4) as f32,
            (cy + n / 4) as f32,
            0,
            String::new(),
            CLAN.to_string(),
            20_000,
            crate::organism::traits::Traits::default(),
        );
        org.alive = true;
        org.energy = 1.0;
        org.sickness.set_infection(0.0);
        sim.organisms.push(org);
    }
    sim.tribes.lineage_eras.clear();
    sim.tribes.lineage_era_since.clear();
    sim.tribes.lineage_eras.insert(CLAN.into(), Era::PreStone);
    sim.tribes.lineage_era_since.insert(CLAN.into(), 0);
    sim.tribes.lineage_winter_memory.clear();
    sim.war.scenario().wars.clear();
    sim.war.clear_battles();
    sim.events.clear();
    sim
}

fn branch_of(sim: &Simulation) -> Option<&'static str> {
    sim.lineage_branch(CLAN).map(|b| b.name)
}

#[test]
fn a_starving_desert_tribe_falls_into_the_hungry_then_climbs_out_onto_its_land() {
    let mut sim = desert_clan(0x1309);
    sim.tribes.lineage_winter_memory.insert(
        CLAN.to_string(),
        WinterMemory {
            strength: 0.8,
            year: 0,
        },
    );
    sim.tick_count = 3_151;
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("the_hungry"));
    let hungry = Era::PreStone.branch("the_hungry").expect("branch");
    let told = sim
        .events
        .iter()
        .any(|e| e.etype == "era_branch" && e.news && e.detail.contains(hungry.flavour));
    assert!(told, "entering a branch is told with its flavour line");
    assert!(sim.events.iter().all(|e| e.etype != "era_advance"));
    let frame = sim.state_json();
    assert_eq!(frame["lineage_branches"][CLAN], "the_hungry");

    sim.tribes.lineage_winter_memory.clear();
    sim.tick_count += Era::PreStone.branch_stay() - 1;
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("the_hungry"), "a branch holds for its stay");

    sim.tick_count += 1;
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("dune_wanderers"));
    let frame = sim.state_json();
    assert_eq!(frame["lineage_branches"][CLAN], "dune_wanderers");
}

#[test]
fn a_tribe_with_nothing_holding_stays_on_the_main_line_and_is_not_sent() {
    let mut sim = desert_clan(0x130a);
    for x in 150..250 {
        for y in 150..250 {
            sim.grid.biome[WorldGrid::idx(x, y)] = Biome::Grassland as u8;
        }
    }
    sim.tick_count = 3_151;
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), None);
    assert!(sim.events.iter().all(|e| e.etype != "era_branch"));
    let frame = sim.state_json();
    assert!(frame["lineage_branches"].get(CLAN).is_none());
}

#[test]
fn entering_a_new_era_returns_the_tribe_to_the_main_line_for_a_fresh_check() {
    let mut sim = desert_clan(0x130b);
    sim.tick_count = 3_151;
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("dune_wanderers"));

    for org in sim.organisms.iter_mut() {
        for d in Era::Stone.required_discoveries() {
            org.knowledge.discoveries_mut().insert((*d).to_string());
        }
    }
    sim.tick_count = 3_151 + Era::PreStone.minimum_stay();
    sim.update_lineage_eras();
    assert_eq!(sim.era(CLAN), Era::Stone);
    assert_eq!(branch_of(&sim), None);
    assert!(!sim.tribes.lineage_branches.contains_key(CLAN));

    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("sandstone_carvers"));
}

#[test]
fn a_branch_never_draws_from_the_world_dice() {
    let mut a = desert_clan(0x130c);
    let mut b = desert_clan(0x130c);
    a.tick_count = 3_151;
    b.tick_count = 3_151;
    a.update_lineage_branches();
    assert!(a.rng == b.rng);
    b.update_lineage_branches();
    assert_eq!(branch_of(&a), branch_of(&b));
}

#[test]
fn a_lost_war_and_a_won_war_are_read_from_the_record_of_wars() {
    use crate::sim::war::warfare::{CasusBelli, War};
    let mut sim = desert_clan(0x130d);
    sim.tribes.lineage_eras.insert(CLAN.into(), Era::Iron);
    sim.tick_count = 30_000;
    let war = |winner: &str| War {
        id: 1,
        attacker: CLAN.to_string(),
        defender: "rivals".to_string(),
        allies: Vec::new(),
        attacker_allies: Vec::new(),
        refused: Vec::new(),
        reason: CasusBelli::Land,
        raids_before: 0,
        started_tick: 20_000,
        front: [0, 0],
        score: 0,
        battles: Vec::new(),
        fought: 1,
        ended_tick: Some(25_000),
        outcome: None,
        winner: Some(winner.to_string()),
        towns_ceded: 0,
        tiles_ceded: 0,
    };
    sim.war.scenario().wars.push(war("rivals"));
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("the_enslaved"));

    let mut sim = desert_clan(0x130d);
    sim.tribes.lineage_eras.insert(CLAN.into(), Era::Modern);
    sim.tick_count = 30_000;
    sim.war.scenario().wars.push(war(CLAN));
    sim.update_lineage_branches();
    assert_eq!(branch_of(&sim), Some("war_economy"));
}
