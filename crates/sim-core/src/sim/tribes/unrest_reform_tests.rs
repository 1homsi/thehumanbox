use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::government::GovernmentKind;

#[test]
fn petition_draws_on_real_reserves_and_heads_off_rebellion() {
    for treasury in [13, 14] {
        let mut sim = Simulation::new(107);
        sim.organisms.truncate(8);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.belongings.set_wealth(if i == 0 { 40 } else { 0 });
        }
        let mut gov = Government::new("clan".into(), GovernmentKind::Republic, 0);
        gov.treasury = treasury;
        sim.tribes.governments.insert("clan".into(), gov);
        for day in 1..=6 {
            tick_unrest(&mut sim, day * crate::sim::cosmos::DAY_LENGTH);
        }
        assert_eq!(sim.events.iter().filter(|e| e.etype == "protest").count(), 1);
        assert_eq!(sim.events.iter().any(|e| e.etype == "rebellion"), treasury < 14);
        assert_eq!(
            sim.tribes.governments["clan"].treasury,
            if treasury == 14 { 0 } else { 13 }
        );
    }
}

#[test]
fn a_rising_deposes_a_rich_leader_for_one_of_the_poor_and_cuts_the_tax() {
    let mut sim = Simulation::new(107);
    sim.organisms.truncate(8);
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.lineage_id = "clan".into();
        o.age = 2000;
        o.max_age = 4000;
        o.belongings.set_wealth(if i == 0 { 40 } else { 0 });
    }
    let rich_id = sim.organisms[0].id;
    sim.organisms[0].office.lead(true);
    let mut government = Government::new("clan".into(), GovernmentKind::Republic, 0);
    government.leader_id = Some(rich_id.to_string());
    government.tax_rate = 0.2;
    sim.tribes.governments.insert("clan".into(), government);
    let poor: Vec<usize> = (1..8).collect();

    rise_up(&mut sim, "clan", &poor, 500);

    let government = &sim.tribes.governments["clan"];
    let new_leader = government.leader_id.clone().expect("a new leader is raised");
    assert_ne!(new_leader, rich_id);
    assert!(poor.iter().any(|&i| sim.organisms[i].id == new_leader));
    assert!((government.tax_rate - 0.15).abs() < 1e-6);
    assert!(!sim.organisms[0].office.is_leader());
    assert!(sim.events.iter().any(|e| e.detail.contains("raised")));
}
