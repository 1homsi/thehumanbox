use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::organism::organism::Organism;
use crate::sim::config::DAY_LENGTH;
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::*;
use crate::sim::spatial::SpatialIndex;
use rand::RngExt;

fn add_member(entry: &mut LineageAggregate, org: &Organism) {
    entry.population += 1;
    entry.x_sum += org.x;
    entry.y_sum += org.y;
    entry.literacy_sum += org.knowledge.literacy();
    entry.energy_sum += org.energy;
}

impl Simulation {
    pub(crate) fn rebuild_lineage_aggregates(&mut self) {
        let previous = std::mem::take(&mut self.tribes.lineage_aggregates);
        self.tribes
            .lineage_aggregates
            .reserve(self.tribes.lineage_names.len().max(8));
        for (_, org) in self.pace.living.iter(&self.organisms) {
            add_member(
                self.tribes.lineage_aggregates.entry(org.lineage_id).or_default(),
                org,
            );
        }
        // A tribe counted at the last rebuild with no one alive now has died out since then.
        let gone: Vec<crate::intern::Sym> = previous
            .into_keys()
            .filter(|lid| !self.tribes.lineage_aggregates.contains_key(lid))
            .collect();
        for lid in gone {
            self.record_extinction(&lid);
        }
    }

    pub(crate) fn broadcast_discovery(
        &mut self,
        actor_idx: usize,
        x: i32,
        y: i32,
        rtype: &str,
        radius: i32,
        spatial: &SpatialIndex,
    ) {
        let (ax, ay) = (self.organisms[actor_idx].x, self.organisms[actor_idx].y);
        let mut buf: Vec<usize> = Vec::with_capacity(16);
        spatial.query_into(ax as i32, ay as i32, radius, &mut buf);
        for &i in &buf {
            if i == actor_idx || !self.organisms[i].alive {
                continue;
            }
            let dist = ((self.organisms[i].x - ax).abs() + (self.organisms[i].y - ay).abs()) as i32;
            if dist > radius {
                continue;
            }
            let strength = 0.25 * (1.0 - dist as f32 / radius as f32);
            let ms = self.organisms[i].traits.memory_strength;
            match rtype {
                "food" => Organism::remember(&mut self.organisms[i].food_memory, x, y, strength, ms),
                "water" => Organism::remember(&mut self.organisms[i].water_memory, x, y, strength, ms),
                "danger" => Organism::remember(&mut self.organisms[i].danger_memory, x, y, strength, ms),
                _ => {}
            }
        }
    }

    pub(crate) fn tick_ancestral_recognition(&mut self) {
        const ANCIENT_AFTER_DAYS: u64 = 10;
        const RECOG_RADIUS: f32 = 5.0;
        const ORGS_TO_CHECK: usize = 6;
        const COOLDOWN_TICKS: u64 = 1800;

        let now = self.tick_count;
        let ancient_cutoff = now as i32 - (ANCIENT_AFTER_DAYS * DAY_LENGTH) as i32;

        let alive_indices: Vec<usize> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive)
            .map(|(i, _)| i)
            .collect();
        if alive_indices.is_empty() {
            return;
        }

