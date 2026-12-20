use super::*;
use crate::sim::tech::buildings::BuildingKind;

const REACH: i32 = 18;
const EAT: usize = 8;

impl Simulation {
    /// A short walk to a stocked store between village distributions. Check the
    /// whole approach so an unreachable store doesn't keep drawing a crowd.
    pub(super) fn winter_ration_step(&self, idx: usize) -> Option<(usize, usize)> {
        let o = &self.organisms[idx];
        if !o.alive
            || o.energy >= 0.28
            || o.inv_food != 0
            || (o.energy >= 0.15 && self.season() != "scarcity")
            || o.has_tool("winter_provisions")
            || o.hydration < 0.24
            || o.water_ticks > 0
            || o.mounted_vehicle.is_some()
            || o.directive_until > self.tick_count
            || o.journey.is_some()
            || o.fear_level >= 0.6
            || o.age_stage() == crate::sim::age_stage::AgeStage::Infant
        {
            return None;
        }
        let (x, y) = (o.x as i32, o.y as i32);
        let safe = |a, b| {
            let tile = self.grid.get(a, b);
            tile.walkable()
                && tile != Tile::Fire
                && !self.grid.is_wet(tile, a, b)
                && self.grid.hazard_at(a, b) < 0.45
        };
        if !safe(x, y) || self.grid.get(x, y) == Tile::Food {
            return None;
        }
        let mut best = None;
        self.buildings.visit_near(x, y, REACH + 4, |i, b| {
            if !matches!(
                b.kind,
                BuildingKind::Granary | BuildingKind::Warehouse | BuildingKind::Bakery
            ) || !b.is_operational()
                || b.stock == 0
                || b.owner_lineage != Some(o.lineage_id)
            {
                return false;
            }
            let (tx, ty) = b.closest_footprint_tile(x, y);
            let distance = x.abs_diff(tx) + y.abs_diff(ty);
            if distance > REACH as u32 || self.grid.get(tx, ty) == Tile::Fire {
                return false;
            }
            for horizontal in [true, false] {
                let (mut a, mut c) = (x, y);
                let mut first = EAT;
                let mut clear = true;
                for n in 1..distance {
                    let step = if a != tx && (horizontal || c == ty) {
                        ((tx - a).signum(), 0)
                    } else {
                        (0, (ty - c).signum())
                    };
                    a += step.0;
                    c += step.1;
                    if !safe(a, c) {
                        clear = false;
                        break;
                    }
                    if n == 1 {
                        first = DIRECTIONS.iter().position(|&s| s == step).unwrap();
                    }
                }
                if clear {
                    let key = (distance, b.id, i, first);
                    if best.is_none_or(|prior| key < prior) {
                        best = Some(key);
                    }
                    break;
                }
            }
            false
        });
        best.map(|(_, _, i, action)| (i, action))
    }

    /// Choices are made before other residents act. Recheck both stock and
    /// proximity at handoff, including on repeated accelerated actions.
    pub(super) fn collect_winter_ration(&mut self, idx: usize) -> bool {
        let Some((i, EAT)) = self.winter_ration_step(idx) else {
            return false;
        };
        self.buildings[i].stock -= 1;
        let o = &mut self.organisms[idx];
        o.inv_food = if self.buildings[i].kind == BuildingKind::Bakery {
            crate::sim::civ::land::village_stores::LOAF_MEALS
        } else {
            1
        };
        super::super::helpers::eat_reserve(o);
        o.think("eating an emergency ration", self.tick_count);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{config::SEASON_LENGTH, tech::buildings::Building};

    fn village() -> Simulation {
        let mut s = Simulation::new(81);
        s.tick_count = 2 * SEASON_LENGTH + 100;
        s.buildings.clear();
        for x in 98..=122 {
            for y in 98..=104 {
                s.grid.set(x, y, Tile::Grass);
            }
        }
        for o in s.organisms.iter_mut().take(2) {
            o.age = o.max_age / 2;
            o.lineage_id = "oak".into();
            o.x = 100.;
            o.y = 100.;
            o.energy = 0.2;
            o.hydration = 0.8;
            o.inv_food = 0;
            o.fear_level = 0.;
        }
        let mut b = Building::new(17, BuildingKind::Granary, 115, 100, Some("oak".into()), 0);
        b.condition = 1.;
        b.stock = 1;
        s.buildings.push(b);
        s
    }

    #[test]
    fn walk_to_the_door_and_recheck_the_last_portion() {
        let mut s = village();
        assert!(!s.collect_winter_ration(0));
        for _ in 0..14 {
            let (_, action) = s.winter_ration_step(0).unwrap();
            assert_eq!(DIRECTIONS[action], (1, 0));
            s.organisms[0].x += 1.;
            assert_eq!(s.buildings[0].stock, 1);
        }
        s.organisms[1].x = 114.;
        for i in 0..2 {
            assert_eq!(s.winter_ration_step(i), Some((0, EAT)));
        }
        assert!(s.collect_winter_ration(0));
        assert!(!s.collect_winter_ration(0));
        assert!(!s.collect_winter_ration(1));
        assert_eq!(s.organisms[0].energy, 0.5);
        assert_eq!(s.organisms[0].inv_food, 0);
        assert_eq!(s.organisms[1].energy, 0.2);
        assert_eq!(s.buildings[0].stock, 0);
    }

    #[test]
    fn critical_hunger_can_draw_a_loaf_outside_winter_without_losing_the_second_meal() {
        let mut s = village();
        s.tick_count = 100;
        s.buildings[0].kind = BuildingKind::Bakery;
        assert_eq!(s.winter_ration_step(0), None);
        s.organisms[0].energy = 0.12;
        assert!(s.winter_ration_step(0).is_some());
        assert!(!s.collect_winter_ration(0));
        s.organisms[0].x = 114.;
        assert!(s.collect_winter_ration(0));
        assert_eq!(s.buildings[0].stock, 0);
        assert_eq!(s.organisms[0].inv_food, 1);
        assert!(!s.collect_winter_ration(0));
    }

    #[test]
    fn blocked_routes_and_personal_reserves_prevent_ration_trips() {
        let mut s = village();
        for tile in [Tile::Fire, Tile::Water] {
            s.grid.set(110, 100, tile);
            assert_eq!(s.winter_ration_step(0), None);
        }
        s.grid.set(110, 100, Tile::Grass);
        s.organisms[0].give_tool("winter_provisions");
        assert_eq!(s.winter_ration_step(0), None);
        s.organisms[0].tools.clear();
        s.buildings[0].damage = 1.;
        assert_eq!(s.winter_ration_step(0), None);
        s.buildings[0].damage = 0.;
        s.organisms[0].lineage_id = "elm".into();
        assert_eq!(s.winter_ration_step(0), None);
        s.organisms[0].lineage_id = "oak".into();
        assert!(s.winter_ration_step(0).is_some());
        s.tick_count = 100;
        assert_eq!(s.winter_ration_step(0), None);
    }
}
