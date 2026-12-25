use super::*;

#[test]
fn taxation_requires_an_enacted_law() {
    let mut g = Government::new("lineage".into(), GovernmentKind::Republic, 10);
    assert_eq!(g.effective_tax_rate(), 0.0);
    g.laws.push(Law {
        kind: LawKind::Taxation,
        enacted_tick: 20,
    });
    assert_eq!(g.effective_tax_rate(), g.tax_rate);
}

#[test]
fn a_raised_tax_rate_eases_back_to_the_usual_one_and_a_low_one_stays() {
    let mut g = Government::new("lineage".into(), GovernmentKind::Monarchy, 0);
    g.tax_rate = 0.5;
    g.ease_tax_rate(1);
    assert!((g.tax_rate - 0.465).abs() < 1e-6);
    g.ease_tax_rate(60);
    assert!((g.tax_rate - 0.15).abs() < 0.002, "settled at {}", g.tax_rate);
    g.tax_rate = 0.02;
    g.ease_tax_rate(60);
    assert_eq!(g.tax_rate, 0.02);
    let mut whole = Government::new("lineage".into(), GovernmentKind::Monarchy, 0);
    whole.tax_rate = 0.4;
    let mut split = whole.clone();
    whole.ease_tax_rate(2);
    split.ease_tax_rate(1);
    split.ease_tax_rate(1);
    assert_eq!(whole.tax_rate, split.tax_rate);
}

#[test]
fn a_government_saved_before_levies_were_limited_still_loads() {
    let mut saved = serde_json::to_value(Government::new("old".into(), GovernmentKind::Empire, 5)).unwrap();
    saved.as_object_mut().unwrap().remove("last_levy_cycle").unwrap();
    let g: Government = serde_json::from_value(saved).unwrap();
    assert_eq!(g.last_levy_cycle, None);
    assert_eq!(g.kind, GovernmentKind::Empire);
}

#[test]
fn constitutional_transition_preserves_institutional_state() {
    let mut g = Government::new("lineage".into(), GovernmentKind::Republic, 10);
    g.leader_id = Some("leader".into());
    g.council_ids = vec!["council-a".into(), "council-b".into()];
    g.laws.push(Law {
        kind: LawKind::Taxation,
        enacted_tick: 20,
    });
    g.tax_rate = 0.17;
    g.treasury = 840;
    g.conscription = true;

    g.transition_to(GovernmentKind::Democracy, 100);

    assert_eq!(g.kind, GovernmentKind::Democracy);
    assert_eq!(g.established_tick, 100);
    assert_eq!(g.leader_id.as_deref(), Some("leader"));
    assert_eq!(g.council_ids.len(), 2);
    assert!(g.has_law(LawKind::Taxation));
    assert_eq!(g.tax_rate, 0.17);
    assert_eq!(g.treasury, 840);
    assert!(g.conscription);
}
