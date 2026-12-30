use crate::organism::organism::{Carried, Organism};
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::world::grid::WorldGrid;
use crate::world::tiles::Tile;

pub struct ActionCtx<'a> {
    pub sim: &'a mut Simulation,
    pub idx: usize,
    pub ix: i32,
    pub iy: i32,
    pub tile: Tile,
    pub fidx: usize,
    pub rock_near: bool,
    pub water_near: bool,
    pub fire_near: bool,
    pub kin: Vec<usize>,
    pub near: Vec<usize>,
    pub lid: String,
    pub tick: u64,
    pub sx: f32,
    pub sy: f32,
}

pub fn near_and_kin(organisms: &[Organism], idx: usize, spatial: &SpatialIndex) -> (Vec<usize>, Vec<usize>) {
    let me = &organisms[idx];
    let (sx, sy) = (me.x, me.y);
    let mut cand: Vec<usize> = Vec::with_capacity(16);
    spatial.query_into(sx as i32, sy as i32, 6, &mut cand);
    let mut near: Vec<usize> = Vec::with_capacity(cand.len());
    let mut kin: Vec<usize> = Vec::with_capacity(cand.len() / 2);
    for &i in &cand {
        if i == idx {
            continue;
        }
        let o = &organisms[i];
        if !o.alive {
            continue;
        }
        if (o.x - sx).abs() + (o.y - sy).abs() > 6.0 {
            continue;
        }
        near.push(i);
        if o.lineage_id == me.lineage_id {
            kin.push(i);
        }
    }
    (near, kin)
}

impl<'a> ActionCtx<'a> {
    #[cfg(test)]
    pub(crate) fn new(sim: &'a mut Simulation, idx: usize, ix: i32, iy: i32, spatial: &SpatialIndex) -> Self {
        Self::with_neighbours(sim, idx, ix, iy, spatial, None)
    }

    pub fn with_neighbours(
        sim: &'a mut Simulation,
        idx: usize,
        ix: i32,
        iy: i32,
        spatial: &SpatialIndex,
        neighbours: Option<(Vec<usize>, Vec<usize>)>,
    ) -> Self {
        let tick = sim.tick_count;
        let (sx, sy) = (sim.organisms[idx].x, sim.organisms[idx].y);
        let lid = sim.organisms[idx].lineage_id;
        let tile = sim.grid.get(ix, iy);
        let (near, kin) = neighbours.unwrap_or_else(|| near_and_kin(&sim.organisms, idx, spatial));
        let rock_near = [
            (-1, 0),
            (1, 0),
            (0, -1),
            (0, 1),
            (-1, -1),
            (1, -1),
            (-1, 1),
            (1, 1),
        ]
        .iter()
        .any(|&(dx, dy)| matches!(sim.grid.get(ix + dx, iy + dy), Tile::Rock | Tile::Mineral));
        let water_near =
            (-2i32..=2).any(|dx| (-2i32..=2).any(|dy| matches!(sim.grid.get(ix + dx, iy + dy), Tile::Water)));
        let fire_near = [(-1, 0), (1, 0), (0, -1), (0, 1)]
            .iter()
            .any(|&(dx, dy)| matches!(sim.grid.get(ix + dx, iy + dy), Tile::Campfire | Tile::Fire));
        let fidx = WorldGrid::idx(ix, iy);

        Self {
            sim,
            idx,
            ix,
            iy,
            tile,
            fidx,
            rock_near,
            water_near,
            fire_near,
            kin,
            near,
            lid: lid.to_string(),
            tick,
            sx,
            sy,
        }
    }

    pub fn org(&self) -> &Organism {
        &self.sim.organisms[self.idx]
    }
    pub fn org_mut(&mut self) -> &mut Organism {
        &mut self.sim.organisms[self.idx]
    }

    pub fn think(&mut self, t: &str) {
        let tick = self.tick;
        self.sim.organisms[self.idx].think(t, tick);
    }

    pub fn discover(&mut self, what: &str, msg: &str) {
        let tick = self.tick;
        let nm = self.sim.organisms[self.idx].name.clone();
        if self.sim.organisms[self.idx].discover(what) {
            push_event(&mut self.sim.events, tick, "build", &nm, msg);
        }
    }

