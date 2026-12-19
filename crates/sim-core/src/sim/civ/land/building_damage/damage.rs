use super::*;
use crate::math::DetMath;

pub(super) fn apply_damage(sim: &mut Simulation) -> HashSet<usize> {
    let fire_stations: Vec<(Option<&str>, i32, i32)> = sim
        .buildings
        .iter()
        .filter(|building| building.is_operational() && building.kind == BuildingKind::FireStation)
        .map(|building| (building.owner_lineage.as_deref(), building.x, building.y))
        .collect();
    let exposures: Vec<(usize, Exposure)> = sim
        .buildings
        .iter()
        .enumerate()
        .filter(|(_, building)| {
            building.is_complete() && !building.decorative && supports_damage(building.kind)
        })
        .filter_map(|(index, building)| {
            exposure_for(sim, building, &fire_stations).map(|exposure| (index, exposure))
        })
        .collect();

    let mut exposed = HashSet::default();
    let mut ruined_events = Vec::new();
    for (index, exposure) in exposures {
        exposed.insert(index);
        let building = &mut sim.buildings[index];
        let was_ruined = building.is_ruined();
        let shown_before = building.display(sim.tick_count);
        building.damage = (building.damage_fraction() + exposure.amount).min(1.0);
        building.last_damage_tick = Some(sim.tick_count);
        if !was_ruined && building.damage_fraction() >= 1.0 {
            building.ruined_at_tick = Some(sim.tick_count);
            ruined_events.push((
                building.owner_lineage.unwrap_or_else(|| "world".into()),
                building.kind,
                building.x,
                building.y,
                exposure.cause,
            ));
        }
        // Wear and weather chip a building every damage tick, but only a
        // change a client draws differently is news: the damage rounded to
        // the renderer's step, or the ruined/repairing flags. Bumping the
        // revision for every sub-step chip re-sent the whole buildings
        // section (most of a delta) on almost every frame.
        if sim.buildings[index].display(sim.tick_count) != shown_before {
            sim.building_state_revision = sim.building_state_revision.wrapping_add(1);
        }
    }

    announce_ruins(sim, ruined_events);
    exposed
}

pub(super) fn announce_ruins(
    sim: &mut Simulation,
    ruins: Vec<(crate::intern::Sym, BuildingKind, i32, i32, DamageCause)>,
) {
    let mut groups: Vec<(String, DamageCause, BuildingKind, usize, bool)> = Vec::new();
    for (lineage, kind, x, y, cause) in ruins {
        if lineage.as_str() == "34dbf135" && matches!(kind, BuildingKind::Factory | BuildingKind::Airport) {
            println!(
                "tick={} ruined={} at={x},{y} cause={}",
                sim.tick_count,
                kind.name(),
                cause.label()
            );
        }
        push_event(
            &mut sim.events,
            sim.tick_count,
            "building_ruined",
            &lineage,
            &format!("{} at ({},{}) was ruined by {}", kind.name(), x, y, cause.label()),
        );
        let home = is_home(kind);
        match groups.iter_mut().find(|g| g.0 == lineage && g.1 == cause) {
            Some(group) => {
                group.3 += 1;
                group.4 &= home;
            }
            None => groups.push((lineage.to_string(), cause, kind, 1, home)),
        }
    }
    for (lineage, cause, kind, count, homes) in groups {
        let line = ruin_headline(sim, &lineage, cause, kind, count, homes);
        sim.headlines.push_back((sim.tick_count, line));
    }
    while sim.headlines.len() > 80 {
        sim.headlines.pop_front();
    }
}

fn ruin_headline(
    sim: &Simulation,
    lineage: &str,
    cause: DamageCause,
    kind: BuildingKind,
    count: usize,
    homes: bool,
) -> String {
    let owner = sim
        .lineage_names
        .get(lineage)
        .filter(|name| !name.is_empty() && lineage != "world");
    let what = if homes { "homes" } else { "buildings" };
    let told = match (owner, count) {
        (Some(name), 1) => format!("A {} of the {} fell to {}.", kind.name(), name, cause.label()),
        (Some(name), n) => format!("{n} {what} of the {} fell to {}.", name, cause.label()),
        (None, 1) => format!("An abandoned {} fell to {}.", kind.name(), cause.label()),
        (None, n) => format!("{n} abandoned {what} fell to {}.", cause.label()),
    };
    format!("{} {told}", cause.icon())
}

