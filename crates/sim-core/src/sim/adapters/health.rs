use crate::organism::organism::{Harm, Organism};
use crate::sim::health::{self, Age, Chance, Healing, News, Patients, Sickness};
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::tribes::eras::Era;
use rand::RngExt;

/// The world as health sees it.
struct World<'a>(&'a mut Simulation);

impl World<'_> {
    fn person(&self, who: usize) -> &Organism {
        &self.0.organisms[who]
    }
}

fn age(era: Era) -> Age {
    match era {
        Era::PreStone | Era::Stone => Age::Early,
        Era::Bronze => Age::Bronze,
        Era::Iron => Age::Iron,
        Era::Classical | Era::Medieval => Age::Classical,
        Era::Renaissance => Age::Renaissance,
        Era::Industrial => Age::Industrial,
        Era::Modern => Age::Modern,
        _ => Age::Information,
    }
}

impl Patients for World<'_> {
    fn count(&self) -> usize {
        self.0.organisms.len()
    }

    fn alive(&self, who: usize) -> bool {
        self.person(who).alive
    }

    fn name(&self, who: usize) -> String {
        self.person(who).name.clone()
    }

    fn tribe(&self, who: usize) -> String {
        self.person(who).lineage_id.to_string()
    }

    fn tribe_name(&self, tribe: &str) -> Option<String> {
        self.0.tribes.lineage_names.get(tribe).cloned()
    }

    fn position(&self, who: usize) -> (f32, f32) {
        (self.person(who).x, self.person(who).y)
    }

    fn contacts(&self, of: &[usize], reach_squared: f32) -> Vec<Vec<usize>> {
        let organisms = &self.0.organisms;
        let spatial = SpatialIndex::build(organisms, 8);
        let reach = libm::ceilf(libm::sqrtf(reach_squared)) as i32;
        of.iter()
            .map(|&who| {
                let (x, y) = self.position(who);
                spatial
                    .ordered_nearby(organisms, x, y, reach)
                    .filter(|&(other, o)| {
                        let (dx, dy) = (x - o.x, y - o.y);
                        other != who && o.alive && dx * dx + dy * dy <= reach_squared
                    })
                    .map(|(other, _)| other)
                    .collect()
            })
            .collect()
    }

    fn protected(&self, who: usize) -> bool {
        let (x, y) = self.position(who);
        self.0.warded(x, y)
    }

    fn sickness(&self, who: usize) -> &Sickness {
        &self.person(who).sickness
    }

    fn sickness_mut(&mut self, who: usize) -> &mut Sickness {
        &mut self.0.organisms[who].sickness
    }

    fn harm(&mut self, who: usize, amount: f32) -> bool {
        let tick = self.0.tick_count;
        let person = &mut self.0.organisms[who];
        person.health -= amount;
        person.last_harm = Some((Harm::Sickness, tick));
        let dying = person.health <= 0.0;
        if dying {
            // Below zero hands the death to the person's own tick, after this tick's rest and healing,
            // and records it as sickness.
            person.health = -1.0;
        }
        dying
    }

    fn dying(&self, who: usize) -> bool {
        self.person(who).health <= 0.0
    }
}

impl Healing for World<'_> {
    fn knows_medicine(&self, who: usize) -> bool {
        self.person(who).knowledge.discoveries().contains("medicine")
    }

    fn age_of(&self, who: usize) -> Age {
        let era = self.0.tribes.lineage_eras.get(&self.person(who).lineage_id);
        era.map_or(Age::Early, |&era| age(era))
    }

    fn newest_age(&self) -> Age {
        let newest = self.0.tribes.lineage_eras.values().copied().max();
        newest.map_or(Age::Early, age)
    }
}

impl Chance for World<'_> {
    fn roll(&mut self) -> f32 {
        self.0.rng.random()
    }

    fn weight(&mut self, total: u32) -> u32 {
        self.0.rng.random_range(0..total)
    }

    fn pick(&mut self, len: usize) -> usize {
        self.0.rng.random_range(0..len)
    }
}

impl News for World<'_> {
    fn event(&mut self, kind: &str, who: &str, what: &str) {
        push_event(&mut self.0.events, self.0.tick_count, kind, who, what);
    }

    fn headline(&mut self, line: String) {
        self.0.add_headline((self.0.tick_count, line));
    }
}

pub(crate) fn tick_disease_introduce(sim: &mut Simulation) {
    let tick = sim.tick_count;
    health::introduce_disease(&mut World(sim), tick);
}

pub(crate) fn tick_disease_spread(sim: &mut Simulation) {
    let tick = sim.tick_count;
    let mut state = std::mem::take(&mut sim.health);
    health::spread_disease(&mut state, &mut World(sim), tick);
    sim.health = state;
}

pub(crate) fn tick_plague_watch(sim: &mut Simulation) {
    health::watch_for_plague(&mut World(sim));
}
