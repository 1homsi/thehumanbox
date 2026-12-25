//! Daytime shared rides. Only board people who are already going near the
//! far stop. Keep their errand so they walk the final stretch after arrival.
use super::ports::*;
use super::road_net::NetKind;
use super::transportation::{TransportKind, Vehicle};
use crate::sim::config::DAY_LENGTH;

pub(crate) trait ShuttlesRules: World {
    fn tick_shuttles(&mut self) {
        let now = self.now();
        let steps = crate::sim::beat::beats(now, 2, 0);
        if steps == 0 {
            return;
        }
        let Transit {
            network,
            ground,
            people,
            ages,
        } = self.transit();
        let grid = ground;
        let paved = |x, y| matches!(grid.road_at(x, y), ROAD_TRACK | ROAD_BRIDGE);
        for bus in network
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
            for o in people.iter_mut() {
                if o.alive() && bus.occupants.iter().any(|id| o.id().as_str() == id) {
                    o.set_x(bus.x as f32);
                    o.set_y(bus.y as f32);
                    if bus.route.is_empty() {
                        o.think("walking from the bus stop", now);
                    }
                }
            }
        }
        network
            .vehicles
            .retain(|v| v.kind != TransportKind::Automobile || !v.route.is_empty());
        let hour = now % DAY_LENGTH;
        if !crate::sim::beat::falls(now, 30) || !(DAY_LENGTH / 10..DAY_LENGTH * 4 / 5).contains(&hour) {
            return;
        }
        let mut seats = 12usize.saturating_sub(
            network
                .vehicles
                .iter()
                .filter(|v| v.kind == TransportKind::Automobile)
                .count(),
        );
        let mut aboard: std::collections::BTreeSet<String> = network
            .vehicles
            .iter()
            .flat_map(|v| v.occupants.iter().cloned())
            .collect();
        let mut waiting = crate::hashing::FxHashMap::<_, Vec<usize>>::default();
        for (i, o) in people.iter().enumerate() {
            if o.alive()
                && o.wander_target().is_some()
                && o.travel().mounted_vehicle().is_none()
                && o.journey().is_none()
                && o.fear_level() <= 0.5
            {
                waiting.entry([o.x() as i32, o.y() as i32]).or_default().push(i);
            }
        }
        for edge in &network.road_net.edges {
            if seats == 0 {
                break;
            }
            if edge.kind != NetKind::Road
                || edge.grade < 2
                || !edge.complete()
                || edge.to_town.is_none()
                || !(9..=80).contains(&edge.path.len())
                || ages.age(&edge.owner) < Era::Modern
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
                    let o = &mut people[i];
                    let Some((tx, ty)) = o.wander_target() else {
                        continue;
                    };
                    if aboard.contains(o.id().as_str()) {
                        continue;
                    }
                    let distance = |p: [i32; 2]| tx.abs_diff(p[0]) + ty.abs_diff(p[1]);
                    if distance(end) > 5 || distance(end) + 5 >= distance(start) {
                        continue;
                    }
                    o.think("riding the town shuttle", now);
                    aboard.insert(o.id().to_string());
                    occupants.push(o.id().to_string());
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
                network.vehicles.push(Vehicle {
                    id: network.next_vehicle_id,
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
                network.next_vehicle_id += 1;
                seats -= 1;
            }
        }
    }
}

#[cfg(test)]
#[path = "shuttles_tests.rs"]
mod tests;
