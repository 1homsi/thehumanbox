use super::*;
use crate::sim::adapters::economy::{remit_pending_income_taxes, run, tick_economy};
use crate::sim::economy::ports::Age;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::{Government, GovernmentKind, Law, LawKind};

#[test]
fn subsistence_exemption_ends_with_the_slump() {
    let mut s = Simulation::new(17);
    s.organisms.truncate(2);
    for o in &mut s.organisms {
        o.alive = true;
        o.lineage_id = "poor".into();
        o.belongings.set_wealth(2);
    }
    s.organisms[1].belongings.set_wealth(12);
    let mut policies = HashMap::default();
    policies.insert(
        "poor".to_string(),
        Policy {
            tax_rate: 0.5,
            education: false,
            healthcare: false,
            safety_net: true,
            military_service: false,
            child_labour_ban: false,
            age: Age::Modern,
        },
    );
    s.economy.market_mut("poor").recession = true;
    assert_eq!(
        run(&mut s, |e, w| collect_income_taxes(e, w, &policies, &[2, 2], 240))["poor"],
        1
    );
    assert_eq!(s.organisms[0].belongings.wealth(), 2);
    s.economy.market_mut("poor").recession = false;
    assert_eq!(
        run(&mut s, |e, w| collect_income_taxes(e, w, &policies, &[2, 2], 480))["poor"],
        2
    );
    assert_eq!(s.organisms[0].belongings.wealth(), 1);
}

#[test]
fn gathered_output_is_required_for_private_income() {
    let mut sim = Simulation::new(71);
    let who = sim.organisms.iter().position(|org| org.alive).unwrap();
    let mut sell = |food: u8| {
        sim.organisms[who].belongings.set_food(food);
        let earner = sim.earner(who).unwrap();
        let income = claim_productive_income(&mut sim, who, "farmer", &earner, &[], 1);
        (income, sim.organisms[who].belongings.food())
    };
    assert_eq!(sell(0), (0, 0));
    assert_eq!(sell(1), (0, 1), "subsistence food must not be sold");
    assert_eq!(sell(3), (1, 2), "only the surplus food unit should be sold");
    assert_eq!(sell(2), (0, 2), "one unit must not mint income twice");
}

#[test]
fn tax_law_withholds_only_the_enacted_share_of_new_income_and_remits_once() {
    let mut sim = Simulation::new(72);
    for org in &mut sim.organisms {
        org.alive = false;
    }
    for org in sim.organisms.iter_mut().take(5) {
        org.alive = true;
        org.lineage_id = "taxed".into();
        org.belongings.set_specialty(Some("farmer".into()));
        org.belongings.set_food(3);
        org.belongings.set_wealth(100);
    }

    let mut government = Government::new("taxed".into(), GovernmentKind::Republic, 1);
    government.tax_rate = 0.2;
    government.laws.push(Law {
        kind: LawKind::Taxation,
        enacted_tick: 1,
    });
    sim.tribes.establish("taxed".into(), government);

    run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));

    assert_eq!(
        sim.organisms
            .iter()
            .take(5)
            .map(|org| org.belongings.wealth())
            .sum::<u32>(),
        504,
        "a 20% tax should withhold one of five new one-coin wages without touching savings"
    );
    assert_eq!(sim.tribes.governments()["taxed"].treasury, 0);
    assert_eq!(sim.tribes.governments()["taxed"].tax_receipts_pending, 1);

    run(&mut sim, |e, w| run_fiscal_cycle(e, w, 480));

    assert_eq!(
        sim.organisms
            .iter()
            .take(5)
            .map(|org| org.belongings.wealth())
            .sum::<u32>(),
        504
    );
    assert_eq!(sim.tribes.governments()["taxed"].treasury, 1);
    assert_eq!(sim.tribes.governments()["taxed"].tax_receipts_pending, 0);
    assert_eq!(remit_pending_income_taxes(&mut sim, "taxed"), 0);
    assert_eq!(sim.tribes.governments()["taxed"].treasury, 1);
}

#[test]
fn military_law_turns_treasury_funds_into_equipment_and_pay() {
    let mut sim = Simulation::new(73);
    for org in &mut sim.organisms {
        org.alive = false;
    }
    let soldier = &mut sim.organisms[0];
    soldier.alive = true;
    soldier.lineage_id = "guard".into();
    soldier.belongings.set_specialty(Some("soldier".into()));
    soldier.belongings.set_wealth(0);

    let mut government = Government::new("guard".into(), GovernmentKind::Republic, 1);
    government.treasury = 10;
    government.laws.push(Law {
        kind: LawKind::MilitaryService,
        enacted_tick: 1,
    });
    sim.tribes.establish("guard".into(), government);
    sim.tribes.enter_era("guard".into(), Era::Industrial);

    run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));

    assert!(sim.organisms[0].has_tool("rifle"));
    assert_eq!(sim.organisms[0].belongings.wealth(), 3);
    assert_eq!(sim.tribes.governments()["guard"].treasury, 3);
    assert!(sim.tribes.governments()["guard"].conscription);
}

