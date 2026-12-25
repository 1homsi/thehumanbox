//! Weddings. When two people pair, the people of their tribe who are already close to the couple's home come over
//! to see it: up to `GUESTS` adults within `GUEST_REACH` tiles walk to the home and stand near the couple for a
//! while (their thought reads "at a wedding"). Only people already near walk, so the tribe does not bunch up.
//!
//! A marriage across two tribes binds them: both peoples think better of each other, and two tribes on bad terms
//! make peace for a time.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::simulation::Simulation;

/// At most this many guests come to a wedding.
const GUESTS: usize = 6;
/// Only people this close to the home (in tiles) come over.
const GUEST_REACH: i32 = 8;
/// How much warmer each person of two tribes joined by a marriage feels toward the other tribe.
const MARRIAGE_WARMTH: f32 = 0.12;
/// Two tribes this cold toward each other (on average) make peace when one of theirs marries one of the other's.
const WEDDING_PEACE_BELOW: f32 = -0.2;

impl Simulation {
    /// `a` and `b` have married: if they are of two tribes, the tribes are bound.
    pub(crate) fn join_tribes_by_marriage(&mut self, a: usize, b: usize) {
        use crate::sim::war::warfare::{establish_treaty, has_active_treaty, tribe_mood, TreatyKind};
        let (la, lb) = (self.organisms[a].lineage_id, self.organisms[b].lineage_id);
        if la == lb || la.is_empty() || lb.is_empty() {
            return;
        }
        let tick = self.tick_count;
        let members = |lineage: &str| -> Vec<usize> {
            self.organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| o.alive && o.lineage_id == lineage)
                .map(|(i, _)| i)
                .collect()
        };
        let (ma, mb) = (members(&la), members(&lb));
        let mood_a = tribe_mood(&self.organisms, &ma)
            .get(lb.as_str())
            .copied()
            .unwrap_or(0.0);
        let mood_b = tribe_mood(&self.organisms, &mb)
            .get(la.as_str())
            .copied()
            .unwrap_or(0.0);
        for &i in &ma {
            self.organisms[i].update_attitude(&lb, MARRIAGE_WARMTH);
        }
        for &i in &mb {
            self.organisms[i].update_attitude(&la, MARRIAGE_WARMTH);
        }
        self.remember_both(&la, &lb, crate::sim::war::relations::MemoryKind::Marriage, 0.06);
        // Each people takes a word of the other's home; the couple learn the rest living together.
        self.loan_word(&la, &lb);
        self.loan_word(&lb, &la);
        let (na, nb) = (self.tribe_name(&la), self.tribe_name(&lb));
        let couple = format!("{} and {}", self.organisms[a].name, self.organisms[b].name);
        let hostile = (mood_a + mood_b) / 2.0 < WEDDING_PEACE_BELOW;
        let detail = if hostile
            && !has_active_treaty(&self.war.treaties, &la, &lb, tick)
            && establish_treaty(
                &mut self.war.treaties,
                &mut self.organisms,
                &la,
                &lb,
                TreatyKind::NonAggression,
                tick,
                tick + 3000,
            ) {
            format!("the marriage of {couple} brings peace between the {na} and the {nb}")
        } else {
            format!("the {na} and the {nb} are joined by the marriage of {couple}")
        };
        crate::sim::nature::world_events::push_event(&mut self.events, tick, "wedding", &na, &detail);
    }

    /// Invite both families, including close friends who live across the border.
    /// Failed trips do not count against the guest limit.
    pub(crate) fn gather_wedding(&mut self, a: usize, b: usize) {
        let tick = self.tick_count;
        let home = (self.organisms[a].home_x as i32, self.organisms[a].home_y as i32);
        let lineage = self.organisms[a].lineage_id;
        let hosts = [self.organisms[a].id.to_string(), self.organisms[b].id.to_string()];
        let mut guests = Vec::new();
        for (i, o) in self.organisms.iter().enumerate() {
            if i == a
                || i == b
                || !o.alive
                || o.intent.is_some()
                || o.shift.is_some()
                || o.mounted_vehicle.is_some()
                || o.sickness.infection() >= 0.4
                || o.water_ticks > 0
                || o.journey.is_some()
                || o.wander_target.is_some()
                || o.energy < 0.35
                || o.hydration < 0.35
                || o.fear_level > 0.5
                || matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
            {
                continue;
            }
            let mut rank = 3;
            let mut rival = false;
            for member in [a, b] {
                let host = &self.organisms[member];
                let hostile = |v: Option<&f32>| v.is_some_and(|&t| t <= super::relations::RIVAL_TRUST);
                rival |=
                    hostile(o.org_trust.get(host.id.as_str())) || hostile(host.org_trust.get(o.id.as_str()));
                if super::lessons::close_kin(o, host) {
                    rank = 0;
                } else if host.friends.contains_key(o.id.as_str()) || o.friends.contains_key(host.id.as_str())
                {
                    rank = rank.min(1);
                } else if o.lineage_id == host.lineage_id {
                    rank = rank.min(2);
                }
            }
            if rival || rank == 3 {
                continue;
            }
            let here = (o.x as i32, o.y as i32);
            let d = chebyshev(here, home);
            if d <= if rank < 2 { GUEST_REACH * 2 } else { GUEST_REACH } {
                guests.push((rank, d, i));
            }
        }
        guests.sort_unstable();
        let mut came = 0usize;
        for (_, _, i) in guests {
            if came == GUESTS {
                break;
            }
            let target = (home.0 + spread(i, tick, 11, 2), home.1 + spread(i, tick, 12, 2));
            if self.set_outing_target(i, target) || self.set_outing_target(i, home) {
                let guest = &mut self.organisms[i];
                guest.begin_journey(guest.wander_target.unwrap(), "going to a wedding", tick);
                if let Some(trip) = guest.journey.as_mut() {
                    trip.wedding = Some(hosts.clone());
                }
                came += 1;
            }
        }
        if came > 0 {
            let name = self
                .tribes
                .lineage_names
                .get(lineage.as_str())
                .cloned()
                .unwrap_or_else(|| "A tribe".to_string());
            let detail = format!("a wedding at home: {came} guests set out to meet the couple");
            crate::sim::nature::world_events::push_event(&mut self.events, tick, "wedding", &name, &detail);
        }
    }

    /// The journey is consumed by the caller. A gift is optional, comes from
    /// savings and changes hands only when the couple are there to receive it.
    pub(crate) fn arrive_at_wedding(&mut self, guest: usize, hosts: &[String; 2]) {
        let visitor = &self.organisms[guest];
        if !visitor.alive || visitor.sickness.infection() >= 0.4 || visitor.fear_level > 0.5 {
            return;
        }
        let at = (visitor.x as i32, visitor.y as i32);
        let locate = |id: &str| {
            self.organisms
                .iter()
                .position(|o| o.alive && o.id == id && chebyshev(at, (o.x as i32, o.y as i32)) <= 4)
        };
        let (Some(a), Some(b)) = (locate(&hosts[0]), locate(&hosts[1])) else {
            return;
        };
        if a == b
            || guest == a
            || guest == b
            || self.organisms[a].partner_id.as_deref() != Some(hosts[1].as_str())
            || self.organisms[b].partner_id.as_deref() != Some(hosts[0].as_str())
        {
            return;
        }
        let guest_id = visitor.id.to_string();
        let gift = visitor.wealth > 5 && visitor.energy > 0.6 && visitor.hydration > 0.5;
        let couple = format!("{} and {}", self.organisms[a].name, self.organisms[b].name);
        let recipient = if self.organisms[a].wealth <= self.organisms[b].wealth {
            a
        } else {
            b
        };
        if gift && self.organisms[recipient].wealth < u32::MAX {
            self.organisms[guest].wealth -= 1;
            self.organisms[recipient].wealth += 1;
        }
        for host in [a, b] {
            let o = &mut self.organisms[host];
            let trust = o.org_trust.entry(guest_id.clone()).or_default();
            *trust = (*trust + 0.06).min(1.);
            o.joy_ticks = o.joy_ticks.saturating_add(30).min(1200);
        }
        let o = &mut self.organisms[guest];
        o.joy_ticks = o.joy_ticks.saturating_add(120).min(1200);
        o.loneliness = (o.loneliness - 0.12).max(0.);
        o.think("at a wedding", self.tick_count);
        o.log_life(
            self.tick_count,
            "event",
            format!("celebrated the wedding of {couple}"),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    /// Eight adults of one tribe on open grass around (100, 100): the couple are 0 and 1 at home.
    fn village() -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(8);
        for x in 80..=130 {
            for y in 80..=120 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = "clan".into();
            o.energy = 0.9;
            o.hydration = 0.9;
            o.health = 0.9;
            o.age = 2000;
            o.max_age = 4000;
            o.journey = None;
            o.wander_target = None;
            o.home_x = 100.0;
            o.home_y = 100.0;
            o.x = 100.0 + i as f32;
            o.y = 100.0;
            o.fear_level = 0.0;
        }
        sim.organisms[0].x = 100.0;
        sim.organisms[1].x = 101.0;
        sim.organisms[7].x = 125.0;
        sim.organisms[7].home_x = 125.0;
        sim
    }

    /// The village split in two tribes, river (0..4) and hill (4..8), with every
    /// one feeling `attitude` toward the other tribe.
    fn two_tribes(attitude: f32) -> Simulation {
        let mut sim = village();
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
            o.lineage_attitudes.clear();
            let other = if i < 4 { "hill" } else { "river" };
            o.lineage_attitudes.insert(other.into(), attitude);
        }
        sim
    }

    #[test]
    fn a_marriage_between_tribes_at_odds_brings_peace() {
        use crate::sim::war::warfare::has_active_treaty;
        let mut sim = two_tribes(-0.5);
        sim.join_tribes_by_marriage(0, 4);
        assert!(has_active_treaty(
            &sim.war.treaties,
            "river",
            "hill",
            sim.tick_count
        ));
        assert!(sim
            .events
            .iter()
            .any(|e| e.detail.contains("brings peace between")));
        let warmer = sim.organisms[5].attitude_toward("river");
        assert!(warmer > -0.5, "{warmer}");
    }

    #[test]
    fn a_marriage_between_friendly_tribes_joins_them_without_a_treaty() {
        use crate::sim::war::warfare::has_active_treaty;
        let mut sim = two_tribes(0.2);
        sim.join_tribes_by_marriage(0, 4);
        assert!(!has_active_treaty(
            &sim.war.treaties,
            "river",
            "hill",
            sim.tick_count
        ));
        assert!(sim
            .events
            .iter()
            .any(|e| e.detail.contains("are joined by the marriage of")));
    }

    #[test]
    fn a_marriage_within_a_tribe_binds_no_tribes() {
        let mut sim = village();
        let before = sim.events.len();
        sim.join_tribes_by_marriage(0, 1);
        assert_eq!(sim.events.len(), before);
    }

    #[test]
    fn neighbours_come_to_the_wedding_and_far_people_stay() {
        let mut sim = village();
        sim.gather_wedding(0, 1);
        let near = sim.organisms[2].wander_target.expect("a neighbour comes over");
        assert!(chebyshev(near, (100, 100)) <= 3, "target {near:?}");
        assert!(sim.organisms[7].wander_target.is_none(), "someone far off stays");
        assert!(sim.organisms[0].wander_target.is_none(), "the couple do not walk");
    }

    #[test]
    fn wedding_trip_survives_a_save_and_gift_changes_hands_once_at_arrival() {
        let mut s = village();
        s.organisms[0].partner_id = Some(s.organisms[1].id.to_string());
        s.organisms[1].partner_id = Some(s.organisms[0].id.to_string());
        s.organisms[0].wealth = 3;
        s.organisms[1].wealth = 0;
        s.organisms[2].wealth = 6;
        s.gather_wedding(0, 1);
        let saved = serde_json::to_string(&s.organisms[2].journey).unwrap();
        s.organisms[2].journey = serde_json::from_str(&saved).unwrap();
        assert_eq!(s.organisms[2].wealth, 6);
        let target = s.organisms[2].journey.as_ref().unwrap().target;
        s.organisms[2].x = target.0 as f32;
        s.organisms[2].y = target.1 as f32;
        s.validate_or_assign_wander_target(2, None, None);
        assert!(s.organisms[2].journey.is_none());
        assert_eq!(s.organisms[2].wealth, 5);
        assert_eq!(s.organisms[1].wealth, 1);
        assert_eq!(s.organisms[0].wealth, 3);
        assert!(s.organisms[2]
            .life_log
            .iter()
            .any(|e| e.text.contains("celebrated the wedding")));
    }

    #[test]
    fn both_families_and_distant_friends_can_come_but_rivals_stay_away() {
        let mut s = two_tribes(0.);
        s.organisms[7].x = 114.;
        let friend = s.organisms[7].id.to_string();
        s.organisms[0].friends.insert(friend, "friend".into());
        let rival = s.organisms[2].id.to_string();
        s.organisms[4].org_trust.insert(rival, -0.8);
        s.gather_wedding(0, 4);
        assert!(s.organisms[7].journey.is_some());
        assert!(s.organisms[5].journey.is_some());
        assert!(s.organisms[1].journey.is_some());
        assert!(s.organisms[2].journey.is_none());
    }

    #[test]
    fn cancelled_wedding_cannot_collect_a_gift() {
        let mut s = village();
        s.organisms[2].wealth = 9;
        s.gather_wedding(0, 1);
        let target = s.organisms[2].journey.as_ref().unwrap().target;
        s.organisms[2].x = target.0 as f32;
        s.organisms[2].y = target.1 as f32;
        s.organisms[0].alive = false;
        s.validate_or_assign_wander_target(2, None, None);
        assert_eq!(s.organisms[2].wealth, 9);
        assert!(!s.organisms[2]
            .life_log
            .iter()
            .any(|e| e.text.contains("celebrated the wedding")));
    }

    #[test]
    fn no_more_than_six_guests_come() {
        let mut sim = village();
        sim.gather_wedding(0, 1);
        let guests = sim.organisms.iter().filter(|o| o.wander_target.is_some()).count();
        assert!(guests <= GUESTS, "guests {guests}");
    }

    #[test]
    fn a_guest_who_arrived_since_their_last_turn_still_joins_the_wedding() {
        for stride in [1, 256] {
            for (late, joins) in [(false, true), (true, false)] {
                let mut s = village();
                s.pace.stride = stride;
                s.organisms[0].partner_id = Some(s.organisms[1].id.to_string());
                s.organisms[1].partner_id = Some(s.organisms[0].id.to_string());
                s.gather_wedding(0, 1);
                let trip = s.organisms[2].journey.clone().unwrap();
                (s.organisms[2].x, s.organisms[2].y) = (trip.target.0 as f32, trip.target.1 as f32);
                s.tick_count = trip.expires_at + s.turn_every() - 2 + u64::from(late);
                s.validate_or_assign_wander_target(2, None, None);
                let joined = s.organisms[2]
                    .life_log
                    .iter()
                    .any(|e| e.text.contains("celebrated the wedding"));
                assert_eq!(joined, joins, "stride {stride}, late {late}");
            }
        }
    }
}
