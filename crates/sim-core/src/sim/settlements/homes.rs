use super::ports::*;
fn commission(world: &mut impl World, buyer: usize, item: &str) -> bool {
    if !matches!(item, "four_poster_bed" | "armchair" | "sofa" | "coffee_table") {
        return true;
    }
    let client = &world.people()[buyer];
    if client.wealth() < 9 {
        return false;
    }
    let owner = client.lineage_id();
    let Some((_, maker)) = world
        .people()
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            if i == buyer
                || !o.alive()
                || o.lineage_id() != owner
                || !o.grown()
                || !matches!(o.specialty(), Some("carpenter" | "builder"))
                || o.wealth() > u32::MAX - 2
            {
                return None;
            }
            let d = (client.home_x() - o.x()).abs() + (client.home_y() - o.y()).abs();
            (d <= 16.).then_some(((d * 10.) as u32, i))
        })
        .min()
    else {
        return false;
    };
    world.people_mut()[buyer].pay(2);
    world.people_mut()[maker].earn(2);
    let now = world.now();
    world.people_mut()[maker].think("finished a furniture order", now);
    world.earn_market(owner.as_str(), 2);
    true
}

pub(crate) fn tick_home_furnishing(world: &mut impl World) {
    for idx in 0..world.people().len() {
        let o = &world.people()[idx];
        if !o.alive() || o.age() < 600 {
            continue;
        }
        if o.furniture().len() >= 12 {
            continue;
        }
        if o.energy() < 0.30 || o.comfort() < 0.30 {
            continue;
        }
        let age = world.age(o.lineage_id().as_str());

        let curiosity = o.curiosity();
        let social = o.social_tendency();
        let aggression = o.aggression();
        let resilience = o.resilience();
        let wealth = o.wealth();
        let literacy = o.literacy();
        let piety = o.piety();
        let specialty = o.specialty().map(str::to_owned);

        let mut candidates: Vec<&'static str> = Vec::new();
        for (name, reqs, min_era) in super::furniture::FURNITURE_POOL {
            if o.furniture().iter().any(|f| f == name) {
                continue;
            }
            if *min_era > age {
                continue;
            }
            if !reqs.iter().all(|r| o.knows(r)) {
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
        if world.roll() > 0.45 + curiosity * 0.3 + piety * 0.05 {
            continue;
        }

        let pick = candidates[world.pick(candidates.len())];
        if !commission(world, idx, pick) {
            continue;
        }
        let now = world.now();
        let org = &mut world.people_mut()[idx];
        org.choose_home_style(
            (now as u32)
                .wrapping_mul(2654435761)
                .wrapping_add(idx as u32 * 11),
        );
        org.furnish(pick.to_string());
        let nm = org.name().to_owned();
        world.event("home", &nm, &format!("brought home a {}", pick.replace('_', " ")));
    }
}

pub(crate) fn tick_building_auras(world: &mut impl World) {
    use super::buildings::BuildingKind as BK;
    let auras: Vec<(f32, f32, Option<String>, BK)> = world
        .settlements()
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

    for i in 0..world.people().len() {
        if !world.people()[i].alive() {
            continue;
        }
        let barred = world.barred_from_work(&world.people()[i]);
        let org = &mut world.people_mut()[i];
        for (bx, by, owner, kind) in &auras {
            if let Some(o) = owner {
                if o != &org.lineage_id() {
                    continue;
                }
            }
            let d = (org.x() - bx).abs() + (org.y() - by).abs();
            if d > 8.0 {
                continue;
            }
            match *kind {
                BK::Library | BK::BookStore | BK::Scribe => {
                    org.practise_reading(0.002);
                }
                BK::Hospital | BK::Hospital2 | BK::Clinic | BK::Pharmacy | BK::Apothecary => {
                    org.ease_sickness(0.01);
                    org.set_health((org.health() + 0.004).min(1.0));
                }
                BK::Temple | BK::Cathedral | BK::Shrine | BK::Mosque | BK::Synagogue | BK::Pagoda => {
                    org.set_piety((org.piety() + 0.003).min(1.0));
                    org.set_comfort((org.comfort() + 0.002).min(1.0));
                }
                BK::School => {
                    if org.age() < 2000 {
                        org.practise_reading(0.004);
                    }
                }
                BK::University => {
                    if org.literacy() > 0.4 {
                        org.practise_reading(0.003);
                    }
                }
                BK::Bank => {
                    if !barred && matches!(org.specialty(), Some("merchant" | "banker")) {
                        org.earn(1);
                    }
                }
                BK::Bathhouse | BK::Spa => {
                    org.set_comfort((org.comfort() + 0.005).min(1.0));
                    org.ease_sickness(0.003);
                }
                BK::Stadium | BK::PlayGround => {
                    org.set_comfort((org.comfort() + 0.003).min(1.0));
                    org.set_energy((org.energy() + 0.002).min(1.0));
                }
                BK::ArtGallery | BK::MusicHall | BK::Theatre | BK::Museum => {
                    org.set_comfort((org.comfort() + 0.004).min(1.0));
                    org.practise_reading(0.001);
                }
                BK::Tavern | BK::Inn | BK::Cafe | BK::Restaurant => {
                    org.set_comfort((org.comfort() + 0.003).min(1.0));
                    org.set_boredom((org.boredom() - 0.004).max(0.0));
                    org.set_loneliness((org.loneliness() - 0.003).max(0.0));
                }
                BK::Garden | BK::Pond | BK::Orchard | BK::Fountain | BK::Fountain2 => {
                    org.set_comfort((org.comfort() + 0.003).min(1.0));
                    org.set_fear_level((org.fear_level() - 0.002).max(0.0));
                }
                BK::Cemetery | BK::GraveStone | BK::Mausoleum => {
                    if org.grief_ticks() > 0 {
                        org.set_grief_ticks(org.grief_ticks().saturating_sub(2));
                        org.set_comfort((org.comfort() + 0.002).min(1.0));
                    }
                }
                BK::Bandstand | BK::Pavilion | BK::Gazebo => {
                    org.set_comfort((org.comfort() + 0.002).min(1.0));
                    org.set_boredom((org.boredom() - 0.003).max(0.0));
                }
                _ => {}
            }
            break;
        }
    }
}

#[cfg(test)]
#[path = "homes_more_tests.rs"]
mod more_tests;
