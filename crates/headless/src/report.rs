use super::*;

pub(super) fn print_history(sim: &Simulation, thought_freq: HashMap<String, u64>) {
    let h = &sim.history;
    println!(
        "births:      {}  |  deaths: old={} starv={} dehy={} sick={} combat={} beasts={} drowned={} fire={} disaster={}",
        h.births,
        h.deaths_old_age,
        h.deaths_starvation,
        h.deaths_dehydration,
        h.deaths_sickness,
        h.deaths_combat,
        h.deaths_beasts,
        h.deaths_drowning,
        h.deaths_fire,
        h.deaths_disaster
    );
    println!(
        "alliances:   {}  challenges: {}  gifts: {}",
        h.alliances_formed, h.challenges_total, h.gifts_total
    );
    println!("droughts:    {}  outbreaks: {}", h.droughts, h.outbreaks);

    let mut freq_vec: Vec<(String, u64)> = thought_freq.into_iter().collect();
    freq_vec.sort_by_key(|e| std::cmp::Reverse(e.1));
    // THB_TOP_THOUGHTS lists more than the default ten when digging into behaviour.
    let top = std::env::var("THB_TOP_THOUGHTS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(10);
    println!("\nTop behaviors (thought frequency across all organism-ticks):");
    for (thought, count) in freq_vec.iter().take(top) {
        println!("  {:>10}  {}", count, thought);
    }
}

pub(super) fn print_economy(sim: &Simulation) {
    let fire_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("fire"))
        .count();
    let shelter_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("shelter"))
        .count();
    let hunt_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("hunt"))
        .count();
    let medicine_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("medicine"))
        .count();
    let barter_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("barter"))
        .count();
    let currency_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("currency"))
        .count();
    let wood_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("woodcutting"))
        .count();
    let forestry_disc = sim
        .organisms
        .iter()
        .filter(|o| o.knowledge.discoveries().contains("forestry"))
        .count();
    let rich_n = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.knowledge.discoveries().contains("rich"))
        .count();
    let poor_n = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.knowledge.discoveries().contains("poor"))
        .count();
    println!(
        "\nDiscoveries (ever, alive+dead):  fire={}  shelter={}  hunt={}  medicine={}  woodcutting={}  forestry={}  barter={}  currency={}",
        fire_disc, shelter_disc, hunt_disc, medicine_disc, wood_disc, forestry_disc, barter_disc, currency_disc
    );
    println!(
        "Wealth split (alive):  rich={}  poor={}  trades_log={}",
        rich_n,
        poor_n,
        sim.economy.trades().len()
    );

    let mut goods_totals: HashMap<String, u64> = HashMap::new();
    let mut goods_holders: HashMap<String, u64> = HashMap::new();
    for o in sim.organisms.iter().filter(|o| o.alive) {
        for (k, n) in o.belongings.tools() {
            if *n == 0 {
                continue;
            }
            *goods_totals.entry(k.clone()).or_insert(0) += *n as u64;
            *goods_holders.entry(k.clone()).or_insert(0) += 1;
        }
    }
    if !goods_totals.is_empty() {
        let mut goods_vec: Vec<(String, u64)> = goods_totals.into_iter().collect();
        goods_vec.sort_by_key(|e| std::cmp::Reverse(e.1));
        println!("\nGoods in circulation (alive holders):");
        for (good, total) in goods_vec.iter().take(20) {
            let holders = goods_holders.get(good).copied().unwrap_or(0);
            println!("  {:>4} total  {:>3} holders  {}", total, holders, good);
        }
    }
    let mut trade_goods: HashMap<String, u64> = HashMap::new();
    for t in sim.economy.trades() {
        *trade_goods.entry(t.good.clone()).or_insert(0) += t.amount as u64;
    }
    if !trade_goods.is_empty() {
        let mut tg: Vec<(String, u64)> = trade_goods.into_iter().collect();
        tg.sort_by_key(|e| std::cmp::Reverse(e.1));
        println!("Trade volume by good:");
        for (g, n) in tg.iter().take(15) {
            println!("  {:>4}  {}", n, g);
        }
    }
}

