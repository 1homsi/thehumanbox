//! Short shifts at a working local business for people between jobs.
//! A trainee learns only after reaching the shop and spending time there.

use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::organism::mind::{Intent, Purpose};
use crate::organism::skills::Skill;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::people::daily_work::accepts_work_site;
use crate::sim::people::ports::*;
use crate::sim::people::skills::learn_from_work;
use crate::sim::people::wander::is_good_land_target;
use crate::sim::people::working_day::barred_from_work;

use BuildingKind as Kind;

mod long_ages;

#[derive(Debug, Clone, Copy)]
pub struct Shift {
    site: u32,
    site_radius: i32,
    skill: Skill,
    task: &'static str,
    started: Option<u64>,
}

fn future_opening(age: &str, kind: Kind) -> Option<(Skill, &'static str)> {
    use Kind::*;
    use Skill::{Building, Crafting, Farming, Healing, Quarrying};
    Some(match (age, kind) {
        ("Relay Stations", SatelliteDish | RadioTower | Workshop) => (Building, "aligning a relay antenna"),
        ("Orbital Surveys", Observatory | Spaceport) => (Crafting, "stitching orbital photos into a map"),
        ("Cloud Cities", Datacenter | OfficeTower) => (Building, "tracing a fault in the city's fiber lines"),
        ("Machine Learning", AiCore | Datacenter) => (Crafting, "labeling examples the model misread"),
        ("Quantum Sensors", ResearchLab | Workshop) => (Crafting, "calibrating a gravity sensor"),
        ("Quantum Relays", SatelliteDish | Datacenter) => (Building, "aligning the relay's optical link"),
        ("Solar Farms", SolarArray | PowerPlant) => (Building, "testing a solar inverter"),
        ("Light Sails", Spaceport | Factory) => (Crafting, "checking sail seams for pinholes"),
        ("Plasma Works", FusionPlant | PowerPlant) => (Building, "inspecting plasma chamber cooling lines"),
        ("Fusion Transit", Maglev | Hyperloop | Workshop) => (Crafting, "testing a train's magnetic brakes"),
        ("Gene Clinics", Hospital | Hospital2 | Clinic) => {
            (Healing, "reviewing a family's screening results")
        }
        ("Living Materials", Biodome | Greenhouse) => (Farming, "tending fungal panels as they grow"),
        ("Sky Docks", OrbitalLift | Spaceport) => (Building, "checking the dock's mooring clamps"),
        ("Ring Habitats", Workshop | Factory) => (Building, "pressure testing a ring bulkhead"),
        ("Ice Mines", Mine | Quarry | Cryolab) => (Quarrying, "reading fracture lines in ice cores"),
        ("Moon Gardens", Greenhouse | Biodome | Granary) => (Farming, "selecting seeds for low gravity beds"),
        ("Dust Shelters", Workshop | Factory) => (Building, "sealing dust leaks around an airlock"),
        ("Terraforming", Biodome | Greenhouse | ResearchLab) => (Farming, "testing soil for pioneer grasses"),
        ("Prosthetics", Clinic | Hospital | Hospital2) => (Healing, "fitting a prosthetic knee"),
        ("Augmented Cities", Workshop | Datacenter) => (Building, "aligning street beacons with crossings"),
        ("Brain Interfaces", NeuralHub | Hospital | Hospital2) => {
            (Healing, "helping a patient steer a cursor")
        }
        ("Shared Memory", NeuralHub | Datacenter) => (Crafting, "matching shared memories to their sources"),
        ("Synthetic Bodies", NanoFab | Factory) => (Crafting, "tuning the grip of a synthetic hand"),
        ("Mind Archives", Cryolab | Datacenter) => (Crafting, "testing a mind archive for missing memories"),
        ("Generation Ships", Spaceport | Biodome | Granary) => {
            (Farming, "planning crop rotations for a long voyage")
        }
        ("Star Colonies", Spaceport | Workshop) => (Building, "checking a colony's prefab foundations"),
        ("Autonomous Labs", ResearchLab | AiCore | Workshop) => {
            (Crafting, "calibrating a lab robot's pipette")
        }
        ("Collective Minds", NeuralHub | Hospital | Hospital2) => {
            (Healing, "guiding a patient out of a group link")
        }
        ("Star Routes", Observatory | Spaceport) => (Crafting, "plotting a course by pulsar signals"),
        ("Galactic Councils", CityHall | University | Library) => {
            (Crafting, "translating a treaty between star systems")
        }
        ("Sun Collectors", SolarArray | PowerPlant) => (Building, "checking collector mirror supports"),
        ("Swarm Habitats", Megastructure | Biodome | Greenhouse) => {
            (Farming, "balancing crop cycles across the swarm")
        }
        ("Stellar Engines", Megastructure | Factory) => (Building, "bracing a stellar thrust mirror"),
        ("Star Lifting", FusionPlant | Workshop) => (Crafting, "winding coils for a stellar siphon"),
        ("Galaxy Grids", Substation | PowerPlant) => {
            (Building, "testing isolation switches between star grids")
        }
        ("Deep Time", Observatory | University) => (Crafting, "dating ancient stars by their cooling curves"),
        ("Star Nurseries", Observatory | ResearchLab) => {
            (Crafting, "mapping newborn stars through infrared filters")
        }
        ("Element Forges", FusionPlant | Forge | Factory) => {
            (Crafting, "testing a forge sample for trace metals")
        }
        ("Dust Harvesters", Refinery | Mine | Factory) => {
            (Quarrying, "grading mineral grains from nebular dust")
        }
        ("Cloud Habitats", Megastructure | Workshop) => (Building, "testing a habitat's gas ballast valves"),
        _ => return None,
    })
}

