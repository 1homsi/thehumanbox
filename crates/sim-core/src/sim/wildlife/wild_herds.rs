//! Wild herds and packs keep themselves going. Every wild animal belongs to a
//! stretch of land; it breeds there while the land has room for more of its
//! kind and a mate is near. A crowded herd sends a few of its young to empty
//! land, which is the only way hunted-out country fills again. Grazing herds
//! leave poor pasture, and in autumn walk to milder ground and home in spring.

use super::herds::herding;
use super::pasture::{patch, PATCH, PATCHES};
use crate::hashing::FxHashMap;
use crate::organism::animal::Animal;
use crate::organism::animal::AnimalKind;
use crate::sim::beat;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::cosmos::YEAR_LENGTH_TICKS;
use crate::sim::simulation::*;
use crate::sim::spatial::SpatialIndex;
use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
use crate::world::tiles::Biome;
use rand::RngExt;

/// Ticks between two rounds of breeding.
const BREED_STEP: u64 = 60;
/// Chance each tick that a rested adult bears young on the best land with nobody else around.
const BIRTH_CHANCE: f32 = 0.0005;
/// Ticks an animal rests between two births.
const BIRTH_REST: u64 = 800;
/// How far (Manhattan tiles) an animal finds a mate.
const MATE_RANGE: f32 = 14.0;
/// The animals of a kind this close (Manhattan tiles) share the land's room.
pub(crate) const CROWD_RANGE: f32 = 20.0;
/// How far (Manhattan tiles) a pack's hunting ground reaches, and the prey each hunter needs in it: a wolf
/// makes one or two kills a year, about what one grown grazer bears.
const HUNTING_GROUND: f32 = 30.0;
const PREY_PER_HUNTER: f32 = 2.0;

/// Ticks between two looks at where a herd should live.
const RANGE_STEP: u64 = 300;
/// How far (Manhattan tiles) an animal on its own looks for others of its kind.
const SEEK_RANGE: f32 = 160.0;
/// How full of its kind the land must be before a few young leave it.
const CROWDED: f32 = 0.7;
/// Chance each look that a crowded herd sends some out, and how many go together.
const LEAVE_CHANCE: f32 = 0.25;
const PARTY: usize = 3;
/// How far (tiles, each way) a party looks for empty land.
const NEW_LAND: i32 = 70;
/// Grazing under this makes a herd look for better.
const POOR_PASTURE: f32 = 0.3;
/// The usual temperature a herd winters at or above: winter takes twelve degrees off it.
const WINTER_MILD: f32 = 12.0;

/// How close (tiles, each way) to someone's home the land belongs to people, and predators do not live.
const HOME_LAND: i32 = 12;

/// Ticks a kind must be gone before a few wander in from beyond the map; sooner in an almost empty world.
const ABSENCE: u64 = YEAR_LENGTH_TICKS;
const ABSENCE_EMPTY_WORLD: u64 = SEASON_LENGTH;
const EMPTY_WORLD: usize = 40;
/// People this close (Manhattan tiles) keep newcomers from entering there.
const NEWCOMER_DISTANCE: f32 = 40.0;

/// The herds a new world starts with, before people have hunted any: kind, groups, animals in each.
const FIRST_HERDS: [(AnimalKind, usize, usize); 13] = [
    (AnimalKind::Rabbit, 8, 6),
    (AnimalKind::Deer, 7, 7),
    (AnimalKind::Boar, 7, 5),
    (AnimalKind::Bird, 6, 5),
    (AnimalKind::Fish, 6, 6),
    (AnimalKind::Wolf, 5, 4),
    (AnimalKind::Bear, 5, 2),
    (AnimalKind::Sheep, 5, 6),
    (AnimalKind::Cow, 5, 5),
    (AnimalKind::Horse, 5, 5),
    (AnimalKind::Chicken, 5, 5),
    (AnimalKind::Fox, 5, 3),
    (AnimalKind::Cat, 3, 3),
];

/// The most of a kind the whole world holds.
fn kind_cap(k: AnimalKind) -> usize {
    match k {
        AnimalKind::Rabbit => 130,
        AnimalKind::Deer => 110,
        AnimalKind::Boar => 90,
        AnimalKind::Bird => 120,
        AnimalKind::Fish => 110,
        AnimalKind::Wolf => 45,
        AnimalKind::Dog => 40,
        AnimalKind::Bear => 18,
        AnimalKind::Sheep => 90,
        AnimalKind::Cow => 70,
        AnimalKind::Horse => 60,
        AnimalKind::Chicken => 80,
        AnimalKind::Fox => 70,
        AnimalKind::Cat => 60,
        AnimalKind::Penguin => 60,
        AnimalKind::Camel => 40,
        AnimalKind::Frog => 90,
        AnimalKind::Whale => 40,
        AnimalKind::Duck => 70,
        AnimalKind::Bee => 60,
        AnimalKind::Owl => 30,
        AnimalKind::Eagle => 24,
        AnimalKind::Snake => 30,
        AnimalKind::Crocodile => 20,
        AnimalKind::Monkey => 40,
        AnimalKind::Goat => 50,
        AnimalKind::Elephant => 25,
        AnimalKind::Lion => 25,
        AnimalKind::Zebra => 40,
        AnimalKind::PolarBear => 15,
        AnimalKind::Kangaroo => 30,
        // Summoned, never born.
        AnimalKind::Zombie | AnimalKind::Demon | AnimalKind::Dragon | AnimalKind::Alien | AnimalKind::Ufo => {
            0
        }
    }
}

