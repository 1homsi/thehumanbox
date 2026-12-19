use super::*;
use crate::sim::agents::lessons::close_kin;

pub const FOOD_RECIPIENT_ENERGY: f32 = 0.30;

fn parents(o: &Organism) -> impl Iterator<Item = &str> {
    std::iter::once(o.parent_id.as_str())
        .chain(o.father_id.as_deref())
        .filter(|id| !id.is_empty() && *id != "genesis")
}

/// A household bond survives a change of lineage. Unknown parents are
/// missing information, never evidence of siblinghood.
fn close_family(me: &Organism, other: &Organism) -> bool {
    let id = other.id.as_str();
    let mine = me.id.as_str();
    (me.partner_id.as_deref() == Some(id) && other.partner_id.as_deref() == Some(mine))
        || parents(me).any(|p| p == id || parents(other).any(|q| q == p))
        || parents(other).any(|p| p == mine)
}

fn need(o: &Organism, me: &Organism, tick: u64) -> (bool, bool, bool, bool) {
    use crate::sim::age_stage::AgeStage;
    let orphan = o.orphaned_tick > 0
        && (o.orphaned_tick..o.orphaned_tick.saturating_add(600)).contains(&tick)
        && matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child | AgeStage::Teen);
    let stocked = o.inv_food > 0 || o.tools.get("winter_provisions").is_some_and(|&n| n > 0);
    (stocked, o.energy >= 0.12, !orphan, !close_family(me, o))
}

/// Protect people facing immediate starvation before ordinary kin preference.
pub(super) fn food_recipient_order(
    a: &Organism,
    b: &Organism,
    me: &Organism,
    tick: u64,
) -> std::cmp::Ordering {
    need(a, me, tick)
        .cmp(&need(b, me, tick))
        .then_with(|| a.energy.total_cmp(&b.energy))
}

/// The hungry neighbour `org_idx` would feed, if any: kin, named friends and
/// strongly trusted people within reach, ties going to the lowest population index.
/// `candidates` is scratch space for the spatial query.
pub fn pick_food_recipient(
    org_idx: usize,
    organisms: &[Organism],
    spatial: &SpatialIndex,
    tick: u64,
    candidates: &mut Vec<usize>,
) -> Option<usize> {
    let me = &organisms[org_idx];
    let (ox, oy) = (me.x, me.y);
    // The same candidates as `ordered_nearby(.., 6)`: the index is built
    // before movement, so it pads the radius by two. Filtering before the
    // population-order sort keeps the sort to the few who qualify.
    spatial.query_into(ox as i32, oy as i32, 8, candidates);
    candidates.retain(|&i| {
        let o = &organisms[i];
        i != org_idx
            && o.alive
            && o.energy < FOOD_RECIPIENT_ENERGY
            && (o.lineage_id == me.lineage_id
                || close_kin(me, o)
                || close_family(me, o)
                || me.friends.contains_key(o.id.as_str())
                || me.org_trust.get(o.id.as_str()).is_some_and(|&v| v >= 0.55))
            && (o.x - ox).abs() + (o.y - oy).abs() <= 6.0
    });
    candidates.sort_unstable();
    candidates
        .iter()
        .map(|&i| (i, &organisms[i]))
        .min_by(|(_, a), (_, b)| food_recipient_order(a, b, me, tick))
        .map(|(i, _)| i)
}

/// The selection as it was before the scratch buffer and the direct lookups,
/// kept to check the fast path against.
#[cfg(test)]
pub(super) fn pick_food_recipient_reference(
    org_idx: usize,
    organisms: &[Organism],
    spatial: &SpatialIndex,
    tick: u64,
) -> Option<usize> {
    let org_lineage = organisms[org_idx].lineage_id;
    let (ox, oy) = (organisms[org_idx].x, organisms[org_idx].y);

    let friend_ids: crate::hashing::FxHashSet<String> = organisms[org_idx].friends.keys().cloned().collect();
    let high_trust: crate::hashing::FxHashSet<String> = organisms[org_idx]
        .org_trust
        .iter()
        .filter(|(_, &v)| v >= 0.55)
        .map(|(k, _)| k.clone())
        .collect();

    let me = &organisms[org_idx];
    spatial
        .ordered_nearby(organisms, ox, oy, 6)
        .filter(|(i, o)| *i != org_idx && o.alive && o.energy < 0.30)
        .filter(|(_, o)| {
            o.lineage_id == org_lineage
                || close_kin(me, o)
                || close_family(me, o)
                || friend_ids.contains(o.id.as_str())
                || high_trust.contains(o.id.as_str())
        })
        .filter(|(_, o)| (o.x - ox).abs() + (o.y - oy).abs() <= 6.0)
        .min_by_key(|(i, o)| (need(o, me, tick), o.energy.to_bits(), *i))
        .map(|(i, _)| i)
}

