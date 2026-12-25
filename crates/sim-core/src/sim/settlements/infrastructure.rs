//! The same milestones drive planning, advancement and the civilization panel.
use super::buildings::BuildingKind as Kind;
use super::ports::*;
use crate::intern::Sym;

pub(crate) const MILESTONES: &[(Age, Kind)] = &[
    (Age::Classical, Kind::Workshop),
    (Age::Medieval, Kind::Market),
    (Age::Industrial, Kind::School),
    (Age::Modern, Kind::Factory),
    (Age::Modern, Kind::PowerPlant),
    (Age::Information, Kind::Hospital),
    (Age::Atomic, Kind::Datacenter),
    (Age::Atomic, Kind::Airport),
    (Age::Space, Kind::Spaceport),
];

pub(crate) fn infrastructure_gaps(world: &impl World, owner: Sym, target: Age) -> Vec<&'static str> {
    let mut gaps = Vec::new();
    if target < Age::Classical {
        return gaps;
    }
    let owned = || {
        world
            .settlements()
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
    if target >= Age::Industrial && !world.has_long_road(owner, target >= Age::Modern) {
        gaps.push(if target >= Age::Modern {
            "paved_road"
        } else {
            "connected_road"
        });
    }
    if target == Age::Space
        && world.age(owner.as_str()) < Age::Space
        && !owned().any(|b| {
            if b.kind != Kind::Spaceport {
                return false;
            }
            // Match era-traffic.ts. The full ascent must start after completion
            // and after this lineage entered Atomic.
            let since = b
                .last_work_tick
                .unwrap_or(b.built_at_tick)
                .max(world.age_since(owner));
            let phase = (world.now() % 2400 + u64::from(b.id) * 7919) % 2400;
            world.now().saturating_sub(since) >= if phase < 260 { phase + 2400 } else { phase }
        })
    {
        gaps.push("completed_launch");
    }
    if target > Age::Space {
        let settled = world
            .settlements()
            .towns
            .iter()
            .filter(|t| {
                t.lineage == owner
                    && t.planned
                    && owned().any(|b| b.town == Some(t.id))
                    && world
                        .people()
                        .iter()
                        .filter(|o| {
                            o.alive()
                                && o.lineage_id() == owner
                                && (o.home_x() - t.center[0] as f32).abs() < 14.
                                && (o.home_y() - t.center[1] as f32).abs() < 14.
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
