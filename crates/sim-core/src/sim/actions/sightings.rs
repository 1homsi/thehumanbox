//! What people can only see where it is. Spotting an animal needs that animal
//! within sight, a trail needs what made it, and signs of water need water.
//! A sighting is worth something: game is a place to hunt, a beast is a place
//! to avoid, and birds and water signs lead to a drink.

use super::ctx::ActionCtx;
use crate::organism::animal::{Animal, AnimalKind};
use crate::organism::organism::Organism;
use crate::organism::skills::Skill;
use crate::sim::simulation::Simulation;
use crate::world::tiles::Tile;

/// Tiles within which a person can make out an animal.
const SIGHT: i32 = 12;
/// Tiles within which the land gives water away.
const WATER_SIGNS: i32 = 24;

pub(super) const fn is_sighting(action: usize) -> bool {
    matches!(
        action,
        910..=914 | 929 | 943..=946 | 1466 | 2168 | 2169
    )
}

fn bird(a: &Animal) -> bool {
    matches!(
        a.kind,
        AnimalKind::Bird | AnimalKind::Duck | AnimalKind::Owl | AnimalKind::Eagle
    )
}

fn game(a: &Animal) -> bool {
    !a.is_tame() && !a.is_kept() && matches!(a.kind, AnimalKind::Deer | AnimalKind::Rabbit | AnimalKind::Boar)
}

/// Whether `a` is what `action` claims to have seen.
fn fits(action: usize, a: &Animal) -> bool {
    match action {
        910 => a.kind == AnimalKind::Deer,
        911 => a.kind == AnimalKind::Rabbit,
        912 | 913 | 929 | 2169 => bird(a),
        914 | 1466 => game(a),
        943 => a.kind == AnimalKind::Fox,
        945 => a.kind == AnimalKind::Owl,
        // Anything that walks the ground leaves tracks.
        946 => !bird(a) && !a.kind.aquatic() && !a.kind.flies(),
        // No squirrel lives in this world, so none can be spotted.
        _ => false,
    }
}

/// The nearest animal `action` could be about, as (index, tile).
fn nearest(sim: &Simulation, action: usize, x: i32, y: i32) -> Option<(usize, (i32, i32))> {
    let seen = |i: usize| {
        let a = sim.wildlife.animals.get(i)?;
        if !a.alive || a.away || !fits(action, a) {
            return None;
        }
        let at = (a.x as i32, a.y as i32);
        let d = (at.0 - x).abs() + (at.1 - y).abs();
        (d <= SIGHT).then_some((d, i, at))
    };
    let best = match &sim.wildlife.animals_about {
        Some(index) => index.query(x, y, SIGHT).into_iter().filter_map(seen).min(),
        None => (0..sim.wildlife.animals.len()).filter_map(seen).min(),
    };
    best.map(|(_, i, at)| (i, at))
}

/// The nearest tile of `wanted` within `reach`, from this one ring by ring outward.
fn nearest_tile(sim: &Simulation, x: i32, y: i32, reach: i32, wanted: Tile) -> Option<(i32, i32)> {
    (0..=reach).find_map(|r| {
        (-r..=r)
            .flat_map(|dx| {
                let dy = r - dx.abs();
                [(x + dx, y - dy), (x + dx, y + dy)]
            })
            .find(|&(tx, ty)| sim.grid.get(tx, ty) == wanted)
    })
}

pub(super) fn action_is_possible(sim: &Simulation, action: usize, x: i32, y: i32) -> bool {
    match action {
        // Beside the water already, nobody looks for signs of it.
        2168 => {
            sim.grid.water_beside(x, y).is_none()
                && nearest_tile(sim, x, y, WATER_SIGNS, Tile::Water).is_some()
        }
        _ if is_sighting(action) => nearest(sim, action, x, y).is_some(),
        _ => true,
    }
}

/// Look, and remember what is there. Nothing happens when nothing is.
pub(super) fn look(ctx: &mut ActionCtx, action: usize, what: &str) -> f32 {
    let trait_ = ctx.org().traits.memory_strength;
    if action == 2168 {
        let Some((x, y)) = nearest_tile(ctx.sim, ctx.ix, ctx.iy, WATER_SIGNS, Tile::Water) else {
            return 0.0;
        };
        Organism::remember(&mut ctx.org_mut().water_memory, x, y, 0.5, trait_);
        return note(ctx, what);
    }
    let Some((seen, (x, y))) = nearest(ctx.sim, action, ctx.ix, ctx.iy) else {
        return 0.0;
    };
    if ctx.sim.wildlife.animals[seen].kind.hostile() {
        Organism::remember(&mut ctx.org_mut().danger_memory, x, y, 0.4, trait_);
    } else if game(&ctx.sim.wildlife.animals[seen]) {
        ctx.org_mut().skills.note_spot(Skill::Hunting, (x, y), true);
    }
    if action == 2169 {
        // Birds go where there is a drink or something to eat.
        if let Some((x, y)) = nearest_tile(ctx.sim, x, y, SIGHT, Tile::Water) {
            Organism::remember(&mut ctx.org_mut().water_memory, x, y, 0.4, trait_);
        } else if let Some((x, y)) = nearest_tile(ctx.sim, x, y, SIGHT, Tile::Food) {
            Organism::remember(&mut ctx.org_mut().food_memory, x, y, 0.4, trait_);
        }
    }
    if action == 1466 && ctx.org().journey.is_none() && (x - ctx.ix).abs().max((y - ctx.iy).abs()) > 2 {
        let tick = ctx.tick;
        if let Some(target) = ctx.sim.nearest_land_from(x, y, 3) {
            ctx.org_mut().begin_journey(target, "following a trail", tick);
        }
    }
    note(ctx, what)
}

