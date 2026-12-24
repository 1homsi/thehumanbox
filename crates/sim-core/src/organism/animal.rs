use crate::world::{
    grid::{WorldGrid, HEIGHT, WIDTH},
    tiles::{Biome, Tile},
};
use rand::{Rng, RngExt};
use serde::Serialize;

const DIRS: [(i32, i32); 8] = [
    (0, -1),
    (0, 1),
    (-1, 0),
    (1, 0),
    (-1, -1),
    (1, -1),
    (-1, 1),
    (1, 1),
];

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimalKind {
    Rabbit,
    Deer,
    Boar,
    Bird,
    Fish,
    Wolf,
    Dog,
    // Appended so saved worlds keep their numeric kinds (see storage/persistence/organism.rs).
    Bear,
    Sheep,
    Cow,
    Horse,
    Chicken,
    // Small wild animals: a fox is shy prey for wolves, a cat keeps to itself.
    Fox,
    Cat,
    // Released by the player only (no natural spawns): a penguin walks the snow,
    // a camel crosses the deserts, a frog sits by wet ground, a whale swims deep water.
    Penguin,
    Camel,
    Frog,
    Whale,
    // Released by the player only too: a duck waddles the wetlands and grass, a bee hums over the flowers.
    Duck,
    Bee,
    // Birds of prey, released by the player only: an owl keeps to the woods, an eagle circles the highlands.
    Owl,
    Eagle,
    // Reptiles, released by the player only: a snake slips over the sand, badlands and jungle; a crocodile
    // lurks in the swamps and, when hungry, hunts people as a bear does.
    Snake,
    Crocodile,
    // A monkey (released by the player only) swings through the jungle canopy and forages there.
    Monkey,
    // Released by the player only: a goat climbs the badlands and grass, and keeps clear of people.
    Goat,
    // Released by the player only: an elephant walks the savanna and grassland, and keeps clear of people.
    Elephant,
    // Released by the player only: a lion hunts over the savanna and grass, and when hungry it hunts people.
    Lion,
    // Released by the player only: a zebra grazes the savanna and grass, and runs from lions and people.
    Zebra,
    // Released by the player only: a polar bear walks the tundra and taiga, and when hungry it hunts people.
    PolarBear,
    // Released by the player only: a kangaroo bounds over the savanna and grass, and keeps clear of people.
    Kangaroo,
    // Monsters: summoned with god powers, never born or spawned naturally.
    Zombie,
    Demon,
    Dragon,
    Alien,
    Ufo,
}

