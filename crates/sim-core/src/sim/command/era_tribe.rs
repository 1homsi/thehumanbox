use super::Simulation;
use crate::sim::nature::world_events::push_event;
use crate::sim::tribes::eras::{Era, LADDER};

impl Simulation {
    /// A tribe founded already knowing the discoveries of an age: a family settles where you click, and its
    /// people hold every discovery the ages up to the named one require. False for an unknown age, or when
    /// there is no room for a family.
    pub(super) fn cmd_era_tribe(&mut self, x: f32, y: f32, era: String) -> bool {
        let Some(era) = Era::from_name(&era) else {
            return false;
        };
        if !x.is_finite() || !y.is_finite() {
            return false;
        }
        let known: Vec<&'static str> = LADDER
            .iter()
            .copied()
            .take_while(|e| *e <= era)
            .flat_map(|e| e.required_discoveries().iter().copied())
            .collect();
        let before = self.organisms.len();
        if !self.cmd_family(x, y) {
            return false;
        }
        let lineage = self.organisms[before].lineage_id;
        for person in self.organisms[before..]
            .iter_mut()
            .filter(|o| o.lineage_id == lineage)
        {
            for d in &known {
                person.knowledge.discoveries_mut().insert((*d).to_string());
            }
        }
        let living = self.organisms.iter().filter(|o| o.alive).count();
        let limit = self.population_limit();
        let reached = LADDER
            .iter()
            .copied()
            .take_while(|e| *e <= era)
            .filter(|e| living >= e.population_gate(limit))
            .last();
        if let Some(reached) = reached {
            self.tribes.lineage_eras.insert(lineage, reached);
            self.tribes.lineage_era_since.insert(lineage, self.tick_count);
        }
        push_event(
            &mut self.events,
            self.tick_count,
            "life",
            "the world",
            &format!(
                "a tribe of the {} age settles near ({x:.0}, {y:.0}), knowing what that age knew",
                era.name()
            ),
        );
        true
    }
}

#[cfg(test)]
mod tests {
    use crate::sim::simulation::Simulation;
    use crate::sim::tribes::eras::{Era, LADDER};

    #[test]
    fn a_bronze_age_tribe_knows_what_the_stone_and_bronze_ages_knew() {
        let mut sim = Simulation::new(81);
        let before = sim.organisms.len();
        assert!(sim.apply_command_json(r#"{"cmd":"era_tribe","x":100.0,"y":100.0,"era":"bronze"}"#));
        let known: Vec<&str> = LADDER
            .iter()
            .copied()
            .take_while(|e| *e <= Era::Bronze)
            .flat_map(|e| e.required_discoveries().iter().copied())
            .collect();
        assert!(!known.is_empty());
        let newcomers = &sim.organisms[before..];
        assert!(!newcomers.is_empty(), "a family was founded");
        for person in newcomers
            .iter()
            .filter(|o| o.lineage_id == newcomers[0].lineage_id)
        {
            for d in &known {
                assert!(person.knowledge.discoveries().contains(*d), "{d} is known");
            }
        }
    }

    #[test]
    fn a_tribe_founded_in_an_age_starts_in_it_instead_of_climbing_from_the_first() {
        let mut sim = Simulation::new(81);
        let before = sim.organisms.len();
        sim.tick_count = 7_000;
        let living = sim.organisms.iter().filter(|o| o.alive).count();
        assert!(living >= Era::Bronze.population_gate(sim.population_limit()));
        assert!(sim.apply_command_json(r#"{"cmd":"era_tribe","x":100.0,"y":100.0,"era":"bronze"}"#));
        let lineage = sim.organisms[before].lineage_id;
        assert_eq!(sim.tribes.lineage_eras.get(&lineage), Some(&Era::Bronze));
        assert_eq!(sim.tribes.lineage_era_since.get(&lineage), Some(&7_000));
    }

    #[test]
    fn a_tribe_founded_in_an_age_the_world_is_too_small_for_starts_as_far_as_its_people_allow() {
        let mut sim = Simulation::new(81);
        let before = sim.organisms.len();
        let limit = sim.population_limit();
        let living = sim.organisms.iter().filter(|o| o.alive).count();
        assert!(living + 10 < Era::Rebirth.population_gate(limit));
        assert!(sim.apply_command_json(r#"{"cmd":"era_tribe","x":100.0,"y":100.0,"era":"rebirth"}"#));
        let lineage = sim.organisms[before].lineage_id;
        let living = sim.organisms.iter().filter(|o| o.alive).count();
        let era = sim.tribes.lineage_eras[&lineage];
        assert!(era < Era::Rebirth);
        assert!(living >= era.population_gate(limit));
        assert!(era
            .advance()
            .is_some_and(|next| living < next.population_gate(limit)));
    }

    #[test]
    fn an_unknown_age_is_refused_and_nobody_is_added() {
        let mut sim = Simulation::new(82);
        let before = sim.organisms.len();
        assert!(!sim.apply_command_json(r#"{"cmd":"era_tribe","x":100.0,"y":100.0,"era":"jurassic"}"#));
        assert_eq!(sim.organisms.len(), before);
    }
}
