//! A short account of a tribe's customs for its card: the few things its
//! people do most readily and the few they have learned to avoid, each told
//! as the situation they meet (tags read from the grouped perception key) and
//! the kind of thing they do about it.

use super::customs::Customs;
use std::collections::BTreeMap;

/// How many ways the card shows that a tribe takes readily, and how many it avoids.
const READILY: usize = 4;
const AVOIDED: usize = 2;
/// Values closer to nothing than this are not yet a custom worth telling.
const TOLD: f32 = 0.05;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Way {
    pub(crate) when: Vec<&'static str>,
    pub(crate) action: &'static str,
    pub(crate) value: f32,
}

/// The ways a tribe meets the world most readily, best first, and the ways it
/// has learned to avoid, worst first. Each kind of action is told once, in the
/// situation where the tribe holds it highest (or lowest), so the list shows
/// what the tribe does rather than one meal told four times.
pub(crate) fn ways_of(customs: &Customs) -> (Vec<Way>, Vec<Way>) {
    let mut best: BTreeMap<&'static str, (f32, &str)> = BTreeMap::new();
    let mut worst: BTreeMap<&'static str, (f32, &str)> = BTreeMap::new();
    for (situation, row) in customs {
        for &(action, value) in row {
            let kind = action_kind(usize::from(action));
            if best.get(kind).is_none_or(|&(v, _)| value > v) {
                best.insert(kind, (value, situation));
            }
            if worst.get(kind).is_none_or(|&(v, _)| value < v) {
                worst.insert(kind, (value, situation));
            }
        }
    }
    let told = |(kind, (value, situation)): (&'static str, (f32, &str))| Way {
        when: situation_tags(situation),
        action: kind,
        value,
    };
    let mut readily: Vec<Way> = best
        .into_iter()
        .filter(|(_, (v, _))| *v > TOLD)
        .map(told)
        .collect();
    readily.sort_by(|a, b| b.value.total_cmp(&a.value).then(a.action.cmp(b.action)));
    readily.truncate(READILY);
    let mut avoided: Vec<Way> = worst
        .into_iter()
        .filter(|(_, (v, _))| *v < -TOLD)
        .map(told)
        .collect();
    avoided.sort_by(|a, b| a.value.total_cmp(&b.value).then(a.action.cmp(b.action)));
    avoided.truncate(AVOIDED);
    (readily, avoided)
}

/// What a grouped perception key (`generalization_key`: `~` and nine
/// characters) says about the situation, as tags the card turns into words:
/// hunger, thirst, where food and water are, fire, sickness and wounds,
/// danger, a beast, dangerous ground. A situation with none of these is `calm`.
pub(crate) fn situation_tags(key: &str) -> Vec<&'static str> {
    let k = key.as_bytes();
    if k.len() != 10 || k[0] != b'~' {
        return Vec::new();
    }
    let mut tags = Vec::with_capacity(4);
    match k[1] {
        b'1' => tags.push("hungry"),
        b'2' => tags.push("starving"),
        _ => {}
    }
    match k[2] {
        b'1' => tags.push("thirsty"),
        b'2' => tags.push("parched"),
        _ => {}
    }
    tags.extend(place_tag(
        k[3],
        ["food_here", "food_north", "food_south", "food_east", "food_west"],
    ));
    tags.extend(place_tag(
        k[4],
        [
            "water_here",
            "water_north",
            "water_south",
            "water_east",
            "water_west",
        ],
    ));
    if k[5] == b'1' {
        tags.push("fire");
    }
    if k[6].is_ascii_digit() {
        let level = k[6] - b'0';
        match level % 3 {
            1 => tags.push("ailing"),
            2 => tags.push("sick"),
            _ => {}
        }
        match level / 3 {
            1 => tags.push("hurt"),
            2 => tags.push("badly_hurt"),
            _ => {}
        }
    }
    if k[7] == b'D' {
        tags.push("danger");
    }
    if k[8] == b'A' {
        tags.push("beast");
    }
    if matches!(k[9], b'H' | b'h') {
        tags.push("hazard");
    }
    if tags.is_empty() {
        tags.push("calm");
    }
    tags
}