impl AnimalKind {
    /// Every kind, for tables and tests.
    pub const ALL: [AnimalKind; 36] = [
        AnimalKind::Rabbit,
        AnimalKind::Deer,
        AnimalKind::Boar,
        AnimalKind::Bird,
        AnimalKind::Fish,
        AnimalKind::Wolf,
        AnimalKind::Dog,
        AnimalKind::Bear,
        AnimalKind::Sheep,
        AnimalKind::Cow,
        AnimalKind::Horse,
        AnimalKind::Chicken,
        AnimalKind::Fox,
        AnimalKind::Cat,
        AnimalKind::Penguin,
        AnimalKind::Camel,
        AnimalKind::Frog,
        AnimalKind::Whale,
        AnimalKind::Duck,
        AnimalKind::Bee,
        AnimalKind::Owl,
        AnimalKind::Eagle,
        AnimalKind::Snake,
        AnimalKind::Crocodile,
        AnimalKind::Goat,
        AnimalKind::Elephant,
        AnimalKind::Lion,
        AnimalKind::Zebra,
        AnimalKind::PolarBear,
        AnimalKind::Kangaroo,
        AnimalKind::Monkey,
        AnimalKind::Zombie,
        AnimalKind::Demon,
        AnimalKind::Dragon,
        AnimalKind::Alien,
        AnimalKind::Ufo,
    ];
    #[cfg(test)]
    pub(crate) const MONSTERS: [AnimalKind; 5] = [
        AnimalKind::Zombie,
        AnimalKind::Demon,
        AnimalKind::Dragon,
        AnimalKind::Alien,
        AnimalKind::Ufo,
    ];
    pub fn drain(self) -> f32 {
        match self {
            AnimalKind::Rabbit => 0.0007,
            AnimalKind::Deer => 0.0005,
            AnimalKind::Boar => 0.0006,
            AnimalKind::Bird => 0.0009,
            AnimalKind::Fish => 0.0004,
            AnimalKind::Wolf => 0.0008,
            AnimalKind::Dog => 0.0006,
            AnimalKind::Bear => 0.0009,
            AnimalKind::Sheep => 0.0005,
            AnimalKind::Cow => 0.0004,
            AnimalKind::Horse => 0.0005,
            AnimalKind::Chicken => 0.0006,
            AnimalKind::Fox => 0.0006,
            AnimalKind::Cat => 0.0005,
            AnimalKind::Penguin => 0.0005,
            AnimalKind::Camel => 0.0004,
            AnimalKind::Frog => 0.0006,
            AnimalKind::Whale => 0.0004,
            AnimalKind::Duck => 0.0005,
            AnimalKind::Bee => 0.0008,
            AnimalKind::Owl => 0.0006,
            AnimalKind::Eagle => 0.0006,
            AnimalKind::Snake => 0.0005,
            AnimalKind::Crocodile => 0.0004,
            AnimalKind::Monkey => 0.0006,
            AnimalKind::Goat => 0.0005,
            AnimalKind::Elephant => 0.0004,
            AnimalKind::Lion => 0.0008,
            AnimalKind::Zebra => 0.0005,
            AnimalKind::PolarBear => 0.0009,
            AnimalKind::Kangaroo => 0.0005,
            // Monsters do not eat. A UFO's energy is its visit: it leaves
            // after roughly 1200 ticks.
            // Zombies slowly rot (about 2500 ticks), so outbreaks burn out.
            AnimalKind::Zombie => 0.00032,
            AnimalKind::Demon | AnimalKind::Dragon | AnimalKind::Alien => 0.0,
            AnimalKind::Ufo => 0.0007,
        }
    }
    pub fn flee_radius(self) -> f32 {
        match self {
            AnimalKind::Rabbit => 6.0,
            AnimalKind::Deer => 4.5,
            AnimalKind::Boar => 3.0,
            AnimalKind::Bird => 7.0,
            AnimalKind::Fish => 0.0,
            AnimalKind::Wolf => 0.0,
            AnimalKind::Dog => 0.0,
            AnimalKind::Bear => 0.0,
            AnimalKind::Sheep => 4.0,
            AnimalKind::Cow => 2.5,
            AnimalKind::Horse => 5.0,
            AnimalKind::Chicken => 3.0,
            AnimalKind::Fox => 5.0,
            AnimalKind::Cat => 3.5,
            AnimalKind::Penguin => 3.5,
            AnimalKind::Camel => 2.0,
            AnimalKind::Frog => 4.0,
            AnimalKind::Whale => 0.0,
            AnimalKind::Duck => 3.0,
            AnimalKind::Bee => 0.0,
            AnimalKind::Owl => 3.0,
            AnimalKind::Eagle => 0.0,
            AnimalKind::Snake => 3.0,
            AnimalKind::Crocodile => 2.0,
            AnimalKind::Monkey => 3.0,
            AnimalKind::Goat => 3.5,
            AnimalKind::Elephant => 4.0,
            AnimalKind::Lion => 0.0,
            AnimalKind::Zebra => 4.5,
            AnimalKind::PolarBear => 0.0,
            AnimalKind::Kangaroo => 5.0,
            AnimalKind::Zombie
            | AnimalKind::Demon
            | AnimalKind::Dragon
            | AnimalKind::Alien
            | AnimalKind::Ufo => 0.0,
        }
    }
    pub fn step_size(self) -> i32 {
        match self {
            AnimalKind::Rabbit => 2,
            AnimalKind::Deer => 2,
            AnimalKind::Boar => 1,
            AnimalKind::Bird => 3,
            AnimalKind::Fish => 1,
            AnimalKind::Wolf => 2,
            AnimalKind::Dog => 2,
            AnimalKind::Bear => 1,
            AnimalKind::Sheep => 1,
            AnimalKind::Cow => 1,
            AnimalKind::Horse => 3,
            AnimalKind::Chicken => 1,
            AnimalKind::Fox => 2,
            AnimalKind::Cat => 2,
            AnimalKind::Penguin => 1,
            AnimalKind::Camel => 2,
            AnimalKind::Frog => 2,
            AnimalKind::Whale => 1,
            AnimalKind::Duck => 2,
            AnimalKind::Bee => 2,
            AnimalKind::Owl => 2,
            AnimalKind::Eagle => 3,
            AnimalKind::Snake => 1,
            AnimalKind::Crocodile => 1,
            AnimalKind::Monkey => 2,
            AnimalKind::Goat => 2,
            AnimalKind::Elephant => 1,
            AnimalKind::Lion => 2,
            AnimalKind::Zebra => 2,
            AnimalKind::PolarBear => 1,
            AnimalKind::Kangaroo => 3,
            AnimalKind::Zombie => 1,
            AnimalKind::Demon => 2,
            AnimalKind::Dragon => 3,
            AnimalKind::Alien => 1,
            AnimalKind::Ufo => 2,
        }
    }
    pub fn aquatic(self) -> bool {
        matches!(self, AnimalKind::Fish | AnimalKind::Whale)
    }
    /// Hunts other animals, and people when hungry.
    pub fn predator(self) -> bool {
        matches!(
            self,
            AnimalKind::Wolf | AnimalKind::Bear | AnimalKind::Crocodile | AnimalKind::Lion
        )
    }
    /// Summoned creatures that hunt people whether or not they are hungry.
    pub fn monster(self) -> bool {
        matches!(
            self,
            AnimalKind::Zombie | AnimalKind::Demon | AnimalKind::Dragon | AnimalKind::Alien | AnimalKind::Ufo
        )
    }
    /// Anything people should fear and flee.
    pub fn hostile(self) -> bool {
        self.predator() || self.monster()
    }
    /// Crosses water and rock.
    pub fn flies(self) -> bool {
        matches!(
            self,
            AnimalKind::Dragon | AnimalKind::Ufo | AnimalKind::Bee | AnimalKind::Owl | AnimalKind::Eagle
        )
    }
    /// Animals predators hunt, and which flee from them.
    pub fn is_prey(self) -> bool {
        matches!(
            self,
            AnimalKind::Rabbit
                | AnimalKind::Deer
                | AnimalKind::Sheep
                | AnimalKind::Cow
                | AnimalKind::Horse
                | AnimalKind::Chicken
                | AnimalKind::Fox
                | AnimalKind::Frog
                | AnimalKind::Duck
                | AnimalKind::Zebra
        )
    }
    /// Grazers stop to eat; herd animals drift toward others.
    pub fn grazes(self) -> bool {
        matches!(
            self,
            AnimalKind::Deer
                | AnimalKind::Sheep
                | AnimalKind::Cow
                | AnimalKind::Horse
                | AnimalKind::Rabbit
                | AnimalKind::Goat
                | AnimalKind::Zebra
                | AnimalKind::Elephant
                | AnimalKind::Kangaroo
        )
    }
    pub fn herds(self) -> bool {
        matches!(
            self,
            AnimalKind::Deer
                | AnimalKind::Sheep
                | AnimalKind::Cow
                | AnimalKind::Horse
                | AnimalKind::Penguin
                | AnimalKind::Duck
        )
    }
    /// Biomes this kind keeps to when it is placed (player releases and
    /// natural spawns alike). Empty means it does not mind where it is.
    pub fn habitat(self) -> &'static [Biome] {
        match self {
            AnimalKind::Rabbit => &[Biome::Grassland, Biome::Savanna, Biome::Forest],
            AnimalKind::Deer => &[Biome::Forest, Biome::Grassland, Biome::Taiga, Biome::Savanna],
            AnimalKind::Boar => &[Biome::Forest, Biome::Jungle, Biome::Wetland],
            AnimalKind::Wolf => &[Biome::Forest, Biome::Taiga, Biome::Tundra, Biome::Grassland],
            AnimalKind::Fox => &[Biome::Forest, Biome::Taiga, Biome::Grassland, Biome::Savanna],
            AnimalKind::Bear => &[Biome::Forest, Biome::Taiga, Biome::Tundra, Biome::Jungle],
            AnimalKind::Sheep | AnimalKind::Cow | AnimalKind::Horse => &[Biome::Grassland, Biome::Savanna],
            AnimalKind::Chicken => &[Biome::Grassland, Biome::Savanna, Biome::Forest],
            AnimalKind::Penguin => &[Biome::Tundra],
            AnimalKind::Camel => &[Biome::Desert, Biome::Badlands],
            AnimalKind::Frog => &[Biome::Wetland, Biome::Jungle],
            AnimalKind::Duck => &[Biome::Wetland, Biome::Grassland],
            AnimalKind::Bee => &[Biome::Grassland, Biome::Forest, Biome::Savanna],
            AnimalKind::Owl => &[Biome::Forest, Biome::Taiga],
            AnimalKind::Eagle => &[Biome::Badlands, Biome::Tundra, Biome::Grassland],
            AnimalKind::Snake => &[Biome::Desert, Biome::Badlands, Biome::Jungle],
            AnimalKind::Crocodile => &[Biome::Wetland, Biome::Jungle],
            AnimalKind::Monkey => &[Biome::Jungle],
            AnimalKind::Goat => &[Biome::Badlands, Biome::Grassland],
            AnimalKind::Elephant => &[Biome::Savanna, Biome::Grassland],
            AnimalKind::Lion => &[Biome::Savanna, Biome::Grassland],
            AnimalKind::Zebra => &[Biome::Savanna, Biome::Grassland],
            AnimalKind::PolarBear => &[Biome::Tundra, Biome::Taiga],
            AnimalKind::Kangaroo => &[Biome::Savanna, Biome::Grassland, Biome::Badlands],
            _ => &[],
        }
    }
    /// How far (Manhattan tiles) this kind strays from the middle of the land it lives on.
    pub fn range_reach(self) -> f32 {
        match self {
            AnimalKind::Rabbit
            | AnimalKind::Chicken
            | AnimalKind::Cat
            | AnimalKind::Frog
            | AnimalKind::Duck
            | AnimalKind::Bee
            | AnimalKind::Snake
            | AnimalKind::Monkey => 12.0,
            AnimalKind::Wolf
            | AnimalKind::Bear
            | AnimalKind::Lion
            | AnimalKind::PolarBear
            | AnimalKind::Bird
            | AnimalKind::Eagle => 28.0,
            _ => 20.0,
        }
    }
    /// Whether this kind can stand (or swim) on a tile.
    pub fn fits_ground(self, tile: Tile) -> bool {
        if self.aquatic() {
            tile == Tile::Water
        } else {
            !matches!(tile, Tile::Void | Tile::Rock | Tile::Water | Tile::Fire)
        }
    }
    /// The name with "a" or "an", for event and thought text.
    pub fn a_name(self) -> String {
        let name = self.name();
        let article = if name.starts_with(['a', 'e', 'i', 'o', 'u']) {
            "an"
        } else {
            "a"
        };
        format!("{article} {name}")
    }
    pub fn name(self) -> &'static str {
        match self {
            AnimalKind::Rabbit => "rabbit",
            AnimalKind::Deer => "deer",
            AnimalKind::Boar => "boar",
            AnimalKind::Bird => "bird",
            AnimalKind::Fish => "fish",
            AnimalKind::Wolf => "wolf",
            AnimalKind::Dog => "dog",
            AnimalKind::Bear => "bear",
            AnimalKind::Sheep => "sheep",
            AnimalKind::Cow => "cow",
            AnimalKind::Horse => "horse",
            AnimalKind::Chicken => "chicken",
            AnimalKind::Fox => "fox",
            AnimalKind::Cat => "cat",
            AnimalKind::Penguin => "penguin",
            AnimalKind::Camel => "camel",
            AnimalKind::Frog => "frog",
            AnimalKind::Whale => "whale",
            AnimalKind::Duck => "duck",
            AnimalKind::Bee => "bee",
            AnimalKind::Owl => "owl",
            AnimalKind::Eagle => "eagle",
            AnimalKind::Snake => "snake",
            AnimalKind::Crocodile => "crocodile",
            AnimalKind::Monkey => "monkey",
            AnimalKind::Goat => "goat",
            AnimalKind::Elephant => "elephant",
            AnimalKind::Lion => "lion",
            AnimalKind::Zebra => "zebra",
            AnimalKind::PolarBear => "polar_bear",
            AnimalKind::Kangaroo => "kangaroo",
            AnimalKind::Zombie => "zombie",
            AnimalKind::Demon => "demon",
            AnimalKind::Dragon => "dragon",
            AnimalKind::Alien => "alien",
            AnimalKind::Ufo => "ufo",
        }
    }
}

