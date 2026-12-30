use super::*;
use crate::sim::farming::agriculture::plough_for;

impl Simulation {
    pub(super) fn state_frame_inner(
        &mut self,
        vp_cx: i32,
        vp_cy: i32,
        force_full: bool,
        include_cold: bool,
    ) -> FramePayload {
        let needs_slow = self.wire.needs_summary(self.tick_count);
        if needs_slow {
            let alive_lineages: crate::hashing::FxHashSet<String> = self
                .organisms
                .iter()
                .filter(|o| o.alive)
                .map(|o| o.lineage_id.to_string())
                .collect();

            let mut att_totals: HashMap<(String, String), (f32, u32)> = HashMap::default();
            for org in self.organisms.iter().filter(|o| o.alive) {
                for (other_lid, &att) in org.conflict.attitudes() {
                    if alive_lineages.contains(other_lid.as_str()) {
                        let key = if org.lineage_id < *other_lid {
                            (org.lineage_id.to_string(), other_lid.to_string())
                        } else {
                            (other_lid.to_string(), org.lineage_id.to_string())
                        };
                        let e = att_totals.entry(key).or_insert((0.0, 0));
                        e.0 += att;
                        e.1 += 1;
                    }
                }
            }
            let tribal_relations = serde_json::to_value(
                att_totals
                    .into_iter()
                    .filter(|(_, (_, cnt))| *cnt > 0)
                    .map(|((a, b), (sum, cnt))| {
                        let avg = sum / cnt as f32;
                        let status = if avg > 0.3 {
                            "ally"
                        } else if avg < -0.3 {
                            "rivals"
                        } else {
                            "neutral"
                        };
                        json!({ "a": a, "b": b,
                                 "attitude": (avg * 100.0).round() / 100.0, "status": status })
                    })
                    .collect::<Vec<_>>(),
            )
            .unwrap();

            self.wire.cache_relations(tribal_relations);
            let mut lineage_sizes: HashMap<String, usize> = HashMap::default();
            for org in self.organisms.iter().filter(|o| o.alive) {
                *lineage_sizes.entry(org.lineage_id.to_string()).or_insert(0) += 1;
            }
            let lineage_sizes = serde_json::to_value(
                lineage_sizes
                    .into_iter()
                    .map(|(id, count)| json!({"id": id, "count": count}))
                    .collect::<Vec<_>>(),
            )
            .unwrap();

            self.wire.cache_sizes(lineage_sizes);
            // Compute contested tiles: any tile claimed by 2+ lineages
            let mut tile_claim_count: HashMap<(i32, i32), u32> = HashMap::default();
            for tiles in self.settlements.territory().values() {
                for &tile in tiles {
                    *tile_claim_count.entry(tile).or_insert(0) += 1;
                }
            }
            let contested: Vec<[i32; 2]> = tile_claim_count
                .into_iter()
                .filter(|(_, c)| *c >= 2)
                .map(|((x, y), _)| [x, y])
                .collect();
            let territory = serde_json::json!({
                "claimed": self.settlements.territory().iter()
                    .map(|(lid, tiles)| {
                        let pts: Vec<[i32;2]> = tiles.iter().map(|&(x,y)| [x,y]).collect();
                        json!({"lid": lid, "tiles": pts})
                    }).collect::<Vec<_>>(),
                "contested": contested,
            });

            self.wire.finish_summary(territory, self.tick_count);
        }

        let include_static = self.wire.include_static(self.tick_count, include_cold);
        // Tiles flip somewhere (food, fire, flood) between nearly every pair of static frames, so
        // they ride along with the static layers rather than being diffed.
        let include_tiles = include_static;
        let (vp_w, vp_h) = (crate::world::grid::VP_W, crate::world::grid::VP_H);
        let include_terrain = include_cold;
        let mut grid_json = self.grid.to_json_viewport(
            vp_cx,
            vp_cy,
            vp_w,
            vp_h,
            include_tiles,
            include_static,
            include_terrain,
        );
        if let Some(roads) = grid_json.roads.as_mut() {
            let mut grades = self.transport.roads().grades();
            // Give the plaza and residential streets their local surface, even
            // when another tribe has taken the world into a later era.
            for town in self.settlements.towns().iter().filter(|t| t.planned) {
                let era = self.era(town.lineage.as_str());
                let surface = if era >= crate::sim::tribes::eras::Era::Modern {
                    3
                } else if era >= crate::sim::tribes::eras::Era::Classical {
                    2
                } else {
                    1
                };
                town.each_reserved_tile(|x, y| {
                    if crate::world::grid::WorldGrid::in_bounds(x, y) {
                        let grade = grades
                            .entry(crate::world::grid::WorldGrid::idx(x, y))
                            .or_default();
                        *grade = (*grade).max(surface);
                    }
                });
            }
            if !grades.is_empty() {
                for cell in roads.iter_mut() {
                    let x = grid_json.origin_x + i32::from(cell[1]);
                    let y = grid_json.origin_y + i32::from(cell[0]);
                    if !crate::world::grid::WorldGrid::in_bounds(x, y) {
                        continue;
                    }
                    if let Some(&grade) = grades.get(&crate::world::grid::WorldGrid::idx(x, y)) {
                        cell[2] |= u16::from(grade) << 8;
                    }
                }
            }
        }
        // The structure layer wears a little every tick but only a few dozen cells change their
        // percent, so a hot frame sends just those; full and periodic static frames carry the
        // whole layer (which also heals a client that dropped a frame). The deep full a joiner is
        // handed (`include_cold`) is not on the broadcast stream, so it leaves the base alone.
        {
            let window = (
                grid_json.origin_x,
                grid_json.origin_y,
                grid_json.width,
                grid_json.height,
            );
            let cells = grid_json.structure.take().unwrap_or_default();
            let base = self.wire.structure_base(window, force_full, include_static);
            match base {
                Some(previous) => {
                    let delta = crate::world::grid::structure_delta(previous, &cells);
                    grid_json.structure_delta = Some(delta);
                    self.wire.sent_structure(window, cells);
                }
                None => {
                    if !include_cold {
                        self.wire.sent_structure(window, cells.clone());
                    }
                    grid_json.structure = Some(cells);
                }
            }
        }
        let include_all_entities =
            force_full || crate::sim::beat::falls(self.tick_count, 120) || self.tick_count <= 1;
        // When the viewport spans the whole world (the current config),
        // the centroid-centered window can slide off the map and filter
        // out entities that are still on the canvas. Compute the actual
        // visible AABB and clamp it to world bounds so we never drop
        // entities the client needs to render.
        let half_w = crate::world::grid::VP_W as i32 / 2 + 8;
        let half_h = crate::world::grid::VP_H as i32 / 2 + 8;
        let left = (vp_cx - half_w).max(-8);
        let right = (vp_cx + half_w).min(crate::world::grid::WIDTH as i32 + 8);
        let top = (vp_cy - half_h).max(-8);
        let bottom = (vp_cy + half_h).min(crate::world::grid::HEIGHT as i32 + 8);
        let full_world_vp = crate::world::grid::VP_W >= crate::world::grid::WIDTH
            && crate::world::grid::VP_H >= crate::world::grid::HEIGHT;
        let in_view = |x: f32, y: f32| {
            if full_world_vp {
                return true;
            }
            let x = x as i32;
            let y = y as i32;
            x >= left && x <= right && y >= top && y <= bottom
        };
        let per_org_cold = include_cold;
        use crate::organism::organism::OrgsHotSoa;
        let mut payload = if include_all_entities {
            let mut organisms_json: Vec<serde_json::Value> = Vec::with_capacity(self.organisms.len());
            for o in self.organisms.iter() {
                if o.alive {
                    organisms_json.push(o.to_frame_json_value_with(per_org_cold));
                }
            }
            let mut animals_json: Vec<serde_json::Value> = Vec::with_capacity(self.wildlife.animals().len());
            for a in self.wildlife.animals().iter() {
                animals_json.push(serde_json::to_value(a.to_json(self.tick_count)).unwrap());
            }
            self.entity_head(
                grid_json,
                HeadOrganisms::Full(organisms_json),
                serde_json::Value::Array(animals_json),
                true,
            )
        } else {
            let mut soa = OrgsHotSoa::with_capacity(self.organisms.len() / 2);
            let lookahead = *LOOKAHEAD_TICKS;
            // `soa.push` takes `&mut Organism` because it clears
            // `thought_dirty` after emitting the change. That's fine
            // - `state_frame_inner` already holds `&mut self`.
            for o in self.organisms.iter_mut() {
                if o.alive && in_view(o.x, o.y) {
                    soa.push(o, lookahead);
                }
            }
            let mut animals_json: Vec<serde_json::Value> = Vec::with_capacity(self.wildlife.animals().len());
            for a in self.wildlife.animals().iter() {
                if in_view(a.x, a.y) {
                    animals_json.push(serde_json::to_value(a.to_json(self.tick_count)).unwrap());
                }
            }
            self.entity_head(
                grid_json,
                HeadOrganisms::Hot(Box::new(soa)),
                serde_json::Value::Array(animals_json),
                false,
            )
        };
        if include_cold {
            if let Some(obj) = payload.as_object_mut() {
                obj.insert(
                    "lineage_words".to_string(),
                    serde_json::Value::Object(lineage_words(&self.organisms)),
                );
            }
        }
        if let Some(obj) = payload.as_object_mut() {
            let moored: Vec<((i32, i32), &str)> = self
                .transport
                .vehicles()
                .iter()
                .filter_map(|v| v.harbour.map(|h| (h, v.owner_lineage.as_str())))
                .collect();
            let mut piers = crate::sim::transport::harbours::piers_at_each(self, &moored).into_iter();
            obj.insert("vehicles".into(), serde_json::Value::Array(self.transport.vehicles().iter().map(|v| json!({
                "id": v.id, "kind": v.kind.name(), "x": v.x, "y": v.y,
                "rider_id": v.occupants.first(), "building": self.tick_count < v.ready_tick && !v.occupants.is_empty() && v.rail_line.is_none(),
                // The owner's era picks the hull the boat is drawn with; cargo is the goods on deck.
                "era": self.era(&v.owner_lineage).name(), "cargo": v.cargo,
                // A boat with a voyage to make is under way (its wake shows); a fishing boat is moored at its harbour.
                "sailing": !v.route.is_empty(), "harbour": v.harbour.map(|(x, y)| json!([x, y])),
                // The piers of the owner's harbour: one for each berth a boat can moor at (see `tech/ports.rs`).
                "piers": v.harbour.and_then(|_| piers.next()),
                // The way to the dry land beside the harbour: a pier runs that way.
                "shore": v.harbour.and_then(|h| crate::sim::transport::fleet::harbour_shore(&self.grid, h)).map(|(dx, dy)| json!([dx, dy])),
                // Everyone aboard after the first (who is `rider_id`), and a ferry's two landings with the way to each shore.
                "passenger_ids": v.occupants.iter().skip(1).collect::<Vec<_>>(),
                // A train's next track cell: its heading (see `tech/railways.rs`).
                "next": if v.rail_line.is_some() { self.train_next_cell(v).map(|(x, y)| json!([x, y])) } else { v.route.last().map(|&(x, y)| json!([x, y])) },
                "ferry": v.ferry.map(|f| json!([
                    {"at": [f.a.0, f.a.1], "shore": crate::sim::transport::fleet::harbour_shore(&self.grid, f.a)},
                    {"at": [f.b.0, f.b.1], "shore": crate::sim::transport::fleet::harbour_shore(&self.grid, f.b)}
                ]))
            })).collect()));
            // Remains of prey, where birds gather: a few at a time, so the list is short.
            obj.insert(
                "carcasses".into(),
                serde_json::Value::Array(
                    self.wildlife
                        .carcasses()
                        .iter()
                        .map(|c| {
                            json!({
                                "x": c.x, "y": c.y, "kind": c.kind.name(), "age": c.age, "picked": c.picked
                            })
                        })
                        .collect(),
                ),
            );
            obj.insert(
                "population_limit".to_string(),
                serde_json::to_value(self.population_limit()).unwrap(),
            );
            // Campaigns are live player-facing state. Sending this small map
            // on every frame avoids a short objective completing or expiring
            // entirely between deep/cold snapshots.
            obj.insert("lineage_strategies".to_string(), lineage_strategy_payload(self));
            obj.insert(
                "hard_winter".to_string(),
                serde_json::Value::Bool(self.nature.hard_winter()),
            );
            obj.insert(
                "hard_winter_ahead".to_string(),
                serde_json::Value::Bool(self.nature.hard_winter_ahead()),
            );
            // Sickness going round now, so the header can warn of it. Past outbreaks stay in the history.
            obj.insert(
                "active_outbreaks".to_string(),
                serde_json::Value::Array(
                    self.health
                        .ongoing(self.tick_count)
                        .map(|o| {
                            json!({
                                "kind": o.kind.name(),
                                "started": o.started_tick,
                                "x": o.epicenter[0],
                                "y": o.epicenter[1],
                                "affected": o.affected_count,
                                "deaths": o.deaths,
                            })
                        })
                        .collect(),
                ),
            );
            // How much industry has warmed the world, in hundredths of a degree.
            obj.insert(
                "warming".to_string(),
                serde_json::Value::from(self.farming.land().warming.min(250)),
            );
            // Prayers are the player's to-do list; they must never lag.
            let now = self.tick_count;
            let prayers: Vec<serde_json::Value> = self
                .divine
                .prayers()
                .active
                .iter()
                .map(|p| {
                    json!({
                        "id": p.id,
                        "lineage_id": p.lineage,
                        "tribe": self.tribes.names().get(p.lineage.as_str()).cloned().unwrap_or_default(),
                        "kind": p.kind.name(),
                        "x": p.x,
                        "y": p.y,
                        "created": p.created,
                        "expires": p.expires,
                    })
                })
                .collect();
            obj.insert("prayers".to_string(), serde_json::Value::Array(prayers));
            obj.insert(
                "faith".to_string(),
                json!({
                    "by_lineage": self.divine.prayers().faith,
                    "encounters":self.divine.prayers().encounters,
                    "costs": crate::sim::divine::favours::COSTS.iter().copied().collect::<std::collections::BTreeMap<_, _>>(),
                    "answered": self.divine.prayers().answered,
                    "forsaken": self.divine.prayers().forsaken,
                    "blessed": self.divine.prayers().blessed_until.iter().filter(|(_, &t)| now < t).map(|(l, _)| l).collect::<Vec<_>>(),
                    "despairing": self.divine.prayers().despair_until.iter().filter(|(_, &t)| now < t).map(|(l, _)| l).collect::<Vec<_>>(),
                }),
            );
            // Tribes waiting for one of three gifts, and the gifts each tribe lives by.
            let named = |boons: &[crate::sim::divine::boons::Boon]| -> Vec<&'static str> {
                boons.iter().map(|b| b.name()).collect()
            };
            let boons = self.divine.boons();
            obj.insert(
                "gifts".to_string(),
                json!({
                    "offers": boons.offers.iter().map(|o| json!({
                        "lineage_id": o.lineage,
                        "age": o.age,
                        "options": named(&o.options),
                        "made": o.made,
                        "expires": o.expires,
                    })).collect::<Vec<_>>(),
                    "held": boons.held.iter().map(|(l, held)| (l.as_str(), named(held))).collect::<std::collections::BTreeMap<_, _>>(),
                }),
            );
            // Disasters on their way, with where they will strike and when.
            obj.insert(
                "omens".to_string(),
                serde_json::Value::Array(
                    self.nature
                        .omens()
                        .iter()
                        .map(|o| {
                            json!({
                                "kind": o.kind.name(),
                                "x": o.x,
                                "y": o.y,
                                "radius": o.radius,
                                "since": o.since,
                                "at": o.at,
                            })
                        })
                        .collect(),
                ),
            );
            // Each tribe's recent dead by cause, so the player can see why it shrinks.
            let mut losses = serde_json::Map::new();
            for (lineage, deaths) in self.divine.recent_deaths() {
                let mut by_cause = serde_json::Map::new();
                for &(at, cause) in deaths {
                    if now.saturating_sub(at) <= crate::sim::divine::peril::DEATH_WINDOW {
                        let n = by_cause.get(cause).and_then(|v| v.as_u64()).unwrap_or(0);
                        by_cause.insert(cause.to_string(), json!(n + 1));
                    }
                }
                if !by_cause.is_empty() {
                    losses.insert(lineage.clone(), serde_json::Value::Object(by_cause));
                }
            }
            obj.insert("tribe_losses".to_string(), serde_json::Value::Object(losses));
            obj.insert(
                "wards".to_string(),
                serde_json::Value::Array(
                    self.divine.wards()
                        .iter()
                        .filter(|w| now < w.until)
                        .map(|w| json!({"x": w.x, "y": w.y, "radius": w.radius, "cast": w.cast, "until": w.until}))
                        .collect(),
                ),
            );
            // Fallout a bomb left, while it lasts.
            obj.insert(
                "fallout".to_string(),
                serde_json::Value::Array(
                    self.nature.fallout()
                        .iter()
                        .filter(|f| now < f.until)
                        .map(|f| json!({"x": f.x, "y": f.y, "radius": f.radius, "cast": f.cast, "until": f.until}))
                        .collect(),
                ),
            );
            obj.insert(
                "smog".to_string(),
                serde_json::Value::Array(
                    self.nature.smoke()
                        .iter()
                        .filter(|s| s.strength > 0.05)
                        .map(|s| json!({"x": s.x, "y": s.y, "s": (f64::from(s.strength) * 100.0).round() / 100.0}))
                        .collect(),
                ),
            );
            // Water industry has fouled badly enough to sicken who drinks it, as [x, y, percent].
            obj.insert(
                "foul_water".to_string(),
                serde_json::Value::Array(
                    self.nature
                        .waters()
                        .fouled
                        .iter()
                        .filter(|f| f.level > crate::sim::nature::smog::LOOKS_FOUL)
                        .map(|f| json!([f.at[0], f.at[1], (f.level * 100.0).round() as u32]))
                        .collect(),
                ),
            );
            // Volcano cones, as [x, y, radius] in tiles (a handful, so they ride every frame of this block).
            obj.insert(
                "volcanoes".to_string(),
                serde_json::Value::Array(
                    self.grid
                        .all_volcanoes()
                        .map(|v| json!([v.x, v.y, v.r]))
                        .collect(),
                ),
            );
            obj.insert(
                "festivals".to_string(),
                serde_json::Value::Array(
                    self.culture
                        .festivals()
                        .iter()
                        .filter(|f| now < f.start_tick + u64::from(f.duration_ticks))
                        .map(|f| {
                            json!({
                                "name": f.name,
                                "kind": f.kind.name(),
                                "lineage_id": f.lineage_id,
                                "started": f.start_tick,
                                "ends": f.start_tick + u64::from(f.duration_ticks),
                                "x": f.center[0],
                                "y": f.center[1],
                            })
                        })
                        .collect(),
                ),
            );
            let mut peril: Vec<(&String, &crate::sim::divine::peril::Peril)> =
                self.divine.perils().iter().collect();
            peril.sort_by(|a, b| a.0.cmp(b.0));
            obj.insert(
                "tribes_in_peril".to_string(),
                serde_json::Value::Array(
                    peril
                        .into_iter()
                        .map(|(lineage, p)| {
                            json!({
                                "lineage_id": lineage,
                                "tribe": self.tribes.names().get(lineage).cloned().unwrap_or_default(),
                                "population": p.population,
                                "peak": p.peak,
                                "cause": p.cause.name(),
                                "since": p.since,
                            })
                        })
                        .collect(),
                ),
            );
            obj.insert(
                "lineage_strategy_history".to_string(),
                lineage_strategy_history_payload(self),
            );
            // What each tribe's people are working at, so its card can say what it is doing (read only).
            obj.insert("tribe_work".to_string(), lineage_work_payload(self));
            // Routes are small and caravans visibly move every tick, so they
            // belong in hot/delta frames rather than the once-per-cold-snapshot
            // economy payload. The private dispatch_state used for delayed
            // Q-learning credit never crosses this boundary.
            let trade_routes = self
                .economy
                .trade_routes()
                .iter()
                .map(|route| {
                    json!({
                        "id": route.id,
                        "lineage_a": route.lineage_a,
                        "lineage_b": route.lineage_b,
                        "a_center": route.a_center,
                        "b_center": route.b_center,
                        "established_tick": route.established_tick,
                        "last_dispatch_tick": route.last_dispatch_tick,
                        "deliveries": route.deliveries,
                        "volume": route.volume,
                        "way": route.way,
                        "agreement": crate::sim::adapters::economy::trade_agreement(
                            self,
                            &route.lineage_a,
                            &route.lineage_b,
                        ),
                        "embargoed": crate::sim::adapters::economy::road_closed_by_war(
                            self,
                            &route.lineage_a,
                            &route.lineage_b,
                        ),
                    })
                })
                .collect();
            obj.insert("trade_routes".to_string(), serde_json::Value::Array(trade_routes));
            let caravans = self
                .economy
                .caravans()
                .iter()
                .map(|caravan| {
                    json!({
                        "id": caravan.id,
                        "route_id": caravan.route_id,
                        "sender_lineage": caravan.sender_lineage,
                        "receiver_lineage": caravan.receiver_lineage,
                        "sender_org_id": caravan.sender_org_id,
                        "cargo": caravan.cargo,
                        "amount": caravan.amount,
                        "unit_price": caravan.unit_price,
                        "departed_tick": caravan.departed_tick,
                        "arrives_tick": caravan.arrives_tick,
                        "from": caravan.from,
                        "to": caravan.to,
                        "way": caravan.way,
                        "kind": caravan.kind.name(),
                    })
                })
                .collect();
            obj.insert("caravans".to_string(), serde_json::Value::Array(caravans));
            let alive: crate::hashing::FxHashSet<&str> = self
                .organisms
                .iter()
                .filter(|o| o.alive)
                .map(|o| o.id.as_str())
                .collect();
            let migrations: Vec<serde_json::Value> = self
                .settlements
                .migrations()
                .iter()
                .map(|m| {
                    let path: Vec<i32> = m.path.iter().flat_map(|&[x, y]| [x, y]).collect();
                    json!({
                        "id": m.id,
                        "lineage_id": m.lineage,
                        "host": m.host,
                        "cause": m.cause.name(),
                        "people": m.members.iter().filter(|id| alive.contains(id.as_str())).count(),
                        "members": m.members,
                        "from": m.from,
                        "to": m.to,
                        "path": path,
                        "departed_tick": m.departed,
                    })
                })
                .collect();
            obj.insert("migrations".to_string(), serde_json::Value::Array(migrations));
            // The land goods each tribe holds, summed over its living people, so
            // the tribe card can name what its ground has given it.
            // Tribes are gathered by their interned name's address, then sorted by name as before.
            let mut by_tribe: crate::hashing::FxHashMap<
                usize,
                (&str, std::collections::BTreeMap<&str, u32>),
            > = crate::hashing::FxHashMap::default();
            for org in self.organisms.iter().filter(|org| org.alive) {
                for (good, &held) in org.belongings.goods() {
                    if held > 0 {
                        let total = by_tribe
                            .entry(org.lineage_id.addr())
                            .or_insert_with(|| (org.lineage_id.as_str(), Default::default()))
                            .1
                            .entry(good.as_str())
                            .or_insert(0);
                        *total += u32::from(held);
                    }
                }
            }
            let land_goods: std::collections::BTreeMap<&str, std::collections::BTreeMap<&str, u32>> =
                by_tribe.into_values().collect();
            obj.insert(
                "land_goods".to_string(),
                serde_json::to_value(&land_goods).unwrap_or_default(),
            );
            obj.insert(
                "trade_income".to_string(),
                serde_json::to_value(self.economy.trade_income()).unwrap_or_default(),
            );
            obj.insert(
                "trade_barter".to_string(),
                serde_json::to_value(self.economy.trade_barter()).unwrap_or_default(),
            );
            obj.insert(
                "specialties".to_string(),
                serde_json::to_value(self.economy.specialties()).unwrap_or_default(),
            );
        }
        // Every full frame, the periodic ones too: these go with the people's own facts, which can name a
        // faith founded, or a leader raised, since the client joined. Wars start and end between a client's
        // deep snapshots.
        if include_all_entities {
            if let Some(obj) = payload.as_object_mut() {
                let gov_json: Vec<serde_json::Value> = self
                    .tribes
                    .governments()
                    .values()
                    .map(|g| {
                        json!({
                            "lineage_id": g.lineage_id,
                            "kind": g.kind.name(),
                            "leader_id": g.leader_id,
                            "treasury": g.treasury,
                            "tax_rate": g.tax_rate,
                            "laws": g.laws.iter().map(|l| l.kind.name()).collect::<Vec<_>>(),
                        })
                    })
                    .collect();
                obj.insert("governments".to_string(), serde_json::Value::Array(gov_json));
                let religions_json: Vec<serde_json::Value> = self
                    .culture
                    .religions()
                    .iter()
                    .map(|r| {
                        json!({
                            "id": r.id, "kind": r.kind.name(), "name": r.name,
                            "founder_lineage": r.founder_lineage, "adherents": r.adherents,
                        })
                    })
                    .collect();
                obj.insert("religions".to_string(), serde_json::Value::Array(religions_json));
                obj.insert("relation_reasons".to_string(), self.relation_reasons_json());
                obj.insert("wars".to_string(), self.wars_json());
                obj.insert("lineage_unrest".to_string(), self.unrest_json());
            }
        }
        if include_cold {
            if let Some(obj) = payload.as_object_mut() {
                obj.insert(
                    "world_mods".to_string(),
                    serde_json::to_value(&self.divine.mods().mods).unwrap_or_default(),
                );
                obj.insert("events".to_string(), serde_json::to_value(&self.events).unwrap());
                obj.insert(
                    "history".to_string(),
                    serde_json::to_value(&self.history).unwrap(),
                );
                obj.insert(
                    "story_history".to_string(),
                    serde_json::to_value(self.story_history.iter().rev().take(120).collect::<Vec<_>>())
                        .unwrap(),
                );
                // Tail-only pop_history: only the most recent 60
                // samples make it to the wire. The full ring buffer
                // is kept server-side for trend analysis, but the
                // client only graphs the tail.
                let start = self.pop_history.len().saturating_sub(60);
                let tail: Vec<&[u64; 2]> = self.pop_history.iter().skip(start).collect();
                obj.insert("pop_history".to_string(), serde_json::to_value(&tail).unwrap());
                obj.insert(
                    "tribal_relations".to_string(),
                    self.wire.tribal_relations().clone(),
                );
                obj.insert("lineage_sizes".to_string(), self.wire.lineage_sizes().clone());
                obj.insert(
                    "goals".to_string(),
                    serde_json::to_value(self.divine.goals().statuses()).unwrap(),
                );
                obj.insert(
                    "difficulty".to_string(),
                    json!(self.divine.goals().difficulty.name()),
                );
                obj.insert("lost_tick".to_string(), json!(self.divine.goals().lost_tick));
                obj.insert("territory".to_string(), self.wire.territory().clone());
                obj.insert(
                    "lineage_names".to_string(),
                    serde_json::to_value(self.tribes.names()).unwrap(),
                );
                obj.insert("lineage_lore".to_string(), lineage_lore(self));
                // Each tribe's own history, for its card, dead tribes included (see `simulation/tribe_chronicle.rs`).
                obj.insert("tribe_chronicle".to_string(), tribe_chronicle_payload(self));
                obj.insert(
                    "lineage_centroid_history".to_string(),
                    serde_json::to_value(self.tribes.centroids()).unwrap(),
                );
                obj.insert(
                    "lineage_homes".to_string(),
                    serde_json::to_value(self.tribes.homes()).unwrap(),
                );
                obj.insert(
                    "current_era".to_string(),
                    serde_json::to_value(&self.current_era).unwrap(),
                );
                let eras_json: Vec<serde_json::Value> = self
                    .tribes
                    .eras()
                    .iter()
                    .map(|(lid, era)| json!({ "lineage_id": lid, "era_name": era.name() }))
                    .collect();
                obj.insert("lineage_eras".to_string(), serde_json::Value::Array(eras_json));
                let branches: std::collections::BTreeMap<&str, &str> = self
                    .tribes
                    .branches()
                    .iter()
                    .filter_map(|(lid, state)| state.branch.map(|b| (lid.as_str(), b.name)))
                    .collect();
                obj.insert(
                    "lineage_branches".to_string(),
                    serde_json::to_value(&branches).unwrap_or_default(),
                );
                let inequality: Vec<serde_json::Value> =
                    crate::sim::adapters::economy::wealth_gaps(&self.organisms)
                        .into_iter()
                        .map(|(lid, gini, people)| {
                            json!({ "lineage_id": lid, "gini": (gini * 1000.0).round() / 1000.0, "people": people })
                        })
                        .collect();
                obj.insert(
                    "lineage_inequality".to_string(),
                    serde_json::Value::Array(inequality),
                );
                obj.insert("labor".to_string(), json!(self.economy.markets()));
                // Grain in each tribe's granaries, for the tribe card and the trade agent.
                let stores: Vec<serde_json::Value> =
                    crate::sim::settlements::village_stores::food_stores(self)
                        .into_iter()
                        .map(|(lid, stock)| json!({ "lineage_id": lid, "stock": stock }))
                        .collect();
                obj.insert(
                    "lineage_food_stores".to_string(),
                    serde_json::Value::Array(stores),
                );
                // Loaves in each tribe's bakeries, for the tribe card.
                let bread: Vec<serde_json::Value> =
                    crate::sim::settlements::village_stores::bread_stores(self)
                        .into_iter()
                        .map(|(lid, loaves)| json!({ "lineage_id": lid, "loaves": loaves }))
                        .collect();
                obj.insert(
                    "lineage_bread_stores".to_string(),
                    serde_json::Value::Array(bread),
                );
                // Livestock each tribe keeps in its pens, for the tribe card.
                let mut herds: std::collections::BTreeMap<String, u32> = std::collections::BTreeMap::new();
                for a in self.wildlife.animals().iter().filter(|a| a.alive && a.is_kept()) {
                    if let Some(owner) = a.keeper.as_deref() {
                        *herds.entry(owner.to_string()).or_insert(0) += 1;
                    }
                }
                let livestock: Vec<serde_json::Value> = herds
                    .into_iter()
                    .map(|(lid, head)| json!({ "lineage_id": lid, "head": head }))
                    .collect();
                obj.insert(
                    "lineage_livestock".to_string(),
                    serde_json::Value::Array(livestock),
                );
                let mut crime_rows: Vec<(&String, &crate::sim::tribes::crime::CrimeTally)> =
                    self.tribes.crime().iter().filter(|(_, t)| t.thefts > 0).collect();
                crime_rows.sort_by(|a, b| a.0.cmp(b.0));
                let crime: Vec<serde_json::Value> = crime_rows
                    .into_iter()
                    .map(|(lid, t)| {
                        json!({ "lineage_id": lid, "thefts": t.thefts, "murders": t.murders, "punished": t.punished })
                    })
                    .collect();
                obj.insert("lineage_crime".to_string(), serde_json::Value::Array(crime));
                let generations: Vec<serde_json::Value> = {
                    let mut oldest: HashMap<String, u32> = HashMap::default();
                    for o in self
                        .organisms
                        .iter()
                        .filter(|o| o.alive && !o.lineage_id.is_empty())
                    {
                        let shown = crate::sim::people::generations::shown_generation(o.generation);
                        let e = oldest.entry(o.lineage_id.to_string()).or_insert(0);
                        *e = (*e).max(shown);
                    }
                    let mut rows: Vec<(String, u32, u32)> = oldest
                        .into_iter()
                        .map(|(lid, oldest)| {
                            let lived = self.tribes.generations().get(&lid).copied().unwrap_or(oldest);
                            (lid, oldest, lived.max(oldest))
                        })
                        .collect();
                    rows.sort_by(|a, b| a.0.cmp(&b.0));
                    rows.into_iter()
                        .map(|(lid, oldest, lived)| json!({ "lineage_id": lid, "oldest": oldest, "lived": lived }))
                        .collect()
                };
                obj.insert(
                    "lineage_generations".to_string(),
                    serde_json::Value::Array(generations),
                );
                let mut lineage_discoveries: HashMap<String, HashSet<String>> = HashMap::default();
                let mut lineage_pop: HashMap<String, usize> = HashMap::default();
                for org in self.organisms.iter().filter(|o| o.alive) {
                    *lineage_pop.entry(org.lineage_id.to_string()).or_insert(0) += 1;
                    let entry = lineage_discoveries.entry(org.lineage_id.to_string()).or_default();
                    for d in org.knowledge.discoveries() {
                        entry.insert(d.clone());
                    }
                }
                let world_population: usize = lineage_pop.values().sum();
                let era_progress_json: Vec<serde_json::Value> = self
                    .tribes.eras().iter()
                    .map(|(lid, era)| {
                        let lineage_population = *lineage_pop.get(lid.as_str()).unwrap_or(&0);
                        let discoveries = lineage_discoveries.get(lid.as_str());
                        let next = era.advance();
                        let (next_era, required, known, missing, world_population_required) =
                            if let Some(next) = next {
                                let required = next.required_discoveries();
                                let has = |d: &str| discoveries.is_some_and(|set| set.contains(d));
                                let known: Vec<&str> = required.iter().copied().filter(|d| has(d)).collect();
                                let missing: Vec<&str> =
                                    required.iter().copied().filter(|d| !has(d)).collect();
                                (
                                    Some(next.name()),
                                    required.to_vec(),
                                    known,
                                    missing,
                                    next.population_gate(self.population_limit()),
                                )
                            } else {
                                (None, Vec::new(), Vec::new(), Vec::new(), 0)
                            };
                        let discovery_ready = missing.is_empty();
                        let infrastructure = next.map(|target| self.infrastructure_gaps(*lid,target)).unwrap_or_default();
                        let elapsed = self.tick_count.saturating_sub(self.tribes.era_starts().get(lid).copied().unwrap_or(self.tick_count));
                        let progress = self.tribes.historical_eras().get(lid).copied().unwrap_or_default();
                        let recovering = self.recovering_era(*lid, *era);
                        let remaining = if recovering {
                            crate::sim::config::SEASON_LENGTH.saturating_sub(elapsed)
                        } else {
                            progress.remaining(*era, self.tick_count - elapsed, self.tick_count)
                        };
                        let current_age = progress.current(*era);
                        let next_age = if recovering { None } else { progress.next(*era) };
                        let supported = if *era >= crate::sim::tribes::eras::Era::Industrial && !self.infrastructure_gaps(*lid, *era).is_empty() {
                            crate::sim::tribes::eras::LADDER.iter().rev().copied().find(|e| *e < *era && self.infrastructure_gaps(*lid,*e).is_empty()).unwrap_or(crate::sim::tribes::eras::Era::PreStone)
                        } else { *era };
                        let lineage_population_ready = lineage_population >= world_population_required;
                        let world_population_ready = world_population >= world_population_required;
                        json!({
                            "lineage_id": lid,
                            "era_name": era.name(),
                            "supported_era": supported.name(),
                            "era_rank": (supported as u16) * crate::sim::tribes::eras::history::RANK_STRIDE + if supported == *era { u16::from(progress.index) } else { 0 },
                            "historical_era": current_age.map(|a| a.name),
                            "next_historical_era": next_age.map(|a| a.name),
                            "next_discovery": next_age.map(|a| a.discovery),
                            "next_era": next_era,
                            // Keep the original fields for older clients, but make the
                            // lineage/world distinction explicit for current clients.
                            "pop": lineage_population,
                            "pop_required": world_population_required,
                            "pop_ready": lineage_population_ready,
                            "lineage_population": lineage_population,
                            "world_population": world_population,
                            "world_population_required": world_population_required,
                            "world_population_ready": world_population_ready,
                            "required": required,
                            "known": known,
                            "missing": missing,
                            "discovery_ready": discovery_ready,
                            "infrastructure_missing": infrastructure,
                            "stay_remaining": remaining,
                            "ready": next_age.is_none() && next.is_some() && remaining == 0 && infrastructure.is_empty() && discovery_ready && world_population_ready,
                        })
                    })
                    .collect();
                obj.insert(
                    "lineage_era_progress".to_string(),
                    serde_json::Value::Array(era_progress_json),
                );

                let farms_json: Vec<serde_json::Value> = self
                    .farming
                    .farms()
                    .iter()
                    .map(|farm| {
                        let fertility = self.grid.fertility_at(farm.x, farm.y);
                        let era = self.era(&farm.owner_lineage);
                        // A field the village sowed in spring was broken by its plough: the ox or tractor is drawn
                        // in it while it grows.
                        let plough = (!farm.harvested && farm.season_timed)
                            .then(|| plough_for(era.into()))
                            .flatten()
                            .map(|p| p.name());
                        json!({
                            "id": farm.id,
                            "x": farm.x,
                            "y": farm.y,
                            "crop": farm.crop.name(),
                            "lineage_id": farm.owner_lineage,
                            "planted_tick": farm.planted_tick,
                            "ready_tick": farm.ready_tick,
                            "harvested": farm.harvested,
                            "withered": farm.withered,
                            "plough": plough,
                            "stage": farm.stage(self.tick_count),
                            "progress": farm.progress(self.tick_count).clamp(0.0, 1.0),
                            "yield": if farm.harvested {
                                0
                            } else {
                                farm.projected_yield(era.into(), fertility)
                            },
                        })
                    })
                    .collect();
                obj.insert("farms".to_string(), serde_json::Value::Array(farms_json));

                let settlements_json: Vec<serde_json::Value> = crate::sim::settlements::snapshots::snapshots(
                    self,
                )
                .into_iter()
                .map(|settlement| {
                    json!({
                        "lineage_id": settlement.lineage_id,
                        "name": settlement.name,
                        "tier": settlement.tier,
                        "tier_name": settlement.tier_name,
                        "center": settlement.center,
                        "population": settlement.population,
                        "building_count": settlement.building_count,
                        "capacity": settlement.capacity,
                        "score": settlement.score,
                        "town_center": crate::sim::settlements::town::main_town(self, &settlement.lineage_id)
                            .map(|town| town.center),
                    })
                })
                .collect();
                obj.insert(
                    "settlements".to_string(),
                    serde_json::Value::Array(settlements_json),
                );
                let towns_json: Vec<serde_json::Value> = self
                    .settlements
                    .towns()
                    .iter()
                    .map(|town| {
                        json!({
                            "id": town.id,
                            "lineage_id": town.lineage,
                            "center": town.center,
                            "planned": town.planned,
                            "role": town.role.name(),
                            "short": goods_of(town.short),
                            "spare": goods_of(town.spare),
                        })
                    })
                    .collect();
                obj.insert("towns".to_string(), serde_json::Value::Array(towns_json));
                obj.insert("nations".to_string(), self.nations_json());
                let now = self.tick_count;
                let ruins_json: Vec<serde_json::Value> = self
                    .farming
                    .land()
                    .ruins
                    .iter()
                    .map(|ruin| {
                        json!({
                            "id": ruin.id,
                            "name": ruin.name,
                            "center": ruin.center,
                            "stage": crate::sim::farming::land_memory::TownRuin::stage_name(ruin.stage(now)),
                            "abandoned_tick": ruin.abandoned_tick,
                        })
                    })
                    .collect();
                obj.insert("ruins".to_string(), serde_json::Value::Array(ruins_json));
                let edges_json: Vec<serde_json::Value> = self
                    .transport
                    .roads()
                    .edges
                    .iter()
                    .filter(|edge| edge.built > 0)
                    .map(|edge| {
                        let path: Vec<i32> = edge.built_cells().iter().flat_map(|&[x, y]| [x, y]).collect();
                        json!({
                            "id": edge.id,
                            "kind": edge.kind,
                            "owner": edge.owner,
                            "dest": edge.dest.name(),
                            "grade": edge.grade,
                            "complete": edge.complete(),
                            "from_town": edge.from_town,
                            "to_town": edge.to_town,
                            "path": path,
                        })
                    })
                    .collect();
                obj.insert("net_edges".to_string(), serde_json::Value::Array(edges_json));

                let books_json: Vec<serde_json::Value> = self
                    .culture
                    .books()
                    .iter()
                    .rev()
                    .take(30)
                    .map(|b| {
                        json!({
                            "id": b.id, "title": b.title, "author_name": b.author_name,
                            "lineage_id": b.lineage_id, "topic": b.topic.name(), "copies": b.copies,
                        })
                    })
                    .collect();
                obj.insert("books".to_string(), serde_json::Value::Array(books_json));

                let artworks_json: Vec<serde_json::Value> = self
                    .culture
                    .artworks()
                    .iter()
                    .rev()
                    .take(30)
                    .map(|a| {
                        json!({
                            "id": a.id, "kind": a.kind.name(), "title": a.title,
                            "creator_name": a.creator_name, "x": a.location[0], "y": a.location[1],
                        })
                    })
                    .collect();
                obj.insert("artworks".to_string(), serde_json::Value::Array(artworks_json));

                let headlines_json: Vec<serde_json::Value> = self
                    .headlines
                    .iter()
                    .rev()
                    .take(60)
                    .map(|(t, s)| json!({"tick": t, "text": s}))
                    .collect();
                obj.insert("headlines".to_string(), serde_json::Value::Array(headlines_json));

                let mut lineage_alive: HashMap<&str, u32> = HashMap::default();
                for o in self.organisms.iter().filter(|o| o.alive) {
                    *lineage_alive.entry(o.lineage_id.as_str()).or_insert(0) += 1;
                }
                if let Some((top_lid, _)) = lineage_alive.iter().max_by_key(|(_, n)| **n) {
                    let top_lid = *top_lid;
                    let featured = self
                        .organisms
                        .iter()
                        .filter(|o| o.alive && o.lineage_id == top_lid)
                        .max_by_key(|o| o.age)
                        .map(|o| o.id);
                    if let Some(fid) = featured {
                        obj.insert(
                            "featured_org_id".to_string(),
                            serde_json::Value::String(fid.to_string()),
                        );
                    }
                }

                let now = self.tick_count;
                let battles_json: Vec<serde_json::Value> = self
                    .war
                    .battles()
                    .iter()
                    .filter(|b| b.ended_tick.is_none_or(|e| now.saturating_sub(e) < 900))
                    .rev()
                    .take(16)
                    .map(|b| {
                        json!({
                            "id": b.id,
                            "attackers": b.attackers,
                            "defenders": b.defenders,
                            "scale": format!("{:?}", b.scale),
                            "location": [b.location.0, b.location.1],
                            "started_tick": b.started_tick,
                            "ended": b.ended_tick.is_some(),
                            "ended_tick": b.ended_tick,
                            "outcome": b.outcome.map(|o| format!("{:?}", o)),
                            "casualties_a": b.casualties_a,
                            "casualties_d": b.casualties_d,
                            "initial_a": b.initial_a,
                            "initial_d": b.initial_d,
                        })
                    })
                    .collect();
                obj.insert("battles".to_string(), serde_json::Value::Array(battles_json));

                let treaties_json: Vec<serde_json::Value> = self
                    .war
                    .treaties()
                    .iter()
                    .filter(|t| t.expires_tick > now)
                    .rev()
                    .take(64)
                    .map(|t| {
                        json!({
                            "tick": t.signed_tick,
                            "a_lineage": t.lineage_a,
                            "b_lineage": t.lineage_b,
                            "kind": t.kind.name(),
                        })
                    })
                    .collect();
                obj.insert("treaties".to_string(), serde_json::Value::Array(treaties_json));

                let trades_json: Vec<serde_json::Value> = self
                    .economy
                    .trades()
                    .iter()
                    .rev()
                    .take(30)
                    .map(|tr| {
                        json!({
                            "tick": tr.tick,
                            "buyer_id": tr.buyer_id,
                            "seller_id": tr.seller_id,
                            "good": tr.good,
                            "amount": tr.amount,
                            "price": tr.price,
                        })
                    })
                    .collect();
                obj.insert("trades".to_string(), serde_json::Value::Array(trades_json));

                let currencies: crate::hashing::FxHashMap<String, &str> = self
                    .tribes
                    .eras()
                    .iter()
                    .map(|(lid, era)| {
                        (
                            lid.to_string(),
                            crate::sim::economy::goods::currency_unit(crate::sim::adapters::economy::age(
                                *era,
                            )),
                        )
                    })
                    .collect();
                obj.insert(
                    "lineage_currencies".to_string(),
                    serde_json::to_value(&currencies).unwrap(),
                );

                obj.insert(
                    "sex_words".to_string(),
                    serde_json::to_value(&self.sex_words).unwrap(),
                );
            }
        }
        let buildings_changed = self
            .wire
            .buildings_changed(self.settlements.building_state_revision());
        if include_cold || force_full || buildings_changed {
            {
                let tick = self.tick_count;
                payload.set_buildings(
                    self.settlements
                        .buildings()
                        .iter()
                        .map(|b| BuildingJson::new(b, tick))
                        .collect(),
                );
                self.wire
                    .sent_buildings(self.settlements.building_state_revision());
            }
        }
        if include_cold || force_full || self.wire.plantings_changed(self.farming.planting_revision()) {
            if let Some(obj) = payload.as_object_mut() {
                // Flat [x, y, kind, stage, ...] - fields can hold thousands.
                let mut flat: Vec<u32> = Vec::with_capacity(self.farming.plantings().len() * 4);
                for (&i, p) in self.farming.plantings() {
                    let i = i as usize;
                    flat.extend([
                        (i % crate::world::grid::WIDTH) as u32,
                        (i / crate::world::grid::WIDTH) as u32,
                        p.kind.id() as u32,
                        p.stage() as u32,
                    ]);
                }
                obj.insert("plantings".to_string(), json!(flat));
                self.wire.sent_plantings(self.farming.planting_revision());
            }
        }
        payload
    }
}

