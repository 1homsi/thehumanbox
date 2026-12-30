use super::*;
use crate::math::DetMath;
use crate::sim::farming::village_failure;
use crate::sim::farming::village_failure::Blow;

impl Simulation {
    pub(super) fn cmd_smite(&mut self, x: f32, y: f32, radius: f32) -> bool {
        // Clamp the upper bound too: `radius: 1e30` parses to
        // `f32::INFINITY`, which made `d <= r` true for every
        // organism in the world.
        let r = if radius <= 0.0 {
            3.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let nearest_person = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive)
            .map(|(i, o)| (i, (o.x - x).det_hypot(o.y - y)))
            .filter(|&(_, d)| d <= r)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        let nearest_animal = self
            .wildlife
            .animals()
            .iter()
            .enumerate()
            .filter(|(_, a)| a.alive)
            .map(|(i, a)| (i, (a.x - x).det_hypot(a.y - y)))
            .filter(|&(_, d)| d <= r)
            .min_by(|a, b| a.1.total_cmp(&b.1));
        // Lightning also cracks roofs where it lands, and sometimes
        // sets them alight.
        let (bx, by) = (cmd_tile(x), cmd_tile(y));
        let roofs = crate::sim::settlements::building_damage::strike_buildings(
            self,
            bx,
            by,
            1.5,
            0.45,
            0.2,
            crate::sim::settlements::building_damage::DamageCause::Lightning,
        );
        if roofs > 0 && self.rng.random::<f32>() < 0.4 {
            self.ignite(bx, by);
        }
        // Lightning strikes whatever living thing is closest.
        let struck = match (nearest_person, nearest_animal) {
            (Some((i, dp)), animal) if animal.is_none_or(|(_, da)| dp <= da) => {
                // Health below zero hands the death to the normal
                // tick, which records it and lets kin grieve.
                self.organisms[i].health = -1.0;
                self.organisms[i].mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                let name = self.organisms[i].name.clone();
                push_event(
                    &mut self.events,
                    self.tick_count,
                    "smite",
                    &name,
                    "was struck down by lightning",
                );
                self.report("smitten", 1, Some(name.as_str()));
                true
            }
            (_, Some((i, _))) => {
                self.wildlife.animals_mut()[i].alive = false;
                let kind = self.wildlife.animals()[i].kind.a_name();
                push_event(
                    &mut self.events,
                    self.tick_count,
                    "smite",
                    "lightning",
                    &format!("struck down {kind}"),
                );
                self.report("struck_beast", 1, None);
                true
            }
            _ => false,
        };
        if !struck {
            self.report(if roofs > 0 { "struck_roof" } else { "none_here" }, 0, None);
        }
        struck || roofs > 0
    }

