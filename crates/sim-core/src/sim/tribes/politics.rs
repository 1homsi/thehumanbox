use crate::hashing::{FxHashMap as HashMap, FxHashSet as HashSet};
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::construction::*;
use crate::sim::simulation::civ_tick::lineage_center;
use crate::sim::simulation::civ_tick::lineage_era;
use crate::sim::simulation::civ_tick::lineage_literacy;
use crate::sim::simulation::civ_tick::lineage_pop;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

/// Extra goodwill an alliance takes between peoples without a word in common.
const STRANGE_TONGUE: f32 = 0.12;

pub(crate) fn tick_diplomacy(sim: &mut Simulation) {
    use crate::intern::Sym;
    use crate::sim::war::warfare::{
        establish_treaty_from, has_active_battle_between, has_active_treaty_between, TreatyKind,
    };
    let tick = sim.tick_count;
    let mut sums: HashMap<(Sym, Sym), (f32, u32)> = HashMap::default();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        for (other, att) in o.conflict.attitudes().iter() {
            if other == &o.lineage_id {
                continue;
            }
            let e = sums.entry((o.lineage_id, *other)).or_insert((0.0, 0));
            e.0 += *att;
            e.1 += 1;
        }
    }
    let avg = |a: Sym, b: Sym| -> Option<f32> { sums.get(&(a, b)).map(|(s, n)| s / *n as f32) };
    let mut lineages: Vec<Sym> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.lineage_id)
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    lineages.sort();
    let nations: Vec<Option<u32>> = lineages
        .iter()
        .map(|l| sim.tribes.crowns.nation_of.get(l.as_str()).copied())
        .collect();
    let mut formed = 0;
    for i in 0..lineages.len() {
        for j in (i + 1)..lineages.len() {
            if formed >= 2 {
                break;
            }
            let (a, b) = (lineages[i], lineages[j]);
            let same_side = a == b || matches!((nations[i], nations[j]), (Some(x), Some(y)) if x == y);
            if has_active_treaty_between(sim.war.treaties(), a, b, tick)
                || has_active_battle_between(sim.war.battles(), &a, &b)
                || same_side
            {
                continue;
            }
            let (ab, ba) = (avg(a, b), avg(b, a));
            if ab.is_none() && ba.is_none() && sim.war.diplomacy().relations.memories(&a, &b).is_empty() {
                continue;
            }
            let opinion = sim
                .opinion_with_mood(&a, &b, ab.unwrap_or(0.0))
                .min(sim.opinion_with_mood(&b, &a, ba.unwrap_or(0.0)));
            // Peoples who cannot follow each other need more goodwill to come to terms.
            if opinion <= 0.35
                || opinion
                    <= 0.35
                        + STRANGE_TONGUE * (1.0 - crate::sim::culture::tongues::understanding(sim, &a, &b))
            {
                continue;
            }
            if !establish_treaty_from(
                (&mut sim.war, &mut sim.organisms),
                &a,
                &b,
                TreatyKind::Alliance,
                tick,
                tick.saturating_add(12_000),
            ) {
                continue;
            }
            let na = sim
                .tribes
                .lineage_names
                .get(a.as_str())
                .cloned()
                .unwrap_or_else(|| a.to_string());
            let nb = sim
                .tribes
                .lineage_names
                .get(b.as_str())
                .cloned()
                .unwrap_or_else(|| b.to_string());
            let line = format!("\u{1F91D} {} and {} forged an alliance.", na, nb);
            push_event(&mut sim.events, tick, "treaty", "world", &line);
            sim.add_headline((tick, line));
            formed += 1;
        }
    }
}

