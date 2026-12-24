//! Grazer herds: deer, sheep, cows and horses that find each other travel as
//! one, and so do the wolves of a pack. Each herd has a leader (its lowest-id
//! member, so the lead is stable) and the others close up on it. Where the herd
//! lives and when it moves is decided in `wild_herds`.

use crate::hashing::FxHashMap;
use crate::organism::animal::AnimalKind;
use crate::sim::simulation::*;
use crate::world::tiles::Tile;
use rand::RngExt;

/// How far (Manhattan tiles) a grazer looks for its herd.
pub(crate) const HERD_RANGE: f32 = 8.0;
/// A herd member farther than this from its leader closes up.
const CLOSE_UP_DISTANCE: f32 = 3.0;

/// Grazers that travel as a herd and move with the seasons.
pub(crate) fn herding(kind: AnimalKind) -> bool {
    matches!(
        kind,
        AnimalKind::Deer | AnimalKind::Sheep | AnimalKind::Cow | AnimalKind::Horse
    )
}

impl Simulation {
    /// One herding step for every grazer that has herd company. Positions are
    /// read before any herd member moves, so the order of the list does not
    /// change where a herd goes.
    pub(crate) fn tick_herds(&mut self) {
        let grazers: Vec<usize> = (0..self.wildlife.animals.len())
            .filter(|&i| {
                let a = &self.wildlife.animals[i];
                let pack = a.kind == AnimalKind::Wolf && a.pack_quarry.is_none() && !a.hunting;
                a.alive && (herding(a.kind) || pack) && !a.sleeping && !a.away && !a.is_tame()
            })
            .collect();
        // Where each stood before anyone closed up, by kind and lowest id first.
        let mut snap: FxHashMap<AnimalKind, Vec<(usize, f32, f32)>> = FxHashMap::default();
        for &i in &grazers {
            let a = &self.wildlife.animals[i];
            snap.entry(a.kind).or_default().push((a.id, a.x, a.y));
        }
        for kin in snap.values_mut() {
            kin.sort_unstable_by_key(|&(id, ..)| id);
        }

        for ai in grazers {
            let a = &self.wildlife.animals[ai];
            let (id, x, y) = (a.id, a.x, a.y);
            // The leader: the lowest id of its kind within range.
            let leader = snap[&a.kind]
                .iter()
                .find(|&&(_, ox, oy)| (ox - x).abs() + (oy - y).abs() <= HERD_RANGE);
            let Some(&(lead, lx, ly)) = leader else { continue };
            if lead == id {
                continue;
            }
            if (lx - x).abs() + (ly - y).abs() <= CLOSE_UP_DISTANCE || self.rng.random::<f32>() < 0.4 {
                continue;
            }
            if self.wildlife.animals[ai].homing {
                continue;
            }
            let step = |d: f32| {
                if d > 0.5 {
                    1
                } else if d < -0.5 {
                    -1
                } else {
                    0
                }
            };
            let dx = step(lx - x);
            let dy = step(ly - y);
            // Close up through open ground: diagonal first, then the free axis.
            for (sx, sy) in [(dx, dy), (dx, 0), (0, dy)] {
                if sx == 0 && sy == 0 {
                    continue;
                }
                let nx = x as i32 + sx;
                let ny = y as i32 + sy;
                if matches!(
                    self.grid.get(nx, ny),
                    Tile::Void | Tile::Rock | Tile::Water | Tile::Fire
                ) {
                    continue;
                }
                self.wildlife.animals[ai].x = nx as f32;
                self.wildlife.animals[ai].y = ny as f32;
                break;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::animal::Animal;

    fn grassland(sim: &mut Simulation) {
        for x in 30..=70 {
            for y in 30..=70 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
    }

    #[test]
    fn deer_that_find_each_other_close_up_on_the_leader() {
        let mut sim = Simulation::new(0xDEE2);
        grassland(&mut sim);
        sim.wildlife.animals.clear();
        // Every deer starts within HERD_RANGE of the leader, so it follows the leader itself rather than a
        // neighbour that may close up first and leave it out of range (which made this depend on the draws).
        for (id, x) in [(1usize, 40.0f32), (2, 44.0), (3, 48.0)] {
            sim.wildlife
                .animals
                .push(Animal::new(id, x, 50.0, AnimalKind::Deer));
        }
        let spread = |sim: &Simulation| {
            let xs: Vec<f32> = sim.wildlife.animals.iter().map(|a| a.x).collect();
            xs.iter().cloned().fold(f32::MIN, f32::max) - xs.iter().cloned().fold(f32::MAX, f32::min)
        };
        let before = spread(&sim);
        sim.tick_count = 100;
        for _ in 0..60 {
            sim.tick_herds();
        }
        assert!(
            spread(&sim) < before,
            "the herd should close up ({} -> {})",
            before,
            spread(&sim)
        );
    }
}