/// The language modal needs one most-common word per concept and lineage.
/// Keep words borrowed from the simulation while counting, then allocate
/// only the much smaller per-lineage result sent on a cold frame.
fn lineage_words(
    organisms: &[crate::organism::organism::Organism],
) -> serde_json::Map<String, serde_json::Value> {
    #[derive(Default)]
    struct WordCount {
        count: usize,
        first_seen: usize,
    }

    use crate::hashing::FxHashMap;
    use crate::organism::vocabulary::CONCEPTS;

    let mut counts: FxHashMap<&str, FxHashMap<&str, FxHashMap<&str, WordCount>>> = FxHashMap::default();
    for (order, org) in organisms.iter().filter(|org| org.alive).enumerate() {
        let concepts = counts.entry(org.lineage_id.as_str()).or_default();
        for &concept in CONCEPTS {
            if let Some(word) = org.heritage.vocabulary().known_word(concept) {
                let word_counts = concepts.entry(concept).or_default();
                let word_count = word_counts.entry(word).or_insert(WordCount {
                    count: 0,
                    first_seen: order,
                });
                word_count.count += 1;
            }
        }
    }

    counts
        .into_iter()
        .map(|(lineage, concepts)| {
            let words = concepts
                .into_iter()
                .filter_map(|(concept, word_counts)| {
                    word_counts
                        .into_iter()
                        .max_by(|a, b| {
                            a.1.count
                                .cmp(&b.1.count)
                                .then_with(|| b.1.first_seen.cmp(&a.1.first_seen))
                        })
                        .map(|(word, _)| (concept.to_string(), serde_json::Value::String(word.to_string())))
                })
                .collect();
            (lineage.to_string(), serde_json::Value::Object(words))
        })
        .collect()
}

