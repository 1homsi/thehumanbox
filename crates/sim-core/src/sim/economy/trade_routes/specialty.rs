use super::*;
use crate::sim::economy::goods::LAND_GOODS;
use std::collections::BTreeMap;

/// How often each tribe's specialty is looked at again.
pub const SPECIALTY_TICKS: u64 = 480;
/// A tribe holding fewer land goods than this has no specialty yet.
pub const SPECIALTY_MIN_GOODS: u32 = 12;
/// The good must make up at least this share (percent) of the tribe's land goods.
pub const SPECIALTY_SHARE_PERCENT: u32 = 50;
/// A specialised tribe finds its own good this much more often (capped at certainty).
pub const SPECIALTY_BONUS: f32 = 1.5;

/// The town name a specialty gives a tribe ("a mining town"), or None for an unknown good.
pub fn specialty_town(good: &str) -> Option<&'static str> {
    Some(match good {
        "ore" => "mining town",
        "salt" => "salt town",
        "clay" => "pottery town",
        "spice" => "spice town",
        "ochre" => "ochre town",
        "fur" => "fur town",
        _ => return None,
    })
}

impl Economy {
    /// The land good a tribe is known for, if it has a specialty.
    pub(crate) fn specialty_of(&self, tribe: &str) -> Option<&str> {
        self.specialties.get(tribe).map(String::as_str)
    }
}

/// Every `SPECIALTY_TICKS`, a tribe that holds most of its land goods in one kind becomes known
/// for it. The bonus applies when the people of that tribe find that good (see `yield_land_good`).
/// A tribe that gains a specialty is named in the chronicle.
pub(crate) fn update_specialties(economy: &mut Economy, world: &mut impl Market) {
    let tick = world.now();
    if tick == 0 || !crate::sim::beat::falls(tick, SPECIALTY_TICKS) {
        return;
    }
    let mut holdings: BTreeMap<String, BTreeMap<&'static str, u32>> = BTreeMap::new();
    for who in (0..world.count()).filter(|&who| world.alive(who)) {
        let tribe = world.tribe(who);
        if tribe.is_empty() {
            continue;
        }
        let entry = holdings.entry(tribe.to_string()).or_default();
        for &good in LAND_GOODS {
            *entry.entry(good).or_default() += world.stock(who, good);
        }
    }
    for (lineage, goods) in holdings {
        let total: u32 = goods.values().sum();
        let top = goods
            .iter()
            .max_by_key(|(good, count)| (**count, std::cmp::Reverse(**good)))
            .map(|(good, count)| (*good, *count));
        let specialty = top.filter(|&(_, count)| {
            total >= SPECIALTY_MIN_GOODS && count * 100 >= total * SPECIALTY_SHARE_PERCENT
        });
        match specialty {
            Some((good, _)) => {
                if economy.specialties.get(&lineage).map(String::as_str) != Some(good) {
                    economy.specialties.insert(lineage.clone(), good.to_string());
                    if let Some(town) = specialty_town(good) {
                        let name = world.tribe_name(&lineage);
                        world.event("trade", &name, &format!("{name} became known as a {town}"));
                    }
                }
            }
            None => {
                economy.specialties.remove(&lineage);
            }
        }
    }
    // Tribes with no people left lose their specialty.
    let living: BTreeSet<String> = (0..world.count())
        .filter(|&who| world.alive(who))
        .map(|who| world.tribe(who).to_string())
        .collect();
    economy.specialties.retain(|lineage, _| living.contains(lineage));
}
