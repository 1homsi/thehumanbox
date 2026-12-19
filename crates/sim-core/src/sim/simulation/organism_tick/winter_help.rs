//! A stranded resident can ask someone beside them for a packed meal.
//! This is a transfer of inventory; normal eating still handles nutrition.
use crate::sim::{agents::lessons::close_kin, simulation::Simulation, spatial::SpatialIndex};

impl Simulation {
    pub(super) fn ask_for_winter_meal(&mut self, idx: usize, spatial: &SpatialIndex, near: &mut Vec<usize>) {
        let guest = &self.organisms[idx];
        if !guest.alive
            || guest.energy <= 0.
            || guest.health <= 0.
            || guest.inv_food > 0
            || guest.water_ticks > 0
            || guest.mounted_vehicle.is_some()
            || guest.tools.get("winter_provisions").copied().unwrap_or_default() > 0
        {
            return;
        }
        spatial.query_into(guest.x as i32, guest.y as i32, 4, near);
        let donor = near
            .iter()
            .copied()
            .filter_map(|i| {
                let o = &self.organisms[i];
                if i == idx
                    || !o.alive
                    || o.inv_food < 3
                    || o.energy < 0.55
                    || o.health < 0.45
                    || o.water_ticks > 0
                    || o.mounted_vehicle.is_some()
                    || !o.age_stage().can_teach()
                    || self.tick_count.saturating_sub(o.last_fed_kin) < 60
                {
                    return None;
                }
                let distance = (o.x - guest.x).abs() + (o.y - guest.y).abs();
                if distance > 2.5 {
                    return None;
                }
                let kin = close_kin(o, guest);
                let friend = o.friends.contains_key(guest.id.as_str());
                if !kin
                    && !friend
                    && (o.lineage_id != guest.lineage_id
                        || o.org_trust.get(guest.id.as_str()).is_some_and(|&v| v <= -0.2))
                {
                    return None;
                }
                Some((!kin, !friend, std::cmp::Reverse(o.inv_food), i))
            })
            .min();
        let Some((_, _, _, i)) = donor else {
            return;
        };
        let giver = &mut self.organisms[i];
        giver.inv_food -= 1;
        giver.last_fed_kin = self.tick_count;
        giver.think("sharing food", self.tick_count);
        let id = giver.id.to_string();
        let guest = &mut self.organisms[idx];
        guest.inv_food = 1;
        guest.think("received food from kin", self.tick_count);
        let trust = guest.org_trust.entry(id).or_default();
        *trust = (*trust + 0.06).min(1.);
        self.history.gifts_total += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn travelers() -> Simulation {
        let mut sim = Simulation::new(91);
        sim.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
        sim.organisms.truncate(3);
        for (i, o) in sim.organisms.iter_mut().enumerate() {
            o.alive = true;
            o.age = 2000;
            o.max_age = 4000;
            o.energy = if i == 0 { 0.15 } else { 0.8 };
            o.health = 1.;
            o.x = 100. + i as f32;
            o.y = 100.;
            o.lineage_id = "river".into();
            o.inv_food = [0, 3, 5][i];
        }
        sim
    }

    #[test]
    fn winter_help_moves_one_meal_without_creating_energy_or_draining_the_giver() {
        let mut s = travelers();
        let spatial = SpatialIndex::build(&s.organisms, 8);
        s.organisms[2].x = 120.;
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[0].energy, 0.15);
        assert_eq!(s.organisms[0].inv_food, 1);
        assert_eq!(s.organisms[1].inv_food, 2);
        assert_eq!(s.organisms[2].inv_food, 5);
        s.organisms[0].inv_food = 0;
        s.organisms[1].inv_food = 3;
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[0].inv_food, 0);
        s.tick_count += 60;
        s.organisms[1].inv_food = 2;
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[0].inv_food, 0);
        s.organisms[1].inv_food = 3;
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[0].inv_food, 1);
    }

    #[test]
    fn winter_help_respects_private_reserves_and_family_across_borders() {
        let mut s = travelers();
        s.organisms[0].parent_id = s.organisms[1].id.to_string();
        s.organisms[1].lineage_id = "hill".into();
        let spatial = SpatialIndex::build(&s.organisms, 8);
        s.organisms[0].tools.insert("winter_provisions".into(), 1);
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[0].inv_food, 0);
        s.organisms[0].tools.remove("winter_provisions");
        s.ask_for_winter_meal(0, &spatial, &mut vec![]);
        assert_eq!(s.organisms[1].inv_food, 2);
        assert_eq!(s.organisms[2].inv_food, 5);
        assert_eq!(s.organisms[0].org_trust[s.organisms[1].id.as_str()], 0.06);
    }
}
