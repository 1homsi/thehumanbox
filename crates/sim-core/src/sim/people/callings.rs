use crate::hashing::FxHashMap as HashMap;
use crate::organism::organism::Hot;
use crate::sim::nature::world_events::push_event;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::specialty::Specialty;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::settlements::construction::*;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use rand::RngExt;

pub(crate) fn tick_age_stages(sim: &mut Simulation) {
    use crate::organism::memory::{MemoryEntry, MemoryKind};
    let tick = sim.tick_count;
    for i in 0..sim.organisms.len() {
        if !sim.organisms[i].alive {
            continue;
        }
        if sim.organisms[i].age_stage() == AgeStage::Teen
            && !sim.organisms[i].attributes.contains("left_home")
        {
            let drift = 70.0;
            let dx = sim.rng.random_range(-drift..=drift) * 0.5 + sim.rng.random_range(-drift..=drift) * 0.5;
            let dy = sim.rng.random_range(-drift..=drift) * 0.5 + sim.rng.random_range(-drift..=drift) * 0.5;
            let reflect = |mut v: f32, max: f32| {
                if v < 0.0 {
                    v = -v;
                }
                if v > max {
                    v = 2.0 * max - v;
                }
                v.clamp(0.0, max)
            };
            let org = &mut sim.organisms[i];
            org.home_x = reflect(org.home_x + dx, (crate::world::grid::WIDTH - 1) as f32);
            org.home_y = reflect(org.home_y + dy, (crate::world::grid::HEIGHT - 1) as f32);
            org.attributes.insert("left_home".to_string());
            org.log_life(
                tick,
                "milestone",
                "left the family hearth to claim my own ground".to_string(),
            );
            org.memories.insert(
                MemoryEntry::new(
                    MemoryKind::Episode,
                    "the day I left the family hearth — frightened, and free",
                    tick,
                )
                .with_salience(0.85)
                .with_emotion(1),
            );
        }
    }
    for org in sim.organisms.iter_mut() {
        if !org.alive {
            continue;
        }
        let stage = org.age_stage();
        if stage == AgeStage::Elder && !org.is_elder {
            org.is_elder = true;
            org.memories.insert(
                MemoryEntry::new(
                    MemoryKind::Fact,
                    "I am elder now — the young look to me for what I remember",
                    tick,
                )
                .with_salience(0.95)
                .with_emotion(2),
            );
            org.joy_ticks = (org.joy_ticks + 80).min(1200);
        }
    }

    let new_elders: Vec<(String, Option<String>)> = sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.is_elder && o.attributes.contains("milestone:elder_headline:pending"))
        .map(|o| {
            let testimony = o
                .memories
                .entries
                .iter()
                .filter(|m| !matches!(m.kind, MemoryKind::Core))
                .max_by(|a, b| {
                    a.salience
                        .partial_cmp(&b.salience)
                        .unwrap_or(std::cmp::Ordering::Equal)
                })
                .map(|m| m.text.clone());
            (o.name.clone(), testimony)
        })
        .collect();
    for o in sim.organisms.iter_mut() {
        if o.attributes.remove("milestone:elder_headline:pending") {
            let _ = o;
        }
    }
    for (name, testimony) in new_elders {
        let line = match testimony {
            Some(t) => format!("{} became an elder, carrying: \"{}\"", name, t),
            None => format!("{} became an elder among the people", name),
        };
        sim.add_headline((tick, line));
    }
    for org in sim.organisms.iter_mut() {
        if !org.alive {
            continue;
        }
        let stage = org.age_stage();
        if stage == AgeStage::Elder
            && !org.attributes.contains("milestone:elder_headline:fired")
            && !org.attributes.contains("milestone:elder_headline:pending")
        {
            org.attributes
                .insert("milestone:elder_headline:fired".to_string());
            org.attributes
                .insert("milestone:elder_headline:pending".to_string());
        }
        if stage == AgeStage::Adult && !org.attributes.contains("milestone:adult") {
            org.attributes.insert("milestone:adult".to_string());
            org.memories.insert(
                MemoryEntry::new(
                    MemoryKind::Fact,
                    "I am no longer a child — the world is mine to walk now",
                    tick,
                )
                .with_salience(0.90)
                .with_emotion(2),
            );
            org.joy_ticks = (org.joy_ticks + 50).min(1200);
        }
        if stage == AgeStage::Teen && !org.attributes.contains("milestone:teen") {
            // Only stories older than the listener count as inherited memories.
            if let Some((_, kind)) = sim
                .divine
                .prayers
                .encounters
                .get(org.lineage_id.as_str())
                .and_then(|stories| stories.iter().find(|(when, _)| *when < org.birth_tick))
            {
                let (story, trust) = match kind.as_str() {
                    "harm" => ("the elders say the sky brought us pain", -0.12),
                    "forsaken" => ("our elders prayed once and heard nothing", -0.05),
                    "revived" => ("the elders saw the dead return", 0.15),
                    "gift" => ("the elders tell of gifts from the sky", 0.08),
                    _ => ("the elders say a prayer saved our people", 0.1),
                };
                let change = if org.traits.curiosity > org.traits.social_tendency {
                    trust * 0.5
                } else {
                    trust
                };
                org.heritage
                    .devotion((org.heritage.piety() + change).clamp(0., 1.));
                org.memories.insert(
                    MemoryEntry::new(MemoryKind::Fact, story, tick)
                        .with_salience(0.85)
                        .with_emotion(if trust > 0. { 1 } else { -1 }),
                );
                org.log_life_rel(tick, "learned", story.into(), None, None);
            }
            org.attributes.insert("milestone:teen".to_string());
            org.memories.insert(
                MemoryEntry::new(
                    MemoryKind::Fact,
                    "I am growing — my body changes and the elders watch",
                    tick,
                )
                .with_salience(0.75)
                .with_emotion(1),
            );
        }
    }
}

pub(crate) fn workshop_pull(kind: BuildingKind) -> Option<Specialty> {
    use BuildingKind::*;
    Some(match kind {
        Forge | Smithy => Specialty::Smith,
        Bakery => Specialty::Baker,
        Brewery | Tavern | Inn => Specialty::Brewer,
        Tailor | ClothingShop => Specialty::Weaver,
        Cobbler => Specialty::Weaver,
        Workshop | SawMill => Specialty::Carpenter,
        Quarry | Mine => Specialty::Miner,
        Mill | Windmill | Watermill => Specialty::Baker,
        Cafe | Restaurant => Specialty::Baker,
        Butcher | Fishmonger | Cheesemonger => Specialty::Hunter,
        Ranch | Stable | Kennel => Specialty::Farmer,
        Temple | Cathedral | Shrine | Mosque | Synagogue | Pagoda => Specialty::Priest,
        Hospital | Clinic | Pharmacy | Apothecary | Herbalist => Specialty::Healer,
        Hospital2 => Specialty::Doctor,
        School | University | Library | BookStore | Scribe => Specialty::Scholar,
        Market | MarketStall | MallShop | Supermarket => Specialty::Merchant,
        Bank => Specialty::Banker,
        Courthouse | CityHall => Specialty::Lawyer,
        Barracks | PoliceStation | Watchtower => Specialty::Soldier,
        FireStation => Specialty::Officer,
        Factory | Refinery | PowerPlant => Specialty::Engineer,
        Datacenter | OfficeTower | ResearchLab => Specialty::Programmer,
        Studio | Theatre | MusicHall | ArtGallery => Specialty::Artist,
        Observatory => Specialty::Scholar,
        Port | Marina | Dock => Specialty::Sailor,
        Airport | Hangar => Specialty::Pilot,
        Stadium => Specialty::Athlete,
        _ => return None,
    })
}

