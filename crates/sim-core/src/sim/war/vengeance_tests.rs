use super::*;
use crate::organism::organism::Harm;
use crate::sim::actions::ctx::ActionCtx;
use crate::sim::actions::{diplomacy, emotion, legacy_death};
use crate::sim::simulation::Simulation;
use crate::sim::spatial::SpatialIndex;
use crate::sim::war::warfare::wars_tests::world;
use crate::sim::war::warfare::{establish_treaty_from, TreatyKind};

const MOURNER: usize = 0;
const DEAD: usize = 1;
const KILLER: usize = 10;
const FELLOW: usize = 11;
const VISITOR: usize = 20;

/// Ten people each of the hill, the river and the ford. A river man has killed the mourner's brother.
/// The visitor from the ford and one of the river stand by the mourner; the killer is far away.
fn killing(harm: Harm) -> Simulation {
    let mut sim = world(&[
        ("hill", 10, (30.0, 50.0)),
        ("river", 10, (90.0, 50.0)),
        ("ford", 10, (150.0, 50.0)),
    ]);
    *sim.war.scenario() = Default::default();
    sim.tribes.set_crowns(Default::default());
    sim.tick_count = 5_000;
    for o in &mut sim.organisms {
        o.org_trust.clear();
        o.partner_id = None;
        o.parent_id = format!("mother of {}", o.id);
        o.father_id = None;
    }
    let mother = sim.organisms[MOURNER].parent_id.clone();
    sim.organisms[DEAD].parent_id = mother;
    (sim.organisms[VISITOR].x, sim.organisms[VISITOR].y) = (30.0, 50.0);
    (sim.organisms[FELLOW].x, sim.organisms[FELLOW].y) = (31.0, 51.0);
    let killer = sim.organisms[KILLER].id;
    sim.organisms[DEAD].struck_by(harm, killer, 5_000);
    sim.organisms[DEAD].alive = false;
    sim.record_killing(DEAD, harm);
    sim
}

fn act(sim: &mut Simulation, who: usize, run: impl Fn(&mut ActionCtx) -> f32) -> f32 {
    let spatial = SpatialIndex::build(&sim.organisms, 10);
    let (x, y) = (sim.organisms[who].x as i32, sim.organisms[who].y as i32);
    run(&mut ActionCtx::new(sim, who, x, y, &spatial))
}

fn avenge(sim: &mut Simulation, who: usize) -> f32 {
    act(sim, who, |ctx| legacy_death::apply(492, ctx))
}

#[test]
fn vengeance_falls_on_the_killers_people_and_not_on_a_visitor() {
    let mut sim = killing(Harm::War);
    assert_eq!(
        sim.war.diplomacy().losses.len(),
        1,
        "only the close family keeps it"
    );
    assert!(avenge(&mut sim, MOURNER) > 0.0);
    assert!(sim.organisms[MOURNER].attitude_toward("river") < 0.0);
    assert_eq!(sim.organisms[MOURNER].attitude_toward("ford"), 0.0);
    assert_eq!(avenge(&mut sim, MOURNER), 0.0, "once for each death");
}

#[test]
fn nobody_without_a_loss_can_seek_it() {
    let mut sim = killing(Harm::War);
    assert_eq!(avenge(&mut sim, 2), 0.0);
    assert_eq!(sim.organisms[2].attitude_toward("river"), 0.0);
    assert_eq!(act(&mut sim, 2, |ctx| emotion::apply(395, ctx)), 0.0);
    assert_eq!(sim.organisms[2].attitude_toward("ford"), 0.0);
    for i in [FELLOW, VISITOR] {
        sim.organisms[i].x = 200.0;
    }
    assert_eq!(avenge(&mut sim, MOURNER), 0.0, "and nobody there answers for it");
    assert_eq!(sim.war.diplomacy().losses.len(), 1, "so it is still held");
}

