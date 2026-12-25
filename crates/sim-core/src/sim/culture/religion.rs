use super::ports::*;
use super::works::pick_religion_name;
use super::works::{Religion, ReligionKind};
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use rand::RngExt;

pub(crate) fn tick_religion_schism(sim: &mut impl World) {
    use rand::RngExt;
    let mut counts: HashMap<String, u32> = HashMap::default();
    for o in sim.guests().iter().filter(|o| o.alive()) {
        if let Some(rid) = o.heritage().faith() {
            *counts.entry(rid.to_string()).or_insert(0) += 1;
        }
    }
    // `max_by_key` returns the *last* maximum in iteration order, so a tie
    // between equally-followed faiths was resolved by HashMap order. Break
    // ties on the religion id.
    let big = counts
        .iter()
        .filter(|(_, n)| **n >= 12)
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)));
    let Some((parent_id, _)) = big else {
        return;
    };
    let parent_id = parent_id.clone();
    if sim.draws().random::<f32>() >= 0.05 {
        return;
    }
    let Some(parent) = sim.culture().religions.iter().find(|r| r.id == parent_id) else {
        return;
    };
    let kind = parent.kind;
    let parent_name = parent.name.clone();

    let converts: Vec<usize> = sim
        .guests()
        .iter()
        .enumerate()
        .filter(|(_, o)| o.alive() && o.heritage().faith() == Some(parent_id.as_str()))
        .map(|(i, _)| i)
        .collect();
    let mut chosen: Vec<usize> = Vec::new();
    for i in converts {
        if sim.draws().random::<f32>() < 0.4 {
            chosen.push(i);
        }
    }
    if chosen.len() == counts.get(&parent_id).copied().unwrap_or(0) as usize {
        chosen.pop();
    }
    if chosen.len() < 3 {
        return;
    }

    let founder_lineage = sim.guests()[chosen[0]].lineage_id();
    let tick = sim.now();
    let name_seed = tick.wrapping_add(chosen.len() as u64).wrapping_add(7);
    let sect_id = create_religion(sim, kind, &founder_lineage, tick, name_seed);
    for &i in &chosen {
        sim.guests_mut()[i].heritage_mut().follow(Some(sect_id.clone()));
    }
    recount_religion_adherents(sim);
    let sect_name = sim
        .culture()
        .religions
        .iter()
        .find(|religion| religion.id == sect_id)
        .map(|religion| religion.name.clone())
        .unwrap_or_else(|| sect_id.clone());
    let line = format!(
        "\u{271D}\u{FE0F} A schism splits {}: the {} sect breaks away with {} believers.",
        parent_name,
        sect_name,
        chosen.len()
    );
    sim.event(tick, "religion", Who::Named("world"), &line);
    sim.add_headline((tick, line));
}

pub(crate) fn tick_religion_founding(sim: &mut impl World) {
    // Sorted: this loop draws from `sim.draws()` per candidate kind, so
    // HashSet order changed which faiths were founded and shifted the
    // shared RNG stream.
    let mut lineages: Vec<String> = sim
        .guests()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    lineages.sort();
    for lid in lineages {
        let pop = sim.population(&lid);
        if pop < 5 {
            continue;
        }
        let era = sim.era(&lid);
        let existing_for_lineage: Vec<&Religion> = sim
            .culture()
            .religions
            .iter()
            .filter(|r| r.founder_lineage == lid)
            .collect();
        if existing_for_lineage.len() >= 2 {
            continue;
        }
        let recent = existing_for_lineage
            .iter()
            .map(|r| r.founded_tick)
            .max()
            .unwrap_or(0);
        if recent > 0 && sim.now().saturating_sub(recent) < 4_000 {
            continue;
        }
        let existing_kinds: HashSet<ReligionKind> = existing_for_lineage.iter().map(|r| r.kind).collect();
        let candidates = [
            ReligionKind::Animism,
            ReligionKind::Polytheism,
            ReligionKind::Monotheism,
            ReligionKind::Philosophical,
            ReligionKind::Secular,
        ];
        for k in candidates {
            if k.era_unlock() <= era && !existing_kinds.contains(&k) && sim.draws().random::<f32>() < 0.08 {
                let Some(founder_idx) = sim
                    .guests()
                    .iter()
                    .position(|o| o.alive() && o.lineage_id() == lid && o.heritage().faith().is_none())
                    .or_else(|| {
                        sim.guests()
                            .iter()
                            .position(|o| o.alive() && o.lineage_id() == lid)
                    })
                else {
                    break;
                };
                let tick = sim.now();
                let name_seed = tick.wrapping_add(lid.len() as u64);
                let id = create_religion(sim, k, &lid, tick, name_seed);
                sim.guests_mut()[founder_idx]
                    .heritage_mut()
                    .follow(Some(id.clone()));
                let h = sim.guests_mut()[founder_idx].heritage_mut();
                h.devotion(h.piety().max(0.30));
                recount_religion_adherents(sim);
                let name = sim
                    .culture()
                    .religions
                    .iter()
                    .find(|religion| religion.id == id)
                    .map(|religion| religion.name.clone())
                    .unwrap_or_else(|| id.clone());
                sim.event(
                    tick,
                    "religion_founded",
                    Who::Named(&lid),
                    &format!("founded {} ({})", name, k.name()),
                );
                let entry_msg = format!("our people founded {}", name);
                for o in sim.guests_mut().iter_mut() {
                    if !o.alive() || o.lineage_id() != lid {
                        continue;
                    }
                    o.log_life(tick, "civ", entry_msg.clone());
                }
                break;
            }
        }
    }
}