/// What each tribe has learned as a people: the craft it is known for, the
/// hungry winter it remembers, the war dead it mourns and the customs it
/// keeps (how many, and a few of the ways it meets the world most and least
/// readily). Only tribes with something to tell are listed.
fn lineage_lore(sim: &Simulation) -> serde_json::Value {
    use crate::sim::tribes::hard_winters::REMEMBERED;
    let mut lore = serde_json::Map::new();
    for (lineage, skill) in sim.people.lineage_crafts() {
        lore.insert(lineage.clone(), json!({ "craft": skill.name() }));
    }
    for (lineage, memory) in sim.tribes.winters() {
        if memory.strength < REMEMBERED {
            continue;
        }
        let entry = lore.entry(lineage.clone()).or_insert_with(|| json!({}));
        entry["hungry_winter"] = json!(memory.year + 1);
    }
    for (lineage, war) in sim.war.weariness() {
        if war.weariness < crate::sim::war::war_weariness::WEARY {
            continue;
        }
        let entry = lore.entry(lineage.clone()).or_insert_with(|| json!({}));
        entry["war_weary"] = json!(war.fallen);
    }
    for (lineage, customs) in sim.tribes.customs() {
        if customs.is_empty() {
            continue;
        }
        let entry = lore.entry(lineage.clone()).or_insert_with(|| json!({}));
        entry["customs"] = json!(customs.len());
        let (favoured, shunned) = crate::sim::adapters::tribes::leanings(customs);
        if let Some(skill) = favoured {
            entry["favours"] = json!(skill.name());
        }
        if let Some(skill) = shunned {
            entry["shuns"] = json!(skill.name());
        }
        let (readily, avoided) = crate::sim::tribes::customs_summary::ways_of(customs);
        let told = |ways: Vec<crate::sim::tribes::customs_summary::Way>| {
            ways.into_iter()
                .map(|way| json!({ "when": way.when, "do": way.action }))
                .collect::<Vec<_>>()
        };
        if !readily.is_empty() || !avoided.is_empty() {
            entry["ways"] = json!({ "readily": told(readily), "avoided": told(avoided) });
        }
    }
    for (lineage, beliefs) in tribe_beliefs(sim) {
        let entry = lore.entry(lineage).or_insert_with(|| json!({}));
        entry["beliefs"] = serde_json::Value::Array(beliefs);
    }
    serde_json::Value::Object(lore)
}

