use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::test_support::person;
use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

#[test]
fn a_marriage_law_keeps_more_strained_couples_together() {
    let parted = |law: bool| {
        let mut sim = Simulation::new(12);
        sim.organisms = (0..1200)
            .map(|i| {
                let partner = format!("p{}", i ^ 1);
                let mut o = person(format!("p{i}"), "", "clan", (0.0, 0.0), 0, 4000);
                o.org_trust.insert(partner.clone(), -0.5);
                o.partner_id = Some(partner);
                o
            })
            .collect();
        let mut government = Government::new("clan".into(), GovernmentKind::Chiefdom, 0);
        if law {
            government.laws.push(Law {
                kind: LawKind::Marriage,
                enacted_tick: 0,
            });
        }
        sim.tribes.establish("clan".into(), government);
        tick_separations(&mut sim);
        sim.organisms.iter().filter(|o| o.partner_id.is_none()).count() / 2
    };
    let (unbound, bound) = (parted(false), parted(true));
    assert!(bound > 0, "a law does not make parting impossible");
    assert!(bound * 3 < unbound * 2, "{bound} parted against {unbound}");
}