#[test]
fn a_mourner_strikes_the_killer_before_anyone_else() {
    let mut sim = killing(Harm::War);
    (sim.organisms[KILLER].x, sim.organisms[KILLER].y) = (32.0, 52.0);
    let (killer, fellow) = (sim.organisms[KILLER].health, sim.organisms[FELLOW].health);
    assert!(avenge(&mut sim, MOURNER) > 0.0);
    assert!(sim.organisms[KILLER].health < killer);
    assert_eq!(sim.organisms[FELLOW].health, fellow);
    assert_eq!(
        sim.organisms[KILLER].conflict.last_blow(),
        Some(sim.organisms[MOURNER].id)
    );
}

#[test]
fn a_killer_nobody_saw_is_not_named() {
    let mut sim = killing(Harm::Fight);
    assert!(
        sim.war.diplomacy().losses[0].killer.is_some(),
        "their neighbours saw"
    );
    sim.war.scenario().losses.clear();
    sim.organisms[DEAD].x = 300.0;
    sim.record_killing(DEAD, Harm::Fight);
    assert_eq!(sim.war.diplomacy().losses[0].killer, None);
    assert_eq!(sim.war.diplomacy().losses[0].by, "river");
}

#[test]
fn a_loss_is_laid_to_rest_by_time_a_treaty_payment_or_the_killers_death() {
    let mut late = killing(Harm::War);
    late.tick_count = 5_000 + LOSS_LASTS;
    assert_eq!(avenge(&mut late, MOURNER), 0.0);
    late.tick_count = late.tick_count.next_multiple_of(DAY_LENGTH) + DAY_LENGTH / 2;
    late.tick_losses();
    assert!(late.war.diplomacy().losses.is_empty());

    let mut signed = killing(Harm::War);
    let now = signed.tick_count;
    let kind = TreatyKind::NonAggression;
    establish_treaty_from(
        (&mut signed.war, &mut signed.organisms),
        "hill",
        "river",
        kind,
        now,
        now + 9_000,
    );
    assert_eq!(avenge(&mut signed, MOURNER), 0.0);

    let mut paid = killing(Harm::War);
    paid.organisms[FELLOW].belongings.set_wealth(5);
    paid.organisms[MOURNER].belongings.set_wealth(0);
    assert!(act(&mut paid, FELLOW, |ctx| diplomacy::apply(92, ctx)) > 0.0);
    assert_eq!(
        (
            paid.organisms[FELLOW].belongings.wealth(),
            paid.organisms[MOURNER].belongings.wealth()
        ),
        (2, 3)
    );
    assert_eq!(avenge(&mut paid, MOURNER), 0.0);

    let mut dead = killing(Harm::War);
    dead.organisms[KILLER].alive = false;
    dead.organisms[KILLER].conflict.struck_by(None);
    dead.record_killing(KILLER, Harm::War);
    assert!(dead.war.diplomacy().losses.is_empty());
}

#[test]
fn the_fallen_of_a_battle_leave_their_family_a_loss_and_a_save_keeps_it() {
    let mut sim = killing(Harm::War);
    sim.war.scenario().losses.clear();
    sim.organisms[DEAD].alive = true;
    sim.organisms[DEAD].health = 0.01;
    let at = (30, 50);
    (sim.organisms[KILLER].x, sim.organisms[KILLER].y) = (30.0, 51.0);
    sim.war.mobilize(vec![crate::sim::war::warfare::Battle {
        id: "battle_1".into(),
        attackers: vec!["river".into()],
        defenders: vec!["hill".into()],
        attacker_orgs: vec![sim.organisms[KILLER].id.to_string()],
        defender_orgs: vec![sim.organisms[DEAD].id.to_string()],
        scale: crate::sim::war::warfare::BattleScale::Raid,
        location: at,
        started_tick: sim.tick_count,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 1,
        initial_d: 1,
    }]);
    let (mourner, killer) = (sim.organisms[MOURNER].id, sim.organisms[KILLER].id);
    sim.tick();
    let loss = sim.war.diplomacy().losses.iter().find(|l| l.mourner == mourner);
    assert_eq!(loss.and_then(|l| l.killer), Some(killer));

    let bytes = sim.to_save_state().to_bytes();
    let state = crate::sim::storage::persistence::SaveState::from_bytes(&bytes).expect("reads");
    let loaded = Simulation::from_save(sim.world_seed, state);
    assert_eq!(loaded.war.diplomacy().losses, sim.war.diplomacy().losses);
}