fn place_tag(c: u8, tags: [&'static str; 5]) -> Option<&'static str> {
    match c {
        b'O' => Some(tags[0]),
        b'N' => Some(tags[1]),
        b'S' => Some(tags[2]),
        b'E' => Some(tags[3]),
        b'W' => Some(tags[4]),
        _ => None,
    }
}

/// The kind of thing an action is, for telling a custom in words. The first
/// actions every person has are named one by one; the thousands that follow
/// are told by the family they belong to.
pub(crate) fn action_kind(action: usize) -> &'static str {
    // In the order of `DIRECTIONS`.
    const WALK: [&str; 8] = [
        "walk_north",
        "walk_south",
        "walk_west",
        "walk_east",
        "walk_north_west",
        "walk_north_east",
        "walk_south_west",
        "walk_south_east",
    ];
    const FIRST: [&str; 31] = [
        "eat",
        "drink",
        "call_to_food",
        "raise_alarm",
        "challenge",
        "share_knowledge",
        "gather",
        "tend_fire",
        "groom",
        "rest",
        "dig",
        "forage",
        "dance",
        "sing",
        "reflect",
        "store_food",
        "scout",
        "mark_territory",
        "mine",
        "chop_wood",
        "fish",
        "quarry",
        "plant_tree",
        "clear_land",
        "dig_roots",
        "collect_water",
        "pick_berries",
        "harvest",
        "compost",
        "irrigate",
        "plant_crops",
    ];
    match action {
        0..=7 => WALK[action],
        8..=38 => FIRST[action - 8],
        39..=50 | 166..=180 | 536..=537 | 2580..=2629 | 3300..=3349 | 3720..=3769 => "build",
        51..=65 | 151..=165 | 1080..=1131 | 1200..=1249 | 3480..=3525 | 3780..=4124 | 5760..=5809 => "craft",
        66..=79
        | 126..=140
        | 421..=435
        | 501..=520
        | 1380..=1428
        | 2280..=2329
        | 3000..=3049
        | 3060..=3109
        | 3240..=3289
        | 3360..=3409
        | 4140..=4249
        | 4560..=4609
        | 5160..=5209 => "learn",
        80..=89 | 226..=245 | 386..=420 | 1260..=1310 | 2220..=2269 | 2340..=2389 | 2880..=2929 => "social",
        261..=275 | 486..=500 | 1620..=1668 | 5580..=5689 => "family",
        90..=95
        | 181..=190
        | 296..=315
        | 1560..=1608
        | 1740..=1790
        | 2640..=2689
        | 4680..=4729
        | 5100..=5149 => "govern",
        276..=295 | 1680..=1729 | 2700..=2749 | 3180..=3229 | 5220..=5269 | 5460..=5509 => "trade",
        96..=106 | 191..=200 | 436..=455 | 3660..=3709 => "fight",
        107..=116 | 221..=225 | 246..=260 | 1020..=1070 | 1320..=1369 | 3420..=3469 | 4620..=4669 => "care",
        117..=125 | 211..=220 | 900..=1011 | 1440..=1489 | 1800..=1849 | 4440..=4549 => "explore",
        201..=210
        | 456..=485
        | 521..=535
        | 1500..=1548
        | 2460..=2568
        | 2760..=2809
        | 3120..=3169
        | 3600..=3649
        | 5040..=5089 => "rites",
        316..=335 | 600..=649 | 720..=770 | 1860..=1909 | 2400..=2449 => "art",
        540..=589 | 2940..=2989 => "home",
        336..=385 | 1920..=2029 | 3540..=3589 | 4380..=4429 | 5280..=5329 => "farm",
        141..=150 | 1140..=1189 | 2820..=2869 | 5340..=5449 | 5820..=5929 => "cook",
        _ => "work",
    }
}

#[cfg(test)]
#[path = "customs_summary_tests.rs"]
mod tests;
