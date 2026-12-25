//! Grain sent to starving friends, and the tribute vassals pay.

use std::collections::{BTreeMap, BTreeSet};

use super::chebyshev;
use super::ports::{Diplomacy, Household, Households, Memory, Store, StoreKind, Stores, Tally};
use super::trade_routes::{send_cargo, CaravanKind, Market};
use super::Economy;
use crate::intern::Sym;
use crate::sim::cosmos::DAY_LENGTH;

/// Everything sending food to other tribes asks of the world.
pub(crate) trait Aid: Market + Stores + Households {}
impl<T: Market + Stores + Households> Aid for T {}

const RELIEF_STEP: u64 = DAY_LENGTH / 2;
const FAMINE_SHARE: f32 = 0.3;
const SPARE_FOOD: u8 = 1;

fn household_surplus(home: &Household, winter: bool) -> u8 {
    let reserve = SPARE_FOOD + u8::from(winter) + u8::from(home.energy < 0.5 || home.health < 0.5);
    home.held[0].saturating_sub(reserve)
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

pub(crate) fn tick_relief(economy: &mut Economy, world: &mut impl Aid) {
    let now = world.now();
    if now == 0 || !crate::sim::beat::lands(now, RELIEF_STEP, RELIEF_STEP / 2) {
        return;
    }
    let mut larders = larders(world);
    send_relief(economy, world, &mut larders);
    for _ in 0..crate::sim::beat::beats(now, DAY_LENGTH * TRIBUTE_EVERY_DAYS, RELIEF_STEP / 2) {
        send_tribute(economy, world, &mut larders);
    }
}

fn larders(world: &impl Aid) -> BTreeMap<String, Larder> {
    let winter = world.scarce_season();
    let mut larders: BTreeMap<String, Larder> = BTreeMap::new();
    for home in world.households() {
        let l = larders.entry(home.tribe.to_string()).or_default();
        l.pop += 1;
        l.sum.0 += f64::from(home.at.0);
        l.sum.1 += f64::from(home.at.1);
        l.hungry += usize::from(home.without_food && home.energy < 0.6);
        l.stock += u32::from(household_surplus(&home, winter));
    }
    for store in granaries(world) {
        if let Some(l) = store.tribe.and_then(|tribe| larders.get_mut(tribe.as_str())) {
            l.stock += store_surplus(store.stock, winter);
        }
    }
    let mut first: BTreeMap<Sym, u32> = BTreeMap::new();
    for town in world.towns() {
        let oldest = first.entry(town.tribe).or_insert(town.id);
        if town.id <= *oldest {
            *oldest = town.id;
            if let Some(l) = larders.get_mut(town.tribe.as_str()) {
                l.centre = Some(town.centre);
            }
        }
    }
    for l in larders.values_mut().filter(|l| l.centre.is_none()) {
        let n = l.pop.max(1) as f64;
        l.centre = Some([(l.sum.0 / n) as i32, (l.sum.1 / n) as i32]);
    }
    larders
}

/// The stores that keep grain.
fn granaries(world: &impl Stores) -> Vec<Store> {
    let mut stores = world.stores();
    stores.retain(|s| matches!(s.kind, StoreKind::Granary | StoreKind::Warehouse));
    stores
}

pub(super) fn befriends(
    world: &impl Diplomacy,
    donor: &str,
    needy: &str,
    moods: &BTreeMap<String, BTreeMap<Sym, f32>>,
) -> bool {
    let mood = moods.get(donor).and_then(|m| m.get(needy)).copied();
    world.same_side(donor, needy)
        || world.pledged_help(donor, needy)
        || world.opinion(donor, needy, mood.unwrap_or(0.0)) >= FRIENDLY
}

fn send_relief(economy: &mut Economy, world: &mut impl Aid, larders: &mut BTreeMap<String, Larder>) {
    let en_route: BTreeSet<String> = economy
        .caravans
        .iter()
        .filter(|c| c.kind == CaravanKind::Relief)
        .map(|c| c.receiver_lineage.clone())
        .collect();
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
    let moods = if needy.is_empty() {
        BTreeMap::new()
    } else {
        world.moods()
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
            .filter(|(d, _)| befriends(world, d, &needy, &moods))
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
        let sent = ship_surplus(
            economy,
            world,
            &donor,
            &needy,
            from,
            to,
            want,
            CaravanKind::Relief,
        );
        if sent == 0 {
            continue;
        }
        if let Some(l) = larders.get_mut(&donor) {
            l.stock = l.stock.saturating_sub(sent);
        }
        world.tally(Tally::Relief { food: sent });
        let line = format!(
            "\u{1F33E} The {} sent {sent} measures of grain to the starving {}.",
            world.named(&donor, "a tribe"),
            world.named(&needy, "a tribe")
        );
        world.event("milestone", "world", &line);
        world.headline(line);
    }
}

fn send_tribute(economy: &mut Economy, world: &mut impl Aid, larders: &mut BTreeMap<String, Larder>) {
    let mut owed = world.vassals();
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
        let sent = ship_surplus(
            economy,
            world,
            &vassal,
            &overlord,
            from,
            to,
            want,
            CaravanKind::Tribute,
        );
        if sent == 0 {
            continue;
        }
        if let Some(l) = larders.get_mut(&vassal) {
            l.stock = l.stock.saturating_sub(sent);
        }
        world.tally(Tally::Tribute);
        let detail = format!(
            "sent {sent} measures of grain as tribute to the {}",
            world.named(&overlord, "a tribe")
        );
        world.event("trade", &world.named(&vassal, "a tribe"), &detail);
    }
}

