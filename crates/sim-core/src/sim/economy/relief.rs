use std::collections::{BTreeMap, BTreeSet};

use crate::sim::cosmos::DAY_LENGTH;
use crate::sim::economy::trade_routes::{send_shipment, CaravanKind};
use crate::sim::nature::world_events::push_event;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::war::relations::MemoryKind;
use crate::sim::war::warfare::TreatyKind;

const RELIEF_STEP: u64 = DAY_LENGTH / 2;
const FAMINE_SHARE: f32 = 0.3;
const SPARE_FOOD: u8 = 1;

fn household_surplus(o: &crate::organism::organism::Organism, winter: bool) -> u8 {
    let reserve = SPARE_FOOD + u8::from(winter) + u8::from(o.energy < 0.5 || o.health < 0.5);
    o.inv_food.saturating_sub(reserve)
}

// Leave a full ration round at every store in winter. A large stock at
// another settlement cannot feed this neighborhood immediately.
fn store_surplus(stock: u32, winter: bool) -> u32 {
    stock.saturating_sub(if winter { 4 } else { 1 })
}

const FAMINE_MIN_PEOPLE: usize = 4;
const DONOR_HUNGRY_MAX: f32 = 0.15;
const DONOR_MIN_STOCK: u32 = 16;
const RELIEF_MAX: u32 = 40;
const RELIEF_REACH: i32 = 100;
const FRIENDLY: f32 = 0.2;
const TRIBUTE_EVERY_DAYS: u64 = 2;
const TRIBUTE_MIN: u32 = 4;
const TRIBUTE_MAX: u32 = 16;

#[derive(Clone, Copy, Debug, Default)]
struct Larder {
    pop: usize,
    hungry: usize,
    stock: u32,
    centre: Option<[i32; 2]>,
    sum: (f64, f64),
}

impl Larder {
    fn exportable(&self) -> u32 {
        // Personal food already excludes each carrier's last meal. Hold back
        // one more round for people with no food and a small public reserve.
        self.stock
            .saturating_sub(self.hungry as u32 + (self.pop as u32).div_ceil(4))
    }

    fn hunger(&self) -> f32 {
        self.hungry as f32 / self.pop.max(1) as f32
    }
}

fn chebyshev(a: [i32; 2], b: [i32; 2]) -> i32 {
    (a[0] - b[0]).abs().max((a[1] - b[1]).abs())
}

impl Simulation {
    pub(crate) fn tick_relief(&mut self) {
        if self.tick_count == 0 || !crate::sim::beat::lands(self.tick_count, RELIEF_STEP, RELIEF_STEP / 2) {
            return;
        }
        let mut larders = self.larders();
        self.send_relief(&mut larders);
        let tribute_every = DAY_LENGTH * TRIBUTE_EVERY_DAYS;
        for _ in 0..crate::sim::beat::beats(self.tick_count, tribute_every, RELIEF_STEP / 2) {
            self.send_tribute(&mut larders);
        }
    }

    fn larders(&self) -> BTreeMap<String, Larder> {
        let winter = self.season() == "scarcity";
        let mut larders: BTreeMap<String, Larder> = BTreeMap::new();
        for o in self.organisms.iter().filter(|o| o.alive) {
            let l = larders.entry(o.lineage_id.to_string()).or_default();
            l.pop += 1;
            l.sum.0 += f64::from(o.x);
            l.sum.1 += f64::from(o.y);
            if o.inv_food == 0
                && o.energy < 0.6
                && o.tools.get("winter_provisions").copied().unwrap_or_default() == 0
            {
                l.hungry += 1;
            }
            l.stock += u32::from(household_surplus(o, winter));
        }
        for b in self.settlements.buildings.iter().filter(|b| {
            b.is_operational() && matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
        }) {
            if let Some(l) = b
                .owner_lineage
                .as_deref()
                .and_then(|owner| larders.get_mut(owner))
            {
                l.stock += store_surplus(b.stock, winter);
            }
        }
        let mut first: BTreeMap<&str, u32> = BTreeMap::new();
        for t in &self.settlements.towns {
            let e = first.entry(t.lineage.as_str()).or_insert(t.id);
            if t.id <= *e {
                *e = t.id;
                if let Some(l) = larders.get_mut(t.lineage.as_str()) {
                    l.centre = Some(t.center);
                }
            }
        }
        for l in larders.values_mut().filter(|l| l.centre.is_none()) {
            let n = l.pop.max(1) as f64;
            l.centre = Some([(l.sum.0 / n) as i32, (l.sum.1 / n) as i32]);
        }
        larders
    }

