use super::*;
use crate::math::DetMath;
use crate::sim::people::ports::*;

pub(crate) fn tick_mood(world: &mut impl World) {
    use crate::organism::memory::{MemoryEntry, MemoryKind};
    let tick = world.now();
    let mut partner_pos: HashMap<String, (f32, f32, String)> = HashMap::default();
    for o in world.people().iter() {
        if o.alive {
            partner_pos.insert(o.id.to_string(), (o.x, o.y, o.name.clone()));
        }
    }
    for i in 0..world.people().len() {
        if !world.people()[i].alive {
            continue;
        }
        let roll: f32 = world.rng().random();
        let org = &mut world.people_mut()[i];
        let grief = (org.grief_ticks as f32 / 900.0).min(1.0);
        let joy = (org.joy_ticks as f32 / 600.0).min(1.0);
        let partner_alive = org
            .partner_id
            .as_ref()
            .map(|p| partner_pos.contains_key(p))
            .unwrap_or(false);
        let hunger_pressure = if org.energy < 0.3 { 0.25 } else { 0.0 };
        let mood = joy * 0.5 + org.comfort * 0.35 + org.health * 0.2 + if partner_alive { 0.15 } else { 0.0 }
            - grief * 0.85
            - org.fear_level * 0.45
            - org.loneliness * 0.35
            - org.boredom * 0.2
            - hunger_pressure;
        org.mood = mood.clamp(-1.5, 1.5);

        if tick < org.directive_until {
            continue;
        }
        if mood < -0.75 && roll < 0.30 {
            org.directive = "isolate".to_string();
            org.directive_until = tick + 300;
            org.think("everything feels heavy — I need to be alone", tick);
            if roll < 0.15 {
                org.memories.insert(
                    MemoryEntry::new(
                        MemoryKind::Episode,
                        "a darkness settled over me and I withdrew from everyone",
                        tick,
                    )
                    .with_salience(0.7)
                    .with_emotion(-2),
                );
                org.log_life(
                    tick,
                    "hardship",
                    "withdrew beneath a weight of sorrow".to_string(),
                );
            }
        } else if mood < crate::organism::organism::LOW_SPIRITS && roll < 0.35 {
            if org.fear_level > 0.5 {
                org.directive = "seek_help".to_string();
                org.directive_until = tick + 240;
                org.think("I can't face this alone", tick);
            } else {
                org.directive = "rest".to_string();
                org.directive_until = tick + 240;
                org.think("worn thin — I need rest", tick);
            }
        } else if mood > 0.55 && roll < 0.30 {
            if org.loneliness > 0.35 || org.boredom > 0.45 {
                org.directive = "socialize".to_string();
                org.directive_until = tick + 240;
                org.think("feeling light — I want company", tick);
            } else if org.traits.curiosity > 0.6 {
                org.directive = "explore".to_string();
                org.directive_until = tick + 240;
                org.think("a good day to see what's beyond the ridge", tick);
            }
        }

        if partner_alive && mood > -0.35 && roll > 0.55 {
            if let Some(pid) = org.partner_id.clone() {
                if let Some(&(px, py, ref pname)) = partner_pos.get(&pid) {
                    let dist = (px - org.x).abs() + (py - org.y).abs();
                    if dist > MISSED_FROM && seek_partner(org, (px as i32, py as i32), tick) {
                        org.think(&format!("I miss {} — going to find them", pname), tick);
                    }
                }
            }
        }
    }
}

const MISSED_FROM: f32 = 30.0;

fn seek_partner(org: &mut crate::organism::organism::Organism, partner_at: (i32, i32), tick: u64) -> bool {
    use crate::organism::mind::{Intent, Purpose};
    if org.intent.is_some_and(|intent| {
        !intent.purpose.is_leisure() || (intent.purpose == Purpose::Company && tick < intent.until)
    }) {
        return false;
    }
    let here = (org.x as i32, org.y as i32);
    org.intent = Some(Intent::new(
        Purpose::Company,
        here,
        partner_at,
        2,
        None,
        "going to find the one I miss",
        tick,
    ));
    true
}

