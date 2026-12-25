//! Tribes hold festivals as the year turns. At the start of each season a
//! settled tribe gathers its people at its centre for a few hundred ticks:
//! a feast at harvest, at midwinter, in spring and at midsummer. Those who
//! come are cheered and less lonely, and the tribe comes together at the
//! very times of year it is hardest to feel together.

use crate::math::DetMath;
use crate::sim::config::SEASON_LENGTH;
use crate::sim::culture::works::{Festival, FestivalKind};
use crate::sim::economy::village_stores;
use crate::sim::nature::world_events::push_event;
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;

/// Ticks between festival passes.
pub(crate) const FESTIVAL_STEP: u64 = 120;
/// Ticks a festival lasts.
pub const FESTIVAL_TICKS: u32 = 600;
/// Smallest tribe that holds one.
const MIN_PEOPLE: usize = 8;
/// How far from the centre people come to a festival, in tiles.
const REACH: f32 = 30.0;
/// Cheer, per pass, for each person at the festival.
const JOY: u32 = 50;
const LONELINESS_RELIEF: f32 = 0.03;
const FEAR_RELIEF: f32 = 0.02;
const SHARED_JOY: f32 = 0.03;
/// The Harvest Feast waits until the year's fields are in (they ripen about 300 ticks into autumn).
pub(crate) const HARVEST_FEAST_AT: u64 = 600;
/// Measures of grain a tribe must have in its granaries for a feast after the harvest. A thin harvest
/// holds no feast.
pub(crate) const GOOD_HARVEST_STOCK: u32 = 10;

/// What a season's turning is celebrated as, by season index (the sim's
/// order: abundance, decline, scarcity, recovery).
pub(crate) fn festival_for_season(season: usize) -> (FestivalKind, &'static str) {
    match season % 4 {
        0 => (FestivalKind::Carnival, "Midsummer Fair"),
        1 => (FestivalKind::Harvest, "Harvest Feast"),
        2 => (FestivalKind::Solstice, "Midwinter Feast"),
        _ => (FestivalKind::Spring, "Spring Festival"),
    }
}

