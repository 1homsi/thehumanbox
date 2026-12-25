use super::*;
use crate::sim::people::ports::*;

/// Broadcast significant events to nearby kin via per-org life_log
/// entries. When something memorable happens — a birth, a partnership,
/// a discovery, a death — kin within range write it into their own
/// chronicle. Makes the world feel socially connected.
///
/// Reads world.events for the last interval and projects events with a
/// recent tick onto kin in range. Tracks last broadcast tick on
/// Simulation so we don't double-broadcast.
pub(crate) fn tick_witnessed_events(world: &mut impl World) {
    let now = world.now();
    let last = world.life().last_witness_tick;
    world.life_mut().last_witness_tick = now;
    if last == 0 {
        return;
    }

    let n = world.people().len();
    let mut by_name: HashMap<String, usize> = HashMap::with_capacity_and_hasher(n, Default::default());
    let mut by_lineage: HashMap<String, Vec<usize>> =
        HashMap::with_capacity_and_hasher(world.tribe_count().max(8), Default::default());
    for (i, o) in world.people().iter().enumerate() {
        if !o.alive {
            continue;
        }
        by_name.insert(o.name.clone(), i);
        by_lineage.entry(o.lineage_id.to_string()).or_default().push(i);
    }

    // Pull recent broadcast-worthy events.
    let events_snapshot: Vec<(u64, String, String, String)> = world.news_since(last, |kind| {
        matches!(
            kind,
            "born"
                | "death"
                | "religion_founded"
                | "religion"
                | "war_declared"
                | "battle_began"
                | "treaty"
                | "build"
                | "gift"
                | "teach"
                | "milestone"
                | "specialty"
                | "graduated"
                | "government_changed"
                | "aspiration"
        )
    });

    if events_snapshot.is_empty() {
        return;
    }

    // For each event with an actor we can resolve to a living org,
    // broadcast a short witnessed entry to lineage-mates within radius.
    const WITNESS_RADIUS: f32 = 24.0;
    for (tick, etype, actor_name, detail) in events_snapshot {
        let Some(&actor_idx) = by_name.get(&actor_name) else {
            continue;
        };
        let (ax, ay) = (world.people()[actor_idx].x, world.people()[actor_idx].y);
        let lineage = world.people()[actor_idx].lineage_id;
        let actor_id = world.people()[actor_idx].id;
        let Some(kin) = by_lineage.get(lineage.as_str()) else {
            continue;
        };

        let phrase = match etype.as_str() {
            "born" => format!("saw {} take their first breath", actor_name),
            "death" => format!("watched {} pass", actor_name),
            "religion_founded" | "religion" => format!("learned of {}: {}", actor_name, detail),
            "war_declared" => format!("heard war drums from {}", actor_name),
            "battle_began" => format!("heard of battle: {}", detail),
            "treaty" => format!("heard of a treaty signed by {}", actor_name),
            "build" | "gift" | "teach" => format!("heard that {} {}", actor_name, detail),
            "milestone" => format!("witnessed an age turn: {}", detail),
            "specialty" => format!("saw {} take up a trade: {}", actor_name, detail),
            "graduated" => format!("heard {} earned a degree: {}", actor_name, detail),
            "government_changed" => format!("saw the people choose: {}", detail),
            "aspiration" => format!("noticed {} {}", actor_name, detail),
            _ => continue,
        };

        for &ki in kin {
            if ki == actor_idx {
                continue;
            }
            let (kx, ky) = (world.people()[ki].x, world.people()[ki].y);
            let d = (kx - ax).abs() + (ky - ay).abs();
            if d > WITNESS_RADIUS {
                continue;
            }
            world.people_mut()[ki].log_life_rel(
                tick,
                "witnessed",
                phrase.clone(),
                Some(actor_id.to_string()),
                Some(actor_name.clone()),
            );
            // Witnessing big moments stirs mood.
            match etype.as_str() {
                "born" | "religion_founded" | "build" | "gift" | "teach" | "specialty" | "graduated"
                | "milestone" => {
                    world.people_mut()[ki].joy_ticks = (world.people()[ki].joy_ticks + 40).min(1200);
                }
                "death" => {
                    world.people_mut()[ki].grief_ticks = (world.people()[ki].grief_ticks + 25).min(400);
                    world.people_mut()[ki].comfort = (world.people()[ki].comfort - 0.04).max(0.0);
                }
                "war_declared" | "battle_began" => {
                    world.people_mut()[ki].fear_level = (world.people()[ki].fear_level + 0.06).min(1.0);
                    world.people_mut()[ki].comfort = (world.people()[ki].comfort - 0.03).max(0.0);
                }
                "treaty" => {
                    world.people_mut()[ki].joy_ticks = (world.people()[ki].joy_ticks + 25).min(1200);
                    world.people_mut()[ki].fear_level = (world.people()[ki].fear_level - 0.02).max(0.0);
                }
                _ => {}
            }
        }
    }
}
