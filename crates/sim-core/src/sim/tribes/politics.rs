use super::eras::Era;
use super::government::{Government, GovernmentKind, Law, LawKind};
use super::ports::*;
use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};

/// Extra goodwill an alliance takes between peoples without a word in common.
const STRANGE_TONGUE: f32 = 0.12;

pub(crate) fn tick_diplomacy(sim: &mut impl World) {
    use crate::intern::Sym;
    let tick = sim.now();
    let mut sums: HashMap<(Sym, Sym), (f32, u32)> = HashMap::default();
    for o in sim.people().iter().filter(|o| o.alive()) {
        for (other, att) in o.attitudes().iter() {
            if other == &o.lineage_id() {
                continue;
            }
            let e = sums.entry((o.lineage_id(), *other)).or_insert((0.0, 0));
            e.0 += *att;
            e.1 += 1;
        }
    }
    let avg = |a: Sym, b: Sym| -> Option<f32> { sums.get(&(a, b)).map(|(s, n)| s / *n as f32) };
    let mut lineages: Vec<Sym> = sim
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    lineages.sort();
    let nations: Vec<Option<u32>> = lineages
        .iter()
        .map(|l| sim.tribes().crowns.nation_of.get(l.as_str()).copied())
        .collect();
    let mut formed = 0;
    for i in 0..lineages.len() {
        for j in (i + 1)..lineages.len() {
            if formed >= 2 {
                break;
            }
            let (a, b) = (lineages[i], lineages[j]);
            let same_side = a == b || matches!((nations[i], nations[j]), (Some(x), Some(y)) if x == y);
            if sim.bound(a, b, tick) || sim.clashing(&a, &b) || same_side {
                continue;
            }
            let (ab, ba) = (avg(a, b), avg(b, a));
            if ab.is_none() && ba.is_none() && !sim.has_history(&a, &b) {
                continue;
            }
            let opinion = sim
                .opinion_with_mood(&a, &b, ab.unwrap_or(0.0))
                .min(sim.opinion_with_mood(&b, &a, ba.unwrap_or(0.0)));
            // Peoples who cannot follow each other need more goodwill to come to terms.
            if opinion <= 0.35 || opinion <= 0.35 + STRANGE_TONGUE * (1.0 - sim.understanding(&a, &b)) {
                continue;
            }
            if !sim.alliance(&a, &b, tick, tick.saturating_add(12_000)) {
                continue;
            }
            let na = sim
                .tribes()
                .lineage_names
                .get(a.as_str())
                .cloned()
                .unwrap_or_else(|| a.to_string());
            let nb = sim
                .tribes()
                .lineage_names
                .get(b.as_str())
                .cloned()
                .unwrap_or_else(|| b.to_string());
            let line = format!("\u{1F91D} {} and {} forged an alliance.", na, nb);
            sim.event(tick, "treaty", Who::Named("world"), &line);
            sim.add_headline((tick, line));
            formed += 1;
        }
    }
}

pub(crate) fn tick_dynasty_watch(sim: &mut impl World) {
    let mut pop_now: HashMap<String, u32> = HashMap::default();
    for o in sim.people().iter().filter(|o| o.alive()) {
        *pop_now.entry(o.lineage_id().to_string()).or_insert(0) += 1;
    }
    let tick = sim.now();
    let tracked: Vec<String> = sim.tribes().lineage_peak_pop.keys().cloned().collect();
    for lid in tracked {
        let peak = sim.tribes().lineage_peak_pop.get(&lid).copied().unwrap_or(0);
        if pop_now.get(&lid).copied().unwrap_or(0) == 0 && peak >= 8 {
            let name = sim
                .tribes()
                .lineage_names
                .get(&lid)
                .cloned()
                .unwrap_or_else(|| lid.clone());
            let line = format!(
                "\u{1F480} The {} dynasty has died out, after rising to {} strong.",
                name, peak
            );
            sim.event(tick, "milestone", Who::Named("world"), &line);
            sim.add_headline((tick, line));
            sim.tribes_mut().lineage_peak_pop.swap_remove(&lid);
        }
    }
    for (lid, n) in pop_now {
        let e = sim.tribes_mut().lineage_peak_pop.entry(lid).or_insert(0);
        if n > *e {
            *e = n;
        }
    }
}

