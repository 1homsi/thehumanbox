use std::collections::BTreeMap;

/// What a person owns, carries and does for a living.
#[derive(Clone, Debug)]
pub struct Belongings {
    wealth: u32,
    specialty: Option<String>,
    water: u8,
    food: u8,
    wood: u8,
    stone: u8,
    load: u32,
    load_type: u8,
    tools: BTreeMap<String, u8>,
    /// Goods the land gave this person (clay, salt, ore, spice, ochre, fur), each
    /// held up to `LAND_GOOD_CAP`. They ride caravans between tribes; see
    /// `goods::LAND_GOODS`.
    goods: BTreeMap<String, u8>,
}

impl Default for Belongings {
    fn default() -> Self {
        Self {
            wealth: 5,
            specialty: None,
            water: 0,
            food: 0,
            wood: 0,
            stone: 0,
            load: 0,
            load_type: 0,
            tools: BTreeMap::new(),
            goods: BTreeMap::new(),
        }
    }
}

/// The reading, setting, adding and taking of one amount.
macro_rules! amount {
    ($name:ident: $type:ty, $set:ident, $add:ident, $take:ident) => {
        pub fn $name(&self) -> $type {
            self.$name
        }
        pub fn $set(&mut self, amount: $type) {
            self.$name = amount;
        }
        pub fn $add(&mut self, amount: $type) {
            self.$name = self.$name.saturating_add(amount);
        }
        pub fn $take(&mut self, amount: $type) {
            self.$name = self.$name.saturating_sub(amount);
        }
    };
}

impl Belongings {
    amount!(wealth: u32, set_wealth, earn, spend);
    amount!(water: u8, set_water, add_water, take_water);
    amount!(food: u8, set_food, add_food, take_food);
    amount!(wood: u8, set_wood, add_wood, take_wood);
    amount!(stone: u8, set_stone, add_stone, take_stone);

    /// The amount held of a staple, to change in place.
    pub(crate) fn staple_mut(&mut self, good: &str) -> Option<&mut u8> {
        Some(match good {
            "food" => &mut self.food,
            "water" => &mut self.water,
            "wood" => &mut self.wood,
            "stone" => &mut self.stone,
            _ => return None,
        })
    }

    /// The trade this person works at.
    pub fn specialty(&self) -> Option<&str> {
        self.specialty.as_deref()
    }
    pub fn set_specialty(&mut self, trade: Option<String>) {
        self.specialty = trade;
    }

    /// What this person is hauling, and its kind.
    pub fn load(&self) -> u32 {
        self.load
    }
    pub fn load_type(&self) -> u8 {
        self.load_type
    }
    pub fn set_load(&mut self, load: u32) {
        self.load = load;
    }
    pub(crate) fn lighten_load(&mut self, by: u32) {
        self.load = self.load.saturating_sub(by);
    }
    pub fn set_load_type(&mut self, kind: u8) {
        self.load_type = kind;
    }

    pub fn tools(&self) -> &BTreeMap<String, u8> {
        &self.tools
    }
    pub fn tools_mut(&mut self) -> &mut BTreeMap<String, u8> {
        &mut self.tools
    }
    pub fn goods(&self) -> &BTreeMap<String, u8> {
        &self.goods
    }
    pub fn goods_mut(&mut self) -> &mut BTreeMap<String, u8> {
        &mut self.goods
    }
}
