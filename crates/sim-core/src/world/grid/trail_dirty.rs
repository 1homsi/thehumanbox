#[derive(Debug, Default)]
pub struct TrailDirty {
    cells: Vec<u32>,
    member: Vec<u64>,
}

impl TrailDirty {
    pub fn insert(&mut self, i: u32) -> bool {
        let (word, bit) = ((i / 64) as usize, 1u64 << (i % 64));
        if word >= self.member.len() {
            self.member.resize(word + 1, 0);
        }
        if self.member[word] & bit != 0 {
            return false;
        }
        self.member[word] |= bit;
        self.cells.push(i);
        true
    }

    pub fn contains(&self, i: u32) -> bool {
        self.member
            .get((i / 64) as usize)
            .is_some_and(|w| w & (1u64 << (i % 64)) != 0)
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn iter(&self) -> std::slice::Iter<'_, u32> {
        self.cells.iter()
    }

    pub fn retain(&mut self, mut keep: impl FnMut(&u32) -> bool) {
        let member = &mut self.member;
        self.cells.retain(|i| {
            let kept = keep(i);
            if !kept {
                member[(*i / 64) as usize] &= !(1u64 << (*i % 64));
            }
            kept
        });
    }
}

impl FromIterator<u32> for TrailDirty {
    fn from_iter<T: IntoIterator<Item = u32>>(iter: T) -> Self {
        let mut set = TrailDirty::default();
        for i in iter {
            set.insert(i);
        }
        set
    }
}

impl<'a> IntoIterator for &'a TrailDirty {
    type Item = &'a u32;
    type IntoIter = std::slice::Iter<'a, u32>;
    fn into_iter(self) -> Self::IntoIter {
        self.cells.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::TrailDirty;

    #[test]
    fn keeps_first_insertion_order_and_drops_repeats() {
        let mut set = TrailDirty::default();
        for i in [7, 3, 900, 3, 7, 64] {
            set.insert(i);
        }
        assert_eq!(set.iter().copied().collect::<Vec<_>>(), vec![7, 3, 900, 64]);
    }

    #[test]
    fn retain_frees_a_cell_to_be_added_again_at_the_end() {
        let mut set: TrailDirty = [1, 2, 3].into_iter().collect();
        set.retain(|&i| i != 2);
        assert!(!set.contains(2));
        assert!(set.insert(2));
        assert!(!set.insert(1));
        assert_eq!(set.iter().copied().collect::<Vec<_>>(), vec![1, 3, 2]);
    }

    #[test]
    fn matches_the_index_set_it_replaces() {
        let mut ours = TrailDirty::default();
        let mut theirs = crate::hashing::FxHashSet::<u32>::default();
        let mut x = 12345u32;
        for step in 0..20_000u32 {
            x = x.wrapping_mul(1_103_515_245).wrapping_add(12_345);
            let cell = (x >> 8) % 5_000;
            assert_eq!(ours.insert(cell), theirs.insert(cell));
            if step % 97 == 0 {
                ours.retain(|&i| i % 3 != step % 3);
                theirs.retain(|&i| i % 3 != step % 3);
            }
        }
        assert!(ours.iter().eq(theirs.iter()));
    }
}