pub(crate) fn seat_building_for(gov_kind: &str) -> Option<BuildingKind> {
    use BuildingKind::*;
    match gov_kind {
        "monarchy" | "empire" => Some(Castle),
        "republic" | "democracy" | "federation" => Some(CityHall),
        "theocracy" => Some(Temple),
        "corporate" => Some(OfficeTower),
        "chiefdom" => Some(GuildHall),
        _ => None,
    }
}

pub(crate) fn tick_governments(sim: &mut impl World) {
    let now = sim.now();
    // Sorted: `pick_leaders` (called below) rolls for coups against
    // `sim.rng`, so HashSet order decided who became monarch.
    let mut lineages: Vec<String> = sim
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    lineages.sort();
    let alive_set: HashSet<&str> = lineages.iter().map(|s| s.as_str()).collect();
    sim.tribes_mut()
        .governments
        .retain(|k, _| alive_set.contains(k.as_str()));
    for lid in &lineages {
        let pop = sim.lineage_pop(lid);
        if pop < 3 {
            continue;
        }
        let era = sim.lineage_era(lid);
        let literacy_avg = sim.lineage_literacy(lid);
        let mut target_kind = Government::pick_kind_for(era, pop, literacy_avg);
        let existing = sim.tribes().governments.get(lid).map(|g| g.kind);
        // A small band keeps the chief it has while the chief lives (one the gods crowned, or a
        // chiefdom whose numbers fell): it only falls back to a leaderless band once the chief is gone.
        if target_kind == GovernmentKind::Tribal && existing == Some(GovernmentKind::Chiefdom) {
            let chief = sim
                .tribes()
                .governments
                .get(lid)
                .and_then(|g| g.leader_id.as_deref());
            if chief.is_some_and(|id| sim.people().iter().any(|o| o.alive() && o.id() == id)) {
                target_kind = GovernmentKind::Chiefdom;
            }
        }
        if existing != Some(target_kind) {
            if let Some(government) = sim.tribes_mut().governments.get_mut(lid) {
                government.transition_to(target_kind, now);
            } else {
                let government = Government::new(lid.clone(), target_kind, sim.now());
                sim.tribes_mut().governments.insert(lid.clone(), government);
            }
            sim.event(
                sim.now(),
                "government_changed",
                Who::Named(lid),
                &format!("formed a {}", target_kind.name()),
            );
            let tick = sim.now();
            let entry_msg = format!("our tribe became a {}", target_kind.name());
            for o in sim.people_mut().iter_mut() {
                if !o.alive() || &o.lineage_id() != lid {
                    continue;
                }
                o.log_life(tick, "civ", entry_msg.clone());
            }
        }
        // A government may be declared immediately, but its physical seat is
        // a real construction project. Retry on later government ticks when
        // the lineage initially lacks materials instead of granting it free.
        if let Some(seat) = seat_building_for(target_kind.name()) {
            let already = sim.seat_exists(seat, lid);
            let (cx, cy) = sim.lineage_center(lid);
            if !already && (cx != 0 || cy != 0) {
                sim.start_seat(lid, seat, cx, cy);
            }
        }
    }
    for lid in &lineages {
        let era = sim.lineage_era(lid);
        let tick = sim.now();
        if let Some(g) = sim.tribes_mut().governments.get_mut(lid) {
            try_enact_law(g, era, tick);
        }
    }
    pick_leaders(sim, &lineages);
}

pub(crate) fn try_enact_law(g: &mut Government, era: Era, tick: u64) {
    use LawKind::*;
    let candidates = [
        NoMurder,
        NoTheft,
        Marriage,
        Inheritance,
        Worship,
        PropertyRights,
        Religion,
        MilitaryService,
        Taxation,
        Education,
        FreedomOfSpeech,
        NoSlavery,
        SafetyNet,
        Healthcare,
        EqualRights,
        ChildLabour,
        EnvironmentalProtection,
        DigitalRights,
        Suffrage,
    ];
    for k in candidates {
        if k.era_appearance() <= era && !g.laws.iter().any(|l| l.kind == k) {
            g.laws.push(Law {
                kind: k,
                enacted_tick: tick,
            });
            return;
        }
    }
}

