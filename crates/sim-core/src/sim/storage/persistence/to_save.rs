use super::*;

impl Simulation {
    pub fn save(&self, path: &str) {
        if let Err(e) = self.save_result(path) {
            tracing::warn!(target: "save", "failed to write {}: {}", path, e);
        }
    }

    pub fn save_result(&self, path: &str) -> io::Result<()> {
        let state = self.to_save_state();
        write_save_to_disk(&state, path)
    }

    /// Builds the in-memory SaveState snapshot. Cheap-ish (mostly
    /// Vec/HashMap clones); no fs IO, no serialization. Call this
    /// while you hold the sim lock, then pass the result to
    /// `write_save_to_disk` on a background blocking task so the
    /// next tick can run while serde_json + fs::write happen.
    pub fn to_save_state(&self) -> SaveState {
        let economy = self.economy.to_saved();
        SaveState {
            version: SAVE_SCHEMA_VERSION,
            tick_count: self.tick_count,
            next_animal_id: self.wildlife.next_id(),
            history: self.history.clone(),
            drought: DroughtSave {
                active: self.nature.drought().active,
                start_tick: self.nature.drought().start_tick,
                dried_tiles: self
                    .nature
                    .drought()
                    .dried_tiles
                    .iter()
                    .map(|&(x, y)| [x, y])
                    .collect(),
                rain_relief: self.nature.drought().rain_relief,
            },
            weather: WeatherSave {
                kind: self.nature.weather().kind,
                start_tick: self.nature.weather().start_tick,
                duration: self.nature.weather().duration,
                intensity: self.nature.weather().intensity,
                wet_until: self.nature.weather().wet_until,
                wind_x: self.nature.weather().wind_x,
                wind_y: self.nature.weather().wind_y,
                wind_last_tick: self.nature.weather().wind_last_tick,
                heat_until: self.nature.weather().heat_until,
            },
            // Cap unbounded VecDeques on save. Their in-memory caps
            // are larger than what makes sense to persist; if we ship
            // them whole, save bloats linearly with playtime and the
            // serde_json::to_string allocation eats the spawn_blocking
            // budget. The tail is what subsequent reads actually need.
            pop_history: self.pop_history.iter().rev().take(300).rev().cloned().collect(),
            lineage_centroid_history: self
                .tribes
                .centroids()
                .iter()
                .map(|(k, v)| (k.clone(), v.iter().rev().take(60).rev().cloned().collect()))
                .collect(),
            lineage_homes: self.tribes.homes().clone(),
            lineage_eras: self.tribes.eras().clone(),
            lineage_era_since: self.tribes.era_starts().clone(),
            infrastructure_loss_since: self.tribes.infrastructure_loss_since().clone(),
            recovery_ceiling: self.tribes.recovery_ceiling().clone(),
            labor: economy.labor,
            historical_eras: self.tribes.historical_eras().clone(),
            lineage_branches: self
                .tribes
                .branches()
                .iter()
                .map(|(lid, state)| (*lid, state.to_save()))
                .collect(),
            lineage_generations_reached: self.tribes.generations().clone(),
            lineage_unrest: self.tribes.unrest().clone(),
            lineage_winter_memory: self.tribes.winters().clone(),
            lineage_customs: self.tribes.customs().clone(),
            lineage_war_weariness: self.war.weariness().clone(),
            lineage_crime: self.tribes.crime().clone(),
            goals: self.divine.goals().clone(),
            events: self.events.iter().rev().take(200).rev().cloned().collect(),
            organisms: self.organisms.iter().map(org_to_save).collect(),
            animals: self.wildlife.animals().iter().map(animal_to_save).collect(),
            focus_points: self.pace.focus_points().to_vec(),
            game_wariness: {
                let mut patches: Vec<(i32, i32, f32)> = self
                    .wildlife
                    .wariness()
                    .iter()
                    .map(|(&(x, y), &w)| (x, y, w))
                    .collect();
                patches.sort_by_key(|&(x, y, _)| (x, y));
                patches
            },
            pasture: self.wildlife.saved_pasture(),
            wild_gone_since: {
                let mut gone: Vec<(u8, u64)> = self
                    .wildlife
                    .missing_since()
                    .iter()
                    .map(|(&kind, &since)| (kind_code(kind), since))
                    .collect();
                gone.sort_unstable();
                gone
            },
            waymarks: {
                let mut marks: Vec<_> = self.transport.waymarks().values().cloned().collect();
                marks.sort_by_key(|mark| (mark.x, mark.y));
                marks
            },
            gear_is_real: true,
            carcasses: self
                .wildlife
                .carcasses()
                .iter()
                .map(|c| CarcassSave {
                    x: c.x,
                    y: c.y,
                    kind: kind_code(c.kind),
                    age: c.age,
                    picked: c.picked,
                })
                .collect(),
            story_history: self.story_history.iter().rev().take(120).rev().cloned().collect(),
            grid: GridSave {
                tiles: self.grid.tiles.clone(),
                elevation: self.grid.elevation.clone(),
                temperature: self.grid.temperature.clone(),
                volcanoes: Some(self.grid.volcanoes.clone()),
                pool_centers: Some(self.grid.pool_centers.clone()),
                depth: self.grid.depth.clone(),
                biome: self.grid.biome.clone(),
                fire: self.grid.fire_intensity.clone(),
                food_trail: self.grid.food_trail.clone(),
                water_trail: self.grid.water_trail.clone(),
                path_trail: self.grid.path_trail.clone(),
                structure: self.grid.structure.clone(),
                fertility: self.grid.fertility.clone(),
                hazard: self.grid.hazard.clone(),
                pressure: self.grid.pressure.clone(),
                road: self.grid.road.clone(),
                placed_volcanoes: self.grid.placed_volcanoes.clone(),
            },
            current_era: self.current_era.clone(),
            sex_words: self.sex_words.to_vec(),
            world_seed: self.world_seed,
            lineage_names: self.tribes.names().clone(),
            lineage_strategies: self.tribes.strategies().clone(),
            lineage_strategy_objectives: self.tribes.objectives().clone(),
            lineage_strategy_history: self
                .tribes
                .campaigns()
                .iter()
                .rev()
                .take(40)
                .rev()
                .cloned()
                .collect(),
            lineage_elders: self.tribes.elders().clone(),
            rng: Some(self.rng.clone()),
            flood_tiles: self.nature.flooding().to_vec(),
            wards: self.divine.wards().to_vec(),
            fallout: self.nature.fallout().to_vec(),
            fallen: self.people.fallen().clone(),
            plantings: self.farming.plantings().clone(),
            prayers: self.divine.prayers().clone(),
            boons: self.divine.boons().clone(),
            omens: self.nature.omens().to_vec(),
            hard_winter: self.nature.hard_winter(),
            hard_winter_ahead: self.nature.hard_winter_ahead(),
            territory: self
                .settlements
                .territory()
                .iter()
                .map(|(lid, tiles)| (*lid, tiles.iter().map(|&(x, y)| [x, y]).collect()))
                .collect(),
            last_immigration_tick: self.last_immigration_tick,
            settlement_tiers: self.settlements.settlement_tiers().clone(),
            buildings: self.settlements.buildings().to_vec(),
            next_building_id: self.settlements.next_building_id(),
            governments: self.tribes.governments().clone(),
            religions: self.culture.religions().to_vec(),
            next_religion_id: self.culture.next_religion_id(),
            artworks: self.culture.artworks().to_vec(),
            next_artwork_id: self.culture.next_artwork_id(),
            festivals: self.culture.festivals().to_vec(),
            next_festival_id: self.culture.next_festival_id(),
            last_witness_tick: self.people.last_witness_tick(),
            books: self.culture.books().to_vec(),
            next_book_id: self.culture.next_book_id(),
            farms: self.farming.farms().to_vec(),
            next_farm_id: self.farming.next_plot_id(),
            vehicles: self.transport.vehicles().to_vec(),
            next_vehicle_id: self.transport.next_id(),
            battles: self.war.battles().to_vec(),
            next_battle_id: self.war.next_battle_id(),
            treaties: self.war.treaties().to_vec(),
            outbreaks: self.health.outbreaks().to_vec(),
            milestones_achieved: self.milestones_achieved.clone(),
            lineage_peak_pop: self.tribes.peaks().clone(),
            headlines: self.headlines.iter().rev().take(160).rev().cloned().collect(),
            trades: economy.trades.into(),
            trade_routes: economy.trade_routes,
            village_roads: self.transport.village_roads().to_vec(),
            rail_lines: self.transport.lines().to_vec(),
            rail_remnants: self.transport.remnants().to_vec(),
            road_net: self.transport.roads().clone(),
            land: super::state::SavedLand::capture(self.farming.land(), &self.settlements),
            waters: self.nature.waters().clone(),
            diplomacy: super::state::SavedDiplomacy::capture(self.war.diplomacy(), self.tribes.crowns()),
            cart_grain: self.farming.waiting_grain().to_vec(),
            towns: self.settlements.towns().clone(),
            next_town_id: self.settlements.next_town_id(),
            world_mods: self.divine.mods().clone(),
            caravans: economy.caravans,
            next_trade_route_id: economy.next_trade_route_id,
            next_caravan_id: economy.next_caravan_id,
            trade_income: economy.trade_income,
            trade_barter: economy.trade_barter,
            specialties: economy.specialties,
            water_use: self
                .nature
                .water_use()
                .iter()
                .map(|(&(x, y), &count)| WaterUseSave { x, y, count })
                .collect(),
            field_fortifications: self.war.fortifications().to_vec(),
        }
    }
}
