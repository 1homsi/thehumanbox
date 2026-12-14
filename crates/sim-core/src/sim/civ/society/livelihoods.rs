//! Local labor markets. Take one snapshot per day, independent of frame rate.
use crate::organism::organism::Organism;
use crate::sim::{age_stage::AgeStage, simulation::Simulation};

#[derive(Default, Clone, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Market {
    pub workers: u32,
    pub seeking: u32,
    pub broke: u32,
}

pub fn seeking(o: &Organism) -> bool {
    o.alive
        && o.age_stage() == AgeStage::Adult
        && o.specialty.is_none()
        && o.aspiration != "wanderer"
        && o.shift.is_none()
        && o.work.is_none()
        && o.health > 0.4
        && o.infection < 0.5
}

pub(super) fn close_day(sim: &mut Simulation) {
    let mut day = std::collections::BTreeMap::<String, Market>::new();
    for o in sim
        .organisms
        .iter()
        .filter(|o| o.alive && o.age_stage() == AgeStage::Adult)
    {
        let jobless = seeking(o);
        if !jobless && o.specialty.is_none() && o.work.is_none() && o.shift.is_none() {
            continue;
        }
        let m = day.entry(o.lineage_id.to_string()).or_default();
        m.workers += 1;
        m.seeking += u32::from(jobless);
        m.broke += u32::from(o.wealth == 0);
    }
    sim.labor = day;
}

#[cfg(test)]
mod tests {
    use super::*;
    pub(super) fn town() -> Simulation {
        let mut s = Simulation::new(42);
        s.organisms.truncate(12);
        for o in &mut s.organisms {
            o.alive = true;
            o.age = 5000;
            o.max_age = 10000;
            o.health = 1.;
            o.infection = 0.;
            o.aspiration = "".into();
            o.specialty = None;
            o.lineage_id = "red".into();
            o.wealth = 0;
        }
        s
    }
    #[test]
    fn workers_exclude_children_retirees_and_voluntary_roamers() {
        let mut s = town();
        s.organisms[0].aspiration = "wanderer".into();
        s.organisms[1].age = 50;
        s.organisms[2].age = 9500;
        s.organisms[3].specialty = Some("builder".into());
        close_day(&mut s);
        assert_eq!(s.labor["red"].workers, 9);
        assert_eq!(s.labor["red"].seeking, 8);
    }
}