fn opening(b: &Building, era: Era) -> Option<(Skill, &'static str)> {
    use Kind::*;
    if era < b.opens {
        return None;
    }
    Some(match b.kind {
        Granary | Mill if era == Era::Bloom => (Skill::Farming, "grafting a rooftop orchard"),
        Workshop | Datacenter if era == Era::Confluence => (Skill::Building, "tuning a bridge to its twin"),
        Observatory | Spaceport | Workshop if era == Era::Starweave => {
            (Skill::Crafting, "spinning light into thread")
        }
        Granary => (Skill::Farming, "sorting the harvest"),
        Forge => (Skill::Crafting, "forging hinges"),
        Workshop if era < Era::Industrial => (Skill::Building, "carving joints for a door"),
        Workshop => (Skill::Crafting, "mending a motor"),
        Market => (Skill::Farming, "sorting produce for the market"),
        Library | School => (Skill::Crafting, "practice writing in the ledger"),
        Mill | Windmill | Watermill => (Skill::Farming, "grinding grain"),
        University | Observatory => (Skill::Crafting, "studying the night sky charts"),
        Factory => (Skill::Crafting, "fitting gears"),
        PowerPlant => (Skill::Building, "checking the power lines"),
        Hospital | Clinic => (Skill::Healing, "preparing bandages"),
        Airport => (Skill::Crafting, "checking the flight schedule"),
        Datacenter => (Skill::Crafting, "checking network traffic"),
        Spaceport => (Skill::Crafting, "studying an orbital chart"),
        _ => return None,
    })
}

