use std::collections::BTreeSet;
use std::ops::Deref;

/// 256 distinct band discovery names; `actions::resolved` asserts this holds.
pub const DISCOVERY_MASK_WORDS: usize = 4;
pub type DiscoveryMask = [u64; DISCOVERY_MASK_WORDS];

/// Discoveries that the per-tick body, mood and hunting code asks about by
/// name for every organism every tick. Looking each one up in the ordered
/// set costs a string comparison per tree level, so `Discoveries` keeps one
/// bit per name here and [`Discoveries::has`] reads the bit instead.
macro_rules! hot_discoveries {
    ($($variant:ident => $name:literal),+ $(,)?) => {
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(u8)]
        pub enum Hot {
            $($variant),+
        }

        /// Names indexed by [`Hot`]; the bit of a name is its index here.
        const HOT_NAMES: &[&str] = &[$($name),+];

        impl Hot {
            #[cfg(test)]
            const ALL: &'static [Hot] = &[$(Hot::$variant),+];

            /// The discovery name this bit stands for.
            #[cfg(test)]
            fn name(self) -> &'static str {
                HOT_NAMES[self as usize]
            }
        }
    };
}

hot_discoveries! {
    AnimalHides => "animal_hides",
    Axe => "axe",
    Borders => "borders",
    Cartography => "cartography",
    FoodPreservation => "food_preservation",
    Forestry => "forestry",
    Herbalism => "herbalism",
    Knife => "knife",
    Language => "language",
    Leatherwork => "leatherwork",
    Masonry => "masonry",
    Ritual => "ritual",
    RitualDance => "ritual_dance",
    SaltHarvesting => "salt_harvesting",
    Spear => "spear",
    StarCharts => "star_charts",
    StoneTools => "stone_tools",
    Territory => "territory",
    Textiles => "textiles",
    ToolMaking => "tool_making",
    Torch => "torch",
    Trap => "trap",
    Writing => "writing",
    Medicine => "medicine",
    Farm => "farm",
    Cooking => "cooking",
    Antibiotics => "antibiotics",
    Alchemy => "alchemy",
    MedicineLore => "medicine_lore",
    Poultice => "poultice",
    Foraging => "foraging",
    Fire => "fire",
    Shelter => "shelter",
}

/// What an organism has discovered. Reads go through `Deref` to the ordered
/// set; writes go through the methods here so a bit mask of the names that
/// action gates care about stays in step. Eligibility checks run for every
/// organism every tick and use the mask instead of looking each name up.
/// A second, smaller mask covers the names in [`Hot`].
///
/// Each discovery also carries the days since it was last used or taught:
/// learning it, using it again or passing it on sets the count back to zero.
/// What is forgotten is remembered as once known, so learning it again is not
/// a first.
#[derive(Clone, Debug, Default)]
pub struct Discoveries {
    set: BTreeSet<String>,
    mask: DiscoveryMask,
    hot: u64,
    known: Vec<u64>,
    idle: Vec<u8>,
    forgotten: Vec<u64>,
}

#[derive(Clone, Copy)]
struct NameInfo {
    id: u32,
    mask: Option<u16>,
    hot: Option<u8>,
}

struct Names {
    by_name: crate::hashing::FxHashMap<&'static str, NameInfo>,
    names: Vec<&'static str>,
}

fn names() -> &'static std::sync::Mutex<Names> {
    static NAMES: std::sync::OnceLock<std::sync::Mutex<Names>> = std::sync::OnceLock::new();
    NAMES.get_or_init(|| {
        std::sync::Mutex::new(Names {
            by_name: Default::default(),
            names: Vec::new(),
        })
    })
}

fn lock_names() -> std::sync::MutexGuard<'static, Names> {
    names().lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn name_info(name: &str) -> NameInfo {
    if let Some(&info) = lock_names().by_name.get(name) {
        return info;
    }
    let mask = crate::sim::actions::discovery_bit(name).map(|bit| bit as u16);
    let hot = HOT_NAMES.iter().position(|hot| *hot == name).map(|bit| bit as u8);
    let mut table = lock_names();
    if let Some(&info) = table.by_name.get(name) {
        return info;
    }
    let shared: &'static str = Box::leak(name.to_owned().into_boxed_str());
    let info = NameInfo {
        id: table.names.len() as u32,
        mask,
        hot,
    };
    table.names.push(shared);
    table.by_name.insert(shared, info);
    info
}