pub struct Animal {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub alive: bool,
    pub energy: f32,
    pub kind: AnimalKind,
    pub last_reproduced: u64,
    pub bonded_org: Option<String>,
    pub name: Option<String>,
    /// Direction kept between ticks so calm animals walk somewhere instead
    /// of picking a new random direction every tick. Not persisted.
    pub heading: u8,
    /// Asleep for the winter (wild bears). Recomputed every tick, not saved.
    pub sleeping: bool,
    /// Flown south for the winter (wild birds). Recomputed every tick.
    pub away: bool,
    /// How wary of people hunting has made the game where it stands, 0 to 1:
    /// a wary animal bolts from further off. Recomputed every tick.
    pub wary: f32,
    /// Tick the animal was born, when it came from a parent (0 for animals
    /// placed by the world or by a god power, which count as grown).
    pub born_tick: u64,
    pub fleece_ready_tick: u64,
    /// One portion of the next village collection has already been taken.
    pub milk_collected: bool,
    /// The tribe (lineage) that keeps this animal as livestock. A kept animal
    /// grazes on the pasture round its pen and is no longer wild.
    pub keeper: Option<String>,
    /// The pen the kept animal grazes round (its tile).
    pub pen: Option<(i32, i32)>,
    /// A wolf the player summoned (see the spawn animal command). Only these hunt as a pack at night and
    /// drive people to shelter; a wild wolf keeps its old behaviour, and so does a summoned one by day.
    pub summoned: bool,
    /// A summoned wolf is out hunting this tick (it is night). Recomputed every tick, not saved.
    pub hunting: bool,
    pub pack_quarry: Option<(usize, f32, f32)>,
    /// The middle of the land a wild animal lives on (see `wild_herds`). Old saves have none: it settles
    /// where it stands.
    pub range: Option<(i32, i32)>,
    /// Where a herd that walked to milder ground for the winter came from, until it is back.
    pub summer_range: Option<(i32, i32)>,
    /// Walking back to its land or on to new land. Not saved.
    pub homing: bool,
    /// Stopped to graze this tick. Recomputed every tick.
    pub grazing: bool,
}

