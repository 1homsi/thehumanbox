use super::*;

#[test]
fn only_a_local_maker_gets_paid_for_luxury_orders() {
    use crate::sim::simulation::Simulation;
    let mut s = Simulation::new(44);
    s.organisms.truncate(2);
    for o in &mut s.organisms {
        o.lineage_id = "carpentry".into();
        o.alive = true;
        o.age = 2000;
        o.max_age = 4000;
        o.home_x = 40.;
        o.home_y = 40.;
        o.y = 40.;
        o.belongings.set_wealth(8);
    }
    s.organisms[1].belongings.set_specialty(Some("carpenter".into()));
    s.organisms[1].x = 80.;
    assert!(commission(&mut s, 0, "rug"));
    assert!(!commission(&mut s, 0, "sofa"));
    s.organisms[0].belongings.set_wealth(9);
    assert!(!commission(&mut s, 0, "sofa"));
    s.organisms[1].x = 42.;
    assert!(commission(&mut s, 0, "sofa"));
    assert_eq!(
        (
            s.organisms[0].belongings.wealth(),
            s.organisms[1].belongings.wealth()
        ),
        (7, 10)
    );
    assert_eq!(s.economy.markets()["carpentry"].receipts, 2);
}