pub(super) fn print_coverage(sim: &Simulation) {
    if !sim.action_counts.is_empty() {
        let mut rows: Vec<(&'static str, u64)> = sim.action_counts.iter().map(|(k, v)| (*k, *v)).collect();
        rows.sort_by_key(|e| std::cmp::Reverse(e.1));
        println!("\nRound-9 category coverage (action firings):");
        for (cat, n) in rows {
            println!("  {:>7}  {}", n, cat);
        }
    }
    if !sim.decision_counts.is_empty() {
        let total: u64 = sim.decision_counts.values().sum();
        let mut rows: Vec<(&'static str, u64)> = sim.decision_counts.iter().map(|(k, v)| (*k, *v)).collect();
        rows.sort_by_key(|e| std::cmp::Reverse(e.1));
        println!("\nDecision origin coverage:");
        for (origin, n) in rows {
            let pct = if total > 0 {
                (n as f64 / total as f64) * 100.0
            } else {
                0.0
            };
            println!("  {:>7}  {:>5.1}%  {}", n, pct, origin);
        }
    }
    let mut era_counts: HashMap<String, usize> = HashMap::new();
    for era in sim.tribes.eras().values() {
        *era_counts.entry(era.name().to_string()).or_insert(0) += 1;
    }
    let mut era_pairs: Vec<(String, usize)> = era_counts.into_iter().collect();
    era_pairs.sort_by_key(|e| std::cmp::Reverse(e.1));
    print!("Lineage eras:");
    for (e, c) in era_pairs.iter() {
        print!(" {}={}", e, c)
    }
    println!();
    if !sim.tribes.eras().is_empty() {
        let mut lineage_discoveries: HashMap<String, HashSet<String>> = HashMap::new();
        let mut lineage_pop: HashMap<String, usize> = HashMap::new();
        for org in sim.organisms.iter().filter(|o| o.alive) {
            *lineage_pop.entry(org.lineage_id.to_string()).or_insert(0) += 1;
            let entry = lineage_discoveries.entry(org.lineage_id.to_string()).or_default();
            for d in org.knowledge.discoveries() {
                entry.insert(d.clone());
            }
        }
        let mut blockers: Vec<(String, String, usize, usize, Vec<&str>)> = sim
            .tribes
            .eras()
            .iter()
            .filter_map(|(lid, era)| {
                let next = era.advance()?;
                let pop = *lineage_pop.get(lid.as_str()).unwrap_or(&0);
                let required_pop = next.pop_threshold();
                let known = lineage_discoveries.get(lid.as_str());
                let missing: Vec<&str> = next
                    .required_discoveries()
                    .iter()
                    .copied()
                    .filter(|d| !known.is_some_and(|set| set.contains(*d)))
                    .collect();
                if missing.is_empty() && pop >= required_pop {
                    return None;
                }
                Some((
                    lid.to_string(),
                    next.name().to_string(),
                    pop,
                    required_pop,
                    missing,
                ))
            })
            .collect();
        blockers.sort_by(|a, b| b.2.cmp(&a.2).then_with(|| a.1.cmp(&b.1)));
        if !blockers.is_empty() {
            println!("Era advancement blockers:");
            for (lid, next, pop, required_pop, missing) in blockers.into_iter().take(8) {
                let name = sim
                    .tribes
                    .names()
                    .get(&lid)
                    .cloned()
                    .unwrap_or_else(|| lid.chars().take(8).collect());
                let pop_gate = if pop < required_pop {
                    format!(" pop {pop}/{required_pop}")
                } else {
                    String::new()
                };
                let missing_gate = if missing.is_empty() {
                    String::new()
                } else {
                    format!(" missing {}", missing.join(","))
                };
                println!("  {} -> {}{}{}", name, next, pop_gate, missing_gate);
            }
        }
    }
}

pub(super) fn print_mood(sim: &Simulation) {
    let mut aspirations: HashMap<String, usize> = HashMap::new();
    let mut joy_count = 0usize;
    let mut grief_count = 0usize;
    let mut joy_total = 0u64;
    let mut witnessed_count = 0usize;
    let mut life_log_total = 0usize;
    for o in sim.organisms.iter().filter(|o| o.alive) {
        if !o.aspiration.is_empty() {
            *aspirations.entry(o.aspiration.clone()).or_insert(0) += 1;
        }
        if o.joy_ticks > 0 {
            joy_count += 1;
            joy_total += o.joy_ticks as u64;
        }
        if o.grief_ticks > 0 {
            grief_count += 1;
        }
        for entry in &o.life_log {
            life_log_total += 1;
            if entry.category == "witnessed" {
                witnessed_count += 1;
            }
        }
    }
    println!("\n=== ALIVE SYSTEMS ===");
    println!(
        "Aspirations assigned: {} (across {} types)",
        aspirations.values().sum::<usize>(),
        aspirations.len()
    );
    let mut asp_pairs: Vec<(String, usize)> = aspirations.into_iter().collect();
    asp_pairs.sort_by_key(|e| std::cmp::Reverse(e.1));
    for (asp, n) in asp_pairs.iter() {
        println!("  {:>4}  {}", n, asp);
    }
    let joy_avg = if joy_count > 0 {
        joy_total / joy_count as u64
    } else {
        0
    };
    println!(
        "Joy ticks active: {} orgs (avg {} ticks each)",
        joy_count, joy_avg
    );
    println!("Grief ticks active: {} orgs", grief_count);
    println!(
        "Witnessed life_log entries: {} (of {} total life-log)",
        witnessed_count, life_log_total
    );

    {
        let mut by_kind: HashMap<String, u64> = HashMap::new();
        let mut total_mem = 0u64;
        let mut sal_sum = 0.0f64;
        let mut alive_with_mem = 0u64;
        let mut most_recalled: Option<(String, u32, String)> = None;
        for o in sim.organisms.iter().filter(|o| o.alive) {
            if !o.memories.is_empty() {
                alive_with_mem += 1;
            }
            for m in o.memories.entries.iter() {
                *by_kind.entry(m.kind.label().to_string()).or_insert(0) += 1;
                total_mem += 1;
                sal_sum += m.salience as f64;
                if m.recall_count > 0 {
                    let take = match &most_recalled {
                        None => true,
                        Some((_, rc, _)) => m.recall_count > *rc,
                    };
                    if take {
                        most_recalled = Some((o.name.clone(), m.recall_count, m.text.clone()));
                    }
                }
            }
        }
        let avg_sal = if total_mem > 0 {
            sal_sum / total_mem as f64
        } else {
            0.0
        };
        println!(
            "\nMemory store: {} entries across {} living orgs (avg salience {:.2})",
            total_mem, alive_with_mem, avg_sal
        );
        let mut pairs: Vec<(String, u64)> = by_kind.into_iter().collect();
        pairs.sort_by_key(|e| std::cmp::Reverse(e.1));
        for (k, n) in pairs.iter() {
            println!("  {:>6} {}", n, k);
        }
        if let Some((name, rc, text)) = most_recalled {
            let preview = if text.chars().count() > 64 {
                format!("{}…", sim_core::text::prefix_chars(&text, 64))
            } else {
                text
            };
            println!("  most-recalled: {} ({}x) — {}", name, rc, preview);
        }

        let mut deepest_grief: Option<(String, String)> = None;
        let mut greatest_joy: Option<(String, String)> = None;
        let mut deepest_grief_score: f32 = 0.0;
        let mut greatest_joy_score: f32 = 0.0;
        for o in sim.organisms.iter().filter(|o| o.alive) {
            for m in o.memories.entries.iter() {
                if m.emotion <= -2 {
                    let score = (-m.emotion as f32) * m.salience;
                    if score > deepest_grief_score {
                        deepest_grief_score = score;
                        deepest_grief = Some((o.name.clone(), m.text.clone()));
                    }
                }
                if m.emotion >= 2 {
                    let score = m.emotion as f32 * m.salience;
                    if score > greatest_joy_score {
                        greatest_joy_score = score;
                        greatest_joy = Some((o.name.clone(), m.text.clone()));
                    }
                }
            }
        }
        if let Some((name, text)) = greatest_joy {
            let preview = if text.chars().count() > 64 {
                format!("{}…", sim_core::text::prefix_chars(&text, 64))
            } else {
                text
            };
            println!("  greatest joy: {} — {}", name, preview);
        }
        if let Some((name, text)) = deepest_grief {
            let preview = if text.chars().count() > 64 {
                format!("{}…", sim_core::text::prefix_chars(&text, 64))
            } else {
                text
            };
            println!("  deepest grief: {} — {}", name, preview);
        }
    }
}

pub(super) fn print_institutions(sim: &Simulation) {
    if !sim.workshop_hits.is_empty() {
        println!("\n=== WORKSHOP BONUS ===");
        let mut rows: Vec<(&str, (u64, u64))> = sim.workshop_hits.iter().map(|(k, v)| (*k, *v)).collect();
        rows.sort_by_key(|e| std::cmp::Reverse(e.1 .0 + e.1 .1));
        let (mut h, mut m) = (0u64, 0u64);
        for (cat, (hit, miss)) in &rows {
            let total = hit + miss;
            let pct = if total > 0 {
                *hit as f64 * 100.0 / total as f64
            } else {
                0.0
            };
            println!(
                "  {:<18} {:>6} hit / {:>6} miss  ({:.1}% near workshop)",
                cat, hit, miss, pct
            );
            h += hit;
            m += miss;
        }
        let total = h + m;
        let pct = if total > 0 {
            h as f64 * 100.0 / total as f64
        } else {
            0.0
        };
        println!(
            "  {:<18} {:>6} hit / {:>6} miss  ({:.1}% overall)",
            "TOTAL", h, m, pct
        );
    }

    println!("\n=== CIVILIZATION ===");
    let total_adherents: u32 = sim.culture.religions().iter().map(|r| r.adherents).sum();
    let milestones_hit: usize = sim
        .culture
        .religions()
        .iter()
        .filter(|r| r.last_milestone.is_some())
        .count();
    println!(
        "Religions: {}   total_adherents={}   milestone_crossings={}",
        sim.culture.religions().len(),
        total_adherents,
        milestones_hit
    );
    if !sim.culture.religions().is_empty() {
        let mut religions_sorted: Vec<_> = sim.culture.religions().iter().collect();
        religions_sorted.sort_by_key(|r| std::cmp::Reverse(r.adherents));
        for r in religions_sorted.iter().take(5) {
            let last = r
                .last_milestone
                .map(|m| format!(" peaked@{}", m))
                .unwrap_or_default();
            println!(
                "  {:<20} kind={:<14} adherents={}{}",
                r.name,
                format!("{:?}", r.kind),
                r.adherents,
                last
            );
        }
    }

    let total_treasury: u64 = sim.tribes.governments().values().map(|g| g.treasury).sum();
    let mut gov_kinds: HashMap<String, usize> = HashMap::new();
    for g in sim.tribes.governments().values() {
        *gov_kinds.entry(g.kind.name().to_string()).or_insert(0) += 1;
    }
    println!(
        "Governments: {}   total_treasury={}",
        sim.tribes.governments().len(),
        total_treasury
    );
    if !gov_kinds.is_empty() {
        let mut gk: Vec<(String, usize)> = gov_kinds.into_iter().collect();
        gk.sort_by_key(|e| std::cmp::Reverse(e.1));
        print!("  kinds:");
        for (k, n) in gk.iter() {
            print!(" {}={}", k, n);
        }
        println!();
    }
    let leader_count = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.office.is_leader())
        .count();
    println!("  leaders alive: {}", leader_count);
}

pub(super) fn print_society(sim: &Simulation) {
    let mut bldg_by_kind: HashMap<String, usize> = HashMap::new();
    for b in sim.settlements.buildings() {
        *bldg_by_kind.entry(b.kind.name().to_string()).or_insert(0) += 1;
    }
    println!("Buildings: {} total", sim.settlements.buildings().len());
    let mut bbk: Vec<(String, usize)> = bldg_by_kind.into_iter().collect();
    bbk.sort_by_key(|e| std::cmp::Reverse(e.1));
    for (k, n) in bbk.iter().take(12) {
        println!("  {:>4}  {}", n, k);
    }

    println!(
        "Books: {}   Artworks: {}   Festivals: {}",
        sim.culture.books().len(),
        sim.culture.artworks().len(),
        sim.culture.festivals().len()
    );
    if !sim.culture.books().is_empty() {
        let total_copies: u32 = sim.culture.books().iter().map(|b| b.copies).sum();
        println!("  total book copies: {}", total_copies);
    }

    let mut spec_counts: HashMap<String, usize> = HashMap::new();
    let mut partnered = 0usize;
    let mut total_children = 0u64;
    let mut adult_count = 0usize;
    let mut friendship_total = 0u64;
    let mut age_at_death_sum = 0u64;
    let mut age_at_death_n = 0u64;
    for o in sim.organisms.iter() {
        if !o.alive {
            if o.age > 0 {
                age_at_death_sum += o.age as u64;
                age_at_death_n += 1;
            }
            continue;
        }
        if let Some(s) = o.belongings.specialty() {
            *spec_counts.entry(s.to_owned()).or_insert(0) += 1;
        }
        if o.partner_id.is_some() {
            partnered += 1;
        }
        total_children += o.children_count as u64;
        if o.age > 200 {
            adult_count += 1;
        }
        friendship_total += o.friends.len() as u64;
    }
    let mut sc: Vec<(String, usize)> = spec_counts.into_iter().collect();
    sc.sort_by_key(|e| std::cmp::Reverse(e.1));
    println!("\nFamily / society:");
    println!("  partnerships:   {}", partnered / 2);
    println!("  total children: {}", total_children);
    let avg_children = if adult_count > 0 {
        total_children as f64 / adult_count as f64
    } else {
        0.0
    };
    println!("  avg children per adult: {:.2}", avg_children);
    println!("  friendships:    {}", friendship_total);
    if let Some(mean_age) = age_at_death_sum.checked_div(age_at_death_n) {
        println!("  mean age at death: {} ticks", mean_age);
    }
    if !sc.is_empty() {
        print!("  specialties:");
        for (s, n) in sc.iter().take(10) {
            print!(" {}={}", s, n);
        }
        println!();
    }
}

pub(super) fn print_progress(sim: &Simulation) {
    let n_lineages = sim.tribes.eras().len().max(1);
    let era_idx_sum: u64 = sim.tribes.eras().values().map(|e| *e as u64).sum();
    let era_idx_max: u64 = sim.tribes.eras().values().map(|e| *e as u64).max().unwrap_or(0);
    let era_idx_avg = era_idx_sum as f64 / n_lineages as f64;
    println!(
        "Civ progression: era_avg={:.2} era_max={} headlines={}",
        era_idx_avg,
        era_idx_max,
        sim.headlines.len()
    );
    {
        let mut by_kind: HashMap<String, usize> = HashMap::new();
        for a in sim.wildlife.animals().iter().filter(|a| a.alive) {
            *by_kind.entry(a.kind.name().to_string()).or_insert(0) += 1;
        }
        let mut row: Vec<(String, usize)> = by_kind.into_iter().collect();
        row.sort_by_key(|e| std::cmp::Reverse(e.1));
        let total: usize = sim.wildlife.animals().iter().filter(|a| a.alive).count();
        let parts: Vec<String> = row.iter().map(|(k, n)| format!("{}={}", k, n)).collect();
        println!("Animals alive at end: {}  ({})", total, parts.join(" "));
    }
    {
        use sim::transport::transportation::TransportKind;
        let boats: Vec<_> = sim
            .transport
            .vehicles()
            .iter()
            .filter(|v| matches!(v.kind, TransportKind::Boat | TransportKind::Ship))
            .collect();
        let steamships = boats
            .iter()
            .filter(|v| {
                v.kind == TransportKind::Ship
                    && sim.era(&v.owner_lineage) >= sim::tribes::eras::Era::Industrial
            })
            .count();
        let fishing = boats.iter().filter(|v| v.harbour.is_some()).count();
        let under_way = boats.iter().filter(|v| !v.route.is_empty()).count();
        let carrying = boats.iter().filter(|v| !v.occupants.is_empty()).count();
        let trading = boats.iter().filter(|v| v.cargo > 0).count();
        println!(
            "Boats at end: {}  (fishing from a harbour {}, under way {}, carrying passengers {}, trading {})",
            boats.len(),
            fishing,
            under_way,
            carrying,
            trading
        );
        let ferries = sim
            .transport
            .vehicles()
            .iter()
            .filter(|v| v.ferry.is_some())
            .count();
        let ferry_riders: usize = sim
            .transport
            .vehicles()
            .iter()
            .filter(|v| v.ferry.is_some())
            .map(|v| v.occupants.len())
            .sum();
        println!("Ferries at end: {ferries}  (passengers aboard {ferry_riders})");
        println!("Steamships at end: {steamships}");
        let working = |kind: sim::settlements::buildings::BuildingKind| {
            sim.settlements
                .buildings()
                .iter()
                .filter(|b| b.kind == kind && b.is_operational())
                .count()
        };
        let mut harbours: Vec<((i32, i32), String)> = boats
            .iter()
            .filter_map(|v| v.harbour.map(|h| (h, v.owner_lineage.clone())))
            .collect();
        harbours.sort();
        harbours.dedup();
        let piers: u32 = harbours
            .iter()
            .map(|(h, owner)| sim::transport::harbours::piers_at(sim, *h, owner))
            .sum();
        println!(
            "Harbour works at end: shipyards {}, warehouses {}, piers {} on {} harbours",
            working(sim::settlements::buildings::BuildingKind::Shipyard),
            working(sim::settlements::buildings::BuildingKind::Warehouse),
            piers,
            harbours.len()
        );
    }
    {
        let trains: Vec<&sim::transport::transportation::Vehicle> = sim
            .transport
            .vehicles()
            .iter()
            .filter(|v| v.kind == sim::transport::transportation::TransportKind::Train)
            .collect();
        let riders: usize = trains.iter().map(|v| v.occupants.len()).sum();
        let carrying: u32 = trains.iter().map(|v| v.cargo).sum();
        let rail_cells = sim
            .grid
            .road
            .iter()
            .filter(|&&k| k == crate::world::grid::ROAD_RAIL)
            .count();
        let waiting: u32 = sim.farming.waiting_grain().iter().map(|w| w.grain).sum();
        let cart_list = || {
            sim.transport
                .vehicles()
                .iter()
                .filter(|v| v.kind == sim::transport::transportation::TransportKind::Cart)
        };
        println!(
            "Village carts at end: {}, harvest waiting at the fields {}, loads aboard {}, under way {}",
            cart_list().count(),
            waiting,
            cart_list().map(|v| v.cargo).sum::<u32>(),
            cart_list().filter(|v| !v.route.is_empty()).count()
        );
        let stations = sim
            .settlements
            .buildings()
            .iter()
            .filter(|b| {
                b.kind == sim::settlements::buildings::BuildingKind::TrainStation && b.is_operational()
            })
            .count();
        println!(
            "Railways at end: lines {}, trains {}, riders aboard {}, grain on trains {}, track cells {}, stations {}",
            sim.transport.lines().len(),
            trains.len(),
            riders,
            carrying,
            rail_cells,
            stations
        );
        let towns = sim.town_counts();
        println!(
            "Towns at end: towns {}, planned {}, tribes with several {}, buildings {}, decorative {}, without a town {}, of living tribes {}, functional of living tribes {}, outside their zone {}",
            towns.towns,
            towns.planned,
            towns.lineages_with_several,
            towns.buildings,
            towns.decorative,
            towns.without_town,
            towns.without_town_living,
            towns.without_town_functional,
            towns.outside_zone
        );
        let centres: Vec<String> = sim
            .town_centres()
            .into_iter()
            .map(|(id, [x, y])| format!("{id}@{x},{y}"))
            .collect();
        println!("Town centres: {}", centres.join(" "));
        let anchors: Vec<String> = sim
            .lineage_centres()
            .into_iter()
            .map(|(l, [x, y])| format!("{l}@{x},{y}"))
            .collect();
        println!("Lineage centres: {}", anchors.join(" "));
        let unowned = sim::transport::networks::unowned_infrastructure(sim);
        println!("Unowned infrastructure at end: {}", unowned.len());
        let strays = sim::transport::networks::network_strays(sim);
        println!(
            "Network strays at end: stray rail cells {}, stations with no line {}, substations with no grid {}, ways under buildings {}",
            strays.stray_rail, strays.stations_without_line, strays.substations_without_grid, strays.ways_under_buildings
        );
        let net = sim::transport::road_net::net_counts(sim);
        println!(
            "Road network at end: edges {}, complete {}, road {}, paved {}, power {}, connecting cells {}, building cells {}, street cells {}, wearing cells {}, old village road cells {}, stub cells {}, rail cells {}, rail laid on roads {}, of it beside its road {}",
            net.edges,
            net.complete,
            net.graded,
            net.paved,
            net.power,
            net.connecting_cells,
            net.building_cells,
            net.street_cells,
            net.wearing_cells,
            net.old_road_cells,
            net.stub_cells,
            net.rail_cells,
            net.upgraded_rail_cells,
            net.rail_on_roads
        );
        let stats = sim.transport.roads().stats;
        println!(
            "Caravan ways at end: on roads {}, off roads {}, path length {:.0}, straight {:.0}",
            stats.caravans_on_roads, stats.caravans_off_roads, stats.caravan_path, stats.caravan_straight
        );
        let d = sim.war.diplomacy();
        let list = |m: &std::collections::BTreeMap<&'static str, u32>| {
            m.iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!(
            "Diplomacy at end: ledger pairs {}, raids {}, front battles {}, wars started {} [{}], wars active {}, outcomes [{}], allies joined {}, relief shipments {} ({} grain), tribute shipments {}, towns ceded {}",
            d.relations.len(),
            d.stats.raids,
            d.stats.front_battles,
            d.stats.wars_by_reason.values().sum::<u32>(),
            list(&d.stats.wars_by_reason),
            d.wars.iter().filter(|w| w.active()).count(),
            list(&d.stats.outcomes),
            d.stats.allies_joined,
            d.stats.relief_shipments,
            d.stats.relief_food,
            d.stats.tribute_shipments,
            d.stats.towns_ceded
        );
        println!(
            "Causes of war at end: proclaimed {}, ended by signing {}, peace talks {} ({} not understood), joined attackers {}, joined defenders {}, calls refused {}, losses {}, vengeance {}, blows {}, blood prices {}, losses held {}",
            d.stats.wars_proclaimed,
            d.stats.wars_ended_by_signing,
            d.stats.peace_talks,
            d.stats.peace_talks_failed,
            d.stats.attack_allies_joined,
            d.stats.allies_joined,
            d.stats.calls_refused,
            d.stats.losses,
            d.stats.vengeance,
            d.stats.vengeance_blows,
            d.stats.blood_prices,
            d.losses.len()
        );
        let mut roles: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for town in sim.settlements.towns() {
            *roles.entry(town.role.name()).or_insert(0) += 1;
        }
        let mask = |pick: fn(&sim_core::sim::settlements::town::Town) -> u8| {
            sim_core::sim::economy::supply::GOODS
                .iter()
                .enumerate()
                .map(|(i, g)| {
                    format!(
                        "{g}={}",
                        sim.settlements
                            .towns()
                            .iter()
                            .filter(|t| pick(t) & (1 << i) != 0)
                            .count()
                    )
                })
                .collect::<Vec<_>>()
                .join(" ")
        };
        let mut grades = [0usize; 3];
        for edge in sim
            .transport
            .roads()
            .edges
            .iter()
            .filter(|e| e.kind == sim_core::sim::transport::road_net::NetKind::Road)
        {
            grades[usize::from(edge.grade).min(2)] += 1;
        }
        println!(
            "Towns at end: towns {}, roles [{}], short [{}], spare [{}], role changes {}, role buildings {}, supply sent {} (food {} wood {} stone {}), on roads {}, delivered {}, within a tribe {}, between tribes {}, road grades track {} cobbled {} paved {}",
            sim.settlements.towns().len(),
            roles.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "),
            mask(|t| t.short),
            mask(|t| t.spare),
            d.stats.role_changes,
            d.stats.role_buildings,
            d.stats.supply_sent,
            d.stats.supply_units[0],
            d.stats.supply_units[1],
            d.stats.supply_units[2],
            d.stats.supply_on_roads,
            d.stats.supply_delivered,
            d.stats.supply_within,
            d.stats.supply_between,
            grades[0],
            grades[1],
            grades[2]
        );
        let mut traits: std::collections::BTreeMap<&str, usize> = std::collections::BTreeMap::new();
        for s in sim
            .tribes
            .crowns()
            .nations()
            .iter()
            .filter_map(|n| n.sovereign.as_ref())
        {
            for t in &s.traits {
                *traits.entry(t.name()).or_insert(0) += 1;
            }
        }
        println!(
            "Rulers at end: nations with a ruler {}, traits [{}], longest house {} generations, successions {}, new houses {}, royal marriages {}, claims {} (pressed {}), succession wars {}, faith converts {}, shared festivals {}",
            sim.tribes.crowns().nations().iter().filter(|n| n.sovereign.is_some()).count(),
            traits.iter().map(|(k, v)| format!("{k}={v}")).collect::<Vec<_>>().join(" "),
            sim.tribes.crowns().nations()
                .iter()
                .filter_map(|n| n.sovereign.as_ref().map(|s| s.generation))
                .max()
                .unwrap_or(0),
            d.stats.successions,
            d.stats.new_dynasties,
            d.stats.royal_marriages,
            sim.tribes.crowns().claims().len(),
            d.stats.claims_pressed,
            d.stats.succession_wars,
            d.stats.faith_converts,
            d.stats.shared_festivals
        );
        let land = &sim.farming.land().stats;
        let moves = sim.settlements.migration_stats();
        let mut stages = [0usize; 4];
        for ruin in &sim.farming.land().ruins {
            stages[usize::from(ruin.stage(sim.tick_count)).min(3)] += 1;
        }
        println!(
            "Land at end: forest cleared {}, regrown {}, cleared waiting {}, belt fields {}, towns abandoned {}, ruins [empty {} ruined {} foundations {}], ruins resettled {}, ruins overgrown {}",
            land.forest_cleared,
            land.forest_regrown,
            sim.farming.land().cleared.len(),
            land.belt_fields,
            land.towns_abandoned,
            stages[0],
            stages[1],
            stages[2],
            land.ruins_resettled,
            land.ruins_overgrown
        );
        println!(
            "Migration at end: groups famine {} war {}, refugees {}, welcomed {} ({} people), turned away {}, made camp {}, on the road {}",
            moves.migrations[0],
            moves.migrations[1],
            moves.refugees,
            moves.welcomed,
            moves.people_welcomed,
            moves.turned_away,
            moves.settled,
            sim.settlements.migrations().len()
        );
        let living: std::collections::BTreeSet<&str> = sim
            .organisms
            .iter()
            .filter(|o| o.alive)
            .map(|o| o.lineage_id.as_str())
            .collect();
        let in_nations = living
            .iter()
            .filter(|l| sim.tribes.crowns().membership().contains_key(**l))
            .count();
        let sizes: Vec<usize> = sim
            .tribes
            .crowns()
            .nations()
            .iter()
            .map(|n| n.members.len())
            .collect();
        let mean = if sizes.is_empty() {
            0.0
        } else {
            sizes.iter().sum::<usize>() as f64 / sizes.len() as f64
        };
        println!(
            "Nations at end: nations {}, tribes in nations {}, independent tribes {}, political units {}, mean size {:.2}, largest {}, formed {}, dissolved {}, unions {}, protected {}, annexed {}, secessions {}, civil wars {}",
            sim.tribes.crowns().nations().len(),
            in_nations,
            living.len() - in_nations,
            sim.tribes.crowns().nations().len() + living.len() - in_nations,
            mean,
            sizes.iter().max().copied().unwrap_or(0),
            d.stats.nations_formed,
            d.stats.nations_dissolved,
            d.stats.unions,
            d.stats.protected,
            d.stats.nations_annexed,
            d.stats.secessions,
            d.stats.civil_wars
        );
    }

    let mut lineage_alive: HashMap<&str, usize> = HashMap::new();
    for org in sim.organisms.iter().filter(|o| o.alive) {
        *lineage_alive.entry(&org.lineage_id).or_insert(0) += 1;
    }
    let mut alive_lineages: Vec<(&str, usize)> = lineage_alive.into_iter().collect();
    alive_lineages.sort_by_key(|e| std::cmp::Reverse(e.1));
    println!("\nSurviving lineages:");
    for (lid, count) in alive_lineages.iter().take(8) {
        let avg_gen = sim
            .organisms
            .iter()
            .filter(|o| o.alive && o.lineage_id == *lid)
            .map(|o| o.generation as f32)
            .fold((0.0, 0.0), |(s, c), g| (s + g, c + 1.0));
        let gen_avg = if avg_gen.1 > 0.0 {
            avg_gen.0 / avg_gen.1
        } else {
            0.0
        };
        println!(
            "  {}…  count={}  avg_gen={:.1}",
            sim_core::text::prefix_chars(lid, 8),
            count,
            gen_avg
        );
    }
}

pub(super) fn print_performance(tick_times_us: Vec<u64>, json_sizes_bytes: Vec<usize>) {
    if !tick_times_us.is_empty() {
        let mut sorted_us = tick_times_us.clone();
        sorted_us.sort_unstable();
        let n = sorted_us.len();
        let mean_us = sorted_us.iter().sum::<u64>() / n as u64;
        let p50 = sorted_us[n * 50 / 100];
        let p95 = sorted_us[n * 95 / 100];
        let p99 = sorted_us[n * 99 / 100];
        let max_us = *sorted_us.last().unwrap();
        let total_ms = tick_times_us.iter().sum::<u64>() / 1000;
        println!("\n=== TICK TIMING ({} ticks) ===", n);
        println!(
            "  mean={:>6}µs  p50={:>6}µs  p95={:>6}µs  p99={:>6}µs  max={:>7}µs",
            mean_us, p50, p95, p99, max_us
        );
        println!(
            "  total wall: {}ms  ({:.0} ticks/s)",
            total_ms,
            n as f64 / (total_ms as f64 / 1000.0)
        );
    }
    if !json_sizes_bytes.is_empty() {
        let avg_kb = json_sizes_bytes.iter().sum::<usize>() / json_sizes_bytes.len() / 1024;
        let max_kb = json_sizes_bytes.iter().max().copied().unwrap_or(0) / 1024;
        println!("\n=== WS PAYLOAD ESTIMATE ===");
        println!(
            "  avg={} KB   max={} KB   samples={}",
            avg_kb,
            max_kb,
            json_sizes_bytes.len()
        );
        println!("  at 10 tps: ~{} KB/s per client", avg_kb * 10);
    }
}