pub(crate) fn tick_jealousy_rivalries(world: &mut impl World) {
    let n = world.people().len();
    if n == 0 {
        return;
    }
    // Only jealous orgs need a neighborhood scan; a spatial index turns
    // the old full O(N^2) rival search into an ~8-radius bucket query.
    let any_jealous = world.people().iter().any(|o| o.alive && o.jealousy >= 0.4);
    if !any_jealous {
        return;
    }
    let spatial = world.around(8);
    let mut buf: Vec<usize> = Vec::with_capacity(32);
    let mut attitude_drops: Vec<(usize, String, f32)> = Vec::new();
    for i in 0..n {
        let o = &world.people()[i];
        if !o.alive || o.jealousy < 0.4 {
            continue;
        }
        let (my_x, my_y) = (o.x, o.y);
        let my_lid = o.lineage_id.as_str();
        spatial.query_into(my_x as i32, my_y as i32, 8, &mut buf);
        for &j in buf.iter() {
            if j == i {
                continue;
            }
            let other = &world.people()[j];
            if !other.alive || other.lineage_id == my_lid {
                continue;
            }
            if (other.x - my_x).abs() + (other.y - my_y).abs() > 8.0 {
                continue;
            }
            attitude_drops.push((i, other.lineage_id.to_string(), -0.004));
            break;
        }
    }
    for (idx, rival_lid, delta) in attitude_drops {
        world.people_mut()[idx].resent(rival_lid.into(), -delta);
    }
}

fn curiosity_angle(hash: u64, tick: u64) -> f32 {
    ((hash ^ tick.wrapping_mul(0x9E37_79B9_7F4A_7C15)) % 6283) as f32 * 0.001
}

pub(crate) fn tick_curiosity_exploration(world: &mut impl World) {
    let now = world.now();
    let n = world.people().len();
    if n == 0 {
        return;
    }
    for i in 0..n {
        let o = &mut world.people_mut()[i];
        if o.alive && o.is_rooted() {
            take_a_day_out(world, i);
            continue;
        }
        if !o.alive || o.curiosity_drive < 0.6 || o.wander_target.is_some() {
            continue;
        }
        if o.energy < 0.5 {
            continue;
        }
        let hash =
            o.id.bytes()
                .fold(0u64, |a, b| a.wrapping_mul(31).wrapping_add(b as u64));
        let angle = curiosity_angle(hash, now);
        let dist = 200.0 + o.curiosity_drive * 350.0;
        let tx = (o.x + angle.det_sin() * dist).round() as i32;
        let ty = (o.y + angle.det_cos() * dist).round() as i32;
        o.wander_target = Some(Map::clamp(tx, ty));
        o.curiosity_drive = (o.curiosity_drive * 0.4).max(0.0);
    }
}

/// How far a settled person's curiosity builds before they go: home and work keep it lower than a roamer's.
const ITCHING_TO_GO: f32 = 0.15;
/// How curious by nature someone settled is who takes a day out, and how many places they weigh up.
const CURIOUS: f32 = 0.55;
const PLACES_THOUGHT_OF: usize = 6;

/// People with a home and work do not roam, but the curious among them now and then take a day to see what lies
/// further off, and come home when they have.
fn take_a_day_out(world: &mut impl World, i: usize) {
    use crate::organism::mind::{Purpose, DAY};
    use crate::sim::people::age_stage::AgeStage;
    use crate::sim::people::wander::{find_distant_land_target, set_out_to_explore};
    let now = world.now();
    let o = &world.people()[i];
    // They leave in the morning, to be back by dark. This is looked at every 200 ticks: the last of these is the one.
    let morning = (60..=200).contains(&(now % DAY));
    let free = o.journey.is_none()
        && o.wander_target.is_none()
        && o.intent
            .is_none_or(|intent| intent.purpose.is_leisure() || intent.purpose == Purpose::Work)
        && now >= o.settled_until
        && !o.pregnant
        && o.grief_ticks == 0
        && matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult);
    let fit = o.energy > 0.6 && o.hydration > 0.6 && o.health > 0.7 && o.fear_level < 0.3;
    if !morning || !free || !fit || o.curiosity_drive < ITCHING_TO_GO || o.traits.curiosity < CURIOUS {
        return;
    }
    let (x, y) = (o.x as i32, o.y as i32);
    // They go where there is a fairly straight way, not to a far shore or round a mountain.
    let Some((target, way)) = (0..PLACES_THOUGHT_OF).find_map(|_| {
        let target = find_distant_land_target(world, x, y, 49, 70)?;
        let straight = (target.0 - x).abs().max((target.1 - y).abs()) as usize;
        let way = world.dry_way((x, y), target)?;
        (way.len() <= straight + straight / 5).then_some((target, way))
    }) else {
        return;
    };
    set_out_to_explore(world, i, target);
    let o = &mut world.people_mut()[i];
    if o.journey.is_some() {
        o.route.get_mut().remember(target, way);
        o.intent = None;
        o.curiosity_drive *= 0.4;
    }
}

