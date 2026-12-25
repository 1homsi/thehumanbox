//! Voluntary expeditions. Public journeys can attract companions; a leader's
//! private errands never call the whole village away from its work.

use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;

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

impl Simulation {
    /// An idle adult near a tribe's leader on a journey falls in behind them and travels to the same place.
    pub(crate) fn fall_in_behind_leader(&mut self, idx: usize, spatial: &SpatialIndex) {
        let tick = self.tick_count;
        if !self.on_minute(20, idx as u64) {
            return;
        }
        {
            let o = &self.organisms[idx];
            if !o.alive
                || o.journey.is_some()
                || o.wander_target.is_some()
                || o.intent.is_some()
                || o.work.is_some()
                || o.visiting.is_some()
                || o.mounted_vehicle.is_some()
                || o.water_ticks > 0
                || o.health < 0.6
                || o.sickness.infection() > 0.3
                || self.settlements.construction_shift.contains_key(&o.id)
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
        let here = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let lineage = self.organisms[idx].lineage_id;
        let leader = spatial
            .query(here.0, here.1, FOLLOW_RANGE)
            .into_iter()
            .filter(|&i| i != idx)
            .filter(|&i| {
                let l = &self.organisms[i];
                let me = &self.organisms[idx];
                l.alive
                    && l.is_leader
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
                            && me.heritage.piety() < 0.4
                            && me.aspiration != "devout"
                        {
                            return false;
                        }
                        if distance > 40 && (me.inv_food == 0 || me.inv_water == 0) {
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
                let l = &self.organisms[i];
                let d = chebyshev(here, (l.x as i32, l.y as i32));
                let trust = self.organisms[idx]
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
        let Some(journey) = self.organisms[leader].journey.clone() else {
            return;
        };
        let leader_name = self.organisms[leader].name.clone();
        let short = crate::text::prefix_chars(&leader_name, 4);
        self.organisms[idx].begin_journey(journey.target, &format!("travelling behind {short}"), tick);
        if let Some(trip) = &mut self.organisms[idx].journey {
            trip.expires_at = trip.expires_at.min(journey.expires_at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn adult(sim: &mut Simulation, i: usize, x: f32, y: f32) {
        let o = &mut sim.organisms[i];
        o.alive = true;
        o.x = x;
        o.y = y;
        o.lineage_id = "clan".into();
        o.age = 2000;
        o.max_age = 4000;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.fear_level = 0.0;
        o.journey = None;
        o.wander_target = None;
    }

    #[test]
    fn an_idle_adult_beside_a_leader_on_a_journey_sets_out_for_the_same_place() {
        let mut sim = Simulation::new(93);
        sim.organisms.truncate(3);
        let (leader, follower) = (0, 1);
        adult(&mut sim, leader, 100.0, 100.0);
        adult(&mut sim, follower, 103.0, 100.0);
        sim.organisms[leader].is_leader = true;
        sim.organisms[leader].begin_journey((140, 100), "exploring distant land", 4000);
        sim.tick_count = 4000 + follower as u64;
        let spatial = SpatialIndex::build(&sim.organisms, 10);

        sim.fall_in_behind_leader(follower, &spatial);

        let journey = sim.organisms[follower]
            .journey
            .clone()
            .expect("the follower sets out");
        assert_eq!(journey.target, (140, 100));
        assert!(journey.description.starts_with("travelling behind"));
    }

    #[test]
    fn care_visits_and_expired_expeditions_never_recruit_followers() {
        let mut s = Simulation::new(93);
        s.organisms.truncate(2);
        adult(&mut s, 0, 100., 100.);
        adult(&mut s, 1, 101., 100.);
        s.tick_count = 4001;
        s.organisms[0].is_leader = true;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        for (label, when) in [
            ("visiting family", 4000),
            ("chasing a thief", 4000),
            ("on an expedition", 0),
        ] {
            s.organisms[0].begin_journey((130, 100), label, when);
            s.fall_in_behind_leader(1, &spatial);
            assert!(s.organisms[1].journey.is_none());
        }
    }

    #[test]
    fn long_expeditions_require_supplies_and_a_willing_companion() {
        let mut s = Simulation::new(94);
        s.organisms.truncate(2);
        adult(&mut s, 0, 100., 100.);
        adult(&mut s, 1, 101., 100.);
        s.tick_count = 4001;
        s.organisms[0].is_leader = true;
        let id = s.organisms[0].id.to_string();
        s.organisms[0].begin_journey((180, 100), "on an expedition", 4000);
        let spatial = SpatialIndex::build(&s.organisms, 10);
        s.organisms[1].traits.curiosity = 0.1;
        s.organisms[1].inv_water = 0;
        s.fall_in_behind_leader(1, &spatial);
        assert!(s.organisms[1].journey.is_none());
        s.organisms[1].inv_food = 2;
        s.organisms[1].inv_water = 2;
        s.organisms[1].org_trust.insert(id.clone(), -0.4);
        s.fall_in_behind_leader(1, &spatial);
        assert!(s.organisms[1].journey.is_none());
        s.organisms[1].org_trust.insert(id, 0.6);
        s.fall_in_behind_leader(1, &spatial);
        assert_eq!(s.organisms[1].journey.as_ref().unwrap().target, (180, 100));
    }

    #[test]
    fn a_leader_who_is_not_travelling_leaves_the_others_alone() {
        let mut sim = Simulation::new(93);
        sim.organisms.truncate(3);
        let (leader, follower) = (0, 1);
        adult(&mut sim, leader, 100.0, 100.0);
        adult(&mut sim, follower, 103.0, 100.0);
        sim.organisms[leader].is_leader = true;
        sim.tick_count = 4000 + follower as u64;
        let spatial = SpatialIndex::build(&sim.organisms, 10);

        sim.fall_in_behind_leader(follower, &spatial);

        assert!(sim.organisms[follower].journey.is_none());
    }
}