    pub(super) fn cmd_ignite(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = radius.clamp(0, 21);
        for dx in -r..=r {
            for dy in -r..=r {
                if dx * dx + dy * dy > r * r {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                if WorldGrid::in_bounds(nx, ny) {
                    let cur = self.grid.get(nx, ny);
                    if !protected(cur) && cur != Tile::Water && cur != Tile::Void {
                        self.grid.set(nx, ny, Tile::Fire);
                        *self.grid.fire_intensity_mut(nx, ny) = 1.0;
                        self.physics.register_fire(nx, ny);
                    }
                }
            }
        }
        true
    }

    pub(super) fn cmd_weather(&mut self, kind: String) -> bool {
        let now = self.tick_count;
        match kind.as_str() {
            "rain" => {
                self.nature.weather_mut().kind = 1;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 1800;
                self.nature.weather_mut().intensity = 0.7;
            }
            "snow" => {
                self.nature.weather_mut().kind = 3;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 1500;
                self.nature.weather_mut().intensity = 0.6;
            }
            // A monsoon is a long, heavy rain: the rivers rise and the land stays soaked for days.
            "monsoon" => {
                self.nature.weather_mut().kind = 1;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 6000;
                self.nature.weather_mut().intensity = 1.0;
            }
            // A cold snap is a short, hard fall of snow that chills everyone out in it.
            "cold_snap" => {
                self.nature.weather_mut().kind = 3;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 900;
                self.nature.weather_mut().intensity = 1.0;
            }
            "fog" => {
                self.nature.weather_mut().kind = 4;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 1200;
                self.nature.weather_mut().intensity = 0.5;
            }
            "storm" => {
                self.nature.weather_mut().kind = 2;
                self.nature.weather_mut().start_tick = now;
                self.nature.weather_mut().duration = 1800;
                self.nature.weather_mut().intensity = 0.9;
            }
            _ => {
                self.nature.weather_mut().kind = 0;
                self.nature.weather_mut().duration = 0;
                self.nature.weather_mut().intensity = 0.0;
                self.nature.weather_mut().wet_until = 0;
            }
        }
        true
    }

    /// A tornado: a funnel touches down and tears along a random heading.
    /// Where it passes it wrecks buildings, strikes down the nearest person or
    /// animal in its funnel, uproots plantings and flattens fields. Returns
    /// whether it hit anything.
    pub(super) fn cmd_tornado(&mut self, x: i32, y: i32, radius: i32) -> bool {
        use crate::sim::settlements::building_damage::{strike_buildings, DamageCause};
        use std::f32::consts::TAU;
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let length = radius.clamp(4, 24);
        let heading = self.rng.random::<f32>() * TAU;
        let (dx, dy) = (heading.det_cos(), heading.det_sin());
        let mut hit = false;
        for step in 0..=length {
            let fx = x as f32 + dx * step as f32;
            let fy = y as f32 + dy * step as f32;
            let (cx, cy) = (fx.round() as i32, fy.round() as i32);
            if !WorldGrid::in_bounds(cx, cy) {
                break;
            }
            hit |= strike_buildings(self, cx, cy, 2.5, 0.8, 0.3, DamageCause::Storm) > 0;
            hit |= self.cmd_smite(fx, fy, 2.0);
            for ny in cy - 1..=cy + 1 {
                for nx in cx - 1..=cx + 1 {
                    if !WorldGrid::in_bounds(nx, ny) {
                        continue;
                    }
                    if self
                        .farming
                        .remove_planting(&(WorldGrid::idx(nx, ny) as u32))
                        .is_some()
                    {
                        hit = true;
                    }
                    if self.grid.get(nx, ny) == Tile::Food {
                        self.grid.set(nx, ny, Tile::Grass);
                        hit = true;
                    }
                }
            }
        }
        if hit {
            self.farming.plantings_changed();
        }
        let now = self.tick_count;
        push_event(
            &mut self.events,
            now,
            "disaster",
            "world",
            &format!("a tornado tore across the land from ({x}, {y})"),
        );
        hit
    }

    /// A gale: the wind turns to a random quarter and blows hard. It drifts
    /// back to its usual strength over the following days.
    pub(super) fn cmd_gale(&mut self) -> bool {
        use std::f32::consts::TAU;
        let theta = self.rng.random::<f32>() * TAU;
        self.nature.weather_mut().wind_x = theta.det_cos() * 0.9;
        self.nature.weather_mut().wind_y = theta.det_sin() * 0.9;
        self.nature.weather_mut().wind_last_tick = self.tick_count;
        const QUARTERS: [&str; 8] = [
            "east",
            "south-east",
            "south",
            "south-west",
            "west",
            "north-west",
            "north",
            "north-east",
        ];
        let quarter = QUARTERS[((theta / TAU * 8.0).round() as usize) % 8];
        let now = self.tick_count;
        push_event(
            &mut self.events,
            now,
            "weather",
            "world",
            &format!("a gale blows toward the {quarter}"),
        );
        true
    }

    pub(super) fn cmd_drought(&mut self, active: bool) -> bool {
        if active {
            self.nature.drought_mut().active = true;
            self.nature.drought_mut().start_tick = self.tick_count;
            self.nature.drought_mut().rain_relief = 0;
        } else {
            self.nature.drought_mut().active = false;
            self.nature.drought_mut().dried_tiles.clear();
            self.nature.drought_mut().rain_relief = self.tick_count;
        }
        true
    }

    pub(super) fn cmd_outbreak(&mut self, count: u32) -> bool {
        let n = count.clamp(1, 50) as usize;
        let mut hit = 0;
        for o in self.organisms.iter_mut() {
            if hit >= n {
                break;
            }
            if o.alive && o.sickness.infection() < 0.2 {
                // A god's curse is the real thing: plague, whatever the age.
                o.sickness.set_infection(0.85);
                o.sickness.inflict("plague", self.tick_count);
                hit += 1;
            }
        }
        true
    }

    pub(super) fn cmd_poison(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            3.0
        } else {
            radius.min(POISON_MAX_REACH)
        };
        let mut poisoned = 0;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x).det_hypot(o.y - y) <= r {
                o.sickness.worsen_to(0.85);
                poisoned += 1;
            }
        }
        poisoned > 0
    }

    pub(crate) fn cmd_earthquake(&mut self, x: i32, y: i32, radius: i32) -> bool {
        if !WorldGrid::in_bounds(x, y) {
            return false;
        }
        let r = if radius <= 0 { 5 } else { radius.clamp(1, 16) };
        // Jagged fault lines: random rock and sand cracks, more near
        // the centre. Protected tiles (huts, campfires) are spared.
        for dx in -r..=r {
            for dy in -r..=r {
                let d2 = dx * dx + dy * dy;
                if d2 > r * r {
                    continue;
                }
                let (nx, ny) = (x + dx, y + dy);
                let cur = self.grid.get(nx, ny);
                if protected(cur) || matches!(cur, Tile::Water | Tile::Void) {
                    continue;
                }
                let near = 1.0 - (d2 as f32).sqrt() / r as f32;
                if self.rng.random::<f32>() < 0.12 + 0.30 * near {
                    let crack = if self.rng.random::<f32>() < 0.6 {
                        Tile::Rock
                    } else {
                        Tile::Sand
                    };
                    self.grid.set(nx, ny, crack);
                    *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                }
            }
        }
        let (fx, fy, fr) = (x as f32, y as f32, r as f32);
        let mut hurt = 0;
        for o in self.organisms.iter_mut() {
            let d = (o.x - fx).det_hypot(o.y - fy);
            if o.alive && d <= fr {
                o.health -= 0.25 + 0.35 * (1.0 - d / fr);
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                o.fear_level = (o.fear_level + 0.5).min(1.0);
                hurt += 1;
            }
        }
        let buildings = crate::sim::settlements::building_damage::quake_damage(self, x, y, r);
        push_event(
            &mut self.events,
            self.tick_count,
            "earthquake",
            "the earth",
            &format!("shook, hurting {hurt} people and damaging {buildings} buildings"),
        );
        true
    }

    pub(crate) fn cmd_meteor(&mut self, x: i32, y: i32, radius: i32) -> bool {
        if !WorldGrid::in_bounds(x, y) {
            return false;
        }
        let r = if radius <= 0 { 4 } else { radius.clamp(1, 12) };
        let (fx, fy, fr) = (x as f32, y as f32, r as f32);
        let mut killed = 0;
        for o in self.organisms.iter_mut() {
            if !o.alive {
                continue;
            }
            let d = (o.x - fx).det_hypot(o.y - fy);
            if d <= fr {
                o.health = -1.0;
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                killed += 1;
            } else if d <= fr + 2.0 {
                // The burning ring round the crater scorches whoever stands in it.
                o.health -= 0.3;
                o.mark_harm(crate::organism::organism::Harm::Fire, self.tick_count);
                o.fear_level = 1.0;
            }
        }
        let what = match killed {
            0 => "a meteor fell from the sky".to_string(),
            1 => "a meteor fell and killed one person".to_string(),
            n => format!("a meteor fell and killed {n} people"),
        };
        push_event(&mut self.events, self.tick_count, "meteor", "the sky", &what);
        crate::sim::settlements::building_damage::strike_buildings(
            self,
            x,
            y,
            r as f32 + 1.0,
            1.0,
            0.45,
            crate::sim::settlements::building_damage::DamageCause::Meteor,
        );
        self.wither_plantings(x, y, r + 2);
        for a in self.wildlife.animals_mut().iter_mut() {
            if a.alive && (a.x - fx).det_hypot(a.y - fy) <= fr {
                a.alive = false;
            }
        }
        let outer = r + 2;
        let mut ore_left = 0usize;
        for dx in -outer..=outer {
            for dy in -outer..=outer {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) {
                    continue;
                }
                let cur = self.grid.get(nx, ny);
                if protected(cur) || cur == Tile::Void {
                    continue;
                }
                let d2 = dx * dx + dy * dy;
                if d2 * 4 <= r * r {
                    // The meteorite itself: part of the crater floor is
                    // ore, which tribes can mine.
                    let ore = (self.rng.random::<f32>() < 0.45) && (dx, dy) != (0, 0);
                    self.grid
                        .set(nx, ny, if ore { Tile::Mineral } else { Tile::Rock });
                    ore_left += usize::from(ore);
                    *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                } else if d2 <= r * r {
                    self.grid.set(nx, ny, Tile::Ash);
                    *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                } else if d2 <= outer * outer && cur != Tile::Water {
                    self.grid.set(nx, ny, Tile::Fire);
                    *self.grid.fire_intensity_mut(nx, ny) = 1.0;
                    self.physics.register_fire(nx, ny);
                }
            }
        }
        if ore_left > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "meteor",
                "the sky",
                &format!("the meteorite left {ore_left} tiles of ore in its crater"),
            );
        }
        true
    }

    pub(super) fn cmd_banish(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            6.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut banished = 0;
        for a in self.wildlife.animals_mut().iter_mut() {
            if a.alive && a.kind.hostile() && (a.x - x).det_hypot(a.y - y) <= r {
                a.alive = false;
                banished += 1;
            }
        }
        if banished > 0 {
            let what = if banished == 1 { "creature" } else { "creatures" };
            push_event(
                &mut self.events,
                self.tick_count,
                "smite",
                "the gods",
                &format!("banished {banished} {what}"),
            );
        }
        banished > 0
    }

    pub(super) fn cmd_blight(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = if radius <= 0 {
            5
        } else {
            radius.min(BLIGHT_MAX_REACH)
        };
        let mut withered = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                let i = WorldGrid::idx(nx, ny);
                self.grid.fertility[i] *= 0.15;
                if self.grid.get(nx, ny) == Tile::Food {
                    self.grid.set(nx, ny, Tile::Scorched);
                    withered += 1;
                }
            }
        }
        withered += self.wither_plantings(x, y, r);
        // The village fields and the granaries are ruined too: the blight is in the fields, not only the wild.
        withered += village_failure::ruin(self, &[(x, y)], r, Blow::Blight);
        let rf = r as f32;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x as f32).det_hypot(o.y - y as f32) <= rf {
                o.belongings.set_food(0);
                o.think("our food rotted", self.tick_count);
                withered += 1;
            }
        }
        if withered > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "danger",
                "a blight",
                "rotted the crops",
            );
        }
        withered > 0
    }

    pub(super) fn cmd_frenzy(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(FRENZY_MAX_REACH)
        };
        let mut maddened = 0;
        for o in self.organisms.iter_mut() {
            if !o.alive || (o.x - x).det_hypot(o.y - y) > r {
                continue;
            }
            let hurt = 0.15 + self.rng.random::<f32>() * 0.25;
            o.health = (o.health - hurt).max(0.01);
            o.mark_harm(crate::organism::organism::Harm::Fight, self.tick_count);
            o.fear_level = (o.fear_level + 0.4).min(1.0);
            o.hope = (o.hope - 0.3).max(0.0);
            o.think("fought a neighbour in a frenzy", self.tick_count);
            maddened += 1;
        }
        if maddened > 1 {
            push_event(
                &mut self.events,
                self.tick_count,
                "war",
                "a frenzy",
                &format!("set {maddened} people on each other"),
            );
        }
        maddened > 0
    }

    /// A swarm of locusts flies along a random heading from the point. Where
    /// it passes it strips every planting and wild food, halves what people carry
    /// and feeds the birds and chickens. It leaves the soil and people alive, and
    /// it leaves famine behind it. Returns whether it ate anything.
    pub(super) fn cmd_locusts(&mut self, x: i32, y: i32, radius: i32) -> bool {
        use crate::organism::animal::AnimalKind;
        use std::f32::consts::TAU;
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let length = radius.clamp(6, 30);
        let heading = self.rng.random::<f32>() * TAU;
        let (dx, dy) = (heading.det_cos(), heading.det_sin());
        let mut hit = false;
        let mut path: Vec<(i32, i32)> = Vec::new();
        for step in 0..=length {
            let fx = x as f32 + dx * step as f32;
            let fy = y as f32 + dy * step as f32;
            let (cx, cy) = (fx.round() as i32, fy.round() as i32);
            if !WorldGrid::in_bounds(cx, cy) {
                break;
            }
            path.push((cx, cy));
            for ny in cy - 2..=cy + 2 {
                for nx in cx - 2..=cx + 2 {
                    if !WorldGrid::in_bounds(nx, ny) || (nx - cx) * (nx - cx) + (ny - cy) * (ny - cy) > 4 {
                        continue;
                    }
                    if self
                        .farming
                        .remove_planting(&(WorldGrid::idx(nx, ny) as u32))
                        .is_some()
                    {
                        hit = true;
                    }
                    if self.grid.get(nx, ny) == Tile::Food {
                        self.grid.set(nx, ny, Tile::Grass);
                        hit = true;
                    }
                }
            }
            let tick = self.tick_count;
            for o in self.organisms.iter_mut() {
                if o.alive && o.belongings.food() > 0 && (o.x - fx).det_hypot(o.y - fy) <= 2.0 {
                    o.belongings.set_food(o.belongings.food() / 2);
                    o.think("the locusts ate our stores", tick);
                    hit = true;
                }
            }
            for a in self.wildlife.animals_mut().iter_mut() {
                if a.alive
                    && matches!(a.kind, AnimalKind::Bird | AnimalKind::Chicken)
                    && (a.x - fx).det_hypot(a.y - fy) <= 2.0
                {
                    a.energy = (a.energy + 0.3).min(1.0);
                    hit = true;
                }
            }
        }
        // The swarm strips the village fields on its road and empties the granaries there.
        if village_failure::ruin(self, &path, 2, Blow::Locusts) > 0 {
            hit = true;
        }
        if hit {
            self.farming.plantings_changed();
            let now = self.tick_count;
            push_event(
                &mut self.events,
                now,
                "danger",
                "locusts",
                "a swarm stripped the fields and stores",
            );
        }
        hit
    }

    /// A tsunami: a wave out of the nearest sea runs up the coast and inland.
    /// The sea tile nearest a tsunami click, within 12 tiles, where the wave rises; None with no sea near.
    pub(super) fn tsunami_coast(&self, x: i32, y: i32) -> Option<(i32, i32)> {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let mut coast: Option<(i32, i32, i32)> = None;
        for dx in -12..=12 {
            for dy in -12..=12 {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || self.grid.get(nx, ny) != Tile::Water {
                    continue;
                }
                let d = dx * dx + dy * dy;
                if coast.is_none_or(|(_, _, best)| d < best) {
                    coast = Some((nx, ny, d));
                }
            }
        }
        coast.map(|(sx, sy, _)| (sx, sy))
    }

    /// Every land tile within `radius` of the coast point floods (and drains
    /// again later); buildings near the shore are wrecked, people in the wave
    /// are hurt and land animals in it drown. Fails when no sea lies near the
    /// click.
    pub(super) fn cmd_tsunami(&mut self, x: i32, y: i32, radius: i32) -> bool {
        use crate::sim::settlements::building_damage::{strike_buildings, DamageCause};
        let Some((sx, sy)) = self.tsunami_coast(x, y) else {
            return false;
        };
        let r = radius.clamp(
            super::outcome::TSUNAMI_MIN_REACH,
            super::outcome::TSUNAMI_MAX_REACH,
        );
        let mut flooded = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (sx + dx, sy + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                if matches!(
                    self.grid.get(nx, ny),
                    Tile::Void | Tile::Rock | Tile::Water | Tile::Mineral | Tile::Hut
                ) {
                    continue;
                }
                self.grid.set(nx, ny, Tile::Flooded);
                *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                if self.nature.flooding().len() < crate::sim::nature::world_events::MAX_FLOOD_TILES {
                    let stay = crate::sim::nature::world_events::FLOOD_RIM_TICKS;
                    self.nature.flood((nx, ny, self.tick_count + stay));
                }
                flooded += 1;
            }
        }
        if flooded == 0 {
            return false;
        }
        self.grid.wash_roads(sx, sy, r);
        let rf = r as f32;
        for o in self.organisms.iter_mut() {
            if !o.alive {
                continue;
            }
            let d = (o.x - sx as f32).det_hypot(o.y - sy as f32);
            if d <= rf * 0.5 {
                // The wall of water takes everyone near the shore it breaks on.
                o.health = -1.0;
                o.mark_harm(crate::organism::organism::Harm::Drowning, self.tick_count);
            } else if d <= rf {
                o.health = (o.health - 0.35).max(0.01);
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                o.fear_level = (o.fear_level + 0.5).min(1.0);
                o.think("a wave swept us off our feet", self.tick_count);
            }
        }
        for a in self.wildlife.animals_mut().iter_mut() {
            if a.alive
                && !a.kind.aquatic()
                && !a.kind.flies()
                && (a.x - sx as f32).det_hypot(a.y - sy as f32) <= rf
                && self.grid.get(a.x as i32, a.y as i32) == Tile::Flooded
            {
                a.alive = false;
            }
        }
        strike_buildings(self, sx, sy, rf, 0.9, 0.3, DamageCause::Flood);
        let now = self.tick_count;
        push_event(&mut self.events, now, "danger", "a tsunami", "ran up the coast");
        true
    }

    pub(super) fn cmd_flood(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = if radius <= 0 {
            4
        } else {
            radius.min(FLOOD_MAX_REACH)
        };
        let ruined = village_failure::ruin(self, &[(x, y)], r, Blow::Flood);
        let mut flooded = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                let tile = self.grid.get(nx, ny);
                if matches!(
                    tile,
                    Tile::Void | Tile::Rock | Tile::Water | Tile::Mineral | Tile::Hut
                ) {
                    continue;
                }
                // The deep middle becomes a lake; the rim floods.
                // Both drain away again (see `tick_world_evolution`).
                let deep = (dx * dx + dy * dy) * 4 <= r * r;
                self.grid
                    .set(nx, ny, if deep { Tile::Water } else { Tile::Flooded });
                *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                if self.nature.flooding().len() < crate::sim::nature::world_events::MAX_FLOOD_TILES {
                    let stay = if deep {
                        crate::sim::nature::world_events::FLOOD_DEEP_TICKS
                    } else {
                        crate::sim::nature::world_events::FLOOD_RIM_TICKS
                    };
                    self.nature.flood((nx, ny, self.tick_count + stay));
                }
                flooded += 1;
            }
        }
        self.grid.wash_roads(x, y, r);
        let rf = r as f32;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x as f32).det_hypot(o.y - y as f32) <= rf {
                o.health = (o.health - 0.2).max(0.01);
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                o.fear_level = (o.fear_level + 0.3).min(1.0);
                o.think("the water rose around us", self.tick_count);
            }
        }
        if flooded > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "danger",
                "a flood",
                "swept over the land",
            );
            crate::sim::settlements::building_damage::strike_buildings(
                self,
                x,
                y,
                r as f32,
                0.35,
                0.1,
                crate::sim::settlements::building_damage::DamageCause::Flood,
            );
        }
        flooded > 0 || ruined > 0
    }

    pub(super) fn cmd_blizzard(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = if radius <= 0 {
            6
        } else {
            radius.min(COLD_MAX_REACH)
        };
        let mut frozen = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                match self.grid.get(nx, ny) {
                    Tile::Grass | Tile::Food | Tile::Ash | Tile::Scorched | Tile::Sand => {
                        self.grid.set(nx, ny, Tile::Snow);
                        frozen += 1;
                    }
                    Tile::Fire => {
                        self.grid.set(nx, ny, Tile::Snow);
                        *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                        frozen += 1;
                    }
                    _ => {}
                }
            }
        }
        let rf = r as f32;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x as f32).det_hypot(o.y - y as f32) <= rf {
                o.energy = (o.energy - 0.35).max(0.05);
                o.health = (o.health - 0.1).max(0.01);
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                o.think("freezing in the blizzard", self.tick_count);
            }
        }
        if frozen > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "danger",
                "a blizzard",
                "buried the land in snow",
            );
            crate::sim::settlements::building_damage::strike_buildings(
                self,
                x,
                y,
                r as f32,
                0.15,
                0.05,
                crate::sim::settlements::building_damage::DamageCause::Frost,
            );
            self.frost_plantings(x, y, r);
        }
        frozen > 0
    }

    /// A wildfire: a line of fire lit across the land at the click and driven
    /// by the wind. Burnable ground downwind of the click catches; ground behind
    /// the line only catches here and there, and the fire physics carries the
    /// rest. Buildings in reach burn too. Returns whether anything caught.
    pub(super) fn cmd_wildfire(&mut self, x: i32, y: i32, radius: i32) -> bool {
        use crate::sim::settlements::building_damage::{strike_buildings, DamageCause};
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = radius.clamp(4, 20);
        let (wx, wy) = (self.nature.weather().wind_x, self.nature.weather().wind_y);
        let m = wx.det_hypot(wy);
        let (dirx, diry) = if m > 0.05 { (wx / m, wy / m) } else { (1.0, 0.0) };
        let mut lit = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                if !self.grid.get(nx, ny).flammable() {
                    continue;
                }
                let (fx, fy) = (dx as f32, dy as f32);
                let along = fx * dirx + fy * diry;
                let across = (-fx * diry + fy * dirx).abs();
                let chance = if along >= 0.0 && across <= 2.5 {
                    0.85
                } else if along >= -1.0 {
                    0.25
                } else {
                    0.0
                };
                if chance == 0.0 || self.rng.random::<f32>() >= chance {
                    continue;
                }
                self.grid.set(nx, ny, Tile::Fire);
                *self.grid.fire_intensity_mut(nx, ny) = 1.0;
                self.physics.register_fire(nx, ny);
                lit += 1;
            }
        }
        if lit == 0 {
            return false;
        }
        strike_buildings(self, x, y, r as f32, 0.7, 0.2, DamageCause::Fire);
        let now = self.tick_count;
        push_event(&mut self.events, now, "danger", "a wildfire", "ran with the wind");
        true
    }

    pub(super) fn cmd_thunder(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            8.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut struck = false;
        for _ in 0..6 {
            let angle = self.rng.random::<f32>() * std::f32::consts::TAU;
            let dist = self.rng.random::<f32>().sqrt() * r;
            let (sx, sy) = (x + angle.det_cos() * dist, y + angle.det_sin() * dist);
            struck |= self.apply_command(Command::Smite {
                x: sx,
                y: sy,
                radius: 2.0,
            });
            if self.rng.random::<f32>() < 0.35 {
                let (tx, ty) = (sx as i32, sy as i32);
                if WorldGrid::in_bounds(tx, ty) && self.grid.get(tx, ty).flammable() {
                    self.grid.set(tx, ty, Tile::Fire);
                    *self.grid.fire_intensity_mut(tx, ty) = 1.0;
                    self.physics.register_fire(tx, ty);
                    struck = true;
                }
            }
        }
        struck
    }

    pub(super) fn cmd_volcano(&mut self, x: i32, y: i32, radius: i32) -> bool {
        use crate::world::tiles::Biome;
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        if !WorldGrid::in_bounds(x, y) {
            return false;
        }
        let r = if radius <= 0 { 6 } else { radius.clamp(3, 12) };
        let rf = r as f32;
        let mut changed = false;
        for dx in -r * 2..=r * 2 {
            for dy in -r * 2..=r * 2 {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || self.grid.get(nx, ny) == Tile::Void {
                    continue;
                }
                let i = WorldGrid::idx(nx, ny);
                let d = ((dx * dx + dy * dy) as f32).sqrt();
                if d <= 1.5 {
                    // The crater is molten: it spills onto the ash apron and runs downhill.
                    self.grid.set(nx, ny, Tile::Lava);
                    *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                } else if d < rf * 0.6 {
                    self.grid.set(nx, ny, Tile::Rock);
                } else if d < rf * 1.2 {
                    let spill = self.rng.random::<f32>() < 0.2;
                    self.grid.set(nx, ny, if spill { Tile::Lava } else { Tile::Ash });
                } else if d < rf * 1.5 && self.grid.get(nx, ny).flammable() && self.rng.random::<f32>() < 0.3
                {
                    self.grid.set(nx, ny, Tile::Fire);
                    *self.grid.fire_intensity_mut(nx, ny) = 1.0;
                    self.physics.register_fire(nx, ny);
                } else {
                    continue;
                }
                self.grid.biome[i] = Biome::Volcanic as u8;
                self.grid.elevation[i] = self.grid.elevation[i].max(0.3 + (1.0 - d / (rf * 2.0)) * 0.6);
                changed = true;
            }
        }
        // The cone and the ash and lava apron bury everyone on them; the burning ring past it scorches.
        let mut killed = 0;
        for o in self.organisms.iter_mut() {
            if !o.alive {
                continue;
            }
            let d = (o.x - x as f32).det_hypot(o.y - y as f32);
            if d < rf * 1.2 {
                o.health = -1.0;
                o.mark_harm(crate::organism::organism::Harm::Disaster, self.tick_count);
                killed += 1;
            } else if d < rf * 1.5 {
                o.health -= 0.35;
                o.mark_harm(crate::organism::organism::Harm::Fire, self.tick_count);
                o.fear_level = 1.0;
            }
        }
        for a in self.wildlife.animals_mut().iter_mut() {
            if a.alive && (a.x - x as f32).det_hypot(a.y - y as f32) < rf * 1.2 {
                a.alive = false;
            }
        }
        let detail = if killed > 0 {
            format!("burst from the ground and buried {killed} people")
        } else {
            "burst from the ground".to_string()
        };
        push_event(&mut self.events, self.tick_count, "danger", "a volcano", &detail);
        // The cone stands on the map from now on (see `WorldGrid::raise_volcano`).
        if changed {
            self.grid.raise_volcano(x, y, r);
        }
        // The cone buries what it rises under; the ash fall cracks
        // roofs further out.
        let hit = crate::sim::settlements::building_damage::strike_buildings(
            self,
            x,
            y,
            rf * 1.2,
            1.0,
            0.3,
            crate::sim::settlements::building_damage::DamageCause::Lava,
        );
        self.wither_plantings(x, y, (rf * 1.5) as i32);
        changed || hit > 0
    }

    pub(super) fn cmd_meteor_shower(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            10.0
        } else {
            radius.min(STARFALL_MAX_REACH)
        };
        let mut hit = false;
        for _ in 0..5 {
            let angle = self.rng.random::<f32>() * std::f32::consts::TAU;
            let dist = self.rng.random::<f32>().sqrt() * r;
            let (mx, my) = (
                (x + angle.det_cos() * dist) as i32,
                (y + angle.det_sin() * dist) as i32,
            );
            hit |= self.apply_command(Command::Meteor {
                x: mx,
                y: my,
                radius: 2,
            });
        }
        hit
    }
}
