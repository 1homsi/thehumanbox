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
use crate::sim::people::daily_work::spot_still_good;
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::ports::*;
use crate::sim::people::wander::is_good_land_target;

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

fn grid_pos(world: &impl World, idx: usize) -> (i32, i32) {
    (world.people()[idx].x as i32, world.people()[idx].y as i32)
}

/// An idle person with a rival within three tiles steps away from them.
pub(crate) fn keep_away_from_rivals(
    world: &mut impl World,
    idx: usize,
    org_idx_by_id: &FxHashMap<crate::intern::Sym, usize>,
) {
    let tick = world.now();
    if !world.on_minute(10, idx as u64) {
        return;
    }
    {
        let o = &world.people()[idx];
        if !o.alive || o.journey.is_some() || o.wander_target.is_some() {
            return;
        }
    }
    let here = grid_pos(world, idx);
    let nearest_rival = world.people()[idx]
        .org_trust
        .iter()
        .filter(|(_, &v)| v <= RIVAL_TRUST)
        .filter_map(|(id, _)| org_idx_by_id.get(id.as_str()).copied())
        .filter(|&r| r != idx && world.people()[r].alive)
        .map(|r| (chebyshev(here, grid_pos(world, r)), r))
        .filter(|(d, _)| *d <= KEEP_AWAY)
        .min();
    let Some((_, rival)) = nearest_rival else {
        return;
    };
    let there = grid_pos(world, rival);
    let mut dx = (here.0 - there.0).signum();
    let dy = (here.1 - there.1).signum();
    if dx == 0 && dy == 0 {
        dx = if idx.is_multiple_of(2) { 1 } else { -1 };
    }
    let target = (
        (here.0 + dx * STEP_AWAY).clamp(5, WIDTH as i32 - 5),
        (here.1 + dy * STEP_AWAY).clamp(5, HEIGHT as i32 - 5),
    );
    if set_outing_target(world, idx, target) {
        let name = short(&world.people()[rival].name).to_string();
        world.people_mut()[idx].think(&format!("keeping away from {name}"), tick);
    }
}

fn free_for_visit(world: &impl World, idx: usize) -> bool {
    use super::age_stage::AgeStage;
    let o = &world.people()[idx];
    o.alive
        && !matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
        && o.journey.is_none()
        && o.mounted_vehicle().is_none()
        && o.water_ticks == 0
        && !world.on_construction(o.id)
        && o.work.is_none()
        && o.wander_target.is_none()
        && o.intent.is_none()
        && o.energy >= 0.55
        && o.hydration >= 0.55
        && o.health >= 0.6
        && o.fear_level < 0.4
        && o.infection() < 0.2
}

/// Reserve adjacent places so two moving friends do not chase each other's old position.
pub(crate) fn walk_to_a_friend(
    world: &mut impl World,
    idx: usize,
    ids: &FxHashMap<crate::intern::Sym, usize>,
) {
    use crate::organism::mind::{Intent, Purpose};
    let tick = world.now();
    if world.people()[idx].visiting.is_some() {
        continue_visit(world, idx, ids);
        return;
    }
    if !world.on_minute(100, idx as u64)
        || world.is_night()
        || world.weather_kind() >= 2
        || world.people()[idx].friends.is_empty()
        || !free_for_visit(world, idx)
    {
        return;
    }
    let me = &world.people()[idx];
    // Sociable or lonely people seek company more often. Others still check on grieving friends.
    let eager = me.loneliness > 0.55 || me.traits.social_tendency > 0.7;
    let here = grid_pos(world, idx);
    let friend = me
        .friends
        .keys()
        .filter_map(|id| ids.get(id.as_str()).copied())
        .filter(|&j| j != idx && free_for_visit(world, j))
        .filter_map(|j| {
            let other = &world.people()[j];
            let distance = chebyshev(here, grid_pos(world, j));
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
            let mutual = other.friends.contains_key(me.id.as_str());
            let bond = me.org_trust.get(other.id.as_str()).copied().unwrap_or_default();
            Some((
                other.grief_ticks == 0,
                !need,
                !mutual,
                distance - (bond * 6.) as i32,
                j,
            ))
        })
        .min();
    let Some((_, _, _, _, j)) = friend else { return };
    let there = grid_pos(world, j);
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
        (is_good_land_target(world, a.0, a.1)
            && is_good_land_target(world, b.0, b.1)
            && !me.route.borrow().recently_blocked(a)
            && !world.people()[j].route.borrow().recently_blocked(b))
        .then_some((a, b))
    }) else {
        return;
    };
    for (who, peer, from, to) in [(idx, j, here, a), (j, idx, there, b)] {
        let other = &world.people()[peer];
        let thought = if other.grief_ticks > 0 {
            "checking on a grieving friend"
        } else {
            "meeting a friend"
        };
        let name = short(&other.name).to_string();
        let peer_id = other.id;
        let o = &mut world.people_mut()[who];
        o.visiting = Some(peer_id);
        o.intent = Some(Intent::new(Purpose::Company, from, to, 0, Some(17), thought, tick).staying(56));
        o.think(&format!("going to see {name}"), tick);
    }
}

