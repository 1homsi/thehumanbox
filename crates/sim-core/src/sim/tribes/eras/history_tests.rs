use super::*;

#[test]
fn long_ages_add_full_residences_even_after_a_late_discovery() {
    let mut names = std::collections::BTreeSet::new();
    let mut durations = std::collections::BTreeSet::new();
    for base in super::super::LADDER
        .into_iter()
        .filter(|e| (Era::Universal..=Era::Confluence).contains(e))
    {
        let target = base.advance().unwrap();
        let mut progress = Progress::default();
        let entered = 123;
        let mut now = entered + base.minimum_stay();
        assert_eq!(progress.remaining(base, entered, entered), base.minimum_stay());
        for age in ages(base).unwrap() {
            assert!(names.insert(age.name));
            assert!(target.required_discoveries().contains(&age.discovery));
            assert!(!age.evidence().is_empty());
            assert_eq!(progress.next(base).unwrap().name, age.name);
            assert!(progress.advance(base, entered, now - 1, |_| true).is_none());
            assert!(progress.advance(base, entered, now, |_| false).is_none());
            now += 13 * DAY_LENGTH;
            progress
                .advance(base, entered, now, |d| d == age.discovery)
                .unwrap();
            let stay = progress.remaining(base, entered, now);
            assert_eq!(stay % DAY_LENGTH, 0);
            assert!((40..=60).contains(&(stay / DAY_LENGTH)));
            durations.insert(stay);
            progress = serde_json::from_value(serde_json::to_value(progress).unwrap()).unwrap();
            assert_eq!(progress.current(base).unwrap().name, age.name);
            now += stay;
            assert_eq!(progress.remaining(base, entered, now - 1), 1);
            assert!(!progress.finished(base, entered, now - 1));
        }
        assert_eq!(progress.index, if base <= Era::Eldritch { 7 } else { 6 });
        assert!(progress.finished(base, entered, now));
    }
    assert_eq!(names.len(), 100);
    assert!(durations.len() > 1);
    assert!(ages(Era::Starweave).is_none());
}

#[test]
fn space_ages_share_the_major_stay_and_survive_saves() {
    let mut names = std::collections::BTreeSet::new();
    for &base in super::super::LADDER
        .iter()
        .filter(|&&e| (Era::Space..=Era::Nebular).contains(&e))
    {
        let target = base.advance().unwrap();
        let mut progress = Progress::default();
        let entered = 123;
        let mut now = entered;
        for age in ages(base).unwrap() {
            assert!(names.insert(age.name));
            assert!(target.required_discoveries().contains(&age.discovery));
            now += progress.remaining(base, entered, now);
            assert!(progress.advance(base, entered, now - 1, |_| true).is_none());
            assert!(progress.advance(base, entered, now, |_| false).is_none());
            assert_eq!(
                progress
                    .advance(base, entered, now, |d| d == age.discovery)
                    .unwrap()
                    .name,
                age.name
            );
            progress = serde_json::from_value(serde_json::to_value(progress).unwrap()).unwrap();
            assert_eq!(progress.current(base).unwrap().name, age.name);
            assert!(!progress.finished(base, entered, now));
        }
        assert_eq!(progress.index, 2);
        now += progress.remaining(base, entered, now);
        assert_eq!(now - entered, base.minimum_stay());
        assert!(progress.finished(base, entered, now));
    }
    assert_eq!(names.len(), 40);
}

#[test]
fn delayed_modern_discoveries_preserve_each_stage_and_the_city_gate() {
    for base in [Era::Modern, Era::Information, Era::Atomic] {
        let entered = 1200;
        let mut now = entered + 2 * base.minimum_stay();
        let mut progress = Progress::default();
        for index in 1..=4 {
            assert!(progress.advance(base, entered, now, |_| false).is_none());
            assert!(progress.advance(base, entered, now, |_| true).is_some());
            assert_eq!(progress.index, index);
            assert_eq!(progress.remaining(base, entered, now), DAY_LENGTH);
            assert!(!progress.finished(base, entered, now + DAY_LENGTH - 1));
            now += DAY_LENGTH;
        }
        assert!(progress.finished(base, entered, now));
    }
}

#[test]
fn historical_eras_are_reachable_only_with_their_own_discovery() {
    let mut names = std::collections::BTreeSet::new();
    for &base in super::super::LADDER.iter() {
        let Some(sequence) = early_ages(base) else {
            continue;
        };
        let target = base.advance().unwrap();
        let mut progress = Progress::default();
        let mut now = 0;
        for a in sequence {
            assert!(names.insert(a.name));
            assert!(target.required_discoveries().contains(&a.discovery));
            now += progress.remaining(base, 0, now);
            assert!(progress.advance(base, 0, now, |_| false).is_none());
            assert_eq!(
                progress.advance(base, 0, now, |d| d == a.discovery).unwrap().name,
                a.name
            );
            assert!(progress.advance(base, 0, now, |_| true).is_none());
            assert!(!progress.finished(base, 0, now));
        }
        now += progress.remaining(base, 0, now);
        if let Some(city) = city_age(base) {
            assert!(names.insert(city.name));
            assert!(!progress.finished(base, 0, now));
            assert_eq!(progress.advance(base, 0, now, |_| true).unwrap().name, city.name);
            assert!(progress.remaining(base, 0, now) >= DAY_LENGTH);
            now += progress.remaining(base, 0, now);
            if let Some(age) = civic_successor(base) {
                assert!(names.insert(age.name));
                assert!(progress.advance(base, 0, now, |_| false).is_none());
                assert_eq!(progress.advance(base, 0, now, |_| true).unwrap().name, age.name);
                let saved = serde_json::to_string(&progress).unwrap();
                progress = serde_json::from_str(&saved).unwrap();
                assert_eq!(progress.current(base).unwrap().name, age.name);
                now += progress.remaining(base, 0, now);
            }
        }
        assert!(progress.finished(base, 0, now));
        let prior_city_stay = if civic_successor(base).is_some() {
            base.minimum_stay()
                .div_ceil(2)
                .max(crate::sim::config::SEASON_LENGTH * 2)
        } else {
            0
        };
        assert_eq!(
            now,
            4 * base.minimum_stay().div_ceil(4) + 3 * DAY_LENGTH + prior_city_stay
        );
    }
    assert_eq!(names.len(), 43);
}