        for _ in 0..ORGS_TO_CHECK {
            let idx = alive_indices[self.rng.random_range(0..alive_indices.len())];
            if now.saturating_sub(self.organisms[idx].last_ancestral_thought) < COOLDOWN_TICKS {
                continue;
            }
            let org_lid = self.organisms[idx].lineage_id;
            let ox = self.organisms[idx].x;
            let oy = self.organisms[idx].y;
            let Some(samples) = self.tribes.lineage_centroid_history.get(org_lid.as_str()) else {
                continue;
            };
            let mut matched: Option<i32> = None;
            for s in samples.iter() {
                if s[0] >= ancient_cutoff {
                    break;
                }
                let dx = ox - s[1] as f32;
                let dy = oy - s[2] as f32;
                if dx * dx + dy * dy <= RECOG_RADIUS * RECOG_RADIUS {
                    matched = Some(s[0]);
                    break;
                }
            }
            if let Some(sample_tick) = matched {
                let age_days = (now as i32 - sample_tick) / DAY_LENGTH as i32;
                let thought = if age_days >= 30 {
                    "ancestors walked here"
                } else if age_days >= 20 {
                    "our grandparents' land"
                } else {
                    "the elders mentioned this place"
                };
                self.organisms[idx].thought = thought.to_string();
                self.organisms[idx].last_ancestral_thought = now;
            }
        }
    }

    pub(crate) fn sample_lineage_centroids(&mut self) {
        let mut sums: HashMap<&str, (f32, f32, u32)> = HashMap::default();
        for o in self.organisms.iter().filter(|o| o.alive) {
            let e = sums.entry(o.lineage_id.as_str()).or_insert((0.0, 0.0, 0));
            e.0 += o.x;
            e.1 += o.y;
            e.2 += 1;
        }
        let tick = self.tick_count as i32;
        let alive_lineages: HashSet<String> = sums.keys().map(|s| s.to_string()).collect();
        for (lid_str, (sx, sy, n)) in sums {
            if n == 0 {
                continue;
            }
            let cx = (sx / n as f32) as i32;
            let cy = (sy / n as f32) as i32;
            let entry = self
                .tribes
                .lineage_centroid_history
                .entry(lid_str.to_string())
                .or_default();
            entry.push_back([tick, cx, cy]);
            if entry.len() > 60 {
                entry.pop_front();
            }
            // Stamp the ancestral home the first time we ever see
            // this lineage. Never overwritten - even when the last
            // living member is 200 tiles away, the home stays
            // anchored to where the lineage was born.
            self.tribes
                .lineage_homes
                .entry(lid_str.to_string())
                .or_insert([cx, cy, 30]);
        }
        let cutoff = tick - 30 * DAY_LENGTH as i32;
        self.tribes.lineage_centroid_history.retain(|lid, samples| {
            if alive_lineages.contains(lid) {
                return true;
            }
            samples.back().map(|s| s[0] >= cutoff).unwrap_or(false)
        });
    }

    pub(crate) fn inherit_era(&mut self, parent: &str, child: &str) {
        let Some(era) = self.tribes.lineage_eras.get(parent).copied() else {
            return;
        };
        // Migrants retain personal discoveries. A newly independent town has
        // no claim to the parent's roads, public services or launch history.
        let owner = crate::intern::Sym::from(child);
        let supported = crate::sim::tribes::eras::LADDER
            .iter()
            .copied()
            .rev()
            .find(|&candidate| candidate <= era && self.infrastructure_gaps(owner, candidate).is_empty())
            .unwrap_or(crate::sim::tribes::eras::Era::PreStone);
        if supported != era {
            self.tribes.lineage_eras.insert(owner, supported);
            self.tribes.lineage_era_since.insert(owner, self.tick_count);
            self.tribes.historical_eras.shift_remove(&owner);
            return;
        }
        let since = self
            .tribes
            .lineage_era_since
            .get(parent)
            .copied()
            .unwrap_or(self.tick_count);
        self.tribes.lineage_eras.insert(child.into(), era);
        self.tribes.lineage_era_since.insert(child.into(), since);
        if let Some(progress) = self.tribes.historical_eras.get(parent).copied() {
            self.tribes.historical_eras.insert(child.into(), progress);
        }
    }

    // Only a lineage that actually lost a post-Space era can recover it.
    // Rebuilding takes one season per familiar step. The frontier still costs
    // the full stay, and all physical and discovery gates apply throughout.
    pub(crate) fn recovering_era(
        &self,
        owner: crate::intern::Sym,
        current: crate::sim::tribes::eras::Era,
    ) -> bool {
        current >= crate::sim::tribes::eras::Era::Space
            && self
                .tribes
                .recovery_ceiling
                .get(&owner)
                .is_some_and(|&peak| current < peak)
    }

    pub(crate) fn update_lineage_eras(&mut self) {
        use crate::sim::tribes::eras::{next_era_step, Era};
        let mut agg: HashMap<crate::intern::Sym, (Vec<u64>, usize)> = HashMap::default();
        for org in self.organisms.iter().filter(|o| o.alive) {
            let entry = agg.entry(org.lineage_id).or_insert_with(|| (Vec::new(), 0));
            entry.1 += 1;
            let known = org.knowledge.discoveries().known();
            if entry.0.len() < known.len() {
                entry.0.resize(known.len(), 0);
            }
            for (all, &theirs) in entry.0.iter_mut().zip(known) {
                *all |= theirs;
            }
        }
        let world_population: usize = agg.values().map(|(_, population)| *population).sum();
        let mut max_era: Option<Era> = None;
        let alive_lineages: HashSet<crate::intern::Sym> = agg.keys().copied().collect();
        for (lid, (discoveries, _lineage_population)) in agg.iter() {
            let prev = self
                .tribes
                .lineage_eras
                .get(lid)
                .copied()
                .unwrap_or(Era::PreStone);
            let knows = |name: &str| {
                let id = crate::organism::organism::discovery_id(name);
                discoveries
                    .get(id as usize / 64)
                    .is_some_and(|word| word & (1 << (id % 64)) != 0)
            };
            let now = self.tick_count;
            let entered = *self.tribes.lineage_era_since.entry(*lid).or_insert(now);
            let recovering = self.recovering_era(*lid, prev);
            let step = if recovering {
                prev.advance().filter(|target| {
                    now.saturating_sub(entered) >= crate::sim::config::SEASON_LENGTH
                        && target.is_met(knows, world_population, self.population_limit())
                })
            } else {
                next_era_step(
                    prev,
                    entered,
                    now,
                    knows,
                    world_population,
                    self.population_limit(),
                )
            };
            let mut step = step.filter(|&target| self.infrastructure_gaps(*lid, target).is_empty());
            // Give repairs a full year. A prolonged outage lowers the supported
            // era without erasing discoveries, so rebuilding can restore it.
            let failing = prev >= Era::Industrial && !self.infrastructure_gaps(*lid, prev).is_empty();
            if !failing && !recovering && crate::sim::tribes::eras::history::ages(prev).is_some() {
                let mut progress = self.tribes.historical_eras.get(lid).copied().unwrap_or_default();
                let has_city = crate::sim::tribes::eras::history::city_age(prev).is_some();
                // The city ages must remain supported continuously. A lost
                // service returns the town to its last discovery until rebuilt.
                if has_city && progress.index >= 4 && step.is_none() {
                    progress.index = 3;
                    self.tribes.historical_eras.insert(*lid, progress);
                }
                let ready = progress.next(prev).is_some_and(|age| {
                    if has_city && progress.index >= 3 {
                        return step.is_some();
                    }
                    if progress.remaining(prev, entered, now) > 0 || !knows(age.discovery) {
                        return false;
                    }
                    age.evidence().is_empty()
                        || !self
                            .infrastructure_gaps(*lid, prev.advance().unwrap())
                            .iter()
                            .any(|gap| age.evidence().contains(gap))
                });
                if let Some(age) = progress.advance(prev, entered, now, |d| ready && knows(d)) {
                    self.tribes.historical_eras.insert(*lid, progress);
                    let name = self
                        .tribes
                        .lineage_names
                        .get(lid.as_str())
                        .cloned()
                        .unwrap_or_else(|| lid.to_string());
                    push_event(
                        &mut self.events,
                        now,
                        "era_advance",
                        &name,
                        &if has_city && progress.index >= 4 {
                            format!(
                                "{name} entered the {} era with its town services in place.",
                                age.name
                            )
                        } else {
                            format!(
                                "{name} entered the {} era after discovering {}.",
                                age.name,
                                age.discovery.replace('_', " ")
                            )
                        },
                    );
                    let home = self.chronicle_home(lid);
                    self.chronicle(lid, "era", None, Some(age.name), home);
                }
                if !progress.finished(prev, entered, now) {
                    step = None;
                }
            }
            let step = if failing {
                let since = *self.tribes.infrastructure_loss_since.entry(*lid).or_insert(now);
                if now.saturating_sub(since) >= crate::sim::cosmos::YEAR_LENGTH_TICKS {
                    self.tribes.infrastructure_loss_since.shift_remove(lid);
                    crate::sim::tribes::eras::LADDER
                        .iter()
                        .copied()
                        .rev()
                        .find(|&e| e < prev && self.infrastructure_gaps(*lid, e).is_empty())
                } else {
                    None
                }
            } else {
                self.tribes.infrastructure_loss_since.shift_remove(lid);
                step
            };
            let new_era = step.unwrap_or(prev);
            if step.is_some() {
                self.tribes.historical_eras.shift_remove(lid);
                self.tribes.lineage_era_since.insert(*lid, now);
                self.reset_lineage_branch(*lid);
                let lname = self
                    .tribes
                    .lineage_names
                    .get(lid.as_str())
                    .cloned()
                    .unwrap_or_else(|| lid.to_string());
                let detail = format!(
                    "{} entered the {} era: {}",
                    lname,
                    new_era.name(),
                    new_era.flavour()
                );
                if self
                    .tribes
                    .recovery_ceiling
                    .get(lid)
                    .is_some_and(|&peak| new_era >= peak)
                {
                    self.tribes.recovery_ceiling.shift_remove(lid);
                }
                if new_era < prev {
                    if prev > Era::Space {
                        let peak = self.tribes.recovery_ceiling.entry(*lid).or_insert(prev);
                        *peak = (*peak).max(prev);
                    }
                    let lost = self.infrastructure_gaps(*lid, prev).join(", ");
                    push_event(
                        &mut self.events,
                        now,
                        "era_decline",
                        &lname,
                        &format!(
                            "{lname} fell back to {} after a year without the infrastructure for {} ({lost}).",
                            new_era.name(),
                            prev.name()
                        ),
                    );
                } else {
                    push_event(&mut self.events, self.tick_count, "era_advance", &lname, &detail);
                }
                let home = self.chronicle_home(lid);
                self.chronicle(lid, "era", None, Some(new_era.name()), home);
            }
            self.tribes.lineage_eras.insert(*lid, new_era);
            max_era = Some(match max_era {
                Some(m) => {
                    if new_era > m {
                        new_era
                    } else {
                        m
                    }
                }
                None => new_era,
            });
        }
        self.tribes
            .lineage_eras
            .retain(|k, _| alive_lineages.contains(k.as_str()));
        self.tribes
            .lineage_era_since
            .retain(|k, _| alive_lineages.contains(k.as_str()));
        self.tribes
            .recovery_ceiling
            .retain(|k, _| alive_lineages.contains(k));
        self.tribes
            .historical_eras
            .retain(|k, _| alive_lineages.contains(k));
        self.tribes
            .infrastructure_loss_since
            .retain(|k, _| alive_lineages.contains(k));
        if let Some(m) = max_era {
            let mname = m.name().to_string();
            if mname != self.current_era {
                self.history.era_history.push_back(EraEntry {
                    tick: self.tick_count,
                    era: mname.clone(),
                });
                if self.history.era_history.len() > 60 {
                    self.history.era_history.pop_front();
                }
                push_event(
                    &mut self.events,
                    self.tick_count,
                    "era",
                    "world",
                    &format!("the {} era begins: {}", mname, m.flavour()),
                );
                self.current_era = mname;
            }
        }
    }
}