/// Reserve the exact contents of each source. A failed dispatch must
/// leave both household inventories and warehouse stocks untouched.
#[allow(clippy::too_many_arguments)]
fn ship_surplus(
    economy: &mut Economy,
    world: &mut impl Aid,
    lineage: &str,
    receiver: &str,
    from: [i32; 2],
    to: [i32; 2],
    want: u32,
    kind: CaravanKind,
) -> u32 {
    let winter = world.scarce_season();
    let mut stores = granaries(world);
    stores.retain(|s| s.stock > 0 && s.tribe.as_deref() == Some(lineage));
    stores.sort_unstable_by_key(|s| (std::cmp::Reverse(s.stock), s.id, s.index));
    let mut left = want;
    let mut grain = Vec::new();
    for store in stores {
        let take = store_surplus(store.stock, winter).min(left);
        if take > 0 {
            grain.push((store.index, take));
            left -= take;
        }
    }
    let mut carriers = world.households();
    carriers.retain(|home| home.tribe == lineage && home.held[0] > SPARE_FOOD);
    carriers.sort_unstable_by_key(|home| (std::cmp::Reverse(home.held[0]), home.who));
    let mut meals = Vec::new();
    for home in carriers {
        let take = u32::from(household_surplus(&home, winter)).min(left);
        if take > 0 {
            meals.push((home.who, take));
            left -= take;
        }
    }
    let sent = want - left;
    if sent == 0 || !send_cargo(economy, world, lineage, receiver, from, to, "food", sent, kind) {
        return 0;
    }
    for (store, take) in grain {
        world.draw(store, take);
    }
    for (who, take) in meals {
        world.take(who, "food", take);
    }
    sent
}

/// How a delivery changes what two tribes think of each other.
pub(super) fn remember_shipment(world: &mut impl Diplomacy, kind: CaravanKind, sender: &str, receiver: &str) {
    match kind {
        CaravanKind::Trade => world.remember_both(sender, receiver, Memory::Trade, 0.02),
        CaravanKind::Relief => {
            world.remember(receiver, sender, Memory::Relief, 0.3);
            world.remember(sender, receiver, Memory::Gift, 0.05);
        }
        CaravanKind::Tribute => {
            world.remember(sender, receiver, Memory::Tribute, -0.05);
            world.remember(receiver, sender, Memory::Tribute, 0.03);
        }
        CaravanKind::Supply => {
            world.tally(Tally::SupplyArrived);
            if sender != receiver {
                world.remember_both(sender, receiver, Memory::Trade, 0.02);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::adapters::economy::run;
    use crate::sim::settlements::buildings::{Building, BuildingKind};
    use crate::sim::simulation::Simulation;

    fn ship(s: &mut Simulation, to: [i32; 2], want: u32) -> u32 {
        run(s, |economy, world| {
            ship_surplus(
                economy,
                world,
                "oak",
                "ash",
                [100, 100],
                to,
                want,
                CaravanKind::Relief,
            )
        })
    }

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
        assert_eq!(ship(&mut s, [-1, 5], 8), 0);
        assert_eq!(s.organisms[0].inv_food, 5);
        assert_eq!(s.settlements.buildings[0].stock, 3);
        assert_eq!(ship(&mut s, [120, 100], 8), 6);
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
        assert_eq!(larders(&s)["oak"].stock, 7);
        assert_eq!(ship(&mut s, [120, 100], 40), 7);
        assert!(s.settlements.buildings.iter().all(|b| b.stock == 4));
        assert_eq!((s.organisms[0].inv_food, s.organisms[1].inv_food), (2, 3));
        assert_eq!(larders(&s)["oak"].stock, 0);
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
            assert_eq!(larders(&s)["oak"].hungry, 2, "before they look, food {food}");
            let spatial = crate::sim::spatial::SpatialIndex::build(&s.organisms, 10);
            s.carry_walks(255, &spatial);
            assert_eq!(larders(&s)["oak"].hungry, hungry, "food {food}");
        }
    }
}
