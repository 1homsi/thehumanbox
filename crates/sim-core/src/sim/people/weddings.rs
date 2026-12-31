//! Weddings. When two people pair, the people of their tribe who are already close to the couple's home come over
//! to see it: up to `GUESTS` adults within `GUEST_REACH` tiles walk to the home and stand near the couple for a
//! while (their thought reads "at a wedding"). Only people already near walk, so the tribe does not bunch up.
//!
//! A marriage across two tribes binds them: both peoples think better of each other, and two tribes on bad terms
//! make peace for a time.

use super::age_stage::AgeStage;
use super::family_outings::{chebyshev, spread};
use crate::sim::people::family_outings::set_outing_target;
use crate::sim::people::ports::*;

/// At most this many guests come to a wedding.
const GUESTS: usize = 6;
/// Only people this close to the home (in tiles) come over.
const GUEST_REACH: i32 = 8;
/// How much warmer each person of two tribes joined by a marriage feels toward the other tribe.
const MARRIAGE_WARMTH: f32 = 0.12;
/// Two tribes this cold toward each other (on average) make peace when one of theirs marries one of the other's.
const WEDDING_PEACE_BELOW: f32 = -0.2;

/// `a` and `b` have married: if they are of two tribes, the tribes are bound.
pub(crate) fn join_tribes_by_marriage(world: &mut impl World, a: usize, b: usize) {
    let (la, lb) = (world.people()[a].lineage_id, world.people()[b].lineage_id);
    if la == lb || la.is_empty() || lb.is_empty() {
        return;
    }
    let tick = world.now();
    let members = |lineage: &str| -> Vec<usize> {
        world
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && o.lineage_id == lineage)
            .map(|(i, _)| i)
            .collect()
    };
    let (ma, mb) = (members(&la), members(&lb));
    let mood_a = world.mood_toward(&ma, &lb);
    let mood_b = world.mood_toward(&mb, &la);
    for &i in &ma {
        world.people_mut()[i].update_attitude(&lb, MARRIAGE_WARMTH);
    }
    for &i in &mb {
        world.people_mut()[i].update_attitude(&la, MARRIAGE_WARMTH);
    }
    world.remember_marriage(&la, &lb, 0.06);
    // Each people takes a word of the other's home; the couple learn the rest living together.
    world.loan_word(&la, &lb);
    world.loan_word(&lb, &la);
    let (na, nb) = (world.tribe_name(&la), world.tribe_name(&lb));
    let couple = format!("{} and {}", world.people()[a].name, world.people()[b].name);
    let hostile = (mood_a + mood_b) / 2.0 < WEDDING_PEACE_BELOW;
    let detail = if hostile && world.make_peace(&la, &lb, tick + 3000) {
        format!("the marriage of {couple} brings peace between the {na} and the {nb}")
    } else {
        format!("the {na} and the {nb} are joined by the marriage of {couple}")
    };
    world.event("wedding", &na, &detail);
}

/// Invite both families, including close friends who live across the border.
/// Failed trips do not count against the guest limit.
pub(crate) fn gather_wedding(world: &mut impl World, a: usize, b: usize) {
    let tick = world.now();
    let home = (world.people()[a].home_x as i32, world.people()[a].home_y as i32);
    let lineage = world.people()[a].lineage_id;
    let hosts = [world.people()[a].id.to_string(), world.people()[b].id.to_string()];
    let mut guests = Vec::new();
    for (i, o) in world.people().iter().enumerate() {
        // Distance first: it rules out nearly everyone in a big world, and kinship and trust are slow to look up.
        let d = chebyshev((o.x as i32, o.y as i32), home);
        if d > GUEST_REACH * 2
            || i == a
            || i == b
            || !o.alive
            || o.intent.is_some()
            || o.shift.is_some()
            || o.mounted_vehicle().is_some()
            || o.infection() >= 0.4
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
            let host = &world.people()[member];
            let hostile = |v: Option<&f32>| v.is_some_and(|&t| t <= super::relations::RIVAL_TRUST);
            rival |= hostile(o.org_trust.get(host.id.as_str())) || hostile(host.org_trust.get(o.id.as_str()));
            if super::lessons::close_kin(o, host) {
                rank = 0;
            } else if host.friends.contains_key(o.id.as_str()) || o.friends.contains_key(host.id.as_str()) {
                rank = rank.min(1);
            } else if o.lineage_id == host.lineage_id {
                rank = rank.min(2);
            }
        }
        if rival || rank == 3 {
            continue;
        }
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
        if set_outing_target(world, i, target) || set_outing_target(world, i, home) {
            let guest = &mut world.people_mut()[i];
            guest.begin_journey(guest.wander_target.unwrap(), "going to a wedding", tick);
            if let Some(trip) = guest.journey.as_mut() {
                trip.wedding = Some(hosts.clone());
            }
            came += 1;
        }
    }
    if came > 0 {
        let name = world
            .known_name(lineage.as_str())
            .cloned()
            .unwrap_or_else(|| "A tribe".to_string());
        let detail = format!("a wedding at home: {came} guests set out to meet the couple");
        world.event("wedding", &name, &detail);
    }
}

/// The journey is consumed by the caller. A gift is optional, comes from
/// savings and changes hands only when the couple are there to receive it.
pub(crate) fn arrive_at_wedding(world: &mut impl World, guest: usize, hosts: &[String; 2]) {
    let visitor = &world.people()[guest];
    if !visitor.alive || visitor.infection() >= 0.4 || visitor.fear_level > 0.5 {
        return;
    }
    let at = (visitor.x as i32, visitor.y as i32);
    let locate = |id: &str| {
        world
            .people()
            .iter()
            .position(|o| o.alive && o.id == id && chebyshev(at, (o.x as i32, o.y as i32)) <= 4)
    };
    let (Some(a), Some(b)) = (locate(&hosts[0]), locate(&hosts[1])) else {
        return;
    };
    if a == b
        || guest == a
        || guest == b
        || world.people()[a].partner_id.as_deref() != Some(hosts[1].as_str())
        || world.people()[b].partner_id.as_deref() != Some(hosts[0].as_str())
    {
        return;
    }
    let guest_id = visitor.id.to_string();
    let gift = visitor.wealth() > 5 && visitor.energy > 0.6 && visitor.hydration > 0.5;
    let couple = format!("{} and {}", world.people()[a].name, world.people()[b].name);
    let recipient = if world.people()[a].wealth() <= world.people()[b].wealth() {
        a
    } else {
        b
    };
    if gift && world.people()[recipient].wealth() < u32::MAX {
        world.people_mut()[guest].spend(1);
        world.people_mut()[recipient].earn(1);
    }
    for host in [a, b] {
        let o = &mut world.people_mut()[host];
        let trust = o.org_trust.entry(guest_id.clone()).or_default();
        *trust = (*trust + 0.06).min(1.);
        o.joy_ticks = o.joy_ticks.saturating_add(30).min(1200);
    }
    let now = world.now();
    let o = &mut world.people_mut()[guest];
    o.joy_ticks = o.joy_ticks.saturating_add(120).min(1200);
    o.loneliness = (o.loneliness - 0.12).max(0.);
    o.think("at a wedding", now);
    o.log_life(now, "event", format!("celebrated the wedding of {couple}"));
}

#[cfg(test)]
#[path = "weddings_tests.rs"]
mod tests;
