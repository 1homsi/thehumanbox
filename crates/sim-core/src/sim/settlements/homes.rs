use crate::sim::nature::world_events::push_event;
use crate::sim::people::moments::*;
use crate::sim::simulation::civ_tick::era_index;
use crate::sim::simulation::Simulation;
use rand::RngExt;

fn commission(sim: &mut Simulation, buyer: usize, item: &str) -> bool {
    if !matches!(item, "four_poster_bed" | "armchair" | "sofa" | "coffee_table") {
        return true;
    }
    let client = &sim.organisms[buyer];
    if client.wealth < 9 {
        return false;
    }
    let owner = client.lineage_id;
    let Some((_, maker)) = sim
        .organisms
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            if i == buyer
                || !o.alive
                || o.lineage_id != owner
                || o.age_stage() != crate::sim::people::age_stage::AgeStage::Adult
                || !matches!(o.specialty.as_deref(), Some("carpenter" | "builder"))
                || o.wealth > u32::MAX - 2
            {
                return None;
            }
            let d = (client.home_x - o.x).abs() + (client.home_y - o.y).abs();
            (d <= 16.).then_some(((d * 10.) as u32, i))
        })
        .min()
    else {
        return false;
    };
    sim.organisms[buyer].wealth -= 2;
    sim.organisms[maker].wealth += 2;
    sim.organisms[maker].think("finished a furniture order", sim.tick_count);
    sim.economy.labor.entry(owner.to_string()).or_default().receipts += 2;
    true
}

pub(crate) fn tick_home_furnishing(sim: &mut Simulation) {
    let era_map = sim.tribes.lineage_eras.clone();
    for idx in 0..sim.organisms.len() {
        let o = &sim.organisms[idx];
        if !o.alive || o.age < 600 {
            continue;
        }
        if o.home_furniture.len() >= 12 {
            continue;
        }
        if o.energy < 0.30 || o.comfort < 0.30 {
            continue;
        }
        let era = era_map
            .get(o.lineage_id.as_str())
            .copied()
            .unwrap_or(crate::sim::tribes::eras::Era::PreStone);
        let era_name = era.name();
        let era_idx = era_index(era_name);

        let curiosity = o.traits.curiosity;
        let social = o.traits.social_tendency;
        let aggression = o.traits.aggression;
        let resilience = o.traits.resilience;
        let wealth = o.wealth;
        let literacy = o.literacy;
        let piety = o.piety;
        let specialty = o.specialty.clone();

        let mut candidates: Vec<&'static str> = Vec::new();
        for (name, reqs, min_era) in FURNITURE_POOL {
            if o.home_furniture.iter().any(|f| f == name) {
                continue;
            }
            if era_index(min_era) > era_idx {
                continue;
            }
            if !reqs.iter().all(|r| o.discoveries.contains(*r)) {
                continue;
            }
            let trait_match = match *name {
                "bookshelf" | "writing_desk" | "globe" | "telescope_decor" | "clock" => {
                    literacy > 0.3 || curiosity > 0.55
                }
                "rug" | "vase_flowers" | "painting" | "art_print" | "photo_frame" | "potted_plant"
                | "standing_plant" => social > 0.5 || curiosity > 0.5,
                "anvil" => specialty.as_deref() == Some("smith"),
                "loom" => specialty.as_deref() == Some("weaver") || social > 0.4,
                "wine_jug" => specialty.as_deref() == Some("brewer") || aggression < 0.4,
                "four_poster_bed" | "armchair" | "sofa" | "coffee_table" => wealth > 8,
                "piano" | "gramophone" | "smart_speaker" => social > 0.55 && wealth > 12,
                "monitor" | "computer_desk" => curiosity > 0.55,
                "fireplace" | "kitchen_stove" => resilience > 0.4,
                "mirror" => social > 0.5,
                _ => true,
            };
            if !trait_match {
                continue;
            }
            candidates.push(name);
        }
        if candidates.is_empty() {
            continue;
        }
        if sim.rng.random::<f32>() > 0.45 + curiosity * 0.3 + piety * 0.05 {
            continue;
        }

        let pick = candidates[sim.rng.random_range(0..candidates.len())];
        if !commission(sim, idx, pick) {
            continue;
        }
        let org = &mut sim.organisms[idx];
        if org.home_style_seed == 0 {
            org.home_style_seed = (sim.tick_count as u32)
                .wrapping_mul(2654435761)
                .wrapping_add(idx as u32 * 11);
        }
        org.home_furniture.push(pick.to_string());
        let nm = org.name.clone();
        let tick_now = sim.tick_count;
        push_event(
            &mut sim.events,
            tick_now,
            "home",
            &nm,
            &format!("brought home a {}", pick.replace('_', " ")),
        );
    }
}