    pub fn event(&mut self, kind: &str, msg: &str) {
        let tick = self.tick;
        let nm = self.sim.organisms[self.idx].name.clone();
        push_event(&mut self.sim.events, tick, kind, &nm, msg);
        if kind == "life" || kind == "build" {
            self.sim.organisms[self.idx].log_life(tick, kind, msg.to_string());
        }
    }

    /// Gather one wild food tile within `radius`, nearest first; the tile
    /// goes back to grass. Food has to come from somewhere: before this,
    /// foraging, herb-gathering and stockpile raids made it from nothing.
    pub fn take_wild_food(&mut self, radius: i32) -> bool {
        if self.org().room_for(Carried::Food) == 0 {
            return false;
        }
        let (ix, iy) = (self.ix, self.iy);
        let mut best: Option<(i32, i32, i32)> = None;
        for dy in -radius..=radius {
            for dx in -radius..=radius {
                let d = dx.abs() + dy.abs();
                if d > radius || self.sim.grid.get(ix + dx, iy + dy) != Tile::Food {
                    continue;
                }
                if best.is_none_or(|(_, _, bd)| d < bd) {
                    best = Some((ix + dx, iy + dy, d));
                }
            }
        }
        let Some((x, y, _)) = best else {
            return false;
        };
        self.sim.grid.set(x, y, Tile::Grass);
        self.sim.grid.reduce_fertility(x, y, 0.02);
        let o = &mut self.sim.organisms[self.idx];
        o.belongings.add_food(1);
        true
    }

    /// Catch a small wild animal within `radius`: it dies and feeds the
    /// hunter. Returns the food gained, 0 when nothing was in reach.
    pub fn catch_small_prey(&mut self, radius: f32) -> u8 {
        self.catch_game((self.sx, self.sy), radius, false)
    }

    pub(super) fn check_snare(&mut self, site: (i32, i32)) -> u8 {
        self.catch_game((site.0 as f32, site.1 as f32), 1.5, true)
    }

    fn catch_game(&mut self, (x, y): (f32, f32), radius: f32, snare: bool) -> u8 {
        use crate::organism::animal::AnimalKind;
        let room = self.org().room_for(Carried::Food);
        if room == 0 {
            return 0;
        }
        let prey = self
            .sim
            .wildlife
            .animals()
            .iter()
            .enumerate()
            .filter(|(_, a)| a.alive && !a.is_tame() && !a.sleeping && !a.away && !a.is_young(self.tick))
            .filter_map(|(i, a)| {
                // Choose a catch that can be brought home. A deer too big
                // to carry must not hide a rabbit a little further away.
                let food: u8 = match a.kind {
                    AnimalKind::Rabbit | AnimalKind::Chicken | AnimalKind::Bird => 1,
                    AnimalKind::Deer | AnimalKind::Boar if !snare => 3,
                    _ => return None,
                };
                let distance = (a.x - x).abs() + (a.y - y).abs();
                (u32::from(food) <= room && distance <= radius).then_some((i, distance, food))
            })
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let Some((i, _, food)) = prey else {
            return 0;
        };
        // Game hunted here before is quicker to bolt.
        let (ax, ay) = (self.sim.wildlife.animals()[i].x, self.sim.wildlife.animals()[i].y);
        let wary = self.sim.game_wariness(ax, ay);
        if wary > 0.0 && self.chance(crate::sim::wildlife::wary_game::ESCAPE_AT_FULL * wary) {
            return 0;
        }
        self.sim.spook_game(ax, ay, self.idx);
        self.sim.wildlife.animals_mut()[i].alive = false;
        let cold = matches!(
            self.sim.grid.biome_at(self.ix, self.iy),
            crate::world::tiles::Biome::Tundra | crate::world::tiles::Biome::Taiga
        );
        let o = &mut self.sim.organisms[self.idx];
        o.belongings.add_food(food);
        if cold {
            // The hide of a kill in the cold is a good: furs are traded south.
            o.add_land_good("fur", 1);
        }
        food
    }

    pub fn consume_material(&mut self) {
        let o = &mut self.sim.organisms[self.idx];
        if o.belongings.stone() > 0 {
            o.belongings.take_stone(1);
        } else if o.belongings.wood() > 0 {
            o.belongings.take_wood(1);
        }
    }