fn travelling_for_work(land: &crate::sim::farming::land_memory::LandMemory, id: &str) -> bool {
    land.migrations.iter().any(|m| {
        m.cause == crate::sim::settlements::migration::MigrationCause::Work
            && m.members.iter().any(|member| member == id)
    })
}

/// Fill missing essential trades before routine apprenticeships. Leave the
/// specialty empty for independent adults so they can still take up a trade.
fn staff_projects(sim: &mut Simulation) {
    use crate::organism::skills::{Skill, HANDY, SKILLED};
    // A practising healer can qualify once the town has medical training.
    for o in &mut sim.organisms {
        if o.specialty.as_deref() == Some("healer")
            && can_work_on_construction(o)
            && o.aspiration != "wanderer"
            && o.skills.level(Skill::Healing) >= SKILLED
            && sim
                .tribes
                .lineage_eras
                .get(&o.lineage_id)
                .is_some_and(|era| *era >= Specialty::Doctor.era_unlock())
        {
            o.specialty = Some("doctor".into());
            o.think("I can finally practise as a doctor", sim.tick_count);
            push_event(
                &mut sim.events,
                sim.tick_count,
                "specialty",
                &o.name,
                "qualified as a doctor through practice",
            );
        }
    }
    let mut needs = HashMap::<_, (bool, bool)>::default();
    for b in &sim.settlements.buildings {
        let Some(owner) = b.owner_lineage else { continue };
        if !b.decorative && !b.is_complete() && !b.is_ruined() {
            needs.entry(owner).or_default().0 = true;
        } else if b.is_operational()
            && matches!(workshop_pull(b.kind), Some(Specialty::Doctor | Specialty::Healer))
        {
            needs.entry(owner).or_default().1 = true;
        }
    }
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.sickness.infection() > 0.2)
    {
        needs.entry(o.lineage_id).or_default().1 = true;
    }
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.age_stage() == AgeStage::Adult)
    {
        if let Some((build, care)) = needs.get_mut(&o.lineage_id) {
            match o.specialty.as_deref() {
                Some("builder" | "carpenter" | "mason" | "engineer") => *build = false,
                Some("doctor" | "healer") => *care = false,
                _ => {}
            }
        }
    }
    // Offer vacancies to independent adults first.
    for retrain in [false, true] {
        for o in &mut sim.organisms {
            if o.specialty.is_some() != retrain
                || travelling_for_work(sim.farming.land(), o.id.as_str())
                || o.aspiration == "wanderer"
                || !can_work_on_construction(o)
            {
                continue;
            }
            let Some((build, care)) = needs.get_mut(&o.lineage_id) else {
                continue;
            };
            let era = sim
                .tribes
                .lineage_eras
                .get(&o.lineage_id)
                .copied()
                .unwrap_or(Era::PreStone);
            if era < Era::Stone {
                continue;
            }
            // Protect essential workers and let a second trade grow out of practice.
            if retrain
                && matches!(
                    o.specialty.as_deref(),
                    Some("builder" | "carpenter" | "mason" | "engineer" | "doctor" | "healer")
                )
            {
                continue;
            }
            let willing = |skill| !o.skills.dreads(skill) && (!retrain || o.skills.level(skill) >= HANDY);
            let job = if *care && willing(Skill::Healing) && o.sickness.infection() < 0.1 && o.health > 0.4 {
                *care = false;
                if era >= Specialty::Doctor.era_unlock() {
                    Specialty::Doctor
                } else {
                    Specialty::Healer
                }
            } else if *build && willing(Skill::Building) {
                *build = false;
                Specialty::Builder
            } else {
                continue;
            };
            let story = match o.specialty.replace(job.name().to_owned()) {
                Some(old) => format!("left work as a {old} to become a {} for the town", job.name()),
                None => format!("became a {}", job.name()),
            };
            push_event(&mut sim.events, sim.tick_count, "specialty", &o.name, &story);
        }
    }
}

pub(crate) fn tick_specialties(sim: &mut Simulation) {
    staff_projects(sim);
    let era_map = sim.tribes.lineage_eras.clone();

    let workshops: Vec<(f32, f32, Option<String>, Specialty)> = sim
        .settlements
        .buildings
        .iter()
        .filter_map(|b| {
            if !b.is_operational() {
                return None;
            }
            let s = workshop_pull(b.kind)?;
            let (fw, fh) = b.kind.footprint();
            let bx = b.x as f32 + fw as f32 / 2.0;
            let by = b.y as f32 + fh as f32 / 2.0;
            Some((bx, by, b.owner_lineage.map(String::from), s))
        })
        .collect();

    type OrgTraitRow = (usize, f32, f32, f32, f32, f32, String, bool);
    let traits_clone: Vec<OrgTraitRow> = sim
        .organisms
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            if o.alive
                && o.age_stage() == AgeStage::Adult
                && o.specialty.is_none()
                && o.aspiration != "wanderer"
                && !travelling_for_work(sim.farming.land(), o.id.as_str())
            {
                Some((
                    i,
                    o.x,
                    o.y,
                    o.traits.curiosity,
                    o.traits.aggression,
                    o.traits.social_tendency,
                    o.lineage_id.to_string(),
                    o.knowledge.discoveries().has(Hot::Writing),
                ))
            } else {
                None
            }
        })
        .collect();

    for (i, ox, oy, curiosity, aggression, social, lid, has_writing) in traits_clone {
        let era = era_map.get(lid.as_str()).copied().unwrap_or(Era::PreStone);
        let mut nearest_workshop: Option<(f32, Specialty)> = None;
        for (sx, sy, slid, spec) in &workshops {
            if let Some(slid) = slid {
                if slid != &lid {
                    continue;
                }
            }
            let d = (ox - sx).abs() + (oy - sy).abs();
            if d > 12.0 {
                continue;
            }
            match nearest_workshop {
                None => nearest_workshop = Some((d, *spec)),
                Some((d0, _)) if d < d0 => nearest_workshop = Some((d, *spec)),
                _ => {}
            }
        }

        if let Some((_, near_spec)) = nearest_workshop {
            if near_spec.era_unlock() <= era && sim.rng.random::<f32>() < 0.35 {
                sim.organisms[i].specialty = Some(near_spec.name().to_string());
                let name = sim.organisms[i].name.clone();
                push_event(
                    &mut sim.events,
                    sim.tick_count,
                    "specialty",
                    &name,
                    &format!("became a {} (apprenticed near workshop)", near_spec.name()),
                );
                continue;
            }
        }

        if sim.rng.random::<f32>() > 0.06 {
            continue;
        }
        let candidates = candidate_specialties(era, curiosity, aggression, social, has_writing);
        if candidates.is_empty() {
            continue;
        }
        let pick = candidates[sim.rng.random_range(0..candidates.len())];
        sim.organisms[i].specialty = Some(pick.name().to_string());
        let name = sim.organisms[i].name.clone();
        push_event(
            &mut sim.events,
            sim.tick_count,
            "specialty",
            &name,
            &format!("became a {}", pick.name()),
        );
    }
}

