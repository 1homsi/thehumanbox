//! Livestock. A tribe that has tamed animals fences a pasture (a pen) beside its
//! houses. The wild sheep, cows, goats and chickens that wander near the village are
//! taken into the pens, graze on the ground round them and breed there. Each adult
//! gives food to the tribe every village pass (milk and meat from a cow, wool and
//! meat from a sheep or goat, eggs and meat from a hen), into the granaries when the
//! tribe has one, and otherwise into the hands of people who have no food.
//!
//! A kept animal carries `Animal::keeper` and `Animal::pen`, which save with the world.
//! A pen that is lost turns its animals wild again. The pass draws no random numbers:
//! captures walk animals and pens in index order, and breeding runs on a fixed pace.

use crate::organism::animal::{Animal, AnimalKind};
use crate::sim::economy::village_stores;
use crate::sim::farming::village_fields::Tribe;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;

/// Head a pen takes in from the wild.
pub(crate) const PEN_CAP: usize = 6;
/// Head a pen holds once its herd breeds.
pub(crate) const BREED_CAP: usize = 9;
/// Wild animals a tribe takes into its pens in one village pass.
const CAPTURE_PER_PASS: usize = 2;
/// How far from a house or a pen a wild animal may roam and still be taken in, in tiles.
/// Herders range this far; a captured animal is driven into its pen.
const CAPTURE_REACH: i32 = 16;
/// Measures of food for the people with none, per head, when no granary takes it.
const HUNGRY_CAP: u8 = 3;

/// Food a kept head gives each village pass, in measures.
pub(crate) fn food_per_head(kind: AnimalKind) -> u32 {
    match kind {
        AnimalKind::Cow => 2,
        AnimalKind::Sheep | AnimalKind::Goat | AnimalKind::Chicken => 1,
        _ => 0,
    }
}

/// The animals a village can keep.
pub(crate) fn is_livestock(kind: AnimalKind) -> bool {
    matches!(
        kind,
        AnimalKind::Sheep | AnimalKind::Cow | AnimalKind::Goat | AnimalKind::Chicken
    )
}

/// How many pens a tribe fences: one, and one more for each four houses, at most three.
pub(crate) fn pens_wanted(dwellings: usize) -> usize {
    (1 + dwellings / 4).min(3)
}

/// The operational pens a tribe owns, as tiles, in building order.
pub(crate) fn pens_of(sim: &Simulation, lineage: &str) -> Vec<(i32, i32)> {
    sim.settlements
        .buildings
        .iter()
        .filter(|b| {
            b.kind == BuildingKind::Pen && b.is_operational() && b.owner_lineage.as_deref() == Some(lineage)
        })
        .map(|b| (b.x, b.y))
        .collect()
}

/// Livestock a tribe keeps, alive.
pub(crate) fn head_of(sim: &Simulation, lineage: &str) -> usize {
    sim.wildlife
        .animals
        .iter()
        .filter(|a| a.alive && a.keeper.as_deref() == Some(lineage))
        .count()
}

/// Keeps the herd for one tribe: fences its pens, turns loose animals whose pen is gone,
/// takes wild animals into the pens, lets the herds breed and brings in their food.
pub(crate) fn tick_livestock(sim: &mut Simulation, tribe: &Tribe) {
    let domesticated = tribe
        .members
        .iter()
        .any(|&i| sim.organisms[i].discoveries.contains("animal_domestication"));
    if !domesticated {
        return;
    }
    let now = sim.tick_count;
    release_orphans(sim, &tribe.lineage);
    // A new pen is fenced only where wild livestock roams near the houses, and only once
    // the pens it has are full: a pen with no animals to keep would be empty ground.
    let pens = pens_of(sim, &tribe.lineage);
    let room = pens.iter().all(|&p| kept_at(sim, p) >= PEN_CAP);
    if pens.len() < pens_wanted(tribe.dwellings.len()) && room && wild_livestock_near(sim, &tribe.dwellings) {
        village_stores::place(sim, tribe, BuildingKind::Pen);
    }
    capture(sim, tribe);
    breed(sim, tribe, now);
    yield_food(sim, tribe);
}

