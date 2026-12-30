use crate::hashing::FxHashMap as HashMap;
use crate::organism::organism::Hot;
use crate::sim::people::age_stage::AgeStage;
use crate::sim::people::ports::*;
use crate::sim::people::specialty::Specialty;
use crate::world::tiles::Tile;
use rand::RngExt;

/// A stream this wide does not stop someone looking for ground of their own.
const FORD: i32 = 3;

/// Where someone who sets out from `from` for `to` settles: there, or at the last dry ground before the sea.
/// Homes used to be claimed out on open water, where children inherited them and towns were founded.
fn ground_of_my_own(world: &impl World, from: (f32, f32), to: (f32, f32)) -> Option<(f32, f32)> {
    let steps = (to.0 - from.0).abs().max((to.1 - from.1).abs()).ceil().max(1.0) as i32;
    let mut settled = None;
    let mut wading = 0;
    let mut last = None;
    for step in 0..=steps {
        let along = step as f32 / steps as f32;
        let at = (from.0 + (to.0 - from.0) * along, from.1 + (to.1 - from.1) * along);
        let tile = (at.0 as i32, at.1 as i32);
        if matches!(world.tile(tile.0, tile.1), Tile::Water | Tile::Ice | Tile::Void) {
            // Two steps can land on the same tile.
            wading += i32::from(last != Some(tile));
            if wading > FORD {
                break;
            }
        } else {
            wading = 0;
            settled = Some(at);
        }
        last = Some(tile);
    }
    settled
}