/// How close a person must live to a trading building of their tribe to take up trade.
const MERCHANT_DRIFT_REACH: f32 = 14.0;
/// Chance per specialty pass that a sociable person near a stall or market becomes a merchant.
const MERCHANT_DRIFT_CHANCE: f32 = 0.08;
/// How sociable a person must be to take up trade.
const MERCHANT_DRIFT_SOCIAL: f32 = 0.4;
/// Farmers a tribe keeps on the land before any of them may take up trade.
const MERCHANT_DRIFT_FARMERS_KEPT: usize = 4;

/// People who work a non-essential trade (or none) drift into trade when a
/// stall, market or other trading building of their tribe stands nearby. Farmers,
/// hunters and miners keep their work: food and metal come first.
pub(crate) fn tick_merchant_drift(sim: &mut Simulation) {
    let anchors: Vec<(f32, f32, String)> = sim
        .settlements
        .buildings
        .iter()
        .filter(|b| {
            let stall =
                b.decorative && b.kind == crate::sim::settlements::buildings::BuildingKind::MarketStall;
            (b.is_operational() || stall)
                && b.kind.function() == crate::sim::settlements::buildings::BuildingFunction::Trade
        })
        .filter_map(|b| {
            let lid = b.owner_lineage.map(String::from)?;
            let (fw, fh) = b.kind.footprint();
            Some((b.x as f32 + fw as f32 / 2.0, b.y as f32 + fh as f32 / 2.0, lid))
        })
        .collect();
    // A village (a settlement of tier 1 or more) has its market square at its
    // centre, so its people can take up trade there even before a stall stands.
    let mut anchors = anchors;
    for settlement in crate::sim::settlements::snapshots::snapshots(sim)
        .iter()
        .filter(|settlement| settlement.tier >= 1)
    {
        anchors.push((
            settlement.center[0] as f32,
            settlement.center[1] as f32,
            settlement.lineage_id.clone(),
        ));
    }
    if anchors.is_empty() {
        return;
    }
    let tick = sim.tick_count;
    // Farmers are only drawn into trade where the tribe has food to spare: a
    // tribe keeps at least this many farmers, whatever their social pull.
    let mut farmers: HashMap<String, usize> = HashMap::default();
    for org in sim
        .organisms
        .iter()
        .filter(|org| org.alive && org.specialty.as_deref() == Some("farmer"))
    {
        *farmers.entry(org.lineage_id.to_string()).or_insert(0) += 1;
    }
    for i in 0..sim.organisms.len() {
        let org = &sim.organisms[i];
        if !org.alive
            || org.age_stage() != AgeStage::Adult
            || travelling_for_work(sim.farming.land(), org.id.as_str())
            || org.traits.social_tendency < MERCHANT_DRIFT_SOCIAL
        {
            continue;
        }
        let drifts = match org.specialty.as_deref() {
            None => true,
            Some("farmer") => {
                farmers.get(org.lineage_id.as_str()).copied().unwrap_or(0) > MERCHANT_DRIFT_FARMERS_KEPT
            }
            Some("artist" | "priest" | "carpenter" | "builder" | "weaver" | "baker" | "smith" | "brewer") => {
                true
            }
            _ => false,
        };
        if !drifts {
            continue;
        }
        let near = anchors.iter().any(|(bx, by, lid)| {
            *lid == org.lineage_id && (org.x - bx).abs() + (org.y - by).abs() <= MERCHANT_DRIFT_REACH
        });
        if !near || sim.rng.random::<f32>() >= MERCHANT_DRIFT_CHANCE {
            continue;
        }
        let name = sim.organisms[i].name.clone();
        let previous = sim.organisms[i].specialty.clone();
        sim.organisms[i].specialty = Some("merchant".to_string());
        let detail = match previous {
            Some(old) => format!("left {old} work to trade"),
            None => "became a merchant".to_string(),
        };
        push_event(
            &mut sim.events,
            tick,
            "specialty",
            &name,
            &format!("{name} {detail} at the market"),
        );
    }
}

/// How far a teen can be from a working parent and still learn their trade.
const APPRENTICE_REACH: f32 = 20.0;

fn apprentice_skill(trade: &str) -> Option<crate::organism::skills::Skill> {
    use crate::organism::skills::Skill::*;
    Some(match trade {
        "doctor" | "healer" => Healing,
        "builder" | "mason" | "carpenter" => Building,
        "farmer" => Farming,
        "smith" | "baker" => Crafting,
        "hunter" => Hunting,
        "fisher" | "fisherman" => Fishing,
        "woodcutter" | "lumberjack" => Woodcutting,
        "miner" | "quarrier" => Quarrying,
        "forager" => Foraging,
        _ => return None,
    })
}

fn can_study(o: &crate::organism::organism::Organism) -> bool {
    o.alive
        && o.health >= 0.5
        && o.energy >= 0.35
        && o.hydration >= 0.3
        && o.fear_level < 0.5
        && o.sickness.infection() < 0.5
        && o.journey.is_none()
}