pub(crate) fn tick_leader_influence(sim: &mut impl World) {
    let leader_attitudes: crate::hashing::FxHashMap<String, Vec<(String, f32)>> = {
        let mut out: crate::hashing::FxHashMap<String, Vec<(String, f32)>> =
            crate::hashing::FxHashMap::default();
        for o in sim.people().iter() {
            if !o.alive() || !o.office().is_leader() {
                continue;
            }
            let mut entries: Vec<(String, f32)> = Vec::new();
            for (lid, &att) in o.attitudes().iter() {
                if att.abs() > 0.05 {
                    entries.push((lid.to_string(), att));
                }
            }
            if !entries.is_empty() {
                out.insert(o.lineage_id().to_string(), entries);
            }
        }
        out
    };
    if leader_attitudes.is_empty() {
        return;
    }
    for o in sim.people_mut().iter_mut() {
        if !o.alive() || o.office().is_leader() {
            continue;
        }
        let Some(entries) = leader_attitudes.get(o.lineage_id().as_str()) else {
            continue;
        };
        for (target_lid, leader_att) in entries.iter() {
            let cur = o.attitudes().get(target_lid.as_str()).copied().unwrap_or(0.0);
            let diff = leader_att - cur;
            let new_val = cur + diff * 0.10;
            o.feel(target_lid.clone().into(), new_val.clamp(-1.0, 1.0));
        }
    }
}

/// Fewest people of means for an election to be left to them.
const MIN_PROPERTIED_VOTERS: usize = 3;

/// Who votes in an election: every grown person under universal suffrage, before it only those with some
/// wealth of their own (unless they are too few to choose a leader).
fn franchise(sim: &impl World, grown: &[(usize, f32)], universal: bool) -> Vec<usize> {
    let everyone = grown.iter().map(|&(i, _)| i);
    if universal {
        return everyone.collect();
    }
    let propertied: Vec<usize> = everyone
        .clone()
        .filter(|&i| sim.people()[i].wealth() > 1)
        .collect();
    if propertied.len() < MIN_PROPERTIED_VOTERS {
        return everyone.collect();
    }
    propertied
}