/// A disaster landing on the world: every completed building with any part
/// of its footprint within `radius` of (x, y) takes `core` damage at the
/// centre, falling to `edge` at the rim. Returns how many were hit.
pub(crate) fn strike_buildings(
    sim: &mut Simulation,
    x: i32,
    y: i32,
    radius: f32,
    core: f32,
    edge: f32,
    cause: DamageCause,
) -> usize {
    let tick = sim.tick_count;
    let r = radius.max(0.5);
    let mut hit = 0;
    let mut ruined = Vec::new();
    for building in sim.buildings.iter_mut() {
        if !building.is_complete() || building.decorative || !supports_damage(building.kind) {
            continue;
        }
        let (nx, ny) = building.closest_footprint_tile(x, y);
        let d = ((nx - x) as f32).det_hypot((ny - y) as f32);
        if d > r {
            continue;
        }
        let was_ruined = building.is_ruined();
        let amount = edge + (core - edge) * (1.0 - d / r);
        building.damage = (building.damage_fraction() + amount).min(1.0);
        building.last_damage_tick = Some(tick);
        if !was_ruined && building.damage_fraction() >= 1.0 {
            building.ruined_at_tick = Some(tick);
            let (fw, fh) = building.footprint();
            ruined.push((
                building.owner_lineage.unwrap_or_else(|| "world".into()),
                building.kind,
                (building.x, building.y, i32::from(fw), i32::from(fh)),
                building.occupants.clone(),
            ));
        }
        hit += 1;
    }
    if hit > 0 {
        sim.building_state_revision = sim.building_state_revision.wrapping_add(1);
    }
    let mut ruins = Vec::new();
    for (lineage, kind, (bx, by, fw, fh), occupants) in ruined {
        // Whoever was inside is hurt; the household loses its home.
        for o in sim.organisms.iter_mut().filter(|o| o.alive) {
            let (ox, oy) = (o.x as i32, o.y as i32);
            let inside = ox >= bx && ox < bx + fw && oy >= by && oy < by + fh;
            if inside {
                o.health = (o.health - 0.35).max(0.05);
                o.mark_harm(crate::organism::organism::Harm::Disaster, sim.tick_count);
                o.fear_level = (o.fear_level + 0.4).min(1.0);
            }
            if inside || occupants.iter().any(|id| o.id == *id) {
                o.hope = (o.hope - 0.15).max(0.0);
                o.think("our home was destroyed", tick);
            }
        }
        ruins.push((lineage, kind, bx, by, cause));
    }
    announce_ruins(sim, ruins);
    hit
}

/// Earthquake god tool: shakes buildings near (x, y), worst at the centre.
pub(crate) fn quake_damage(sim: &mut Simulation, x: i32, y: i32, radius: i32) -> usize {
    strike_buildings(sim, x, y, radius as f32, 0.8, 0.35, DamageCause::Quake)
}

pub(crate) fn tick_building_damage(sim: &mut Simulation) {
    if sim.tick_count == 0 || !crate::sim::beat::falls(sim.tick_count, DAMAGE_TICK_INTERVAL) {
        return;
    }
    // Repairing is a short activity animation derived from timestamps rather
    // than a persisted toggle. Publish the exact cadence where it expires so
    // hot/incremental clients do not retain a stale rebuilding state until the
    // next periodic full snapshot.
    let repair_activity_expired = sim.buildings.iter().any(|building| {
        building.is_complete()
            && !building.decorative
            && building.is_damaged()
            && building.last_repair_tick.is_some_and(|repair_tick| {
                repair_tick >= building.last_damage_tick.unwrap_or(0)
                    && sim.tick_count.saturating_sub(repair_tick) > REPAIR_ACTIVITY_TICKS
                    && sim.tick_count.saturating_sub(repair_tick)
                        <= REPAIR_ACTIVITY_TICKS + DAMAGE_TICK_INTERVAL
            })
    });
    if repair_activity_expired {
        sim.building_state_revision = sim.building_state_revision.wrapping_add(1);
    }
    let exposed = apply_damage(sim);
    if crate::sim::beat::lands(sim.tick_count, REPAIR_TICK_INTERVAL, REPAIR_TICK_OFFSET) {
        apply_repairs(sim, &exposed);
    }
}