/// Parents introduce trades; trusted adults and elders can also mentor.
/// A practical lesson requires meeting in person, once per tutor per round.
pub(crate) fn tick_apprenticeships(sim: &mut Simulation) {
    use crate::organism::skills;
    let mut teaching = std::collections::HashSet::new();
    let tutors: Vec<_> = sim
        .organisms
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.specialty.is_some()
                && can_study(o)
                && matches!(o.age_stage(), AgeStage::Adult | AgeStage::Elder)
        })
        .map(|(i, _)| i)
        .collect();
    let tick = sim.tick_count;
    // Give unplaced learners first choice. Rotate both queues each round so
    // an older sibling cannot permanently monopolize a parent's attention.
    let mut students = [Vec::new(), Vec::new()];
    for (i, teen) in sim.organisms.iter().enumerate() {
        if teen.age_stage() == AgeStage::Teen && can_study(teen) && teen.aspiration != "wanderer" {
            students[usize::from(teen.specialty.is_some())].push(i);
        }
    }
    for queue in &mut students {
        let offset = (tick / 120) as usize % queue.len().max(1);
        queue.rotate_left(offset);
    }
    for i in students.into_iter().flatten() {
        let teen = &sim.organisms[i];
        let (tx, ty) = (teen.x, teen.y);
        let parent_id = teen.parent_id.clone();
        let father_id = teen.father_id.clone();
        let mut mentor = None;
        let mut best: Option<(f32, usize)> = None;
        let continuing = teen.specialty.is_some();
        if continuing && teen.specialty.as_deref().and_then(apprentice_skill).is_none() {
            continue;
        }
        for &j in &tutors {
            let k = &sim.organisms[j];
            let distance = (k.x - tx).abs() + (k.y - ty).abs();
            if distance > APPRENTICE_REACH || (continuing && distance > 4.) {
                continue;
            }
            let is_parent = k.id == parent_id || father_id.as_deref() == Some(k.id.as_str());
            if !is_parent && (distance > 4. || k.lineage_id != teen.lineage_id) {
                continue;
            }
            if (teaching.contains(&j) && (continuing || !is_parent))
                || (continuing && k.specialty != teen.specialty)
                || teen.org_trust.get(k.id.as_str()).is_some_and(|&v| v < -0.2)
            {
                continue;
            }
            let craft = k.specialty.as_deref().and_then(apprentice_skill);
            if craft.is_some_and(|skill| teen.skills.dreads(skill)) {
                continue;
            }
            if !is_parent {
                let Some(skill) = craft else {
                    continue;
                };
                let trust = teen.org_trust.get(k.id.as_str()).copied().unwrap_or_default();
                if k.age_stage() == AgeStage::Adult
                    && trust < 0.35
                    && !teen.friends.contains_key(k.id.as_str())
                {
                    continue;
                }
                let score = distance - 2.0 * (trust + k.skills.level(skill) + teen.skills.feeling(skill));
                if k.skills.level(skill) >= skills::SKILLED
                    && k.skills.level(skill) > teen.skills.level(skill) + 0.05
                    && mentor.is_none_or(|(s, _, _)| score < s)
                {
                    mentor = Some((score, j, skill));
                }
                continue;
            }
            if continuing
                && craft.is_none_or(|skill| k.skills.level(skill) <= teen.skills.level(skill) + 0.05)
            {
                continue;
            }
            let score = distance
                - craft.map_or(0., |skill| {
                    3. * teen.skills.feeling(skill) + k.skills.level(skill)
                });
            if best.is_none_or(|(bd, _)| score < bd) {
                best = Some((score, j));
            }
        }
        let Some(j) = best.map(|(_, j)| j).or_else(|| mentor.map(|(_, j, _)| j)) else {
            continue;
        };
        let tutor = &sim.organisms[j];
        let close = (tutor.x - tx).abs() + (tutor.y - ty).abs() <= 4.;
        if let Some(skill) = tutor
            .specialty
            .as_deref()
            .and_then(apprentice_skill)
            .filter(|&skill| {
                close && !teaching.contains(&j) && tutor.skills.level(skill) > teen.skills.level(skill) + 0.05
            })
        {
            teaching.insert(j);
            let before = teen.skills.level(skill);
            let gain = skills::watching_gain(
                before,
                sim.organisms[j].skills.level(skill),
                skills::aptitude(
                    teen.age_stage(),
                    teen.traits.memory_strength,
                    teen.traits.curiosity,
                ),
            );
            let tutor_id = tutor.id.to_string();
            sim.organisms[i].skills.set(skill, before + gain);
            let trust = sim.organisms[i].org_trust.entry(tutor_id).or_default();
            *trust = (*trust + 0.02).min(1.);
            sim.organisms[j].think("passing on my trade", tick);
            sim.people.lessons_watched += 1;
        }
        if continuing {
            continue;
        }
        let trade = sim.organisms[j].specialty.clone().unwrap_or_default();
        let parent_name = sim.organisms[j].name.clone();
        let parent_id = sim.organisms[j].id;
        let name = sim.organisms[i].name.clone();
        sim.organisms[i].specialty = Some(trade.clone());
        sim.organisms[i].log_life_rel(
            tick,
            "apprenticeship",
            format!("apprenticed to {parent_name} and took up their trade as a {trade}"),
            Some(parent_id.to_string()),
            Some(parent_name.clone()),
        );
        push_event(
            &mut sim.events,
            tick,
            "specialty",
            &name,
            &format!("{name} apprenticed to {parent_name} as a {trade}"),
        );
    }
}

/// Assign a long-term life aspiration when an org reaches adulthood.
/// Once set, persists for the rest of the org's life — drives behaviour
/// via specialty + Q-reward biases downstream.
pub(crate) fn tick_aspirations(sim: &mut Simulation) {
    let now = sim.tick_count;
    for i in 0..sim.organisms.len() {
        let o = &sim.organisms[i];
        if !o.alive {
            continue;
        }
        if !o.aspiration.is_empty() {
            continue;
        }
        if o.age_stage() != AgeStage::Adult && o.age_stage() != AgeStage::Teen {
            continue;
        }
        // Pick deterministically from traits — same orgs always get the
        // same aspiration so behaviour reads as a personality, not noise.
        let t = &o.traits;
        let pick: &'static str = if t.curiosity > 0.72 && t.social_tendency < 0.45 {
            "wanderer"
        } else if t.curiosity > 0.65 {
            "seeker"
        } else if t.aggression > 0.65 {
            "warrior"
        } else if t.social_tendency > 0.68 {
            "connector"
        } else if t.resilience > 0.65 && o.knowledge.literacy() > 0.30 && t.aggression < 0.35 {
            "healer"
        } else if t.curiosity > 0.55 && t.aggression < 0.30 && t.social_tendency < 0.55 {
            "artist"
        } else if t.resilience > 0.68 {
            "builder"
        } else if o.heritage.piety() > 0.4 {
            "devout"
        } else if o.knowledge.literacy() > 0.35 {
            "sage"
        } else {
            "provider"
        };
        let o_mut = &mut sim.organisms[i];
        o_mut.aspiration = pick.to_string();
        let nm = o_mut.name.clone();
        let aspiration_msg = format!("set their heart on becoming a {}", pick);
        o_mut.log_life(now, "aspiration", aspiration_msg.clone());
        push_event(&mut sim.events, now, "aspiration", &nm, &aspiration_msg);
    }
}

