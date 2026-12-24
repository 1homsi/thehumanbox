//! The same milestones drive planning, advancement and the civilization panel.
use crate::intern::Sym;
use crate::sim::settlements::buildings::BuildingKind as Kind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;

pub(crate) const MILESTONES: &[(Era, Kind)] = &[
    (Era::Classical, Kind::Workshop),
    (Era::Medieval, Kind::Market),
    (Era::Industrial, Kind::School),
    (Era::Modern, Kind::Factory),
    (Era::Modern, Kind::PowerPlant),
    (Era::Information, Kind::Hospital),
    (Era::Atomic, Kind::Datacenter),
    (Era::Atomic, Kind::Airport),
    (Era::Space, Kind::Spaceport),
];

impl Simulation {
    pub fn infrastructure_gaps(&self, owner: Sym, target: Era) -> Vec<&'static str> {
        let mut gaps = Vec::new();
        if target < Era::Classical {
            return gaps;
        }
        let owned = || {
            self.settlements
                .buildings
                .iter()
                .filter(|b| b.owner_lineage == Some(owner) && b.is_operational())
        };
        for &(era, kind) in MILESTONES {
            if target < era {
                break;
            }
            if !owned().any(|b| b.kind == kind) {
                gaps.push(kind.name());
            }
        }
        if target >= Era::Industrial
            && !self.transport.road_net.edges.iter().any(|e| {
                e.kind == crate::sim::transport::road_net::NetKind::Road
                    && e.owner == owner.as_str()
                    && e.complete()
                    && e.path.len() >= 5
                    && (target < Era::Modern || e.grade >= 2)
                    && e.path.iter().all(|&[x, y]| {
                        matches!(
                            self.grid.road_at(x, y),
                            crate::world::grid::ROAD_TRACK | crate::world::grid::ROAD_BRIDGE
                        )
                    })
            })
        {
            gaps.push(if target >= Era::Modern {
                "paved_road"
            } else {
                "connected_road"
            });
        }
        if target == Era::Space
            && self.era(owner.as_str()) < Era::Space
            && !owned().any(|b| {
                if b.kind != Kind::Spaceport {
                    return false;
                }
                // Match era-traffic.ts. The full ascent must start after completion
                // and after this lineage entered Atomic.
                let since = b
                    .last_work_tick
                    .unwrap_or(b.built_at_tick)
                    .max(self.tribes.lineage_era_since.get(&owner).copied().unwrap_or(0));
                let phase = (self.tick_count % 2400 + u64::from(b.id) * 7919) % 2400;
                self.tick_count.saturating_sub(since) >= if phase < 260 { phase + 2400 } else { phase }
            })
        {
            gaps.push("completed_launch");
        }
        if target > Era::Space {
            let settled = self
                .settlements
                .towns
                .iter()
                .filter(|t| {
                    t.lineage == owner
                        && t.planned
                        && owned().any(|b| b.town == Some(t.id))
                        && self
                            .organisms
                            .iter()
                            .filter(|o| {
                                o.alive
                                    && o.lineage_id == owner
                                    && (o.home_x - t.center[0] as f32).abs() < 14.
                                    && (o.home_y - t.center[1] as f32).abs() < 14.
                            })
                            .take(3)
                            .count()
                            == 3
                })
                .take(2)
                .count();
            if settled < 2 {
                gaps.push("two_inhabited_towns");
            }
        }
        gaps
    }
}