/// How well a kind breeds in a biome: about 1 at home, 0 where it bears no young.
fn suits(kind: AnimalKind, biome: Biome) -> f32 {
    match (kind, biome) {
        // Pups born to people's dogs are not wild; monsters never breed.
        (AnimalKind::Dog, _) => 0.0,
        _ if kind.monster() => 0.0,
        (AnimalKind::Bird | AnimalKind::Boar, Biome::Jungle) => 1.5,
        (AnimalKind::Deer | AnimalKind::Horse | AnimalKind::Cow, Biome::Savanna) => 1.4,
        (AnimalKind::Rabbit, Biome::Grassland) => 1.5,
        (AnimalKind::Rabbit, Biome::Wetland) => 1.3,
        (AnimalKind::Rabbit, Biome::Savanna) => 1.2,
        (AnimalKind::Rabbit, Biome::Forest) => 1.0,
        (AnimalKind::Rabbit, Biome::Taiga | Biome::Tundra) => 0.5,
        (AnimalKind::Rabbit, Biome::Desert) => 0.4,
        (AnimalKind::Deer, Biome::Forest) => 1.6,
        (AnimalKind::Deer, Biome::Grassland) => 1.2,
        (AnimalKind::Deer, Biome::Wetland | Biome::Taiga) => 1.0,
        (AnimalKind::Deer, Biome::Tundra) => 0.6,
        (AnimalKind::Deer, Biome::Desert) => 0.3,
        (AnimalKind::Boar, Biome::Forest) => 1.8,
        (AnimalKind::Boar, Biome::Wetland) => 1.5,
        (AnimalKind::Boar, Biome::Grassland) => 1.0,
        (AnimalKind::Boar, _) => 0.3,
        (AnimalKind::Bird, Biome::Forest) => 1.4,
        (AnimalKind::Bird, Biome::Wetland) => 1.3,
        (AnimalKind::Bird, Biome::Grassland) => 1.1,
        (AnimalKind::Bird, Biome::Tundra) => 0.7,
        (AnimalKind::Bird, Biome::Desert) => 0.4,
        (AnimalKind::Fish, Biome::Wetland) => 1.0,
        (AnimalKind::Fish, _) => 0.7,
        (AnimalKind::Wolf, Biome::Forest) => 1.2,
        (AnimalKind::Wolf, Biome::Tundra) => 1.4,
        (AnimalKind::Wolf, Biome::Grassland) => 0.8,
        (AnimalKind::Bear, Biome::Forest) => 1.3,
        (AnimalKind::Bear, Biome::Tundra) => 1.1,
        (AnimalKind::Sheep, Biome::Grassland) => 1.5,
        (AnimalKind::Sheep, Biome::Tundra) => 0.8,
        (AnimalKind::Sheep, _) => 0.5,
        (AnimalKind::Cow, Biome::Grassland) => 1.4,
        (AnimalKind::Cow, Biome::Wetland) => 1.0,
        (AnimalKind::Horse, Biome::Grassland) => 1.5,
        (AnimalKind::Chicken, Biome::Grassland) => 1.2,
        (AnimalKind::Chicken, Biome::Forest) => 0.8,
        // Everything else breeds at home and hardly anywhere else.
        _ if kind.habitat().is_empty() || kind.habitat().contains(&biome) => 1.0,
        _ => 0.2,
    }
}

/// How many of a kind a stretch of good land keeps.
fn herd_room(kind: AnimalKind) -> f32 {
    match kind {
        AnimalKind::Deer | AnimalKind::Sheep | AnimalKind::Rabbit | AnimalKind::Bird | AnimalKind::Fish => {
            14.0
        }
        AnimalKind::Cow | AnimalKind::Horse | AnimalKind::Zebra | AnimalKind::Penguin => 12.0,
        AnimalKind::Wolf | AnimalKind::Lion => 8.0,
        AnimalKind::Fox | AnimalKind::Elephant => 6.0,
        AnimalKind::Bear | AnimalKind::PolarBear | AnimalKind::Crocodile | AnimalKind::Eagle => 3.0,
        _ => 10.0,
    }
}

fn hunts_in_packs(kind: AnimalKind) -> bool {
    matches!(kind, AnimalKind::Wolf | AnimalKind::Lion)
}

/// Lives by its own means: not kept, bonded or summoned from another world.
pub(crate) fn roams(a: &Animal) -> bool {
    a.alive && !a.is_tame() && !a.kind.monster()
}

fn apart(a: &Animal, x: f32, y: f32) -> f32 {
    (a.x - x).abs() + (a.y - y).abs()
}

/// Whether an animal of this kind walks from one tile to the other the way animals walk (see
/// `Animal::move_toward`): both ways at once, then straight on.
fn clear_walk(grid: &WorldGrid, kind: AnimalKind, from: (i32, i32), to: (i32, i32)) -> bool {
    if !WorldGrid::in_bounds(to.0, to.1) || !kind.fits_ground(grid.get(to.0, to.1)) {
        return false;
    }
    let (mut x, mut y) = from;
    while (x, y) != to {
        x += (to.0 - x).signum();
        y += (to.1 - y).signum();
        if !kind.flies() && !kind.fits_ground(grid.get(x, y)) {
            return false;
        }
    }
    true
}