pub(crate) fn candidate_specialties(
    era: Era,
    curiosity: f32,
    aggression: f32,
    social: f32,
    has_writing: bool,
) -> Vec<Specialty> {
    let mut out = Vec::new();
    if era >= Era::Stone {
        out.push(Specialty::Farmer);
        if aggression > 0.5 {
            out.push(Specialty::Hunter);
        }
        out.push(Specialty::Builder);
        if curiosity > 0.6 {
            out.push(Specialty::Healer);
        }
        if curiosity > 0.55 {
            out.push(Specialty::Artist);
        }
        out.push(Specialty::Priest);
    }
    if era >= Era::Bronze {
        out.push(Specialty::Smith);
        if social > 0.5 {
            out.push(Specialty::Merchant);
        }
        if aggression > 0.55 {
            out.push(Specialty::Soldier);
        }
        out.push(Specialty::Weaver);
        out.push(Specialty::Baker);
        out.push(Specialty::Carpenter);
        out.push(Specialty::Mason);
    }
    if era >= Era::Iron && has_writing {
        out.push(Specialty::Scholar);
        out.push(Specialty::Scribe);
        out.push(Specialty::Engineer);
    }
    if era >= Era::Renaissance && has_writing {
        out.push(Specialty::Teacher);
        if curiosity > 0.6 {
            out.push(Specialty::Doctor);
        }
        out.push(Specialty::Lawyer);
        out.push(Specialty::Banker);
    }
    if era >= Era::Modern && has_writing {
        if curiosity > 0.6 {
            out.push(Specialty::Pilot);
        }
        if curiosity > 0.5 {
            out.push(Specialty::Journalist);
        }
        if social > 0.6 {
            out.push(Specialty::Actor);
        }
        if social > 0.6 {
            out.push(Specialty::Politician);
        }
    }
    if era >= Era::Information && curiosity > 0.55 && has_writing {
        out.push(Specialty::Programmer);
    }
    out
}

/// Pupils one reader helps in a round.
const READING_GROUP: u8 = 4;
/// How far (in tiles, either way) a pupil can sit from their tutor.
const READING_REACH: f32 = 4.;
/// Side of a square of readers. Wider than the reach, so a pupil's tutors are
/// always in their own square or one beside it.
const READING_SQUARE: f32 = 8.;

struct Reader {
    /// Place in the round's order: the first reader who can help is asked.
    order: u32,
    at: (f32, f32),
    literacy: f32,
    places: u8,
}

/// The round's tutors by tribe and place, so a pupil only asks around the
/// neighborhood. Readers whose group is full are dropped from it.
#[derive(Default)]
struct NeighborhoodReaders {
    squares: crate::hashing::FxHashMap<(crate::intern::Sym, i32, i32), Vec<Reader>>,
    added: u32,
}

impl NeighborhoodReaders {
    fn square(at: (f32, f32)) -> (i32, i32) {
        (
            (at.0 / READING_SQUARE).floor() as i32,
            (at.1 / READING_SQUARE).floor() as i32,
        )
    }

    fn add(&mut self, lineage: crate::intern::Sym, at: (f32, f32), literacy: f32) {
        let (sx, sy) = Self::square(at);
        self.squares.entry((lineage, sx, sy)).or_default().push(Reader {
            order: self.added,
            at,
            literacy,
            places: READING_GROUP,
        });
        self.added += 1;
    }

    /// Takes a place with the first reader near `at` who reads better than
    /// the pupil, and returns how well that tutor reads.
    fn take_lesson(&mut self, lineage: crate::intern::Sym, at: (f32, f32), literacy: f32) -> Option<f32> {
        let (sx, sy) = Self::square(at);
        let mut first: Option<(u32, (i32, i32), usize)> = None;
        for x in sx - 1..=sx + 1 {
            for y in sy - 1..=sy + 1 {
                let Some(group) = self.squares.get(&(lineage, x, y)) else {
                    continue;
                };
                // Each square keeps the round's order: stop at its first match,
                // or once it cannot come before the one already found.
                let found = group
                    .iter()
                    .enumerate()
                    .take_while(|(_, r)| first.is_none_or(|(order, ..)| r.order < order))
                    .find(|(_, r)| {
                        r.literacy > literacy
                            && (r.at.0 - at.0).abs().max((r.at.1 - at.1).abs()) <= READING_REACH
                    });
                if let Some((i, r)) = found {
                    first = Some((r.order, (x, y), i));
                }
            }
        }
        let (_, (x, y), i) = first?;
        let group = self.squares.get_mut(&(lineage, x, y))?;
        group[i].places -= 1;
        let tutor = group[i].literacy;
        if group[i].places == 0 {
            group.remove(i);
        }
        Some(tutor)
    }
}