    pub fn craft(&mut self, what: &str, base: f32) -> f32 {
        self.practised(crate::organism::skills::Skill::Crafting, true);
        let tick = self.tick;
        let nm = self.sim.organisms[self.idx].name.clone();
        if self.sim.organisms[self.idx].discover(what) {
            push_event(
                &mut self.sim.events,
                tick,
                "build",
                &nm,
                &format!("crafted {} for the first time", what),
            );
            base
        } else {
            base * 0.3
        }
    }

    /// Whether the person's tribe has reached `era` (Stone when unknown).
    pub fn lineage_era_at_least(&self, era: crate::sim::tribes::eras::Era) -> bool {
        self.sim
            .tribes
            .eras()
            .get(self.lid.as_str())
            .is_some_and(|&lineage_era| lineage_era >= era)
    }

    /// The biome under the person.
    pub fn biome(&self) -> crate::world::tiles::Biome {
        self.sim.grid.biome_at(self.ix, self.iy)
    }

    /// Lets the land give one unit of a land good to the person, with chance `p`.
    pub fn yield_land_good(&mut self, good: &str, p: f32) -> bool {
        // A tribe known for this good (see trade_routes::specialty) finds more of it.
        let known_for = self.sim.economy.specialty_of(&self.lid) == Some(good);
        let p = if known_for {
            (p * crate::sim::economy::trade_routes::SPECIALTY_BONUS).min(1.0)
        } else {
            p
        } * self.org().boons.wares();
        if !self.chance(p) {
            return false;
        }
        self.org_mut().add_land_good(good, 1) > 0
    }

    /// A skilled attempt at base odds `base_p`: practice raises the odds, and
    /// the attempt teaches the worker and any kin or friends watching. Returns
    /// whether it worked and the extra units a practised hand gets out of it.
    pub fn attempt(&mut self, skill: crate::organism::skills::Skill, base_p: f32) -> (bool, u8) {
        let ok = self.try_work(skill, base_p);
        (ok, self.practised(skill, ok))
    }

    /// One throw at `skill` at base odds `base_p`, better with practice and by the ways of this world
    /// (`world_ways`). How it went teaches them about the hour, the weather and the season.
    pub fn try_work(&mut self, skill: crate::organism::skills::Skill, base_p: f32) -> bool {
        let expected = (self.org().chance_at(skill, base_p) * self.org().boons.work(skill.name())).min(1.0);
        let now = self.sim.work_circumstances();
        let odds = crate::sim::world_ways::odds(self.sim.world_seed, skill, &now, expected);
        let ok = self.chance(odds);
        let near = std::mem::take(&mut self.near);
        self.sim
            .learn_when_it_pays(self.idx, skill, &now, f32::from(u8::from(ok)) - expected, &near);
        self.near = near;
        ok
    }

    /// Record an attempt at `skill` whose outcome the action decided itself.
    /// Returns the extra units a practised hand gets from a success.
    pub fn practised(&mut self, skill: crate::organism::skills::Skill, succeeded: bool) -> u8 {
        let near = std::mem::take(&mut self.near);
        let extra = self.sim.practise_skill(self.idx, skill, succeeded, &near);
        self.near = near;
        extra
    }

    pub fn chance(&mut self, p: f32) -> bool {
        use rand::RngExt;
        self.sim.rng.random::<f32>() < p
    }

    pub fn is_night(&self) -> bool {
        self.sim.is_night()
    }

    pub fn good(&self, key: &str) -> u8 {
        self.org().belongings.tools().get(key).copied().unwrap_or(0)
    }

    pub fn add_good(&mut self, key: &str, n: u8) {
        let cur = self.good(key);
        let next = (cur as u32 + n as u32).min(8) as u8;
        self.org_mut().belongings.tools_mut().insert(key.into(), next);
    }

    pub fn take_good(&mut self, key: &str, n: u8) -> bool {
        let cur = self.good(key);
        if cur < n {
            return false;
        }
        let next = cur - n;
        if next == 0 {
            self.org_mut().belongings.tools_mut().remove(key);
        } else {
            self.org_mut().belongings.tools_mut().insert(key.into(), next);
        }
        true
    }

    pub fn comfort_kin(&mut self, amount: f32) -> usize {
        let kin = self.kin.clone();
        let mut n = 0;
        for &i in &kin {
            let o = &mut self.sim.organisms[i];
            if !o.alive {
                continue;
            }
            o.comfort = (o.comfort + amount).min(1.0);
            n += 1;
        }
        n
    }

