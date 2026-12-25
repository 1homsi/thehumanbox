use super::*;

#[test]
fn equal_wealth_has_no_inequality() {
    assert_eq!(gini(&mut [5, 5, 5, 5]), 0.0);
}

#[test]
fn one_person_holding_everything_is_the_extreme() {
    // Four people, one with all of it: G = 1 - 1/n = 0.75.
    let g = gini(&mut [0, 0, 0, 8]);
    assert!((g - 0.75).abs() < 1e-6, "gini {g}");
}

#[test]
fn degenerate_groups_are_equal() {
    assert_eq!(gini(&mut []), 0.0);
    assert_eq!(gini(&mut [7]), 0.0);
    assert_eq!(gini(&mut [0, 0, 0]), 0.0);
}

#[test]
fn small_tribes_are_left_out_and_order_is_fixed() {
    let mut purses = Vec::new();
    for (tribe, count) in [("b-tribe", 5usize), ("a-tribe", 4), ("tiny", 3)] {
        purses.extend((0..count).map(|i| (tribe, if i == 0 { 10 } else { 1 })));
    }
    let rows = wealth_gaps(purses.into_iter());
    let ids: Vec<&str> = rows.iter().map(|r| r.0.as_str()).collect();
    assert_eq!(ids, ["a-tribe", "b-tribe"]);
    assert!(rows.iter().all(|r| r.1 > 0.0));
}