pub fn share_food(
    org_idx: usize,
    organisms: &mut [Organism],
    spatial: &SpatialIndex,
    tick: u64,
    events: &mut std::collections::VecDeque<Event>,
    candidates: &mut Vec<usize>,
) -> f32 {
    // Share with hungry kin OR hungry named friends / strong-trust orgs.
    // Recently-orphaned minors get prioritised ahead of all other
    // candidates (they need adoption-tier care, not just food).
    let target_idx = pick_food_recipient(org_idx, organisms, spatial, tick, candidates);

    let Some(ti) = target_idx else {
        return 0.0;
    };

    let target_name = organisms[ti].name.clone();
    let donor = &mut organisms[org_idx];
    if !donor.alive || donor.energy < 0.55 {
        return 0.;
    }
    let share = if donor.inv_food >= 2 {
        donor.inv_food -= 1;
        0.3
    } else {
        let amount = 0.09f32.min(donor.energy - 0.5);
        donor.energy -= amount;
        amount
    };
    organisms[ti].energy = (organisms[ti].energy + share).min(1.0);
    organisms[org_idx].last_fed_kin = tick;

    let org_id2 = organisms[org_idx].id;
    let org_name = organisms[org_idx].name.clone();
    let target_id = organisms[ti].id;
    let t = organisms[ti].org_trust.entry(org_id2.to_string()).or_insert(0.0);
    let before = *t;
    *t = (*t + 0.10).min(1.0);
    let received_trust = *t;
    // A shared meal builds trust both ways, so people who eat together become
    // friends (the friend line is the same one the other bonds use).
    let g = organisms[org_idx]
        .org_trust
        .entry(target_id.to_string())
        .or_insert(0.0);
    *g = (*g + 0.04).min(1.0);
    let given_trust = *g;
    const FRIEND_THRESHOLD: f32 = 0.55;
    if received_trust >= FRIEND_THRESHOLD {
        organisms[ti].add_friend(&org_id2, &org_name, tick);
    }
    if given_trust >= FRIEND_THRESHOLD {
        organisms[org_idx].add_friend(&target_id, &target_name, tick);
    }

    organisms[org_idx].think(
        &format!("sharing food with {}", crate::text::prefix_chars(&target_name, 4)),
        tick,
    );
    let family = close_kin(&organisms[org_idx], &organisms[ti]);
    let rivalry = crate::sim::agents::relations::RIVAL_TRUST;
    if before <= rivalry && received_trust > rivalry {
        organisms[ti].log_life_rel(
            tick,
            "rivalry",
            format!("made peace with {org_name} over a shared meal"),
            Some(org_id2.to_string()),
            Some(org_name.clone()),
        );
        organisms[ti].think("perhaps we can put this behind us", tick);
        organisms[ti].gratitude = (organisms[ti].gratitude + 0.12).min(1.);
    } else {
        organisms[ti].think(
            if family {
                "received food from kin"
            } else {
                "received a shared meal"
            },
            tick,
        );
    }
    share_family_lesson(organisms, org_idx, ti, tick, events);
    organisms[ti].log_event(format!("fed by {}", crate::text::prefix_chars(&org_name, 4)));

    push_event(
        events,
        tick,
        "gift",
        &org_name,
        &format!("fed starving {}", target_name),
    );
    0.025
}

/// A parent can explain how they find food over a shared meal. A remembered
/// site is a lead to investigate, never as reliable as first-hand experience.
fn share_family_lesson(
    people: &mut [Organism],
    giver: usize,
    recipient: usize,
    tick: u64,
    events: &mut std::collections::VecDeque<Event>,
) {
    use crate::organism::skills;
    use crate::sim::age_stage::AgeStage;
    let parent = &people[giver];
    let child = &people[recipient];
    if !matches!(child.age_stage(), AgeStage::Child | AgeStage::Teen)
        || !(child.parent_id == parent.id || child.father_id.as_deref() == Some(parent.id.as_str()))
    {
        return;
    }
    let Some((skill, level)) = parent
        .skills
        .known()
        .into_iter()
        .find(|(s, l)| s.feeds() && *l >= skills::SKILLED)
    else {
        return;
    };
    let before = child.skills.level(skill);
    let apt = skills::aptitude(
        child.age_stage(),
        child.traits.memory_strength,
        child.traits.curiosity,
    );
    let gain = skills::watching_gain(before, level, apt) * 0.5;
    if gain <= 0. {
        return;
    }
    let spot = parent
        .skills
        .good_spot(skill)
        .filter(|(_, certainty)| *certainty >= 0.5);
    let id = parent.id;
    let name = parent.name.clone();
    let child = &mut people[recipient];
    child.skills.set(skill, before + gain);
    if let Some(milestone) = skills::milestone_crossed(before, child.skills.level(skill)) {
        crate::sim::agents::skills::record_milestone(child, skill, milestone, tick, events);
    }
    if let Some((site, _)) = spot {
        if child.skills.good_spot(skill).is_none() && !child.danger_memory.contains_key(&site) {
            child.skills.note_spot(skill, site, true);
        }
    }
    child.think(&format!("learning {} from {name}", skill.name()), tick);
    if before < 0.01 && before + gain >= 0.01 {
        child.log_life_rel(
            tick,
            "learned",
            format!("learned {} over meals with {name}", skill.name()),
            Some(id.to_string()),
            Some(name),
        );
    }
}