impl Simulation {
    pub(crate) fn tick_festivals(&mut self) {
        let now = self.tick_count;
        self.culture
            .festivals
            .retain(|f| now < f.start_tick + u64::from(f.duration_ticks));
        let season = ((now / SEASON_LENGTH) % 4) as usize;

        // A new season has just begun: settled tribes call a festival. The Harvest Feast waits for the grain.
        let (kind, name) = festival_for_season(season);
        let window = if kind == FestivalKind::Harvest {
            HARVEST_FEAST_AT
        } else {
            0
        };
        // A raced call opens it if the window passed at any point inside the call.
        let closes = window + FESTIVAL_STEP * 2 + crate::sim::beat::span() - 1;
        let opening = (window..closes).contains(&(now % SEASON_LENGTH));
        if opening {
            let mut tribes: Vec<(String, usize)> = {
                let mut counts: std::collections::BTreeMap<String, usize> = Default::default();
                for o in self.organisms.iter().filter(|o| o.alive) {
                    *counts.entry(o.lineage_id.to_string()).or_insert(0) += 1;
                }
                counts.into_iter().collect()
            };
            tribes.retain(|(l, n)| *n >= MIN_PEOPLE && self.tribes.lineage_homes.contains_key(l));
            for (lineage, _) in tribes {
                let held_lately = self
                    .culture
                    .festival_last
                    .get(&lineage)
                    .is_some_and(|&t| now.saturating_sub(t) < SEASON_LENGTH / 2);
                if held_lately || self.culture.festivals.iter().any(|f| f.lineage_id == lineage) {
                    continue;
                }
                // A harvest feast is held only after a good harvest: the grain in the granaries shows it.
                let stock = village_stores::stock_of(self, &lineage);
                if kind == FestivalKind::Harvest && stock < GOOD_HARVEST_STOCK {
                    continue;
                }
                let home = self.tribes.lineage_homes[&lineage];
                let realm = self
                    .nation_of(&lineage)
                    .filter(|n| n.ruler == lineage && n.members.len() > 1)
                    .map(|n| (n.name.clone(), n.capital, n.members.clone()));
                let at = realm
                    .as_ref()
                    .and_then(|(_, capital, _)| self.settlements.towns.iter().find(|t| t.id == *capital))
                    .map_or([home[0], home[1]], |t| t.center);
                let id = self.culture.next_festival_id;
                self.culture.next_festival_id += 1;
                self.culture.festivals.push(Festival {
                    id,
                    lineage_id: lineage.clone(),
                    name: name.to_string(),
                    kind,
                    start_tick: now,
                    duration_ticks: FESTIVAL_TICKS,
                    center: at,
                });
                if let Some((realm, _, members)) = realm {
                    self.war.diplomacy.stats.shared_festivals += 1;
                    for member in members.iter().filter(|m| **m != lineage) {
                        self.remember_both(&lineage, member, MemoryKind::Festival, SHARED_JOY);
                    }
                    let line = format!(
                        "\u{1F389} {realm} held its {name} at its capital, and its tribes came together."
                    );
                    push_event(&mut self.events, now, "milestone", &realm, &line);
                }
                self.culture.festival_last.insert(lineage.clone(), now);
                let tribe = self
                    .tribes
                    .lineage_names
                    .get(&lineage)
                    .cloned()
                    .unwrap_or_else(|| "a tribe".to_string());
                let what = if kind == FestivalKind::Harvest {
                    format!("hold their {name} after a good harvest of {stock} measures in the granaries")
                } else {
                    format!("hold their {name}")
                };
                push_event(&mut self.events, now, "life", &tribe, &what);
            }
        }

        let active: Vec<_> = self
            .culture
            .festivals
            .iter()
            .map(|f| (f.lineage_id.clone(), f.center, f.id, f.start_tick))
            .collect();
        for (lineage, c, id, start) in active {
            let mut guests = Vec::new();
            let (cx, cy) = (c[0] as f32, c[1] as f32);
            let shared = self.nation_of(&lineage).is_some_and(|n| n.ruler == lineage);
            for i in 0..self.organisms.len() {
                let o = &self.organisms[i];
                if !o.alive
                    || o.sickness.infection() > 0.35
                    || o.health < 0.4
                    || o.water_ticks > 0
                    || (o.lineage_id != lineage && !(shared && self.same_side(&o.lineage_id, &lineage)))
                {
                    continue;
                }
                let dist = (o.x - cx).det_hypot(o.y - cy);
                if dist > REACH {
                    continue;
                }
                let o = &mut self.organisms[i];
                // Only the well fed and watered leave their work for a feast.
                let fit = o.energy > 0.6 && o.hydration > 0.6 && o.health > 0.5;
                let interest = 0.15 + o.traits.social_tendency * 0.45 + o.loneliness * 0.35 + o.piety * 0.15;
                let draw = o.id.as_str().bytes().fold(u64::from(id), |h, b| {
                    (h ^ u64::from(b)).wrapping_mul(1099511628211)
                });
                if dist > 8.0
                    && fit
                    && o.journey.is_none()
                    && o.work.is_none()
                    && o.intent.is_none()
                    && o.mounted_vehicle.is_none()
                    && o.wander_target.is_none()
                    && o.fear_level < 0.5
                    && o.age_stage().can_teach()
                    && ((draw % 1000) as f32) < interest * 1000.
                {
                    o.begin_journey((c[0], c[1]), "going to the festival", now);
                }
                if dist <= 8.0 {
                    guests.push(i);
                    o.joy_ticks = (o.joy_ticks + JOY).min(1200);
                    o.loneliness = (o.loneliness - LONELINESS_RELIEF).max(0.0);
                    o.fear_level = (o.fear_level - FEAR_RELIEF).max(0.0);
                    o.think("at the festival", now);
                }
            }
            // A single shared sitting after travelers have had time to arrive.
            let sitting = FESTIVAL_STEP..FESTIVAL_STEP + FESTIVAL_STEP.max(crate::sim::beat::span());
            if sitting.contains(&now.saturating_sub(start)) {
                self.festival_supper(&lineage, c, &guests);
            }
        }
    }