#[test]
fn what_is_kept_is_bounded() {
    let mut sim = killing(Harm::War);
    for _ in 0..LOSSES_KEPT * 2 {
        sim.record_killing(DEAD, Harm::War);
    }
    assert_eq!(sim.war.diplomacy().losses.len(), LOSSES_EACH);
}

#[test]
fn meeting_the_killers_people_ends_in_payment_or_reproach_at_either_speed() {
    for stride in [1, 256] {
        let meet = |wealth: u32, x: f32| {
            let mut sim = killing(Harm::War);
            for i in KILLER..VISITOR {
                sim.organisms[i].belongings.set_wealth(wealth);
                sim.organisms[i].traits.social_tendency = 0.9;
            }
            sim.organisms[MOURNER].traits.aggression = 0.9;
            sim.organisms[FELLOW].x = x;
            crate::sim::beat::set_span(stride);
            for turn in 1..=4_800 / stride {
                sim.tick_count = 5_000 + turn * stride;
                sim.tick_reckonings();
            }
            crate::sim::beat::set_span(1);
            sim.war.diplomacy().stats.clone()
        };
        let rich = meet(50, 31.0);
        assert_eq!(
            rich.blood_prices + rich.vengeance,
            1,
            "stride {stride}: settled once"
        );
        let poor = meet(0, 31.0);
        assert_eq!((poor.blood_prices, poor.vengeance), (0, 1), "stride {stride}");
        let apart = meet(0, 60.0);
        assert_eq!((apart.blood_prices, apart.vengeance), (0, 0), "stride {stride}");
    }
}

#[test]
fn nobody_pays_for_a_loss_a_treaty_has_settled() {
    let mut sim = killing(Harm::War);
    sim.organisms[FELLOW].belongings.set_wealth(5);
    assert!(sim.owed_blood_price(FELLOW, &[MOURNER]).is_some());
    let now = sim.tick_count;
    let kind = TreatyKind::NonAggression;
    establish_treaty_from(
        (&mut sim.war, &mut sim.organisms),
        "hill",
        "river",
        kind,
        now,
        now + 9_000,
    );
    assert_eq!(sim.war.diplomacy().losses.len(), 1, "not cleared away yet");
    assert_eq!(sim.owed_blood_price(FELLOW, &[MOURNER]), None);
    assert!(!sim.pay_blood_price(FELLOW, MOURNER));
    assert_eq!(sim.organisms[FELLOW].belongings.wealth(), 5);
}

#[test]
fn a_killer_who_dies_of_old_age_leaves_nothing_to_avenge() {
    let left = |old: bool| {
        let mut sim = killing(Harm::War);
        let killer = sim.organisms[KILLER].id;
        if old {
            sim.organisms[KILLER].age = sim.organisms[KILLER].max_age * 4;
        }
        sim.tick();
        let alive = sim.organisms.iter().any(|o| o.id == killer && o.alive);
        assert_eq!(alive, !old);
        sim.war.diplomacy().losses.len()
    };
    assert_eq!((left(false), left(true)), (1, 0));
}

#[test]
fn a_stone_does_not_take_the_blame_for_someone_already_dying() {
    let throw = |health: f32| {
        let mut sim = killing(Harm::War);
        for i in (0..KILLER).filter(|&i| i != DEAD) {
            sim.organisms[i].x = 200.0;
        }
        let (killer, fellow) = (sim.organisms[KILLER].id, sim.organisms[FELLOW].id);
        sim.organisms[FELLOW].update_attitude("hill", -0.6);
        let o = &mut sim.organisms[DEAD];
        (o.alive, o.health, o.x, o.y) = (true, health, 31.0, 50.0);
        act(&mut sim, FELLOW, |ctx| {
            crate::sim::actions::warfare::apply(193, ctx)
        });
        let by = sim.organisms[DEAD].conflict.last_blow();
        (by == Some(killer), by == Some(fellow))
    };
    assert_eq!(throw(0.0), (true, false));
    assert_eq!(throw(0.5), (false, true));
}