pub(crate) fn tick_education(sim: &mut Simulation) {
    use crate::organism::skills::Skill;
    use crate::sim::cosmos::DAY_LENGTH;
    let day = sim.tick_count % DAY_LENGTH;
    let class_time = (DAY_LENGTH / 10..DAY_LENGTH * 6 / 10).contains(&day);
    let mut campuses = std::collections::BTreeMap::new();
    if class_time {
        for b in sim.settlements.buildings.iter() {
            if !matches!(b.kind, BuildingKind::School | BuildingKind::University)
                || !b.is_operational()
                || b.damage >= 0.5
            {
                continue;
            }
            let Some(owner) = b.owner_lineage else { continue };
            let (w, h) = b.kind.footprint();
            let (x, y) = (b.x + i32::from(w) / 2, b.y + i32::from(h) / 2);
            let staffed = sim.organisms.iter().any(|o| {
                o.alive
                    && o.lineage_id == owner
                    && o.sickness.infection() < 0.4
                    && o.age_stage().can_teach()
                    && matches!(o.specialty.as_deref(), Some("teacher" | "scholar" | "professor"))
                    && (o.x as i32 - x).abs() <= 5
                    && (o.y as i32 - y).abs() <= 5
            });
            campuses
                .entry(owner)
                .or_insert_with(Vec::new)
                .push((x, y, b.kind, staffed));
        }
    }
    // Readers can take school texts into the neighborhood. Snapshot tutors
    // before lessons so a new reader cannot teach the same round.
    let mut readers = NeighborhoodReaders::default();
    if class_time {
        for o in sim.organisms.iter() {
            // Basic readers can teach letters even before advanced readers
            // graduate. No lesson can take a pupil past the tutor's level.
            if o.knowledge.literacy() >= 0.35
                && o.age_stage().can_teach()
                && can_study(o)
                && o.water_ticks == 0
                && o.sickness.infection() < 0.4
                && campuses
                    .get(&o.lineage_id)
                    .is_some_and(|sites| sites.iter().any(|s| s.2 == BuildingKind::School))
            {
                readers.add(o.lineage_id, (o.x, o.y), o.knowledge.literacy());
            }
        }
    }
    let tick = sim.tick_count;
    let mut graduates: Vec<(String, String)> = Vec::new();

    for org in sim.organisms.iter_mut() {
        if !org.alive {
            continue;
        }
        let mut school = None;
        let mut university = None;
        if org.sickness.infection() < 0.4
            && org.energy >= 0.35
            && org.hydration >= 0.35
            && org.journey.is_none()
            && org.water_ticks == 0
        {
            for &(x, y, kind, staffed) in campuses.get(&org.lineage_id).into_iter().flatten() {
                let d2 = (org.x as i32 - x).pow(2) + (org.y as i32 - y).pow(2);
                if kind == BuildingKind::School && d2 <= 25 {
                    school = school.max(Some(staffed));
                } else if kind == BuildingKind::University && d2 <= 36 {
                    university = university.max(Some(staffed));
                }
            }
        }
        let studying = university.is_some()
            && org.knowledge.literacy() >= 0.7
            && org.age_stage() == AgeStage::Adult
            && org.knowledge.degrees().len() < 3;
        if school.is_some() && !studying && org.age_stage() != AgeStage::Infant {
            org.knowledge.attend_school(300);
            org.knowledge
                .practise_reading(if school == Some(true) { 0.09 } else { 0.05 }, 1.0);
            if matches!(org.age_stage(), AgeStage::Child | AgeStage::Teen) {
                org.think(
                    if school == Some(true) {
                        "reading with the teacher"
                    } else {
                        "practicing letters"
                    },
                    tick,
                );
            }
        } else if !studying
            && org.knowledge.literacy() < 0.5
            && org.age_stage() != AgeStage::Infant
            && can_study(org)
            && org.sickness.infection() < 0.4
            && org.water_ticks == 0
            && readers
                .take_lesson(org.lineage_id, (org.x, org.y), org.knowledge.literacy())
                .is_some_and(|tutor| {
                    let learned = (org.knowledge.literacy() + 0.035).min(tutor).min(0.5);
                    org.knowledge.set_literacy(learned);
                    true
                })
        {
            org.think("practicing reading with a neighbor", tick);
        } else if org.knowledge.discoveries().has(Hot::Language)
            || org.knowledge.discoveries().has(Hot::Writing)
        {
            let cap = if org.knowledge.discoveries().has(Hot::Writing) {
                0.6
            } else {
                0.35
            };
            if org.knowledge.literacy() < cap {
                org.knowledge.practise_reading(0.004, cap);
            }
        }
        if studying {
            org.knowledge
                .study(if university == Some(true) { 300 } else { 150 });
            if org.knowledge.university_ticks() >= 1800 {
                org.knowledge.graduate();
                let era = sim
                    .tribes
                    .lineage_eras
                    .get(org.lineage_id.as_str())
                    .copied()
                    .unwrap_or(Era::Stone);
                let deg = pick_degree(era, org);
                let practice = match deg {
                    "medicine" => Some(Skill::Healing),
                    "architecture" | "engineering" => Some(Skill::Building),
                    "arts" => Some(Skill::Crafting),
                    _ => None,
                };
                if let Some(skill) = practice {
                    let before = org.skills.level(skill);
                    org.skills.set(skill, before + (1. - before) * 0.15);
                }
                org.add_degree(deg);
                org.log_life(tick, "graduated", format!("earned a degree in {deg}"));
                graduates.push((org.name.clone(), deg.to_string()));
            }
        }
    }
    for (name, deg) in graduates {
        push_event(
            &mut sim.events,
            tick,
            "graduated",
            &name,
            &format!("earned a degree in {}", deg),
        );
    }
}

fn pick_degree(era: Era, org: &crate::organism::organism::Organism) -> &'static str {
    let mut opts: Vec<&'static str> = vec!["philosophy", "arts", "law", "history", "literature"];
    if era >= Era::Classical {
        opts.extend(["medicine", "mathematics", "astronomy"]);
    }
    if era >= Era::Renaissance {
        opts.extend(["theology", "architecture"]);
    }
    if era >= Era::Industrial {
        opts.extend(["engineering", "economics"]);
    }
    if era >= Era::Modern {
        opts.push("science");
    }
    opts.retain(|&d| !org.knowledge.degrees().iter().any(|earned| earned == d));
    let preferred = preferred_subject(org.specialty.as_deref().unwrap_or(&org.aspiration));
    if opts.contains(&preferred) {
        return preferred;
    }
    let seed = org
        .id
        .as_str()
        .bytes()
        .fold(0u64, |v, b| v.wrapping_mul(131).wrapping_add(u64::from(b)));
    opts[(seed % opts.len() as u64) as usize]
}

fn preferred_subject(vocation: &str) -> &'static str {
    match vocation {
        "doctor" | "healer" => "medicine",
        "builder" | "mason" | "carpenter" => "architecture",
        "engineer" | "smith" => "engineering",
        "merchant" | "trader" => "economics",
        "devout" | "priest" => "theology",
        "artist" => "arts",
        "politician" | "connector" => "law",
        "seeker" | "scholar" => "science",
        _ => "",
    }
}

#[cfg(test)]
mod education_tests {
    use super::*;
    use crate::sim::cosmos::DAY_LENGTH;
    use crate::sim::settlements::buildings::Building;

    fn campus(kind: BuildingKind) -> Simulation {
        let mut s = Simulation::new(91);
        s.organisms.truncate(2);
        s.settlements.buildings.clear();
        for o in s.organisms.iter_mut() {
            o.lineage_id = "oak".into();
            o.x = 101.;
            o.y = 101.;
            o.home_x = 101.;
            o.home_y = 101.;
            o.age = 1800;
            o.max_age = 4000;
            o.energy = 0.9;
            o.hydration = 0.9;
            o.knowledge.set_literacy(0.8);
            o.specialty = None;
        }
        s.organisms[1].specialty = Some("teacher".into());
        let mut b = Building::new(810, kind, 100, 100, Some("oak".into()), 0);
        b.condition = 1.;
        s.settlements.buildings.push(b);
        s.tribes.lineage_eras.insert("oak".into(), Era::Modern);
        s.tick_count = DAY_LENGTH / 2;
        s
    }

    #[test]
    fn neighborhood_reading_needs_a_local_reader_and_an_open_school() {
        let mut s = campus(BuildingKind::School);
        s.organisms[0].knowledge.set_literacy(0.1);
        s.organisms[0].x = 120.;
        s.organisms[1].x = 121.;
        tick_education(&mut s);
        assert_eq!(s.organisms[0].knowledge.literacy(), 0.135);
        assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
        s.organisms[1].x = 130.;
        tick_education(&mut s);
        s.organisms[1].x = 121.;
        s.settlements.buildings[0].damage = 0.7;
        tick_education(&mut s);
        assert!(s.organisms[0].knowledge.literacy() < 0.15);
        s.settlements.buildings[0].damage = 0.;
        s.organisms[0].knowledge.set_literacy(0.34);
        s.organisms[1].knowledge.set_literacy(0.35);
        tick_education(&mut s);
        assert_eq!(s.organisms[0].knowledge.literacy(), 0.35);
        assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
    }

