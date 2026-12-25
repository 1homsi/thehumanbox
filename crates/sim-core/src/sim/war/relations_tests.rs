use super::*;

#[test]
fn memories_add_up_within_their_limit_and_fade_by_kind() {
    let mut r = Relations::default();
    for _ in 0..10 {
        r.remember("a", "b", MemoryKind::Raid, -0.25, 10);
    }
    assert!((r.weight("a", "b", MemoryKind::Raid) + 0.9).abs() < 1e-6);
    assert_eq!(r.count("a", "b", MemoryKind::Raid), 10);
    r.remember("a", "b", MemoryKind::Border, -0.2, 10);
    r.remember("a", "b", MemoryKind::LandTaken, -0.5, 10);
    assert_eq!(r.standing("a", "b"), -1.0);
    assert_eq!(r.standing("b", "a"), 0.0);
    for _ in 0..40 {
        r.fade();
    }
    assert_eq!(r.weight("a", "b", MemoryKind::Border), 0.0);
    let raid = r.weight("a", "b", MemoryKind::Raid);
    let land = r.weight("a", "b", MemoryKind::LandTaken);
    assert!(raid > -0.3 && raid < -0.15, "raid {raid}");
    assert!(land < -0.37, "land {land}");
    assert!((r.grievance("a", "b") + raid + land).abs() < 1e-6);
}

#[test]
fn the_ledger_round_trips_and_forgets_the_gone() {
    let mut r = Relations::default();
    r.remember("a", "b", MemoryKind::Trade, 0.1, 5);
    r.remember("b", "a", MemoryKind::Relief, 0.3, 6);
    r.remember("c", "a", MemoryKind::Marriage, 0.05, 7);
    let json = serde_json::to_string(&r).expect("serialises");
    let back: Relations = serde_json::from_str(&json).expect("deserialises");
    assert_eq!(back, r);
    let living: BTreeSet<String> = ["a".to_string(), "b".to_string()].into();
    let mut kept = back;
    kept.forget_gone(&living);
    assert_eq!(kept.len(), 2);
    assert_eq!(kept.others_of("b").collect::<Vec<_>>(), vec!["a"]);
}

#[test]
fn a_tribe_that_carries_on_under_another_name_keeps_its_memories() {
    let mut r = Relations::default();
    r.remember("old", "x", MemoryKind::Raid, -0.3, 1);
    r.remember("x", "old", MemoryKind::Trade, 0.1, 1);
    r.rename("old", "new");
    assert!(r.weight("new", "x", MemoryKind::Raid) < -0.29);
    assert!(r.weight("x", "new", MemoryKind::Trade) > 0.09);
    assert_eq!(r.memories("old", "x").len(), 0);
}
