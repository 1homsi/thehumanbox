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