    pub(crate) fn befriends(
        &self,
        donor: &str,
        needy: &str,
        moods: &BTreeMap<String, BTreeMap<crate::intern::Sym, f32>>,
    ) -> bool {
        let mood = moods
            .get(donor)
            .and_then(|m| m.get(needy))
            .copied()
            .unwrap_or(0.0);
        let tick = self.tick_count;
        self.same_side(donor, needy)
            || self.war.treaties.iter().any(|t| {
                t.signed_tick <= tick
                    && t.expires_tick > tick
                    && matches!(
                        t.kind,
                        TreatyKind::Alliance | TreatyKind::Defensive | TreatyKind::Trade
                    )
                    && ((t.lineage_a == donor && t.lineage_b == needy)
                        || (t.lineage_a == needy && t.lineage_b == donor))
            })
            || self.opinion_with_mood(donor, needy, mood) >= FRIENDLY
    }

    fn send_relief(&mut self, larders: &mut BTreeMap<String, Larder>) {
        let en_route: BTreeSet<String> = self
            .economy
            .caravans
            .iter()
            .filter(|c| c.kind == CaravanKind::Relief)
            .map(|c| c.receiver_lineage.clone())
            .collect();
        let mut members: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (i, o) in self.organisms.iter().enumerate().filter(|(_, o)| o.alive) {
            members.entry(o.lineage_id.to_string()).or_default().push(i);
        }
        let mut needy: Vec<String> = larders
            .iter()
            .filter(|(l, t)| {
                t.pop >= FAMINE_MIN_PEOPLE
                    && t.hunger() >= FAMINE_SHARE
                    && t.centre.is_some()
                    && !en_route.contains(*l)
            })
            .map(|(l, _)| l.clone())
            .collect();
        // Limited stores go first to the towns where the largest fraction
        // are hungry, then the largest number. Preserve stable ties.
        needy.sort_by(|a, b| {
            larders[b]
                .hunger()
                .total_cmp(&larders[a].hunger())
                .then_with(|| larders[b].hungry.cmp(&larders[a].hungry))
        });
        let moods: BTreeMap<String, BTreeMap<crate::intern::Sym, f32>> = if needy.is_empty() {
            BTreeMap::new()
        } else {
            members
                .iter()
                .map(|(l, m)| {
                    (
                        l.clone(),
                        crate::sim::war::warfare::tribe_mood(&self.organisms, m),
                    )
                })
                .collect()
        };
        for needy in needy {
            let Some(to) = larders[&needy].centre else {
                continue;
            };
            let donor = larders
                .iter()
                .filter(|(d, t)| {
                    **d != needy
                        && t.stock >= DONOR_MIN_STOCK
                        && t.exportable() > 0
                        && t.hunger() <= DONOR_HUNGRY_MAX
                        && t.centre.is_some_and(|c| chebyshev(c, to) <= RELIEF_REACH)
                })
                .filter(|(d, _)| self.befriends(d, &needy, &moods))
                .map(|(d, t)| (t.centre.map_or(i32::MAX, |c| chebyshev(c, to)), d.clone()))
                .min();
            let Some((_, donor)) = donor else {
                continue;
            };
            let Some(from) = larders[&donor].centre else {
                continue;
            };
            let donor_stores = larders[&donor];
            let want = (donor_stores.stock / 3)
                .min(RELIEF_MAX)
                .min(donor_stores.exportable())
                .min((larders[&needy].hungry as u32).saturating_mul(2));
            let sent = self.ship_surplus(&donor, &needy, from, to, want, CaravanKind::Relief);
            if sent == 0 {
                continue;
            }
            if let Some(l) = larders.get_mut(&donor) {
                l.stock = l.stock.saturating_sub(sent);
            }
            self.war.diplomacy.stats.relief_shipments += 1;
            self.war.diplomacy.stats.relief_food += sent;
            let line = format!(
                "\u{1F33E} The {} sent {sent} measures of grain to the starving {}.",
                self.tribe_name(&donor),
                self.tribe_name(&needy)
            );
            let now = self.tick_count;
            push_event(&mut self.events, now, "milestone", "world", &line);
            self.add_headline((now, line));
        }
    }

