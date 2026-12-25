use super::*;
use crate::sim::test_support::person;

#[test]
fn the_indexed_kin_search_finds_the_same_transfers_as_the_full_scan() {
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut roll = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 40) as f32 / (1u64 << 24) as f32
    };
    let mut found = 0;
    for round in 0..20 {
        let mut organisms = Vec::new();
        for i in 0..400 {
            let lineage = format!("tribe-{}", (roll() * 3.0) as u32);
            let x = 100.0 + (roll() * 24.0).floor() + (roll() * 4.0).floor() * 0.25;
            let y = 80.0 + (roll() * 24.0).floor();
            let mut o = person(
                format!("o{round}-{i}"),
                &format!("o{i}"),
                &lineage,
                (x, y),
                0,
                20_000,
            );
            o.alive = roll() > 0.1;
            o.energy = roll();
            o.hydration = roll();
            o.gratitude = roll();
            organisms.push(o);
        }
        let fast = gratitude_transfers(&organisms, || {
            crate::sim::spatial::SpatialIndex::build(&organisms, 8)
        });
        assert_eq!(fast, gratitude_transfers_reference(&organisms));
        found += fast.len();
    }
    assert!(found > 0);
}