/// The lie of the land while the herds choose where to live: who is where, and the patches near homes.
struct Lie {
    index: SpatialIndex,
    settled: Vec<bool>,
}

impl Lie {
    /// Predators do not live beside people.
    fn closed_to(&self, kind: AnimalKind, (x, y): (i32, i32)) -> bool {
        kind.predator() && patch(x, y).is_some_and(|p| self.settled[p])
    }
}

impl Simulation {
    fn lie_of_the_land(&self) -> Lie {
        let mut settled = vec![false; PATCHES];
        let step = PATCH as i32;
        for o in self.organisms.iter().filter(|o| o.alive) {
            let (x, y) = (o.home_x as i32, o.home_y as i32);
            for dy in (-HOME_LAND..=HOME_LAND).step_by(step as usize) {
                for dx in (-HOME_LAND..=HOME_LAND).step_by(step as usize) {
                    if let Some(p) = patch(x + dx, y + dy) {
                        settled[p] = true;
                    }
                }
            }
        }
        Lie {
            index: SpatialIndex::build_animals(&self.wildlife.animals, 10),
            settled,
        }
    }

    /// A tile this kind can live on: its own habitat if any turns up, else any free ground.
    fn wild_spot(&mut self, kind: AnimalKind) -> Option<(i32, i32)> {
        let habitat = kind.habitat();
        for attempt in 0..60 {
            let x = self.rng.random_range(3..(WIDTH as i32 - 3));
            let y = self.rng.random_range(3..(HEIGHT as i32 - 3));
            let at_home = habitat.is_empty() || attempt >= 40 || habitat.contains(&self.grid.biome_at(x, y));
            if kind.fits_ground(self.grid.get(x, y)) && at_home {
                return Some((x, y));
            }
        }
        None
    }

    /// A few of a kind together at a spot.
    fn settle_herd(&mut self, kind: AnimalKind, (x, y): (i32, i32), count: usize) {
        for _ in 0..count {
            let (nx, ny) = self.birth_spot(kind, x, y);
            let id = self.wildlife.next_animal_id;
            self.wildlife.next_animal_id += 1;
            let mut a = Animal::new(id, nx as f32, ny as f32, kind);
            a.range = Some((x, y));
            self.wildlife.animals.push(a);
        }
    }

    /// Free ground within three tiles of (`x`, `y`), or the tile itself.
    fn birth_spot(&mut self, kind: AnimalKind, x: i32, y: i32) -> (i32, i32) {
        for _ in 0..4 {
            let to = (
                x + self.rng.random_range(-3..=3),
                y + self.rng.random_range(-3..=3),
            );
            if clear_walk(&self.grid, kind, (x, y), to) {
                return to;
            }
        }
        (x, y)
    }

    pub(crate) fn spawn_animal_of_kind(&mut self, kind: AnimalKind, count: usize) {
        if let Some(at) = self.wild_spot(kind) {
            self.settle_herd(kind, at, count);
        }
    }

    pub(crate) fn spawn_first_herds(&mut self) {
        for (kind, groups, size) in FIRST_HERDS {
            for _ in 0..groups {
                self.spawn_animal_of_kind(kind, size);
            }
        }
    }

    /// Wild animals of `kind` within `reach` of a place, by index.
    fn kin_near(&self, index: &SpatialIndex, kind: AnimalKind, x: f32, y: f32, reach: f32) -> Vec<usize> {
        let mut near = index.query(x as i32, y as i32, reach as i32);
        near.retain(|&i| {
            self.wildlife
                .animals
                .get(i)
                .is_some_and(|a| a.kind == kind && roams(a) && apart(a, x, y) <= reach)
        });
        near.sort_unstable();
        near
    }

    /// How many of `kind` the land round a place keeps. A pack also needs game in its hunting ground.
    fn room_for(&self, index: &SpatialIndex, kind: AnimalKind, x: f32, y: f32) -> f32 {
        if kind.aquatic() {
            return herd_room(kind);
        }
        let room = herd_room(kind) * suits(kind, self.grid.biome_at(x as i32, y as i32)).min(1.0);
        if !hunts_in_packs(kind) {
            return room;
        }
        room.min(self.game_near(index, x, y) as f32 / PREY_PER_HUNTER)
    }

    /// The wild prey in a hunting ground round (`x`, `y`).
    fn game_near(&self, index: &SpatialIndex, x: f32, y: f32) -> usize {
        index
            .query(x as i32, y as i32, HUNTING_GROUND as i32)
            .into_iter()
            .filter(|&i| {
                self.wildlife
                    .animals
                    .get(i)
                    .is_some_and(|a| a.kind.is_prey() && roams(a) && apart(a, x, y) <= HUNTING_GROUND)
            })
            .count()
    }

