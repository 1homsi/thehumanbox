use super::*;

/// A shelter this solid takes no more packing.
const PACKED: f32 = 0.99;
/// How far an armful of wood is carried home.
const WOOD_HOME_REACH: i32 = 60;

impl Simulation {
    /// Adds `ticks` of packing to the shelter where they stand, and says how many it took to finish it.
    fn pack_shelter(&mut self, idx: usize, ticks: u32) -> u32 {
        let (cx, cy) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        if !matches!(
            self.grid.get(cx, cy),
            Tile::Grass | Tile::Food | Tile::Ash | Tile::Hut | Tile::Snow | Tile::Sand
        ) {
            return 0;
        }
        let prev_s = self.grid.structure_at(cx, cy);
        let has_masonry = self.organisms[idx].knowledge.discoveries().has(Hot::Masonry);
        let deposit = match (self.organisms[idx].carrying_type, has_masonry) {
            (2, true) => 0.0090,
            (2, false) => 0.0060,
            _ => 0.0035,
        };
        let packed = if ticks > 1 {
            ticks.min(((PACKED - prev_s) / deposit).ceil().max(0.0) as u32)
        } else {
            ticks
        };
        self.grid.add_structure(cx, cy, deposit * packed as f32);
        self.settlements.active_structure_tiles.insert((cx, cy));
        if prev_s < 0.35 && self.grid.structure_at(cx, cy) >= 0.35 {
            let name = self.organisms[idx].name.clone();
            push_event(
                &mut self.events,
                self.tick_count,
                "build",
                &name,
                "a crude shelter took shape",
            );
            if self.organisms[idx].discover("shelter") {
                push_event(
                    &mut self.events,
                    self.tick_count,
                    "build",
                    &name,
                    "understood shelter",
                );
            }
        }
        packed
    }

    /// A raced turn outlasts an armful, so its whole use happens here: carried home if home is in reach,
    /// then packed for as long as it would have lasted. Someone who `fled` stays where they ran to.
    pub(crate) fn use_up_armful(&mut self, idx: usize, fled: bool) {
        let o = &self.organisms[idx];
        let mut left = o.carrying;
        if left == 0 {
            return;
        }
        let home = (o.home_x as i32, o.home_y as i32);
        let from_home = |o: &Organism| (o.x as i32 - home.0).abs().max((o.y as i32 - home.1).abs());
        let away = from_home(o);
        if !fled && o.carrying_type != 2 && away > 2 && away < WOOD_HOME_REACH {
            left -= self.walk_within_call(idx, home, u64::from(left)) as u32;
        }
        let o = &self.organisms[idx];
        let solid = self.grid.structure_at(o.x as i32, o.y as i32) >= PACKED;
        let packed = self.pack_shelter(idx, left);
        let at_home = from_home(&self.organisms[idx]) <= 2;
        let o = &mut self.organisms[idx];
        if (solid && left > 0 || packed < left)
            && at_home
            && o.carrying_type != 2
            && self.grid.structure_at(o.x as i32, o.y as i32) >= PACKED
            && o.room_for(crate::organism::organism::Carried::Wood) > 0
        {
            o.inv_wood = o.inv_wood.saturating_add(1);
            o.think("stacking the woodpile", self.tick_count);
        }
        (o.carrying, o.carrying_type) = (0, 0);
    }