    #[test]
    fn pupils_get_the_same_tutor_as_when_every_reader_was_asked() {
        use rand::{RngExt, SeedableRng};
        let mut rng = rand_chacha::ChaCha8Rng::seed_from_u64(94);
        let lineages: [crate::intern::Sym; 2] = ["oak".into(), "elm".into()];
        let mut readers = NeighborhoodReaders::default();
        // The search as it was: every reader of the tribe in one list.
        let mut lists = [Vec::new(), Vec::new()];
        // Whole tiles in a crowd put many pupils exactly at the reach.
        for _ in 0..400 {
            let (x, y) = (rng.random_range(0..60) as f32, rng.random_range(0..40) as f32);
            let (tribe, literacy) = (rng.random_range(0..2usize), rng.random_range(0.35f32..0.6));
            readers.add(lineages[tribe], (x, y), literacy);
            lists[tribe].push((x, y, 4u8, literacy));
        }
        let (mut taught, mut turned_away) = (0, 0);
        for _ in 0..3000 {
            let (x, y) = (rng.random_range(0..60) as f32, rng.random_range(0..40) as f32);
            let (tribe, literacy) = (rng.random_range(0..2usize), rng.random_range(0.0f32..0.5));
            let listed = lists[tribe]
                .iter_mut()
                .find(|r| r.2 > 0 && r.3 > literacy && (r.0 - x).abs().max((r.1 - y).abs()) <= 4.)
                .map(|r| {
                    r.2 -= 1;
                    r.3
                });
            assert_eq!(readers.take_lesson(lineages[tribe], (x, y), literacy), listed);
            match listed {
                Some(_) => taught += 1,
                None => turned_away += 1,
            }
        }
        assert!(
            taught > 500 && turned_away > 500,
            "{taught} taught, {turned_away} turned away"
        );
    }

    #[test]
    fn no_credit_at_midnight_during_closure_or_in_a_foreign_school() {
        let mut s = campus(BuildingKind::School);
        s.tick_count = DAY_LENGTH;
        tick_education(&mut s);
        s.tick_count += DAY_LENGTH / 2;
        s.settlements.buildings[0].damage = 0.6;
        tick_education(&mut s);
        s.settlements.buildings[0].damage = 0.;
        s.organisms[0].lineage_id = "pine".into();
        tick_education(&mut s);
        assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 0);
        s.organisms[0].lineage_id = "oak".into();
        s.organisms[0].age = 650;
        tick_education(&mut s);
        assert_eq!(s.organisms[0].knowledge.schooling_ticks(), 300);
        assert!(s.organisms[0].knowledge.literacy() > 0.88);
    }

    #[test]
    fn repeated_terms_follow_ambition_then_branch_into_distinct_fields() {
        use crate::organism::skills::Skill;
        let mut s = campus(BuildingKind::University);
        s.organisms[0].aspiration = "healer".into();
        for day in 0..18 {
            s.tick_count = DAY_LENGTH * day + DAY_LENGTH / 2;
            tick_education(&mut s);
            assert_eq!(s.organisms[0].knowledge.degrees().len(), ((day + 1) / 6) as usize);
        }
        let graduate = &s.organisms[0];
        assert_eq!(graduate.knowledge.degrees()[0], "medicine");
        assert!(graduate.skills.level(Skill::Healing) > 0.);
        assert_eq!(
            graduate
                .life_log
                .iter()
                .filter(|e| e.category == "graduated")
                .count(),
            3
        );
    }
}

#[cfg(test)]
mod apprentice_tests {
    use super::*;
    use crate::organism::organism::Organism;
    use crate::organism::traits::Traits;
    use crate::sim::settlements::buildings::Building;

    fn person(id: &str, age: u32, x: f32, y: f32) -> Organism {
        let mut o = Organism::new(
            id,
            id.into(),
            x,
            y,
            0,
            String::new(),
            "lin",
            9000,
            Traits::default(),
        );
        o.alive = true;
        o.max_age = 10_000;
        o.age = age;
        o
    }

    #[test]
    fn older_encounters_shape_belief_once_when_coming_of_age() {
        for (kind, positive) in [("harm", false), ("answered", true)] {
            let mut sim = Simulation::new(8);
            sim.tick_count = 10;
            sim.adjust_faith("lin", 1, kind);
            let mut teen = person("teen", 3000, 10., 10.);
            teen.birth_tick = 100;
            teen.heritage.devotion(0.5);
            sim.organisms = vec![teen];
            sim.tick_count = 3100;
            tick_age_stages(&mut sim);
            let belief = sim.organisms[0].heritage.piety();
            assert_ne!(belief, 0.5);
            assert_eq!(belief > 0.5, positive);
            tick_age_stages(&mut sim);
            assert_eq!(sim.organisms[0].heritage.piety(), belief);
        }
    }

