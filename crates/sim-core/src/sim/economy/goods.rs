use super::ports::Age;
use serde::{Deserialize, Serialize};

pub(crate) fn currency_unit(age: Age) -> &'static str {
    match age {
        Age::PreStone | Age::Stone => "shells",
        Age::Bronze => "beads",
        Age::Iron | Age::Classical => "coins",
        Age::Medieval => "denarii",
        Age::Renaissance => "florins",
        Age::Industrial => "pounds",
        Age::Modern | Age::Information => "dollars",
        Age::Atomic => "credits",
        Age::Digital => "tokens",
        Age::Solar => "ergs",
        Age::Genetic => "creds",
        Age::Cyber => "synth",
        Age::Interstellar => "stars",
        _ => "essence",
    }
}

/// Standard equipment issued to publicly funded soldiers in each era.
/// Keeping this in the economy domain gives conscription actions and the
/// recurring fiscal cycle one source of truth for military procurement.
pub const MILITARY_EQUIPMENT_COST: u64 = 4;

pub(crate) fn military_issue(age: Age) -> &'static str {
    if age >= Age::Industrial {
        "rifle"
    } else if age >= Age::Renaissance {
        "musket"
    } else if age >= Age::Bronze {
        "sword"
    } else {
        "spear"
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PriceTable {
    pub food: u32,
    pub water: u32,
    pub wood: u32,
    pub stone: u32,
    pub iron: u32,
    pub cloth: u32,
    pub bread: u32,
}

impl PriceTable {
    pub(crate) fn for_age(age: Age) -> Self {
        match age {
            Age::PreStone | Age::Stone => PriceTable {
                food: 1,
                water: 1,
                wood: 1,
                stone: 1,
                iron: 0,
                cloth: 0,
                bread: 0,
            },
            Age::Bronze => PriceTable {
                food: 2,
                water: 1,
                wood: 1,
                stone: 1,
                iron: 0,
                cloth: 2,
                bread: 2,
            },
            Age::Iron => PriceTable {
                food: 2,
                water: 1,
                wood: 1,
                stone: 2,
                iron: 4,
                cloth: 2,
                bread: 2,
            },
            Age::Classical => PriceTable {
                food: 3,
                water: 1,
                wood: 2,
                stone: 3,
                iron: 5,
                cloth: 3,
                bread: 3,
            },
            Age::Medieval => PriceTable {
                food: 3,
                water: 1,
                wood: 2,
                stone: 3,
                iron: 6,
                cloth: 4,
                bread: 3,
            },
            Age::Renaissance => PriceTable {
                food: 4,
                water: 1,
                wood: 3,
                stone: 4,
                iron: 6,
                cloth: 5,
                bread: 4,
            },
            Age::Industrial => PriceTable {
                food: 5,
                water: 1,
                wood: 4,
                stone: 5,
                iron: 8,
                cloth: 4,
                bread: 4,
            },
            Age::Modern => PriceTable {
                food: 6,
                water: 2,
                wood: 5,
                stone: 6,
                iron: 9,
                cloth: 5,
                bread: 5,
            },
            Age::Information => PriceTable {
                food: 8,
                water: 3,
                wood: 6,
                stone: 7,
                iron: 10,
                cloth: 7,
                bread: 6,
            },
            _ => PriceTable {
                food: 10,
                water: 4,
                wood: 8,
                stone: 9,
                iron: 12,
                cloth: 9,
                bread: 8,
            },
        }
    }

    pub(crate) fn price_for(&self, age: Age, good: &str) -> u32 {
        match good {
            "food" => self.food,
            "water" => self.water,
            "wood" => self.wood,
            "stone" => self.stone,
            "iron" => self.iron,
            "cloth" => self.cloth,
            "bread" => self.bread,
            _ if is_land_good(good) => land_good_price(age, good),
            _ => tools_price(age, good),
        }
    }
}

pub const TRADABLE_TOOLS: &[&str] = &[
    "blended_spirit",
    "aged_spirit",
    "bottled_spirit",
    "spirit",
    "bottle",
    "preserved",
    "preserved_meat",
    "sausage",
    "ground",
    "cuts",
    "meat",
    "garment",
    "pattern",
    "article",
    "drink",
    "pastry",
    "coffee",
    "stock",
    "spear",
    "bow",
    "axe",
    "net",
    "fishing_hook",
    "basket",
];

/// Goods the land gives to the people who work it. A tribe makes the ones its
/// ground and water allow (clay in the marsh, salt on the coast, ore from the
/// mines, spice in the jungle, ochre in the badlands, furs in the cold), and
/// caravans carry them between tribes that lack them.
pub const LAND_GOODS: &[&str] = &["clay", "salt", "ore", "spice", "ochre", "fur"];

pub fn is_land_good(good: &str) -> bool {
    LAND_GOODS.contains(&good)
}

/// The era's price of one unit of a land good (before scarcity), rising with the era.
pub(crate) fn land_good_price(age: Age, good: &str) -> u32 {
    let base: u32 = match good {
        "clay" => 1,
        "salt" => 2,
        "ore" => 3,
        "spice" => 4,
        "ochre" => 2,
        "fur" => 3,
        _ => return 0,
    };
    base + (age as u32).min(8) / 2
}

pub(crate) fn tools_price(age: Age, good: &str) -> u32 {
    let base: u32 = match good {
        "blended_spirit" => 14,
        "aged_spirit" => 11,
        "bottled_spirit" => 9,
        "spirit" => 7,
        "bottle" => 5,
        "preserved" | "preserved_meat" => 7,
        "sausage" => 6,
        "ground" => 4,
        "cuts" => 4,
        "meat" => 3,
        "garment" => 9,
        "pattern" => 3,
        "article" => 10,
        "drink" => 5,
        "pastry" => 4,
        "coffee" => 3,
        "stock" => 3,
        "bow" | "net" => 5,
        "axe" => 4,
        "spear" => 3,
        "fishing_hook" | "basket" => 2,
        _ => 0,
    };
    if base == 0 {
        return 0;
    }
    base + (age as u32).min(8) / 2
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Trade {
    pub tick: u64,
    pub buyer_id: String,
    pub seller_id: String,
    pub good: String,
    pub amount: u32,
    pub price: u32,
}
