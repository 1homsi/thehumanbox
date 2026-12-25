//! Crop failure. A blight, a swarm of locusts, a flood or a dry spell ruins a tribe's village
//! fields: a ruined field keeps its place and stands dead until it is due, then it is brought in
//! with nothing to show for it. Grain in a granary spoils too: a blight or a flood halves it,
//! a swarm empties it. A granary left empty after a failure, with people going hungry, is a
//! famine, and the chronicle names it.
//!
//! Nothing here draws random numbers: the dry-spell roll is a hash of the plot and the pass, so
//! the same seed still gives the same world.

use super::agriculture::CropKind;
use super::ports::*;
use std::collections::BTreeMap;

use super::village_fields::{irrigated, Tribe, SOW_STEP};

/// Share of unwatered growing fields a dry spell ruins in each village pass, in percent.
const DRY_WILT_PERCENT: u64 = 35;
/// Ticks a spoiled granary stays a famine warning before it is forgotten.
const FAMINE_WINDOW: u64 = 6_000;

/// What struck the fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Blow {
    Blight,
    Locusts,
    Flood,
}

impl Blow {
    fn name(self) -> &'static str {
        match self {
            Blow::Blight => "a blight",
            Blow::Locusts => "the locusts",
            Blow::Flood => "a flood",
        }
    }
}

fn near(points: &[(i32, i32)], x: i32, y: i32, reach: i32) -> bool {
    points
        .iter()
        .any(|&(px, py)| (px - x).abs().max((py - y).abs()) <= reach)
}

/// Ruins the living village fields within `reach` tiles of any of `points`, and spoils the grain
/// of every granary there: a blight or a flood halves it, a swarm empties it. Returns the number
/// of fields ruined. Fields already ruined, and fallow ground, are left as they are.
pub(crate) fn ruin(sim: &mut impl Countryside, points: &[(i32, i32)], reach: i32, blow: Blow) -> usize {
    let now = sim.tick();
    let mut fields: BTreeMap<String, usize> = BTreeMap::new();
    // A crop-specific blight spreads through the most common local crop.
    // Mixed farms keep their other crops. Floods and swarms still cross rows.
    let mut exposed = BTreeMap::new();
    if blow == Blow::Blight {
        for f in sim
            .fields()
            .farms
            .iter()
            .filter(|f| !f.harvested && !f.withered && near(points, f.x, f.y, reach))
        {
            *exposed.entry(f.crop.name()).or_insert(0usize) += 1;
        }
    }
    let affected = exposed
        .into_iter()
        .max_by_key(|&(name, n)| (n, name))
        .map(|(name, _)| name);
    for f in sim.fields_mut().farms.iter_mut() {
        if affected.is_some_and(|name| f.crop.name() != name) {
            continue;
        }
        if f.withered || f.harvested || !near(points, f.x, f.y, reach) {
            continue;
        }
        f.withered = true;
        *fields.entry(f.owner_lineage.clone()).or_insert(0) += 1;
    }
    let mut grain: BTreeMap<String, bool> = BTreeMap::new();
    for b in sim.buildings_mut().iter_mut() {
        if b.kind() != BuildingKind::Granary || !near(points, b.x(), b.y(), reach) {
            continue;
        }
        let Some(owner) = b.owner() else {
            continue;
        };
        match blow {
            Blow::Locusts => b.store(0),
            Blow::Blight | Blow::Flood => b.store(b.stock() / 2),
        }
        b.mark_spoiled(Some(now));
        grain.insert(owner.to_string(), true);
    }
    let ruined: usize = fields.values().sum();
    let mut owners: Vec<String> = fields.keys().cloned().collect();
    for owner in grain.keys() {
        if !owners.contains(owner) {
            owners.push(owner.clone());
        }
    }
    owners.sort();
    for owner in owners {
        let name = sim.lineage_name(&owner).unwrap_or_else(|| "a tribe".to_string());
        let n = fields.get(&owner).copied().unwrap_or(0);
        let what = match (n, grain.contains_key(&owner)) {
            (0, _) => format!("{} spoiled its stored grain", blow.name()),
            (n, true) => format!("{} ruined {n} fields and spoiled the stores", blow.name()),
            (n, false) => format!("{} ruined {n} fields", blow.name()),
        };
        sim.event("danger", &name, &what);
    }
    ruined
}