/// How far a kept animal may wander from its pen, in tiles: right beside it, inside the fence or
/// just outside the rails.
pub const PASTURE_REACH: i32 = 2;
/// Chance each tick that a kept animal takes a step on its pasture.
const GRAZE_STEP_CHANCE: f32 = 0.05;

/// Ticks a newborn animal stays young (drawn smaller, nothing else changes).
pub const YOUNG_ANIMAL_TICKS: u64 = 1000;

impl Animal {
    /// True for an animal born from a parent less than `YOUNG_ANIMAL_TICKS` ago.
    pub fn is_young(&self, tick: u64) -> bool {
        self.born_tick > 0 && tick.saturating_sub(self.born_tick) < YOUNG_ANIMAL_TICKS
    }

    pub fn new(id: usize, x: f32, y: f32, kind: AnimalKind) -> Self {
        Animal {
            id,
            x,
            y,
            alive: true,
            energy: 0.8,
            kind,
            last_reproduced: 0,
            bonded_org: None,
            name: None,
            heading: (id % 8) as u8,
            sleeping: false,
            away: false,
            wary: 0.0,
            born_tick: 0,
            fleece_ready_tick: 0,
            milk_collected: false,
            keeper: None,
            pen: None,
            summoned: false,
            hunting: false,
            pack_quarry: None,
            range: None,
            summer_range: None,
            homing: false,
            grazing: false,
        }
    }