pub(crate) fn tick_age_stages(world: &mut impl World) {
    use crate::organism::memory::{MemoryEntry, MemoryKind};
    let tick = world.now();
    for i in 0..world.people().len() {
        if !world.people()[i].alive {
            continue;
        }
        if world.people()[i].age_stage() == AgeStage::Teen
            && !world.people()[i].attributes.contains("left_home")
        {
            let drift = 70.0;
            let dx = world.rng().random_range(-drift..=drift) * 0.5
                + world.rng().random_range(-drift..=drift) * 0.5;
            let dy = world.rng().random_range(-drift..=drift) * 0.5
                + world.rng().random_range(-drift..=drift) * 0.5;
            let reflect = |mut v: f32, max: f32| {
                if v < 0.0 {
                    v = -v;
                }
                if v > max {
                    v = 2.0 * max - v;
                }
                v.clamp(0.0, max)
            };
            let org = &world.people()[i];
            let from = (org.home_x, org.home_y);
            let to = (
                reflect(from.0 + dx, (WIDTH - 1) as f32),
                reflect(from.1 + dy, (HEIGHT - 1) as f32),
            );
            // A family home that lies in the water is no place to set out from: start where they stand.
            let home = ground_of_my_own(world, from, to)
                .or_else(|| ground_of_my_own(world, (org.x, org.y), (org.x, org.y)))
                .unwrap_or(from);
            let org = &mut world.people_mut()[i];
            (org.home_x, org.home_y) = home;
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
    for org in world.people_mut().iter_mut() {
        if !org.alive {
            continue;
        }
        let stage = org.age_stage();
        if stage == AgeStage::Elder && !org.is_elder() {
            org.become_elder();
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

    let new_elders: Vec<(String, Option<String>)> = world
        .people()
        .iter()
        .filter(|o| o.alive && o.is_elder() && o.attributes.contains("milestone:elder_headline:pending"))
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
    for o in world.people_mut().iter_mut() {
        if o.attributes.remove("milestone:elder_headline:pending") {
            let _ = o;
        }
    }
    for (name, testimony) in new_elders {
        let line = match testimony {
            Some(t) => format!("{} became an elder, carrying: \"{}\"", name, t),
            None => format!("{} became an elder among the people", name),
        };
        world.headline(line);
    }
    for i in 0..world.people().len() {
        let org = &world.people()[i];
        if !org.alive {
            continue;
        }
        let stage = org.age_stage();
        let story = if stage == AgeStage::Teen && !org.attributes.contains("milestone:teen") {
            world.sky_story(&org.lineage_id, org.birth_tick)
        } else {
            None
        };
        let org = &mut world.people_mut()[i];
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
            if let Some(kind) = story {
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
                org.set_piety((org.piety() + change).clamp(0., 1.));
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

/// Fill missing essential trades before routine apprenticeships. Leave the
/// specialty empty for independent adults so they can still take up a trade.
fn staff_projects(world: &mut impl World) {
    use crate::organism::skills::{Skill, HANDY, SKILLED};
    // A practising healer can qualify once the town has medical training.
    for i in 0..world.people().len() {
        let o = &world.people()[i];
        if o.specialty() == Some("healer")
            && o.can_build()
            && o.aspiration != "wanderer"
            && o.skills.level(Skill::Healing) >= SKILLED
            && world
                .known_era(&o.lineage_id)
                .is_some_and(|era| era >= Specialty::Doctor.era_unlock())
        {
            let name = o.name.clone();
            let now = world.now();
            let o = &mut world.people_mut()[i];
            o.set_specialty(Some("doctor".into()));
            o.think("I can finally practise as a doctor", now);
            world.event("specialty", &name, "qualified as a doctor through practice");
        }
    }
    let mut needs = HashMap::<_, (bool, bool)>::default();
    for b in world.buildings() {
        let Some(owner) = b.owner_lineage else { continue };
        if !b.decorative && !b.is_complete() && !b.is_ruined() {
            needs.entry(owner).or_default().0 = true;
        } else if b.is_operational()
            && matches!(workshop_pull(b.kind), Some(Specialty::Doctor | Specialty::Healer))
        {
            needs.entry(owner).or_default().1 = true;
        }
    }
    for o in world.people().iter().filter(|o| o.alive && o.infection() > 0.2) {
        needs.entry(o.lineage_id).or_default().1 = true;
    }
    for o in world
        .people()
        .iter()
        .filter(|o| o.alive && o.age_stage() == AgeStage::Adult)
    {
        if let Some((build, care)) = needs.get_mut(&o.lineage_id) {
            match o.specialty() {
                Some("builder" | "carpenter" | "mason" | "engineer") => *build = false,
                Some("doctor" | "healer") => *care = false,
                _ => {}
            }
        }
    }
    // Offer vacancies to independent adults first.
    for retrain in [false, true] {
        for i in 0..world.people().len() {
            let o = &world.people()[i];
            if o.specialty().is_some() != retrain
                || world.travelling_for_work(o.id.as_str())
                || o.aspiration == "wanderer"
                || !o.can_build()
            {
                continue;
            }
            let Some((build, care)) = needs.get_mut(&o.lineage_id) else {
                continue;
            };
            let era = world.known_era(&o.lineage_id).unwrap_or(Era::PreStone);
            if era < Era::Stone {
                continue;
            }
            // Protect essential workers and let a second trade grow out of practice.
            if retrain
                && matches!(
                    o.specialty(),
                    Some("builder" | "carpenter" | "mason" | "engineer" | "doctor" | "healer")
                )
            {
                continue;
            }
            let willing = |skill| !o.skills.dreads(skill) && (!retrain || o.skills.level(skill) >= HANDY);
            let job = if *care && willing(Skill::Healing) && o.infection() < 0.1 && o.health > 0.4 {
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
            let name = o.name.clone();
            let o = &mut world.people_mut()[i];
            let old = o.specialty().map(str::to_owned);
            o.set_specialty(Some(job.name().to_owned()));
            let story = match old {
                Some(old) => format!("left work as a {old} to become a {} for the town", job.name()),
                None => format!("became a {}", job.name()),
            };
            world.event("specialty", &name, &story);
        }
    }
}

pub(crate) fn tick_specialties(world: &mut impl World) {
    staff_projects(world);

    let workshops: Vec<(f32, f32, Option<String>, Specialty)> = world
        .buildings()
        .filter_map(|b| {
            if !b.is_operational() {
                return None;
            }
            let s = workshop_pull(b.kind)?;
            let (fw, fh) = b.footprint();
            let bx = b.x as f32 + fw as f32 / 2.0;
            let by = b.y as f32 + fh as f32 / 2.0;
            Some((bx, by, b.owner_lineage.map(String::from), s))
        })
        .collect();

    type OrgTraitRow = (usize, f32, f32, f32, f32, f32, String, bool);
    let traits_clone: Vec<OrgTraitRow> = world
        .people()
        .iter()
        .enumerate()
        .filter_map(|(i, o)| {
            if o.alive
                && o.age_stage() == AgeStage::Adult
                && o.specialty().is_none()
                && o.aspiration != "wanderer"
                && !world.travelling_for_work(o.id.as_str())
            {
                Some((
                    i,
                    o.x,
                    o.y,
                    o.traits.curiosity,
                    o.traits.aggression,
                    o.traits.social_tendency,
                    o.lineage_id.to_string(),
                    o.discoveries().has(Hot::Writing),
                ))
            } else {
                None
            }
        })
        .collect();

    for (i, ox, oy, curiosity, aggression, social, lid, has_writing) in traits_clone {
        let era = world.known_era(lid.as_str()).unwrap_or(Era::PreStone);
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
            if near_spec.era_unlock() <= era && world.rng().random::<f32>() < 0.35 {
                world.people_mut()[i].set_specialty(Some(near_spec.name().to_string()));
                let name = world.people()[i].name.clone();
                world.event(
                    "specialty",
                    &name,
                    &format!("became a {} (apprenticed near workshop)", near_spec.name()),
                );
                continue;
            }
        }

        if world.rng().random::<f32>() > 0.06 {
            continue;
        }
        let candidates = candidate_specialties(era, curiosity, aggression, social, has_writing);
        if candidates.is_empty() {
            continue;
        }
        let pick = candidates[world.rng().random_range(0..candidates.len())];
        world.people_mut()[i].set_specialty(Some(pick.name().to_string()));
        let name = world.people()[i].name.clone();
        world.event("specialty", &name, &format!("became a {}", pick.name()));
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
pub(crate) fn tick_merchant_drift(world: &mut impl World) {
    let anchors: Vec<(f32, f32, String)> = world
        .buildings()
        .filter(|b| {
            let stall = b.decorative && b.kind == BuildingKind::MarketStall;
            (b.is_operational() || stall) && b.market
        })
        .filter_map(|b| {
            let lid = b.owner_lineage.map(String::from)?;
            let (fw, fh) = b.footprint();
            Some((b.x as f32 + fw as f32 / 2.0, b.y as f32 + fh as f32 / 2.0, lid))
        })
        .collect();
    // A village (a settlement of tier 1 or more) has its market square at its
    // centre, so its people can take up trade there even before a stall stands.
    let mut anchors = anchors;
    for (centre, tribe) in world.villages() {
        anchors.push((centre.0 as f32, centre.1 as f32, tribe));
    }
    if anchors.is_empty() {
        return;
    }
    // Farmers are only drawn into trade where the tribe has food to spare: a
    // tribe keeps at least this many farmers, whatever their social pull.
    let mut farmers: HashMap<String, usize> = HashMap::default();
    for org in world
        .people()
        .iter()
        .filter(|org| org.alive && org.specialty() == Some("farmer"))
    {
        *farmers.entry(org.lineage_id.to_string()).or_insert(0) += 1;
    }
    for i in 0..world.people().len() {
        let org = &world.people()[i];
        if !org.alive
            || org.age_stage() != AgeStage::Adult
            || world.travelling_for_work(org.id.as_str())
            || org.traits.social_tendency < MERCHANT_DRIFT_SOCIAL
        {
            continue;
        }
        let drifts = match org.specialty() {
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
        if !near || world.rng().random::<f32>() >= MERCHANT_DRIFT_CHANCE {
            continue;
        }
        let name = world.people()[i].name.clone();
        let previous = world.people()[i].specialty().map(str::to_owned);
        world.people_mut()[i].set_specialty(Some("merchant".to_string()));
        let detail = match previous {
            Some(old) => format!("left {old} work to trade"),
            None => "became a merchant".to_string(),
        };
        world.event("specialty", &name, &format!("{name} {detail} at the market"));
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
        && o.infection() < 0.5
        && o.journey.is_none()
}

/// Parents introduce trades; trusted adults and elders can also mentor.
/// A practical lesson requires meeting in person, once per tutor per round.
pub(crate) fn tick_apprenticeships(world: &mut impl World) {
    use crate::organism::skills;
    let mut teaching = std::collections::HashSet::new();
    let tutors: Vec<_> = world
        .people()
        .iter()
        .enumerate()
        .filter(|(_, o)| {
            o.specialty().is_some()
                && can_study(o)
                && matches!(o.age_stage(), AgeStage::Adult | AgeStage::Elder)
        })
        .map(|(i, _)| i)
        .collect();
    let tick = world.now();
    // Give unplaced learners first choice. Rotate both queues each round so
    // an older sibling cannot permanently monopolize a parent's attention.
    let mut students = [Vec::new(), Vec::new()];
    for (i, teen) in world.people().iter().enumerate() {
        if teen.age_stage() == AgeStage::Teen && can_study(teen) && teen.aspiration != "wanderer" {
            students[usize::from(teen.specialty().is_some())].push(i);
        }
    }
    for queue in &mut students {
        let offset = (tick / 120) as usize % queue.len().max(1);
        queue.rotate_left(offset);
    }
    for i in students.into_iter().flatten() {
        let teen = &world.people()[i];
        let (tx, ty) = (teen.x, teen.y);
        let parent_id = teen.parent_id.clone();
        let father_id = teen.father_id.clone();
        let mut mentor = None;
        let mut best: Option<(f32, usize)> = None;
        let continuing = teen.specialty().is_some();
        if continuing && teen.specialty().and_then(apprentice_skill).is_none() {
            continue;
        }
        for &j in &tutors {
            let k = &world.people()[j];
            let distance = (k.x - tx).abs() + (k.y - ty).abs();
            if distance > APPRENTICE_REACH || (continuing && distance > 4.) {
                continue;
            }
            let is_parent = k.id == parent_id || father_id.as_deref() == Some(k.id.as_str());
            if !is_parent && (distance > 4. || k.lineage_id != teen.lineage_id) {
                continue;
            }
            if (teaching.contains(&j) && (continuing || !is_parent))
                || (continuing && k.specialty() != teen.specialty())
                || teen.org_trust.get(k.id.as_str()).is_some_and(|&v| v < -0.2)
            {
                continue;
            }
            let craft = k.specialty().and_then(apprentice_skill);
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
        let tutor = &world.people()[j];
        let close = (tutor.x - tx).abs() + (tutor.y - ty).abs() <= 4.;
        if let Some(skill) = tutor.specialty().and_then(apprentice_skill).filter(|&skill| {
            close && !teaching.contains(&j) && tutor.skills.level(skill) > teen.skills.level(skill) + 0.05
        }) {
            teaching.insert(j);
            let before = teen.skills.level(skill);
            let gain = skills::watching_gain(
                before,
                world.people()[j].skills.level(skill),
                skills::aptitude(
                    teen.age_stage(),
                    teen.traits.memory_strength,
                    teen.traits.curiosity,
                ),
            );
            let tutor_id = tutor.id.to_string();
            world.people_mut()[i].skills.set(skill, before + gain);
            let trust = world.people_mut()[i].org_trust.entry(tutor_id).or_default();
            *trust = (*trust + 0.02).min(1.);
            world.people_mut()[j].think("passing on my trade", tick);
            world.life_mut().lessons_watched += 1;
        }
        if continuing {
            continue;
        }
        let trade = world.people()[j]
            .specialty()
            .map(str::to_owned)
            .unwrap_or_default();
        let parent_name = world.people()[j].name.clone();
        let parent_id = world.people()[j].id;
        let name = world.people()[i].name.clone();
        world.people_mut()[i].set_specialty(Some(trade.clone()));
        world.people_mut()[i].log_life_rel(
            tick,
            "apprenticeship",
            format!("apprenticed to {parent_name} and took up their trade as a {trade}"),
            Some(parent_id.to_string()),
            Some(parent_name.clone()),
        );
        world.event(
            "specialty",
            &name,
            &format!("{name} apprenticed to {parent_name} as a {trade}"),
        );
    }
}

/// Assign a long-term life aspiration when an org reaches adulthood.
/// Once set, persists for the rest of the org's life — drives behaviour
/// via specialty + Q-reward biases downstream.
pub(crate) fn tick_aspirations(world: &mut impl World) {
    let now = world.now();
    for i in 0..world.people().len() {
        let o = &world.people()[i];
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
        } else if t.resilience > 0.65 && o.literacy() > 0.30 && t.aggression < 0.35 {
            "healer"
        } else if t.curiosity > 0.55 && t.aggression < 0.30 && t.social_tendency < 0.55 {
            "artist"
        } else if t.resilience > 0.68 {
            "builder"
        } else if o.piety() > 0.4 {
            "devout"
        } else if o.literacy() > 0.35 {
            "sage"
        } else {
            "provider"
        };
        let o_mut = &mut world.people_mut()[i];
        o_mut.aspiration = pick.to_string();
        let nm = o_mut.name.clone();
        let aspiration_msg = format!("set their heart on becoming a {}", pick);
        o_mut.log_life(now, "aspiration", aspiration_msg.clone());
        world.event("aspiration", &nm, &aspiration_msg);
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

pub(crate) fn tick_education(world: &mut impl World) {
    use crate::organism::skills::Skill;
    use crate::sim::cosmos::DAY_LENGTH;
    let day = world.now() % DAY_LENGTH;
    let class_time = (DAY_LENGTH / 10..DAY_LENGTH * 6 / 10).contains(&day);
    let mut campuses = std::collections::BTreeMap::new();
    if class_time {
        for b in world.buildings() {
            if !matches!(b.kind, BuildingKind::School | BuildingKind::University)
                || !b.is_operational()
                || b.damage >= 0.5
            {
                continue;
            }
            let Some(owner) = b.owner_lineage else { continue };
            let (w, h) = b.footprint();
            let (x, y) = (b.x + i32::from(w) / 2, b.y + i32::from(h) / 2);
            let staffed = world.people().iter().any(|o| {
                o.alive
                    && o.lineage_id == owner
                    && o.infection() < 0.4
                    && o.age_stage().can_teach()
                    && matches!(o.specialty(), Some("teacher" | "scholar" | "professor"))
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
        for o in world.people().iter() {
            // Basic readers can teach letters even before advanced readers
            // graduate. No lesson can take a pupil past the tutor's level.
            if o.literacy() >= 0.35
                && o.age_stage().can_teach()
                && can_study(o)
                && o.water_ticks == 0
                && o.infection() < 0.4
                && campuses
                    .get(&o.lineage_id)
                    .is_some_and(|sites| sites.iter().any(|s| s.2 == BuildingKind::School))
            {
                readers.add(o.lineage_id, (o.x, o.y), o.literacy());
            }
        }
    }
    let tick = world.now();
    let mut graduates: Vec<(String, String)> = Vec::new();

    for i in 0..world.people().len() {
        let era = world.known_era(&world.people()[i].lineage_id);
        let org = &mut world.people_mut()[i];
        if !org.alive {
            continue;
        }
        let mut school = None;
        let mut university = None;
        if org.infection() < 0.4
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
            && org.literacy() >= 0.7
            && org.age_stage() == AgeStage::Adult
            && org.degrees().len() < 3;
        if school.is_some() && !studying && org.age_stage() != AgeStage::Infant {
            org.attend_school(300);
            org.practise_reading(if school == Some(true) { 0.09 } else { 0.05 }, 1.0);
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
            && org.literacy() < 0.5
            && org.age_stage() != AgeStage::Infant
            && can_study(org)
            && org.infection() < 0.4
            && org.water_ticks == 0
            && readers
                .take_lesson(org.lineage_id, (org.x, org.y), org.literacy())
                .is_some_and(|tutor| {
                    let learned = (org.literacy() + 0.035).min(tutor).min(0.5);
                    org.set_literacy(learned);
                    true
                })
        {
            org.think("practicing reading with a neighbor", tick);
        } else if org.discoveries().has(Hot::Language) || org.discoveries().has(Hot::Writing) {
            let cap = if org.discoveries().has(Hot::Writing) {
                0.6
            } else {
                0.35
            };
            if org.literacy() < cap {
                org.practise_reading(0.004, cap);
            }
        }
        if studying {
            org.study(if university == Some(true) { 300 } else { 150 });
            if org.university_ticks() >= 1800 {
                org.graduate();
                let era = era.unwrap_or(Era::Stone);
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
        world.event("graduated", &name, &format!("earned a degree in {}", deg));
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
    opts.retain(|&d| !org.degrees().iter().any(|earned| earned == d));
    let preferred = preferred_subject(org.specialty().unwrap_or(&org.aspiration));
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
#[path = "callings_education_tests.rs"]
mod education_tests;

#[cfg(test)]
#[path = "callings_apprentice_tests.rs"]
mod apprentice_tests;
