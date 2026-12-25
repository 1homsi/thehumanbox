use crate::organism::organism::Organism;
use crate::sim::people::growth::is_pending_birth;
use crate::sim::simulation::Simulation;

#[derive(Default, Debug, Clone)]
pub(crate) struct Living {
    idx: Vec<u32>,
    upto: usize,
}

impl Simulation {
    pub(crate) fn refresh_living(&mut self) {
        let organisms = &self.organisms;
        let living = &mut self.pace.living;
        if living.upto > organisms.len() {
            living.idx.clear();
            living.upto = 0;
        }
        living.idx.retain(|&i| {
            let o = &organisms[i as usize];
            o.alive || is_pending_birth(o)
        });
        for (i, o) in organisms.iter().enumerate().skip(living.upto) {
            if o.alive || is_pending_birth(o) {
                living.idx.push(i as u32);
            }
        }
        living.upto = organisms.len();
    }

    pub(crate) fn forget_living(&mut self) {
        self.pace.living.idx.clear();
        self.pace.living.upto = 0;
    }

    pub(crate) fn living(&self) -> impl Iterator<Item = (usize, &Organism)> + '_ {
        self.pace.living(&self.organisms)
    }
}

impl super::Pace {
    pub(crate) fn living<'a>(
        &'a self,
        organisms: &'a [Organism],
    ) -> impl Iterator<Item = (usize, &'a Organism)> + 'a {
        let n = organisms.len();
        let (idx, from) = if self.living.upto <= n {
            (self.living.idx.as_slice(), self.living.upto)
        } else {
            (&[][..], 0)
        };
        idx.iter()
            .map(|&i| i as usize)
            .chain(from..n)
            .map(move |i| (i, &organisms[i]))
            .filter(|(_, o)| o.alive)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::traits::Traits;

    fn person(id: &str, alive: bool) -> Organism {
        let mut o = Organism::new(
            id,
            "Resident".into(),
            1.0,
            1.0,
            1,
            String::new(),
            "clan",
            5000,
            Traits::default(),
        );
        o.alive = alive;
        o
    }

    fn unborn(id: &str, mother: &str) -> Organism {
        let mut o = person(id, false);
        o.age = 0;
        o.parent_id = mother.to_string();
        o.father_id = Some("father".to_string());
        o
    }

    fn ids(sim: &Simulation) -> Vec<String> {
        sim.living().map(|(_, o)| o.id.to_string()).collect()
    }

    fn sim_with(people: Vec<Organism>) -> Simulation {
        let mut sim = Simulation::new(7);
        sim.organisms = people;
        sim
    }

    #[test]
    fn lists_the_living_in_population_order_before_and_after_a_refresh() {
        let mut sim = sim_with(vec![person("a", true), person("b", false), person("c", true)]);
        assert_eq!(ids(&sim), ["a", "c"]);
        sim.refresh_living();
        assert_eq!(ids(&sim), ["a", "c"]);
    }

    #[test]
    fn deaths_and_births_after_a_refresh_are_seen() {
        let mut sim = sim_with(vec![person("a", true), person("b", true), unborn("u", "a")]);
        sim.refresh_living();
        sim.organisms[0].alive = false;
        sim.organisms[2].alive = true;
        sim.organisms.push(person("d", true));
        assert_eq!(ids(&sim), ["b", "u", "d"]);
        sim.refresh_living();
        assert_eq!(ids(&sim), ["b", "u", "d"]);
    }

    #[test]
    fn a_shrunk_population_falls_back_to_a_full_scan() {
        let mut sim = sim_with(vec![person("a", true), person("b", true), person("c", true)]);
        sim.refresh_living();
        sim.organisms.truncate(1);
        assert_eq!(ids(&sim), ["a"]);
        sim.organisms[0].alive = false;
        sim.organisms.push(person("e", true));
        sim.forget_living();
        assert_eq!(ids(&sim), ["e"]);
    }
}
