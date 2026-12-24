use super::*;

/// How near a living person must stand for a `speak_like` spawn to borrow their words, in tiles.
const SPEAK_LIKE_REACH: f32 = 8.0;

impl Simulation {
    /// A family founds a new tribe: a mother and father who are partners, and
    /// two children of theirs. Children start at about an eighth of a full life.
    pub(super) fn cmd_family(&mut self, x: f32, y: f32) -> bool {
        // Four people need room under the sandbox ceiling, or none are added.
        if crate::sim::people::growth::population_slots_used(&self.organisms) + 4 > SANDBOX_PEOPLE_LIMIT {
            self.report("world_full", 0, None);
            return false;
        }
        let lid = format!("L{}", crate::sim::people::spawn::seeded_id(&mut self.rng, 6));
        let name = crate::organism::organism::generate_tribe_name(&mut self.rng);
        self.tribes.lineage_names.insert(lid.clone(), name);
        let before = self.organisms.len();
        let place = |sim: &mut Self| {
            let jx = (x + sim.rng.random_range(-2.0..2.0)).clamp(2.0, WIDTH as f32 - 2.0);
            let jy = (y + sim.rng.random_range(-2.0..2.0)).clamp(2.0, HEIGHT as f32 - 2.0);
            (jx, jy)
        };
        use crate::organism::organism::Sex;
        for sex in [Sex::Female, Sex::Male] {
            let (jx, jy) = place(self);
            crate::sim::people::growth::spawn_organism_as(
                &self.grid,
                &mut self.organisms,
                jx,
                jy,
                jx,
                jy,
                lid.clone(),
                Some(sex),
                &mut self.rng,
            );
        }
        let mother = self.organisms[before].id;
        let father = self.organisms[before + 1].id;
        self.organisms[before].partner_id = Some(father.to_string());
        self.organisms[before + 1].partner_id = Some(mother.to_string());
        // The parents are welcomed as adults first; the children keep their own ages below.
        self.welcome_newcomers(before, &lid);
        for sex in [Sex::Male, Sex::Female] {
            let (jx, jy) = place(self);
            crate::sim::people::growth::spawn_organism_as(
                &self.grid,
                &mut self.organisms,
                jx,
                jy,
                jx,
                jy,
                lid.clone(),
                Some(sex),
                &mut self.rng,
            );
            let child = self.organisms.last_mut().expect("a child was just spawned");
            child.age = (child.max_age as f32 * 0.12) as u32;
            child.parent_id = mother.to_string();
            child.father_id = Some(father.to_string());
        }
        crate::sim::culture::tongues::speak_as_one(&mut self.organisms[before..]);
        let added = self.organisms.len() > before;
        self.report(if added { "family_arrived" } else { "world_full" }, 0, None);
        added
    }

