use crate::sim::simulation::Simulation;

use super::*;
#[test]
fn challengers_need_a_majority_and_must_wait_for_election_day() {
    let mut sim = Simulation::new(71);
    sim.organisms.truncate(5);
    for o in &mut sim.organisms {
        o.lineage_id = "clan".into();
        o.alive = true;
        o.age = 2000;
        o.max_age = 4000;
        o.belongings.set_wealth(2);
        o.traits.social_tendency = 0.3;
        o.traits.memory_strength = 0.3;
        o.traits.curiosity = 0.3;
        o.knowledge.set_literacy(0.);
    }
    let incumbent = sim.organisms[0].id;
    let challenger = sim.organisms[1].id;
    sim.organisms[1].traits.social_tendency = 0.9;
    for o in &mut sim.organisms {
        o.org_trust.insert(challenger.to_string(), 1.);
    }
    let mut gov = Government::new("clan".into(), GovernmentKind::Republic, 0);
    gov.leader_id = Some(incumbent.to_string());
    sim.tribes.governments.insert("clan".into(), gov);
    sim.tick_count = crate::sim::cosmos::YEAR_LENGTH_TICKS - crate::sim::cosmos::DAY_LENGTH;
    pick_leaders(&mut sim, &["clan".into()]);
    assert_eq!(
        sim.tribes.governments["clan"].leader_id.as_deref(),
        Some(incumbent.as_str())
    );
    assert_eq!(sim.events.iter().filter(|e| e.etype == "campaign").count(), 2);
    sim.tick_count += crate::sim::cosmos::DAY_LENGTH;
    pick_leaders(&mut sim, &["clan".into()]);
    assert_eq!(
        sim.tribes.governments["clan"].leader_id.as_deref(),
        Some(challenger.as_str())
    );
    assert!(sim.events.iter().any(|e| e.etype == "election"));
}

/// Three people of means trust the incumbent and four poor ones the challenger; who wins the election?
fn winner(suffrage: bool) -> (bool, String) {
    let mut sim = Simulation::new(71);
    sim.organisms = (0..7)
        .map(|i| {
            let mut o = crate::organism::organism::Organism::new(
                format!("voter{i}"),
                String::new(),
                0.0,
                0.0,
                0,
                String::new(),
                "clan",
                4000,
                Default::default(),
            );
            o.age = 2000;
            o.belongings.set_wealth(if i < 3 { 9 } else { 0 });
            let choice = if i < 3 { "voter0" } else { "voter3" };
            o.org_trust.insert(choice.to_string(), 1.0);
            o
        })
        .collect();
    sim.organisms[3].traits.social_tendency += 0.1;
    let mut government = Government::new("clan".into(), GovernmentKind::Republic, 0);
    government.leader_id = Some("voter0".into());
    if suffrage {
        government.laws.push(Law {
            kind: LawKind::Suffrage,
            enacted_tick: 0,
        });
    }
    sim.tribes.governments.insert("clan".into(), government);
    sim.tick_count = crate::sim::cosmos::YEAR_LENGTH_TICKS;
    pick_leaders(&mut sim, &["clan".into()]);
    let election = sim.events.iter().find(|e| e.etype == "election").expect("held");
    let changed = sim.tribes.governments["clan"].leader_id.as_deref() == Some("voter3");
    (changed, election.detail.clone())
}

#[test]
fn suffrage_gives_the_poor_a_vote() {
    assert_eq!(winner(false), (false, "won 3 of 3 votes".to_string()));
    assert_eq!(winner(true), (true, "won 4 of 7 votes".to_string()));
}