/// Animals whose pen is no longer standing turn wild.
fn release_orphans(sim: &mut Simulation, lineage: &str) {
    let pens = pens_of(sim, lineage);
    for a in sim.wildlife.animals.iter_mut() {
        if a.keeper.as_deref() != Some(lineage) {
            continue;
        }
        let standing = a.pen.is_some_and(|p| pens.contains(&p));
        if !standing {
            a.keeper = None;
            a.pen = None;
        }
    }
}

fn reach(a: &Animal, pen: (i32, i32)) -> i32 {
    (a.x as i32 - pen.0).abs().max((a.y as i32 - pen.1).abs())
}

/// Animals a pen keeps.
fn kept_at(sim: &Simulation, pen: (i32, i32)) -> usize {
    sim.wildlife
        .animals
        .iter()
        .filter(|a| a.alive && a.pen == Some(pen))
        .count()
}

/// True when a wild livestock animal roams within reach of one of the houses.
fn wild_livestock_near(sim: &Simulation, dwellings: &[(i32, i32)]) -> bool {
    sim.wildlife.animals.iter().any(|a| {
        a.alive
            && !a.away
            && a.bonded_org.is_none()
            && a.keeper.is_none()
            && is_livestock(a.kind)
            && dwellings.iter().any(|&h| reach(a, h) <= CAPTURE_REACH)
    })
}

/// Whether a wild animal is in herding range of a pen: within `CAPTURE_REACH` of the pen or of
/// one of the houses. Pens are fenced where wild livestock roams near the houses (see
/// `wild_livestock_near`), and a pen sits a few tiles off its houses, so the houses set the
/// range too: an animal that was in reach at placement is still taken in.
fn in_herding_range(a: &Animal, pen: (i32, i32), dwellings: &[(i32, i32)]) -> bool {
    reach(a, pen) <= CAPTURE_REACH || dwellings.iter().any(|&h| reach(a, h) <= CAPTURE_REACH)
}

/// Takes the nearest wild livestock into pens with room, a couple of animals per pass.
fn capture(sim: &mut Simulation, tribe: &Tribe) {
    let mut taken = 0usize;
    let mut first_ever = false;
    for pen in pens_of(sim, &tribe.lineage) {
        while taken < CAPTURE_PER_PASS {
            let kept_here = sim
                .wildlife
                .animals
                .iter()
                .filter(|a| a.alive && a.pen == Some(pen))
                .count();
            if kept_here >= PEN_CAP {
                break;
            }
            let found = sim
                .wildlife
                .animals
                .iter()
                .enumerate()
                .filter(|(_, a)| {
                    a.alive
                        && !a.away
                        && a.bonded_org.is_none()
                        && a.keeper.is_none()
                        && is_livestock(a.kind)
                        && in_herding_range(a, pen, &tribe.dwellings)
                })
                .min_by_key(|(i, a)| (reach(a, pen), *i))
                .map(|(i, _)| i);
            let Some(i) = found else {
                break;
            };
            if head_of(sim, &tribe.lineage) == 0 {
                first_ever = true;
            }
            // The herders drive it into the pen.
            let a = &mut sim.wildlife.animals[i];
            a.keeper = Some(tribe.lineage.clone());
            a.pen = Some(pen);
            a.x = pen.0 as f32;
            a.y = pen.1 as f32;
            taken += 1;
        }
        if taken >= CAPTURE_PER_PASS {
            break;
        }
    }
    if first_ever {
        let name = sim
            .tribes
            .lineage_names
            .get(&tribe.lineage)
            .cloned()
            .unwrap_or_else(|| "a tribe".to_string());
        let tick = sim.tick_count;
        crate::sim::nature::world_events::push_event(
            &mut sim.events,
            tick,
            "life",
            &name,
            "took its first wild animals into the pen",
        );
    }
}

