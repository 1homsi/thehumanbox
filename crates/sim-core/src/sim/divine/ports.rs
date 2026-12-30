use super::{peril::Peril, Divine};
use crate::hashing::FxHashMap;
use crate::intern::Sym;
use crate::world::tiles::Tile;
pub(crate) type Deaths = FxHashMap<String, std::collections::VecDeque<(u64, &'static str)>>;
pub(crate) struct Camp {
    pub at: (i32, i32),
    pub population: usize,
}
pub(crate) trait World: People + Tribes + Signs + Sized {}
pub(crate) trait Signs {
    fn divine(&self) -> &Divine;
    fn divine_mut(&mut self) -> &mut Divine;
    fn now(&self) -> u64;
    fn roll(&mut self) -> f32;
    fn offset(&mut self) -> i32;
    fn season(&self) -> &'static str;
    fn hard_winter(&self) -> bool;
    fn raining(&self) -> bool;
    fn drought(&self) -> bool;
    fn tile(&self, x: i32, y: i32) -> Tile;
    fn event(&mut self, kind: &str, name: &str, detail: &str);
    fn headline(&mut self, h: (u64, String));
    fn report(&mut self, code: &'static str, count: u32, name: Option<&str>);
}
pub(crate) trait Tribes {
    fn name_of(&self, l: &str) -> Option<String>;
    fn rename(&mut self, l: String, name: String);
    fn peak(&self, l: &str) -> u32;
    fn reached_iron(&self) -> bool;
    /// The furthest age any tribe is in, as `age_code` counts them.
    fn furthest_age(&self) -> u8;
    fn advanced(&self, l: &str) -> bool;
    fn age_code(&self, l: &str) -> u8;
    fn age_name(&self, l: &str) -> String;
    fn requirements(&self, l: &str) -> Option<&'static [&'static str]>;
    fn perils(&mut self) -> &mut FxHashMap<String, Peril>;
    fn deaths(&self) -> &Deaths;
    fn deaths_mut(&mut self) -> &mut Deaths;
    fn famine(&mut self, l: &str);
    fn camps(&self) -> impl Iterator<Item = (&Sym, Camp)>;
    fn population(&self, l: &str) -> usize;
}
pub(crate) trait Conflict {
    fn location(&self) -> (i32, i32);
    fn defender(&self) -> Option<&str>;
    fn ongoing(&self) -> bool;
    fn involves(&self, l: &str) -> bool;
}
pub(crate) trait Threat {
    fn alive(&self) -> bool;
    fn sleeping(&self) -> bool;
    fn hostile(&self) -> bool;
    fn monster(&self) -> bool;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
}
pub(crate) trait Shelter {
    fn owner(&self) -> Option<Sym>;
    fn shelters(&self, l: &str) -> bool;
    fn capacity(&self) -> usize;
}
pub(crate) trait People {
    type Person: Believer;
    type Beast: Threat;
    type Battle: Conflict;
    type Home: Shelter;
    fn people(&self) -> &[Self::Person];
    fn people_mut(&mut self) -> &mut [Self::Person];
    fn blessings(&mut self) -> (&Divine, &mut [Self::Person]);
    fn fallen(&self) -> impl Iterator<Item = &(String, u64)>;
    fn returned(&mut self, id: Sym);
    fn beasts(&self) -> &[Self::Beast];
    fn battles(&self) -> &[Self::Battle];
    fn homes(&self) -> &[Self::Home];
}
pub(crate) trait Feelings {
    fn hope(&self) -> f32;
    fn set_hope(&mut self, v: f32);
    fn fear_level(&self) -> f32;
    fn set_fear_level(&mut self, v: f32);
    fn awe(&self) -> f32;
    fn set_awe(&mut self, v: f32);
    fn piety(&self) -> f32;
    fn set_piety(&mut self, v: f32);
    fn gratitude(&self) -> f32;
    fn set_gratitude(&mut self, v: f32);
}
pub(crate) trait Health {
    fn energy(&self) -> f32;
    fn set_energy(&mut self, v: f32);
    fn hydration(&self) -> f32;
    fn set_hydration(&mut self, v: f32);
    fn health(&self) -> f32;
    fn set_health(&mut self, v: f32);
}
pub(crate) trait Believer: Health + Feelings {
    fn alive(&self) -> bool;
    fn revive(&mut self);
    fn name(&self) -> &str;
    fn id(&self) -> Sym;
    fn lineage_id(&self) -> Sym;
    fn x(&self) -> f32;
    fn y(&self) -> f32;
    fn age(&self) -> u32;
    fn max_age(&self) -> u32;
    fn elder(&self) -> bool;
    fn adult(&self) -> bool;
    fn fertile(&self) -> bool;
    fn female(&self) -> bool;
    fn priest(&self) -> bool;
    fn travelling(&self) -> bool;
    fn wander(&mut self, x: i32, y: i32);
    fn knows(&self, key: &str) -> bool;
    fn discover(&mut self, key: &str);
    fn think(&mut self, text: &str, tick: u64);
    fn voice(&mut self, key: String) -> bool;
    fn learned(&mut self, tick: u64, text: String);
    fn infection(&self) -> f32;
    fn diseased(&self) -> bool;
    fn fade(&mut self, n: f32);
    fn clear_infection(&mut self);
    fn set_boons(&mut self, boons: super::boons::Boons);
}