    /// The words of the living person nearest `(x, y)`, when one is within `reach` tiles.
    fn speaker_vocabulary_near(
        &self,
        x: f32,
        y: f32,
        reach: f32,
    ) -> Option<crate::organism::vocabulary::Vocabulary> {
        self.organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| (o, (o.x - x).powi(2) + (o.y - y).powi(2)))
            .filter(|&(_, d2)| d2 <= reach * reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(o, _)| o.vocabulary.clone())
    }

    pub(super) fn cmd_spawn(
        &mut self,
        x: f32,
        y: f32,
        count: u32,
        lineage: Option<String>,
        speak_like: Option<[f32; 2]>,
    ) -> bool {
        let n = count.clamp(1, 50);
        let lid = lineage
            .filter(|lineage| !lineage.is_empty())
            .map(|l| {
                // A caller-supplied lineage id reaches byte-slicing
                // sites (`&lid[..6]`) in the log/telemetry paths, so
                // clamp the length of anything supplied. Note this
                // bounds *characters*, not bytes, and does not make
                // the id ASCII: `chars().take(64)` happily keeps 64
                // three-byte characters. The slicing sites are
                // therefore still required to be char-boundary safe
                // — see `economy_tick::lid_short`.
                l.chars().take(64).collect()
            })
            .or_else(|| {
                // One new person joins the nearest tribe so they have
                // kin to live with; a group founds its own lineage.
                (n == 1)
                    .then(|| self.nearest_living_lineage(x, y, 30.0))
                    .flatten()
            })
            .unwrap_or_else(|| format!("L{}", crate::sim::people::spawn::seeded_id(&mut self.rng, 6)));
        // A new lineage needs a name, or its people show as
        // "undefined" wherever the tribe name is displayed.
        if !self.tribes.lineage_names.contains_key(&lid) {
            let name = crate::organism::organism::generate_tribe_name(&mut self.rng);
            self.tribes.lineage_names.insert(lid.clone(), name);
        }
        let before = self.organisms.len();
        let sexes = self.newcomer_sexes(&lid, n);
        // Taken before anyone is added, so the newcomers cannot be their own speakers.
        let words = speak_like.and_then(|[sx, sy]| self.speaker_vocabulary_near(sx, sy, SPEAK_LIKE_REACH));
        let tick = self.tick_count;
        // Players can add as many people as they like. Births still
        // respect the natural population limit; this ceiling only
        // keeps a runaway click-fest from freezing the simulation.
        let cap = SANDBOX_PEOPLE_LIMIT;
        for sex in sexes {
            if crate::sim::people::growth::population_slots_used(&self.organisms) >= cap {
                break;
            }
            let jx = (x + self.rng.random_range(-2.0..2.0)).clamp(2.0, WIDTH as f32 - 2.0);
            let jy = (y + self.rng.random_range(-2.0..2.0)).clamp(2.0, HEIGHT as f32 - 2.0);
            crate::sim::people::growth::spawn_organism_as(
                &self.grid,
                &mut self.organisms,
                jx,
                jy,
                jx,
                jy,
                lid.clone(),
                sex,
                &mut self.rng,
            );
            if let (Some(words), Some(newcomer)) = (&words, self.organisms.last_mut()) {
                newcomer.vocabulary = words.clone();
                newcomer.vocabulary.touch_all_known(tick);
            }
        }
        self.welcome_newcomers(before, &lid);
        // Report failure when the world is full so the player sees
        // why nobody appeared instead of a silent "applied".
        let added = self.organisms.len().saturating_sub(before);
        if added == 0 {
            self.report("world_full", 0, None);
        } else {
            let name = (added == 1).then(|| self.organisms[before].name.clone());
            self.report("spawned", added as u32, name.as_deref());
        }
        self.organisms.len() > before
    }

    pub(super) fn cmd_paint(&mut self, x: i32, y: i32, tile: String, radius: i32) -> bool {
        let Some(t) = tile_from_name(&tile) else {
            return false;
        };
        // `x`/`y` arrive straight from JSON, so `x + dx` could
        // overflow `i32` (and panic in debug builds, which run the
        // command handler while holding the sim mutex).
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = radius.clamp(0, MAX_BRUSH_RADIUS);
        // Pouring the sea or raising rock over a building wrecks it.
        let wrecks = match t {
            Tile::Water => Some(crate::sim::settlements::building_damage::DamageCause::Flood),
            Tile::Rock | Tile::Mineral => Some(crate::sim::settlements::building_damage::DamageCause::Buried),
            _ => None,
        };
        if let Some(cause) = wrecks {
            crate::sim::settlements::building_damage::strike_buildings(
                self,
                x,
                y,
                r as f32 + 0.5,
                1.0,
                1.0,
                cause,
            );
        }
        let mut painted = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if t == Tile::Ice && self.grid.get(nx, ny) != Tile::Water {
                    continue;
                }
                if WorldGrid::in_bounds(nx, ny) && !protected(self.grid.get(nx, ny)) {
                    painted += 1;
                    self.grid.set(nx, ny, t);
                    if matches!(t, Tile::Fire | Tile::Campfire) {
                        *self.grid.fire_intensity_mut(nx, ny) = 1.0;
                        self.physics.register_fire(nx, ny);
                    } else {
                        // Painting over a burning tile must clear its
                        // independent heat layer too, or a hut/resource
                        // can retain a permanent phantom flame.
                        *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                    }
                }
            }
        }
        t != Tile::Ice || painted > 0
    }

    /// Release animals of one kind on ground they can use. `count` is how many
    /// (a missing count releases one, as before); they are spread over the
    /// `radius` around the point. Their own habitat is preferred when some of
    /// the ground around is theirs, so wolves go to the woods and fish to water.
    pub(super) fn cmd_spawn_animal(
        &mut self,
        x: f32,
        y: f32,
        kind: Option<String>,
        count: u32,
        radius: f32,
    ) -> bool {
        let k = kind.as_deref().map(animal_from_name).unwrap_or(AnimalKind::Deer);
        let alive = self.wildlife.animals.iter().filter(|a| a.alive).count();
        let room = SANDBOX_ANIMAL_CAP.saturating_sub(alive);
        let n = (count.clamp(1, 12) as usize).min(room);
        if n == 0 {
            self.report("animal_full", 0, None);
            return false;
        }
        let cx = x.clamp(2.0, WIDTH as f32 - 2.0);
        let cy = y.clamp(2.0, HEIGHT as f32 - 2.0);
        let spots = self.release_spots(k, cx, cy, radius);
        if spots.is_empty() {
            self.report("no_room_for_animal", 0, None);
            return false;
        }
        let habitat = k.habitat();
        let at_home: Vec<(i32, i32)> = spots
            .iter()
            .copied()
            .filter(|&(ix, iy)| habitat.contains(&self.grid.biome_at(ix, iy)))
            .collect();
        let pool = if at_home.is_empty() { spots } else { at_home };
        for _ in 0..n {
            let (ix, iy) = pool[self.rng.random_range(0..pool.len())];
            let id = self.wildlife.next_animal_id;
            self.wildlife.next_animal_id += 1;
            let mut animal = Animal::new(id, ix as f32, iy as f32, k);
            // A wolf the player summons hunts as a pack at night and drives people to shelter (see tick_animals).
            animal.summoned = k == AnimalKind::Wolf;
            if k == AnimalKind::Dog {
                self.bond_released_dog(&mut animal);
            }
            self.wildlife.animals.push(animal);
        }
        self.report("animals", n as u32, None);
        true
    }

    /// A dog released beside someone bonds to the nearest living person: it
    /// takes a name, follows them about and keeps them company, as a tamed
    /// dog does. Released far from anyone, it is a stray.
    fn bond_released_dog(&mut self, dog: &mut Animal) {
        let near = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive)
            .map(|(i, o)| (i, (o.x - dog.x).abs() + (o.y - dog.y).abs()))
            .filter(|&(_, d)| d <= 10.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i);
        let Some(oi) = near else {
            return;
        };
        let name = crate::organism::animal::pick_dog_name(&mut self.rng);
        dog.bonded_org = Some(self.organisms[oi].id.to_string());
        dog.name = Some(name.clone());
        let tick = self.tick_count;
        let owner = &mut self.organisms[oi];
        owner.discoveries.insert("dog".to_string());
        owner.joy_ticks = (owner.joy_ticks + 300).min(1200);
        owner.think(&format!("a dog called {name} chose them"), tick);
        owner.log_event(format!("named their dog {name}"));
    }

    /// Tiles around a point where `kind` can be released: first within the
    /// brush radius (at least two tiles), then out to twelve if none fit there.
    fn release_spots(&self, kind: AnimalKind, cx: f32, cy: f32, radius: f32) -> Vec<(i32, i32)> {
        let near = radius.clamp(2.0, 12.0).ceil() as i32;
        let (ox, oy) = (cmd_tile(cx), cmd_tile(cy));
        for reach in [near, 12] {
            let mut spots = Vec::new();
            for dx in -reach..=reach {
                for dy in -reach..=reach {
                    let (ix, iy) = (ox + dx, oy + dy);
                    if dx * dx + dy * dy <= reach * reach
                        && WorldGrid::in_bounds(ix, iy)
                        && kind.fits_ground(self.grid.get(ix, iy))
                    {
                        spots.push((ix, iy));
                    }
                }
            }
            if !spots.is_empty() {
                return spots;
            }
        }
        Vec::new()
    }

    pub(super) fn cmd_plant(&mut self, x: i32, y: i32, kind: String, radius: i32) -> bool {
        let Some(kind) = crate::sim::farming::plantings::PlantKind::parse(&kind) else {
            return false;
        };
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        self.plant(x, y, kind, radius) > 0
    }

    pub(super) fn cmd_paint_biome(&mut self, x: i32, y: i32, biome: String, radius: i32) -> bool {
        use crate::world::tiles::Biome;
        let kind = match biome.as_str() {
            "grassland" => Biome::Grassland,
            "forest" => Biome::Forest,
            "desert" => Biome::Desert,
            "wetland" => Biome::Wetland,
            "tundra" => Biome::Tundra,
            "jungle" => Biome::Jungle,
            "savanna" => Biome::Savanna,
            "taiga" => Biome::Taiga,
            "badlands" => Biome::Badlands,
            "volcanic" => Biome::Volcanic,
            _ => return false,
        };
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = if radius <= 0 {
            4
        } else {
            radius.min(MAX_BRUSH_RADIUS)
        };
        let mut painted = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                let tile = self.grid.get(nx, ny);
                if matches!(
                    tile,
                    Tile::Water | Tile::Void | Tile::Rock | Tile::Hut | Tile::Fire | Tile::Mineral
                ) {
                    continue;
                }
                let i = WorldGrid::idx(nx, ny);
                self.grid.biome[i] = kind as u8;
                self.grid.fertility[i] = kind.base_fertility();
                // The ground follows the biome: sand for dry lands,
                // snow patches in the cold, grass elsewhere.
                let roll = self.rng.random::<f32>();
                let ground = match kind {
                    Biome::Desert | Biome::Badlands => Tile::Sand,
                    Biome::Tundra if roll < 0.4 => Tile::Snow,
                    Biome::Taiga if roll < 0.15 => Tile::Snow,
                    Biome::Volcanic if roll < 0.3 => Tile::Ash,
                    Biome::Jungle | Biome::Forest if roll < kind.initial_food_chance() => Tile::Food,
                    _ => Tile::Grass,
                };
                if tile != Tile::Food || ground != Tile::Grass {
                    self.grid.set(nx, ny, ground);
                }
                painted += 1;
            }
        }
        painted > 0
    }
}