    fn send_tribute(&mut self, larders: &mut BTreeMap<String, Larder>) {
        let tick = self.tick_count;
        let mut owed: Vec<(String, String)> = self
            .war
            .treaties
            .iter()
            .filter(|t| t.kind == TreatyKind::Vassalage && t.signed_tick <= tick && t.expires_tick > tick)
            .map(|t| (t.lineage_a.to_string(), t.lineage_b.to_string()))
            .collect();
        owed.sort();
        owed.dedup();
        for (vassal, overlord) in owed {
            let (Some(v), Some(o)) = (larders.get(&vassal).copied(), larders.get(&overlord).copied()) else {
                continue;
            };
            let (Some(from), Some(to)) = (v.centre, o.centre) else {
                continue;
            };
            if v.hunger() >= FAMINE_SHARE || v.stock < TRIBUTE_MIN * 2 {
                continue;
            }
            let want = (v.stock / 8).clamp(TRIBUTE_MIN, TRIBUTE_MAX).min(v.exportable());
            if want < TRIBUTE_MIN {
                continue;
            }
            let sent = self.ship_surplus(&vassal, &overlord, from, to, want, CaravanKind::Tribute);
            if sent == 0 {
                continue;
            }
            if let Some(l) = larders.get_mut(&vassal) {
                l.stock = l.stock.saturating_sub(sent);
            }
            self.war.diplomacy.stats.tribute_shipments += 1;
            let name = self.tribe_name(&vassal);
            let detail = format!(
                "sent {sent} measures of grain as tribute to the {}",
                self.tribe_name(&overlord)
            );
            push_event(&mut self.events, tick, "trade", &name, &detail);
        }
    }

    /// Reserve the exact contents of each source. A failed dispatch must
    /// leave both household inventories and warehouse stocks untouched.
    fn ship_surplus(
        &mut self,
        lineage: &str,
        receiver: &str,
        from: [i32; 2],
        to: [i32; 2],
        want: u32,
        kind: CaravanKind,
    ) -> u32 {
        let winter = self.season() == "scarcity";
        let mut stores: Vec<(u32, u32, usize)> = self
            .settlements
            .buildings
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                matches!(b.kind, BuildingKind::Granary | BuildingKind::Warehouse)
                    && b.is_operational()
                    && b.stock > 0
                    && b.owner_lineage.as_deref() == Some(lineage)
            })
            .map(|(i, b)| (u32::MAX - b.stock, b.id, i))
            .collect();
        stores.sort_unstable();
        let mut left = want;
        let mut grain = Vec::new();
        for (_, _, i) in stores {
            if left == 0 {
                break;
            }
            let take = store_surplus(self.settlements.buildings[i].stock, winter).min(left);
            if take == 0 {
                continue;
            }
            grain.push((i, take));
            left -= take;
        }
        let mut carriers: Vec<(u8, usize)> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive && o.lineage_id == lineage && o.inv_food > SPARE_FOOD)
            .map(|(i, o)| (u8::MAX - o.inv_food, i))
            .collect();
        carriers.sort_unstable();
        let mut meals = Vec::new();
        for (_, i) in carriers {
            if left == 0 {
                break;
            }
            let o = &self.organisms[i];
            let take = u32::from(household_surplus(o, winter)).min(left);
            if take == 0 {
                continue;
            }
            meals.push((i, take as u8));
            left -= take;
        }
        let sent = want - left;
        if sent == 0 || !send_shipment(self, lineage, receiver, from, to, sent, kind) {
            return 0;
        }
        for (i, take) in grain {
            self.settlements.buildings[i].stock -= take;
        }
        for (i, take) in meals {
            self.organisms[i].inv_food -= take;
        }
        sent
    }

    pub(crate) fn note_shipment_delivered(&mut self, kind: CaravanKind, sender: &str, receiver: &str) {
        match kind {
            CaravanKind::Trade => self.remember_both(sender, receiver, MemoryKind::Trade, 0.02),
            CaravanKind::Relief => {
                self.remember(receiver, sender, MemoryKind::Relief, 0.3);
                self.remember(sender, receiver, MemoryKind::Gift, 0.05);
            }
            CaravanKind::Tribute => {
                self.remember(sender, receiver, MemoryKind::Tribute, -0.05);
                self.remember(receiver, sender, MemoryKind::Tribute, 0.03);
            }
            CaravanKind::Supply => {
                self.war.diplomacy.stats.supply_delivered += 1;
                if sender != receiver {
                    self.remember_both(sender, receiver, MemoryKind::Trade, 0.02);
                }
            }
        }
    }
}