#[test]
fn lid_short_never_splits_a_character() {
    // ASCII: a clean six-byte prefix.
    assert_eq!(lid_short("abcdefgh"), "abcdef");
    assert_eq!(lid_short("abc"), "abc");
    assert_eq!(lid_short(""), "");

    // Three-byte characters: `&lid[..6]` would have split the third one
    // and panicked. Six whole characters is 18 bytes.
    assert_eq!(
        lid_short("\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{7dcf}\u{7dcf}"),
        "\u{65e5}\u{672c}\u{8a9e}\u{306e}\u{7dcf}\u{7dcf}"
    );
    // Fewer than six characters must come back whole.
    assert_eq!(lid_short("\u{65e5}\u{672c}\u{8a9e}"), "\u{65e5}\u{672c}\u{8a9e}");

    // A mixed prefix: five ASCII then a three-byte character. The sixth
    // character spans bytes 5..8, so the old `&lid[..6]` split it and
    // panicked; six whole characters is "abcde日".
    assert_eq!(lid_short("abcde\u{65e5}\u{672c}"), "abcde\u{65e5}");
}

#[test]
fn a_child_labour_ban_ends_wages_for_teens() {
    for banned in [false, true] {
        let mut sim = Simulation::new(72);
        sim.organisms.truncate(2);
        for (org, age) in sim.organisms.iter_mut().zip([1200, 2000]) {
            org.alive = true;
            org.age = age;
            org.max_age = 4000;
            org.lineage_id = "mill".into();
            org.belongings.set_specialty(Some("farmer".into()));
            org.belongings.set_food(3);
            org.belongings.set_wealth(0);
        }
        let mut government = Government::new("mill".into(), GovernmentKind::Democracy, 1);
        if banned {
            government.laws.push(Law {
                kind: LawKind::ChildLabour,
                enacted_tick: 1,
            });
        }
        sim.tribes.establish("mill".into(), government);
        run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));
        assert_eq!(sim.organisms[0].belongings.wealth(), u32::from(!banned));
        assert_eq!(sim.organisms[0].belongings.food(), if banned { 3 } else { 2 });
        assert_eq!(sim.organisms[1].belongings.wealth(), 1);
    }
}

#[test]
fn a_child_labour_ban_ends_public_pay_for_teens_but_not_their_relief() {
    for (banned, trade) in [false, true]
        .into_iter()
        .flat_map(|b| ["teacher", "healer", "soldier"].map(|t| (b, t)))
    {
        let mut sim = Simulation::new(73);
        sim.organisms.truncate(1);
        let org = &mut sim.organisms[0];
        org.alive = true;
        (org.age, org.max_age) = (1200, 4000);
        org.lineage_id = "guard".into();
        org.belongings.set_specialty(Some(trade.into()));
        org.belongings.set_wealth(0);
        org.belongings.set_food(0);
        let mut government = Government::new("guard".into(), GovernmentKind::Republic, 1);
        government.treasury = 20;
        let mut laws = vec![
            LawKind::Education,
            LawKind::Healthcare,
            LawKind::MilitaryService,
            LawKind::SafetyNet,
        ];
        if banned {
            laws.push(LawKind::ChildLabour);
        }
        government.laws.extend(laws.into_iter().map(|kind| Law {
            kind,
            enacted_tick: 1,
        }));
        sim.tribes.establish("guard".into(), government);
        sim.tribes.enter_era("guard".into(), Era::Industrial);
        run(&mut sim, |e, w| run_fiscal_cycle(e, w, 240));
        assert_eq!(sim.organisms[0].belongings.wealth() == 1, banned, "{trade}");
        assert_eq!(
            sim.organisms[0].has_tool("rifle"),
            !banned && trade == "soldier",
            "{trade}"
        );
    }
}

#[test]
fn a_raced_call_pays_every_fiscal_cycle_it_covers() {
    let mut sim = Simulation::new(72);
    sim.organisms.truncate(1);
    let org = &mut sim.organisms[0];
    org.alive = true;
    (org.age, org.max_age) = (2000, 4000);
    org.lineage_id = "mill".into();
    org.belongings.set_specialty(Some("farmer".into()));
    org.belongings.set_food(4);
    org.belongings.set_wealth(0);
    // Ticks 952 to 1207 hold the cycles that end at 960 and 1200.
    sim.tick_count = 1207;
    crate::sim::beat::set_span(256);
    tick_economy(&mut sim, 1207);
    crate::sim::beat::set_span(1);
    assert_eq!(
        (
            sim.organisms[0].belongings.food(),
            sim.organisms[0].belongings.wealth()
        ),
        (2, 2)
    );
}