pub fn discovery_id(name: &str) -> u32 {
    name_info(name).id
}

pub fn discovery_name(id: u32) -> &'static str {
    lock_names().names[id as usize]
}

pub fn known_ids(bits: &[u64]) -> impl Iterator<Item = u32> + '_ {
    bits.iter().enumerate().flat_map(|(word, &w)| {
        let mut rest = w;
        std::iter::from_fn(move || {
            if rest == 0 {
                return None;
            }
            let bit = rest.trailing_zeros();
            rest &= rest - 1;
            Some(word as u32 * 64 + bit)
        })
    })
}

/// What a group of people know between them.
#[derive(Clone, Debug, Default)]
pub struct KnownBits(Vec<u64>);

impl KnownBits {
    pub fn add(&mut self, known: &Discoveries) {
        if self.0.len() < known.known.len() {
            self.0.resize(known.known.len(), 0);
        }
        for (all, &theirs) in self.0.iter_mut().zip(&known.known) {
            *all |= theirs;
        }
    }

    pub fn knows(&self, name: &str) -> bool {
        let id = discovery_id(name) as usize;
        self.0
            .get(id / 64)
            .is_some_and(|word| word & (1 << (id % 64)) != 0)
    }

    pub fn learn(&mut self, name: &str) {
        let id = discovery_id(name) as usize;
        if self.0.len() <= id / 64 {
            self.0.resize(id / 64 + 1, 0);
        }
        self.0[id / 64] |= 1 << (id % 64);
    }
}

impl Discoveries {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn mask(&self) -> &DiscoveryMask {
        &self.mask
    }

    /// Whether a name from [`Hot`] is known; the same answer as `contains`
    /// on its name, without walking the ordered set.
    #[inline]
    pub fn has(&self, name: Hot) -> bool {
        self.hot & (1 << name as u8) != 0
    }

    pub fn insert(&mut self, name: String) -> bool {
        let info = name_info(&name);
        let inserted = self.set.insert(name);
        if let Some(bit) = info.mask {
            self.mask[bit as usize / 64] |= 1 << (bit % 64);
        }
        if let Some(bit) = info.hot {
            self.hot |= 1 << bit;
        }
        let word = info.id as usize / 64;
        if self.known.len() <= word {
            self.known.resize(word + 1, 0);
        }
        self.known[word] |= 1 << (info.id % 64);
        if let Some(word) = self.forgotten.get_mut(word) {
            *word &= !(1 << (info.id % 64));
        }
        if self.idle.len() <= info.id as usize {
            self.idle.resize(info.id as usize + 1, 0);
        }
        self.idle[info.id as usize] = 0;
        inserted
    }

    /// The discovery was used or taught just now.
    pub fn touch(&mut self, id: u32) {
        if let Some(days) = self.idle.get_mut(id as usize) {
            *days = 0;
        }
    }

    /// Days pass without a use, for everything known.
    pub fn pass_days(&mut self, days: u8) {
        for unused in &mut self.idle {
            *unused = unused.saturating_add(days);
        }
    }

    /// What is known but has not been used or taught for `days` or more.
    pub fn unused_for(&self, days: u8) -> Vec<u32> {
        known_ids(&self.known)
            .filter(|&id| self.idle.get(id as usize).is_some_and(|&unused| unused >= days))
            .collect()
    }

    /// Lose a discovery to disuse, remembering that it was once known.
    pub fn forget(&mut self, name: &str) -> bool {
        let removed = self.remove(name);
        if removed {
            let id = discovery_id(name) as usize;
            if self.forgotten.len() <= id / 64 {
                self.forgotten.resize(id / 64 + 1, 0);
            }
            self.forgotten[id / 64] |= 1 << (id % 64);
        }
        removed
    }