pub(crate) fn pick_leaders(sim: &mut impl World, lineages: &[String]) {
    use rand::RngExt;
    let mut announcements: Vec<(u64, String)> = Vec::new();
    let tick = sim.now();

    // Single O(n) pass: clear every leader flag and bucket eligible
    // (adult/elder) candidates by lineage, instead of re-scanning the whole
    // organism list once per lineage.
    let mut candidates_by_lineage: HashMap<String, Vec<(usize, f32)>> = HashMap::default();
    for i in 0..sim.people().len() {
        let o = &mut sim.people_mut()[i];
        o.office_mut().lead(false);
        if !o.alive() {
            continue;
        }
        let stage = o.age_stage();
        if stage != AgeStage::Adult && stage != AgeStage::Elder {
            continue;
        }
        let score =
            o.social_tendency() + o.memory_strength() + o.curiosity() + (o.literacy() * 0.5) + o.statecraft();
        candidates_by_lineage
            .entry(o.lineage_id().to_string())
            .or_default()
            .push((i, score));
    }

    for lid in lineages {
        let Some(g) = sim.tribes().governments.get(lid) else {
            continue;
        };
        let kind = g.kind;
        if kind.leader_count() == 0 {
            continue;
        }
        let want = kind.leader_count() as usize;
        let prev_leader_id = g.leader_id.clone();
        let universal = g.has_law(LawKind::Suffrage);

        let Some(candidates) = candidates_by_lineage.get_mut(lid) else {
            continue;
        };
        if candidates.is_empty() {
            continue;
        }
        candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));

        let prev_leader_alive = prev_leader_id
            .as_ref()
            .map(|pid| candidates.iter().any(|c| &sim.people()[c.0].id() == pid))
            .unwrap_or(false);

        // A living monarch reigns until death — but may be toppled in a coup.
        let coup = prev_leader_alive
            && kind.is_hereditary()
            && candidates.len() > 1
            && sim.draws().random::<f32>() < 0.02;

        let mut primary_idx = candidates[0].0;
        let mut event: Option<&str> = None;
        if prev_leader_alive && !coup {
            if let Some(pid) = &prev_leader_id {
                if let Some(c) = candidates.iter().find(|c| &sim.people()[c.0].id() == pid) {
                    primary_idx = c.0;
                }
            }
        } else if coup {
            // Highest-scoring challenger who is not the deposed ruler.
            if let Some(c) = candidates.iter().find(|c| {
                prev_leader_id
                    .as_ref()
                    .is_none_or(|p| sim.people()[c.0].id() != *p)
            }) {
                primary_idx = c.0;
            }
            event = Some("seized power in a coup");
        } else {
            // Vacant throne. Hereditary lines pass to an heir if one lives.
            if kind.is_hereditary() {
                if let Some(pid) = &prev_leader_id {
                    let heir = candidates.iter().find(|c| {
                        let o = &sim.people()[c.0];
                        o.parent_id() == *pid || o.father_id() == Some(pid.as_str())
                    });
                    if let Some(h) = heir {
                        primary_idx = h.0;
                        event = Some("succeeds to the throne as heir");
                    } else {
                        event = Some("takes the throne, the old line ended");
                    }
                }
            }
        }

        // A local election pits the incumbent against the strongest challenger.
        // Count personal trust, support for a neighbor in similar circumstances
        // and the candidate's public reputation. Ties retain the incumbent.
        if prev_leader_alive
            && candidates.len() >= 3
            && matches!(
                kind,
                GovernmentKind::Republic | GovernmentKind::Democracy | GovernmentKind::Federation
            )
        {
            let year = crate::sim::cosmos::YEAR_LENGTH_TICKS;
            let campaign = crate::sim::beat::lands(tick, year, year - crate::sim::cosmos::DAY_LENGTH);
            let vote = tick > 0 && crate::sim::beat::falls(tick, year);
            if campaign || vote {
                let incumbent = primary_idx;
                let challenger = candidates.iter().find(|c| c.0 != incumbent).unwrap().0;
                if campaign {
                    for i in [incumbent, challenger] {
                        let candidate = &mut sim.people_mut()[i];
                        let pitch = if candidate.wealth() <= 1 {
                            "campaigning for household relief"
                        } else {
                            "campaigning for public works"
                        };
                        candidate.think(pitch, tick);
                        sim.event(tick, "campaign", Who::Person(i), pitch);
                    }
                }
                if vote {
                    let score = |i| candidates.iter().find(|c| c.0 == i).unwrap().1;
                    let (base_a, base_b) = (score(incumbent), score(challenger));
                    let voters = franchise(sim, candidates, universal);
                    let votes = voters
                        .iter()
                        .filter(|&&i| {
                            let voter = &sim.people()[i];
                            let support = |j: usize, base: f32| {
                                let person = &sim.people()[j];
                                let affinity = if (person.wealth() <= 1) == (voter.wealth() <= 1) {
                                    0.35
                                } else {
                                    0.
                                };
                                base * 0.25
                                    + voter
                                        .trust()
                                        .get(person.id().as_str())
                                        .copied()
                                        .unwrap_or_default()
                                    + affinity
                            };
                            support(challenger, base_b) > support(incumbent, base_a)
                        })
                        .count();
                    if votes * 2 > voters.len() {
                        primary_idx = challenger;
                    }

                    let count = votes.max(voters.len() - votes);
                    sim.event(
                        tick,
                        "election",
                        Who::Person(primary_idx),
                        &format!("won {count} of {} votes", voters.len()),
                    );
                }
            }
        }

        let council_idx: Vec<usize> = candidates
            .iter()
            .map(|c| c.0)
            .filter(|&i| i != primary_idx)
            .take(want.saturating_sub(1))
            .collect();
        let leader_id = sim.people()[primary_idx].id();

        sim.people_mut()[primary_idx].office_mut().lead(true);
        for &ci in &council_idx {
            sim.people_mut()[ci].office_mut().lead(true);
        }
        let council_ids: Vec<String> = council_idx
            .iter()
            .map(|&i| sim.people()[i].id().to_string())
            .collect();

        if let Some(verb) = event {
            let lname = sim
                .tribes()
                .lineage_names
                .get(lid)
                .cloned()
                .unwrap_or_else(|| lid.clone());
            let leader_name = sim.people()[primary_idx].name().to_string();
            announcements.push((
                tick,
                format!("\u{1F451} {} of the {} {}.", leader_name, lname, verb),
            ));
        }

        if let Some(g) = sim.tribes_mut().governments.get_mut(lid) {
            g.leader_id = Some(leader_id.to_string());
            g.council_ids = council_ids;
        }
    }
    for (t, line) in announcements {
        sim.event(t, "government_changed", Who::Named("world"), &line);
        sim.add_headline((t, line));
    }
}

#[cfg(test)]
#[path = "politics_election_tests.rs"]
mod election_tests;

#[cfg(test)]
#[path = "politics_language_tests.rs"]
mod language_tests;