pub(crate) fn tick_hopeful_aspiration(world: &mut impl World) {
    // What they say they want, and the calling it makes of them: the calling is what shapes how they live.
    let wishes = [
        ("to build a great hall", "builder"),
        ("to remember every name", "connector"),
        ("to never be hungry again", "provider"),
        ("to keep my kin safe", "warrior"),
        ("to see the far shore", "wanderer"),
        ("to write our story down", "sage"),
        ("to learn the night sky", "seeker"),
        ("to be remembered well", "artist"),
    ];
    let mut decided = Vec::new();
    let (_, people, rng) = world.settling();
    for o in people.iter_mut() {
        if !o.alive || o.age < 600 {
            continue;
        }
        if !o.aspiration.is_empty() {
            continue;
        }
        if o.hope < 0.65 {
            continue;
        }
        let r: f32 = rng.random();
        if r > 0.001 {
            continue;
        }
        let (wish, calling) = wishes[rng.random_range(0..wishes.len())];
        o.aspiration = calling.to_string();
        decided.push((o.name.clone(), wish));
    }
    for (name, wish) in decided {
        world.event("aspiration", &name, &format!("decided: {}", wish));
    }
}

pub(crate) fn tick_awe_marvels(world: &mut impl World) {
    use crate::organism::memory::{MemoryEntry, MemoryKind};
    let tick = world.now();
    if !world.is_night() {
        return;
    }
    let (_, people, rng) = world.settling();
    for o in people.iter_mut() {
        if !o.alive || o.awe < 0.55 {
            continue;
        }
        let r: f32 = rng.random();
        if r > 0.008 {
            continue;
        }
        let entry = MemoryEntry::new(
            MemoryKind::Episode,
            "I marvelled at the stars tonight — the world felt impossibly large",
            tick,
        )
        .with_salience(0.7)
        .with_emotion(2);
        o.memories.insert(entry);
        o.spiritual = (o.spiritual + 0.04).min(1.0);
    }
}

pub(crate) fn tick_gratitude_sharing(world: &mut impl World) {
    let n = world.people().len();
    if n == 0 {
        return;
    }
    let transfers = gratitude_transfers(world.people(), || world.around(8));
    for (gi, ri, e, h) in transfers {
        world.people_mut()[gi].energy = (world.people()[gi].energy - e).max(0.0);
        world.people_mut()[gi].hydration = (world.people()[gi].hydration - h).max(0.0);
        world.people_mut()[ri].energy = (world.people()[ri].energy + e).min(1.0);
        world.people_mut()[ri].hydration = (world.people()[ri].hydration + h).min(1.0);
        world.people_mut()[gi].gratitude = (world.people()[gi].gratitude * 0.7).max(0.0);
        world.people_mut()[ri].joy_ticks = (world.people()[ri].joy_ticks + 8).min(1200);
        let gname = world.people()[gi].name.clone();
        world.event("gift", &gname, "shared their food with kin");
    }
}

type Transfer = (usize, usize, f32, f32);

fn gratitude_givers(
    organisms: &[crate::organism::organism::Organism],
) -> Vec<(usize, &str, f32, f32, f32, f32)> {
    organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive && o.gratitude > 0.5 && o.energy > 0.5)
        .map(|(i, o)| (i, o.lineage_id.as_str(), o.x, o.y, o.energy, o.hydration))
        .collect()
}

fn gratitude_transfers<I: Nearby>(
    organisms: &[crate::organism::organism::Organism],
    around: impl FnOnce() -> I,
) -> Vec<Transfer> {
    let givers = gratitude_givers(organisms);
    if givers.is_empty() {
        return Vec::new();
    }
    let index = around();
    let mut near = Vec::new();
    let mut transfers = Vec::new();
    for &(gi, lid, gx, gy, ge, gh) in &givers {
        index.query_into(gx as i32, gy as i32, 4, &mut near);
        let first = near
            .iter()
            .copied()
            .filter(|&j| {
                let o = &organisms[j];
                o.alive
                    && j != gi
                    && (o.x - gx).abs() + (o.y - gy).abs() <= 3.0
                    && ((o.energy < 0.3 && ge > 0.55) || (o.hydration < 0.3 && gh > 0.55))
                    && o.lineage_id == lid
            })
            .min();
        if let Some(j) = first {
            if organisms[j].energy < 0.3 && ge > 0.55 {
                transfers.push((gi, j, 0.05, 0.0));
            } else {
                transfers.push((gi, j, 0.0, 0.05));
            }
        }
    }
    transfers
}