    #[test]
    fn a_practised_neighbor_changes_careers_then_qualifies() {
        use crate::organism::skills::{Skill, HANDY, SKILLED};
        let mut sim = Simulation::new(3);
        sim.settlements.buildings.clear();
        sim.tribes.lineage_eras.insert("lin".into(), Era::Stone);
        let mut worker = person("neighbor", 6000, 10.0, 10.0);
        worker.specialty = Some("baker".into());
        let mut patient = person("patient", 6000, 11.0, 10.0);
        patient.sickness.set_infection(0.45);
        patient.aspiration = "wanderer".into();
        sim.organisms = vec![worker, patient];
        staff_projects(&mut sim);
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("baker"));
        sim.organisms[0].skills.set(Skill::Healing, HANDY);
        staff_projects(&mut sim);
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("healer"));
        sim.tribes.lineage_eras.insert("lin".into(), Era::Renaissance);
        staff_projects(&mut sim);
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("healer"));
        sim.organisms[0].skills.set(Skill::Healing, SKILLED);
        staff_projects(&mut sim);
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("doctor"));
    }

    #[test]
    fn a_wanderer_can_stay_independent_even_when_the_clan_needs_staff() {
        let mut sim = Simulation::new(5);
        let mut free = person("free", 6000, 10.0, 10.0);
        free.aspiration = "wanderer".into();
        sim.organisms = vec![free];
        sim.tribes.lineage_eras.insert("lin".into(), Era::Stone);
        sim.settlements.buildings.push(Building::new(
            1,
            BuildingKind::House,
            10,
            10,
            Some("lin".into()),
            0,
        ));
        for _ in 0..50 {
            tick_specialties(&mut sim);
        }
        assert!(sim.organisms[0].specialty.is_none());
    }

    #[test]
    fn staff_only_missing_trades_and_leave_room_for_free_adults() {
        let mut sim = Simulation::new(3);
        sim.settlements.buildings.clear();
        sim.organisms = (0..4)
            .map(|i| person(&format!("p{i}"), 6000, 10.0, 10.0))
            .collect();
        sim.tribes.lineage_eras.insert("lin".into(), Era::Renaissance);
        sim.organisms[3].sickness.set_infection(0.4);
        sim.settlements.buildings.push(Building::new(
            1,
            BuildingKind::House,
            10,
            10,
            Some("lin".into()),
            0,
        ));
        staff_projects(&mut sim);
        staff_projects(&mut sim);
        assert_eq!(sim.organisms[0].specialty.as_deref(), Some("doctor"));
        assert_eq!(sim.organisms[1].specialty.as_deref(), Some("builder"));
        assert!(sim.organisms[2].specialty.is_none());
    }

    #[test]
    fn a_teen_takes_up_the_trade_of_a_working_parent_nearby() {
        let mut sim = Simulation::new(8);
        sim.organisms.clear();
        let mut parent = person("parent", 6000, 10.0, 10.0);
        parent.specialty = Some("baker".into());
        sim.organisms.push(parent);
        let mut teen = person("teen", 3000, 14.0, 10.0);
        teen.parent_id = "parent".into();
        sim.organisms.push(teen);
        for _ in 0..200 {
            tick_apprenticeships(&mut sim);
            sim.tick_count += 1;
            if sim.organisms[1].specialty.is_some() {
                break;
            }
        }
        assert_eq!(sim.organisms[1].specialty.as_deref(), Some("baker"));
        assert!(sim.organisms[1]
            .life_log
            .iter()
            .any(|e| e.text.contains("apprenticed to parent")));
    }

    #[test]
    fn an_elder_teaches_one_local_apprentice_and_defers_to_parents() {
        use crate::organism::skills::Skill;
        let mut sim = Simulation::new(8);
        let mut elder = person("elder", 8000, 10.0, 10.0);
        elder.specialty = Some("builder".into());
        elder.skills.set(Skill::Building, 0.9);
        let mut parent = person("mum", 6000, 17.0, 10.0);
        parent.specialty = Some("baker".into());
        let mut child = person("child", 3000, 10.0, 10.0);
        child.parent_id = "mum".into();
        sim.organisms = vec![
            elder,
            parent,
            child,
            person("a", 3000, 11.0, 10.0),
            person("b", 3000, 12.0, 10.0),
        ];
        tick_apprenticeships(&mut sim);
        assert_eq!(sim.organisms[2].specialty.as_deref(), Some("baker"));
        assert_eq!(sim.organisms[3].specialty.as_deref(), Some("builder"));
        assert!(sim.organisms[3].skills.level(Skill::Building) > 0.0);
        assert!(sim.organisms[4].specialty.is_none());
    }

    #[test]
    fn introductions_leave_room_for_a_lesson_and_siblings_take_turns() {
        use crate::organism::skills::Skill;
        let mut sim = Simulation::new(8);
        let mut parent = person("mum", 6000, 10., 10.);
        parent.specialty = Some("farmer".into());
        parent.skills.set(Skill::Farming, 0.9);
        let mut older = person("older", 3000, 11., 10.);
        older.parent_id = "mum".into();
        older.specialty = Some("farmer".into());
        let mut younger = person("younger", 3000, 12., 10.);
        younger.parent_id = "mum".into();
        let mut distant = person("distant", 3000, 22., 10.);
        distant.parent_id = "mum".into();
        sim.organisms = vec![parent, older, distant, younger];
        sim.tick_count = 0;
        tick_apprenticeships(&mut sim);
        assert_eq!(sim.organisms[2].specialty.as_deref(), Some("farmer"));
        assert_eq!(sim.organisms[2].skills.level(Skill::Farming), 0.);
        assert!(sim.organisms[3].skills.level(Skill::Farming) > 0.);
        assert_eq!(sim.organisms[1].skills.level(Skill::Farming), 0.);
        assert_eq!(sim.people.lessons_watched, 1);
        for tick in [120, 240, 360] {
            sim.tick_count = tick;
            tick_apprenticeships(&mut sim);
        }
        assert!(sim.organisms[1].skills.level(Skill::Farming) > 0.);
        assert_eq!(sim.people.lessons_watched, 4);
    }

    #[test]
    fn practical_lessons_continue_without_repeating_the_life_event() {
        use crate::organism::skills::Skill;
        let mut sim = Simulation::new(8);
        let mut p = person("mum", 6000, 10., 10.);
        p.specialty = Some("farmer".into());
        p.skills.set(Skill::Farming, 0.9);
        let mut t = person("teen", 3000, 19., 10.);
        t.parent_id = "mum".into();
        sim.organisms = vec![p, t];
        tick_apprenticeships(&mut sim);
        assert_eq!(sim.organisms[1].skills.level(Skill::Farming), 0.);
        sim.organisms[1].x = 11.;
        for tick in [120, 240] {
            sim.tick_count = tick;
            let before = sim.organisms[1].skills.level(Skill::Farming);
            tick_apprenticeships(&mut sim);
            assert!(sim.organisms[1].skills.level(Skill::Farming) > before);
        }
        assert_eq!(
            sim.organisms[1]
                .life_log
                .iter()
                .filter(|e| e.category == "apprenticeship")
                .count(),
            1
        );
        assert!(sim.organisms[1].org_trust["mum"] > 0.);
    }

    #[test]
    fn a_teen_can_decline_a_family_trade_and_choose_a_trusted_neighbor() {
        use crate::organism::skills::Skill;
        let mut sim = Simulation::new(9);
        let mut p = person("mum", 6000, 10., 10.);
        p.specialty = Some("farmer".into());
        let mut t = person("teen", 3000, 11., 10.);
        t.parent_id = "mum".into();
        t.skills.set_feeling(Skill::Farming, -1.);
        let mut n = person("neighbor", 6000, 12., 10.);
        n.specialty = Some("doctor".into());
        n.skills.set(Skill::Healing, 0.9);
        sim.organisms = vec![p, t, n];
        tick_apprenticeships(&mut sim);
        assert!(sim.organisms[1].specialty.is_none());
        sim.organisms[1].org_trust.insert("neighbor".into(), 0.6);
        sim.organisms[2].sickness.set_infection(0.8);
        tick_apprenticeships(&mut sim);
        assert!(sim.organisms[1].specialty.is_none());
        sim.organisms[2].sickness.set_infection(0.);
        tick_apprenticeships(&mut sim);
        assert_eq!(sim.organisms[1].specialty.as_deref(), Some("doctor"));
        assert!(sim.organisms[1].skills.level(Skill::Healing) > 0.);
    }

    #[test]
    fn a_parent_out_of_reach_teaches_nobody() {
        let mut sim = Simulation::new(8);
        sim.organisms.clear();
        let mut parent = person("parent", 6000, 10.0, 10.0);
        parent.specialty = Some("baker".into());
        sim.organisms.push(parent);
        let mut teen = person("teen", 3000, 90.0, 90.0);
        teen.parent_id = "parent".into();
        sim.organisms.push(teen);
        for _ in 0..200 {
            tick_apprenticeships(&mut sim);
            sim.tick_count += 1;
        }
        assert!(sim.organisms[1].specialty.is_none());
    }
}
