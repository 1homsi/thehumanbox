use super::*;
use crate::math::DetMath;
use crate::sim::people::relations::RIVAL_TRUST;

const MATE_SEEK_EVERY: u64 = 16;

fn gossip_about(org: &Organism, listener: crate::intern::Sym) -> impl Iterator<Item = (&String, &f32)> {
    org.org_trust
        .iter()
        .filter(move |(id, v)| v.abs() > 0.4 && **id != listener)
}

impl Simulation {
    /// Partnership and family: friend-seeking, courtship and conversation, partners, and reproduction.
    pub(super) fn org_pairing(&mut self, f: &mut OrgFrame<'_>) {
        let idx = f.idx;
        let is_unpartnered_adult = f.is_unpartnered_adult;
        let lineage_counts = f.lineage_counts;
        let org_idx_by_id = f.org_idx_by_id;
        let population_slots_used = f.population_slots_used;
        let spatial = f.spatial;
        let tc = f.tc;

        if is_unpartnered_adult
            && self.organisms[idx].attracted_to.is_none()
            && self.organisms[idx].wander_target.is_none()
            && self.organisms[idx].loneliness > 0.20
            && (!f.dormant || crate::sim::pace::town_lod::due(tc, f.dt, MATE_SEEK_EVERY, idx as u64))
        {
            let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
            let my_sex = self.organisms[idx].sex;
            let my_age = self.organisms[idx].age as f32;
            let my_lid = &self.organisms[idx].lineage_id;
            let my_atts = self.organisms[idx].conflict.attitudes();
            let my_trust = &self.organisms[idx].org_trust;
            // Score candidates by attitude / trust / age compat, not raw
            // proximity. Distance still matters (you have to walk there),
            // but two villagers who hate each other's lineages no longer
            // pair just because they happen to be the closest neighbour.
            // Hard distance cap on mate search - same reasoning as the
            // friend-seek cap. Without it, attraction can pull orgs
            // across the entire map, defeating the cluster-breaking
            // work in spawn.rs / friend-seek.
            // Distance, sex, age and partner live in the hot columns, but this
            // pass runs after earlier people have already moved, aged, paired
            // and sometimes died. Those writes land on the struct. Trust and
            // names are cold. Reading the struct here keeps the choice identical.
            const MATE_SEEK_MAX_TILES: f32 = 80.0;
            spatial.query_into(
                ox as i32,
                oy as i32,
                MATE_SEEK_MAX_TILES as i32 + 2,
                f.spatial_buf,
            );
            let mut eligible = Vec::new();
            for &i in f.spatial_buf.iter() {
                let o = &self.organisms[i];
                if o.alive
                    && o.sex != my_sex
                    && o.age > 1000
                    && o.partner_id.is_none()
                    && my_trust.get(o.id.as_str()).is_none_or(|&t| t > RIVAL_TRUST)
                {
                    eligible.push(i);
                }
            }
            let mut best: Option<(usize, f32)> = None;
            let mut n = 0;
            while n < eligible.len() {
                let (count, dist) = hypot_chunk(&self.organisms, ox, oy, &eligible, n);
                for k in 0..count {
                    let i = eligible[n + k];
                    let dist = dist[k];
                    // A NaN does not compare, so `>` would let it through. The scalar filter kept `d <= cap`.
                    if unordered_or_above(dist, MATE_SEEK_MAX_TILES) {
                        continue;
                    }
                    let o = &self.organisms[i];
                    let lineage_att = if o.lineage_id == *my_lid {
                        0.3
                    } else {
                        my_atts.get(o.lineage_id.as_str()).copied().unwrap_or(0.0)
                    };
                    let trust = my_trust.get(o.id.as_str()).copied().unwrap_or(0.0);
                    let age_gap = (my_age - o.age as f32).abs();
                    let age_score = (1.0 - age_gap / 6000.0).clamp(0.0, 1.0);
                    let dist_score = (1.0 - dist / 30.0).clamp(0.0, 1.0);
                    // Hard-reject hostile lineages even if nearby.
                    let viable = lineage_att > -0.3;
                    let score = if viable {
                        dist_score * 0.35 + lineage_att * 0.25 + trust * 0.20 + age_score * 0.20
                    } else {
                        -1.0
                    };
                    if score.partial_cmp(&0.0).is_none_or(|order| !order.is_gt()) {
                        continue;
                    }
                    let wins = best.is_none_or(|(bi, bs)| {
                        score
                            .partial_cmp(&bs)
                            .unwrap_or(std::cmp::Ordering::Equal)
                            .then(i.cmp(&bi))
                            == std::cmp::Ordering::Greater
                    });
                    if wins {
                        best = Some((i, score));
                    }
                }
                n += count;
            }
            let target = best.map(|(i, _)| (self.organisms[i].x as i32, self.organisms[i].y as i32));
            if let Some((tx, ty)) = target {
                let mate_at = crate::world::grid::clamp_to_map(tx, ty);
                self.organisms[idx].wander_target = Some(mate_at);
                self.mark_mate_rivals(idx, mate_at, spatial);
            }
        }

        // Friend-seeking: lonely organisms with friends actively walk toward one
        if self.organisms[idx].loneliness > 0.65
            && self.organisms[idx].wander_target.is_none()
            && !self.organisms[idx].friends.is_empty()
            && self.organisms[idx].energy > 0.30
        {
            let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
            // Only walk toward friends within this radius. Without a cap,
            // every lonely org in the world eventually drifts toward whichever
            // cluster has the densest friend network, producing a one-way
            // attractor that empties out the rest of the map.
            const FRIEND_SEEK_MAX_TILES: f32 = 60.0;
            let friends: Vec<usize> = self.organisms[idx]
                .friends
                .keys()
                .filter_map(|fid| {
                    org_idx_by_id
                        .get(fid.as_str())
                        .copied()
                        .filter(|&i| self.organisms[i].alive)
                })
                .collect();
            let mut best: Option<(usize, i32)> = None;
            let mut n = 0;
            while n < friends.len() {
                let (count, dist) = hypot_chunk(&self.organisms, ox, oy, &friends, n);
                for k in 0..count {
                    let i = friends[n + k];
                    let d = dist[k];
                    if unordered_or_above(d, FRIEND_SEEK_MAX_TILES) {
                        continue;
                    }
                    let key = (d * 10.0) as i32;
                    if best.is_none_or(|(_, bk)| key < bk) {
                        best = Some((i, key));
                    }
                }
                n += count;
            }
            let best = best.map(|(i, _)| {
                let o = &self.organisms[i];
                (o.x as i32, o.y as i32, o.name.clone())
            });
            if let Some((tx, ty, fname)) = best {
                self.organisms[idx].wander_target = Some(crate::world::grid::clamp_to_map(tx, ty));
                let short = crate::text::prefix_chars(&fname, 4);
                self.organisms[idx].think(&format!("going to find {}", short), self.tick_count);
            }
            // Prune dead friends using the per-tick resident index.
            let departed_friends: Vec<String> = self.organisms[idx]
                .friends
                .keys()
                .filter(|id| {
                    !org_idx_by_id
                        .get(id.as_str())
                        .is_some_and(|&i| self.organisms[i].alive)
                })
                .cloned()
                .collect();
            for id in departed_friends {
                self.organisms[idx].friends.remove(&id);
            }
        }

        if is_unpartnered_adult
            && self.organisms[idx].attracted_to.is_none()
            && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(0.012, f.dt)
        {
            let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
            let my_sex = self.organisms[idx].sex;
            spatial.query_into(ox as i32, oy as i32, 122, f.spatial_buf);
            let mut courted = Vec::new();
            for &i in f.spatial_buf.iter() {
                let o = &self.organisms[i];
                if i != idx
                    && o.alive
                    && o.partner_id.is_none()
                    && o.attracted_to.is_none()
                    && o.age > 1000
                    && o.sex != my_sex
                    && self.organisms[idx]
                        .org_trust
                        .get(o.id.as_str())
                        .is_none_or(|&t| t > RIVAL_TRUST)
                {
                    courted.push(i);
                }
            }
            let mut candidate: Option<usize> = None;
            let mut n = 0;
            while n < courted.len() {
                let (count, dist) = hypot_chunk(&self.organisms, ox, oy, &courted, n);
                for k in 0..count {
                    if dist[k] < 120.0 {
                        let i = courted[n + k];
                        // A fair face is noticed first.
                        let key = |i: usize| (!self.organisms[i].good_looking(), i);
                        if candidate.is_none_or(|best| key(i) < key(best)) {
                            candidate = Some(i);
                        }
                    }
                }
                n += count;
            }
            if let Some(ci) = candidate {
                let cid = self.organisms[ci].id;
                let cname = self.organisms[ci].name.clone();
                let my_id = self.organisms[idx].id;
                self.organisms[idx].attracted_to = Some(cid.to_string());
                self.organisms[idx].attraction_tick = tc;
                self.organisms[ci].attracted_to = Some(my_id.to_string());
                self.organisms[ci].attraction_tick = tc;
                self.organisms[idx].think(&format!("drawn to {}", cname), tc);
            }
        }

        if is_unpartnered_adult {
            if let Some(aid) = self.organisms[idx].attracted_to.clone() {
                let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
                let attraction_age = tc.saturating_sub(self.organisms[idx].attraction_tick);
                let reach = if f.dormant { 40.0 } else { 8.0 };
                let partner_close = org_idx_by_id.get(aid.as_str()).is_some_and(|&i| {
                    let o = &self.organisms[i];
                    o.alive && (o.x - ox).det_hypot(o.y - oy) < reach
                });
                if partner_close
                    && attraction_age >= 150
                    && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(0.08, f.dt)
                {
                    if let Some(pi) = org_idx_by_id
                        .get(aid.as_str())
                        .copied()
                        .filter(|&i| self.organisms[i].alive)
                    {
                        let pid = self.organisms[pi].id;
                        let pname = self.organisms[pi].name.clone();
                        let oid = self.organisms[idx].id;
                        let oname = self.organisms[idx].name.clone();
                        let (conv_a, conv_b) = courtship::generate_conversation_pair(
                            &self.organisms[idx],
                            &self.organisms[pi],
                            tc,
                            "courtship",
                            &mut self.rng,
                        );
                        self.organisms[idx].heritage.speech().touch_all_known(tc);
                        self.organisms[pi].heritage.speech().touch_all_known(tc);
                        self.organisms[idx].store_conversation(conv_a);
                        self.organisms[pi].store_conversation(conv_b);
                        let a_lid = self.organisms[idx].lineage_id;
                        let b_lid = self.organisms[pi].lineage_id;
                        self.organisms[idx].record_conversation_outcome(
                            &pid,
                            &b_lid,
                            &pname,
                            "courtship",
                            None,
                            tc,
                        );
                        self.organisms[pi].record_conversation_outcome(
                            &oid,
                            &a_lid,
                            &oname,
                            "courtship",
                            None,
                            tc,
                        );
                        self.organisms[idx].partner_id = Some(pid.to_string());
                        self.share_home(idx, pi);
                        self.gather_wedding(idx, pi);
                        self.join_tribes_by_marriage(idx, pi);
                        self.organisms[idx].attracted_to = None;
                        self.organisms[pi].partner_id = Some(oid.to_string());
                        self.organisms[pi].attracted_to = None;
                        self.organisms[idx].joy_ticks = (self.organisms[idx].joy_ticks + 500).min(1200);
                        self.organisms[pi].joy_ticks = (self.organisms[pi].joy_ticks + 500).min(1200);
                        self.organisms[idx].think(&format!("fell for {}", pname), tc);
                        self.organisms[idx].log_life_rel(
                            tc,
                            "love",
                            format!("fell in love with {}", pname),
                            Some(pid.to_string()),
                            Some(pname.clone()),
                        );
                        self.organisms[pi].log_life_rel(
                            tc,
                            "love",
                            format!("fell in love with {}", oname),
                            Some(oid.to_string()),
                            Some(oname.clone()),
                        );
                    }
                }
            }
        }

        // The id is copied only when the check passes; the checks run in the same order as before, so the draws match.
        if self.organisms[idx].partner_id.is_some()
            && crate::sim::pace::town_lod::due(tc, f.dt, 19, idx as u64)
            && self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(0.0018, f.dt)
        {
            if let Some(pid) = self.organisms[idx].partner_id.clone() {
                let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
                if let Some(pi) = org_idx_by_id
                    .get(pid.as_str())
                    .copied()
                    .filter(|&i| self.organisms[i].alive)
                {
                    if (self.organisms[pi].x - ox).det_hypot(self.organisms[pi].y - oy) < 8.0 {
                        let (conv_a, conv_b) = courtship::generate_conversation_pair(
                            &self.organisms[idx],
                            &self.organisms[pi],
                            tc,
                            "bonded",
                            &mut self.rng,
                        );
                        self.organisms[idx].heritage.speech().touch_all_known(tc);
                        self.organisms[pi].heritage.speech().touch_all_known(tc);
                        self.organisms[idx].store_conversation(conv_a);
                        self.organisms[pi].store_conversation(conv_b);
                        let a_id = self.organisms[idx].id;
                        let a_name = self.organisms[idx].name.clone();
                        let a_lid = self.organisms[idx].lineage_id;
                        let b_name = self.organisms[pi].name.clone();
                        let b_lid = self.organisms[pi].lineage_id;
                        self.organisms[idx]
                            .record_conversation_outcome(&pid, &b_lid, &b_name, "bonded", None, tc);
                        self.organisms[pi]
                            .record_conversation_outcome(&a_id, &a_lid, &a_name, "bonded", None, tc);
                    }
                }
            }
        }

        {
            let spread_check = crate::sim::pace::town_lod::due(tc, f.dt, 29, idx as u64);
            if spread_check {
                let (ox, oy) = (self.organisms[idx].x, self.organisms[idx].y);
                let chat_target: Option<usize> = {
                    let partner_id = self.organisms[idx].partner_id.as_deref();
                    let nearby: Vec<usize> = spatial
                        .ordered_nearby(&self.organisms, ox, oy, 6)
                        .filter(|(i, o)| *i != idx && o.alive && partner_id != Some(o.id.as_str()))
                        .map(|(i, _)| i)
                        .collect();
                    let mut best: Option<(usize, f32)> = None;
                    let mut n = 0;
                    while n < nearby.len() {
                        let (count, dist) = hypot_chunk(&self.organisms, ox, oy, &nearby, n);
                        for k in 0..count {
                            let d = dist[k];
                            if d < 6.0 && best.is_none_or(|(_, bd)| d < bd) {
                                best = Some((nearby[n + k], d));
                            }
                        }
                        n += count;
                    }
                    best.map(|(i, _)| i)
                };
                if let Some(ci) = chat_target {
                    let their_lid = self.organisms[ci].lineage_id;
                    let att = self.organisms[idx].attitude_toward(&their_lid);
                    let combined_energy = self.organisms[idx].energy + self.organisms[ci].energy;
                    let cid = self.organisms[ci].id;
                    let kind = if att < -0.3 {
                        "argue"
                    } else if gossip_about(&self.organisms[idx], cid).next().is_some()
                        && att >= 0.0
                        && self.rng.random::<f32>() < 0.5
                    {
                        "gossip"
                    } else if combined_energy > 1.5 && att >= 0.0 {
                        "excited"
                    } else {
                        "chat"
                    };
                    if self.rng.random::<f32>() < crate::sim::pace::town_lod::chance(0.004, f.dt) {
                        let gossip_target: Option<(String, f32)> = if kind == "gossip" {
                            gossip_about(&self.organisms[idx], cid)
                                .max_by(|a, b| {
                                    a.1.abs()
                                        .partial_cmp(&b.1.abs())
                                        .unwrap_or(std::cmp::Ordering::Equal)
                                })
                                .map(|(id, v)| (id.clone(), *v))
                        } else {
                            None
                        };
                        let (conv_a, conv_b) = courtship::generate_conversation_pair(
                            &self.organisms[idx],
                            &self.organisms[ci],
                            tc,
                            kind,
                            &mut self.rng,
                        );
                        self.organisms[idx].heritage.speech().touch_all_known(tc);
                        self.organisms[ci].heritage.speech().touch_all_known(tc);
                        self.organisms[idx].store_conversation(conv_a);
                        self.organisms[ci].store_conversation(conv_b);
                        let a_id = self.organisms[idx].id;
                        let a_name = self.organisms[idx].name.clone();
                        let a_lid = self.organisms[idx].lineage_id;
                        let c_id = self.organisms[ci].id;
                        let c_name = self.organisms[ci].name.clone();
                        self.organisms[idx]
                            .record_conversation_outcome(&c_id, &their_lid, &c_name, kind, None, tc);
                        self.organisms[ci]
                            .record_conversation_outcome(&a_id, &a_lid, &a_name, kind, None, tc);
                        if kind == "gossip" {
                            if let Some((tid, sentiment)) = &gossip_target {
                                let cur = self.organisms[ci].org_trust.entry(tid.clone()).or_insert(0.0);
                                *cur = (*cur + sentiment * 0.3).clamp(-1.0, 1.0);
                            }
                        }
                        let bystanders: Vec<usize> = spatial
                            .ordered_nearby(&self.organisms, ox, oy, 5)
                            .filter(|(j, o)| {
                                *j != idx && *j != ci && o.alive && (o.x - ox).abs() + (o.y - oy).abs() <= 5.0
                            })
                            .map(|(j, _)| j)
                            .take(3)
                            .collect();
                        let emotion: i8 = if kind == "argue" { -1 } else { 1 };
                        for j in bystanders {
                            use crate::organism::memory::{MemoryEntry, MemoryKind};
                            self.organisms[j].memories.insert(
                                MemoryEntry::new(
                                    MemoryKind::Episode,
                                    format!("overheard {} and {} {}", a_name, c_name, kind),
                                    tc,
                                )
                                .with_salience(0.35)
                                .with_emotion(emotion),
                            );
                            self.organisms[j].update_attitude(&a_lid, 0.004 * emotion as f32);
                        }
                    }
                }
            }
        }

        growth::try_reproduce(
            idx,
            &mut self.organisms,
            &self.grid,
            self.tick_count,
            &mut self.events,
            &mut self.rng,
            growth::ReproductionPopulation {
                slots_used: population_slots_used,
                limit: self.population_limit,
                lineage_counts,
                org_idx_by_id,
            },
        );
    }
}

/// True when `d` is NaN or past `cap`. Matches a filter of `d <= cap`.
fn unordered_or_above(d: f32, cap: f32) -> bool {
    d.partial_cmp(&cap).is_none_or(std::cmp::Ordering::is_gt)
}

/// `det_hypot` for up to four indexed organisms, starting at `start`.
fn hypot_chunk(
    organisms: &[crate::organism::organism::Organism],
    ox: f32,
    oy: f32,
    indices: &[usize],
    start: usize,
) -> (usize, [f32; 4]) {
    let count = (indices.len() - start).min(4);
    let mut xs = [0f32; 4];
    let mut ys = [0f32; 4];
    for k in 0..count {
        let o = &organisms[indices[start + k]];
        xs[k] = o.x - ox;
        ys[k] = o.y - oy;
    }
    (count, crate::simd::hypot4(xs, ys))
}