    pub fn once_knew(&self, name: &str) -> bool {
        let id = discovery_id(name) as usize;
        self.forgotten
            .get(id / 64)
            .is_some_and(|word| word & (1 << (id % 64)) != 0)
    }

    /// Days unused for each known discovery, in the order the set lists them.
    /// Empty when everything is fresh.
    pub fn days_unused(&self) -> Vec<u8> {
        let days: Vec<u8> = self
            .set
            .iter()
            .map(|name| self.idle.get(discovery_id(name) as usize).copied().unwrap_or(0))
            .collect();
        if days.iter().all(|&d| d == 0) {
            return Vec::new();
        }
        days
    }

    pub fn forgotten(&self) -> Vec<String> {
        let mut names: Vec<String> = known_ids(&self.forgotten)
            .map(|id| discovery_name(id).to_string())
            .collect();
        names.sort_unstable();
        names
    }

    /// Put back what a save recorded beside the names themselves.
    pub fn restore(&mut self, days_unused: &[u8], forgotten: &[String]) {
        let ids: Vec<u32> = self.set.iter().map(|name| discovery_id(name)).collect();
        if ids.len() == days_unused.len() {
            for (id, &days) in ids.into_iter().zip(days_unused) {
                self.idle[id as usize] = days;
            }
        }
        for name in forgotten {
            let id = discovery_id(name) as usize;
            if self.contains(name) {
                continue;
            }
            if self.forgotten.len() <= id / 64 {
                self.forgotten.resize(id / 64 + 1, 0);
            }
            self.forgotten[id / 64] |= 1 << (id % 64);
        }
    }

    pub fn remove(&mut self, name: &str) -> bool {
        let removed = self.set.remove(name);
        if removed {
            let info = name_info(name);
            if let Some(bit) = info.mask {
                self.mask[bit as usize / 64] &= !(1 << (bit % 64));
            }
            if let Some(bit) = info.hot {
                self.hot &= !(1 << bit);
            }
            self.known[info.id as usize / 64] &= !(1 << (info.id % 64));
        }
        removed
    }

    pub fn clear(&mut self) {
        self.set.clear();
        self.mask = DiscoveryMask::default();
        self.hot = 0;
        self.known.clear();
        self.idle.clear();
        self.forgotten.clear();
    }

    /// Whether the body and everyday work ask about this discovery all the time.
    pub fn in_daily_use(name: &str) -> bool {
        HOT_NAMES.contains(&name)
    }

    pub fn known(&self) -> &[u64] {
        &self.known
    }

    #[inline]
    pub fn has_id(&self, id: u32) -> bool {
        self.known
            .get(id as usize / 64)
            .is_some_and(|word| word & (1 << (id % 64)) != 0)
    }

    pub fn unknown_to(&self, learner: &Discoveries) -> Vec<&'static str> {
        let missing: Vec<u64> = self
            .known
            .iter()
            .enumerate()
            .map(|(i, &mine)| mine & !learner.known.get(i).copied().unwrap_or(0))
            .collect();
        let mut names: Vec<&'static str> = known_ids(&missing).map(discovery_name).collect();
        names.sort_unstable();
        names
    }

    pub fn knows_all_of(&self, other: &Discoveries) -> bool {
        other
            .known
            .iter()
            .enumerate()
            .all(|(i, &theirs)| theirs & !self.known.get(i).copied().unwrap_or(0) == 0)
    }
}

impl Deref for Discoveries {
    type Target = BTreeSet<String>;

    fn deref(&self) -> &BTreeSet<String> {
        &self.set
    }
}

impl serde::Serialize for Discoveries {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.set.serialize(serializer)
    }
}

impl FromIterator<String> for Discoveries {
    fn from_iter<I: IntoIterator<Item = String>>(iter: I) -> Self {
        let mut discoveries = Self::new();
        for name in iter {
            discoveries.insert(name);
        }
        discoveries
    }
}

impl<'a> IntoIterator for &'a Discoveries {
    type Item = &'a String;
    type IntoIter = std::collections::btree_set::Iter<'a, String>;