#[cfg(test)]
mod family_tests {
    use crate::organism::organism::Sex;
    use crate::sim::simulation::Simulation;

    #[test]
    fn family_founds_a_partnered_couple_with_two_children() {
        let mut sim = Simulation::new(5);
        let before = sim.organisms.len();
        assert!(sim.apply_command_json(r#"{"cmd":"family","x":100.0,"y":100.0}"#));
        let family = &sim.organisms[before..];
        assert_eq!(family.len(), 4);
        let lineage = family[0].lineage_id;
        assert!(family.iter().all(|o| o.lineage_id == lineage), "one new tribe");
        assert!(
            sim.tribes.lineage_names.contains_key(lineage.as_str()),
            "the tribe has a name"
        );

        let (mother, father) = (&family[0], &family[1]);
        assert_eq!(mother.sex, Sex::Female);
        assert_eq!(father.sex, Sex::Male);
        assert_eq!(mother.partner_id.as_deref(), Some(father.id.as_str()));
        assert_eq!(father.partner_id.as_deref(), Some(mother.id.as_str()));

        for child in &family[2..] {
            assert_eq!(child.parent_id, mother.id);
            assert_eq!(child.father_id.as_deref(), Some(father.id.as_str()));
            assert!(
                child.age < child.max_age / 4,
                "children start in childhood or younger"
            );
        }
    }
}
