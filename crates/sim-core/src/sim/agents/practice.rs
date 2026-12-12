//! Short shifts at a working local business for people between jobs.
//! A trainee learns only after reaching the shop and spending time there.
use super::age_stage::AgeStage;
use super::family_outings::chebyshev;
use crate::organism::mind::{Intent, Purpose};
use crate::organism::skills::{self, Skill};
use crate::sim::{buildings::BuildingKind as Kind, cosmos::DAY_LENGTH, era::Era, simulation::Simulation};

#[derive(Debug, Clone, Copy)]
pub struct Shift {
    site: u32,
    skill: Skill,
    task: &'static str,
    started: Option<u64>,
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
    pub(crate) fn practice_trade(&mut self, idx: usize) {
        let now = self.tick_count;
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
            && self.weather.kind < 2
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
                || now >= intent.until
                || (reached
                    && !self.buildings.any_near(here.0, here.1, 2, |b| {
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
            let since = *shift.started.get_or_insert(now);
            if now - since < 10 {
                me.shift = Some(shift);
                me.think(shift.task, now);
                return;
            }
            let level = me.skills.level(shift.skill);
            let apt = skills::aptitude(me.age_stage(), me.traits.memory_strength, me.traits.curiosity);
            me.skills
                .set(shift.skill, level + skills::practice_gain(level, true, apt));
            me.skills.note_spot(shift.skill, here, true);
            me.boredom = (me.boredom - 0.15).max(0.0);
            me.shift = None;
            me.intent = None;
            me.think("finished a shift", now);
            return;
        }
        // One staggered opening per day, with no full map scans.
        if !(90..150).contains(&(now % DAY_LENGTH))
            || !self.on_minute(60, idx as u64)
            || !safe
            || o.energy < 0.65
            || o.hydration < 0.65
            || o.sleep_debt > 0.35
            || o.work.is_some()
            || o.intent.is_some()
            || o.wander_target.is_some()
            || self.construction_shift.contains_key(&o.id)
            || o.routine.is_some_and(|r| r.workshop.is_some())
            || !matches!(o.age_stage(), AgeStage::Teen | AgeStage::Adult)
        {
            return;
        }
        let era = self.era(o.lineage_id.as_str());
        if era < Era::Bronze {
            return;
        }
        let city = self
            .historical_eras
            .get(&o.lineage_id)
            .and_then(|p| p.current(era))
            .map(|a| a.name);
        let mut best = None;
        self.buildings.any_near(here.0, here.1, 16, |b| {
            if b.owner_lineage != Some(o.lineage_id) || !b.is_operational() || b.damage >= 0.5 {
                return false;
            }
            let civic = match (city, b.kind) {
                (Some("Commerce"), Kind::Market) => Some((Skill::Crafting, "haggling over cloth")),
                (Some("Public Works"), Kind::Workshop) => Some((Skill::Building, "studying road plans")),
                (Some("Public Works"), Kind::School) => Some((Skill::Building, "studying bridge plans")),
                (Some("Power Grid"), Kind::PowerPlant) => {
                    Some((Skill::Building, "checking distribution lines"))
                }
                (Some("Power Grid"), Kind::Factory) => Some((Skill::Crafting, "fitting electric motors")),
                _ => None,
            };
            let Some((skill, task)) = civic.or_else(|| opening(b.kind, era)) else {
                return false;
            };
            if o.skills.dreads(skill) {
                return false;
            }
            let (w, h) = b.kind.footprint();
            let target = (b.x + (idx % usize::from(w.max(1))) as i32, b.y + i32::from(h));
            let distance = chebyshev(here, target);
            if distance > 16
                || o.route.borrow().recently_blocked(target)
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
            let cost = distance - (interest * 8.0) as i32 - if civic.is_some() { 6 } else { 0 };
            let key = (cost, b.id);
            if best.as_ref().is_none_or(|(prev, _, _)| key < *prev) {
                best = Some((
                    key,
                    target,
                    Shift {
                        site: b.id,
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
            me.intent =
                Some(Intent::new(Purpose::Work, here, target, 0, Some(17), shift.task, now).staying(72));
            me.think("walking to my shift", now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{sim::buildings::Building, world::tiles::Tile};
    fn factory_world() -> Simulation {
        let mut s = Simulation::new(71);
        for x in 95..120 {
            for y in 95..120 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        s.buildings.clear();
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
        s.weather.kind = 0;
        s.lineage_eras.insert(owner, Era::Industrial);
        let mut b = Building::new(91, Kind::Factory, 108, 100, Some(owner.to_string()), 0);
        b.condition = 1.;
        s.buildings.push(b);
        s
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
    fn a_shift_requires_an_open_site_and_time_on_the_job() {
        let mut s = factory_world();
        let before = s.organisms[0].skills.level(Skill::Crafting);
        s.tick_count = 120;
        s.practice_trade(0);
        let goal = s.organisms[0].intent.unwrap().target;
        assert_eq!(s.organisms[0].skills.level(Skill::Crafting), before);
        s.organisms[0].x = goal.0 as f32;
        s.organisms[0].y = goal.1 as f32;
        s.practice_trade(0);
        assert_eq!(s.organisms[0].thought, "fitting gears");
        s.tick_count += 10;
        s.practice_trade(0);
        assert!(s.organisms[0].skills.level(Skill::Crafting) > before);
        assert!(s.organisms[0].intent.is_none());
        s.tick_count += 590;
        s.buildings[0].damage = 1.;
        s.practice_trade(0);
        assert!(s.organisms[0].intent.is_none());
    }
}