#[cfg(test)]
fn gratitude_transfers_reference(organisms: &[crate::organism::organism::Organism]) -> Vec<Transfer> {
    let mut transfers = Vec::new();
    for (gi, lid, gx, gy, ge, gh) in gratitude_givers(organisms) {
        for (j, o) in organisms.iter().enumerate() {
            if !o.alive || j == gi || o.lineage_id != lid {
                continue;
            }
            if (o.x - gx).abs() + (o.y - gy).abs() > 3.0 {
                continue;
            }
            if o.energy < 0.3 && ge > 0.55 {
                transfers.push((gi, j, 0.05, 0.0));
                break;
            }
            if o.hydration < 0.3 && gh > 0.55 {
                transfers.push((gi, j, 0.0, 0.05));
                break;
            }
        }
    }
    transfers
}

pub(crate) fn tick_anger_outbursts(world: &mut impl World) {
    use crate::organism::memory::{MemoryEntry, MemoryKind};
    let tick = world.now();
    let (_, people, rng) = world.settling();
    for o in people.iter_mut() {
        if !o.alive || o.anger < 0.5 {
            continue;
        }
        let r: f32 = rng.random();
        if r > 0.05 {
            continue;
        }
        let entry = MemoryEntry::new(
            MemoryKind::Episode,
            "I lost my temper — words I cannot take back",
            tick,
        )
        .with_salience(0.7)
        .with_emotion(-2);
        o.memories.insert(entry);
        o.fear_level = (o.fear_level + 0.05).min(1.0);
        o.regret = (o.regret + 0.15).min(1.0);
        o.anger = (o.anger * 0.4).max(0.0);
    }
}

pub(crate) fn tick_mood_contagion(world: &mut impl World) {
    let spatial = world.around(10);
    let snapshot: Vec<(usize, f32, f32, String)> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive)
        .map(|(i, o)| (i, o.x, o.y, o.lineage_id.to_string()))
        .collect();
    let mut deltas: Vec<(usize, i32, i32, f32)> = Vec::with_capacity(snapshot.len());
    let mut buf: Vec<usize> = Vec::with_capacity(16);
    for (i, x, y, lid) in &snapshot {
        buf.clear();
        spatial.query_into(*x as i32, *y as i32, 3, &mut buf);
        let mut kin_joy: u32 = 0;
        let mut kin_grief: u32 = 0;
        for &j in buf.iter() {
            if j == *i {
                continue;
            }
            let o = &world.people()[j];
            if !o.alive || o.lineage_id != *lid {
                continue;
            }
            if (o.x - x).abs() + (o.y - y).abs() > 3.0 {
                continue;
            }
            kin_joy = kin_joy.saturating_add(o.joy_ticks);
            kin_grief = kin_grief.saturating_add(o.grief_ticks);
        }
        let mut djoy = 0i32;
        let mut dgrief = 0i32;
        let mut dcomf = 0.0f32;
        if kin_joy > 600 {
            dgrief -= 1;
            djoy += 4;
            dcomf += 0.002;
        }
        if kin_grief > 200 {
            djoy -= 2;
            dcomf -= 0.001;
        }
        if djoy != 0 || dgrief != 0 || dcomf != 0.0 {
            deltas.push((*i, djoy, dgrief, dcomf));
        }
    }
    for (i, djoy, dgrief, dcomf) in deltas {
        let me = &mut world.people_mut()[i];
        if djoy < 0 {
            me.joy_ticks = me.joy_ticks.saturating_sub((-djoy) as u32);
        } else if djoy > 0 {
            me.joy_ticks = (me.joy_ticks + djoy as u32).min(1200);
        }
        if dgrief < 0 {
            me.grief_ticks = me.grief_ticks.saturating_sub((-dgrief) as u32);
        } else if dgrief > 0 {
            me.grief_ticks = (me.grief_ticks + dgrief as u32).min(400);
        }
        if dcomf != 0.0 {
            me.comfort = (me.comfort + dcomf).clamp(0.0, 1.0);
        }
    }
}

#[cfg(test)]
#[path = "mood_curiosity_tests.rs"]
mod curiosity_tests;

#[cfg(test)]
#[path = "mood_gratitude_tests.rs"]
mod gratitude_tests;

#[cfg(test)]
#[path = "mood_tests.rs"]
mod tests;
