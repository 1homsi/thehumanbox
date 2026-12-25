use super::*;
use crate::organism::mind::{Intent, Purpose};
use crate::sim::simulation::Simulation;

#[test]
fn someone_who_misses_their_partner_sets_out_and_keeps_to_it() {
    let mut sim = Simulation::new(6);
    let idx = sim.organisms.iter().position(|o| o.alive).expect("someone alive");
    let org = &mut sim.organisms[idx];
    org.x = 100.0;
    org.y = 100.0;
    org.intent = None;
    org.wander_target = None;
    assert!(seek_partner(org, (150, 100), 500));
    let intent = org.intent.expect("a walk to the partner");
    assert_eq!(intent.purpose, Purpose::Company);
    assert_eq!(intent.target, (150, 100));
    assert!(intent.until >= 500 + 150, "time enough to walk fifty tiles");
    assert_eq!(org.wander_target, None);

    org.intent = Some(Intent::new(
        Purpose::Water,
        (100, 100),
        (104, 100),
        1,
        Some(9),
        "going for water",
        500,
    ));
    assert!(!seek_partner(org, (150, 100), 500), "thirst comes first");
    assert_eq!(org.intent.map(|i| i.purpose), Some(Purpose::Water));

    org.intent = Some(Intent::new(
        Purpose::Roam,
        (100, 100),
        (104, 100),
        1,
        None,
        "taking a walk",
        500,
    ));
    assert!(seek_partner(org, (150, 100), 500), "a stroll gives way");
    assert_eq!(org.intent.map(|i| i.purpose), Some(Purpose::Company));
    let until = org.intent.expect("the walk").until;
    assert!(
        !seek_partner(org, (150, 100), 545),
        "a walk under way keeps its deadline"
    );
    assert_eq!(org.intent.expect("the walk").until, until);
    assert!(
        seek_partner(org, (150, 100), until),
        "a walk that ran out can start again"
    );
}