/// Pair rested adults of the same species. Prefer the pair waiting longest.
fn breed(sim: &mut Simulation, tribe: &Tribe, now: u64) {
    // Zero is the save format's sentinel for animals placed as adults.
    if now == 0 {
        return;
    }
    let sheltered = village_stores::owns(sim, &tribe.lineage, BuildingKind::Barn);
    for pen in pens_of(sim, &tribe.lineage) {
        if kept_at(sim, pen) >= BREED_CAP
            || (sim.nature.drought.active
                && !sheltered
                && !super::village_fields::irrigated(sim, pen.0, pen.1))
        {
            continue;
        }
        let mut ready: Vec<_> = sim
            .wildlife
            .animals
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let rest = match a.kind {
                    AnimalKind::Chicken => 600,
                    AnimalKind::Sheep | AnimalKind::Goat => 1200,
                    AnimalKind::Cow => 1800,
                    _ => return false,
                };
                a.alive
                    && !a.away
                    && !a.is_young(now)
                    && a.energy >= 0.5
                    && a.pen == Some(pen)
                    && a.keeper.as_deref() == Some(tribe.lineage.as_str())
                    && (a.last_reproduced == 0 || now.saturating_sub(a.last_reproduced) >= rest)
            })
            .map(|(i, a)| (a.last_reproduced, a.id, i))
            .collect();
        ready.sort_unstable();
        let Some((i, j)) = ready.iter().enumerate().find_map(|(pos, &(_, _, i))| {
            ready[pos + 1..]
                .iter()
                .find(|&&(_, _, j)| sim.wildlife.animals[i].kind == sim.wildlife.animals[j].kind)
                .map(|&(_, _, j)| (i, j))
        }) else {
            continue;
        };
        sim.wildlife.animals[i].last_reproduced = now;
        sim.wildlife.animals[j].last_reproduced = now;
        let id = sim.wildlife.next_animal_id;
        sim.wildlife.next_animal_id += 1;
        let mut young = Animal::new(id, pen.0 as f32, pen.1 as f32, sim.wildlife.animals[i].kind);
        young.born_tick = now;
        young.keeper = Some(tribe.lineage.clone());
        young.pen = Some(pen);
        sim.wildlife.animals.push(young);
    }
}

