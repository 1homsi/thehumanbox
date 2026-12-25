//! The last few of a tribe that can no longer raise children do not wait
//! alone to die out: they seek a willing household with room to help.
//! Kin and friends can sponsor the whole group. A god who wants the old
//! tribe to go on has to send it newcomers first.

use super::ports::*;

use crate::hashing::FxHashMap;
use crate::math::DetMath;

/// Ticks between checks.
pub(crate) const REFUGE_STEP: u64 = 600;
/// A tribe this small, and unable to have children, seeks refuge.
const REMNANT: usize = 3;
/// A host must be at least this large to take others in.
const HOST_MIN: usize = 6;
/// Farthest a remnant will travel to its hosts, in tiles.
const REFUGE_RANGE: f32 = 60.0;
/// The remnant must not feel worse than this about its hosts.
const MIN_GOODWILL: f32 = -0.2;

#[derive(Default)]
struct Tribe {
    members: Vec<usize>,
    x: f32,
    y: f32,
    women: usize,
    men: usize,
    hungry: usize,
}

pub(crate) fn tick_refugees(world: &mut impl World) {
    let mut tribes: FxHashMap<String, Tribe> = FxHashMap::default();
    for (i, o) in world.people().iter().enumerate().filter(|(_, o)| o.alive()) {
        let t = tribes.entry(o.lineage_id().to_string()).or_default();
        t.members.push(i);
        t.x += o.x();
        t.y += o.y();
        t.hungry += usize::from(o.inv_food() == 0 && o.energy() < 0.4);
        if o.can_have_children() {
            if o.is_woman() {
                t.women += 1;
            } else {
                t.men += 1;
            }
        }
    }
    for t in tribes.values_mut() {
        t.x /= t.members.len() as f32;
        t.y /= t.members.len() as f32;
    }
    let mut remnants: Vec<&String> = tribes
        .iter()
        .filter(|(_, t)| t.members.len() <= REMNANT && (t.women == 0 || t.men == 0))
        .map(|(l, _)| l)
        .collect();
    remnants.sort();

    let mut moves = Vec::new();
    let mut promised = FxHashMap::<String, usize>::default();
    for lineage in remnants {
        let remnant = &tribes[lineage];
        let goodwill = |host: &str| {
            remnant
                .members
                .iter()
                .map(|&i| world.people()[i].attitude_toward(host))
                .sum::<f32>()
                / remnant.members.len() as f32
        };
        let host = tribes
            .iter()
            .filter(|(l, t)| *l != lineage && t.members.len() >= HOST_MIN)
            .filter(|(l, t)| {
                t.hungry * 3 < t.members.len()
                    && goodwill(l) >= MIN_GOODWILL
                    && promised.get(*l).copied().unwrap_or_default() + remnant.members.len()
                        <= t.members.len() / 2
                    && !world.at_war_with(lineage, l)
                    && t.members
                        .iter()
                        .map(|&i| world.people()[i].attitude_toward(lineage))
                        .sum::<f32>()
                        >= MIN_GOODWILL * t.members.len() as f32
            })
            .filter_map(|(l, t)| {
                let sponsor = t
                    .members
                    .iter()
                    .filter_map(|&i| {
                        let o = &world.people()[i];
                        if !o.can_teach()
                            || o.energy() < 0.45
                            || o.health() < 0.5
                            || o.infection() > 0.4
                            || o.attitude_toward(lineage) < MIN_GOODWILL
                        {
                            return None;
                        }
                        let d = (o.x() - remnant.x).det_hypot(o.y() - remnant.y);
                        if d > REFUGE_RANGE {
                            return None;
                        }
                        let mut tie = 2;
                        for &m in &remnant.members {
                            let guest = &world.people()[m];
                            if o.trust_in(guest.id().as_str()) <= -0.2 {
                                return None;
                            }
                            if o.close_kin(guest) {
                                tie = 0;
                            } else if guest.is_friend(o.id().as_str()) || o.is_friend(guest.id().as_str()) {
                                tie = tie.min(1);
                            }
                        }
                        let at = (o.x() as i32, o.y() as i32);
                        let dest = if world.is_good_land_target(at.0, at.1) {
                            at
                        } else {
                            world.nearest_land_from(at.0, at.1, 5)?
                        };
                        Some((tie, d as u32, i, dest))
                    })
                    .min()?;
                Some((sponsor.0, sponsor.1, l, sponsor.2, sponsor.3))
            })
            .min();
        if let Some((_, _, host, sponsor, destination)) = host {
            *promised.entry(host.clone()).or_default() += remnant.members.len();
            moves.push((lineage.clone(), host.clone(), sponsor, destination));
        }
    }

    let now = world.now();
    for (lineage, host, sponsor, (hx, hy)) in moves {
        let sponsor_id = world.people()[sponsor].id().to_string();
        let members = tribes[&lineage].members.clone();
        for &i in &members {
            let o = &mut world.people_mut()[i];
            o.join_people(host.as_str().into());
            o.move_home(hx as f32, hy as f32);
            o.step_down();
            o.trust_more(&sponsor_id, 0.12);
            o.begin_journey((hx, hy), "seeking refuge", now);
        }
        // They were taken in, not wiped out: no dynasty-death notice.
        world.taken_in(&lineage);
        let from = world.tribe_name(&lineage, "a tribe");
        let to = world.tribe_name(&host, "their neighbours");
        let who = if members.len() == 1 {
            format!("The last of the {from} was")
        } else {
            format!("The last {} of the {from} were", members.len())
        };
        world.event("milestone", &from, &format!("found refuge among the {to}"));
        world.headline(format!("\u{1F3D5}\u{FE0F} {who} taken in by the {to}."));
    }
}

#[cfg(test)]
#[path = "refugees_tests.rs"]
mod tests;