fn continue_visit(world: &mut impl World, idx: usize, ids: &FxHashMap<crate::intern::Sym, usize>) {
    use crate::organism::mind::Purpose;
    let o = &world.people()[idx];
    let visiting = |o: &crate::organism::organism::Organism| {
        o.alive
            && o.intent
                .is_some_and(|i| i.purpose == Purpose::Company && i.stays && world.now() < i.until)
            && o.energy >= 0.42
            && o.hydration >= 0.38
            && o.fear_level < 0.5
            && o.health >= 0.5
            && o.infection() < 0.2
            && o.mounted_vehicle().is_none()
            && o.journey.is_none()
            && !world.is_night()
            && world.weather_kind() < 2
    };
    let peer = o.visiting.and_then(|id| ids.get(&id).copied()).filter(|&j| {
        let other = &world.people()[j];
        j != idx
            && other.visiting == Some(o.id)
            && visiting(other)
            && visiting(o)
            && ![(o, other), (other, o)]
                .iter()
                .any(|(a, b)| a.org_trust.get(b.id.as_str()).is_some_and(|&v| v <= RIVAL_TRUST))
    });
    let Some(j) = peer else {
        let me = &mut world.people_mut()[idx];
        me.visiting = None;
        if me
            .intent
            .is_some_and(|i| i.purpose == Purpose::Company && i.stays)
        {
            me.intent = None;
        }
        return;
    };
    if chebyshev(grid_pos(world, idx), grid_pos(world, j)) > 1 {
        return;
    }
    let other = &world.people()[j];
    let thought = if other.grief_ticks > 0 {
        "comforting a friend"
    } else if o.grief_ticks > 0 {
        "remembering someone together"
    } else if o.traits.curiosity > 0.65 {
        "asking about the day"
    } else {
        "catching up with a friend"
    };
    let now = world.now();
    let me = &mut world.people_mut()[idx];
    let intent = me.intent.as_mut().unwrap();
    if intent.thought != "meeting a friend" && intent.thought != "checking on a grieving friend" {
        return;
    }
    intent.thought = thought;
    intent.until = now + 18;
    me.loneliness = (me.loneliness - 0.12).max(0.0);
    me.boredom = (me.boredom - 0.10).max(0.0);
    me.grief_ticks = me.grief_ticks.saturating_sub(12);
    me.think(thought, now);
    receive_visit_help(world, idx, j);
}

/// Each guest listens once on arrival. A tip starts with low confidence:
/// it cannot spread again until the listener has tried it personally.
fn receive_visit_help(world: &mut impl World, listener: usize, friend: usize) {
    use crate::organism::skills::Skill;
    let me = &world.people()[listener];
    let peer = &world.people()[friend];
    let peer_id = peer.id.to_string();
    let tip = [
        Skill::Fishing,
        Skill::Foraging,
        Skill::Quarrying,
        Skill::Woodcutting,
    ]
    .into_iter()
    .filter_map(|skill| {
        let (spot, sure) = peer.skills.good_spot(skill)?;
        if sure < 0.5
            || me.skills.dreads(skill)
            || me.skills.good_spot(skill).is_some()
            || chebyshev(grid_pos(world, listener), spot) > 26
            || !spot_still_good(world, skill, spot)
        {
            return None;
        }
        Some((skill, spot, sure + me.skills.feeling(skill)))
    })
    .max_by(|a, b| a.2.total_cmp(&b.2));
    let water = me.water() == 0 && me.hydration < 0.6 && peer.water() >= 2 && peer.hydration >= 0.65;
    let food = !water && me.food() == 0 && me.energy < 0.6 && peer.food() >= 2 && peer.energy >= 0.65;
    if water {
        world.people_mut()[friend].take_water(1);
        world.people_mut()[listener].add_water(1);
    } else if food {
        world.people_mut()[friend].take_food(1);
        world.people_mut()[listener].add_food(1);
    }
    let me = &mut world.people_mut()[listener];
    if let Some((skill, spot, _)) = tip {
        me.skills.note_spot(skill, spot, true);
    }
    let trust = me.org_trust.entry(peer_id).or_default();
    *trust = (*trust + if water || food { 0.07 } else { 0.025 }).min(1.);
}

/// Two unpartnered people of one sex who head for the same mate become rivals.
pub(crate) fn mark_mate_rivals(
    world: &mut impl World,
    idx: usize,
    mate_at: (i32, i32),
    spatial: &impl Nearby,
) {
    let my_sex = world.people()[idx].sex;
    let here = grid_pos(world, idx);
    let competitors: Vec<usize> = spatial
        .query(here.0, here.1, COMPETE_RANGE)
        .into_iter()
        .filter(|&i| i != idx)
        .filter(|&i| {
            let o = &world.people()[i];
            o.alive
                && o.sex == my_sex
                && o.partner_id.is_none()
                && o.age > 1000
                && o.wander_target.is_some_and(|wt| chebyshev(wt, mate_at) <= 3)
        })
        .collect();
    let tick = world.now();
    for other in competitors {
        let (my_id, my_name) = (world.people()[idx].id, world.people()[idx].name.clone());
        let (their_id, their_name) = (world.people()[other].id, world.people()[other].name.clone());
        for (who, rival_id, rival_name) in [
            (idx, their_id, their_name.clone()),
            (other, my_id, my_name.clone()),
        ] {
            let trust = world.people_mut()[who]
                .org_trust
                .entry(rival_id.to_string())
                .or_insert(0.0);
            *trust = trust.min(COMPETITOR_TRUST);
            world.people_mut()[who].log_life_rel(
                tick,
                "rivalry",
                format!("competing with {rival_name} for the same person"),
                Some(rival_id.to_string()),
                Some(rival_name),
            );
        }
    }
}

#[cfg(test)]
#[path = "relations_tests.rs"]
mod tests;
