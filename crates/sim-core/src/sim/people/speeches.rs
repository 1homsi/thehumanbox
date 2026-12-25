//! Local assemblies. A leader can invite people, but a meeting only happens
//! when they reach the same plaza. The agenda comes from those present.
use super::{age_stage::AgeStage, family_outings::chebyshev};
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::tribes::government::LawKind;

const INVITE: u64 = DAY_LENGTH * 3 / 10;
const SESSION: u64 = 60;
const PLAZA: i32 = 4;
const RESERVE: u64 = 5;

impl Simulation {
    fn fit_for_assembly(&self, idx: usize) -> bool {
        let o = &self.organisms[idx];
        o.alive
            && o.energy >= 0.35
            && o.hydration >= 0.35
            && o.fear_level <= 0.5
            && o.sickness.infection() < 0.4
            && o.water_ticks == 0
            && o.mounted_vehicle.is_none()
            && !matches!(o.age_stage(), AgeStage::Infant | AgeStage::Child)
    }

    pub(crate) fn assign_speech(&mut self, idx: usize, ids: &FxHashMap<Sym, usize>, spatial: &SpatialIndex) {
        let tick = self.tick_count;
        let phase = tick % DAY_LENGTH;
        if (tick / DAY_LENGTH).is_multiple_of(2)
            || !(INVITE..INVITE + 2 * SESSION).contains(&phase)
            || !self.on_minute(SESSION, idx as u64)
            || !self.fit_for_assembly(idx)
        {
            return;
        }
        let o = &self.organisms[idx];
        let lineage = o.lineage_id;
        let Some(&leader) = self
            .tribes
            .governments
            .get(lineage.as_str())
            .and_then(|g| g.leader_id.as_deref())
            .and_then(|id| ids.get(id))
        else {
            return;
        };
        let speaking = phase >= INVITE + SESSION;
        if (speaking && idx != leader) || !self.fit_for_assembly(leader) {
            return;
        }
        let speaker = &self.organisms[leader];
        if speaker.lineage_id != lineage {
            return;
        }
        let home = (speaker.home_x as i32, speaker.home_y as i32);
        let Some((_, _, center)) = self
            .settlements
            .towns
            .iter()
            .filter(|p| p.lineage == lineage && p.planned)
            .map(|p| (p.id, (p.center[0], p.center[1])))
            .filter(|(_, p)| self.is_good_land_target(p.0, p.1))
            .map(|(id, p)| (chebyshev(home, p), id, p))
            .min()
        else {
            return;
        };
        let d = chebyshev((o.x as i32, o.y as i32), center);
        if speaking {
            if d <= PLAZA {
                self.hold_assembly(idx, center, spatial);
            }
            return;
        }
        if o.journey.is_some() || o.wander_target.is_some() || o.intent.is_some() || d <= PLAZA {
            return;
        }
        if idx == leader {
            if d > 64 {
                return;
            }
        } else if d > 16
            || (o.wealth > 0
                && o.traits.social_tendency < 0.5
                && o.traits.curiosity < 0.6
                && o.fear_level < 0.25)
        {
            return;
        }
        let target = (
            center.0 + (idx % 3) as i32 - 1,
            center.1 + ((idx / 3) % 3) as i32 - 1,
        );
        let target = if self.is_good_land_target(target.0, target.1) {
            target
        } else {
            center
        };
        let thought = if idx == leader {
            "going to give a speech"
        } else {
            "going to the town meeting"
        };
        self.organisms[idx].begin_journey(target, thought, tick);
    }

