//! Friends and rivals in everyday life.
//!
//! A rival is someone whose personal trust toward you has fallen to
//! `RIVAL_TRUST` or below, the same line the card uses. Rivalries come from
//! arguments, and from two people going after the same mate (see
//! `mark_mate_rivals`). A rival who is close by is stepped away from, and a
//! person who is not courting anyone never picks a rival to court. Friends who
//! have drifted apart walk to each other now and then.

use super::family_outings::chebyshev;
use crate::hashing::FxHashMap;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::world::grid::{HEIGHT, WIDTH};

/// Personal trust at or below this is a rivalry.
pub(crate) const RIVAL_TRUST: f32 = -0.2;
/// The trust two people competing for the same mate end up with toward each other.
pub(crate) const COMPETITOR_TRUST: f32 = -0.25;
/// Rivals this close step away from each other.
const KEEP_AWAY: i32 = 3;
/// How far a person steps away from a rival.
const STEP_AWAY: i32 = 7;
/// Friends further apart than this (in tiles) may walk to each other when idle.
const FRIEND_NEAR: i32 = 8;
/// Friends further apart than this are not worth the walk.
const FRIEND_FAR: i32 = 30;
/// Competitors for a mate must be within this many tiles of the person.
const COMPETE_RANGE: i32 = 30;

fn short(name: &str) -> &str {
    crate::text::prefix_chars(name, 4)
}

impl Simulation {
    fn grid_pos(&self, idx: usize) -> (i32, i32) {
        (self.organisms[idx].x as i32, self.organisms[idx].y as i32)
    }

    /// An idle person with a rival within three tiles steps away from them.
    pub(crate) fn keep_away_from_rivals(
        &mut self,
        idx: usize,
        org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
    ) {
        let tick = self.tick_count;
        if !self.on_minute(10, idx as u64) {
            return;
        }
        {
            let o = &self.organisms[idx];
            if !o.alive || o.journey.is_some() || o.wander_target.is_some() {
                return;
            }
        }
        let here = self.grid_pos(idx);
        let nearest_rival = self.organisms[idx]
            .org_trust
            .iter()
            .filter(|(_, &v)| v <= RIVAL_TRUST)
            .filter_map(|(id, _)| org_idx_by_id.get(id.as_str()).copied())
            .filter(|&r| r != idx && self.organisms[r].alive)
            .map(|r| (chebyshev(here, self.grid_pos(r)), r))
            .filter(|(d, _)| *d <= KEEP_AWAY)
            .min();
        let Some((_, rival)) = nearest_rival else {
            return;
        };
        let there = self.grid_pos(rival);
        let mut dx = (here.0 - there.0).signum();
        let dy = (here.1 - there.1).signum();
        if dx == 0 && dy == 0 {
            dx = if idx.is_multiple_of(2) { 1 } else { -1 };
        }
        let target = (
            (here.0 + dx * STEP_AWAY).clamp(5, WIDTH as i32 - 5),
            (here.1 + dy * STEP_AWAY).clamp(5, HEIGHT as i32 - 5),
        );
        if self.set_outing_target(idx, target) {
            let name = short(&self.organisms[rival].name).to_string();
            self.organisms[idx].think(&format!("keeping away from {name}"), tick);
        }
    }

    fn free_for_visit(&self, idx: usize) -> bool {
        use super::age_stage::AgeStage;
        let o = &self.organisms[idx];
        o.alive
            && !matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
            && o.journey.is_none()
            && o.mounted_vehicle.is_none()
            && o.water_ticks == 0
            && !self.construction_shift.contains_key(&o.id)
            && o.work.is_none()
            && o.wander_target.is_none()
            && o.intent.is_none()
            && o.energy >= 0.55
            && o.hydration >= 0.55
            && o.health >= 0.6
            && o.fear_level < 0.4
            && o.infection < 0.2
    }