fn note(ctx: &mut ActionCtx, what: &str) -> f32 {
    ctx.sim.culture.library_tally.sightings += 1;
    ctx.org_mut().comfort = (ctx.org().comfort + 0.02).min(1.0);
    ctx.think(what);
    ctx.event("life", what);
    0.005
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::spatial::SpatialIndex;

    fn meadow() -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(1);
        sim.wildlife.animals.clear();
        for x in 60..=140 {
            for y in 60..=140 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        let o = &mut sim.organisms[0];
        (o.x, o.y) = (100.0, 100.0);
        o.water_memory.clear();
        o.danger_memory.clear();
        o.skills = Default::default();
        sim
    }

    fn act(sim: &mut Simulation, action: usize) -> f32 {
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = ActionCtx::new(sim, 0, 100, 100, &spatial);
        look(&mut ctx, action, "looking")
    }

    fn release(sim: &mut Simulation, kind: AnimalKind, x: f32) {
        let id = sim.wildlife.animals.len();
        sim.wildlife.animals.push(Animal::new(id, x, 100.0, kind));
    }

    #[test]
    fn a_deer_is_spotted_only_where_there_is_one_and_marks_a_place_to_hunt() {
        let mut sim = meadow();
        release(&mut sim, AnimalKind::Rabbit, 104.0);
        release(&mut sim, AnimalKind::Deer, 130.0);
        assert!(!action_is_possible(&sim, 910, 100, 100));
        assert_eq!(act(&mut sim, 910), 0.0);
        assert_eq!(sim.organisms[0].skills.good_spot(Skill::Hunting), None);
        release(&mut sim, AnimalKind::Deer, 106.0);
        assert!(action_is_possible(&sim, 910, 100, 100));
        assert!(act(&mut sim, 910) > 0.0);
        let spot = sim.organisms[0].skills.good_spot(Skill::Hunting);
        assert_eq!(spot.unwrap().0, (106, 100));
    }

    #[test]
    fn the_index_and_a_plain_search_see_the_same() {
        let mut sim = meadow();
        for x in [88.0, 111.0, 113.0] {
            release(&mut sim, AnimalKind::Deer, x);
        }
        let plain = nearest(&sim, 910, 100, 100);
        sim.wildlife.animals_about = Some(SpatialIndex::build_animals(&sim.wildlife.animals, 10));
        assert_eq!(nearest(&sim, 910, 100, 100), plain);
        assert_eq!(plain.unwrap().1, (111, 100));
    }

    #[test]
    fn a_wolfs_track_is_a_warning() {
        let mut sim = meadow();
        release(&mut sim, AnimalKind::Wolf, 107.0);
        assert!(act(&mut sim, 946) > 0.0);
        assert!(sim.organisms[0].danger_memory.contains_key(&(107, 100)));
        assert!(!action_is_possible(&sim, 1466, 100, 100), "nobody follows a wolf");
    }

    #[test]
    fn signs_of_water_and_birds_lead_to_real_water() {
        let mut sim = meadow();
        assert!(!action_is_possible(&sim, 2168, 100, 100));
        assert_eq!(act(&mut sim, 2168), 0.0);
        sim.grid.set(110, 100, Tile::Water);
        assert!(action_is_possible(&sim, 2168, 100, 100));
        act(&mut sim, 2168);
        assert!(sim.organisms[0].water_memory.contains_key(&(110, 100)));
        sim.organisms[0].water_memory.clear();
        release(&mut sim, AnimalKind::Bird, 105.0);
        act(&mut sim, 2169);
        assert!(sim.organisms[0].water_memory.contains_key(&(110, 100)));
    }

    #[test]
    fn a_duck_on_its_pond_gives_the_pond_away() {
        for (tile, water) in [(Tile::Water, true), (Tile::Food, false)] {
            let mut sim = meadow();
            sim.organisms[0].food_memory.clear();
            sim.grid.set(105, 100, tile);
            release(&mut sim, AnimalKind::Duck, 105.0);
            act(&mut sim, 2169);
            assert_eq!(sim.culture.library_tally.sightings, 1);
            let o = &sim.organisms[0];
            let remembered = if water { &o.water_memory } else { &o.food_memory };
            assert!(remembered.contains_key(&(105, 100)));
        }
    }

    #[test]
    fn no_one_spots_a_squirrel_in_a_world_without_them() {
        let mut sim = meadow();
        for kind in AnimalKind::ALL {
            release(&mut sim, kind, 103.0);
        }
        assert!(!action_is_possible(&sim, 944, 100, 100));
        assert!(
            action_is_possible(&sim, 945, 100, 100),
            "an owl, once released, is seen"
        );
    }
}