    fn hold_assembly(&mut self, leader: usize, center: (i32, i32), spatial: &SpatialIndex) {
        let speaker = &self.organisms[leader];
        let lineage = speaker.lineage_id;
        let id = speaker.id.to_string();
        let here = (speaker.x as i32, speaker.y as i32);
        let mut audience: Vec<_> = spatial
            .query(center.0, center.1, PLAZA)
            .into_iter()
            .filter(|&j| {
                let p = &self.organisms[j];
                let at = (p.x as i32, p.y as i32);
                j != leader
                    && p.lineage_id == lineage
                    && self.fit_for_assembly(j)
                    && chebyshev(center, at) <= PLAZA
                    && chebyshev(here, at) <= PLAZA
            })
            .collect();
        if audience.is_empty() {
            return;
        }
        // Hear those without savings first, then the hungriest households.
        audience.sort_by(|&a, &b| {
            let (a, b) = (&self.organisms[a], &self.organisms[b]);
            a.wealth
                .cmp(&b.wealth)
                .then_with(|| a.energy.total_cmp(&b.energy))
                .then_with(|| a.id.as_str().cmp(b.id.as_str()))
        });
        let tick = self.tick_count;
        let govt = self.tribes.governments.get_mut(lineage.as_str()).unwrap();
        let relief = govt.has_law(LawKind::SafetyNet);
        let debate = govt.has_law(LawKind::FreedomOfSpeech);
        let mut helped = 0;
        let mut petitions = 0;
        for j in audience {
            let p = &mut self.organisms[j];
            let need = p.wealth == 0 && p.energy < 0.6 && p.inv_food == 0;
            let aid = need && relief && govt.treasury > RESERVE && helped < 3;
            if need {
                petitions += 1;
            }
            let thought = if aid {
                govt.treasury -= 1;
                p.wealth += 1;
                helped += 1;
                "received help for groceries"
            } else if need && debate {
                "asking for help with food"
            } else if debate && p.fear_level >= 0.25 {
                "asking about neighborhood safety"
            } else {
                "listening to a speech"
            };
            p.think(thought, tick);
            let change = if aid {
                0.08
            } else if need && !debate {
                -0.02
            } else if debate {
                0.01
            } else {
                0.
            };
            if change != 0. {
                let trust = p.org_trust.entry(id.clone()).or_default();
                *trust = (*trust + change).clamp(-1., 1.);
            }
        }
        let topic = if helped > 0 {
            "the assembly granted emergency food aid"
        } else if petitions > 0 && debate {
            "residents petitioned the leader for food relief"
        } else if debate {
            "the leader took questions in the plaza"
        } else {
            "the leader addressed the town in the plaza"
        };
        self.organisms[leader].think(
            if petitions > 0 && debate {
                "hearing food petitions"
            } else {
                "addressing the town"
            },
            tick,
        );
        let name = self
            .tribes
            .lineage_names
            .get(lineage.as_str())
            .map_or(lineage.as_str(), String::as_str);
        push_event(&mut self.events, tick, "speech", name, topic);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::settlements::town::Town;
    use crate::sim::tribes::government::{Government, GovernmentKind, Law};
    use crate::world::tiles::Tile;

    fn town() -> Simulation {
        let mut s = Simulation::new(42);
        s.organisms.truncate(4);
        for o in s.organisms.iter_mut() {
            o.lineage_id = "oak".into();
            o.age = 1800;
            o.max_age = 4000;
            o.energy = 0.55;
            o.hydration = 0.8;
            o.x = 100.;
            o.y = 100.;
            o.home_x = 100.;
            o.home_y = 100.;
            o.wealth = 0;
            o.inv_food = 0;
            o.wander_target = None;
            o.intent = None;
        }
        for x in 95..=115 {
            for y in 95..=105 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        assert!(s.is_good_land_target(100, 100));
        assert!(s.fit_for_assembly(0));
        s.settlements.towns.push(Town {
            lineage: "oak".into(),
            planned: true,
            center: [100, 100],
            ..Default::default()
        });
        let mut g = Government::new("oak".into(), GovernmentKind::Republic, 1);
        g.leader_id = Some(s.organisms[0].id.to_string());
        g.treasury = 6;
        g.laws.push(Law {
            kind: LawKind::SafetyNet,
            enacted_tick: 1,
        });
        s.tribes.governments.insert("oak".into(), g);
        s.tick_count = DAY_LENGTH + INVITE + SESSION;
        s
    }

    fn check(s: &mut Simulation, i: usize) {
        let ids = s.organisms.iter().enumerate().map(|(i, o)| (o.id, i)).collect();
        s.assign_speech(i, &ids, &SpatialIndex::build(&s.organisms, 10));
    }

    #[test]
    fn a_departure_or_empty_plaza_cannot_spend_public_money() {
        let mut s = town();
        s.organisms[0].x = 112.;
        s.tick_count -= SESSION;
        check(&mut s, 0);
        assert!(s.organisms[0].journey.is_some());
        s.tick_count += SESSION;
        check(&mut s, 0);
        s.organisms[0].x = 100.;
        for p in s.organisms.iter_mut().skip(1) {
            p.x = 115.;
        }
        check(&mut s, 0);
        assert_eq!(s.tribes.governments["oak"].treasury, 6);
        assert!(!s.events.iter().any(|e| e.etype == "speech"));
    }

    #[test]
    fn poorest_hungry_resident_is_helped_before_others_and_reserves_survive() {
        let mut s = town();
        s.organisms[2].energy = 0.4;
        s.organisms[3].energy = 0.36;
        s.organisms[3].inv_food = 1;
        check(&mut s, 0);
        assert_eq!(s.tribes.governments["oak"].treasury, 5);
        assert_eq!(s.organisms[2].wealth, 1);
        assert_eq!(s.organisms.iter().map(|o| o.wealth).sum::<u32>(), 1);
        assert!(s.organisms[2].org_trust[s.organisms[0].id.as_str()] > 0.);
        assert_eq!(s.events.iter().filter(|e| e.etype == "speech").count(), 1);
    }

    #[test]
    fn residents_can_petition_without_authorizing_spending() {
        let mut s = town();
        s.tribes.governments.get_mut("oak").unwrap().laws[0].kind = LawKind::FreedomOfSpeech;
        check(&mut s, 0);
        assert_eq!(s.tribes.governments["oak"].treasury, 6);
        assert!(s.organisms[1].org_trust[s.organisms[0].id.as_str()] > 0.);
    }

    #[test]
    fn leaderless_plaza_does_not_draw_a_crowd() {
        let mut s = town();
        s.tick_count -= SESSION - 1;
        s.organisms[1].x = 112.;
        s.organisms[0].alive = false;
        check(&mut s, 1);
        assert!(s.organisms[1].journey.is_none());
        s.organisms[0].alive = true;
        check(&mut s, 1);
        assert!(s.organisms[1].journey.is_some());
    }
}