    pub fn literacy_kin(&mut self, amount: f32) -> usize {
        let kin = self.kin.clone();
        let mut n = 0;
        for &i in &kin {
            let o = &mut self.sim.organisms[i];
            if !o.alive {
                continue;
            }
            o.knowledge.practise_reading(amount, 1.0);
            n += 1;
        }
        n
    }

    pub fn add_literacy(&mut self, amount: f32) {
        let o = self.org_mut();
        o.knowledge.practise_reading(amount, 1.0);
    }

    pub fn add_comfort(&mut self, amount: f32) {
        let o = self.org_mut();
        o.comfort = (o.comfort + amount).min(1.0);
    }

    pub fn add_piety(&mut self, amount: f32) {
        let o = self.org_mut();
        o.heritage.devotion((o.heritage.piety() + amount).min(1.0));
    }

    pub fn add_energy(&mut self, amount: f32) {
        let o = self.org_mut();
        o.energy = (o.energy + amount).min(1.0);
    }

    pub fn add_wealth(&mut self, n: u32) {
        let o = self.org_mut();
        o.belongings.earn(n);
    }
}

/// Declarative spec for the canonical "build a thing on the current
/// tile" action shape. Most of the construction/ folder followed this
/// shape with cut-and-paste boilerplate; the helper below turns each
/// action into a single declarative call.
///
/// All fields default to "off" / zero so callers only fill what they
/// need. The result of `ActionCtx::build_one` is the reward to return
/// from the action `apply` function.
#[derive(Default)]
pub struct BuildSpec<'a> {
    /// Skip unless `ctx.water_near` is true.
    pub need_water_near: bool,
    /// Skip unless the organism has ≥1 stone. Consumed on success.
    pub need_stone: bool,
    /// Skip unless the organism has ≥1 wood. Consumed on success.
    pub need_wood: bool,
    /// Skip unless the organism has ≥1 stone OR ≥1 wood. The cheaper
    /// "consume_material" rule applies (stone first, then wood).
    pub need_either_material: bool,
    /// How much structural integrity to add at (ix, iy).
    pub structure_add: f32,
    /// If true, registers (ix, iy) as an active structure tile.
    pub mark_active: bool,
    /// Optional trail to leave at (ix, iy).
    pub trail: Option<(crate::world::grid::TrailKind, f32)>,
    /// Thought to record on success.
    pub thought: &'a str,
    /// Discovery key + event message; passed to `ctx.discover`.
    pub discovery: &'a str,
    pub event_msg: &'a str,
    /// Reward returned from the action on success.
    pub reward: f32,
}

impl<'a> ActionCtx<'a> {
    /// Apply a canonical build action. Returns `spec.reward` on
    /// success, `0.0` if any guard fails. The caller's `apply` fn
    /// just needs `ctx.build_one(BuildSpec { … })`.
    pub fn build_one(&mut self, spec: BuildSpec) -> f32 {
        if matches!(self.tile, Tile::Water | Tile::Flooded | Tile::Void) {
            return 0.0;
        }
        if spec.need_water_near && !self.water_near {
            return 0.0;
        }
        if spec.need_stone && self.sim.organisms[self.idx].belongings.stone() == 0 {
            return 0.0;
        }
        if spec.need_wood && self.sim.organisms[self.idx].belongings.wood() == 0 {
            return 0.0;
        }
        if spec.need_either_material
            && self.sim.organisms[self.idx].belongings.stone() == 0
            && self.sim.organisms[self.idx].belongings.wood() == 0
        {
            return 0.0;
        }
        // Consume resources up-front so a guard failure later doesn't
        // half-pay.
        if spec.need_stone {
            self.sim.organisms[self.idx].belongings.take_stone(1);
        }
        if spec.need_wood {
            self.sim.organisms[self.idx].belongings.take_wood(1);
        }
        if spec.need_either_material {
            self.consume_material();
        }
        let (ix, iy) = (self.ix, self.iy);
        if spec.structure_add > 0.0 {
            self.sim.grid.add_structure(ix, iy, spec.structure_add);
        }
        if spec.mark_active {
            self.sim.settlements.active_structure_tiles_mut().insert((ix, iy));
        }
        if let Some((kind, strength)) = spec.trail {
            self.sim.grid.leave_trail(ix, iy, kind, strength);
        }
        if !spec.thought.is_empty() {
            self.think(spec.thought);
        }
        if !spec.discovery.is_empty() {
            self.discover(spec.discovery, spec.event_msg);
        }
        self.practised(crate::organism::skills::Skill::Building, true);
        spec.reward
    }
}