    /// True for livestock kept in a pen.
    pub fn is_kept(&self) -> bool {
        self.keeper.is_some() && self.pen.is_some()
    }

    /// Livestock grazes on the pasture round its pen: it wanders a step now and then,
    /// never further than `PASTURE_REACH` tiles from the pen, and does not flee people.
    /// Its keepers feed it, so its energy holds.
    pub fn graze(&mut self, grid: &WorldGrid, rng: &mut impl Rng) {
        let Some((px, py)) = self.pen else {
            return;
        };
        if !self.alive {
            return;
        }
        self.energy = self.energy.max(0.6);
        if rng.random::<f32>() >= GRAZE_STEP_CHANCE {
            return;
        }
        let (ix, iy) = (self.x as i32, self.y as i32);
        let (dx, dy) = DIRS[rng.random_range(0..DIRS.len())];
        let (nx, ny) = (ix + dx, iy + dy);
        let inside = (nx - px).abs().max((ny - py).abs()) <= PASTURE_REACH;
        let can_stand = WorldGrid::in_bounds(nx, ny) && self.kind.fits_ground(grid.get(nx, ny));
        if inside && can_stand {
            self.x = nx as f32;
            self.y = ny as f32;
        }
    }

    pub fn tick(
        &mut self,
        grid: &WorldGrid,
        org_positions: &[(f32, f32)],
        prey_positions: &[(f32, f32)],
        livestock_positions: &[(f32, f32)],
        wolf_positions: &[(f32, f32)],
        rng: &mut impl Rng,
    ) {
        if !self.alive {
            return;
        }
        let (ix, iy) = (self.x as i32, self.y as i32);

        self.grazing = false;
        // What the other wild animals eat comes off the land (see `pasture`).
        let on_food = grid.get(ix, iy) == Tile::Food;
        if on_food && (self.kind.predator() || self.is_tame()) {
            self.energy = (self.energy + 0.04).min(1.0);
        }
        if self.kind.aquatic() && grid.get(ix, iy) == Tile::Water {
            self.energy = (self.energy + 0.02).min(1.0);
        }

        let drain = self.kind.drain();
        self.energy = (self.energy - drain).max(0.0);
        if self.energy <= 0.0 {
            self.alive = false;
            return;
        }

        let step = self.kind.step_size();

        // A fed predator rests and roams instead of stalking. Monsters
        // always stalk, and only people. A summoned pack out at night
        // stalks people and the livestock in the pens too.
        let monster = self.kind.monster();
        // A wild predator keeps clear of people, and of game and food beside them, until it is starving.
        let shy = self.kind.predator()
            && !self.is_tame()
            && !self.hunting
            && self.energy >= PREDATOR_STARVING_ENERGY;
        let by_people = |x: f32, y: f32| {
            shy && org_positions
                .iter()
                .any(|&(ox, oy)| (ox - x).abs() + (oy - y).abs() < GIVES_WAY)
        };
        let hunts = self.kind.predator() && (self.energy <= PREDATOR_HUNGRY_ENERGY || self.hunting);
        if monster || (hunts && !by_people(self.x, self.y)) {
            let prey: &[(f32, f32)] = if monster { &[] } else { prey_positions };
            let raid: &[(f32, f32)] = if self.hunting && !monster {
                livestock_positions
            } else {
                &[]
            };
            let quarry: [(f32, f32); 1];
            let (prey, raid) = match self.pack_quarry.filter(|_| !monster) {
                Some((_, qx, qy)) => {
                    quarry = [(qx, qy)];
                    (&quarry[..], &[][..])
                }
                None => (prey, raid),
            };
            let people: &[(f32, f32)] = if shy { &[] } else { org_positions };
            let target = prey
                .iter()
                .chain(raid.iter())
                .filter(|&&(x, y)| !by_people(x, y))
                .chain(people.iter())
                .map(|&(ox, oy)| ((ox - self.x).abs() + (oy - self.y).abs(), ox, oy))
                .filter(|&(d, _, _)| d < 20.0)
                .min_by(|(a, _, _), (b, _, _)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            if let Some((_, px, py)) = target {
                let tx = ix + ((px - self.x).signum() * step as f32) as i32;
                let ty = iy + ((py - self.y).signum() * step as f32) as i32;
                self.move_toward(grid, ix, iy, tx, ty);
                return;
            }
        }

        if self.kind.aquatic() {
            if grid.get(ix, iy) != Tile::Water {
                let mut best = (ix, iy);
                let mut bd = i32::MAX;
                for ddx in -8i32..=8 {
                    for ddy in -8i32..=8 {
                        if grid.get(ix + ddx, iy + ddy) == Tile::Water {
                            let d = ddx.abs() + ddy.abs();
                            if d < bd {
                                bd = d;
                                best = (ix + ddx, iy + ddy);
                            }
                        }
                    }
                }
                if bd < i32::MAX {
                    self.move_toward(grid, ix, iy, best.0, best.1);
                    return;
                }
            }
            let di = rng.random_range(0..8usize);
            self.move_toward(grid, ix, iy, ix + DIRS[di].0 * step, iy + DIRS[di].1 * step);
            return;
        }

        let flee_r = if shy {
            GIVES_WAY
        } else {
            self.kind.flee_radius() * (1.0 + self.wary)
        };
        let nearest_org = if flee_r > 0.0 {
            org_positions
                .iter()
                .map(|&(ox, oy)| ((ox - self.x).abs() + (oy - self.y).abs(), ox, oy))
                .filter(|&(d, _, _)| d < flee_r)
                .min_by(|(a, _, _), (b, _, _)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        } else {
            None
        };
        // Prey should react to the wolves that actually hunt them. Keep the
        // predator list separate from people so only rabbits and deer flee;
        // boars, birds and tamed dogs retain their existing behavior.
        let nearest_wolf = if self.kind.is_prey() {
            wolf_positions
                .iter()
                .map(|&(wx, wy)| ((wx - self.x).abs() + (wy - self.y).abs(), wx, wy))
                .filter(|&(distance, _, _)| distance < 9.0)
                .min_by(|(a, _, _), (b, _, _)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        } else {
            None
        };
        let nearest_threat = match (nearest_org, nearest_wolf) {
            (Some(person), Some(wolf)) => Some(if wolf.0 < person.0 { wolf } else { person }),
            (Some(person), None) => Some(person),
            (None, Some(wolf)) => Some(wolf),
            (None, None) => None,
        };

        let (tx, ty): (i32, i32) = if let Some((_, ox, oy)) = nearest_threat {
            let fdx = self.x - ox;
            let fdy = self.y - oy;
            let len = (fdx * fdx + fdy * fdy).sqrt().max(0.001);
            (
                ix + (fdx / len * 4.0).round() as i32,
                iy + (fdy / len * 4.0).round() as i32,
            )
        } else if self.is_hungry() && rng.random::<f32>() < 0.35 {
            let mut best_d = 999i32;
            let mut best_t = (ix, iy);
            for ddx in -10i32..=10 {
                for ddy in -10i32..=10 {
                    if grid.get(ix + ddx, iy + ddy) == Tile::Food
                        && !by_people((ix + ddx) as f32, (iy + ddy) as f32)
                    {
                        let d = ddx.abs() + ddy.abs();
                        if d < best_d {
                            best_d = d;
                            best_t = (ix + ddx, iy + ddy);
                        }
                    }
                }
            }
            best_t
        } else if let Some(home) = self.way_home() {
            home
        } else {
            let tile = grid.get(ix, iy);
            // Grazers often stop to eat on grass.
            if self.kind.grazes() && matches!(tile, Tile::Grass | Tile::Food) && rng.random::<f32>() < 0.55 {
                self.grazing = true;
                return;
            }
            // Herd animals drift toward the nearest other grazer they can see.
            if self.kind.herds() && rng.random::<f32>() < 0.3 {
                let herd = prey_positions
                    .iter()
                    .map(|&(px, py)| ((px - self.x).abs() + (py - self.y).abs(), px, py))
                    .filter(|&(d, _, _)| d > 3.0 && d < 14.0)
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, px, py)) = herd {
                    self.move_toward(grid, ix, iy, px as i32, py as i32);
                    return;
                }
            }
            // Otherwise keep walking the same way for a while.
            if rng.random::<f32>() < 0.12 {
                self.heading = rng.random_range(0..8u8);
            }
            let (hx, hy) = DIRS[usize::from(self.heading % 8)];
            (ix + hx * step, iy + hy * step)
        };

        let (bx, by) = (self.x, self.y);
        self.move_toward(grid, ix, iy, tx, ty);
        if self.x == bx && self.y == by {
            // Blocked: turn so the next tick tries a new direction.
            self.heading = rng.random_range(0..8u8);
        }
    }

    /// The middle of its land, once it has strayed off it and until it is well back.
    fn way_home(&mut self) -> Option<(i32, i32)> {
        let (hx, hy) = self.range?;
        let away = (hx as f32 - self.x).abs() + (hy as f32 - self.y).abs();
        let reach = self.kind.range_reach();
        if away > reach {
            self.homing = true;
        } else if away <= reach / 4.0 {
            self.homing = false;
        }
        self.homing.then_some((hx, hy))
    }

    /// As much of the walk home as `steps` allow, for a turn of many ticks.
    pub fn walk_home(&mut self, grid: &WorldGrid, steps: u64) {
        for _ in 0..steps {
            let Some((hx, hy)) = self.way_home() else {
                return;
            };
            self.move_toward(grid, self.x as i32, self.y as i32, hx, hy);
        }
    }

    fn move_toward(&mut self, grid: &WorldGrid, ix: i32, iy: i32, tx: i32, ty: i32) {
        let flies = self.kind.flies();
        // Demons walk through fire; dragons and UFOs fly over everything.
        let fireproof = flies || self.kind == AnimalKind::Demon;
        let blocks_water = !self.kind.aquatic();
        let mut best_score = i32::MAX;
        let mut best_step = (0i32, 0i32);
        let mut moved = false;
        for &(ddx, ddy) in &DIRS {
            let nx = ix + ddx;
            let ny = iy + ddy;
            if nx < 1 || ny < 1 || nx >= WIDTH as i32 - 1 || ny >= HEIGHT as i32 - 1 {
                continue;
            }
            let t = grid.get(nx, ny);
            if t == Tile::Void {
                continue;
            }
            if !flies {
                if t == Tile::Rock || (t == Tile::Fire && !fireproof) {
                    continue;
                }
                if blocks_water && t == Tile::Water {
                    continue;
                }
                if !blocks_water && t != Tile::Water {
                    continue;
                }
            }
            let score = (tx - nx).abs() + (ty - ny).abs();
            if score < best_score {
                best_score = score;
                best_step = (ddx, ddy);
                moved = true;
            }
        }
        if moved {
            self.x = (ix + best_step.0) as f32;
            self.y = (iy + best_step.1) as f32;
        }
    }
}

#[derive(Serialize)]
pub struct AnimalJson {
    pub id: usize,
    pub x: f32,
    pub y: f32,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub sleeping: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub away: bool,
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub young: bool,
    /// Kept by a tribe or bonded to a person: no longer wild.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tame: bool,
    /// Low on energy: it is looking for food.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hungry: bool,
    /// A predator out after prey or people, the way the attack rule sees it.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub hunting: bool,
}

/// Energy below which a grown animal (not a monster) is hungry and goes looking for food.
pub const HUNGRY_ENERGY: f32 = 0.55;
/// Energy below which a wild predator loses its fear of people and hunts them too.
const PREDATOR_STARVING_ENERGY: f32 = 0.25;
/// How far (Manhattan tiles) a wild predator that is not starving keeps from people.
const GIVES_WAY: f32 = 7.0;
/// Energy at or below which a predator hunts (the same bar the attack rule uses).
pub const PREDATOR_HUNGRY_ENERGY: f32 = 0.85;

impl Animal {
    pub fn to_json(&self, tick: u64) -> AnimalJson {
        AnimalJson {
            id: self.id,
            x: (self.x * 10.0).round() / 10.0,
            y: (self.y * 10.0).round() / 10.0,
            kind: self.kind.name(),
            name: self.name.clone(),
            sleeping: self.sleeping,
            away: self.away,
            young: self.is_young(tick),
            tame: self.is_tame(),
            hungry: self.is_hungry(),
            hunting: self.is_hunting(),
        }
    }

