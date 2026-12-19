use super::*;

impl Simulation {
    /// Periodic routines: feed and teach kin, remember places, seasonal migration, and inventing new things.
    pub(super) fn org_routines(&mut self, f: &mut OrgFrame<'_>) {
        let idx = f.idx;
        let org_idx_by_id = f.org_idx_by_id;
        let spatial = f.spatial;
        let spatial_buf = &mut *f.spatial_buf;

        crate::sim::actions::agriculture::store_grain::take_home_meal(self, idx);

        if self.organisms[idx].energy > 0.82
            && self.tick_count - self.organisms[idx].last_fed_kin >= 180
            && f.plan.as_ref().and_then(|p| p.feeds_kin) != Some(false)
        {
            social::share_food(
                idx,
                &mut self.organisms,
                spatial,
                self.tick_count,
                &mut self.events,
                spatial_buf,
            );
        }

        // Any organism with knowledge can teach nearby kin - not just elders.
        // Stagger by idx so not all organisms try to teach on the same tick.
        let can_teach = !self.organisms[idx].discoveries.is_empty() || self.organisms[idx].is_elder;
        if can_teach && crate::sim::simulation::town_lod::due(self.tick_count, f.dt, 120, idx as u64) {
            social::teach(
                idx,
                &mut self.organisms,
                spatial,
                self.tick_count,
                &mut self.events,
                &mut self.rng,
            );
        }

        self.turn_dt = f.dt;
        self.keep_routine(idx);
        // Children keep close to their mother and play near home; elders sit by the fire after dark.
        if !f.dormant
            || crate::sim::simulation::town_lod::due(
                self.tick_count,
                f.dt,
                DORMANT_ROUTINE_EVERY,
                DORMANT_ROUTINE_EVERY - idx as u64 % DORMANT_ROUTINE_EVERY,
            )
        {
            self.respond_locally(idx, spatial);
            self.assign_family_outing(idx, spatial, org_idx_by_id);
            self.practice_trade(idx, spatial);
            self.assign_working_day(idx);
            self.assign_daily_work(idx);
            self.assign_service(idx, spatial);
            self.assign_speech(idx, org_idx_by_id, spatial);
            self.keep_away_from_rivals(idx, org_idx_by_id);
            self.walk_to_a_friend(idx, org_idx_by_id);
            self.fall_in_behind_leader(idx, spatial);
            self.household_care(idx, org_idx_by_id);
        }

        if crate::sim::simulation::town_lod::due(self.tick_count, f.dt, 2000, idx as u64) {
            {
                let org = &mut self.organisms[idx];
                if org.danger_memory.len() > 15 {
                    org.traits.aggression = (org.traits.aggression + 0.005).min(1.0);
                    org.traits.fear = (org.traits.fear + 0.003).min(1.0);
                }
                let social_success = org.lineage_attitudes.values().filter(|&&v| v > 0.3).count();
                if social_success >= 2 {
                    org.traits.social_tendency = (org.traits.social_tendency + 0.005).min(1.0);
                }
                if org.food_memory.len() > 20 {
                    org.traits.curiosity = (org.traits.curiosity + 0.003).min(1.0);
                }
                if org.health < 0.4 {
                    org.traits.resilience = (org.traits.resilience + 0.004).min(1.0);
                }
            }
            check_earned_attributes(&mut self.organisms[idx]);
        }

        let season = self.season();
        if scarcity_driven_migration_season(season) && self.organisms[idx].food_memory.len() < 8 {
            let (ox2, oy2) = (self.organisms[idx].x as i32, self.organisms[idx].y as i32);
            let food_near = (-8i32..=8)
                .any(|ddx| (-8i32..=8).any(|ddy| self.grid.get(ox2 + ddx, oy2 + ddy) == Tile::Food));
            if !food_near
                && self.rng.random::<f32>() < crate::sim::simulation::town_lod::chance(0.0015, f.dt)
                && self.organisms[idx].wander_target.is_none()
                && self.organisms[idx].energy > 0.4
            {
                let hash = self.tick_count ^ idx as u64;
                let tx = (ox2 + ((hash % 40) as i32 - 20)).clamp(5, WIDTH as i32 - 5);
                let ty = (oy2 + ((hash / 40 % 30) as i32 - 15)).clamp(5, HEIGHT as i32 - 5);
                self.organisms[idx].wander_target = Some((tx, ty));
                self.organisms[idx].think("migrating for food", self.tick_count);
            }
        }

        // Only a partner who is gone needs the id owned: the common case reads it in place.
        let partner_dead = self.organisms[idx].partner_id.as_ref().is_some_and(|pid| {
            let partner_pos = org_idx_by_id.get(pid.as_str()).copied();
            partner_pos.map(|p| !self.organisms[p].alive).unwrap_or(true)
        });
        if partner_dead {
            if let Some(pid) = self.organisms[idx].partner_id.clone() {
                let partner_pos = org_idx_by_id.get(pid.as_str()).copied();
                let partner_name = partner_pos
                    .map(|p| self.organisms[p].name.clone())
                    .or_else(|| {
                        self.organisms
                            .iter()
                            .find(|o| o.id == pid)
                            .map(|o| o.name.clone())
                    })
                    .unwrap_or_else(|| "partner".to_string());
                let tc = self.tick_count;
                self.organisms[idx].partner_id = None;
                self.organisms[idx].grief_ticks = (self.organisms[idx].grief_ticks + 120).min(300);
                self.organisms[idx].log_life_rel(
                    tc,
                    "loss",
                    format!("lost my beloved {}", partner_name),
                    Some(pid),
                    Some(partner_name),
                );
            }
        }
        let attracted_gone = self.organisms[idx].attracted_to.as_ref().is_some_and(|aid| {
            !org_idx_by_id
                .get(aid.as_str())
                .is_some_and(|&i| self.organisms[i].alive && self.organisms[i].partner_id.is_none())
        });
        if attracted_gone {
            self.organisms[idx].attracted_to = None;
        }

        let tc = self.tick_count;
        let is_unpartnered_adult = self.organisms[idx].partner_id.is_none()
            && self.organisms[idx].alive
            && self.organisms[idx].age > 1000
            && self.organisms[idx].traits.social_tendency > 0.15;

        self.turn_dt = 1;
        f.is_unpartnered_adult = is_unpartnered_adult;
        f.tc = tc;
    }
}