pub(crate) fn tick_building_auras(sim: &mut Simulation) {
    use crate::sim::settlements::buildings::BuildingKind as BK;
    let auras: Vec<(f32, f32, Option<String>, BK)> = sim
        .settlements
        .buildings
        .iter()
        .filter_map(|b| {
            if !b.is_operational() {
                return None;
            }
            let kind = b.kind;
            if !matches!(
                kind,
                BK::Library
                    | BK::BookStore
                    | BK::Scribe
                    | BK::Hospital
                    | BK::Hospital2
                    | BK::Clinic
                    | BK::Pharmacy
                    | BK::Apothecary
                    | BK::Temple
                    | BK::Cathedral
                    | BK::Shrine
                    | BK::Mosque
                    | BK::Synagogue
                    | BK::Pagoda
                    | BK::School
                    | BK::University
                    | BK::Bank
                    | BK::Bathhouse
                    | BK::Spa
                    | BK::Stadium
                    | BK::PlayGround
                    | BK::ArtGallery
                    | BK::MusicHall
                    | BK::Theatre
                    | BK::Museum
                    | BK::Tavern
                    | BK::Inn
                    | BK::Cafe
                    | BK::Restaurant
                    | BK::Garden
                    | BK::Pond
                    | BK::Orchard
                    | BK::Fountain
                    | BK::Fountain2
                    | BK::Cemetery
                    | BK::GraveStone
                    | BK::Mausoleum
                    | BK::Bandstand
                    | BK::Pavilion
                    | BK::Gazebo
            ) {
                return None;
            }
            let (fw, fh) = b.kind.footprint();
            let bx = b.x as f32 + fw as f32 / 2.0;
            let by = b.y as f32 + fh as f32 / 2.0;
            Some((bx, by, b.owner_lineage.map(String::from), kind))
        })
        .collect();

    if auras.is_empty() {
        return;
    }

    for i in 0..sim.organisms.len() {
        if !sim.organisms[i].alive {
            continue;
        }
        let barred = sim.barred_from_work(&sim.organisms[i]);
        let org = &mut sim.organisms[i];
        for (bx, by, owner, kind) in &auras {
            if let Some(o) = owner {
                if o != &org.lineage_id {
                    continue;
                }
            }
            let d = (org.x - bx).abs() + (org.y - by).abs();
            if d > 8.0 {
                continue;
            }
            match *kind {
                BK::Library | BK::BookStore | BK::Scribe => {
                    org.literacy = (org.literacy + 0.002).min(1.0);
                }
                BK::Hospital | BK::Hospital2 | BK::Clinic | BK::Pharmacy | BK::Apothecary => {
                    org.infection = (org.infection - 0.01).max(0.0);
                    org.health = (org.health + 0.004).min(1.0);
                }
                BK::Temple | BK::Cathedral | BK::Shrine | BK::Mosque | BK::Synagogue | BK::Pagoda => {
                    org.piety = (org.piety + 0.003).min(1.0);
                    org.comfort = (org.comfort + 0.002).min(1.0);
                }
                BK::School => {
                    if org.age < 2000 {
                        org.literacy = (org.literacy + 0.004).min(1.0);
                    }
                }
                BK::University => {
                    if org.literacy > 0.4 {
                        org.literacy = (org.literacy + 0.003).min(1.0);
                    }
                }
                BK::Bank => {
                    if !barred && matches!(org.specialty.as_deref(), Some("merchant" | "banker")) {
                        org.wealth = org.wealth.saturating_add(1);
                    }
                }
                BK::Bathhouse | BK::Spa => {
                    org.comfort = (org.comfort + 0.005).min(1.0);
                    org.infection = (org.infection - 0.003).max(0.0);
                }
                BK::Stadium | BK::PlayGround => {
                    org.comfort = (org.comfort + 0.003).min(1.0);
                    org.energy = (org.energy + 0.002).min(1.0);
                }
                BK::ArtGallery | BK::MusicHall | BK::Theatre | BK::Museum => {
                    org.comfort = (org.comfort + 0.004).min(1.0);
                    org.literacy = (org.literacy + 0.001).min(1.0);
                }
                BK::Tavern | BK::Inn | BK::Cafe | BK::Restaurant => {
                    org.comfort = (org.comfort + 0.003).min(1.0);
                    org.boredom = (org.boredom - 0.004).max(0.0);
                    org.loneliness = (org.loneliness - 0.003).max(0.0);
                }
                BK::Garden | BK::Pond | BK::Orchard | BK::Fountain | BK::Fountain2 => {
                    org.comfort = (org.comfort + 0.003).min(1.0);
                    org.fear_level = (org.fear_level - 0.002).max(0.0);
                }
                BK::Cemetery | BK::GraveStone | BK::Mausoleum => {
                    if org.grief_ticks > 0 {
                        org.grief_ticks = org.grief_ticks.saturating_sub(2);
                        org.comfort = (org.comfort + 0.002).min(1.0);
                    }
                }
                BK::Bandstand | BK::Pavilion | BK::Gazebo => {
                    org.comfort = (org.comfort + 0.002).min(1.0);
                    org.boredom = (org.boredom - 0.003).max(0.0);
                }
                _ => {}
            }
            break;
        }
    }
}

#[cfg(test)]
#[test]
fn only_a_local_maker_gets_paid_for_luxury_orders() {
    let mut s = Simulation::new(44);
    s.organisms.truncate(2);
    for o in &mut s.organisms {
        o.lineage_id = "carpentry".into();
        o.alive = true;
        o.age = 2000;
        o.max_age = 4000;
        o.home_x = 40.;
        o.home_y = 40.;
        o.y = 40.;
        o.wealth = 8;
    }
    s.organisms[1].specialty = Some("carpenter".into());
    s.organisms[1].x = 80.;
    assert!(commission(&mut s, 0, "rug"));
    assert!(!commission(&mut s, 0, "sofa"));
    s.organisms[0].wealth = 9;
    assert!(!commission(&mut s, 0, "sofa"));
    s.organisms[1].x = 42.;
    assert!(commission(&mut s, 0, "sofa"));
    assert_eq!((s.organisms[0].wealth, s.organisms[1].wealth), (7, 10));
    assert_eq!(s.economy.labor["carpentry"].receipts, 2);
}