/// How many of its beliefs about work a tribe's card tells.
const BELIEFS_TOLD: usize = 5;

/// What each tribe's people believe about when work goes well, the most shared first, as
/// `{when, do, good, share}`. A belief held by fewer than one in ten, or by one person alone, is not the tribe's.
fn tribe_beliefs(sim: &Simulation) -> Vec<(String, Vec<serde_json::Value>)> {
    use crate::organism::insight::{Doing, When};
    use std::collections::BTreeMap;
    type Held = BTreeMap<(When, Doing, bool), usize>;
    let mut tribes: BTreeMap<&str, (usize, Held)> = BTreeMap::new();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        if o.age_stage() == crate::sim::people::age_stage::AgeStage::Infant {
            continue;
        }
        let (people, held) = tribes.entry(o.lineage_id.as_str()).or_default();
        *people += 1;
        for idea in o.insights.known() {
            if idea.when.of_work() {
                *held.entry((idea.when, idea.doing, idea.good())).or_default() += 1;
            }
        }
    }
    tribes
        .into_iter()
        .filter_map(|(lineage, (people, held))| {
            let mut held: Vec<_> = held
                .into_iter()
                .filter(|&(_, n)| n >= 2 && n * 10 >= people)
                .collect();
            held.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
            held.truncate(BELIEFS_TOLD);
            let told: Vec<_> = held
                .into_iter()
                .map(|((when, doing, good), n)| {
                    let share = (n as f32 / people as f32 * 100.0).round() as u32;
                    json!({ "when": when.tag(), "do": doing.tag(), "good": good, "share": share })
                })
                .collect();
            (!told.is_empty()).then(|| (lineage.to_string(), told))
        })
        .collect()
}

fn goods_of(mask: u8) -> Vec<&'static str> {
    crate::sim::economy::supply::GOODS
        .iter()
        .enumerate()
        .filter(|&(i, _)| mask & (1 << i) != 0)
        .map(|(_, g)| *g)
        .collect()
}

#[cfg(test)]
mod lore_tests {
    use super::*;

    #[test]
    fn a_tribes_lore_says_how_many_customs_it_holds() {
        let mut sim = Simulation::new(4);
        assert!(lineage_lore(&sim).get("river").is_none());
        sim.learn_custom("river", "200000000000000000000", 8, 0.4, 0.0, false);
        sim.learn_custom("river", "020000000000000000000", 9, 0.3, 0.0, false);
        sim.learn_custom("river", "020000000000000000000", 8, 0.1, 0.0, false);
        assert_eq!(lineage_lore(&sim)["river"]["customs"], 2);
        let ways = &lineage_lore(&sim)["river"]["ways"];
        assert_eq!(ways["readily"][0]["do"], "eat");
        assert_eq!(ways["readily"][0]["when"], json!(["starving"]));
        assert_eq!(ways["readily"].as_array().unwrap().len(), 2);
        assert!(ways["avoided"].as_array().unwrap().is_empty());
    }
}