/// Drowns the growing fields a river flood covers. Ripe grain still stands above the water and can be cut.
/// Returns the number ruined.
pub(crate) fn drown(sim: &mut impl Countryside, wet: &crate::hashing::FxHashSet<(i32, i32)>) -> usize {
    let now = sim.tick();
    let mut fields: BTreeMap<String, usize> = BTreeMap::new();
    for f in sim.fields_mut().farms.iter_mut() {
        if f.harvested || f.withered || f.is_mature(now) || !wet.contains(&(f.x, f.y)) {
            continue;
        }
        f.withered = true;
        *fields.entry(f.owner_lineage.clone()).or_insert(0) += 1;
    }
    for (owner, n) in &fields {
        let name = sim.lineage_name(owner).unwrap_or_else(|| "a tribe".to_string());
        sim.event(
            "danger",
            &name,
            &format!("lost {n} fields when the river burst its banks"),
        );
    }
    fields.values().sum()
}

/// In a dry spell, the growing fields that no water reaches wilt: each pass rolls a fixed share
/// of them, so a field by a river or a ditch lives through the drought.
pub(crate) fn dry_spell(sim: &mut impl Countryside, tribe: &Tribe) {
    if !sim.drought() {
        return;
    }
    let now = sim.tick();
    let pass = now / SOW_STEP;
    let plots: Vec<(usize, i32, i32, u32)> = sim
        .fields()
        .farms
        .iter()
        .enumerate()
        .filter(|(_, f)| f.owner_lineage == tribe.lineage && !f.harvested && !f.withered && !f.is_mature(now))
        .map(|(i, f)| (i, f.x, f.y, f.id))
        .collect();
    let mut wilted = 0usize;
    for (i, x, y, id) in plots {
        if irrigated(sim, x, y) {
            continue;
        }
        let risk = match sim.fields().farms[i].crop {
            CropKind::Barley => 15,
            CropKind::Beans => 25,
            CropKind::Rice | CropKind::Sugarcane => 65,
            _ => DRY_WILT_PERCENT,
        };
        let roll = ((id as u64)
            .wrapping_mul(2_654_435_761)
            .wrapping_add(pass.wrapping_mul(37)))
            % 100;
        if roll < risk {
            sim.fields_mut().farms[i].withered = true;
            wilted += 1;
        }
    }
    if wilted == 0 {
        return;
    }
    for b in sim.buildings_mut().iter_mut() {
        if b.kind() == BuildingKind::Granary && b.owner().as_deref() == Some(tribe.lineage.as_str()) {
            b.mark_spoiled(Some(now));
        }
    }
    if wilted >= 2 {
        let name = sim
            .lineage_name(&tribe.lineage)
            .unwrap_or_else(|| "a tribe".to_string());
        sim.event(
            "danger",
            &name,
            &format!("a dry spell withered {wilted} fields the water does not reach"),
        );
    }
}

/// A famine: a tribe's granary is empty after a failure and at least half its people have no food.
/// The warning is spent when the chronicle names it.
pub(crate) fn famine(sim: &mut impl Countryside, tribe: &Tribe) {
    let now = sim.tick();
    let mut warning = false;
    let mut stocked = false;
    for b in sim.buildings_mut().iter_mut().filter(|b| {
        b.owner().as_deref() == Some(tribe.lineage.as_str())
            && b.operational()
            && matches!(
                b.kind(),
                BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
            )
    }) {
        stocked |= b.stock() > 0;
        if let Some(since) = b.spoiled() {
            if now.saturating_sub(since) > FAMINE_WINDOW {
                b.mark_spoiled(None);
            } else {
                warning = true;
            }
        }
    }
    if stocked || !warning {
        return;
    }
    let hungry = tribe
        .members
        .iter()
        .filter(|&&i| {
            let o = &sim.people()[i];
            o.alive() && o.energy() < 0.45 && o.inv_food() == 0 && o.stock("winter_provisions") == 0
        })
        .count();
    if tribe.members.is_empty() || hungry * 2 < tribe.members.len() {
        return;
    }
    for b in sim
        .buildings_mut()
        .iter_mut()
        .filter(|b| b.kind() == BuildingKind::Granary && b.owner().as_deref() == Some(tribe.lineage.as_str()))
    {
        b.mark_spoiled(None);
    }
    let name = sim
        .lineage_name(&tribe.lineage)
        .unwrap_or_else(|| "a tribe".to_string());
    sim.event(
        "life",
        &name,
        &format!("famine: the stores are empty and {hungry} people go hungry"),
    );
}

#[cfg(test)]
#[path = "village_failure_tests.rs"]
mod tests;