    /// Bodily upkeep and the environment: fire, carried goods, shelter, hunger and thirst, cold and heat, infection and its treatment.
    pub(super) fn org_vitals(&mut self, f: &mut OrgFrame<'_>) {
        let animal_spatial = f.animal_spatial;
        let decision_origin = f.decision_origin;
        let idx = f.idx;
        let new_thought = std::mem::take(&mut f.new_thought);
        let night = f.night;
        let spatial = f.spatial;
        let spatial_buf = &mut *f.spatial_buf;
        let dormant = f.dormant;

        let (cx, cy) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
        let current_tile = self.grid.get(cx, cy);

        if current_tile == Tile::Fire {
            let fire_dmg = 0.08 * (1.5 - self.organisms[idx].traits.resilience);
            let fire_dmg = if night { fire_dmg * 0.5 } else { fire_dmg };
            if night {
                self.organisms[idx].health = (self.organisms[idx].health + 0.0005).min(1.0);
            }
            self.organisms[idx].health = (self.organisms[idx].health - fire_dmg).max(0.0);
            self.organisms[idx].mark_harm(crate::organism::organism::Harm::Fire, self.tick_count);
            self.grid.add_hazard(cx, cy, 0.025);
            let ms = self.organisms[idx].traits.memory_strength;
            Organism::remember(&mut self.organisms[idx].danger_memory, cx, cy, 0.8, ms);
            self.organisms[idx].think("heat dangerous", self.tick_count);
            self.broadcast_discovery(idx, cx, cy, "danger", 12, spatial);
            if self.rng.random::<f32>() < 0.15 * (1.0 - self.organisms[idx].traits.resilience) {
                let sickness = &mut self.organisms[idx].sickness;
                sickness.set_infection((sickness.infection() + 0.02).min(1.0));
            }
        }

        if !dormant {
            verify_local_resource_memory(&mut self.organisms[idx], &self.grid, cx, cy);
            verify_local_danger_memory(
                &mut self.organisms[idx],
                &self.grid,
                self.wildlife.animals(),
                animal_spatial,
                spatial_buf,
                cx,
                cy,
            );
        }

        if self.organisms[idx].carrying > 0 {
            let spent = self.organisms[idx].carrying.min(f.dt.min(255) as u32);
            self.organisms[idx].carrying -= spent;
            if self.organisms[idx].carrying == 0 {
                self.organisms[idx].carrying_type = 0;
            }
        }

        // A home shelter already as solid as it gets takes no more wood: the
        // armful goes on the woodpile. Without this, people stood at home
        // 'packing' a finished shelter for most of a day.
        if self.organisms[idx].carrying > 0
            && self.organisms[idx].carrying_type != 2
            && self.grid.structure_at(cx, cy) >= PACKED
            && (cx - self.organisms[idx].home_x as i32).abs() <= 2
            && (cy - self.organisms[idx].home_y as i32).abs() <= 2
        {
            let o = &mut self.organisms[idx];
            let (load, kind) = (o.carrying, o.carrying_type);
            o.carrying = 0;
            o.carrying_type = 0;
            if o.room_for(crate::organism::organism::Carried::Wood) > 0 {
                o.inv_wood = o.inv_wood.saturating_add(1);
                o.think("stacking the woodpile", self.tick_count);
            } else {
                // No room to stack it: they keep holding the armful rather than drop it.
                o.carrying = load;
                o.carrying_type = kind;
            }
        }

        if self.organisms[idx].carrying > 0 {
            self.pack_shelter(idx, 1);
        }

        let shelter_strength = if dormant {
            0.0
        } else {
            shelter_strength(&self.grid, cx, cy)
        };
        let rng = &mut self.rng;
        shelter_comfort(&mut self.organisms[idx], shelter_strength, || rng.random::<f32>());

        if decision_origin.starts_with("boat_") {
            if let Some(thought) = new_thought {
                self.organisms[idx].think(&thought, self.tick_count);
            }
        }

        if self.organisms[idx].energy < 0.28
            && self.season() == "scarcity"
            && super::due(self.tick_count, f.dt, 15, idx as u64)
        {
            self.ask_for_winter_meal(idx, spatial, spatial_buf);
        }

        if !dormant {
            let climate = self.climate(night);
            drain_and_eat(
                &mut self.organisms[idx],
                water_near(&self.grid, cx, cy),
                &climate,
                shelter_strength,
            );
            self.apply_water_fatigue(idx, cx, cy);
            weather_and_sickness(
                &mut self.organisms[idx],
                &self.grid,
                &climate,
                cx,
                cy,
                shelter_strength,
            );
        }

        // One gift per 7 ticks. A long step is a single visit to this function,
        // so it hands out every gift the skipped ticks would have.
        let shares = if f.dt <= super::TOWN_STEP {
            u64::from(super::due(self.tick_count, f.dt, 7, idx as u64))
        } else {
            crate::sim::pace::town_lod::openings(self.tick_count, f.dt, 7, idx as u64)
        };
        if self.organisms[idx].inv_water >= 2 && shares > 0 {
            let (sx, sy) = (self.organisms[idx].x, self.organisms[idx].y);
            let lid = self.organisms[idx].lineage_id;
            ordered_nearby_filtered(&self.organisms, spatial, sx, sy, 3, spatial_buf, |i, o| {
                i != idx
                    && o.alive
                    && o.hydration < 0.30
                    && (o.x - sx).abs() + (o.y - sy).abs() < 2.5
                    && o.lineage_id == lid
            });
            for _ in 0..shares {
                if self.organisms[idx].inv_water < 2 {
                    break;
                }
                let recipient = spatial_buf
                    .iter()
                    .copied()
                    .filter(|&i| self.organisms[i].alive && self.organisms[i].hydration < 0.30)
                    .min_by(|a, b| {
                        self.organisms[*a]
                            .hydration
                            .partial_cmp(&self.organisms[*b].hydration)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                let Some(ri) = recipient else { break };
                self.organisms[idx].inv_water -= 1;
                self.organisms[ri].hydration = (self.organisms[ri].hydration + 0.22).min(1.0);
                let recipient_id = self.organisms[ri].id;
                let donor_id = self.organisms[idx].id;
                self.organisms[idx].think("sharing water", self.tick_count);
                self.organisms[ri].think("watered by kin", self.tick_count);
                let cur = self.organisms[idx]
                    .org_trust
                    .get(recipient_id.as_str())
                    .copied()
                    .unwrap_or(0.0);
                self.organisms[idx]
                    .org_trust
                    .insert(recipient_id.to_string(), (cur + 0.03).min(1.0));
                let r_cur = self.organisms[ri]
                    .org_trust
                    .get(donor_id.as_str())
                    .copied()
                    .unwrap_or(0.0);
                self.organisms[ri]
                    .org_trust
                    .insert(donor_id.to_string(), (r_cur + 0.10).min(1.0));
                self.organisms[ri].comfort = (self.organisms[ri].comfort + 0.03).min(1.0);
                self.history.gifts_total += 1;
            }
        }

        if night && crate::sim::pace::town_lod::due(self.tick_count, f.dt, 17, idx as u64) {
            let (sx, sy) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            if safe_campfire(&self.grid, sx, sy, 2) {
                let (fx, fy) = (self.organisms[idx].x, self.organisms[idx].y);
                let lid = &self.organisms[idx].lineage_id;
                ordered_nearby_filtered(&self.organisms, spatial, fx, fy, 4, spatial_buf, |i, o| {
                    i != idx
                        && o.alive
                        && o.age < 1800
                        && (o.x - fx).abs() + (o.y - fy).abs() < 3.5
                        && o.lineage_id == *lid
                        && safe_campfire(&self.grid, o.x as i32, o.y as i32, 2)
                });
                let listener = spatial_buf
                    .iter()
                    .map(|&i| (i, &self.organisms[i]))
                    .min_by_key(|(_, o)| o.age)
                    .map(|(i, _)| i);
                if let Some(li) = listener {
                    let ms = self.organisms[li].traits.memory_strength;
                    let food_hints: Vec<((i32, i32), f32)> = self.organisms[idx]
                        .food_memory
                        .iter()
                        .filter(|(_, &v)| v > 0.5)
                        .take(2)
                        .map(|(&k, &v)| (k, v))
                        .collect();
                    let water_hints: Vec<((i32, i32), f32)> = self.organisms[idx]
                        .water_memory
                        .iter()
                        .filter(|(_, &v)| v > 0.5)
                        .take(2)
                        .map(|(&k, &v)| (k, v))
                        .collect();
                    for ((x, y), v) in food_hints {
                        Organism::remember(&mut self.organisms[li].food_memory, x, y, v * 0.3, ms);
                    }
                    for ((x, y), v) in water_hints {
                        Organism::remember(&mut self.organisms[li].water_memory, x, y, v * 0.3, ms);
                    }
                    self.organisms[li].think("listening by the fire", self.tick_count);

                    let story_source = self.organisms[idx]
                        .memories
                        .pick_for_reflection(Some(true))
                        .map(|m| (m.kind, m.text.clone(), m.emotion));
                    if let Some((kind, text, emotion)) = story_source {
                        let teller_name = self.organisms[idx].name.clone();
                        let listener_o = &mut self.organisms[li];
                        let lower = text.trim_end_matches('.').to_lowercase();
                        let retold = format!("{} told me — {}", teller_name, lower);
                        use crate::organism::memory::{MemoryEntry, MemoryKind};
                        let listener_kind = match kind {
                            MemoryKind::Core => MemoryKind::Fact,
                            MemoryKind::Bond => MemoryKind::Episode,
                            other => other,
                        };
                        let entry = MemoryEntry::new(listener_kind, retold, self.tick_count)
                            .with_salience(0.55)
                            .with_emotion(emotion.clamp(-2, 2));
                        listener_o.memories.insert(entry);
                        listener_o.comfort = (listener_o.comfort + 0.01).min(1.0);
                        listener_o.knowledge.practise_reading(0.0015, 1.0);
                    }
                }
            }
        }

        if self.organisms[idx].energy > 0.75
            && crate::sim::pace::town_lod::due(self.tick_count, f.dt, 5, idx as u64)
        {
            let (sx, sy) = (self.organisms[idx].x, self.organisms[idx].y);
            let lid = &self.organisms[idx].lineage_id;
            ordered_nearby_filtered(&self.organisms, spatial, sx, sy, 3, spatial_buf, |i, o| {
                i != idx
                    && o.alive
                    && o.energy < 0.30
                    && o.inv_food == 0
                    && o.tools.get("winter_provisions").copied().unwrap_or_default() == 0
                    && (o.x - sx).abs() + (o.y - sy).abs() < 2.5
                    && (o.lineage_id == *lid
                        || crate::sim::people::lessons::close_kin(&self.organisms[idx], o))
            });
            let recipient = spatial_buf
                .iter()
                .map(|&i| (i, &self.organisms[i]))
                .min_by(|a, b| {
                    a.1.energy
                        .partial_cmp(&b.1.energy)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|(i, _)| i);
            if let Some(ri) = recipient {
                // Use one spare meal before splitting a serving. A shared
                // serving costs exactly what reaches the other person.
                let donor = &mut self.organisms[idx];
                let portion = if donor.inv_food >= 3 {
                    donor.inv_food -= 1;
                    0.30
                } else {
                    donor.energy -= 0.16;
                    0.16
                };
                donor.last_fed_kin = self.tick_count;
                self.organisms[ri].energy += portion;
                let recipient_id = self.organisms[ri].id;
                let donor_id = self.organisms[idx].id;
                let donor_name = self.organisms[idx].name.clone();
                self.organisms[idx].think("sharing food", self.tick_count);
                self.organisms[ri].think("fed by kin", self.tick_count);
                let cur = self.organisms[idx]
                    .org_trust
                    .get(recipient_id.as_str())
                    .copied()
                    .unwrap_or(0.0);
                self.organisms[idx]
                    .org_trust
                    .insert(recipient_id.to_string(), (cur + 0.04).min(1.0));
                let r_cur = self.organisms[ri]
                    .org_trust
                    .get(donor_id.as_str())
                    .copied()
                    .unwrap_or(0.0);
                self.organisms[ri]
                    .org_trust
                    .insert(donor_id.to_string(), (r_cur + 0.12).min(1.0));
                self.organisms[ri].comfort = (self.organisms[ri].comfort + 0.04).min(1.0);
                self.organisms[ri].joy_ticks = (self.organisms[ri].joy_ticks + 30).min(1200);
                self.organisms[idx].joy_ticks = (self.organisms[idx].joy_ticks + 15).min(1200);
                self.history.gifts_total += 1;
                if self.rng.random::<f32>() < 0.10 {
                    push_event(
                        &mut self.events,
                        self.tick_count,
                        "gift",
                        &donor_name,
                        "shared food with starving kin",
                    );
                }
            }
        }

        if self.organisms[idx].knowledge.discoveries().has(Hot::Trap) {
            let (cx2, cy2) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            let food_trail = self.grid.detect_trail(cx2, cy2, TrailKind::Food, 3);
            if food_trail > 0.45
                && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(0.0025, f.dt)
            {
                self.organisms[idx].energy = (self.organisms[idx].energy + 0.14).min(1.0);
                self.organisms[idx].think("trap caught something", self.tick_count);
                let name = self.organisms[idx].name.clone();
                push_event(&mut self.events, self.tick_count, "hunt", &name, "trap catch");
            }
        }

        if !dormant {
            ritual_comfort(&mut self.organisms[idx], &self.grid, night);
        }

        {
            use crate::world::tiles::Biome;
            let biome = self
                .grid
                .biome_at(self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            let pathogen_rate = match biome {
                Biome::Wetland => 0.00050,
                Biome::Volcanic => 0.00020,
                _ => 0.00012,
            };
            if self.organisms[idx].sickness.infection() < 0.05
                && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(pathogen_rate, f.dt)
            {
                let o = &mut self.organisms[idx];
                o.sickness.set_infection(0.35 * (1.0 - o.traits.resilience * 0.4));
            }
        }

        if !dormant && self.organisms[idx].sickness.infection() < 0.8 {
            let (sx, sy) = (self.organisms[idx].x, self.organisms[idx].y);
            spatial.query_into(sx as i32, sy as i32, 2, spatial_buf);
            let organisms = &self.organisms;
            let caught = caught_infection(&organisms[idx], idx, self.tick_count, spatial_buf, |i| {
                let o = &organisms[i];
                (o.x, o.y, o.sickness.infection(), o.alive)
            });
            if set_infection(&mut self.organisms[idx], caught) {
                self.history.sickness_events += 1;
            }
        }

        f.current_tile = current_tile;
        f.resilience = self.organisms[idx].traits.resilience;
    }

    pub(super) fn climate(&self, night: bool) -> Climate {
        let (heat_thirst, heat_tire) = if self.nature.weather().heat_active(self.tick_count) {
            (1.6, 1.25)
        } else {
            (1.0, 1.0)
        };
        Climate {
            night,
            heat_thirst,
            heat_tire,
            hunger: self.divine.goals.difficulty.hunger_mult(),
            season_temp: self.season_temperature_now(),
            tick: self.tick_count,
        }
    }
}

#[derive(Clone, Copy)]
pub(super) struct Climate {
    pub(super) night: bool,
    heat_thirst: f32,
    heat_tire: f32,
    hunger: f32,
    season_temp: f32,
    tick: u64,
}

impl Climate {
    pub(super) fn at(self, tick: u64) -> Self {
        Climate { tick, ..self }
    }
}

pub(super) fn shelter_strength(grid: &WorldGrid, cx: i32, cy: i32) -> f32 {
    // Use the best cover in reach. A hearth beside a house must never
    // displace its roof just because the hearth is farther west.
    let mut s = 0.0f32;
    for ddx in -3i32..=3 {
        for ddy in -3i32..=3 {
            let nx = cx + ddx;
            let ny = cy + ddy;
            let t = grid.get(nx, ny);
            s = match t {
                Tile::Campfire => s.max(0.55),
                Tile::Hut => s.max(0.90),
                Tile::Fire => continue,
                _ => s,
            };
            let st = grid.structure_at(nx, ny);
            if st >= 0.35 {
                s = s.max(st);
                if s >= 1.0 {
                    return 1.0;
                }
            }
        }
    }
    s
}

pub(super) fn shelter_comfort(o: &mut Organism, shelter: f32, roll: impl FnOnce() -> f32) {
    if shelter <= 0.0 {
        return;
    }
    o.energy = (o.energy + (0.0008 + shelter * 0.0022)).min(1.0);
    o.health = (o.health + (0.0006 + shelter * 0.0010)).min(1.0);
    if o.sickness.infection() > 0.01 {
        let inf_mult = 0.992 - shelter * 0.006;
        o.sickness.fade(inf_mult.max(0.980));
    }
    if o.fear_level > 0.0 {
        o.fear_level = (o.fear_level - shelter * 0.008).max(0.0);
    }
    if o.grief_ticks > 0 && roll() < shelter * 0.12 {
        o.grief_ticks = o.grief_ticks.saturating_sub(3);
    }
}

fn drain_mult(shelter: f32) -> f32 {
    if shelter > 0.0 {
        (1.0 - shelter * 0.35).max(0.65)
    } else {
        1.0
    }
}

pub(super) fn water_near(grid: &WorldGrid, cx: i32, cy: i32) -> bool {
    (-4i32..=4).any(|ddx| (-4i32..=4).any(|ddy| grid.get(cx + ddx, cy + ddy) == Tile::Water))
}

pub(super) fn drain_and_eat(o: &mut Organism, water_near: bool, climate: &Climate, shelter: f32) {
    let hydration_mult = if water_near { 0.5 } else { 1.0 };
    o.energy = (o.energy - 0.0022 * drain_mult(shelter) * climate.heat_tire * climate.hunger).max(0.0);
    o.hydration = (o.hydration - 0.0014 * hydration_mult * climate.heat_thirst).max(0.0);
    let (used_food_reserve, _) = use_needed_reserves(o, climate.tick);
    if used_food_reserve {
        o.think("eating stored food", climate.tick);
    }
}

/// A dry coat reduces only the cold component of energy loss. It supplies
/// neither calories nor protection against heat or dehydration.
fn thermal_stress(o: &Organism, temp: f32) -> f32 {
    if temp < 10.0 {
        let cold = (10.0 - temp) / 40.0;
        if o.water_ticks == 0 && o.has_tool(crate::sim::actions::crafting::clothing::COAT) {
            cold * 0.65
        } else {
            cold
        }
    } else {
        ((temp - 30.0) / 70.0).max(0.)
    }
}

pub(super) fn weather_and_sickness(
    o: &mut Organism,
    grid: &WorldGrid,
    climate: &Climate,
    cx: i32,
    cy: i32,
    shelter: f32,
) {
    if climate.night {
        let night_base = if o.knowledge.discoveries().has(Hot::Torch) {
            0.0002
        } else {
            0.0005
        };
        o.energy = (o.energy - night_base * drain_mult(shelter)).max(0.0);
    }
    let temp = grid.temp_at(cx, cy) + climate.season_temp;
    if !(10.0..=30.0).contains(&temp) {
        let stress = thermal_stress(o, temp);
        let drain = stress * 0.003 * (1.1 - o.traits.resilience * 0.2) * (1.0 - shelter * 0.60);
        o.energy = (o.energy - drain).max(0.0);
        if temp > 40.0 {
            o.hydration = (o.hydration - drain * 0.5).max(0.0);
        }
    }
    let inf = o.sickness.infection();
    if inf > 0.01 {
        o.energy = (o.energy - 0.001 * inf).max(0.0);
        if inf > 0.6 {
            o.health = (o.health - 0.001 * (inf - 0.6)).max(0.0);
            o.mark_harm(crate::organism::organism::Harm::Sickness, climate.tick);
        }
        if inf > 0.25
            && matches!(
                o.thought.as_str(),
                "exploring" | "observing" | "satisfied" | "on path"
            )
        {
            o.think("feeling weak", climate.tick);
        }
    }
    if o.sickness.infection() > 0.01 {
        let d = o.knowledge.discoveries();
        let med_mult = if d.has(Hot::Antibiotics) {
            0.970
        } else if d.has(Hot::Alchemy) {
            0.982
        } else if d.has(Hot::Medicine) || d.has(Hot::MedicineLore) {
            0.988
        } else if d.has(Hot::Poultice) || d.has(Hot::Herbalism) {
            0.992
        } else {
            0.997
        };
        o.sickness.fade(med_mult);
    }
}

pub(super) fn ritual_comfort(o: &mut Organism, grid: &WorldGrid, night: bool) {
    if !night || !o.knowledge.discoveries().has(Hot::Ritual) {
        return;
    }
    let (cx, cy) = (o.x as i32, o.y as i32);
    ritual_warmth(o, campfire_near(grid, cx, cy));
}

pub(super) fn campfire_near(grid: &WorldGrid, cx: i32, cy: i32) -> bool {
    safe_campfire(grid, cx, cy, 3)
}

fn safe_campfire(grid: &WorldGrid, cx: i32, cy: i32, radius: i32) -> bool {
    let mut found = false;
    for x in cx - radius..=cx + radius {
        for y in cy - radius..=cy + radius {
            match grid.get(x, y) {
                Tile::Fire => return false,
                Tile::Campfire => found = true,
                _ => {}
            }
        }
    }
    found
}

pub(super) fn ritual_warmth(o: &mut Organism, near_fire: bool) {
    if near_fire {
        o.comfort = (o.comfort + 0.003).min(1.0);
        o.loneliness = (o.loneliness - 0.005).max(0.0);
    }
}

pub(super) fn caught_infection(
    o: &Organism,
    idx: usize,
    tick: u64,
    candidates: &[usize],
    neighbour: impl Fn(usize) -> (f32, f32, f32, bool),
) -> f32 {
    let (sx, sy) = (o.x, o.y);
    let res = o.traits.resilience;
    let exposure = if o.washed.is_some_and(|(start, end)| (start..end).contains(&tick)) {
        0.75
    } else {
        1.0
    };
    let mut infection = o.sickness.infection();
    for &i in candidates {
        if i == idx {
            continue;
        }
        let (x, y, other_inf, alive) = neighbour(i);
        if !(alive && other_inf >= 0.15 && (x - sx).abs() + (y - sy).abs() <= 2.0) {
            continue;
        }
        infection = (infection + 0.015 * other_inf * (1.0 - res * 0.8) * exposure).min(1.0);
    }
    infection
}

pub(super) fn set_infection(o: &mut Organism, infection: f32) -> bool {
    let fell_sick = o.sickness.infection() < 0.15 && infection >= 0.15;
    o.sickness.set_infection(infection);
    fell_sick
}

#[allow(clippy::too_many_arguments)]
pub(super) fn upkeep_chunk(
    o: &mut Organism,
    ticks: u64,
    tick: u64,
    shelter: f32,
    water_near: bool,
    on_fire: bool,
    ritual_fire: bool,
    climate: &Climate,
    grid: &WorldGrid,
    cx: i32,
    cy: i32,
    roll: f32,
) {
    let k = ticks as f32;
    if shelter > 0.0 {
        o.energy = (o.energy + k * (0.0008 + shelter * 0.0022)).min(1.0);
        o.health = (o.health + k * (0.0006 + shelter * 0.0010)).min(1.0);
        if o.fear_level > 0.0 {
            o.fear_level = (o.fear_level - k * shelter * 0.008).max(0.0);
        }
        if o.grief_ticks > 0 {
            let eased = k * shelter * 0.12;
            let times = eased as u32 + u32::from(roll < eased.fract());
            o.grief_ticks = o.grief_ticks.saturating_sub(3 * times);
        }
    }
    let hydration_mult = if water_near { 0.5 } else { 1.0 };
    o.energy = (o.energy - k * 0.0022 * drain_mult(shelter) * climate.heat_tire * climate.hunger).max(0.0);
    o.hydration = (o.hydration - k * 0.0014 * hydration_mult * climate.heat_thirst).max(0.0);
    let mut drinks = ticks.div_ceil(8);
    while o.inv_water > 0 && (o.hydration < 0.24 || (o.hydration < 0.55 && drinks > 0)) {
        o.inv_water -= 1;
        o.hydration = (o.hydration + 0.18).min(1.0);
        drinks = drinks.saturating_sub(1);
    }
    let mut meals = ticks.div_ceil(6);
    let mut ate = false;
    while o.energy < 0.28 || (o.energy < 0.45 && meals > 0) {
        if o.inv_food > 0 {
            o.inv_food -= 1;
        } else {
            let stored = o.tools.get("winter_provisions").copied().unwrap_or(0);
            match stored {
                0 => break,
                1 => {
                    o.tools.remove("winter_provisions");
                }
                _ => {
                    o.tools.insert("winter_provisions".into(), stored - 1);
                }
            }
        }
        o.energy = (o.energy + 0.30).min(1.0);
        meals = meals.saturating_sub(1);
        ate = true;
    }
    if ate {
        o.think("eating stored food", tick);
    }
    if climate.night {
        let night_base = if o.knowledge.discoveries().has(Hot::Torch) {
            0.0002
        } else {
            0.0005
        };
        o.energy = (o.energy - k * night_base * drain_mult(shelter)).max(0.0);
    }
    let temp = grid.temp_at(cx, cy) + climate.season_temp;
    if !(10.0..=30.0).contains(&temp) {
        let stress = thermal_stress(o, temp);
        let drain = k * stress * 0.003 * (1.1 - o.traits.resilience * 0.2) * (1.0 - shelter * 0.60);
        o.energy = (o.energy - drain).max(0.0);
        if temp > 40.0 {
            o.hydration = (o.hydration - drain * 0.5).max(0.0);
        }
    }
    let inf = o.sickness.infection();
    if inf > 0.01 {
        let d = o.knowledge.discoveries();
        let med_mult = if d.has(Hot::Antibiotics) {
            0.970
        } else if d.has(Hot::Alchemy) {
            0.982
        } else if d.has(Hot::Medicine) || d.has(Hot::MedicineLore) {
            0.988
        } else if d.has(Hot::Poultice) || d.has(Hot::Herbalism) {
            0.992
        } else {
            0.997
        };
        let sheltered = (0.992 - shelter * 0.006).max(0.980);
        let (mut level, mut tired, mut hurt) = (inf, 0.0f32, 0.0f32);
        for _ in 0..ticks {
            if shelter > 0.0 && level > 0.01 {
                level *= sheltered;
            }
            if level > 0.01 {
                tired += 0.001 * level;
                if level > 0.6 {
                    hurt += 0.001 * (level - 0.6);
                }
                level *= med_mult;
            }
        }
        o.energy = (o.energy - tired).max(0.0);
        if hurt > 0.0 {
            o.health = (o.health - hurt).max(0.0);
            o.mark_harm(crate::organism::organism::Harm::Sickness, tick);
        }
        if inf > 0.25
            && matches!(
                o.thought.as_str(),
                "exploring" | "observing" | "satisfied" | "on path"
            )
        {
            o.think("feeling weak", tick);
        }
        o.sickness.set_infection(level.max(0.0));
    }
    if ritual_fire {
        o.comfort = (o.comfort + k * 0.003).min(1.0);
        o.loneliness = (o.loneliness - k * 0.005).max(0.0);
    }
    let senescence_start = if o.max_age > 0 {
        (o.max_age as f32 * 0.65) as u32
    } else {
        u32::MAX
    };
    if o.energy > 0.6 && o.hydration > 0.6 && !on_fire && o.sickness.infection() < 0.3 {
        let regen = if o.age < senescence_start { 0.001 } else { 0.0003 };
        o.health = (o.health + k * regen).min(1.0);
    }
    if o.max_age > 0 && o.age > senescence_start {
        let decline =
            ((o.age - senescence_start) as f32 / (o.max_age - senescence_start).max(1) as f32).min(1.0);
        o.energy = (o.energy - k * 0.001 * decline).max(0.0);
    }
    let age0 = o.age;
    o.age = age0.saturating_add(ticks as u32);
    let fade = memory_fade_ticks();
    if o.age / fade != age0 / fade {
        o.decay_memory_over(tick, fade / 100);
    }
    let first = (tick + 1).saturating_sub(ticks);
    let nursed = o.nursing_until.saturating_sub(first).min(ticks) as f32;
    if nursed > 0.0 {
        if o.energy < 0.85 {
            o.energy = (o.energy + nursed * 0.012).min(0.862);
        }
        if o.hydration < 0.85 {
            o.hydration = (o.hydration + nursed * 0.010).min(0.86);
        }
    }
}

/// Advance a calm body by `dt` ticks in closed form.
///
/// The per-tick upkeep is a constant drain plus a constant rest, so long as the
/// body stays well fed and nothing discrete happens (no meal, no drink, no
/// fever, no fire, no birth-nursing). Returns false, having changed nothing,
/// when that does not hold and the caller should replay the ticks.
#[allow(clippy::too_many_arguments)]
pub(super) fn integrate_closed(
    o: &mut Organism,
    dt: u64,
    tick: u64,
    shelter: f32,
    water_near: bool,
    on_fire: bool,
    ritual_fire: bool,
    climate: &Climate,
    grid: &WorldGrid,
    cx: i32,
    cy: i32,
) -> bool {
    if dt <= 1 || on_fire || o.sickness.infection() > 0.01 {
        return false;
    }
    if shelter > 0.0 && o.grief_ticks > 0 {
        return false;
    }
    if o.nursing_until > tick.saturating_sub(dt) {
        return false;
    }
    if o.max_age > 0 {
        let sen = (o.max_age as f32 * 0.65) as u32;
        if o.age > sen || o.age.saturating_add(dt as u32) > sen {
            return false;
        }
    }
    let (rate, h_rate) = passive_rates(o, shelter, water_near, climate, grid, cx, cy);
    // Health comes back by the same amount every tick while the body stays well
    // fed. That rest does not feed energy, so the two ends of a straight drain
    // are the whole span. A tick that would eat, drink, or hit a clamp leaves
    // the closed form.
    let regen = 0.001;
    let dt_f = dt as f32;
    let (e0, h0) = (o.energy, o.hydration);
    let e_lo = (e0 + rate).min(e0 + dt_f * rate);
    let e_hi = (e0 + rate).max(e0 + dt_f * rate);
    let h_lo = (h0 + h_rate).min(h0 + dt_f * h_rate);
    let h_hi = (h0 + h_rate).max(h0 + dt_f * h_rate);
    // Shelter is applied before the drain and clamps at full. A net rate that
    // stays under 1 can still have clipped that recovery, so the straight
    // line would not match replaying the ticks.
    let shelter_gain = if shelter > 0.0 {
        0.0008 + shelter * 0.0022
    } else {
        0.0
    };
    let before_drain = if rate >= 0.0 {
        e0 + (dt_f - 1.0) * rate + shelter_gain
    } else {
        e0 + shelter_gain
    };
    if e_lo <= 0.6 || e_hi > 1.0 || h_lo <= 0.6 || h_hi > 1.0 || before_drain > 1.0 {
        return false;
    }
    let shelter_health = if shelter > 0.0 {
        0.0006 + shelter * 0.0010
    } else {
        0.0
    };
    o.energy = e0 + rate * dt_f;
    o.hydration = h0 + h_rate * dt_f;
    o.health = (o.health + (shelter_health + regen) * dt_f).min(1.0);
    if shelter > 0.0 && o.fear_level > 0.0 {
        o.fear_level = (o.fear_level - shelter * 0.008 * dt_f).max(0.0);
    }
    if ritual_fire {
        o.comfort = (o.comfort + 0.003 * dt_f).min(1.0);
        o.loneliness = (o.loneliness - 0.005 * dt_f).max(0.0);
    }
    let age0 = o.age;
    o.age = age0.saturating_add(dt as u32);
    let fade = memory_fade_ticks();
    let mut due = if age0.is_multiple_of(fade) {
        age0.saturating_add(fade)
    } else {
        (age0 / fade + 1).saturating_mul(fade)
    };
    while due <= o.age && due > age0 {
        let k = u64::from(due - age0);
        o.decay_memory_over(tick.saturating_sub(dt).saturating_add(k), fade / 100);
        due = due.saturating_add(fade);
    }
    true
}

fn memory_fade_ticks() -> u32 {
    if crate::sim::beat::racing() {
        crate::sim::cosmos::DAY_LENGTH as u32
    } else {
        100
    }
}

/// Energy and hydration change of one upkeep tick, before the meal and before
/// the rest that follows it. Positive is a gain.
fn passive_rates(
    o: &Organism,
    shelter: f32,
    water_near: bool,
    climate: &Climate,
    grid: &WorldGrid,
    cx: i32,
    cy: i32,
) -> (f32, f32) {
    let mult = drain_mult(shelter);
    let mut energy = -0.0022 * mult * climate.heat_tire * climate.hunger;
    let hydration_mult = if water_near { 0.5 } else { 1.0 };
    let mut hydration = -0.0014 * hydration_mult * climate.heat_thirst;
    if shelter > 0.0 {
        energy += 0.0008 + shelter * 0.0022;
    }
    if climate.night {
        let night_base = if o.knowledge.discoveries().has(Hot::Torch) {
            0.0002
        } else {
            0.0005
        };
        energy -= night_base * mult;
    }
    let temp = grid.temp_at(cx, cy) + climate.season_temp;
    if !(10.0..=30.0).contains(&temp) {
        let stress = thermal_stress(o, temp);
        let drain = stress * 0.003 * (1.1 - o.traits.resilience * 0.2) * (1.0 - shelter * 0.60);
        energy -= drain;
        if temp > 40.0 {
            hydration -= drain * 0.5;
        }
    }
    (energy, hydration)
}

#[cfg(test)]
mod closed_form {
    use super::*;
    use crate::organism::traits::Traits;

    #[test]
    fn winter_cover_is_independent_of_hearth_direction_and_does_not_stack() {
        let mut grid = WorldGrid::new(1);
        for x in 37..=43 {
            for y in 37..=43 {
                grid.set(x, y, Tile::Grass);
                *grid.structure_at_mut(x, y) = 0.;
            }
        }
        let after_night = |cover| {
            let mut o = Organism::new(
                "winter",
                "Winter".into(),
                40.,
                40.,
                1,
                String::new(),
                "clan",
                20000,
                Traits::default(),
            );
            o.age = 2000;
            o.energy = 0.7;
            o.hydration = 0.9;
            let climate = Climate {
                night: true,
                heat_thirst: 1.,
                heat_tire: 1.,
                hunger: 1.,
                season_temp: -45.,
                tick: 8000,
            };
            for _ in 0..32 {
                shelter_comfort(&mut o, cover, || 0.5);
                drain_and_eat(&mut o, false, &climate, cover);
                weather_and_sickness(&mut o, &grid, &climate, 40, 40, cover);
            }
            o.energy
        };
        assert!(after_night(0.90) > after_night(0.55));
        assert_eq!(shelter_strength(&grid, 40, 40), 0.);
        for side in [-1, 1] {
            grid.set(40 + side, 40, Tile::Campfire);
            assert_eq!(shelter_strength(&grid, 40, 40), 0.55);
            grid.set(40 - side, 40, Tile::Hut);
            assert_eq!(shelter_strength(&grid, 40, 40), 0.90);
            grid.set(40 + side, 40, Tile::Grass);
            grid.set(40 - side, 40, Tile::Grass);
        }
        grid.set(39, 40, Tile::Campfire);
        grid.add_structure(41, 40, 0.95);
        assert_eq!(shelter_strength(&grid, 40, 40), 0.95);
        grid.set(41, 40, Tile::Fire);
        assert_eq!(shelter_strength(&grid, 40, 40), 0.55);
    }

    #[test]
    fn fireside_stories_and_rituals_pause_when_wildfire_reaches_the_circle() {
        let mut grid = WorldGrid::new(1);
        for x in 37..=43 {
            for y in 37..=43 {
                grid.set(x, y, Tile::Grass);
            }
        }
        grid.set(38, 40, Tile::Fire);
        assert!(!safe_campfire(&grid, 40, 40, 2));
        grid.set(38, 40, Tile::Campfire);
        assert!(safe_campfire(&grid, 40, 40, 2));
        assert!(!safe_campfire(&grid, 41, 40, 2));
        assert!(campfire_near(&grid, 40, 40));
        grid.set(42, 40, Tile::Fire);
        assert!(!safe_campfire(&grid, 40, 40, 2));
        assert!(!campfire_near(&grid, 40, 40));
    }

    #[test]
    fn a_dry_coat_reduces_cold_loss_at_every_speed() {
        use crate::sim::actions::crafting::clothing::COAT;
        let grid = WorldGrid::new(1);
        let body = || {
            let mut o = Organism::new(
                "coat",
                "Coat".into(),
                40.,
                40.,
                1,
                String::new(),
                "clan",
                20000,
                Traits::default(),
            );
            o.energy = 0.95;
            o.hydration = 0.95;
            o.health = 0.9;
            o.age = 2000;
            o
        };
        let climate = Climate {
            night: false,
            heat_tire: 1.,
            heat_thirst: 1.,
            hunger: 1.,
            season_temp: -10. - grid.temp_at(40, 40),
            tick: 8000,
        };
        let (mut bare, mut slow, mut chunk, mut fast) = (body(), body(), body(), body());
        for o in [&mut slow, &mut chunk, &mut fast] {
            o.give_tool(COAT);
        }
        assert_eq!(thermal_stress(&bare, 45.), thermal_stress(&slow, 45.));
        slow.water_ticks = 1;
        assert_eq!(thermal_stress(&bare, -10.), thermal_stress(&slow, -10.));
        slow.water_ticks = 0;
        for o in [&mut bare, &mut slow] {
            for tick in 7993..=8000 {
                let step = climate.at(tick);
                drain_and_eat(o, false, &step, 0.);
                weather_and_sickness(o, &grid, &step, 40, 40, 0.);
            }
        }
        upkeep_chunk(
            &mut chunk, 8, 8000, 0., false, false, false, &climate, &grid, 40, 40, 0.5,
        );
        assert!(integrate_closed(
            &mut fast, 8, 8000, 0., false, false, false, &climate, &grid, 40, 40
        ));
        assert!(bare.energy < slow.energy && slow.energy < 0.95);
        assert!((chunk.energy - slow.energy).abs() < 1e-5);
        assert!((fast.energy - slow.energy).abs() < 1e-5);
    }

    #[test]
    fn a_hungry_body_in_eight_tick_chunks_stays_close_to_single_ticks() {
        let grid = WorldGrid::new(1);
        let body = || {
            let mut o = Organism::new(
                "chunk",
                "Chunk".into(),
                40.0,
                40.0,
                1,
                String::new(),
                "clan",
                20_000,
                Traits::default(),
            );
            o.energy = 0.52;
            o.hydration = 0.58;
            o.health = 0.8;
            o.age = 2_000;
            o.inv_food = 6;
            o.inv_water = 3;
            o
        };
        let (mut fast, mut slow) = (body(), body());
        let climate = Climate {
            night: true,
            heat_thirst: 1.0,
            heat_tire: 1.0,
            hunger: 1.0,
            season_temp: 0.0,
            tick: 8_000,
        };
        let (cx, cy) = (40, 40);
        let (span, tick) = (256u64, 8_000u64);
        let mut left = span;
        while left > 0 {
            left -= 8;
            let at = tick - left;
            upkeep_chunk(
                &mut fast,
                8,
                at,
                0.0,
                false,
                false,
                false,
                &climate.at(at),
                &grid,
                cx,
                cy,
                0.5,
            );
        }
        for back in (0..span).rev() {
            let at = tick - back;
            let step = climate.at(at);
            shelter_comfort(&mut slow, 0.0, || super::super::upkeep_roll(at, 0));
            drain_and_eat(&mut slow, false, &step, 0.0);
            weather_and_sickness(&mut slow, &grid, &step, cx, cy, 0.0);
            super::super::ageing::body_ageing(&mut slow, false, at);
        }
        assert_eq!(fast.age, slow.age);
        let eaten = |o: &Organism| i32::from(6 - o.inv_food);
        let drunk = |o: &Organism| i32::from(3 - o.inv_water);
        assert!(
            (eaten(&fast) - eaten(&slow)).abs() <= 1,
            "{} vs {} meals",
            eaten(&fast),
            eaten(&slow)
        );
        assert!(
            (drunk(&fast) - drunk(&slow)).abs() <= 1,
            "{} vs {} drinks",
            drunk(&fast),
            drunk(&slow)
        );
        assert!(eaten(&slow) >= 1);
        let fed = |o: &Organism, meals: i32| o.energy - 0.30 * meals as f32;
        assert!(
            (fed(&fast, eaten(&fast)) - fed(&slow, eaten(&slow))).abs() < 0.02,
            "energy {} vs {}",
            fast.energy,
            slow.energy
        );
        assert!(
            (fast.health - slow.health).abs() < 0.03,
            "health {} vs {}",
            fast.health,
            slow.health
        );
    }

    #[test]
    fn a_sheltered_sick_body_in_one_chunk_pays_what_eight_ticks_would() {
        let grid = WorldGrid::new(1);
        let body = || {
            let mut o = Organism::new(
                "sick",
                "Sick".into(),
                40.0,
                40.0,
                1,
                String::new(),
                "clan",
                20_000,
                Traits::default(),
            );
            o.energy = 0.9;
            o.hydration = 0.9;
            o.health = 0.8;
            o.age = 2_000;
            o.sickness.set_infection(0.65);
            o
        };
        let (mut fast, mut slow) = (body(), body());
        let climate = Climate {
            night: false,
            heat_thirst: 1.0,
            heat_tire: 1.0,
            hunger: 1.0,
            season_temp: 0.0,
            tick: 8_000,
        };
        let (cx, cy, tick) = (40, 40, 8_000u64);
        upkeep_chunk(
            &mut fast, 8, tick, 1.0, false, false, false, &climate, &grid, cx, cy, 0.5,
        );
        for back in (0..8u64).rev() {
            let at = tick - back;
            let step = climate.at(at);
            shelter_comfort(&mut slow, 1.0, || super::super::upkeep_roll(at, 0));
            drain_and_eat(&mut slow, false, &step, 1.0);
            weather_and_sickness(&mut slow, &grid, &step, cx, cy, 1.0);
            super::super::ageing::body_ageing(&mut slow, false, at);
        }
        assert!(
            (fast.sickness.infection() - slow.sickness.infection()).abs() < 1e-4,
            "{} vs {}",
            fast.sickness.infection(),
            slow.sickness.infection()
        );
        assert!(slow.health < 0.8 + 8.0 * 0.0016);
        assert!(
            (fast.health - slow.health).abs() < 2e-3,
            "health {} vs {}",
            fast.health,
            slow.health
        );
    }

    #[test]
    fn a_well_body_matches_replaying_each_tick_of_a_coarse_step() {
        let grid = WorldGrid::new(1);
        let mut fast = Organism::new(
            "coarse",
            "Coarse".into(),
            40.0,
            40.0,
            1,
            String::new(),
            "clan",
            20_000,
            Traits::default(),
        );
        fast.energy = 0.97;
        fast.hydration = 0.97;
        fast.health = 0.9;
        fast.age = 2_000;
        fast.sickness.set_infection(0.0);
        fast.grief_ticks = 0;
        fast.nursing_until = 0;
        let mut slow = Organism::new(
            "coarse",
            "Coarse".into(),
            40.0,
            40.0,
            1,
            String::new(),
            "clan",
            20_000,
            Traits::default(),
        );
        slow.energy = fast.energy;
        slow.hydration = fast.hydration;
        slow.health = fast.health;
        slow.age = fast.age;
        slow.sickness.set_infection(0.0);
        slow.grief_ticks = 0;
        slow.nursing_until = 0;
        let climate = Climate {
            night: false,
            heat_thirst: 1.0,
            heat_tire: 1.0,
            hunger: 1.0,
            season_temp: 0.0,
            tick: 8_000,
        };
        let (cx, cy) = (40, 40);
        let dt = 32u64;
        let tick = 8_000u64;
        assert!(
            integrate_closed(&mut fast, dt, tick, 0.0, false, false, false, &climate, &grid, cx, cy,),
            "the fixture left the closed form"
        );
        for back in (0..dt).rev() {
            let at = tick - back;
            let step = climate.at(at);
            shelter_comfort(&mut slow, 0.0, || super::super::upkeep_roll(at, 0));
            drain_and_eat(&mut slow, false, &step, 0.0);
            weather_and_sickness(&mut slow, &grid, &step, cx, cy, 0.0);
            super::super::ageing::body_ageing(&mut slow, false, at);
        }
        assert_eq!(fast.age, slow.age);
        assert!(
            (fast.energy - slow.energy).abs() < 1e-4,
            "energy {} vs {}",
            fast.energy,
            slow.energy
        );
        assert!(
            (fast.hydration - slow.hydration).abs() < 1e-4,
            "hydration {} vs {}",
            fast.hydration,
            slow.hydration
        );
        assert!(
            (fast.health - slow.health).abs() < 1e-4,
            "health {} vs {}",
            fast.health,
            slow.health
        );
    }

    #[test]
    fn a_sheltered_body_already_full_is_left_to_the_tick_loop() {
        let grid = WorldGrid::new(1);
        let mut body = Organism::new(
            "full",
            "Full".into(),
            40.0,
            40.0,
            1,
            String::new(),
            "clan",
            20_000,
            Traits::default(),
        );
        body.energy = 0.999;
        body.hydration = 0.9;
        body.health = 0.9;
        body.age = 2_000;
        body.sickness.set_infection(0.0);
        let climate = Climate {
            night: false,
            heat_thirst: 1.0,
            heat_tire: 1.0,
            hunger: 1.0,
            season_temp: 0.0,
            tick: 8_000,
        };
        assert!(
            !integrate_closed(&mut body, 8, 8_000, 0.5, false, false, false, &climate, &grid, 40, 40,),
            "shelter recovery would clamp before the drain"
        );
        assert!((body.energy - 0.999).abs() < 1e-6);
    }
}
