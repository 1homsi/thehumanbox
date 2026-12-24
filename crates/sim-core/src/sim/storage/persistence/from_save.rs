use super::*;
use crate::sim::culture::Culture;
use crate::sim::divine::Divine;
use crate::sim::economy::Economy;
use crate::sim::farming::Farming;
use crate::sim::health::Health;
use crate::sim::nature::Nature;
use crate::sim::pace::Pace;
use crate::sim::people::People;
use crate::sim::settlements::Settlements;
use crate::sim::transport::Transport;
use crate::sim::tribes::Tribes;
use crate::sim::war::War;
use crate::sim::wildlife::Wildlife;

impl Simulation {
    pub fn from_save(seed: u64, mut state: SaveState) -> Self {
        if state.grid.tiles.len() == resize::OLD_WIDTH * resize::OLD_HEIGHT {
            resize::centre_old_world(&mut state, seed);
        }
        let expected = WIDTH * HEIGHT;
        let mut grid = WorldGrid::new(seed);
        if state.grid.tiles.len() == expected {
            grid.tiles = state.grid.tiles;
            if state.grid.elevation.len() == expected {
                grid.elevation = state.grid.elevation;
            }
            if state.grid.temperature.len() == expected {
                grid.temperature = state.grid.temperature;
            }
            if let Some(volcanoes) = state.grid.volcanoes {
                grid.volcanoes = volcanoes;
            }
            if let Some(pools) = state.grid.pool_centers {
                grid.pool_centers = pools;
            }
            if state.grid.depth.len() == expected {
                grid.depth = state.grid.depth;
            }
            if state.grid.biome.len() == expected {
                grid.biome = state.grid.biome;
            }
            if state.grid.fire.len() == expected {
                grid.fire_intensity = state.grid.fire;
            }
            if state.grid.food_trail.len() == expected {
                grid.food_trail = state.grid.food_trail;
            }
            if state.grid.water_trail.len() == expected {
                grid.water_trail = state.grid.water_trail;
            }
            if state.grid.path_trail.len() == expected {
                grid.path_trail = state.grid.path_trail;
            }
            if !state.grid.structure.is_empty() && state.grid.structure.len() == expected {
                grid.structure = state.grid.structure;
            }
            if !state.grid.fertility.is_empty() && state.grid.fertility.len() == expected {
                grid.fertility = state.grid.fertility;
            }
            if !state.grid.hazard.is_empty() && state.grid.hazard.len() == expected {
                grid.hazard = state.grid.hazard;
            }
            if !state.grid.pressure.is_empty() && state.grid.pressure.len() == expected {
                grid.pressure = state.grid.pressure;
            }
            if state.grid.road.len() == expected {
                grid.road = state.grid.road;
            }
            for v in state.grid.placed_volcanoes {
                // Saves written before off-map volcano posts were rejected may hold stray cones.
                if !WorldGrid::in_bounds(v.x, v.y) {
                    continue;
                }
                grid.raise_volcano(v.x, v.y, v.r);
            }
            grid.trail_dirty = (0..expected)
                .filter(|&i| {
                    grid.food_trail[i] > 0.0 || grid.water_trail[i] > 0.0 || grid.path_trail[i] > 0.0
                })
                .map(|i| i as u32)
                .collect();
        } else {
            tracing::info!(
                "Save grid size mismatch (got {}, need {}) - regenerating world",
                state.grid.tiles.len(),
                expected
            );
        }

        let drought = DroughtState {
            active: state.drought.active,
            start_tick: state.drought.start_tick,
            dried_tiles: state
                .drought
                .dried_tiles
                .into_iter()
                .map(|[x, y]| (x, y))
                .collect(),
            rain_relief: state.drought.rain_relief,
        };

        let save_version = state.version;
        let gear_is_real = state.gear_is_real;
        let mut organisms: Vec<_> = state
            .organisms
            .into_iter()
            .map(|saved| org_from_save(saved, save_version))
            .collect();
        for org in &mut organisms {
            org.x = org.x.clamp(1.0, WIDTH as f32 - 2.0);
            org.y = org.y.clamp(1.0, HEIGHT as f32 - 2.0);
        }

        let active_structure_tiles: HashSet<(i32, i32)> = {
            let mut hs = HashSet::default();
            for y in 0..HEIGHT as i32 {
                for x in 0..WIDTH as i32 {
                    if grid.structure_at(x, y) > 0.0 {
                        hs.insert((x, y));
                    }
                }
            }
            hs
        };
        let field_fortifications = state
            .field_fortifications
            .into_iter()
            .filter(|fortification| grid.structure_at(fortification.x, fortification.y) > 0.0)
            .collect();
        let mut physics = PhysicsEngine::new();
        // Simulation physics runs exactly once every five world ticks.
        // Reconstruct its cadence so trail decay and lightning continue from
        // the same phase instead of restarting after every load.
        physics.tick_count = state.tick_count / 5;
        for y in 0..HEIGHT as i32 {
            for x in 0..WIDTH as i32 {
                if matches!(grid.get(x, y), Tile::Fire | Tile::Campfire) {
                    physics.register_fire(x, y);
                }
            }
        }

        let next_animal_id = repaired_next_animal_id(state.next_animal_id, &state.animals);
        let mut buildings = state.buildings;
        let next_building_id = repaired_building_ids(&mut buildings, state.next_building_id);
        for building in &mut buildings {
            // Work timestamps are transient. Give existing projects a full
            // opportunity to recruit after loading an old world.
            if !building.is_complete() && !building.decorative {
                building.last_work_tick = Some(state.tick_count);
            }
            if building.damage_fraction() >= 1.0 && building.ruined_at_tick.is_none() {
                building.ruined_at_tick = Some(building.last_damage_tick.unwrap_or(state.tick_count));
            }
        }
        let mut religions = state.religions;
        crate::sim::actions::religion_expanded::repair_persisted_religions(&mut organisms, &mut religions);
        let next_religion_id = repaired_next_religion_id(state.next_religion_id, &religions);
        let next_artwork_id =
            repaired_next_u32_id(state.next_artwork_id, state.artworks.iter().map(|a| a.id));
        let next_festival_id =
            repaired_next_u32_id(state.next_festival_id, state.festivals.iter().map(|f| f.id));
        let next_book_id = repaired_next_u32_id(state.next_book_id, state.books.iter().map(|b| b.id));
        let next_farm_id = repaired_next_u32_id(state.next_farm_id, state.farms.iter().map(|f| f.id));
        let mut farms = state.farms;
        crate::sim::farming::agriculture::deduplicate_farm_plots(&mut farms);
        let next_vehicle_id =
            repaired_next_u32_id(state.next_vehicle_id, state.vehicles.iter().map(|v| v.id));
        // Battle IDs currently encode tick and lineages rather than this
        // sequence, but preserve a useful monotonic counter for old saves and
        // the eventual numeric-ID migration instead of resetting it to one.
        let next_battle_id = repaired_next_sequence(state.next_battle_id, state.battles.len());
        let mut treaties = state.treaties;
        crate::sim::war::warfare::consolidate_treaties(&mut treaties, state.tick_count);
        let next_trade_route_id = repaired_next_u32_id(
            state.next_trade_route_id,
            state.trade_routes.iter().map(|route| route.id),
        );
        let next_caravan_id = repaired_next_u32_id(
            state.next_caravan_id,
            state.caravans.iter().map(|caravan| caravan.id),
        );

        let mut sim = Simulation {
            grid,
            physics,
            organisms,
            organism_columns: crate::organism::columns::OrganismColumns::new(),
            tick_count: state.tick_count,
            population_limit: crate::sim::config::DEFAULT_MAX_POPULATION,
            adaptive_population: false,
            events: state
                .events
                .into_iter()
                .map(|mut e| {
                    e.news = crate::sim::nature::world_events::is_news(&e.etype);
                    e
                })
                .collect(),
            history: state.history,
            story_history: state.story_history.into_iter().collect(),
            pending_memory_flushes: Vec::new(),
            pop_history: state.pop_history.into_iter().collect(),
            current_era: if state.current_era.is_empty() {
                "genesis".to_string()
            } else {
                state.current_era
            },
            sex_words: {
                if state.sex_words.len() >= 2 {
                    [state.sex_words[0].clone(), state.sex_words[1].clone()]
                } else {
                    use crate::organism::vocabulary::gen_phoneme_word;
                    let mut word_rng = rand_chacha::ChaCha8Rng::seed_from_u64(seed.wrapping_add(0xc0ffee));
                    let w0 = gen_phoneme_word(&mut word_rng);
                    let mut w1 = gen_phoneme_word(&mut word_rng);
                    while w1 == w0 {
                        w1 = gen_phoneme_word(&mut word_rng);
                    }
                    [w0, w1]
                }
            },
            world_seed: seed,
            rng: state
                .rng
                .unwrap_or_else(|| ChaCha8Rng::seed_from_u64(seed ^ state.tick_count)),
            last_immigration_tick: state.last_immigration_tick,
            action_counts: HashMap::default(),
            decision_counts: HashMap::default(),
            workshop_hits: HashMap::default(),
            milestones_achieved: state.milestones_achieved,
            headlines: state.headlines.into_iter().collect(),
            wildlife: Wildlife {
                animals: state.animals.into_iter().map(animal_from_save).collect(),
                game_wariness: state
                    .game_wariness
                    .iter()
                    .map(|&(x, y, w)| ((x, y), w.clamp(0.0, 1.0)))
                    .collect(),
                carcasses: state
                    .carcasses
                    .into_iter()
                    .map(|c| Carcass {
                        x: c.x,
                        y: c.y,
                        kind: kind_from_code(c.kind),
                        age: c.age,
                        picked: c.picked,
                    })
                    .collect(),
                next_animal_id,
                pasture: crate::sim::wildlife::pasture::Pasture::from_save(&state.pasture),
                wild_gone_since: state
                    .wild_gone_since
                    .iter()
                    .map(|&(kind, since)| (kind_from_code(kind), since))
                    .collect(),
                ..Default::default()
            },
            nature: Nature {
                drought,
                weather: WeatherState {
                    kind: state.weather.kind,
                    start_tick: state.weather.start_tick,
                    duration: state.weather.duration,
                    intensity: state.weather.intensity,
                    wet_until: state.weather.wet_until,
                    wind_x: state.weather.wind_x,
                    wind_y: state.weather.wind_y,
                    wind_last_tick: state.weather.wind_last_tick,
                    heat_until: state.weather.heat_until,
                },
                flood_tiles: state.flood_tiles,
                fallout: state.fallout,
                hard_winter: state.hard_winter,
                hard_winter_ahead: state.hard_winter_ahead,
                waters: state.waters,
                water_use: state
                    .water_use
                    .into_iter()
                    .map(|entry| ((entry.x, entry.y), entry.count))
                    .collect(),
                ..Default::default()
            },
            farming: Farming {
                plantings: state.plantings,
                planting_revision: 1,
                farms,
                next_farm_id,
                land: state.land,
                cart_grain: state.cart_grain,
            },
            settlements: Settlements {
                active_structure_tiles,
                settlement_tiers: state.settlement_tiers,
                territory: state
                    .territory
                    .into_iter()
                    .map(|(lid, tiles)| (lid, tiles.into_iter().map(|[x, y]| (x, y)).collect()))
                    .collect(),
                tile_owner: crate::hashing::FxHashMap::default(),
                building_state_revision: 1,
                buildings: buildings.into(),
                next_building_id,
                towns: state.towns,
                next_town_id: state.next_town_id,
                ..Default::default()
            },
            transport: Transport {
                waymarks: state
                    .waymarks
                    .into_iter()
                    .filter(|mark| crate::world::grid::WorldGrid::in_bounds(mark.x, mark.y))
                    .take(crate::sim::transport::waymarks::MOST)
                    .map(|mark| (crate::sim::transport::waymarks::patch((mark.x, mark.y)), mark))
                    .collect(),
                vehicles: state.vehicles,
                next_vehicle_id,
                village_roads: state.village_roads,
                rail_lines: state.rail_lines,
                rail_remnants: state.rail_remnants,
                road_net: state.road_net,
                ..Default::default()
            },
            economy: Economy {
                labor: state.labor,
                trades: state.trades.into_iter().collect(),
                trade_routes: state.trade_routes,
                caravans: state.caravans,
                next_trade_route_id,
                next_caravan_id,
                trade_income: state.trade_income,
                trade_barter: state.trade_barter,
                specialties: state.specialties,
                ..Default::default()
            },
            war: War {
                lineage_war_weariness: state.lineage_war_weariness,
                field_fortifications,
                battles: state.battles,
                next_battle_id,
                treaties,
                diplomacy: state.diplomacy,
            },
            tribes: Tribes {
                lineage_strategies: state.lineage_strategies,
                lineage_strategy_objectives: state.lineage_strategy_objectives,
                lineage_strategy_history: state.lineage_strategy_history.into_iter().collect(),
                lineage_elders: state.lineage_elders,
                lineage_centroid_history: state
                    .lineage_centroid_history
                    .into_iter()
                    .map(|(k, v)| (k, v.into_iter().collect()))
                    .collect(),
                lineage_homes: state.lineage_homes,
                infrastructure_loss_since: state.infrastructure_loss_since,
                recovery_ceiling: state.recovery_ceiling,
                historical_eras: state.historical_eras,
                lineage_era_since: state
                    .lineage_eras
                    .keys()
                    .map(|lineage| {
                        let since = state.lineage_era_since.get(lineage).copied();
                        (*lineage, since.unwrap_or(state.tick_count))
                    })
                    .collect(),
                lineage_branches: state
                    .lineage_branches
                    .iter()
                    .filter_map(|(lid, save)| {
                        let era = state.lineage_eras.get(lid).copied()?;
                        Some((
                            *lid,
                            crate::sim::tribes::era_branches::LineageBranch::from_save(save, era),
                        ))
                    })
                    .collect(),
                lineage_eras: state.lineage_eras,
                lineage_generations_reached: state.lineage_generations_reached,
                lineage_unrest: state.lineage_unrest,
                lineage_winter_memory: state.lineage_winter_memory,
                lineage_customs: state.lineage_customs,
                lineage_crime: state.lineage_crime,
                lineage_names: state.lineage_names,
                governments: state.governments,
                lineage_peak_pop: state.lineage_peak_pop,
                ..Default::default()
            },
            culture: Culture {
                religions,
                next_religion_id,
                artworks: state.artworks,
                next_artwork_id,
                festivals: state.festivals,
                next_festival_id,
                books: state.books,
                next_book_id,
                ..Default::default()
            },
            divine: Divine {
                wards: state.wards,
                prayers: state.prayers,
                goals: state.goals,
                world_mods: state.world_mods,
                ..Default::default()
            },
            health: Health {
                outbreaks: state.outbreaks,
            },
            people: People {
                last_witness_tick: state.last_witness_tick,
                fallen: state.fallen,
                ..Default::default()
            },
            pace: Pace {
                focus_points: state.focus_points,
                ..Default::default()
            },
            wire: Default::default(),
        };
        // The save format only stores the forward map; rebuild the
        // inverse map after the struct exists. Last claim in the
        // iteration order wins (matches runtime "most recent wins"
        // semantics - order is unstable but the next claim_territory
        // call refreshes it deterministically).
        {
            let mut owner = crate::hashing::FxHashMap::default();
            for (lid, tiles) in sim.settlements.territory.iter() {
                for &p in tiles {
                    owner.insert(p, *lid);
                }
            }
            sim.settlements.tile_owner = owner;
        }
        if !gear_is_real {
            sim.outfit_everyone();
        }
        sim.grid.enforce_ocean_border();
        let fouled = std::mem::take(&mut sim.nature.waters.fouled);
        sim.set_fouled(fouled);
        sim.relocate_edge_squatters();
        sim.release_the_parted();
        // Strategy guidance existed before campaign objectives. Upgrade active
        // legacy guidance in-place so an imported local world immediately
        // gains a real target instead of displaying 0/0 forever.
        let living_lineages: crate::hashing::FxHashSet<String> = sim
            .organisms
            .iter()
            .filter(|organism| organism.alive || crate::sim::people::growth::is_pending_birth(organism))
            .map(|organism| organism.lineage_id.to_string())
            .collect();
        let loaded_tick = sim.tick_count;
        sim.tribes
            .lineage_strategies
            .retain(|lineage_id, (strategy, expires_tick)| {
                matches!(
                    strategy.as_str(),
                    "hunt" | "explore" | "settle" | "trade" | "defend"
                ) && *expires_tick > loaded_tick
                    && living_lineages.contains(lineage_id)
            });
        let legacy_objectives: Vec<(String, String, u64)> = sim
            .tribes
            .lineage_strategies
            .iter()
            .filter(|(lineage_id, (strategy, _))| {
                sim.tribes
                    .lineage_strategy_objectives
                    .get(*lineage_id)
                    .is_none_or(|objective| objective.strategy != strategy.as_str() || objective.target == 0)
            })
            .map(|(lineage_id, (strategy, expires_tick))| {
                (lineage_id.clone(), strategy.clone(), *expires_tick)
            })
            .collect();
        for (lineage_id, objective) in sim.tribes.lineage_strategy_objectives.iter_mut() {
            objective.target = objective.target.max(1);
            objective.progress = objective.progress.min(objective.target);
            if objective.completed_tick.is_some() && objective.failed_tick.is_some() {
                if objective.completed_tick <= objective.failed_tick {
                    objective.failed_tick = None;
                } else {
                    objective.completed_tick = None;
                }
            }
            if let Some((strategy, expires_tick)) = sim.tribes.lineage_strategies.get(lineage_id) {
                if objective.strategy == *strategy && objective.target > 0 {
                    objective.expires_tick = *expires_tick;
                }
            }
        }
        for (lineage_id, strategy, expires_tick) in legacy_objectives {
            sim.tribes.lineage_strategy_objectives.swap_remove(&lineage_id);
            sim.start_strategy_objective(&lineage_id, &strategy, expires_tick);
        }
        sim.resolve_strategy_objective_expirations();
        // Old/imported saves may predate terrain effects for completed wells
        // and bridges. Reassert only operational infrastructure so an
        // unfinished project still grants no world effect.
        crate::sim::simulation::civ_tick::reconcile_operational_infrastructure(&mut sim);
        // The saved map is a cache, not source-of-truth. Rebuild it from
        // living residents and operational buildings so extinct/imported
        // stale rows disappear immediately on load without emitting events.
        crate::sim::settlements::snapshots::rebuild_tiers(&mut sim);
        crate::sim::economy::trade_routes::repair_loaded_state(&mut sim);
        crate::sim::settlements::town::settle_loaded_towns(&mut sim);
        sim.seed_relations_from_treaties();
        sim.index_nations();
        sim
    }

