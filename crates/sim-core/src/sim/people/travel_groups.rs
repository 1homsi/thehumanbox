//! Voluntary expeditions. Public journeys can attract companions; a leader's
//! private errands never call the whole village away from its work.

use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::sim::people::ports::*;

/// Followers must be this close to the leader (in tiles) to fall in behind them.
const FOLLOW_RANGE: i32 = 8;
/// A follower already this close to the journey's end does not set out.
const NEAR_END: i32 = 4;

fn public_trip(description: &str) -> bool {
    description.starts_with("exploring ")
        || description.starts_with("scouting ")
        || matches!(
            description,
            "on an expedition"
                | "seeking open land"
                | "crossing the grasslands"
                | "founding new tribe"
                | "travelling on pilgrimage"
        )
}

/// An idle adult near a tribe's leader on a journey falls in behind them and travels to the same place.
pub(crate) fn fall_in_behind_leader(world: &mut impl World, idx: usize, spatial: &impl Nearby) {
    let tick = world.now();
    if !world.on_minute(20, idx as u64) {
        return;
    }
    {
        let o = &world.people()[idx];
        if !o.alive
            || o.journey.is_some()
            || o.wander_target.is_some()
            || o.intent.is_some()
            || o.work.is_some()
            || o.visiting.is_some()
            || o.mounted_vehicle().is_some()
            || o.water_ticks > 0
            || o.health < 0.6
            || o.infection() > 0.3
            || world.on_construction(o.id)
            || o.settled_until > tick
            || o.energy < 0.4
            || o.hydration < 0.4
            || o.fear_level > 0.5
            || !matches!(
                AgeStage::from_age(o.age, o.max_age),
                AgeStage::Adult | AgeStage::Elder
            )
        {
            return;
        }
    }
    let here = (world.people()[idx].x as i32, world.people()[idx].y as i32);
    let lineage = world.people()[idx].lineage_id;
    let leader = spatial
        .query(here.0, here.1, FOLLOW_RANGE)
        .into_iter()
        .filter(|&i| i != idx)
        .filter(|&i| {
            let l = &world.people()[i];
            let me = &world.people()[idx];
            l.alive
                && l.is_leader()
                && l.lineage_id == lineage
                && l.journey.as_ref().is_some_and(|journey| {
                    let distance = chebyshev(here, journey.target);
                    if distance <= NEAR_END
                        || journey.expires_at <= tick.saturating_add(distance as u64)
                        || !public_trip(&journey.description)
                    {
                        return false;
                    }
                    let bond = me.org_trust.get(l.id.as_str()).copied().unwrap_or_default();
                    if bond <= super::relations::RIVAL_TRUST
                        || l.org_trust
                            .get(me.id.as_str())
                            .is_some_and(|&v| v <= super::relations::RIVAL_TRUST)
                    {
                        return false;
                    }
                    if journey.description == "travelling on pilgrimage"
                        && me.piety() < 0.4
                        && me.aspiration != "devout"
                    {
                        return false;
                    }
                    if distance > 40 && (me.food() == 0 || me.water() == 0) {
                        return false;
                    }
                    if distance > 60
                        && bond < 0.25
                        && me.traits.curiosity < 0.6
                        && me.aspiration != "wanderer"
                    {
                        return false;
                    }
                    me.energy >= 0.4 + (distance as f32 * 0.006).min(0.35)
                        && me.hydration >= 0.4 + (distance as f32 * 0.004).min(0.3)
                        && !me.route.borrow().recently_blocked(journey.target)
                })
        })
        .map(|i| {
            let l = &world.people()[i];
            let d = chebyshev(here, (l.x as i32, l.y as i32));
            let trust = world.people()[idx]
                .org_trust
                .get(l.id.as_str())
                .copied()
                .unwrap_or_default();
            (d - (trust * 5.) as i32, d, i)
        })
        .filter(|(_, d, _)| *d <= FOLLOW_RANGE)
        .min();
    let Some((_, _, leader)) = leader else {
        return;
    };
    let Some(journey) = world.people()[leader].journey.clone() else {
        return;
    };
    let leader_name = world.people()[leader].name.clone();
    let short = crate::text::prefix_chars(&leader_name, 4);
    world.people_mut()[idx].begin_journey(journey.target, &format!("travelling behind {short}"), tick);
    if let Some(trip) = &mut world.people_mut()[idx].journey {
        trip.expires_at = trip.expires_at.min(journey.expires_at);
    }
}

#[cfg(test)]
#[path = "travel_groups_tests.rs"]
mod tests;
