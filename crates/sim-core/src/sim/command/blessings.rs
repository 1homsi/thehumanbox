use super::*;
use crate::math::DetMath;

/// Natural spans run from about 9,000 to 26,000 ticks; the blessing stops
/// lengthening anyone past a span no natural birth reaches.
const LONGEST_LIFE: u32 = 24_000;

fn long_life_reach(radius: f32) -> f32 {
    if radius <= 0.0 {
        4.0
    } else {
        radius.min(MAX_BRUSH_REACH)
    }
}

impl Simulation {
    pub(super) fn cmd_heal(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut healed = 0;
        let mut people = 0;
        let mut hurt = 0;
        let mut hurt_name = None;
        let mut animals_fed = 0;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x).det_hypot(o.y - y) <= r {
                people += 1;
                if o.health < 1.0 || o.sickness.infection() > 0.0 {
                    hurt += 1;
                    hurt_name = Some(o.name.clone());
                }
                o.health = 1.0;
                o.energy = 1.0;
                o.hydration = 1.0;
                o.sickness.clear();
                healed += 1;
            }
        }
        for a in self.wildlife.animals_mut().iter_mut() {
            if a.alive && (a.x - x).det_hypot(a.y - y) <= r {
                if a.energy < 1.0 {
                    animals_fed += 1;
                }
                a.energy = 1.0;
                healed += 1;
            }
        }
        match hurt {
            // Nobody needed healing, but beasts were fed: say so, whether or not people were in reach.
            0 if animals_fed > 0 => self.report("healed_animals", animals_fed, None),
            0 if people == 0 => self.report("none_here", 0, None),
            0 => self.report("none_hurt", 0, None),
            1 => self.report("healed", 1, hurt_name.as_deref()),
            n => self.report("healed", n, None),
        }
        healed > 0
    }

    /// Whose tribe a long-life blessing is for: the nearest person in reach with days left to gain.
    pub(super) fn long_life_heir(&self, x: f32, y: f32, radius: f32) -> Option<usize> {
        let r = long_life_reach(radius);
        self.organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && o.max_age < LONGEST_LIFE)
            .map(|(i, o)| (i, (o.x - x).det_hypot(o.y - y)))
            .filter(|&(_, d)| d <= r)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| i)
    }

    /// Long life: the gods lengthen the days of one tribe's people in the
    /// radius, the tribe that pays for it with its faith. Each blessing adds
    /// to the span allotted, up to a ceiling, and the people feel it in
    /// their hope.
    pub(super) fn cmd_long_life(&mut self, x: f32, y: f32, radius: f32) -> bool {
        const GAIN: u32 = 900;
        let Some(heir) = self.long_life_heir(x, y, radius) else {
            return false;
        };
        let lineage = self.organisms[heir].lineage_id;
        let r = long_life_reach(radius);
        let mut blessed = 0;
        for o in self.organisms.iter_mut() {
            if o.alive
                && o.lineage_id == lineage
                && (o.x - x).det_hypot(o.y - y) <= r
                && o.max_age < LONGEST_LIFE
            {
                o.max_age = (o.max_age + GAIN).min(LONGEST_LIFE);
                o.hope = (o.hope + 0.2).min(1.0);
                o.think("the gods have given us more days", self.tick_count);
                blessed += 1;
            }
        }
        if blessed > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("gave {blessed} people more years"),
            );
        }
        blessed > 0
    }

    /// Courage: fear drains out of everyone in the radius, so they stop fleeing
    /// the danger that frightened them and hold their ground.
    pub(super) fn cmd_courage(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut braced = 0;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x).det_hypot(o.y - y) <= r && o.fear_level > 0.05 {
                o.fear_level = (o.fear_level - 0.6).max(0.0);
                o.hope = (o.hope + 0.15).min(1.0);
                o.think("the gods gave us courage", self.tick_count);
                braced += 1;
            }
        }
        if braced > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("steadied {braced} people"),
            );
        }
        braced > 0
    }

    /// Sunshine: a bright spell over the fields in the brush area. Growing crops,
    /// orchards and flowers gain a stretch of growth and ripen sooner. Fails when
    /// nothing is growing there.
    pub(super) fn cmd_sunshine(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = radius.clamp(2, MAX_BRUSH_RADIUS);
        let warmed = self.warm_plantings(x, y, r);
        // The sun also melts the snow and ice, dries the flooded ground and warms the people under it,
        // so it does something where nothing is planted too.
        let mut thawed = 0;
        for dy in -r..=r {
            for dx in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                let after = match self.grid.get(nx, ny) {
                    Tile::Snow | Tile::Flooded => Tile::Grass,
                    Tile::Ice => Tile::Water,
                    _ => continue,
                };
                self.grid.set(nx, ny, after);
                thawed += 1;
            }
        }
        let now = self.tick_count;
        let rf = r as f32;
        let mut cheered = 0;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x as f32).det_hypot(o.y - y as f32) <= rf {
                o.comfort = (o.comfort + 0.2).min(1.0);
                o.hope = (o.hope + 0.1).min(1.0);
                o.energy = (o.energy + 0.1).min(1.0);
                o.think("warmed by the sun", now);
                cheered += 1;
            }
        }
        if warmed > 0 {
            let now = self.tick_count;
            push_event(
                &mut self.events,
                now,
                "bless",
                "the sun",
                &format!("warmed {warmed} growing plantings"),
            );
        }
        warmed > 0 || thawed > 0 || cheered > 0
    }

    pub(super) fn cmd_bless(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut blessed = 0;
        let mut last_name = None;
        for o in self.organisms.iter_mut() {
            if o.alive && (o.x - x).det_hypot(o.y - y) <= r {
                o.health = 1.0;
                o.energy = 1.0;
                o.hydration = 1.0;
                o.sickness.clear();
                o.hope = (o.hope + 0.35).min(1.0);
                o.comfort = (o.comfort + 0.25).min(1.0);
                o.joy_ticks = o.joy_ticks.saturating_add(600).min(1_200);
                o.think("blessed by the gods", self.tick_count);
                last_name = Some(o.name.clone());
                blessed += 1;
            }
        }
        if blessed > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("blessed {blessed} people"),
            );
        }
        self.report_people("blessed", blessed, last_name.as_deref());
        blessed > 0
    }

    pub(super) fn cmd_inspire(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let tech = crate::sim::knowledge::tech_tree::all_tech();
        let tick = self.tick_count;
        let mut inspired = 0;
        let mut last_name = None;
        for i in 0..self.organisms.len() {
            let o = &self.organisms[i];
            if !o.alive || (o.x - x).det_hypot(o.y - y) > r {
                continue;
            }
            let ready: Vec<&str> = tech
                .iter()
                .filter(|node| !o.knowledge.discoveries().contains(node.name))
                .filter(|node| {
                    node.prerequisites
                        .iter()
                        .all(|p| o.knowledge.discoveries().contains(*p))
                })
                .map(|node| node.name)
                .collect();
            let learned = (!ready.is_empty()).then(|| ready[self.rng.random_range(0..ready.len())]);
            let o = &mut self.organisms[i];
            o.knowledge.practise_reading(0.15, 1.0);
            if let Some(name) = learned {
                o.knowledge.discoveries_mut().insert(name.to_string());
                o.think(&format!("inspired: {}", name.replace('_', " ")), tick);
            }
            last_name = Some(self.organisms[i].name.clone());
            inspired += 1;
        }
        if inspired > 0 {
            push_event(
                &mut self.events,
                tick,
                "inspire",
                "the gods",
                &format!("inspired {inspired} people"),
            );
        }
        self.report_people("inspired", inspired, last_name.as_deref());
        inspired > 0
    }

    pub(super) fn cmd_harvest(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            5.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let (cx, cy, ri) = (cmd_tile(x), cmd_tile(y), r.ceil() as i32);
        let mut grown = 0;
        for dx in -ri..=ri {
            for dy in -ri..=ri {
                let (nx, ny) = (cx + dx, cy + dy);
                if !WorldGrid::in_bounds(nx, ny) || ((dx * dx + dy * dy) as f32) > r * r {
                    continue;
                }
                let tile = self.grid.get(nx, ny);
                if !matches!(
                    tile,
                    Tile::Grass | Tile::Food | Tile::Ash | Tile::Scorched | Tile::Sand
                ) {
                    continue;
                }
                self.grid.fertility[WorldGrid::idx(nx, ny)] = 1.0;
                if tile != Tile::Food && self.rng.random::<f32>() < 0.55 {
                    self.grid.set(nx, ny, Tile::Food);
                    grown += 1;
                }
            }
        }
        grown += self.ripen_plantings(cx, cy, ri);
        if grown > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the land",
                "bloomed with food",
            );
        }
        grown > 0
    }

    pub(super) fn cmd_cure(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            10.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let until = self.tick_count + 6_000;
        let mut cured = 0;
        let mut in_reach = 0;
        let mut last_name = None;
        for o in self.organisms.iter_mut() {
            if !o.alive || (o.x - x).det_hypot(o.y - y) > r {
                continue;
            }
            in_reach += 1;
            if o.sickness.infection() <= 0.0 && !o.sickness.has_disease() {
                continue;
            }
            o.sickness.cure(until);
            o.health = o.health.max(0.6);
            o.think("the sickness lifted", self.tick_count);
            last_name = Some(o.name.clone());
            cured += 1;
        }
        if cured > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("cured {cured} people"),
            );
        }
        if cured == 0 && in_reach > 0 {
            self.report("none_sick", 0, None);
        } else {
            self.report_people("cured", cured, last_name.as_deref());
        }
        cured > 0
    }

    pub(super) fn cmd_arm(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut armed = 0;
        for o in self.organisms.iter_mut() {
            if !o.alive || o.age < 700 || (o.x - x).det_hypot(o.y - y) > r {
                continue;
            }
            for skill in ["stone_tools", "hunting", "spear", "bow"] {
                o.knowledge.discoveries_mut().insert(skill.to_string());
            }
            o.fear_level = (o.fear_level - 0.3).max(0.0);
            o.think("the gods taught me to fight", self.tick_count);
            armed += 1;
        }
        if armed > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "inspire",
                "the gods",
                &format!("armed {armed} people"),
            );
        }
        armed > 0
    }

    pub(super) fn cmd_bounty(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            4.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut gifted = 0;
        for o in self.organisms.iter_mut() {
            if !o.alive || (o.x - x).det_hypot(o.y - y) > r {
                continue;
            }
            o.belongings.set_food((o.belongings.food() + 5).min(9));
            o.belongings.set_wood((o.belongings.wood() + 5).min(9));
            o.belongings.set_stone((o.belongings.stone() + 4).min(9));
            o.comfort = (o.comfort + 0.2).min(1.0);
            o.think("found a gift from the gods", self.tick_count);
            gifted += 1;
        }
        if gifted > 0 {
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("gave {gifted} people food, wood and stone"),
            );
        }
        gifted > 0
    }

    pub(super) fn cmd_douse(&mut self, x: i32, y: i32, radius: i32) -> bool {
        let (x, y) = (clamp_cmd_coord(x), clamp_cmd_coord(y));
        let r = if radius <= 0 {
            5
        } else {
            radius.min(MAX_BRUSH_RADIUS)
        };
        let mut doused = 0;
        for dx in -r..=r {
            for dy in -r..=r {
                let (nx, ny) = (x + dx, y + dy);
                if !WorldGrid::in_bounds(nx, ny) || dx * dx + dy * dy > r * r {
                    continue;
                }
                if self.grid.get(nx, ny) == Tile::Fire {
                    self.grid.set(nx, ny, Tile::Ash);
                    *self.grid.fire_intensity_mut(nx, ny) = 0.0;
                    doused += 1;
                }
            }
        }
        doused > 0
    }

    pub(super) fn cmd_ward(&mut self, x: f32, y: f32, radius: f32) -> bool {
        self.cast_ward(x, y, radius)
    }

    pub(super) fn cmd_revive(&mut self, x: f32, y: f32) -> bool {
        self.revive_near(x, y)
    }

    pub(super) fn cmd_love(&mut self, x: f32, y: f32, radius: f32) -> bool {
        use crate::organism::organism::Sex;
        let r = if radius <= 0.0 {
            5.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let in_range: Vec<usize> = (0..self.organisms.len())
            .filter(|&i| {
                let o = &self.organisms[i];
                o.alive && o.age >= 700 && (o.x - x).det_hypot(o.y - y) <= r
            })
            .collect();
        let mut paired = 0;
        for &i in &in_range {
            if self.organisms[i].sex != Sex::Female || self.organisms[i].partner_id.is_some() {
                continue;
            }
            let woman = &self.organisms[i];
            let mut single = in_range.iter().filter(|&&j| {
                let o = &self.organisms[j];
                o.sex == Sex::Male
                    && o.partner_id.is_none()
                    && !crate::sim::people::lessons::close_kin(woman, o)
            });
            // Their own people first; someone from another tribe rather than nobody.
            let own = single
                .clone()
                .find(|&&j| self.organisms[j].lineage_id == woman.lineage_id);
            let Some(&j) = own.or_else(|| single.next()) else {
                continue;
            };
            let (a, b) = (self.organisms[i].id, self.organisms[j].id);
            self.organisms[i].partner_id = Some(b.to_string());
            self.organisms[j].partner_id = Some(a.to_string());
            paired += 1;
        }
        for &i in &in_range {
            let o = &mut self.organisms[i];
            // Ready for children now rather than after the usual wait.
            o.last_reproduced = 0;
            o.joy_ticks = o.joy_ticks.saturating_add(400).min(1_200);
            o.hope = (o.hope + 0.2).min(1.0);
            o.think("in love", self.tick_count);
        }
        if !in_range.is_empty() {
            let detail = if paired > 0 {
                format!("brought {paired} couples together")
            } else {
                format!("filled {} hearts with love", in_range.len())
            };
            push_event(&mut self.events, self.tick_count, "bless", "the gods", &detail);
        }
        if paired > 0 {
            self.report("paired", paired as u32, None);
        } else {
            let lone = (in_range.len() == 1).then(|| self.organisms[in_range[0]].name.clone());
            self.report_people("loved", in_range.len() as u32, lone.as_deref());
        }
        !in_range.is_empty()
    }

    pub(super) fn cmd_tame(&mut self, x: f32, y: f32, radius: f32) -> bool {
        let r = if radius <= 0.0 {
            6.0
        } else {
            radius.min(MAX_BRUSH_REACH)
        };
        let mut tamed = 0;
        for ai in 0..self.wildlife.animals().len() {
            let a = &self.wildlife.animals()[ai];
            if !a.alive
                || !matches!(a.kind, AnimalKind::Wolf | AnimalKind::Bear)
                || (a.x - x).det_hypot(a.y - y) > r
            {
                continue;
            }
            let (ax, ay) = (a.x, a.y);
            let owner = self
                .organisms
                .iter()
                .filter(|o| o.alive)
                .min_by(|p, q| {
                    (p.x - ax)
                        .det_hypot(p.y - ay)
                        .total_cmp(&(q.x - ax).det_hypot(q.y - ay))
                })
                .map(|o| o.id.to_string());
            let a = self.wildlife.animal_mut(ai);
            a.kind = AnimalKind::Dog;
            a.energy = 1.0;
            a.bonded_org = owner;
            if a.name.is_none() {
                a.name = Some(crate::organism::animal::pick_dog_name(&mut self.rng));
            }
            tamed += 1;
        }
        if tamed > 0 {
            let what = if tamed == 1 { "beast" } else { "beasts" };
            push_event(
                &mut self.events,
                self.tick_count,
                "bless",
                "the gods",
                &format!("tamed {tamed} wild {what} into loyal dogs"),
            );
        }
        self.report_people("tamed", tamed, None);
        tamed > 0
    }
}
