//! Daytime shared rides. Only board people who are already going near the
//! far stop. Keep their errand so they walk the final stretch after arrival.
use crate::sim::config::DAY_LENGTH;
use crate::sim::simulation::Simulation;
use crate::sim::transport::road_net::NetKind;
use crate::sim::transport::transportation::{TransportKind, Vehicle};
use crate::sim::tribes::eras::Era;
use crate::world::grid::{ROAD_BRIDGE, ROAD_TRACK};

impl Simulation {
    pub(crate) fn tick_shuttles(&mut self) {
        let now = self.tick_count;
        let steps = crate::sim::beat::beats(now, 2, 0);
        if steps == 0 {
            return;
        }
        let grid = &self.grid;
        let paved = |x, y| matches!(grid.road_at(x, y), ROAD_TRACK | ROAD_BRIDGE);
        for bus in self
            .transport
            .vehicles
            .iter_mut()
            .filter(|v| v.kind == TransportKind::Automobile)
        {
            for _ in 0..steps {
                let Some((x, y)) = bus.route.pop() else {
                    break;
                };
                if paved(x, y) {
                    bus.x = x;
                    bus.y = y;
                } else {
                    bus.route.clear();
                }
            }
            for o in &mut self.organisms {
                if o.alive && bus.occupants.iter().any(|id| o.id.as_str() == id) {
                    o.x = bus.x as f32;
                    o.y = bus.y as f32;
                    if bus.route.is_empty() {
                        o.think("walking from the bus stop", now);
                    }
                }
            }
        }
        self.transport
            .vehicles
            .retain(|v| v.kind != TransportKind::Automobile || !v.route.is_empty());
        let hour = now % DAY_LENGTH;
        if !crate::sim::beat::falls(now, 30) || !(DAY_LENGTH / 10..DAY_LENGTH * 4 / 5).contains(&hour) {
            return;
        }
        let mut seats = 12usize.saturating_sub(
            self.transport
                .vehicles
                .iter()
                .filter(|v| v.kind == TransportKind::Automobile)
                .count(),
        );
        let mut aboard: std::collections::BTreeSet<String> = self
            .transport
            .vehicles
            .iter()
            .flat_map(|v| v.occupants.iter().cloned())
            .collect();
        let mut waiting = crate::hashing::FxHashMap::<_, Vec<usize>>::default();
        for (i, o) in self.organisms.iter().enumerate() {
            if o.alive
                && o.wander_target.is_some()
                && o.mounted_vehicle.is_none()
                && o.journey.is_none()
                && o.fear_level <= 0.5
            {
                waiting.entry([o.x as i32, o.y as i32]).or_default().push(i);
            }
        }
        for edge in &self.transport.road_net.edges {
            if seats == 0 {
                break;
            }
            if edge.kind != NetKind::Road
                || edge.grade < 2
                || !edge.complete()
                || edge.to_town.is_none()
                || !(9..=80).contains(&edge.path.len())
                || self.era(&edge.owner) < Era::Modern
                || !edge.path.iter().all(|&[x, y]| paved(x, y))
                || edge
                    .path
                    .windows(2)
                    .any(|w| w[0][0].abs_diff(w[1][0]).max(w[0][1].abs_diff(w[1][1])) != 1)
            {
                continue;
            }
            for reverse in [false, true] {
                if seats == 0 {
                    break;
                }
                let (a, b) = (edge.path[0], edge.path[edge.path.len() - 1]);
                let (start, end) = if reverse { (b, a) } else { (a, b) };
                let mut occupants = Vec::new();
                for &i in waiting.get(&start).into_iter().flatten() {
                    let o = &mut self.organisms[i];
                    let Some((tx, ty)) = o.wander_target else { continue };
                    if aboard.contains(o.id.as_str()) {
                        continue;
                    }
                    let distance = |p: [i32; 2]| tx.abs_diff(p[0]) + ty.abs_diff(p[1]);
                    if distance(end) > 5 || distance(end) + 5 >= distance(start) {
                        continue;
                    }
                    o.think("riding the town shuttle", now);
                    aboard.insert(o.id.to_string());
                    occupants.push(o.id.to_string());
                    if occupants.len() == 6 {
                        break;
                    }
                }
                if occupants.is_empty() {
                    continue;
                }
                let mut route: Vec<_> = edge.path.iter().map(|&[x, y]| (x, y)).collect();
                if !reverse {
                    route.reverse();
                }
                route.pop();
                self.transport.vehicles.push(Vehicle {
                    id: self.transport.next_vehicle_id,
                    kind: TransportKind::Automobile,
                    owner_lineage: edge.owner.clone(),
                    x: start[0],
                    y: start[1],
                    occupants,
                    cargo: 0,
                    route,
                    ready_tick: now,
                    harbour: None,
                    bound_for: None,
                    ferry: None,
                    rail_line: None,
                    keeper: None,
                });
                self.transport.next_vehicle_id += 1;
                seats -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::transport::road_net::NetEdge;
    use crate::world::grid::WorldGrid;
    #[test]
    fn shared_rides_keep_errands_and_stop_before_a_washout() {
        for washout in [false, true] {
            let mut sim = Simulation::new(42);
            sim.transport.vehicles.clear();
            sim.organisms.truncate(3);
            sim.tribes.lineage_eras.insert("town".into(), Era::Modern);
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
}
