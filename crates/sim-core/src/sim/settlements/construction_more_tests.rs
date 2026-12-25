use super::*;

#[test]
fn only_a_lost_service_can_replace_a_disused_owned_industrial_ruin() {
    use crate::sim::{simulation::Simulation, tribes::eras::Era};
    let mut sim = Simulation::new(42);
    sim.tick_count = 10_000;
    let owner = crate::intern::Sym::from("town");
    let mut ruin = Building::new(1, BuildingKind::Shipyard, 12, 12, Some("town".into()), 1);
    ruin.damage = 1.;
    ruin.ruined_at_tick = Some(1);
    sim.settlements.buildings.clear();
    sim.settlements.buildings.push(ruin);
    let pad = BuildingKind::Spaceport;
    assert_eq!(redevelopment(&sim, "town", pad), None);
    sim.tribes.record_ceiling(owner, Era::Mythic);
    assert_eq!(redevelopment(&sim, "town", pad), Some(0));
    assert_eq!(redevelopment(&sim, "town", BuildingKind::Warehouse), None);
    sim.settlements.buildings[0].stock = 4;
    assert_eq!(redevelopment(&sim, "town", pad), None);
    sim.settlements.buildings[0].stock = 0;
    sim.settlements
        .buildings
        .push(Building::new(2, pad, 32, 32, Some("town".into()), 1));
    assert_eq!(redevelopment(&sim, "town", pad), None);
}