    /// Kept as livestock or bonded to a person: an animal the tribes have taken in hand.
    pub fn is_tame(&self) -> bool {
        self.is_kept() || self.bonded_org.is_some()
    }

    /// Looking for food: a grown animal whose energy is below `HUNGRY_ENERGY`.
    pub fn is_hungry(&self) -> bool {
        !self.kind.monster() && self.energy < HUNGRY_ENERGY
    }

    /// Going after prey or people: a monster always, a predator once its energy is at the attack bar.
    pub fn is_hunting(&self) -> bool {
        self.alive
            && !self.sleeping
            && (self.kind.monster() || (self.kind.predator() && self.energy <= PREDATOR_HUNGRY_ENERGY))
    }
}

const DOG_NAMES: &[&str] = &[
    "Argo", "Bo", "Cira", "Doro", "Elka", "Fenn", "Gola", "Huri", "Iva", "Juno", "Kato", "Lupa", "Maro",
    "Nuli", "Oro", "Pira", "Quo", "Ren", "Sila", "Tova", "Uma", "Vela", "Wira", "Xan", "Yara", "Zola", "Aki",
    "Bran", "Coro", "Dali", "Erin", "Faro", "Gala", "Hima",
];

pub fn pick_dog_name<R: rand::Rng>(rng: &mut R) -> String {
    DOG_NAMES[rng.random_range(0..DOG_NAMES.len())].to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::SeedableRng;

    #[test]
    fn a_newborn_is_young_until_it_has_grown_and_placed_animals_never_are() {
        let mut child = Animal::new(9, 10.0, 10.0, AnimalKind::Deer);
        assert!(!child.is_young(5_000), "an animal placed by the world is grown");
        child.born_tick = 4_000;
        assert!(child.is_young(4_000));
        assert!(child.is_young(4_000 + YOUNG_ANIMAL_TICKS - 1));
        assert!(!child.is_young(4_000 + YOUNG_ANIMAL_TICKS));
        assert!(child.to_json(4_500).young);
        assert!(!child.to_json(20_000).young);
        let json = serde_json::to_value(child.to_json(4_500)).unwrap();
        assert_eq!(json["young"], serde_json::json!(true));
        let grown = serde_json::to_value(child.to_json(20_000)).unwrap();
        assert!(
            grown.get("young").is_none(),
            "grown animals leave the flag out of the frame"
        );
    }

    #[test]
    fn the_frame_says_whether_an_animal_is_tame_hungry_or_hunting() {
        let frame = |a: &Animal| serde_json::to_value(a.to_json(5_000)).unwrap();

        let mut wolf = Animal::new(2, 10.0, 10.0, AnimalKind::Wolf);
        wolf.energy = 0.95;
        let rested = frame(&wolf);
        assert!(rested.get("tame").is_none() && rested.get("hungry").is_none());
        assert!(
            rested.get("hunting").is_none(),
            "a rested wolf is not out hunting"
        );

        wolf.energy = 0.5;
        let hungry = frame(&wolf);
        assert_eq!(hungry["hungry"], serde_json::json!(true));
        assert_eq!(hungry["hunting"], serde_json::json!(true));

        wolf.sleeping = true;
        assert!(
            frame(&wolf).get("hunting").is_none(),
            "a sleeping wolf does not hunt"
        );
        wolf.sleeping = false;

        let mut deer = Animal::new(3, 10.0, 10.0, AnimalKind::Deer);
        deer.energy = 0.5;
        let grazing = frame(&deer);
        assert_eq!(grazing["hungry"], serde_json::json!(true));
        assert!(
            grazing.get("hunting").is_none(),
            "prey looks for food, it does not hunt"
        );

        let mut zombie = Animal::new(4, 10.0, 10.0, AnimalKind::Zombie);
        zombie.energy = 0.95;
        assert_eq!(
            frame(&zombie)["hunting"],
            serde_json::json!(true),
            "a monster always hunts"
        );
        assert!(
            frame(&zombie).get("hungry").is_none(),
            "a monster is never hungry"
        );

        let mut dog = Animal::new(5, 10.0, 10.0, AnimalKind::Dog);
        dog.bonded_org = Some("someone".into());
        assert_eq!(frame(&dog)["tame"], serde_json::json!(true));
        let mut cow = Animal::new(6, 10.0, 10.0, AnimalKind::Cow);
        cow.keeper = Some("red".into());
        cow.pen = Some((10, 10));
        assert_eq!(frame(&cow)["tame"], serde_json::json!(true));
        assert!(frame(&Animal::new(7, 10.0, 10.0, AnimalKind::Deer))
            .get("tame")
            .is_none());
    }

    #[test]
    fn a_wolf_leaves_game_beside_people_alone_until_it_starves() {
        let mut grid = WorldGrid::new(7);
        for x in 30..=70 {
            for y in 30..=70 {
                grid.set(x, y, Tile::Grass);
            }
        }
        let hunt = |energy: f32, people: &[(f32, f32)]| {
            let mut wolf = Animal::new(1, 40.0, 50.0, AnimalKind::Wolf);
            wolf.energy = energy;
            let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);
            for _ in 0..12 {
                wolf.tick(&grid, people, &[(52.0, 50.0)], &[], &[], &mut rng);
            }
            wolf.x
        };
        let person = [(54.0, 50.0)];
        assert!(hunt(0.5, &[]) > 49.0, "a hungry wolf runs down game");
        assert!(hunt(0.5, &person) < 49.0, "it came for game beside a person");
        assert!(hunt(0.2, &person) > 49.0, "a starving wolf has no fear");
    }

    #[test]
    fn rabbits_and_deer_flee_the_nearest_wolf_instead_of_wandering_toward_it() {
        let mut grid = WorldGrid::new(7);
        for x in 45..=55 {
            for y in 45..=55 {
                grid.set(x, y, Tile::Grass);
            }
        }

        for kind in [AnimalKind::Rabbit, AnimalKind::Deer] {
            let mut without_wolf = Animal::new(1, 50.0, 50.0, kind);
            let mut with_wolf = Animal::new(2, 50.0, 50.0, kind);
            let mut calm_rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);
            let mut wary_rng = rand_chacha::ChaCha8Rng::seed_from_u64(3);

            without_wolf.tick(&grid, &[(46.0, 50.0)], &[], &[], &[], &mut calm_rng);
            with_wolf.tick(&grid, &[(46.0, 50.0)], &[], &[], &[(53.0, 50.0)], &mut wary_rng);

            assert!(
                without_wolf.x > 50.0,
                "{} should flee the nearby person",
                kind.name()
            );
            assert!(with_wolf.x < 50.0, "{} should flee the closer wolf", kind.name());
        }
    }
}