    fn into_iter(self) -> Self::IntoIter {
        self.set.iter()
    }
}

impl Extend<String> for Discoveries {
    fn extend<I: IntoIterator<Item = String>>(&mut self, iter: I) {
        for name in iter {
            self.insert(name);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recomputed(discoveries: &Discoveries) -> DiscoveryMask {
        let mut mask = DiscoveryMask::default();
        for name in discoveries.iter() {
            if let Some(bit) = crate::sim::actions::discovery_bit(name) {
                mask[bit / 64] |= 1 << (bit % 64);
            }
        }
        mask
    }

    /// The bit for every hot name must agree with an ordered-set lookup of
    /// the same name after any mix of inserts, removals and clears.
    #[test]
    fn hot_bits_match_set_lookups_through_every_change() {
        let agrees = |discoveries: &Discoveries| {
            for &hot in Hot::ALL {
                assert_eq!(
                    discoveries.has(hot),
                    discoveries.contains(hot.name()),
                    "{} disagrees",
                    hot.name()
                );
                let id = discovery_id(hot.name());
                assert_eq!(discoveries.has_id(id), discoveries.contains(hot.name()));
                assert_eq!(discovery_name(id), hot.name());
            }
            for name in ["foraging", "pottery", "fire", "not-a-band-discovery"] {
                assert_eq!(discoveries.has_id(discovery_id(name)), discoveries.contains(name));
            }
            let listed: Vec<&str> = known_ids(discoveries.known()).map(discovery_name).collect();
            let mut listed = listed;
            listed.sort_unstable();
            assert!(listed.iter().copied().eq(discoveries.iter().map(String::as_str)));
            assert!(discoveries.knows_all_of(&discoveries.iter().cloned().collect()));
            let some: Discoveries = ["fire", "pottery"].iter().map(|n| n.to_string()).collect();
            let expected: Vec<&str> = discoveries
                .iter()
                .map(String::as_str)
                .filter(|n| !some.contains(*n))
                .collect();
            assert_eq!(discoveries.unknown_to(&some), expected);
            assert!(discoveries.unknown_to(discoveries).is_empty());
            assert!(Discoveries::new().knows_all_of(discoveries) == discoveries.is_empty());
        };
        let mut discoveries = Discoveries::new();
        agrees(&discoveries);
        // Cheap deterministic shuffle over every hot name plus unrelated ones.
        let mut names: Vec<&str> = Hot::ALL.iter().map(|hot| hot.name()).collect();
        names.extend(["foraging", "pottery", "fire", "not-a-band-discovery"]);
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        for _ in 0..2000 {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            let name = names[(state >> 8) as usize % names.len()];
            match (state >> 40) % 8 {
                0..=3 => {
                    discoveries.insert(name.to_string());
                }
                4..=6 => {
                    discoveries.remove(name);
                }
                _ => {
                    if (state >> 50).is_multiple_of(16) {
                        discoveries.clear();
                    }
                }
            }
            agrees(&discoveries);
        }
        let rebuilt: Discoveries = discoveries.iter().cloned().collect();
        agrees(&rebuilt);
        agrees(&discoveries.clone());
    }

    #[test]
    fn the_mask_follows_every_kind_of_change() {
        let mut discoveries = Discoveries::new();
        assert_eq!(*discoveries.mask(), DiscoveryMask::default());

        discoveries.insert("foraging".to_string());
        discoveries.insert("not-a-band-discovery".to_string());
        discoveries.extend(["pottery".to_string(), "dog".to_string()]);
        assert_eq!(*discoveries.mask(), recomputed(&discoveries));
        assert!(discoveries.mask().iter().any(|word| *word != 0));

        assert!(discoveries.remove("pottery"));
        assert!(!discoveries.remove("pottery"));
        assert_eq!(*discoveries.mask(), recomputed(&discoveries));

        let rebuilt: Discoveries = discoveries.iter().cloned().collect();
        assert_eq!(rebuilt.mask(), discoveries.mask());

        discoveries.clear();
        assert_eq!(*discoveries.mask(), DiscoveryMask::default());
        assert!(discoveries.is_empty());
    }
}