/// How much more readily the undecided take up their tribe's own faith where it is the state religion.
const STATE_RELIGION_PULL: f32 = 1.5;

pub(crate) fn tick_religion_adherents(sim: &mut impl World) {
    if sim.culture().religions.is_empty() {
        return;
    }
    let mut adherents_by_id: crate::hashing::FxHashMap<String, u32> = crate::hashing::FxHashMap::default();
    for o in sim.guests().iter().filter(|o| o.alive()) {
        if let Some(rid) = o.heritage().faith() {
            *adherents_by_id.entry(rid.to_string()).or_insert(0) += 1;
        }
    }
    let mut religion_by_lineage: crate::hashing::FxHashMap<String, String> =
        crate::hashing::FxHashMap::default();
    for r in sim.culture().religions.iter() {
        religion_by_lineage
            .entry(r.founder_lineage.clone())
            .or_insert(r.id.clone());
    }
    let total_followers: u32 = adherents_by_id.values().sum();
    // Tie-break on the religion id: `max_by_key` returns the last maximum in
    // iteration order, so undecided organisms converted to a
    // hash-order-dependent faith.
    let dominant: Option<(String, u32)> = adherents_by_id
        .iter()
        .max_by(|a, b| a.1.cmp(b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(id, n)| (id.clone(), *n));
    let convert_chance = 0.005f32;
    // A state religion draws the undecided to the tribe's own faith.
    for i in 0..sim.guests().len() {
        let org = &sim.guests()[i];
        if !org.alive() {
            continue;
        }
        if org.heritage().faith().is_some() {
            continue;
        }
        let social = org.social_tendency();
        if let Some(rid) = religion_by_lineage.get(org.lineage_id().as_str()) {
            let pull = if sim.state_religion(org.lineage_id().as_str()) {
                STATE_RELIGION_PULL
            } else {
                1.0
            };
            if sim.draws().random::<f32>() < convert_chance * pull * (0.4 + social) {
                let org = &mut sim.guests_mut()[i];
                org.heritage_mut().follow(Some(rid.clone()));
                let level = 0.20 + org.social_tendency() * 0.20;
                org.heritage_mut().devotion(level);
                *adherents_by_id.entry(rid.to_string()).or_insert(0) += 1;
                continue;
            }
        }
        if let Some((did, dn)) = dominant.as_ref() {
            if *dn >= 3 && total_followers > 0 {
                let share = (*dn as f32 / total_followers as f32).min(0.9);
                if sim.draws().random::<f32>() < convert_chance * (0.4 + social) * (0.5 + share) {
                    let org = &mut sim.guests_mut()[i];
                    org.heritage_mut().follow(Some(did.clone()));
                    let level = 0.15 + org.social_tendency() * 0.20;
                    org.heritage_mut().devotion(level);
                    *adherents_by_id.entry(did.clone()).or_insert(0) += 1;
                }
            }
        }
    }
    for r in sim.culture_mut().religions.iter_mut() {
        r.adherents = adherents_by_id.get(&r.id).copied().unwrap_or(0);
    }
    forget_empty_faiths(sim);
}

/// A tribe that has died out holds no land and keeps no home: its claims
/// stayed on the territory map, and counted towards contested ground, long
/// after the last of its people was gone.
pub(crate) fn forget_vanished_tribes(sim: &mut impl World) {
    let living: HashSet<String> = sim
        .guests()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    sim.release_land(&living);
}

/// Ticks a faith lingers with no one keeping it before it is forgotten.
pub(crate) const FAITH_FORGOTTEN_TICKS: u64 = 3_000;

/// A faith nobody keeps any more fades from the world. Before this every
/// faith ever founded stayed on the books: an old world counted 68 of them
/// for nine living tribes.
pub(crate) fn forget_empty_faiths(sim: &mut impl World) {
    let now = sim.now();
    let mut forgotten: Vec<String> = Vec::new();
    let state = sim.culture_mut();
    for r in &state.religions {
        if r.adherents > 0 {
            state.faith_empty_since.swap_remove(&r.id);
            continue;
        }
        let since = *state.faith_empty_since.entry(r.id.clone()).or_insert(now);
        if now.saturating_sub(since) >= FAITH_FORGOTTEN_TICKS {
            forgotten.push(r.id.clone());
        }
    }
    if forgotten.is_empty() {
        return;
    }
    let names: Vec<String> = state
        .religions
        .iter()
        .filter(|r| forgotten.contains(&r.id))
        .map(|r| r.name.clone())
        .collect();
    state.religions.retain(|r| !forgotten.contains(&r.id));
    for id in &forgotten {
        state.faith_empty_since.swap_remove(id);
    }
    for name in names {
        sim.event(
            now,
            "life",
            Who::Named(&name),
            "was forgotten: no one keeps the faith any more",
        );
    }
}

pub(crate) fn tick_religion_effects(sim: &mut impl World) {
    if sim.culture().religions.is_empty() {
        return;
    }
    let temple_anchors: Vec<(f32, f32, Option<String>)> = sim
        .venues()
        .iter()
        .filter(|b| {
            b.is_operational()
                && matches!(
                    b.kind(),
                    BuildingKind::Temple
                        | BuildingKind::Cathedral
                        | BuildingKind::Shrine
                        | BuildingKind::Mosque
                        | BuildingKind::Synagogue
                        | BuildingKind::Pagoda
                )
        })
        .map(|b| {
            let (fw, fh) = b.footprint();
            (
                b.x() as f32 + fw as f32 / 2.0,
                b.y() as f32 + fh as f32 / 2.0,
                b.owner_lineage().map(String::from),
            )
        })
        .collect();

    for org in sim.guests_mut().iter_mut() {
        if !org.alive() || org.heritage().faith().is_none() {
            continue;
        }
        let mut near_temple = false;
        for (tx, ty, lid) in &temple_anchors {
            if let Some(lid) = lid {
                if lid != &org.lineage_id() {
                    continue;
                }
            }
            if (org.x() - tx).abs() + (org.y() - ty).abs() <= 6.0 {
                near_temple = true;
                break;
            }
        }
        let bonus = if near_temple { 0.02 } else { 0.005 };
        let level = (org.heritage().piety() + 0.003).min(1.0);
        org.heritage_mut().devotion(level);
        org.set_comfort((org.comfort() + bonus).min(1.0));
        if near_temple {
            org.set_loneliness((org.loneliness() - 0.005).max(0.0));
        }
    }

    let tick = sim.now();
    let mut milestone_events: Vec<(String, String)> = Vec::new();
    for r in sim.culture_mut().religions.iter_mut() {
        let new = r.adherents;
        let last = r.last_milestone.unwrap_or(0);
        let bands: &[u32] = &[10, 25, 50, 100, 250, 500, 1000];
        let mut crossed: Option<u32> = None;
        for b in bands {
            if new >= *b && last < *b {
                crossed = Some(*b);
            }
        }
        if let Some(b) = crossed {
            r.last_milestone = Some(b);
            milestone_events.push((
                r.name.clone(),
                format!("the faith of {} reached {} followers", r.name, b),
            ));
        }
    }
    for (name, detail) in milestone_events {
        sim.event(tick, "religion", Who::Named(&name), &detail);
    }
}

fn allocate_religion_id(sim: &mut impl World) -> String {
    let mut sequence = sim.culture_mut().next_religion_id.max(1);
    loop {
        let id = format!("rel{sequence}");
        sequence = sequence.wrapping_add(1).max(1);
        if sim
            .culture_mut()
            .religions
            .iter()
            .all(|religion| religion.id != id)
        {
            sim.culture_mut().next_religion_id = sequence;
            return id;
        }
    }
}

pub(crate) fn create_religion(
    sim: &mut impl World,
    kind: ReligionKind,
    founder_lineage: &str,
    founded_tick: u64,
    name_seed: u64,
) -> String {
    let id = allocate_religion_id(sim);
    let base_name = pick_religion_name(name_seed).to_string();
    let mut name = if sim
        .culture()
        .religions
        .iter()
        .any(|religion| religion.name == base_name)
    {
        format!("{base_name} {id}")
    } else {
        base_name.clone()
    };
    let mut suffix = 2_u32;
    while sim
        .culture_mut()
        .religions
        .iter()
        .any(|religion| religion.name == name)
    {
        name = format!("{base_name} {id}-{suffix}");
        suffix = suffix.saturating_add(1);
    }
    sim.culture_mut().religions.push(Religion {
        id: id.clone(),
        kind,
        name,
        founded_tick,
        founder_lineage: founder_lineage.to_string(),
        adherents: 0,
        last_milestone: None,
    });
    id
}

pub(crate) fn recount_religion_adherents(sim: &mut impl World) {
    let (people, culture) = sim.congregation();
    let mut counts: HashMap<&str, u32> = HashMap::default();
    for religion_id in people
        .iter()
        .filter(|organism| organism.alive())
        .filter_map(|organism| organism.heritage().faith())
    {
        *counts.entry(religion_id).or_insert(0) += 1;
    }
    for religion in &mut culture.religions {
        religion.adherents = counts.get(religion.id.as_str()).copied().unwrap_or(0);
    }
}
