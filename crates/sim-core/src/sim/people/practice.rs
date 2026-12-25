//! Short shifts at a working local business for people between jobs.
//! A trainee learns only after reaching the shop and spending time there.
use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::organism::mind::{Intent, Purpose};
use crate::organism::skills::Skill;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::settlements::buildings::BuildingKind as Kind;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::tribes::eras::Era;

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

fn opening(kind: Kind, era: Era) -> Option<(Skill, &'static str)> {
    use Kind::*;
    if era < kind.era_unlock() {
        return None;
    }
    Some(match kind {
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

impl Simulation {
    pub(crate) fn practice_trade(&mut self, idx: usize, spatial: &SpatialIndex) {
        let now = self.tick_count;
        let every = self.turn_every();
        let o = &self.organisms[idx];
        let here = (o.x as i32, o.y as i32);
        let safe = o.alive
            && o.energy > 0.5
            && o.hydration > 0.5
            && o.fear_level < 0.4
            && o.health > 0.55
            && o.water_ticks == 0
            && o.journey.is_none()
            && o.mounted_vehicle.is_none()
            && self.nature.weather.kind < 2
            && !self.is_night();
        if let Some(mut shift) = o.shift {
            let Some(intent) = o
                .intent
                .filter(|i| i.purpose == Purpose::Work && i.stays && i.thought == shift.task)
            else {
                self.organisms[idx].shift = None;
                return;
            };
            let reached = here == intent.target;
            if !safe
                || !self.accepts_work_site(idx, intent.target)
                || now >= intent.until
                || (reached
                    && !self
                        .settlements
                        .buildings
                        .any_near(here.0, here.1, shift.site_radius, |b| {
                            b.id == shift.site
                                && b.owner_lineage == Some(o.lineage_id)
                                && b.is_operational()
                                && b.damage < 0.5
                        }))
            {
                let me = &mut self.organisms[idx];
                me.shift = None;
                me.intent = None;
                return;
            }
            if !reached {
                if shift.started.is_some() {
                    self.organisms[idx].shift.as_mut().unwrap().started = None;
                }
                return;
            }
            let me = &mut self.organisms[idx];
            let since = *shift.started.get_or_insert(now + 1 - every);
            if now - since < 10 {
                me.shift = Some(shift);
                me.think(shift.task, now);
                return;
            }
            let nearby = spatial.query(here.0, here.1, 6);
            self.learn_from_work(idx, shift.skill, true, &nearby);
            let me = &mut self.organisms[idx];
            me.skills.note_spot(shift.skill, here, true);
            me.boredom = (me.boredom - 0.15).max(0.0);
            me.shift = None;
            me.intent = None;
            me.think("finished a shift", now);
            let id = me.lineage_id.as_str();
            if crate::sim::economy::livelihoods::seeking(me)
                && me.wealth < 4
                && self.economy.labor.get(id).is_some_and(|m| m.recession)
            {
                if let Some(g) = self.tribes.governments.get_mut(id).filter(|g| {
                    g.treasury > 5 && g.has_law(crate::sim::tribes::government::LawKind::Education)
                }) {
                    g.treasury -= 1;
                    me.wealth += 1;
                    me.think("earned my training pay", now);
                }
            }
            return;
        }
        // One staggered opening per day, with no full map scans.
        let starting = if crate::sim::beat::racing() {
            self.on_minute(DAY_LENGTH, 90 + (idx as u64 + 30) % 60)
        } else {
            (90..150).contains(&(now % DAY_LENGTH)) && self.on_minute(60, idx as u64)
        };
        if !starting
            || !safe
            || o.energy < 0.65
            || o.hydration < 0.65
            || o.sleep_debt > 0.35
            || o.work.is_some()
            || o.intent.is_some()
            || o.wander_target.is_some()
            || self.settlements.construction_shift.contains_key(&o.id)
            || o.routine.is_some_and(|r| r.workshop.is_some())
            || !matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
            || self.barred_from_work(o)
        {
            return;
        }
        let era = self.era(o.lineage_id.as_str());
        let city = self
            .tribes
            .historical_eras
            .get(&o.lineage_id)
            .and_then(|p| p.current(era))
            .map(|a| a.name);
        if era < Era::Bronze && city != Some("Granaries") {
            return;
        }
        let lesson = city.and_then(long_ages::lesson);
        let mut best = None;
        self.settlements.buildings.any_near(here.0, here.1, 16, |b| {
            if b.owner_lineage != Some(o.lineage_id) || !b.is_operational() || b.damage >= 0.5 {
                return false;
            }
            let civic = match (city, b.kind) {
                // Seed work needs stored grain. A hut alone cannot sustain
                // apprentices while a settlement is still finding food.
                (Some("Granaries"), Kind::Granary) if b.stock > 0 && o.inv_food > 0 => {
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
                (Some("Power Grid"), Kind::PowerPlant) => {
                    Some((Skill::Building, "checking distribution lines"))
                }
                (Some("Power Grid"), Kind::Factory) => Some((Skill::Crafting, "fitting electric motors")),
                (Some(age), kind) if era >= Era::Space && era >= kind.era_unlock() => match &lesson {
                    Some(l) => l.opening(kind, o.skills.level(l.skill)),
                    None => future_opening(age, kind),
                },
                _ => None,
            };
            let Some((skill, task)) =
                civic.or_else(|| (era >= Era::Bronze).then(|| opening(b.kind, era)).flatten())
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
            let (w, h) = b.kind.footprint();
            let target = (b.x + (idx % usize::from(w.max(1))) as i32, b.y + i32::from(h));
            let distance = chebyshev(here, target);
            if distance > 16
                || !self.accepts_work_site(idx, target)
                || !self.is_good_land_target(target.0, target.1)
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
            let me = &mut self.organisms[idx];
            me.shift = Some(shift);
            me.intent = Some(
                Intent::new(Purpose::Work, here, target, 0, Some(17), shift.task, now).staying(71 + every),
            );
            me.think("walking to my shift", now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::buildings::Building;
    use crate::world::tiles::Tile;
    pub(crate) fn factory_world() -> Simulation {
        let mut s = Simulation::new(71);
        for x in 95..120 {
            for y in 95..120 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        s.settlements.buildings.clear();
        let o = &mut s.organisms[0];
        o.x = 100.;
        o.y = 100.;
        o.energy = 0.9;
        o.hydration = 0.9;
        o.health = 1.;
        o.age = 1800;
        o.max_age = 4000;
        o.wander_target = None;
        o.intent = None;
        o.work = None;
        o.fear_level = 0.;
        o.sleep_debt = 0.;
        let owner = o.lineage_id;
        o.home_x = 100.;
        o.home_y = 100.;
        o.specialty = None;
        s.nature.weather.kind = 0;
        s.tribes.lineage_eras.insert(owner, Era::Industrial);
        let mut b = Building::new(91, Kind::Factory, 108, 100, Some(owner.to_string()), 0);
        b.condition = 1.;
        s.settlements.buildings.push(b);
        s
    }
    #[test]
    fn each_space_age_has_distinct_work_at_an_unlocked_site() {
        use Kind::*;
        let mut s = factory_world();
        let owner = s.organisms[0].lineage_id;
        let progress = s.tribes.historical_eras.entry(owner).or_default();
        let mut tasks = std::collections::HashSet::new();
        for (base, first, second) in [
            (Era::Space, Workshop, Spaceport),
            (Era::Digital, Datacenter, AiCore),
            (Era::Quantum, ResearchLab, Datacenter),
            (Era::Solar, SolarArray, Factory),
            (Era::Fusion, FusionPlant, Maglev),
            (Era::Genetic, Clinic, Biodome),
            (Era::Orbital, OrbitalLift, Workshop),
            (Era::Lunar, Mine, Greenhouse),
            (Era::Martian, Factory, Biodome),
            (Era::Cyber, Hospital, Workshop),
            (Era::Neural, NeuralHub, Datacenter),
            (Era::Posthuman, NanoFab, Cryolab),
            (Era::Interstellar, Granary, Spaceport),
            (Era::Singularity, ResearchLab, NeuralHub),
            (Era::Galactic, Observatory, CityHall),
            (Era::Dyson, SolarArray, Biodome),
            (Era::Kardashev2, Megastructure, FusionPlant),
            (Era::Kardashev3, Substation, University),
            (Era::Stellar, Observatory, Forge),
            (Era::Nebular, Refinery, Megastructure),
        ] {
            for (index, site) in [(1, first), (2, second)] {
                progress.index = index;
                let age = progress.current(base).unwrap();
                assert!(site.era_unlock() <= base);
                let (_, task) = future_opening(age.name, site).expect(age.name);
                assert!(tasks.insert(task), "duplicate activity for {}", age.name);
                assert!(future_opening(age.name, Hut).is_none());
            }
        }
        assert_eq!(tasks.len(), 40);
    }

    #[test]
    fn dust_harvesters_practise_quarrying_only_after_a_full_factory_shift() {
        let mut s = factory_world();
        let owner = s.organisms[0].lineage_id;
        s.tribes.lineage_eras.insert(owner, Era::Nebular);
        s.tribes.historical_eras.entry(owner).or_default().index = 1;
        s.tick_count = 120;
        let before = s.organisms[0].skills.level(Skill::Quarrying);
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        let goal = s.organisms[0].intent.unwrap().target;
        s.organisms[0].x = goal.0 as f32;
        s.organisms[0].y = goal.1 as f32;
        let local = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &local);
        assert_eq!(s.organisms[0].thought, "grading mineral grains from nebular dust");
        assert_eq!(s.organisms[0].skills.level(Skill::Quarrying), before);
        s.tick_count += 10;
        s.practice_trade(0, &local);
        assert!(s.organisms[0].skills.level(Skill::Quarrying) > before);
        assert_eq!(s.organisms[0].skills.good_spot(Skill::Quarrying).unwrap().0, goal);
    }

    #[test]
    fn a_worker_reaches_a_real_shift_during_regular_ticks() {
        let mut s = factory_world();
        s.tick_count = 119;
        let before = s.organisms[0].skills.level(Skill::Crafting);
        let mut arrived = false;
        for _ in 0..44 {
            s.tick();
            let o = &s.organisms[0];
            if o.shift.is_some_and(|shift| shift.started.is_some()) {
                arrived = true;
            }
            if o.skills.level(Skill::Crafting) > before && arrived {
                break;
            }
        }
        let o = &s.organisms[0];
        eprintln!(
            "tick {} at ({},{}) thought {} skill {}->{} arrived {}",
            s.tick_count,
            o.x,
            o.y,
            o.thought,
            before,
            o.skills.level(Skill::Crafting),
            arrived
        );
        assert!(arrived && o.skills.level(Skill::Crafting) > before);
    }
    #[test]
    fn recession_training_pays_only_after_work() {
        use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
        let mut s = factory_world();
        s.tick_count = 120;
        let id = s.organisms[0].lineage_id.to_string();
        s.organisms[0].wealth = 0;
        s.organisms[0].aspiration.clear();
        s.organisms[0].sickness.set_infection(0.);
        let mut g = Government::new(id.clone(), GovernmentKind::Republic, 1);
        g.laws.push(Law {
            kind: LawKind::Education,
            enacted_tick: 1,
        });
        g.treasury = 6;
        s.tribes.governments.insert(id.clone(), g);
        s.economy.labor.entry(id.clone()).or_default().recession = true;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        let goal = s.organisms[0].intent.unwrap().target;
        s.organisms[0].x = goal.0 as f32;
        s.organisms[0].y = goal.1 as f32;
        let near = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &near);
        assert_eq!(s.organisms[0].wealth, 0);
        s.tick_count += 10;
        s.practice_trade(0, &near);
        assert_eq!(s.organisms[0].wealth, 1);
        assert_eq!(s.tribes.governments[&id].treasury, 5);
    }
    #[test]
    fn workers_remember_a_shop_and_teach_nearby_apprentices() {
        let mut s = factory_world();
        s.tick_count = 120;
        let owner = s.organisms[0].lineage_id;
        s.organisms[0].skills.set(Skill::Crafting, 0.8);
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        let goal = s.organisms[0].intent.unwrap().target;
        for (i, o) in s.organisms.iter_mut().take(3).enumerate() {
            o.lineage_id = owner;
            o.x = goal.0 as f32 + if i == 2 { 12. } else { i as f32 };
            o.y = goal.1 as f32;
            if i > 0 {
                o.age = 1800;
                o.max_age = 4000;
                o.skills.set(Skill::Crafting, 0.);
            }
        }
        let local = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &local);
        assert_eq!(s.organisms[1].skills.level(Skill::Crafting), 0.);
        s.tick_count += 10;
        s.practice_trade(0, &local);
        assert!(s.organisms[0].skills.level(Skill::Crafting) > 0.8);
        assert!(s.organisms[0].skills.feeling(Skill::Crafting) > 0.);
        let learned = s.organisms[1].skills.level(Skill::Crafting);
        assert!(learned > 0.);
        assert_eq!(s.organisms[2].skills.level(Skill::Crafting), 0.);
        let mut s = Simulation::from_save(71, s.to_save_state());
        assert_eq!(s.organisms[1].skills.level(Skill::Crafting), learned);
        assert_eq!(s.organisms[0].skills.good_spot(Skill::Crafting).unwrap().0, goal);
        // The alternative is one tile closer, so only the saved experience
        // makes the old shop win. Damage must override that preference.
        let mut other = Building::new(90, Kind::Factory, 99, 100, Some(owner.to_string()), 0);
        other.condition = 1.;
        s.settlements.buildings.push(other);
        s.tick_count = 720;
        s.organisms[0].x = 103.;
        s.organisms[0].y = 104.;
        let local = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &local);
        assert_eq!(s.organisms[0].shift.unwrap().site, 91);
        s.organisms[0].shift = None;
        s.organisms[0].intent = None;
        s.settlements.buildings[0].damage = 1.;
        s.practice_trade(0, &local);
        assert_eq!(s.organisms[0].shift.unwrap().site, 90);
    }

    #[test]
    fn a_new_warning_interrupts_training_before_any_credit() {
        let mut s = factory_world();
        s.tick_count = 120;
        let spatial = SpatialIndex::build(&s.organisms, 10);
        s.practice_trade(0, &spatial);
        let goal = s.organisms[0].intent.unwrap().target;
        let before = s.organisms[0].skills.level(Skill::Crafting);
        s.organisms[0].danger_memory.insert(goal, 0.9);
        s.practice_trade(0, &spatial);
        assert!(s.organisms[0].shift.is_none());
        assert!(s.organisms[0].intent.is_none());
        s.tick_count += DAY_LENGTH;
        s.practice_trade(0, &spatial);
        assert!(s.organisms[0].shift.is_none());
        assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
    }

    #[test]
    fn a_shift_requires_an_open_site_and_time_on_the_job() {
        let mut s = factory_world();
        let before = s.organisms[0].skills.level(Skill::Crafting);
        s.tick_count = 120;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        let goal = s.organisms[0].intent.unwrap().target;
        assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
        s.organisms[0].x = goal.0 as f32;
        s.organisms[0].y = goal.1 as f32;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        assert_eq!(s.organisms[0].thought, "fitting gears");
        s.tick_count += 10;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        assert!(s.organisms[0].skills.level(Skill::Crafting) > before);
        assert!(s.organisms[0].intent.is_none());
        s.tick_count += 590;
        s.settlements.buildings[0].damage = 1.;
        s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
        assert!(s.organisms[0].intent.is_none());
    }

    #[test]
    fn a_raced_worker_finishes_the_shift_they_walked_to() {
        for stride in [1, 256] {
            let mut s = factory_world();
            s.pace.stride = stride;
            s.pace.turn_dt = s.turn_every();
            s.tick_count = 120;
            let spatial = SpatialIndex::build(&s.organisms, 8);
            s.practice_trade(0, &spatial);
            let target = s.organisms[0].intent.expect("a shift to walk to").target;
            (s.organisms[0].x, s.organisms[0].y) = (target.0 as f32, target.1 as f32);
            for _ in 0..11 {
                s.tick_count += s.turn_every();
                if s.is_night() {
                    s.tick_count += 200;
                }
                assert!(s.organisms[0].intent.is_none_or(|i| s.tick_count < i.until));
                s.practice_trade(0, &spatial);
                if s.organisms[0].shift.is_none() {
                    break;
                }
            }
            assert_eq!(s.organisms[0].thought, "finished a shift", "stride {stride}");
        }
    }

    #[test]
    fn a_child_labour_ban_ends_a_shift_and_a_working_day_already_begun() {
        use crate::sim::people::routine::Group;
        use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};
        for banned in [false, true] {
            let mut s = factory_world();
            s.tick_count = 120;
            s.organisms[0].age = 1200;
            let id = s.organisms[0].lineage_id.to_string();
            s.organisms[0].routine = None;
            s.keep_routine(0);
            assert!(s.organisms[0].routine.is_some_and(|r| r.group == Group::Worker));
            s.practice_trade(0, &SpatialIndex::build(&s.organisms, 10));
            assert!(s.organisms[0].shift.is_some());
            let mut g = Government::new(id.clone(), GovernmentKind::Republic, 1);
            if banned {
                g.laws.push(Law {
                    kind: LawKind::ChildLabour,
                    enacted_tick: 121,
                });
            }
            s.tribes.governments.insert(id, g);
            s.organisms[0].work = Some(crate::sim::people::daily_work::WorkPlan {
                skill: Skill::Woodcutting,
                spot: (101, 100),
                until: 500,
                harvest: false,
                misses: 0,
            });
            s.tick_count = 121;
            s.keep_routine(0);
            let o = &s.organisms[0];
            assert_eq!(o.shift.is_none(), banned);
            assert_eq!(o.intent.is_none(), banned);
            assert_eq!(o.work.is_none(), banned);
            assert_eq!(o.routine.is_some_and(|r| r.group == Group::Child), banned);
        }
    }
}