/// The herd's food for the pass goes to the granaries (the first with room). What does
/// not fit goes to people with no food of their own, up to a few measures each.
fn yield_food(sim: &mut Simulation, tribe: &Tribe) {
    let mut head = 0;
    let mut collected = 0;
    for a in &mut sim.wildlife.animals {
        if a.alive && a.keeper.as_deref() == Some(tribe.lineage.as_str()) {
            if !a.away && !a.is_young(sim.tick_count) && a.is_kept() {
                head += food_per_head(a.kind);
            } else {
                a.milk_collected = false;
                continue;
            }
            if matches!(a.kind, AnimalKind::Cow | AnimalKind::Goat) && std::mem::take(&mut a.milk_collected) {
                collected += 1;
            }
        }
    }
    if head == 0 {
        return;
    }
    // A barn's fodder and tools raise the herd's yield by half.
    let total = if village_stores::owns(sim, &tribe.lineage, BuildingKind::Barn) {
        head + head / 2
    } else {
        head
    };
    // Compute the barn bonus on full production before settling household withdrawals.
    let mut left = village_stores::deposit(sim, &tribe.lineage, total - collected);
    for &idx in &tribe.members {
        if left == 0 {
            break;
        }
        let person = &mut sim.organisms[idx];
        while left > 0 && person.inv_food < HUNGRY_CAP {
            person.inv_food = person.inv_food.saturating_add(1);
            left -= 1;
        }
    }
    // Only surplus can remain in nests. Each well-fed adult chicken
    // accounts for at most one of the remaining measures in its own pen.
    if left == 0 {
        return;
    }
    for pen in sim.settlements.buildings.iter_mut().filter(|b| {
        b.kind == BuildingKind::Pen
            && b.is_operational()
            && b.owner_lineage.as_deref() == Some(tribe.lineage.as_str())
    }) {
        let room = 4u32.saturating_sub(pen.stock).min(left);
        if room == 0 {
            continue;
        }
        let eggs = sim
            .wildlife
            .animals
            .iter()
            .filter(|a| {
                a.kind == AnimalKind::Chicken
                    && a.alive
                    && !a.away
                    && a.keeper.as_deref() == pen.owner_lineage.as_deref()
                    && a.pen == Some((pen.x, pen.y))
                    && !a.is_young(sim.tick_count)
                    && a.energy > crate::organism::animal::HUNGRY_ENERGY
            })
            .take(room as usize)
            .count() as u32;
        pen.stock += eggs;
        left -= eggs;
        if left == 0 {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::farming::village_fields::Tribe;
    use crate::sim::settlements::buildings::Building;
    use crate::world::grid::WorldGrid;
    use crate::world::tiles::Tile;

    /// A tribe that has tamed animals, with a house and open grass round it, and a wild
    /// sheep and cow a few steps away.
    fn herding_tribe(seed: u64) -> (Simulation, Tribe) {
        let mut sim = Simulation::new(seed);
        let lineage = sim.organisms[0].lineage_id;
        for o in sim.organisms.iter_mut().filter(|o| o.lineage_id == lineage) {
            o.discoveries.insert("animal_domestication".to_string());
        }
        let (hx, hy) = (120, 120);
        for dy in -10..=10 {
            for dx in -10..=10 {
                sim.grid.set(hx + dx, hy + dy, Tile::Grass);
                sim.grid.fertility[WorldGrid::idx(hx + dx, hy + dy)] = 0.8;
            }
        }
        sim.farming.farms.clear();
        sim.settlements.buildings.clear();
        sim.wildlife.animals.clear();
        let mut house = Building::new(900, BuildingKind::Hut, hx, hy, Some(lineage.to_string()), 0);
        house.condition = 1.0;
        sim.settlements.buildings.push(house);
        sim.wildlife
            .animals
            .push(Animal::new(1, (hx + 3) as f32, hy as f32, AnimalKind::Sheep));
        sim.wildlife
            .animals
            .push(Animal::new(2, (hx - 4) as f32, (hy + 2) as f32, AnimalKind::Cow));
        let members: Vec<usize> = sim
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.lineage_id == lineage)
            .map(|(i, _)| i)
            .collect();
        let tribe = Tribe {
            lineage: lineage.to_string(),
            members,
            dwellings: vec![(hx, hy)],
        };
        (sim, tribe)
    }

    #[test]
    fn a_tribe_fences_a_pen_and_takes_in_the_wild_animals_near_it() {
        let (mut sim, tribe) = herding_tribe(5_101);
        tick_livestock(&mut sim, &tribe);
        assert_eq!(pens_of(&sim, &tribe.lineage).len(), 1, "one pen for one house");
        assert!(
            sim.wildlife.animals[0].is_kept() && sim.wildlife.animals[1].is_kept(),
            "the sheep and the cow are kept"
        );
        assert!(head_of(&sim, &tribe.lineage) >= 2);
    }

    #[test]
    fn an_animal_in_reach_of_the_houses_is_taken_into_a_pen_near_them() {
        // Pens are fenced where wild livestock roams within reach of the houses, and a pen sits a
        // few tiles off them: the herd must reach an animal that is far from the pen but near the
        // houses (16 tiles from the house at (120, 120), 20 from the pen at (100, 120)).
        let (mut sim, tribe) = herding_tribe(5_108);
        sim.wildlife.animals.clear();
        sim.wildlife
            .animals
            .push(Animal::new(7, 136.0, 120.0, AnimalKind::Sheep));
        let mut pen = Building::new(702, BuildingKind::Pen, 100, 120, Some(tribe.lineage.clone()), 0);
        pen.condition = 1.0;
        sim.settlements.buildings.push(pen);
        capture(&mut sim, &tribe);
        assert!(
            sim.wildlife.animals[0].is_kept(),
            "the sheep near the houses is herded in"
        );
        assert_eq!(sim.wildlife.animals[0].pen, Some((100, 120)));
    }

    #[test]
    fn a_tribe_without_the_discovery_keeps_nothing() {
        let (mut sim, tribe) = herding_tribe(5_102);
        for o in sim.organisms.iter_mut() {
            o.discoveries.remove("animal_domestication");
        }
        tick_livestock(&mut sim, &tribe);
        assert!(pens_of(&sim, &tribe.lineage).is_empty());
        assert_eq!(head_of(&sim, &tribe.lineage), 0);
    }

    #[test]
    fn a_lost_pen_turns_its_animals_wild_again() {
        let (mut sim, tribe) = herding_tribe(5_104);
        tick_livestock(&mut sim, &tribe);
        sim.settlements.buildings.retain(|b| b.kind != BuildingKind::Pen);
        release_orphans(&mut sim, &tribe.lineage);
        assert_eq!(
            head_of(&sim, &tribe.lineage),
            0,
            "the herd is wild again once its pen is gone"
        );
    }

    #[test]
    fn a_herd_feeds_the_hungry_when_there_is_no_granary() {
        let (mut sim, tribe) = herding_tribe(5_105);
        tick_livestock(&mut sim, &tribe);
        for &i in &tribe.members {
            sim.organisms[i].inv_food = 0;
        }
        tick_livestock(&mut sim, &tribe);
        let fed: u32 = tribe
            .members
            .iter()
            .map(|&i| sim.organisms[i].inv_food as u32)
            .sum();
        assert!(fed >= 3, "a sheep and a cow give food to the people with none");
    }

    #[test]
    fn empty_handed_herders_can_milk_and_shear_but_not_do_work_that_takes_food() {
        use crate::sim::actions::try_apply;
        use crate::sim::spatial::SpatialIndex;
        use crate::sim::tribes::eras::Era;
        for (action, kind) in [
            (2000, AnimalKind::Cow),
            (2001, AnimalKind::Goat),
            (2005, AnimalKind::Sheep),
        ] {
            let (mut sim, tribe) = herding_tribe(5109);
            let o = &mut sim.organisms[0];
            o.x = 120.;
            o.y = 120.;
            o.inv_food = 0;
            o.energy = 0.8;
            o.age = o.max_age / 2;
            o.specialty = Some("farmer".into());
            o.tools.clear();
            sim.tribes.lineage_eras.insert(o.lineage_id, Era::Bronze);
            sim.tick_count = 300;
            sim.nature.weather.kind = 0;
            sim.wildlife.animals.truncate(1);
            let a = &mut sim.wildlife.animals[0];
            a.kind = kind;
            a.x = 121.;
            a.y = 120.;
            a.energy = 0.8;
            a.keeper = Some(tribe.lineage.clone());
            a.pen = Some((121, 120));
            let spatial = SpatialIndex::build(&sim.organisms, 10);
            // Slopping the pigs still takes feed in hand.
            assert_eq!(try_apply(&mut sim, 0, 2021, 120, 120, &spatial), None);
            let reward = try_apply(&mut sim, 0, action, 120, 120, &spatial);
            assert!(reward.is_some_and(|r| r > 0.), "action {action} gave {reward:?}");
            let o = &sim.organisms[0];
            let wool = o.tools.get("wool").copied().unwrap_or_default();
            let expected = if kind == AnimalKind::Sheep { (0, 1) } else { (1, 0) };
            assert_eq!((o.inv_food, wool), expected);
        }
    }

    #[test]
    fn milk_taken_at_the_pen_is_not_counted_again_after_reload() {
        use crate::sim::actions::try_apply;
        use crate::sim::spatial::SpatialIndex;
        use crate::sim::tribes::eras::Era;
        let (mut sim, tribe) = herding_tribe(5107);
        let o = &mut sim.organisms[0];
        o.x = 120.;
        o.y = 120.;
        o.inv_food = 1;
        o.age = o.max_age / 2;
        o.specialty = Some("farmer".into());
        sim.tribes.lineage_eras.insert(o.lineage_id, Era::Bronze);
        sim.tick_count = 300;
        sim.wildlife.animals[0].kind = AnimalKind::Goat;
        for a in &mut sim.wildlife.animals {
            a.x = 121.;
            a.y = 120.;
            a.keeper = Some(tribe.lineage.clone());
            a.pen = Some((121, 120));
        }
        for (id, kind) in [(700, BuildingKind::Granary), (701, BuildingKind::Barn)] {
            let mut b = Building::new(id, kind, 130, 130, Some(tribe.lineage.clone()), 0);
            b.condition = 1.;
            sim.settlements.buildings.push(b);
        }
        let milk = |s: &mut Simulation, id| {
            let spatial = SpatialIndex::build(&s.organisms, 10);
            try_apply(s, 0, id, 120, 120, &spatial).unwrap_or_default()
        };
        sim.wildlife.animals[0].born_tick = 200;
        sim.wildlife.animals[1].energy = 0.1;
        assert_eq!(milk(&mut sim, 358), 0.);
        sim.wildlife.animals[1].energy = 0.8;
        assert_eq!(milk(&mut sim, 2001), 0.);
        assert!(milk(&mut sim, 2000) > 0.);
        assert_eq!(milk(&mut sim, 358), 0.);
        sim.wildlife.animals[0].born_tick = 0;
        assert!(milk(&mut sim, 2001) > 0.);
        assert_eq!(sim.organisms[0].inv_food, 3);
        let bytes = serde_json::to_vec(&sim.to_save_state()).unwrap();
        let mut sim = Simulation::from_save(5107, serde_json::from_slice(&bytes).unwrap());
        assert_eq!(milk(&mut sim, 358), 0.);
        yield_food(&mut sim, &tribe);
        assert_eq!(village_stores::stock_of(&sim, &tribe.lineage), 2);
        assert!(milk(&mut sim, 358) > 0.);
        assert_eq!(sim.organisms[0].inv_food, 4);
        yield_food(&mut sim, &tribe);
        assert_eq!(village_stores::stock_of(&sim, &tribe.lineage), 5);
    }

    #[test]
    fn only_unallocated_eggs_can_be_collected_from_the_home_pen() {
        use crate::sim::actions::try_apply;
        use crate::sim::spatial::SpatialIndex;
        use crate::sim::tribes::eras::Era;
        let (mut sim, tribe) = herding_tribe(5107);
        sim.tick_count = 300;
        sim.wildlife.animals.truncate(1);
        let hen = &mut sim.wildlife.animals[0];
        hen.kind = AnimalKind::Chicken;
        hen.keeper = Some(tribe.lineage.clone());
        hen.pen = Some((121, 120));
        let mut pen = Building::new(701, BuildingKind::Pen, 121, 120, Some(tribe.lineage.clone()), 0);
        pen.condition = 1.;
        sim.settlements.buildings.push(pen);
        for &i in &tribe.members {
            sim.organisms[i].inv_food = HUNGRY_CAP;
        }
        let o = &mut sim.organisms[0];
        o.x = 120.;
        o.y = 120.;
        o.age = o.max_age / 2;
        o.specialty = Some("farmer".into());
        o.inv_food = HUNGRY_CAP - 1;
        sim.tribes.lineage_eras.insert(o.lineage_id, Era::Bronze);
        yield_food(&mut sim, &tribe);
        assert_eq!(sim.organisms[0].inv_food, HUNGRY_CAP);
        assert_eq!(sim.settlements.buildings[1].stock, 0);
        sim.wildlife.animals[0].born_tick = 250;
        yield_food(&mut sim, &tribe);
        assert_eq!(sim.settlements.buildings[1].stock, 0);
        sim.wildlife.animals[0].born_tick = 0;
        yield_food(&mut sim, &tribe);
        assert_eq!(sim.settlements.buildings[1].stock, 1);
        let collect = |s: &mut Simulation| {
            let spatial = SpatialIndex::build(&s.organisms, 10);
            let x = s.organisms[0].x as i32;
            try_apply(s, 0, 2015, x, 120, &spatial).unwrap_or_default()
        };
        sim.organisms[0].inv_food = 0;
        sim.organisms[0].x = 115.;
        assert_eq!(collect(&mut sim), 0.);
        sim.organisms[0].x = 120.;
        sim.settlements.buildings[1].damage = 1.;
        assert_eq!(collect(&mut sim), 0.);
        sim.settlements.buildings[1].damage = 0.;
        assert!(collect(&mut sim) > 0.);
        assert_eq!(collect(&mut sim), 0.);
        assert_eq!(sim.organisms[0].inv_food, 1);
        assert_eq!(sim.settlements.buildings[1].stock, 0);
    }

    #[test]
    fn a_barn_raises_the_herds_yield_by_half() {
        let (mut sim, tribe) = herding_tribe(5_107);
        for a in sim.wildlife.animals.iter_mut().take(2) {
            a.keeper = Some(tribe.lineage.clone());
            a.pen = Some((120, 120));
        }
        let mut granary = Building::new(
            700,
            BuildingKind::Granary,
            130,
            130,
            Some(tribe.lineage.clone()),
            0,
        );
        granary.condition = 1.0;
        sim.settlements.buildings.push(granary);
        yield_food(&mut sim, &tribe);
        assert_eq!(
            village_stores::stock_of(&sim, &tribe.lineage),
            3,
            "a sheep and a cow give three measures"
        );
        let mut barn = Building::new(701, BuildingKind::Barn, 132, 130, Some(tribe.lineage.clone()), 0);
        barn.condition = 1.0;
        sim.settlements.buildings.push(barn);
        yield_food(&mut sim, &tribe);
        assert_eq!(
            village_stores::stock_of(&sim, &tribe.lineage),
            3 + 4,
            "a barn gives half as much again"
        );
    }

    #[test]
    fn a_herd_with_room_breeds_its_kind() {
        let (mut sim, tribe) = herding_tribe(5_106);
        sim.wildlife.animals[0].kind = AnimalKind::Cow;
        tick_livestock(&mut sim, &tribe);
        sim.tick_count = 600;
        tick_livestock(&mut sim, &tribe);
        assert!(head_of(&sim, &tribe.lineage) > 2, "two head breed a young one");
        assert!(sim
            .wildlife
            .animals
            .iter()
            .any(|a| a.is_kept() && a.born_tick > 0));
        breed(&mut sim, &tribe, 1200);
        assert_eq!(sim.wildlife.animals.len(), 3);
        breed(&mut sim, &tribe, 2400);
        assert_eq!(sim.wildlife.animals.len(), 4);
    }

    #[test]
    fn mixed_pen_waits_for_a_mature_pair() {
        let (mut sim, tribe) = herding_tribe(5108);
        tick_livestock(&mut sim, &tribe);
        breed(&mut sim, &tribe, 600);
        assert_eq!(sim.wildlife.animals.len(), 2);
        sim.wildlife.animals[1].kind = AnimalKind::Sheep;
        sim.wildlife.animals[1].born_tick = 500;
        breed(&mut sim, &tribe, 1200);
        assert_eq!(sim.wildlife.animals.len(), 2);
        breed(&mut sim, &tribe, 1800);
        assert_eq!(sim.wildlife.animals.len(), 3);
        assert!(sim.wildlife.animals[2].kind == AnimalKind::Sheep);
    }

    #[test]
    fn dry_pasture_needs_barn_fodder_and_newborns_produce_no_food() {
        let (mut sim, tribe) = herding_tribe(5109);
        sim.wildlife.animals[1].kind = AnimalKind::Sheep;
        tick_livestock(&mut sim, &tribe);
        sim.nature.drought.active = true;
        sim.tick_count = 600;
        breed(&mut sim, &tribe, 600);
        assert_eq!(sim.wildlife.animals.len(), 2);
        for (id, kind) in [(921, BuildingKind::Barn), (922, BuildingKind::Granary)] {
            let mut b = Building::new(id, kind, 125, 125, Some(tribe.lineage.clone()), 0);
            b.condition = 1.;
            sim.settlements.buildings.push(b);
        }
        breed(&mut sim, &tribe, 600);
        assert_eq!(sim.wildlife.animals.len(), 3);
        yield_food(&mut sim, &tribe);
        assert_eq!(village_stores::stock_of(&sim, &tribe.lineage), 3);
    }
}
