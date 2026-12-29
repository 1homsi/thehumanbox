use super::*;

impl Simulation {
    /// Learn from the tick (reinforcement update), then what a well-fed, hydrated organism does: share knowledge with kin.
    pub(super) fn org_learning(&mut self, f: &mut OrgFrame<'_>) {
        let action = f.action;
        let idx = f.idx;
        let lineage = std::mem::take(&mut f.lineage);
        let perception = std::mem::take(&mut f.perception);
        let reward = f.reward;
        let spatial = f.spatial;
        let spatial_buf = &mut *f.spatial_buf;

        let org = &self.organisms[idx];
        let terminal = org.energy <= 0.0
            || org.hydration <= 0.0
            || org.health <= 0.0
            || (org.max_age > 0 && org.age >= mortality::lifespan(org));
        self.people.learn_later(PendingLearn {
            idx,
            perception,
            action,
            reward,
            succeeded: f.action_succeeded,
            terminal,
            night: f.night,
            animal_near: f.animal_near,
        });

        if self.organisms[idx].energy > 0.7 && self.organisms[idx].hydration > 0.7 {
            let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
            spatial.query_into(ox as i32, oy as i32, 3, spatial_buf);
            let nearby_kin = spatial_buf
                .iter()
                .copied()
                .filter(|&i| {
                    if i == idx {
                        return false;
                    }
                    let o = &self.organisms[i];
                    (o.x - ox).abs() + (o.y - oy).abs() <= 3.0 && o.alive && o.lineage_id == lineage
                })
                .count();
            let nearby_stranger_count = spatial_buf
                .iter()
                .copied()
                .filter(|&i| {
                    if i == idx {
                        return false;
                    }
                    let o = &self.organisms[i];
                    (o.x - ox).abs() + (o.y - oy).abs() <= 3.0 && o.alive && o.lineage_id != lineage
                })
                .count();
            if nearby_kin >= 1
                && crate::sim::beat::lands_in_turn(self.tick_count, insights::SHOWS_EVERY, idx as u64)
            {
                self.show_what_they_know(idx, spatial, spatial_buf);
            }
            // Read the current thought once: each branch below changes it.
            let thought = self.organisms[idx].thought.as_str();
            let settled = matches!(thought, "exploring" | "observing" | "satisfied");
            let open_to_strangers = matches!(
                thought,
                "exploring" | "observing" | "satisfied" | "wary" | "coexisting peacefully"
            );
            let idle = matches!(thought, "exploring" | "observing");
            if nearby_kin >= 1 && settled {
                self.organisms[idx].think("socializing", self.tick_count);
                social::social_knowledge_share(
                    idx,
                    &mut self.organisms,
                    spatial,
                    self.tick_count,
                    &mut self.rng,
                );
            } else if nearby_stranger_count >= 1 && open_to_strangers {
                ordered_nearby_filtered(&self.organisms, spatial, ox, oy, 3, spatial_buf, |_, o| {
                    (o.x - ox).abs() + (o.y - oy).abs() <= 3.0 && o.alive && o.lineage_id != lineage
                });
                let nearest_lid: Option<String> = spatial_buf
                    .iter()
                    .map(|&i| &self.organisms[i])
                    .min_by(|a, b| {
                        let da = (a.x - ox).abs() + (a.y - oy).abs();
                        let db = (b.x - ox).abs() + (b.y - oy).abs();
                        da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
                    })
                    .map(|o| o.lineage_id.to_string());
                if let Some(lid) = nearest_lid {
                    if self.organisms[idx].attitude_toward(&lid) >= 0.25 {
                        self.organisms[idx].think("coexisting peacefully", self.tick_count);
                        if crate::sim::beat::lands_in_turn(self.tick_count, 60, idx as u64) {
                            social::social_knowledge_share(
                                idx,
                                &mut self.organisms,
                                spatial,
                                self.tick_count,
                                &mut self.rng,
                            );
                        }
                    } else {
                        self.organisms[idx].think("wary", self.tick_count);
                    }
                }
            } else if idle {
                self.organisms[idx].think("satisfied", self.tick_count);
            }
        }

        {
            let unknown_lid =
                crate::sim::spatial::first_unknown_nearby_lineage(&self.organisms, idx, spatial, spatial_buf);
            if let Some(stranger_lid) = unknown_lid {
                self.organisms[idx]
                    .conflict
                    .feel(stranger_lid.clone().into(), 0.001);
            }
        }

        f.lineage = lineage;
    }
}