#[cfg(test)]
mod relief_tests {
    use super::*;
    use crate::sim::settlements::buildings::Building;

    #[test]
    fn rejected_route_preserves_every_source_and_valid_route_spends_once() {
        let mut s = Simulation::new(91);
        s.settlements.buildings.clear();
        s.organisms.truncate(2);
        s.organisms[0].lineage_id = "oak".into();
        s.organisms[0].inv_food = 5;
        s.organisms[0].energy = 0.9;
        s.organisms[0].health = 0.9;
        s.organisms[1].lineage_id = "ash".into();
        let mut store = Building::new(101, BuildingKind::Warehouse, 100, 100, Some("oak".into()), 0);
        store.condition = 1.;
        store.stock = 3;
        s.settlements.buildings.push(store);
        assert_eq!(
            s.ship_surplus("oak", "ash", [100, 100], [-1, 5], 8, CaravanKind::Relief),
            0
        );
        assert_eq!(s.organisms[0].inv_food, 5);
        assert_eq!(s.settlements.buildings[0].stock, 3);
        assert_eq!(
            s.ship_surplus("oak", "ash", [100, 100], [120, 100], 8, CaravanKind::Relief),
            6
        );
        assert_eq!(s.organisms[0].inv_food, 1);
        assert_eq!(s.settlements.buildings[0].stock, 1);
        assert_eq!(s.economy.caravans.last().unwrap().amount, 6);
    }

    #[test]
    fn winter_exports_leave_each_neighborhood_and_household_supplied() {
        let mut s = Simulation::new(42);
        s.tick_count = 2 * crate::sim::config::SEASON_LENGTH;
        s.organisms.truncate(2);
        s.settlements.buildings.clear();
        for o in &mut s.organisms {
            o.lineage_id = "oak".into();
            o.energy = 0.9;
            o.health = 0.9;
            o.inv_food = 4;
        }
        s.organisms[1].energy = 0.3;
        for i in 0..2 {
            let mut b = Building::new(
                i,
                BuildingKind::Granary,
                100 + i as i32 * 10,
                100,
                Some("oak".into()),
                0,
            );
            b.condition = 1.;
            b.stock = 6;
            s.settlements.buildings.push(b);
        }
        assert_eq!(s.larders()["oak"].stock, 7);
        assert_eq!(
            s.ship_surplus("oak", "ash", [100, 100], [120, 100], 40, CaravanKind::Relief),
            7
        );
        assert!(s.settlements.buildings.iter().all(|b| b.stock == 4));
        assert_eq!((s.organisms[0].inv_food, s.organisms[1].inv_food), (2, 3));
        assert_eq!(s.larders()["oak"].stock, 0);
    }

    #[test]
    fn large_donor_keeps_a_public_reserve_and_food_for_its_hungry() {
        let mut l = Larder {
            pop: 100,
            hungry: 8,
            stock: 40,
            ..Default::default()
        };
        assert_eq!(l.exportable(), 7);
        l.stock = 32;
        assert_eq!(l.exportable(), 0);
    }

    #[test]
    fn a_raced_tribe_counts_as_starving_only_once_its_people_have_looked_for_food() {
        use crate::world::tiles::Tile;
        for (food, hungry) in [(true, 0), (false, 2)] {
            let mut s = Simulation::new(42);
            s.organisms.truncate(2);
            for y in 60..140 {
                for x in 60..140 {
                    let ripe = food && (x + y) % 5 == 0;
                    s.grid.set(x, y, if ripe { Tile::Food } else { Tile::Grass });
                }
            }
            for (o, x) in s.organisms.iter_mut().zip([98., 104.]) {
                (o.x, o.y, o.water_ticks) = (x, 100., 0);
                o.lineage_id = "oak".into();
                o.tools.clear();
                (o.inv_food, o.energy, o.inv_water, o.hydration) = (0, 0.45, 4, 1.0);
                (o.intent, o.journey, o.wander_target) = (None, None, None);
            }
            assert_eq!(s.larders()["oak"].hungry, 2, "before they look, food {food}");
            let spatial = crate::sim::spatial::SpatialIndex::build(&s.organisms, 10);
            s.carry_walks(255, &spatial);
            assert_eq!(s.larders()["oak"].hungry, hungry, "food {food}");
        }
    }
}