pub(crate) fn tick_dynasty_watch(sim: &mut Simulation) {
    let mut pop_now: HashMap<String, u32> = HashMap::default();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        *pop_now.entry(o.lineage_id.to_string()).or_insert(0) += 1;
    }
    let tick = sim.tick_count;
    let tracked: Vec<String> = sim.tribes.lineage_peak_pop.keys().cloned().collect();
    for lid in tracked {
        let peak = sim.tribes.lineage_peak_pop.get(&lid).copied().unwrap_or(0);
        if pop_now.get(&lid).copied().unwrap_or(0) == 0 && peak >= 8 {
            let name = sim
                .tribes
                .lineage_names
                .get(&lid)
                .cloned()
                .unwrap_or_else(|| lid.clone());
            let line = format!(
                "\u{1F480} The {} dynasty has died out, after rising to {} strong.",
                name, peak
            );
            push_event(&mut sim.events, tick, "milestone", "world", &line);
            sim.add_headline((tick, line));
            sim.tribes.lineage_peak_pop.swap_remove(&lid);
        }
    }
    for (lid, n) in pop_now {
        let e = sim.tribes.lineage_peak_pop.entry(lid).or_insert(0);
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

pub(crate) fn tick_governments(sim: &mut Simulation) {
    // Sorted: `pick_leaders` (called below) rolls for coups against
    // `sim.rng`, so HashSet order decided who became monarch.
    let mut lineages: Vec<String> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.lineage_id.to_string())
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    lineages.sort();
    let alive_set: HashSet<&str> = lineages.iter().map(|s| s.as_str()).collect();
    sim.tribes
        .governments
        .retain(|k, _| alive_set.contains(k.as_str()));
    for lid in &lineages {
        let pop = lineage_pop(sim, lid);
        if pop < 3 {
            continue;
        }
        let era = lineage_era(sim, lid);
        let literacy_avg = lineage_literacy(sim, lid);
        let mut target_kind = Government::pick_kind_for(era, pop, literacy_avg);
        let existing = sim.tribes.governments.get(lid).map(|g| g.kind);
        // A small band keeps the chief it has while the chief lives (one the gods crowned, or a
        // chiefdom whose numbers fell): it only falls back to a leaderless band once the chief is gone.
        if target_kind == GovernmentKind::Tribal && existing == Some(GovernmentKind::Chiefdom) {
            let chief = sim
                .tribes
                .governments
                .get(lid)
                .and_then(|g| g.leader_id.as_deref());
            if chief.is_some_and(|id| sim.organisms.iter().any(|o| o.alive && o.id == id)) {
                target_kind = GovernmentKind::Chiefdom;
            }
        }
        if existing != Some(target_kind) {
            if let Some(government) = sim.tribes.governments.get_mut(lid) {
                government.transition_to(target_kind, sim.tick_count);
            } else {
                let government = Government::new(lid.clone(), target_kind, sim.tick_count);
                sim.tribes.governments.insert(lid.clone(), government);
            }
            push_event(
                &mut sim.events,
                sim.tick_count,
                "government_changed",
                lid,
                &format!("formed a {}", target_kind.name()),
            );
            let tick = sim.tick_count;
            let entry_msg = format!("our tribe became a {}", target_kind.name());
            for o in sim.organisms.iter_mut() {
                if !o.alive || &o.lineage_id != lid {
                    continue;
                }
                o.log_life(tick, "civ", entry_msg.clone());
            }
        }
        // A government may be declared immediately, but its physical seat is
        // a real construction project. Retry on later government ticks when
        // the lineage initially lacks materials instead of granting it free.
        if let Some(seat) = seat_building_for(target_kind.name()) {
            let already = sim
                .settlements
                .buildings
                .iter()
                .any(|b| b.kind == seat && b.owner_lineage.as_deref() == Some(lid.as_str()));
            let (cx, cy) = lineage_center(sim, lid);
            if !already && (cx != 0 || cy != 0) {
                try_start_building(sim, lid, seat, cx, cy);
            }
        }
    }
    for lid in &lineages {
        let era = lineage_era(sim, lid);
        let tick = sim.tick_count;
        if let Some(g) = sim.tribes.governments.get_mut(lid) {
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

pub(crate) fn tick_leader_influence(sim: &mut Simulation) {
    let leader_attitudes: crate::hashing::FxHashMap<String, Vec<(String, f32)>> = {
        let mut out: crate::hashing::FxHashMap<String, Vec<(String, f32)>> =
            crate::hashing::FxHashMap::default();
        for o in sim.organisms.iter() {
            if !o.alive || !o.is_leader {
                continue;
            }
            let mut entries: Vec<(String, f32)> = Vec::new();
            for (lid, &att) in o.conflict.attitudes().iter() {
                if att.abs() > 0.05 {
                    entries.push((lid.to_string(), att));
                }
            }
            if !entries.is_empty() {
                out.insert(o.lineage_id.to_string(), entries);
            }
        }
        out
    };
    if leader_attitudes.is_empty() {
        return;
    }
    for o in sim.organisms.iter_mut() {
        if !o.alive || o.is_leader {
            continue;
        }
        let Some(entries) = leader_attitudes.get(o.lineage_id.as_str()) else {
            continue;
        };
        for (target_lid, leader_att) in entries.iter() {
            let cur = o
                .conflict
                .attitudes()
                .get(target_lid.as_str())
                .copied()
                .unwrap_or(0.0);
            let diff = leader_att - cur;
            let new_val = cur + diff * 0.10;
            o.conflict
                .feel(target_lid.clone().into(), new_val.clamp(-1.0, 1.0));
        }
    }
}

/// Fewest people of means for an election to be left to them.
const MIN_PROPERTIED_VOTERS: usize = 3;

/// Who votes in an election: every grown person under universal suffrage, before it only those with some
/// wealth of their own (unless they are too few to choose a leader).
fn franchise(sim: &Simulation, grown: &[(usize, f32)], universal: bool) -> Vec<usize> {
    let everyone = grown.iter().map(|&(i, _)| i);
    if universal {
        return everyone.collect();
    }
    let propertied: Vec<usize> = everyone
        .clone()
        .filter(|&i| sim.organisms[i].wealth > 1)
        .collect();
    if propertied.len() < MIN_PROPERTIED_VOTERS {
        return everyone.collect();
    }
    propertied
}

pub(crate) fn pick_leaders(sim: &mut Simulation, lineages: &[String]) {
    use rand::RngExt;
    let mut announcements: Vec<(u64, String)> = Vec::new();
    let tick = sim.tick_count;

    // Single O(n) pass: clear every leader flag and bucket eligible
    // (adult/elder) candidates by lineage, instead of re-scanning the whole
    // organism list once per lineage.
    let mut candidates_by_lineage: HashMap<String, Vec<(usize, f32)>> = HashMap::default();
    for i in 0..sim.organisms.len() {
        let o = &mut sim.organisms[i];
        o.is_leader = false;
        if !o.alive {
            continue;
        }
        let stage = o.age_stage();
        if stage != AgeStage::Adult && stage != AgeStage::Elder {
            continue;
        }
        let score = o.traits.social_tendency
            + o.traits.memory_strength
            + o.traits.curiosity
            + (o.knowledge.literacy() * 0.5);
        candidates_by_lineage
            .entry(o.lineage_id.to_string())
            .or_default()
            .push((i, score));
    }

    for lid in lineages {
        let Some(g) = sim.tribes.governments.get(lid) else {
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
            .map(|pid| candidates.iter().any(|c| &sim.organisms[c.0].id == pid))
            .unwrap_or(false);

        // A living monarch reigns until death — but may be toppled in a coup.
        let coup = prev_leader_alive
            && kind.is_hereditary()
            && candidates.len() > 1
            && sim.rng.random::<f32>() < 0.02;

        let mut primary_idx = candidates[0].0;
        let mut event: Option<&str> = None;
        if prev_leader_alive && !coup {
            if let Some(pid) = &prev_leader_id {
                if let Some(c) = candidates.iter().find(|c| &sim.organisms[c.0].id == pid) {
                    primary_idx = c.0;
                }
            }
        } else if coup {
            // Highest-scoring challenger who is not the deposed ruler.
            if let Some(c) = candidates.iter().find(|c| {
                prev_leader_id
                    .as_ref()
                    .is_none_or(|p| sim.organisms[c.0].id != *p)
            }) {
                primary_idx = c.0;
            }
            event = Some("seized power in a coup");
        } else {
            // Vacant throne. Hereditary lines pass to an heir if one lives.
            if kind.is_hereditary() {
                if let Some(pid) = &prev_leader_id {
                    let heir = candidates.iter().find(|c| {
                        let o = &sim.organisms[c.0];
                        o.parent_id == *pid || o.father_id.as_deref() == Some(pid.as_str())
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
                        let candidate = &mut sim.organisms[i];
                        let pitch = if candidate.wealth <= 1 {
                            "campaigning for household relief"
                        } else {
                            "campaigning for public works"
                        };
                        candidate.think(pitch, tick);
                        push_event(&mut sim.events, tick, "campaign", &candidate.name, pitch);
                    }
                }
                if vote {
                    let score = |i| candidates.iter().find(|c| c.0 == i).unwrap().1;
                    let (base_a, base_b) = (score(incumbent), score(challenger));
                    let voters = franchise(sim, candidates, universal);
                    let votes = voters
                        .iter()
                        .filter(|&&i| {
                            let voter = &sim.organisms[i];
                            let support = |j: usize, base: f32| {
                                let person = &sim.organisms[j];
                                let affinity = if (person.wealth <= 1) == (voter.wealth <= 1) {
                                    0.35
                                } else {
                                    0.
                                };
                                base * 0.25
                                    + voter
                                        .org_trust
                                        .get(person.id.as_str())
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
                    let winner = &sim.organisms[primary_idx];
                    let count = votes.max(voters.len() - votes);
                    push_event(
                        &mut sim.events,
                        tick,
                        "election",
                        &winner.name,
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
        let leader_id = sim.organisms[primary_idx].id;

        sim.organisms[primary_idx].is_leader = true;
        for &ci in &council_idx {
            sim.organisms[ci].is_leader = true;
        }
        let council_ids: Vec<String> = council_idx
            .iter()
            .map(|&i| sim.organisms[i].id.to_string())
            .collect();

        if let Some(verb) = event {
            let lname = sim
                .tribes
                .lineage_names
                .get(lid)
                .cloned()
                .unwrap_or_else(|| lid.clone());
            let leader_name = sim.organisms[primary_idx].name.clone();
            announcements.push((
                tick,
                format!("\u{1F451} {} of the {} {}.", leader_name, lname, verb),
            ));
        }

        if let Some(g) = sim.tribes.governments.get_mut(lid) {
            g.leader_id = Some(leader_id.to_string());
            g.council_ids = council_ids;
        }
    }
    for (t, line) in announcements {
        push_event(&mut sim.events, t, "government_changed", "world", &line);
        sim.add_headline((t, line));
    }
}

#[cfg(test)]
mod election_tests {
    use super::*;
    #[test]
    fn challengers_need_a_majority_and_must_wait_for_election_day() {
        let mut sim = Simulation::new(71);
        sim.organisms.truncate(5);
        for o in &mut sim.organisms {
            o.lineage_id = "clan".into();
            o.alive = true;
            o.age = 2000;
            o.max_age = 4000;
            o.wealth = 2;
            o.traits.social_tendency = 0.3;
            o.traits.memory_strength = 0.3;
            o.traits.curiosity = 0.3;
            o.knowledge.set_literacy(0.);
        }
        let incumbent = sim.organisms[0].id;
        let challenger = sim.organisms[1].id;
        sim.organisms[1].traits.social_tendency = 0.9;
        for o in &mut sim.organisms {
            o.org_trust.insert(challenger.to_string(), 1.);
        }
        let mut gov = Government::new("clan".into(), GovernmentKind::Republic, 0);
        gov.leader_id = Some(incumbent.to_string());
        sim.tribes.governments.insert("clan".into(), gov);
        sim.tick_count = crate::sim::cosmos::YEAR_LENGTH_TICKS - crate::sim::cosmos::DAY_LENGTH;
        pick_leaders(&mut sim, &["clan".into()]);
        assert_eq!(
            sim.tribes.governments["clan"].leader_id.as_deref(),
            Some(incumbent.as_str())
        );
        assert_eq!(sim.events.iter().filter(|e| e.etype == "campaign").count(), 2);
        sim.tick_count += crate::sim::cosmos::DAY_LENGTH;
        pick_leaders(&mut sim, &["clan".into()]);
        assert_eq!(
            sim.tribes.governments["clan"].leader_id.as_deref(),
            Some(challenger.as_str())
        );
        assert!(sim.events.iter().any(|e| e.etype == "election"));
    }

    /// Three people of means trust the incumbent and four poor ones the challenger; who wins the election?
    fn winner(suffrage: bool) -> (bool, String) {
        let mut sim = Simulation::new(71);
        sim.organisms = (0..7)
            .map(|i| {
                let mut o = crate::organism::organism::Organism::new(
                    format!("voter{i}"),
                    String::new(),
                    0.0,
                    0.0,
                    0,
                    String::new(),
                    "clan",
                    4000,
                    Default::default(),
                );
                o.age = 2000;
                o.wealth = if i < 3 { 9 } else { 0 };
                let choice = if i < 3 { "voter0" } else { "voter3" };
                o.org_trust.insert(choice.to_string(), 1.0);
                o
            })
            .collect();
        sim.organisms[3].traits.social_tendency += 0.1;
        let mut government = Government::new("clan".into(), GovernmentKind::Republic, 0);
        government.leader_id = Some("voter0".into());
        if suffrage {
            government.laws.push(Law {
                kind: LawKind::Suffrage,
                enacted_tick: 0,
            });
        }
        sim.tribes.governments.insert("clan".into(), government);
        sim.tick_count = crate::sim::cosmos::YEAR_LENGTH_TICKS;
        pick_leaders(&mut sim, &["clan".into()]);
        let election = sim.events.iter().find(|e| e.etype == "election").expect("held");
        let changed = sim.tribes.governments["clan"].leader_id.as_deref() == Some("voter3");
        (changed, election.detail.clone())
    }

    #[test]
    fn suffrage_gives_the_poor_a_vote() {
        assert_eq!(winner(false), (false, "won 3 of 3 votes".to_string()));
        assert_eq!(winner(true), (true, "won 4 of 7 votes".to_string()));
    }
}

#[cfg(test)]
mod language_tests {
    use super::*;

    /// Two friendly peoples without a word in common.
    fn friendly_strangers(goodwill: f32) -> Simulation {
        let mut sim = Simulation::new(94);
        sim.organisms.truncate(8);
        sim.war.clear_treaties();
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.lineage_id = if i < 4 { "river".into() } else { "hill".into() };
            o.conflict.forget_all();
            let other = if i < 4 { "hill" } else { "river" };
            o.conflict
                .feel(other.into(), goodwill / crate::sim::war::relations::MOOD_SHARE);
        }
        crate::sim::culture::tongues::speak_apart(&mut sim);
        sim
    }

    #[test]
    fn an_interpreter_brings_the_same_two_peoples_to_a_treaty_sooner() {
        let mut sim = friendly_strangers(0.44);
        tick_diplomacy(&mut sim);
        assert!(sim.war.treaties().is_empty(), "they cannot follow each other yet");
        sim.organisms[0].heritage.learn_tongue("hill".into(), 1.0);
        tick_diplomacy(&mut sim);
        assert_eq!(sim.war.treaties().len(), 1);
    }

    #[test]
    fn enough_goodwill_needs_no_common_language() {
        let mut sim = friendly_strangers(0.55);
        tick_diplomacy(&mut sim);
        assert_eq!(sim.war.treaties().len(), 1);
    }
}