    fn festival_supper(&mut self, lineage: &str, c: [i32; 2], guests: &[usize]) {
        use crate::sim::settlements::buildings::BuildingKind;
        let mut queue: Vec<_> = guests
            .iter()
            .copied()
            .filter(|&i| {
                let o = &self.organisms[i];
                o.energy < 0.55
                    && o.inv_food == 0
                    && o.tools.get("winter_provisions").copied().unwrap_or(0) == 0
            })
            .collect();
        queue.sort_by_key(|&i| {
            (
                (self.organisms[i].energy * 20.) as u32,
                self.organisms[i].age_stage().can_teach(),
                i,
            )
        });
        if queue.is_empty() {
            return;
        }
        let mut donors: Vec<_> = guests
            .iter()
            .copied()
            .filter(|&i| {
                let o = &self.organisms[i];
                o.inv_food >= 3 && o.energy >= 0.7 && o.age_stage().can_teach()
            })
            .collect();
        donors.sort_by_key(|&i| (self.organisms[i].inv_food, std::cmp::Reverse(i)));
        let mut stores = self.settlements.buildings.iter_mut().filter(|b| {
            b.is_operational()
                && matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                && b.owner_lineage.as_deref() == Some(lineage)
                && (b.x - c[0]).abs().max((b.y - c[1]).abs()) <= 12
        });
        let mut store = stores.next();
        for i in queue {
            if let Some(j) = donors.pop() {
                self.organisms[j].inv_food -= 1;
                let id = self.organisms[j].id.to_string();
                let trust = self.organisms[i].org_trust.entry(id).or_default();
                *trust = (*trust + 0.06).min(1.);
            } else {
                while store.as_ref().is_some_and(|b| b.stock <= GOOD_HARVEST_STOCK / 2) {
                    store = stores.next();
                }
                let Some(b) = store.as_mut() else {
                    break;
                };
                b.stock -= 1;
            }
            self.organisms[i].energy += 0.3;
            self.organisms[i].think("sharing the festival meal", self.tick_count);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::organism::Organism;
    use crate::sim::settlements::buildings::{Building, BuildingKind};

    fn world(people: usize) -> Simulation {
        let mut sim = Simulation::new(77);
        sim.organisms.clear();
        sim.culture.festivals.clear();
        sim.events.clear();
        sim.tribes.lineage_homes.insert("clan".into(), [100, 100, 0]);
        sim.tribes.lineage_names.insert("clan".into(), "Ashfolk".into());
        // A granary of the harvest: a good one (12 measures) unless a test thins it.
        let mut granary = Building::new(900, BuildingKind::Granary, 101, 101, Some("clan".into()), 0);
        granary.condition = 1.0;
        granary.stock = 12;
        sim.settlements.buildings.push(granary);
        for i in 0..people {
            let mut o = Organism::new(
                format!("p{i}"),
                format!("p{i}"),
                98.0 + (i % 5) as f32,
                100.0,
                0,
                String::new(),
                "clan",
                20_000,
                Default::default(),
            );
            o.alive = true;
            o.age = 9_000;
            o.loneliness = 0.8;
            sim.organisms.push(o);
        }
        sim
    }

    #[test]
    fn a_settled_tribe_holds_a_festival_when_the_season_turns_and_is_cheered_by_it() {
        let mut sim = world(10);
        // The start of autumn: the harvest.
        sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        sim.tick_festivals();
        assert_eq!(sim.culture.festivals.len(), 1);
        assert_eq!(sim.culture.festivals[0].name, "Harvest Feast");
        assert!(sim
            .events
            .iter()
            .any(|e| e.detail
                == "hold their Harvest Feast after a good harvest of 12 measures in the granaries"));
        assert!(sim
            .organisms
            .iter()
            .all(|o| o.joy_ticks > 0 && o.loneliness < 0.8));
        // Not a second one in the same window.
        sim.tick_count += FESTIVAL_STEP;
        sim.tick_festivals();
        assert_eq!(sim.culture.festivals.len(), 1);
    }

    #[test]
    fn guests_bring_food_before_the_village_opens_its_reserve() {
        let mut s = world(10);
        s.organisms[0].inv_food = 3;
        s.organisms[1].energy = 0.35;
        s.organisms[2].energy = 0.1;
        s.organisms[3].energy = 0.1;
        s.organisms[3].x = 130.;
        s.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        s.tick_festivals();
        assert_eq!(s.organisms[0].inv_food, 3);
        s.tick_count += FESTIVAL_STEP;
        s.tick_festivals();
        assert_eq!(s.organisms[0].inv_food, 2);
        assert_eq!(s.organisms[2].org_trust["p0"], 0.06);
        assert_eq!(s.organisms[3].energy, 0.1);
        assert_eq!(village_stores::stock_of(&s, "clan"), 11);
        s.tick_count += FESTIVAL_STEP;
        s.tick_festivals();
        assert_eq!(village_stores::stock_of(&s, "clan"), 11);
    }

    #[test]
    fn midwinter_preserves_seed_grain_and_sick_people_rest() {
        let mut s = world(10);
        s.settlements.buildings.last_mut().unwrap().stock = 5;
        s.organisms[0].energy = 0.2;
        s.organisms[1].sickness.set_infection(0.7);
        s.tick_count = 2 * SEASON_LENGTH + 60;
        s.tick_festivals();
        s.tick_count += FESTIVAL_STEP;
        s.tick_festivals();
        assert_eq!(s.organisms[1].joy_ticks, 0);
        assert_eq!(s.organisms[0].energy, 0.2);
        assert_eq!(village_stores::stock_of(&s, "clan"), 5);
    }

    #[test]
    fn a_thin_harvest_holds_no_harvest_feast_and_a_good_one_does() {
        let mut thin = world(10);
        for b in thin.settlements.buildings.iter_mut() {
            b.stock = GOOD_HARVEST_STOCK - 7;
        }
        thin.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        thin.tick_festivals();
        assert!(
            thin.culture.festivals.is_empty(),
            "a thin harvest still held a feast"
        );

        // The feast waits for the grain: at the very start of autumn, before the fields come in, none is held.
        let mut early = world(10);
        early.tick_count = SEASON_LENGTH + 60;
        early.tick_festivals();
        assert!(
            early.culture.festivals.is_empty(),
            "the feast came before the harvest"
        );

        // Other feasts do not need a harvest: midwinter is held whatever the granaries hold.
        let mut winter = world(10);
        for b in winter.settlements.buildings.iter_mut() {
            b.stock = 0;
        }
        winter.tick_count = 2 * SEASON_LENGTH + 60;
        winter.tick_festivals();
        assert_eq!(winter.culture.festivals.len(), 1);
        assert_eq!(winter.culture.festivals[0].name, "Midwinter Feast");
    }

    #[test]
    fn small_or_homeless_tribes_hold_none_and_festivals_end() {
        let mut sim = world(3);
        sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        sim.tick_festivals();
        assert!(sim.culture.festivals.is_empty(), "a hamlet held a festival");

        let mut sim = world(10);
        sim.tribes.lineage_homes.clear();
        sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        sim.tick_festivals();
        assert!(sim.culture.festivals.is_empty());

        let mut sim = world(10);
        sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        sim.tick_festivals();
        assert_eq!(sim.culture.festivals.len(), 1);
        sim.tick_count += u64::from(FESTIVAL_TICKS) + 1;
        sim.tick_festivals();
        assert!(sim.culture.festivals.is_empty(), "the festival never ended");
    }

    #[test]
    fn festivals_are_sent_to_the_client_while_they_last() {
        let mut sim = world(10);
        sim.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + 60;
        sim.tick_festivals();
        let payload = sim.state_json();
        let f = &payload["festivals"][0];
        assert_eq!(f["name"], "Harvest Feast");
        assert_eq!(f["x"], 100);
        assert_eq!(f["lineage_id"], "clan");
    }

    #[test]
    fn every_festival_serves_one_supper_at_any_stride() {
        for stride in [FESTIVAL_STEP, 256] {
            for start in [0, 60, 119] {
                let mut s = world(10);
                crate::sim::beat::set_span(if stride == FESTIVAL_STEP { 1 } else { stride });
                s.organisms[1].energy = 0.1;
                s.tick_count = SEASON_LENGTH + HARVEST_FEAST_AT + start;
                s.tick_festivals();
                while !s.culture.festivals.is_empty() {
                    s.tick_count += stride;
                    s.organisms[1].energy = 0.1;
                    s.tick_festivals();
                }
                crate::sim::beat::set_span(1);
                assert_eq!(
                    village_stores::stock_of(&s, "clan"),
                    11,
                    "stride {stride}, start {start}"
                );
            }
        }
    }
}