#[cfg(test)]
mod food_tests {
    use super::*;
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::sim::spatial::SpatialIndex;

    fn world() -> Simulation {
        let mut sim = Simulation::new(81);
        sim.wildlife.clear_animals();
        for y in 90..110 {
            for x in 90..110 {
                sim.grid.set(x, y, Tile::Grass);
            }
        }
        let o = &mut sim.organisms[0];
        o.alive = true;
        o.x = 100.0;
        o.y = 100.0;
        o.belongings.set_food(0);
        sim
    }

    fn ctx(sim: &mut Simulation) -> ActionCtx<'_> {
        let spatial = SpatialIndex::build(&sim.organisms, 10);
        ActionCtx::new(sim, 0, 100, 100, &spatial)
    }

    #[test]
    fn foraging_takes_a_real_food_tile_and_finds_nothing_on_bare_grass() {
        let mut sim = world();
        assert!(!ctx(&mut sim).take_wild_food(2), "food from bare grass");
        sim.grid.set(101, 100, Tile::Food);
        assert!(ctx(&mut sim).take_wild_food(2));
        assert_eq!(sim.organisms[0].belongings.food(), 1);
        assert_eq!(sim.grid.get(101, 100), Tile::Grass, "the patch was not used up");
    }

    #[test]
    fn a_full_pack_leaves_food_and_game_for_others() {
        let mut sim = world();
        let full = sim.organisms[0].carry_max() as u8;
        sim.organisms[0].belongings.set_food(full);
        sim.grid.set(101, 100, Tile::Food);
        sim.wildlife.release(Animal::new(1, 101., 100., AnimalKind::Deer));
        assert!(!ctx(&mut sim).take_wild_food(3));
        assert_eq!(sim.grid.get(101, 100), Tile::Food);
        assert_eq!(ctx(&mut sim).catch_small_prey(4.), 0);
        assert_eq!(sim.game_wariness(101., 100.), 0.);
        sim.organisms[0].belongings.take_food(1);
        sim.wildlife
            .release(Animal::new(2, 103., 100., AnimalKind::Rabbit));
        assert_eq!(ctx(&mut sim).catch_small_prey(4.), 1);
        assert!(sim.wildlife.animals()[0].alive && !sim.wildlife.animals()[1].alive);
        assert_eq!(sim.organisms[0].room_for(Carried::Food), 0);
    }

    #[test]
    fn hunters_spare_the_pen_and_the_young_even_when_food_is_scarce() {
        let mut sim = world();
        sim.tick_count = 200;
        let mut hen = Animal::new(1, 100., 101., AnimalKind::Chicken);
        hen.keeper = Some("farmers".into());
        hen.pen = Some((100, 101));
        let mut fawn = Animal::new(2, 100., 102., AnimalKind::Deer);
        fawn.born_tick = 199;
        sim.wildlife.release(hen);
        sim.wildlife.release(fawn);
        assert_eq!(ctx(&mut sim).catch_small_prey(5.), 0);
        assert!(sim.wildlife.animals().iter().all(|a| a.alive));
        sim.wildlife.animals_mut()[1].born_tick = 0;
        assert_eq!(ctx(&mut sim).catch_small_prey(5.), 3);
        assert_eq!(sim.organisms[0].belongings.food(), 3);
        assert!(sim.wildlife.animals()[0].alive);
    }

    #[test]
    fn hunting_needs_a_real_animal_and_kills_it() {
        let mut sim = world();
        assert_eq!(ctx(&mut sim).catch_small_prey(5.0), 0, "game from nowhere");
        sim.wildlife
            .release(Animal::new(1, 102.0, 100.0, AnimalKind::Rabbit));
        assert_eq!(ctx(&mut sim).catch_small_prey(5.0), 1);
        assert!(!sim.wildlife.animals()[0].alive);
        assert_eq!(sim.organisms[0].belongings.food(), 1);
        // A tame animal is not game.
        let mut pet = Animal::new(2, 101.0, 100.0, AnimalKind::Chicken);
        pet.bonded_org = Some("someone".into());
        sim.wildlife.release(pet);
        assert_eq!(ctx(&mut sim).catch_small_prey(5.0), 0);
    }
}