    /// Young are born in spring and summer to well-fed adults with a mate near, beside the herd, fewer
    /// as the land fills with their kind.
    pub(crate) fn tick_wild_births(&mut self) {
        let steps = beat::beats(self.tick_count, BREED_STEP, 17);
        if steps == 0 || !matches!(self.season(), "recovery" | "abundance") {
            return;
        }
        let now = self.tick_count;
        let ready = |a: &Animal| roams(a) && !a.is_young(now) && !a.away && !a.sleeping;
        let index = SpatialIndex::build_animals(&self.wildlife.animals, 10);
        let alive = self.wildlife.animals.iter().filter(|a| a.alive).count();
        let room_in_world = (1.0 - (alive as f32 - 600.0).max(0.0) / 400.0).max(0.0);
        let mut of_kind: FxHashMap<AnimalKind, usize> = FxHashMap::default();
        for a in self.wildlife.animals.iter().filter(|a| a.alive) {
            *of_kind.entry(a.kind).or_insert(0) += 1;
        }
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            if !ready(a) || a.energy <= 0.70 || now.saturating_sub(a.last_reproduced) <= BIRTH_REST {
                continue;
            }
            let (kind, x, y, range) = (a.kind, a.x, a.y, a.range);
            if of_kind[&kind] >= kind_cap(kind) {
                continue;
            }
            let kin = self.kin_near(&index, kind, x, y, CROWD_RANGE);
            let mate = |&j: &usize| {
                j != i
                    && ready(&self.wildlife.animals[j])
                    && apart(&self.wildlife.animals[j], x, y) <= MATE_RANGE
            };
            if !kin.iter().any(mate) {
                continue;
            }
            let room = self.room_for(&index, kind, x, y);
            let free = (1.0 - kin.len() as f32 / room.max(0.1)).max(0.0);
            let per_tick =
                BIRTH_CHANCE * suits(kind, self.grid.biome_at(x as i32, y as i32)) * free * room_in_world;
            let chance = (per_tick * (steps * BREED_STEP) as f32).min(0.5);
            if chance <= 0.0 || self.rng.random::<f32>() >= chance {
                continue;
            }
            let (nx, ny) = self.birth_spot(kind, x as i32, y as i32);
            let id = self.wildlife.next_animal_id;
            self.wildlife.next_animal_id += 1;
            let mut young = Animal::new(id, nx as f32, ny as f32, kind);
            young.born_tick = now.max(1);
            young.range = range;
            self.wildlife.animals.push(young);
            self.wildlife.animals[i].last_reproduced = now;
            *of_kind.entry(kind).or_insert(0) += 1;
        }
    }

    /// Each herd's lead decides where the herd lives; the rest take it from the lead.
    pub(crate) fn tick_wild_ranges(&mut self) {
        let steps = beat::beats(self.tick_count, RANGE_STEP, 110);
        if steps == 0 {
            return;
        }
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            if !roams(a) || a.kind.aquatic() || a.sleeping || a.away {
                continue;
            }
            let here = (a.x as i32, a.y as i32);
            let lost = a.homing
                && a.range
                    .is_some_and(|to| !clear_walk(&self.grid, a.kind, here, to));
            if a.range.is_none() || lost {
                self.wildlife.animals[i].range = Some(here);
                self.wildlife.animals[i].homing = false;
            }
        }
        let lie = self.lie_of_the_land();
        let mut near = Vec::new();
        for i in 0..self.wildlife.animals.len() {
            let a = &self.wildlife.animals[i];
            if !roams(a) || a.kind.aquatic() || a.sleeping || a.away || a.homing {
                continue;
            }
            lie.index
                .query_into(a.x as i32, a.y as i32, CROWD_RANGE as i32, &mut near);
            let follows = near.iter().any(|&j| {
                let b = &self.wildlife.animals[j];
                b.id < a.id && b.kind == a.kind && roams(b) && apart(b, a.x, a.y) <= CROWD_RANGE
            });
            if follows {
                continue;
            }
            let herd = self.kin_near(&lie.index, a.kind, a.x, a.y, CROWD_RANGE);
            let (kind, x, y) = (a.kind, a.x, a.y);
            if self.leave_people(&lie, i, &herd) {
                continue;
            } else if herd.len() < 2 {
                self.seek_company(&lie, i);
            } else if (herding(kind) && self.follow_the_seasons(&lie, i, &herd))
                || (hunts_in_packs(kind) && self.follow_the_game(&lie, i, &herd))
            {
                continue;
            } else if herd.len() > PARTY
                && herd.len() as f32 > CROWDED * self.room_for(&lie.index, kind, x, y)
                && self.season() != "scarcity"
                && self.rng.random::<f32>() < (LEAVE_CHANCE * steps as f32).min(0.8)
            {
                self.send_out_young(&lie, i, &herd);
            } else if kind.grazes() {
                let grazing =
                    |sim: &Self, p: (i32, i32)| sim.wildlife.pasture.quality_around(&sim.grid, p.0, p.1);
                let now = grazing(self, (x as i32, y as i32));
                if now < POOR_PASTURE {
                    if let Some(to) = self.best_leg(&lie, i, now + 0.1, grazing) {
                        self.move_herd(&herd, to);
                    }
                }
            }
        }
    }

    fn move_herd(&mut self, herd: &[usize], to: (i32, i32)) {
        for &j in herd {
            self.wildlife.animals[j].range = Some(to);
            self.wildlife.animals[j].homing = true;
        }
    }

    /// The best place within a day's walk of an animal, if any scores above `least`.
    fn best_leg(
        &self,
        lie: &Lie,
        i: usize,
        least: f32,
        score: impl Fn(&Self, (i32, i32)) -> f32,
    ) -> Option<(i32, i32)> {
        let a = &self.wildlife.animals[i];
        let from = (a.x as i32, a.y as i32);
        let mut best = (least, None);
        for (dx, dy) in super::flocks::HEADINGS {
            for far in [12, 24] {
                let to = (from.0 + dx * far, from.1 + dy * far);
                if !WorldGrid::in_bounds(to.0, to.1) || lie.closed_to(a.kind, to) {
                    continue;
                }
                let s = score(self, to);
                if s > best.0 && clear_walk(&self.grid, a.kind, from, to) {
                    best = (s, Some(to));
                }
            }
        }
        best.1
    }

    /// Predators whose land people have settled move off it, to where there is most game.
    fn leave_people(&mut self, lie: &Lie, i: usize, pack: &[usize]) -> bool {
        let a = &self.wildlife.animals[i];
        if !a.range.is_some_and(|at| lie.closed_to(a.kind, at)) {
            return false;
        }
        let there = |sim: &Self, p: (i32, i32)| sim.game_near(&lie.index, p.0 as f32, p.1 as f32) as f32;
        let to = self.best_leg(lie, i, -1.0, there);
        if let Some(to) = to {
            self.move_herd(pack, to);
        }
        to.is_some()
    }

    /// An animal with no others of its kind about goes to live with the nearest it can walk to.
    fn seek_company(&mut self, lie: &Lie, i: usize) {
        let a = &self.wildlife.animals[i];
        let nearest = self
            .wildlife
            .animals
            .iter()
            .filter(|b| b.id != a.id && b.kind == a.kind && roams(b) && !b.away)
            .map(|b| (apart(b, a.x, a.y), b.x as i32, b.y as i32))
            .filter(|&(d, ..)| d <= SEEK_RANGE)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        let Some((d, x, y)) = nearest else {
            return;
        };
        let closer = |_: &Self, p: (i32, i32)| -((p.0 - x).abs() + (p.1 - y).abs()) as f32;
        let open = clear_walk(&self.grid, a.kind, (a.x as i32, a.y as i32), (x, y));
        let to = if open && !lie.closed_to(a.kind, (x, y)) {
            Some((x, y))
        } else {
            self.best_leg(lie, i, -d, closer)
        };
        if let Some(to) = to {
            self.move_herd(&[i], to);
        }
    }

    /// Where winter will bite, a herd walks to milder ground in autumn, a leg at a time, and stops once it
    /// is mild enough. In spring it goes back the way it came. True while it is on the move.
    fn follow_the_seasons(&mut self, lie: &Lie, i: usize, herd: &[usize]) -> bool {
        let a = &self.wildlife.animals[i];
        let here = (a.x as i32, a.y as i32);
        let warmth = |sim: &Self, (x, y): (i32, i32)| {
            if sim.wildlife.pasture.quality(&sim.grid, x, y) > 0.0 {
                sim.grid.temperature[WorldGrid::idx(x, y)].min(WINTER_MILD)
            } else {
                f32::MIN
            }
        };
        match self.season() {
            "decline" | "scarcity" => {
                let now = self.grid.temperature[WorldGrid::idx(here.0, here.1)];
                if now >= WINTER_MILD {
                    return false;
                }
                let home = a.summer_range.or(a.range);
                let Some(to) = self.best_leg(lie, i, now + 0.5, warmth) else {
                    return false;
                };
                for &j in herd {
                    self.wildlife.animals[j].summer_range = home;
                }
                self.move_herd(herd, to);
                true
            }
            _ => {
                let Some(home) = a.summer_range else {
                    return false;
                };
                let left = |_: &Self, p: (i32, i32)| -((p.0 - home.0).abs() + (p.1 - home.1).abs()) as f32;
                let away = left(self, here);
                let to = if clear_walk(&self.grid, a.kind, here, home) {
                    Some(home)
                } else {
                    self.best_leg(lie, i, away, left)
                };
                // Home, or as near as the land lets them come.
                let arrived = to.is_none() || to == Some(home);
                for &j in herd {
                    self.wildlife.animals[j].summer_range = if arrived { None } else { Some(home) };
                }
                if let Some(to) = to {
                    self.move_herd(herd, to);
                }
                to.is_some()
            }
        }
    }

    /// A pack whose ground holds too little game for it moves to where there is more.
    fn follow_the_game(&mut self, lie: &Lie, i: usize, pack: &[usize]) -> bool {
        let a = &self.wildlife.animals[i];
        let game = self.game_near(&lie.index, a.x, a.y);
        if game as f32 >= pack.len() as f32 * PREY_PER_HUNTER {
            return false;
        }
        let there = |sim: &Self, p: (i32, i32)| sim.game_near(&lie.index, p.0 as f32, p.1 as f32) as f32;
        let to = self.best_leg(lie, i, game as f32, there);
        if let Some(to) = to {
            self.move_herd(pack, to);
        }
        to.is_some()
    }

    /// The youngest grown animals of a crowded herd leave together for land their kind has not filled.
    fn send_out_young(&mut self, lie: &Lie, i: usize, herd: &[usize]) {
        let kind = self.wildlife.animals[i].kind;
        let mut party: Vec<usize> = herd
            .iter()
            .copied()
            .filter(|&j| j != i && !self.wildlife.animals[j].is_young(self.tick_count))
            .collect();
        party.sort_unstable_by_key(|&j| std::cmp::Reverse(self.wildlife.animals[j].id));
        party.truncate(PARTY);
        if party.len() < 2 {
            return;
        }
        let from = (
            self.wildlife.animals[party[0]].x as i32,
            self.wildlife.animals[party[0]].y as i32,
        );
        let mut best: Option<(f32, (i32, i32))> = None;
        for _ in 0..12 {
            let to = (
                from.0 + self.rng.random_range(-NEW_LAND..=NEW_LAND),
                from.1 + self.rng.random_range(-NEW_LAND..=NEW_LAND),
            );
            if !WorldGrid::in_bounds(to.0, to.1)
                || lie.closed_to(kind, to)
                || !clear_walk(&self.grid, kind, from, to)
            {
                continue;
            }
            let (x, y) = (to.0 as f32, to.1 as f32);
            let there = self.kin_near(&lie.index, kind, x, y, CROWD_RANGE).len() as f32;
            let room = self.room_for(&lie.index, kind, x, y);
            if there + party.len() as f32 > room * CROWDED {
                continue;
            }
            let mut worth = suits(kind, self.grid.biome_at(to.0, to.1)) * (1.0 - there / room)
                - super::wary_game::wariness_in(&self.wildlife.game_wariness, x, y);
            if kind.grazes() {
                worth *= self.wildlife.pasture.quality_around(&self.grid, to.0, to.1);
            }
            if worth > best.map_or(0.0, |b| b.0) {
                best = Some((worth, to));
            }
        }
        if let Some((_, to)) = best {
            self.move_herd(&party, to);
        }
    }

    /// A kind with no pair left anywhere stays gone for a year; then a few wander in where the land meets
    /// the edge of the map, far from people.
    pub(crate) fn tick_newcomers(&mut self) {
        if self.tick_count == 0 || !beat::falls(self.tick_count, 600) {
            return;
        }
        let now = self.tick_count;
        let wild = self.wildlife.animals.iter().filter(|a| roams(a)).count();
        let wait = if wild < EMPTY_WORLD {
            ABSENCE_EMPTY_WORLD
        } else {
            ABSENCE
        };
        for (kind, _, size) in FIRST_HERDS {
            let left: Vec<(f32, f32)> = self
                .wildlife
                .animals
                .iter()
                .filter(|a| roams(a) && a.kind == kind)
                .map(|a| (a.x, a.y))
                .collect();
            let paired = left.iter().enumerate().any(|(i, a)| {
                left[i + 1..]
                    .iter()
                    .any(|b| (a.0 - b.0).abs() + (a.1 - b.1).abs() <= SEEK_RANGE)
            });
            if paired {
                self.wildlife.wild_gone_since.swap_remove(&kind);
                continue;
            }
            let since = *self.wildlife.wild_gone_since.entry(kind).or_insert(now);
            if now - since < wait {
                continue;
            }
            if let Some(at) = self.wild_edge(kind) {
                self.settle_herd(kind, at, size.max(2));
                self.wildlife.wild_gone_since.swap_remove(&kind);
            }
        }
    }

    /// Of many places a kind could live, the one nearest the edge of the map with nobody near.
    fn wild_edge(&mut self, kind: AnimalKind) -> Option<(i32, i32)> {
        let mut best: Option<(i32, (i32, i32))> = None;
        for _ in 0..60 {
            let Some((x, y)) = self.wild_spot(kind) else {
                continue;
            };
            let edge = x.min(WIDTH as i32 - 1 - x).min(y).min(HEIGHT as i32 - 1 - y);
            if best.is_some_and(|(d, _)| d <= edge) {
                continue;
            }
            let peopled = self
                .organisms
                .iter()
                .any(|o| o.alive && (o.x - x as f32).abs() + (o.y - y as f32).abs() <= NEWCOMER_DISTANCE);
            if !peopled {
                best = Some((edge, (x, y)));
            }
        }
        best.map(|(_, at)| at)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::tiles::Tile;

    /// A world that is one grassland or forest, with nobody in it and an even climate.
    fn empty_land(biome: Biome) -> Simulation {
        let mut sim = Simulation::new(0x4E2D);
        sim.organisms.clear();
        sim.wildlife.animals.clear();
        sim.grid.tiles.fill(Tile::Grass as i8);
        sim.grid.biome.fill(biome as u8);
        sim.grid.fertility.fill(biome.base_fertility());
        sim.grid.temperature.fill(18.0);
        sim
    }

    fn place(sim: &mut Simulation, kind: AnimalKind, count: usize, x: i32, y: i32) {
        for k in 0..count as i32 {
            let id = sim.wildlife.next_animal_id;
            sim.wildlife.next_animal_id += 1;
            let at = ((x + k % 4) as f32, (y + k / 4) as f32);
            sim.wildlife.animals.push(Animal::new(id, at.0, at.1, kind));
        }
    }

    /// Runs the animals alone for `ticks`, `stride` at a time.
    fn run(sim: &mut Simulation, ticks: u64, stride: u64) {
        sim.pace.stride = stride;
        beat::set_span(stride);
        for _ in 0..ticks / stride {
            sim.tick_count += stride;
            sim.tick_animals(&FxHashMap::default());
        }
        beat::set_span(1);
    }

    fn count(sim: &Simulation, kind: AnimalKind) -> usize {
        sim.wildlife
            .animals
            .iter()
            .filter(|a| a.alive && a.kind == kind)
            .count()
    }

    #[test]
    fn a_herd_bears_young_at_any_speed_and_a_lone_animal_does_not() {
        for stride in [1, 256] {
            let mut sim = empty_land(Biome::Forest);
            place(&mut sim, AnimalKind::Deer, 10, 200, 200);
            place(&mut sim, AnimalKind::Horse, 1, 500, 200);
            sim.tick_count = 3 * SEASON_LENGTH;
            run(&mut sim, 2 * SEASON_LENGTH, stride);
            let deer = count(&sim, AnimalKind::Deer);
            assert!(
                (13..=60).contains(&deer),
                "stride {stride}: ten deer became {deer}"
            );
            let foals = sim
                .wildlife
                .animals
                .iter()
                .filter(|a| a.kind == AnimalKind::Horse && a.x > 400.0 && a.y > 100.0 && a.y < 300.0)
                .filter(|a| a.born_tick > 0)
                .count();
            assert_eq!(foals, 0, "stride {stride}: the lone horse bore young");
        }
    }

    #[test]
    fn released_animals_breed_at_home() {
        for (kind, biome) in [
            (AnimalKind::Fox, Biome::Taiga),
            (AnimalKind::Camel, Biome::Desert),
            (AnimalKind::Zebra, Biome::Savanna),
            (AnimalKind::Penguin, Biome::Tundra),
        ] {
            let mut sim = empty_land(biome);
            place(&mut sim, kind, 4, 300, 200);
            for a in &mut sim.wildlife.animals {
                a.range = Some((301, 200));
            }
            for year in 0..3 {
                sim.tick_count = (4 * year + 3) * SEASON_LENGTH;
                for _ in 0..2 * SEASON_LENGTH / BREED_STEP {
                    sim.tick_count += BREED_STEP;
                    sim.tick_count = sim.tick_count / BREED_STEP * BREED_STEP + 17;
                    sim.tick_wild_births();
                }
            }
            assert!(count(&sim, kind) > 4, "{} never bred", kind.name());
        }
    }

    #[test]
    fn a_pack_without_game_bears_no_pups() {
        let pups = |game: usize| {
            let mut sim = empty_land(Biome::Forest);
            place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
            place(&mut sim, AnimalKind::Deer, game, 310, 200);
            sim.tick_count = 3 * SEASON_LENGTH + 17;
            for _ in 0..2 * SEASON_LENGTH / BREED_STEP {
                sim.tick_count += BREED_STEP;
                sim.tick_wild_births();
            }
            count(&sim, AnimalKind::Wolf) - 3
        };
        assert_eq!(pups(1), 0);
        assert!(pups(40) > 0);
    }

    #[test]
    fn a_pack_follows_the_game() {
        let mut sim = empty_land(Biome::Forest);
        place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
        place(&mut sim, AnimalKind::Deer, 12, 348, 200);
        sim.tick_count = 110;
        sim.tick_wild_ranges();
        let wolves = || sim.wildlife.animals.iter().filter(|a| a.kind == AnimalKind::Wolf);
        assert!(wolves().all(|a| a.range.unwrap().0 > 310 && a.homing));
    }

    #[test]
    fn a_pack_moves_off_land_people_settle() {
        let mut sim = Simulation::new(0x4E2D);
        let mut settler = sim.organisms.swap_remove(0);
        (settler.home_x, settler.home_y) = (300.0, 200.0);
        let mut sim = empty_land(Biome::Forest);
        sim.organisms.push(settler);
        place(&mut sim, AnimalKind::Wolf, 3, 300, 200);
        place(&mut sim, AnimalKind::Deer, 12, 300, 206);
        let ranges = |sim: &Simulation, kind: AnimalKind| -> Vec<(i32, i32)> {
            let of_kind = sim.wildlife.animals.iter().filter(|a| a.kind == kind);
            of_kind.map(|a| a.range.unwrap()).collect()
        };
        sim.tick_count = 110;
        sim.tick_wild_ranges();
        let off = |&(x, y): &(i32, i32)| (x - 300).abs().max((y - 200).abs()) > HOME_LAND;
        assert!(ranges(&sim, AnimalKind::Wolf).iter().all(off));
        assert!(!ranges(&sim, AnimalKind::Deer).iter().any(off), "game stays");
    }

    #[test]
    fn hunted_out_land_fills_only_by_animals_walking_in() {
        let mut sim = empty_land(Biome::Forest);
        place(&mut sim, AnimalKind::Deer, 14, 200, 200);
        // The deer beyond x = 230 have all been hunted.
        let mut seen: FxHashMap<usize, (f32, f32)> = FxHashMap::default();
        let mut arrived = false;
        for _ in 0..2 * YEAR_LENGTH_TICKS {
            sim.tick_count += 1;
            sim.tick_animals(&FxHashMap::default());
            for a in sim.wildlife.animals.iter().filter(|a| a.kind == AnimalKind::Deer) {
                if let Some(&(x, y)) = seen.get(&a.id) {
                    assert!((a.x - x).abs() <= 2.0 && (a.y - y).abs() <= 2.0, "a deer jumped");
                } else if a.x > 240.0 && sim.tick_count > 1 {
                    assert!(a.born_tick > 0, "a deer came from nowhere at ({}, {})", a.x, a.y);
                    let parent = |&(x, y): &(f32, f32)| (x - a.x).abs() <= 6.0 && (y - a.y).abs() <= 6.0;
                    assert!(seen.values().any(parent), "a deer was born with no deer near");
                }
                arrived |= a.x > 240.0;
            }
            seen = sim
                .wildlife
                .animals
                .iter()
                .filter(|a| a.kind == AnimalKind::Deer)
                .map(|a| (a.id, (a.x, a.y)))
                .collect();
        }
        assert!(arrived, "the crowded herd never sent anyone out");
    }

    #[test]
    fn a_kind_gone_from_the_world_returns_after_a_year_at_the_edge() {
        let mut sim = empty_land(Biome::Grassland);
        for k in 0..6 {
            place(&mut sim, AnimalKind::Rabbit, 10, 100 + 90 * k, 200);
        }
        let mut since = 600;
        sim.tick_count = since;
        sim.tick_newcomers();
        while count(&sim, AnimalKind::Deer) == 0 {
            sim.tick_count += 600;
            sim.tick_newcomers();
            assert!(sim.tick_count < 3 * YEAR_LENGTH_TICKS);
        }
        since = sim.tick_count - since;
        assert_eq!(since, ABSENCE);
        assert_eq!(
            count(&sim, AnimalKind::Rabbit),
            60,
            "kinds that live on get no help"
        );
        assert!(sim
            .wildlife
            .animals
            .iter()
            .filter(|a| a.kind == AnimalKind::Deer)
            .all(|a| {
                a.x < 60.0 || a.y < 60.0 || a.x > WIDTH as f32 - 60.0 || a.y > HEIGHT as f32 - 60.0
            }));
    }

    #[test]
    fn herds_winter_on_milder_ground_in_both_hemispheres_and_go_home_in_spring() {
        for stride in [1, 256] {
            let mut sim = empty_land(Biome::Grassland);
            for y in 0..HEIGHT {
                let lat = (y as f32 / HEIGHT as f32 - 0.5).abs() * 2.0;
                for x in 0..WIDTH {
                    sim.grid.temperature[y * WIDTH + x] = 33.0 - 44.0 * lat;
                }
            }
            place(&mut sim, AnimalKind::Deer, 5, 200, 50);
            place(&mut sim, AnimalKind::Deer, 5, 500, 350);
            let mean_y = |sim: &Simulation, west: bool| {
                let ys: Vec<f32> = sim
                    .wildlife
                    .animals
                    .iter()
                    .filter(|a| a.kind == AnimalKind::Deer && (a.x < 350.0) == west)
                    .map(|a| a.y)
                    .collect();
                ys.iter().sum::<f32>() / ys.len() as f32
            };
            sim.tick_count = SEASON_LENGTH;
            run(&mut sim, SEASON_LENGTH, stride);
            let (n, s) = (mean_y(&sim, true), mean_y(&sim, false));
            assert!(
                (85.0..170.0).contains(&n),
                "stride {stride}: the northern herd is at {n}"
            );
            assert!(
                (230.0..315.0).contains(&s),
                "stride {stride}: the southern herd is at {s}"
            );
            sim.tick_count = 3 * SEASON_LENGTH;
            run(&mut sim, SEASON_LENGTH, stride);
            let (n, s) = (mean_y(&sim, true), mean_y(&sim, false));
            assert!(n < 80.0, "stride {stride}: the northern herd stayed at {n}");
            assert!(s > 320.0, "stride {stride}: the southern herd stayed at {s}");
        }
    }

    #[test]
    fn an_animal_settles_when_water_cuts_it_off_from_its_land() {
        let mut sim = empty_land(Biome::Grassland);
        for y in 0..HEIGHT as i32 {
            sim.grid.set(250, y, Tile::Water);
        }
        place(&mut sim, AnimalKind::Boar, 1, 200, 200);
        sim.wildlife.animals[0].range = Some((300, 200));
        run(&mut sim, 900, 1);
        let a = &sim.wildlife.animals[0];
        let (x, _) = a.range.unwrap();
        assert!(x < 250, "it still heads for land across the water");
    }

    #[test]
    fn ranges_pasture_and_absences_survive_a_save() {
        let mut sim = empty_land(Biome::Grassland);
        place(&mut sim, AnimalKind::Deer, 2, 200, 200);
        sim.wildlife.animals[0].range = Some((210, 200));
        sim.wildlife.animals[0].summer_range = Some((210, 120));
        sim.wildlife.pasture.cropped[7] = 0.5;
        sim.wildlife.pasture.soil[7] = 0.4;
        sim.wildlife.wild_gone_since.insert(AnimalKind::Wolf, 900);
        let dir = std::env::temp_dir().join(format!("wild-herds-{}.json", std::process::id()));
        let path = dir.to_str().unwrap();
        sim.save_result(path).unwrap();
        let back = Simulation::load_strict(0x4E2D, path).unwrap();
        std::fs::remove_file(path).ok();
        assert_eq!(back.wildlife.animals[0].range, Some((210, 200)));
        assert_eq!(back.wildlife.animals[0].summer_range, Some((210, 120)));
        assert_eq!(
            (back.wildlife.pasture.cropped[7], back.wildlife.pasture.soil[7]),
            (0.5, 0.4)
        );
        assert_eq!(back.wildlife.wild_gone_since.get(&AnimalKind::Wolf), Some(&900));
    }
}