pub(crate) fn practice_trade(world: &mut impl World, idx: usize, spatial: &impl Nearby) {
    let now = world.now();
    let every = world.turn_every();
    let o = &world.people()[idx];
    let here = (o.x as i32, o.y as i32);
    let safe = o.alive
        && o.energy > 0.5
        && o.hydration > 0.5
        && o.fear_level < 0.4
        && o.health > 0.55
        && o.water_ticks == 0
        && o.journey.is_none()
        && o.mounted_vehicle().is_none()
        && world.weather_kind() < 2
        && !world.is_night();
    if let Some(mut shift) = o.shift {
        let Some(intent) = o
            .intent
            .filter(|i| i.purpose == Purpose::Work && i.stays && i.thought == shift.task)
        else {
            world.people_mut()[idx].shift = None;
            return;
        };
        let reached = here == intent.target;
        if !safe
            || !accepts_work_site(world, idx, intent.target)
            || now >= intent.until
            || (reached
                && !world.any_near(here.0, here.1, shift.site_radius, |b| {
                    b.id == shift.site
                        && b.owner_lineage == Some(o.lineage_id)
                        && b.is_operational()
                        && b.damage < 0.5
                }))
        {
            let me = &mut world.people_mut()[idx];
            me.shift = None;
            me.intent = None;
            return;
        }
        if !reached {
            if shift.started.is_some() {
                world.people_mut()[idx].shift.as_mut().unwrap().started = None;
            }
            return;
        }
        let me = &mut world.people_mut()[idx];
        let since = *shift.started.get_or_insert(now + 1 - every);
        if now - since < 10 {
            me.shift = Some(shift);
            me.think(shift.task, now);
            return;
        }
        let nearby = spatial.query(here.0, here.1, 6);
        learn_from_work(world, idx, shift.skill, true, &nearby);
        let me = &mut world.people_mut()[idx];
        me.skills.note_spot(shift.skill, here, true);
        me.boredom = (me.boredom - 0.15).max(0.0);
        me.shift = None;
        me.intent = None;
        me.think("finished a shift", now);
        let (tribe, in_need) = (me.lineage_id, me.seeks_work() && me.wealth() < 4);
        if in_need && world.in_recession(&tribe) && world.pay_for_training(tribe) {
            let me = &mut world.people_mut()[idx];
            me.earn(1);
            me.think("earned my training pay", now);
        }
        return;
    }
    // One staggered opening per day, with no full map scans.
    let starting = if crate::sim::beat::racing() {
        world.on_minute(DAY_LENGTH, 90 + (idx as u64 + 30) % 60)
    } else {
        (90..150).contains(&(now % DAY_LENGTH)) && world.on_minute(60, idx as u64)
    };
    if !starting
        || !safe
        || o.energy < 0.65
        || o.hydration < 0.65
        || o.sleep_debt > 0.35
        || o.work.is_some()
        || o.intent.is_some()
        || o.wander_target.is_some()
        || world.on_construction(o.id)
        || o.routine.is_some_and(|r| r.workshop.is_some())
        || !matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
        || barred_from_work(world, o)
    {
        return;
    }
    let era = world.era(o.lineage_id.as_str());
    let city = world.city_age(o.lineage_id, era);
    if era < Era::Bronze && city != Some("Granaries") {
        return;
    }
    let lesson = city.and_then(long_ages::lesson);
    let mut best = None;
    world.any_near(here.0, here.1, 16, |b| {
        if b.owner_lineage != Some(o.lineage_id) || !b.is_operational() || b.damage >= 0.5 {
            return false;
        }
        let civic = match (city, b.kind) {
            // Seed work needs stored grain. A hut alone cannot sustain
            // apprentices while a settlement is still finding food.
            (Some("Granaries"), Kind::Granary) if b.stock > 0 && o.food() > 0 => {
                Some((Skill::Farming, "drying seed grain for spring"))
            }
            (Some("Guilds"), Kind::Forge | Kind::Workshop) => {
                Some((Skill::Crafting, "making a guild apprentice's first tools"))
            }
            (Some("Universities"), Kind::School | Kind::Library) => {
                Some((Skill::Crafting, "copying a scholar's manuscript"))
            }
            (Some("Sanitation"), Kind::Well | Kind::Workshop) => {
                Some((Skill::Building, "fitting a clean water pump"))
            }
            (Some("Mass Transit"), Kind::Factory | Kind::Workshop) => {
                Some((Skill::Crafting, "fitting tram brakes"))
            }
            (Some("Telemedicine"), Kind::Hospital | Kind::Clinic) => {
                Some((Skill::Healing, "checking on a remote patient"))
            }
            (Some("Earth Observation"), Kind::Datacenter | Kind::School) => {
                Some((Skill::Farming, "mapping dry fields from satellite images"))
            }
            (Some("Mission Control"), Kind::Spaceport | Kind::Datacenter) => {
                Some((Skill::Crafting, "checking a launch countdown"))
            }
            (Some("Commerce"), Kind::Market) => Some((Skill::Crafting, "haggling over cloth")),
            (Some("Public Works"), Kind::Workshop) => Some((Skill::Building, "studying road plans")),
            (Some("Public Works"), Kind::School) => Some((Skill::Building, "studying bridge plans")),
            (Some("Power Grid"), Kind::PowerPlant) => Some((Skill::Building, "checking distribution lines")),
            (Some("Power Grid"), Kind::Factory) => Some((Skill::Crafting, "fitting electric motors")),
            (Some(age), kind) if era >= Era::Space && era >= b.opens => match &lesson {
                Some(l) => l.opening(kind, o.skills.level(l.skill)),
                None => future_opening(age, kind),
            },
            _ => None,
        };
        let Some((skill, task)) = civic.or_else(|| (era >= Era::Bronze).then(|| opening(b, era)).flatten())
        else {
            return false;
        };
        // Early trade and water works use existing market and workshop
        // shifts. Keep food workers on produce and builders on construction.
        let task = match (city, b.kind) {
            (Some("Caravans"), Kind::Market) => "packing produce for the caravan",
            (Some("Caravans"), Kind::Workshop) => "making a wagon axle",
            (Some("Aqueducts"), Kind::Workshop) => "cutting stone for a water channel",
            _ => task,
        };
        if o.skills.dreads(skill) {
            return false;
        }
        let (w, h) = b.footprint();
        let target = (b.x + (idx % usize::from(w.max(1))) as i32, b.y + i32::from(h));
        let distance = chebyshev(here, target);
        if distance > 16
            || !accepts_work_site(world, idx, target)
            || !is_good_land_target(world, target.0, target.1)
        {
            return false;
        }
        // Experienced workers favour familiar skills. Curious novices try unfamiliar trades.
        let level = o.skills.level(skill);
        let interest = level * (1.0 - o.traits.curiosity)
            + (1.0 - level) * o.traits.curiosity
            + o.skills.feeling(skill)
            + super::daily_work::liking(o.id.as_str(), skill) * 0.25;
        // Familiarity can tip a close choice. A long commute still loses,
        // and closed or inaccessible workplaces were filtered out above.
        let familiarity = o
            .skills
            .good_spot(skill)
            .filter(|(spot, _)| *spot == target)
            .map_or(0, |(_, confidence)| 1 + (confidence * 4.0).round() as i32);
        let cost = distance - familiarity - (interest * 8.0) as i32 - if civic.is_some() { 6 } else { 0 };
        let key = (cost, b.id);
        if best.as_ref().is_none_or(|(prev, _, _)| key < *prev) {
            best = Some((
                key,
                target,
                Shift {
                    site: b.id,
                    // The spatial index stores the origin, while workers stand below the footprint.
                    site_radius: if era >= Era::Space && civic.is_some() {
                        i32::from(w.max(h))
                    } else {
                        2
                    },
                    skill,
                    task,
                    started: None,
                },
            ));
        }
        false
    });
    if let Some((_, target, shift)) = best {
        let me = &mut world.people_mut()[idx];
        me.shift = Some(shift);
        me.intent =
            Some(Intent::new(Purpose::Work, here, target, 0, Some(17), shift.task, now).staying(71 + every));
        me.think("walking to my shift", now);
    }
}

#[cfg(test)]
#[path = "practice_tests.rs"]
mod tests;