    /// Reserve adjacent places so two moving friends do not chase each other's old position.
    pub(crate) fn walk_to_a_friend(&mut self, idx: usize, ids: &FxHashMap<crate::intern::Sym, usize>) {
        use crate::organism::mind::{Intent, Purpose};
        let tick = self.tick_count;
        if self.organisms[idx].visiting.is_some() {
            self.continue_visit(idx, ids);
            return;
        }
        if !self.on_minute(100, idx as u64)
            || self.is_night()
            || self.weather.kind >= 2
            || self.organisms[idx].friends.is_empty()
            || !self.free_for_visit(idx)
        {
            return;
        }
        let me = &self.organisms[idx];
        // Sociable or lonely people seek company more often. Others still check on grieving friends.
        let eager = me.loneliness > 0.55 || me.traits.social_tendency > 0.7;
        let here = self.grid_pos(idx);
        let friend = me
            .friends
            .keys()
            .filter_map(|id| ids.get(id.as_str()).copied())
            .filter(|&j| j != idx && self.free_for_visit(j))
            .filter_map(|j| {
                let other = &self.organisms[j];
                let distance = chebyshev(here, self.grid_pos(j));
                if !(FRIEND_NEAR..=FRIEND_FAR).contains(&distance)
                    || me
                        .org_trust
                        .get(other.id.as_str())
                        .is_some_and(|&v| v <= RIVAL_TRUST)
                    || other
                        .org_trust
                        .get(me.id.as_str())
                        .is_some_and(|&v| v <= RIVAL_TRUST)
                {
                    return None;
                }
                let need = other.grief_ticks > 0 || other.loneliness > 0.65;
                if !need && !(tick / 100 + idx as u64).is_multiple_of(if eager { 3 } else { 6 }) {
                    return None;
                }
                Some((!need, distance, j))
            })
            .min();
        let Some((_, _, j)) = friend else { return };
        let there = self.grid_pos(j);
        let middle = ((here.0 + there.0) / 2, (here.1 + there.1) / 2);
        let dx = (there.0 - here.0).signum();
        let dy = (there.1 - here.1).signum();
        let direction = if (there.0 - here.0).abs() >= (there.1 - here.1).abs() {
            (dx, 0)
        } else {
            (0, dy)
        };
        let Some((a, b)) = [0, 1, -1, 2, -2].into_iter().find_map(|n| {
            let a = (middle.0 - direction.1 * n, middle.1 + direction.0 * n);
            let b = (a.0 + direction.0, a.1 + direction.1);
            (self.is_good_land_target(a.0, a.1)
                && self.is_good_land_target(b.0, b.1)
                && !me.route.borrow().recently_blocked(a)
                && !self.organisms[j].route.borrow().recently_blocked(b))
            .then_some((a, b))
        }) else {
            return;
        };
        for (who, peer, from, to) in [(idx, j, here, a), (j, idx, there, b)] {
            let other = &self.organisms[peer];
            let thought = if other.grief_ticks > 0 {
                "checking on a grieving friend"
            } else {
                "meeting a friend"
            };
            let name = short(&other.name).to_string();
            let peer_id = other.id;
            let o = &mut self.organisms[who];
            o.visiting = Some(peer_id);
            o.intent = Some(Intent::new(Purpose::Company, from, to, 0, Some(17), thought, tick).staying(56));
            o.think(&format!("going to see {name}"), tick);
        }
    }

    fn continue_visit(&mut self, idx: usize, ids: &FxHashMap<crate::intern::Sym, usize>) {
        use crate::organism::mind::Purpose;
        let o = &self.organisms[idx];
        let visiting = |o: &crate::organism::organism::Organism| {
            o.alive
                && o.intent
                    .is_some_and(|i| i.purpose == Purpose::Company && i.stays && self.tick_count < i.until)
                && o.energy >= 0.42
                && o.hydration >= 0.38
                && o.fear_level < 0.5
                && o.health >= 0.5
                && o.journey.is_none()
                && !self.is_night()
                && self.weather.kind < 2
        };
        let peer = o.visiting.and_then(|id| ids.get(&id).copied()).filter(|&j| {
            let other = &self.organisms[j];
            other.visiting == Some(o.id) && visiting(other) && visiting(o)
        });
        let Some(j) = peer else {
            let me = &mut self.organisms[idx];
            me.visiting = None;
            if me
                .intent
                .is_some_and(|i| i.purpose == Purpose::Company && i.stays)
            {
                me.intent = None;
            }
            return;
        };
        if chebyshev(self.grid_pos(idx), self.grid_pos(j)) > 1 {
            return;
        }
        let other = &self.organisms[j];
        let thought = if other.grief_ticks > 0 {
            "comforting a friend"
        } else if o.grief_ticks > 0 {
            "remembering someone together"
        } else if o.traits.curiosity > 0.65 {
            "asking about the day"
        } else {
            "catching up with a friend"
        };
        let me = &mut self.organisms[idx];
        let intent = me.intent.as_mut().unwrap();
        if intent.thought != "meeting a friend" && intent.thought != "checking on a grieving friend" {
            return;
        }
        intent.thought = thought;
        intent.until = self.tick_count + 18;
        me.loneliness = (me.loneliness - 0.12).max(0.0);
        me.boredom = (me.boredom - 0.10).max(0.0);
        me.grief_ticks = me.grief_ticks.saturating_sub(12);
        me.think(thought, self.tick_count);
    }

