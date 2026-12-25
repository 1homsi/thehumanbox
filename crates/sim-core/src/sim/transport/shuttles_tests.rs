use super::*;
use crate::sim::simulation::Simulation;
use crate::sim::transport::road_net::NetEdge;
use crate::sim::tribes::eras::Era;
use crate::world::grid::WorldGrid;
#[test]
fn shared_rides_keep_errands_and_stop_before_a_washout() {
    for washout in [false, true] {
        let mut sim = Simulation::new(42);
        sim.transport.vehicles.clear();
        sim.organisms.truncate(3);
        sim.tribes.enter_era("town".into(), Era::Modern);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.x = 10.;
            o.y = 10.;
            o.fear_level = 0.;
            o.wander_target = Some(if i < 2 { (22, 10) } else { (5, 10) });
        }
        for x in 10..=20 {
            sim.grid.road[WorldGrid::idx(x, 10)] = ROAD_TRACK;
        }
        sim.transport.road_net.edges = vec![NetEdge {
            kind: NetKind::Road,
            owner: "town".into(),
            grade: 2,
            built: 11,
            to_town: Some(2),
            path: (10..=20).map(|x| [x, 10]).collect(),
            ..Default::default()
        }];
        sim.tick_count = 90;
        sim.tick_shuttles();
        assert_eq!(sim.transport.vehicles[0].occupants.len(), 2);
        assert_eq!(sim.state_json()["vehicles"][0]["kind"], "automobile");
        if washout {
            sim.grid.road[WorldGrid::idx(15, 10)] = 0;
        }
        for t in 91..=110 {
            sim.tick_count = t;
            sim.tick_shuttles();
        }
        assert!(sim.transport.vehicles.is_empty());
        assert_eq!(sim.organisms[0].x, if washout { 14. } else { 20. });
        assert_eq!(sim.organisms[1].wander_target, Some((22, 10)));
        assert_eq!(sim.organisms[2].x, 10.);
    }
}