    pub fn relocate_edge_squatters(&mut self) {
        use crate::world::grid::{WorldGrid, HEIGHT, WIDTH};
        let interior_w_min = crate::world::grid::OCEAN_MARGIN as f32 + 1.0;
        let interior_w_max = WIDTH as f32 - interior_w_min - 1.0;
        let interior_h_min = crate::world::grid::OCEAN_MARGIN as f32 + 1.0;
        let interior_h_max = HEIGHT as f32 - interior_h_min - 1.0;

        for org in self.organisms.iter_mut() {
            let mut moved = false;
            if WorldGrid::is_edge_border(org.x as i32, org.y as i32) {
                org.x = org.x.clamp(interior_w_min, interior_w_max);
                org.y = org.y.clamp(interior_h_min, interior_h_max);
                moved = true;
            }
            if WorldGrid::is_edge_border(org.home_x as i32, org.home_y as i32) {
                org.home_x = org.home_x.clamp(interior_w_min, interior_w_max);
                org.home_y = org.home_y.clamp(interior_h_min, interior_h_max);
                moved = true;
            }
            if moved {
                org.wander_target = None;
            }
        }
        for animal in self.wildlife.animals.iter_mut() {
            if WorldGrid::is_edge_border(animal.x as i32, animal.y as i32) {
                animal.x = animal.x.clamp(interior_w_min, interior_w_max);
                animal.y = animal.y.clamp(interior_h_min, interior_h_max);
            }
        }
    }
}