    /// Two unpartnered people of one sex who head for the same mate become rivals.
    pub(crate) fn mark_mate_rivals(&mut self, idx: usize, mate_at: (i32, i32), spatial: &SpatialIndex) {
        let my_sex = self.organisms[idx].sex;
        let here = self.grid_pos(idx);
        let competitors: Vec<usize> = spatial
            .query(here.0, here.1, COMPETE_RANGE)
            .into_iter()
            .filter(|&i| i != idx)
            .filter(|&i| {
                let o = &self.organisms[i];
                o.alive
                    && o.sex == my_sex
                    && o.partner_id.is_none()
                    && o.age > 1000
                    && o.wander_target.is_some_and(|wt| chebyshev(wt, mate_at) <= 3)
            })
            .collect();
        let tick = self.tick_count;
        for other in competitors {
            let (my_id, my_name) = (self.organisms[idx].id, self.organisms[idx].name.clone());
            let (their_id, their_name) = (self.organisms[other].id, self.organisms[other].name.clone());
            for (who, rival_id, rival_name) in [
                (idx, their_id, their_name.clone()),
                (other, my_id, my_name.clone()),
            ] {
                let trust = self.organisms[who]
                    .org_trust
                    .entry(rival_id.to_string())
                    .or_insert(0.0);
                *trust = trust.min(COMPETITOR_TRUST);
                self.organisms[who].log_life_rel(
                    tick,
                    "rivalry",
                    format!("competing with {rival_name} for the same person"),
                    Some(rival_id.to_string()),
                    Some(rival_name),
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    fn open_ground() -> Simulation {
        let mut sim = Simulation::new(71);
        sim.organisms.truncate(4);
        for x in 85..=120 {
            for y in 90..=110 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        for o in &mut sim.organisms {
            o.alive = true;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.journey = None;
            o.wander_target = None;
            o.age = 1500;
            o.max_age = 4000;
        }
        sim
    }

    fn index_of(sim: &Simulation) -> FxHashMap<crate::intern::Sym, usize> {
        sim.organisms.iter().enumerate().map(|(i, o)| (o.id, i)).collect()
    }

    #[test]
    fn a_rival_within_three_tiles_is_stepped_away_from() {
        let mut sim = open_ground();
        sim.organisms[0].x = 100.0;
        sim.organisms[0].y = 100.0;
        sim.organisms[1].x = 102.0;
        sim.organisms[1].y = 100.0;
        let rival_id = sim.organisms[1].id;
        sim.organisms[0].org_trust.insert(rival_id.to_string(), -0.5);
        sim.tick_count = 5000;
        let ids = index_of(&sim);

        sim.keep_away_from_rivals(0, &ids);

        // The rival stands to the east, so the step is to the west.
        assert_eq!(sim.organisms[0].wander_target, Some((93, 100)));
        assert!(sim.organisms[0].thought.starts_with("keeping away from"));
    }

    #[test]
    fn two_people_going_after_the_same_mate_become_rivals() {
        let mut sim = open_ground();
        let (a, b) = (0, 1);
        sim.organisms[a].sex = crate::organism::organism::Sex::Male;
        sim.organisms[b].sex = crate::organism::organism::Sex::Male;
        sim.organisms[a].x = 100.0;
        sim.organisms[a].y = 100.0;
        sim.organisms[b].x = 104.0;
        sim.organisms[b].y = 100.0;
        sim.organisms[a].wander_target = Some((110, 100));
        sim.organisms[b].wander_target = Some((110, 101));
        let spatial = SpatialIndex::build(&sim.organisms, 10);

        sim.mark_mate_rivals(a, (110, 100), &spatial);

        let (a_id, b_id) = (sim.organisms[a].id.to_string(), sim.organisms[b].id.to_string());
        assert!(sim.organisms[a].org_trust[&b_id] <= COMPETITOR_TRUST);
        assert!(sim.organisms[b].org_trust[&a_id] <= COMPETITOR_TRUST);
    }

    #[test]
    fn friends_apart_walk_to_each_other_when_idle() {
        let mut sim = open_ground();
        let (me, friend) = (0, 1);
        sim.organisms[me].x = 100.0;
        sim.organisms[me].y = 100.0;
        sim.organisms[friend].x = 115.0;
        sim.organisms[friend].y = 100.0;
        let friend_id = sim.organisms[friend].id;
        sim.organisms[me]
            .friends
            .insert(friend_id.to_string(), "Friend".into());
        // A tick on this person's visit cadence, when the visit falls on the walk.
        sim.tick_count = 600;
        let ids = index_of(&sim);

        sim.walk_to_a_friend(me, &ids);

        let a = sim.organisms[me].intent.unwrap().target;
        let b = sim.organisms[friend].intent.unwrap().target;
        assert_eq!(chebyshev(a, b), 1);
        assert!(a.0 > 100 && b.0 < 115);
        sim.organisms[me].loneliness = 0.8;
        sim.organisms[friend].grief_ticks = 120;
        sim.walk_to_a_friend(me, &ids);
        assert_eq!(sim.organisms[me].loneliness, 0.8);
        for (i, target) in [(me, a), (friend, b)] {
            sim.organisms[i].x = target.0 as f32;
            sim.organisms[i].y = target.1 as f32;
        }
        sim.walk_to_a_friend(me, &ids);
        sim.walk_to_a_friend(friend, &ids);
        assert_eq!(sim.organisms[me].thought, "comforting a friend");
        assert_eq!(sim.organisms[friend].grief_ticks, 108);
        let after = sim.organisms[me].loneliness;
        assert!(after < 0.8);
        sim.walk_to_a_friend(me, &ids);
        assert_eq!(sim.organisms[me].loneliness, after);
        sim.organisms[friend].hydration = 0.1;
        sim.walk_to_a_friend(me, &ids);
        assert!(sim.organisms[me].intent.is_none());
    }

    #[test]
    fn friends_reach_each_other_during_regular_ticks() {
        let mut sim = open_ground();
        sim.tick_count = 199;
        sim.weather.kind = 0;
        let owner = sim.organisms[0].lineage_id;
        for (i, o) in sim.organisms.iter_mut().take(2).enumerate() {
            o.x = 100. + i as f32 * 15.;
            o.y = 100.;
            o.home_x = o.x;
            o.home_y = o.y;
            o.health = 1.;
            o.fear_level = 0.;
            o.sleep_debt = 0.;
            o.infection = 0.;
            o.lineage_id = owner;
            o.partner_id = None;
            o.specialty = None;
        }
        let id = sim.organisms[1].id;
        sim.organisms[0].friends.insert(id.to_string(), "Friend".into());
        sim.organisms[1].grief_ticks = 150;
        let mut met = false;
        for _ in 0..42 {
            sim.tick();
            let a = &sim.organisms[0];
            let b = &sim.organisms[1];
            eprintln!(
                "visit {} {},{} {},{} {} / {}",
                sim.tick_count, a.x, a.y, b.x, b.y, a.thought, b.thought
            );
            if a.thought == "comforting a friend" && b.thought == "remembering someone together" {
                assert!(chebyshev(sim.grid_pos(0), sim.grid_pos(1)) <= 1);
                met = true;
                break;
            }
        }
        assert!(met);
    }
}
