use super::*;
use crate::organism::organism::Organism;
use crate::sim::simulation::Simulation;

fn camp(people: usize) -> Simulation {
    let mut sim = Simulation::new(23);
    sim.organisms.truncate(people);
    assert_eq!(sim.organisms.len(), people);
    let lineage = sim.organisms[0].lineage_id;
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        o.alive = true;
        o.x = 100.0 + i as f32;
        o.y = 100.0;
        o.max_age = 6000;
        o.age = 2400;
        o.lineage_id = lineage;
        o.parent_id = String::new();
        o.father_id = None;
        o.partner_id = None;
        o.belongings.tools_mut().clear();
        o.belongings.set_wood(0);
        o.belongings.set_stone(0);
    }
    sim
}

fn held(o: &Organism, gear: Gear) -> u8 {
    o.belongings.tools().get(gear.key()).copied().unwrap_or(0)
}

#[test]
fn someone_going_hunting_makes_the_weapon_they_know_from_what_they_carry() {
    let mut sim = camp(1);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    assert!(!sim.organisms[0].holds(Gear::Spear), "a spear nobody taught them");
    sim.organisms[0].discover("spear");
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    assert!(!sim.organisms[0].holds(Gear::Spear), "a spear from no wood");
    sim.organisms[0].belongings.set_wood(3);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    assert_eq!(held(&sim.organisms[0], Gear::Spear), 1);
    assert_eq!(
        sim.organisms[0].belongings.wood(),
        2,
        "a second spear was made for nothing"
    );
}

#[test]
fn someone_with_no_wood_makes_gear_from_what_a_neighbour_can_spare() {
    let mut sim = camp(2);
    sim.organisms[0].discover("spear");
    sim.organisms[1].belongings.set_wood(2);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    assert!(
        !sim.organisms[0].holds(Gear::Spear),
        "the neighbour had none to spare"
    );
    sim.organisms[1].belongings.set_wood(5);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Hunting);
    assert!(sim.organisms[0].holds(Gear::Spear));
    assert_eq!(
        (
            sim.organisms[0].belongings.wood(),
            sim.organisms[1].belongings.wood()
        ),
        (0, 4)
    );
}

#[test]
fn someone_with_wood_in_hand_arms_themselves_whatever_their_work() {
    let mut sim = camp(1);
    sim.organisms[0].discover("spear");
    sim.organisms[0].belongings.set_wood(1);
    crate::sim::people::gear::ready_gear(&mut sim, 0, Skill::Foraging);
    assert!(sim.organisms[0].holds(Gear::Spear));
}

#[test]
fn the_dead_leave_their_gear_to_family_before_tribe_and_to_nobody_far_away() {
    let mut sim = camp(4);
    let dead_id = sim.organisms[0].id.to_string();
    sim.organisms[2].parent_id = dead_id;
    sim.organisms[3].x = 200.0;
    assert!(sim.organisms[0].receive_gear(Gear::Axe, 13));
    assert!(sim.organisms[0].receive_gear(Gear::Net, 5));
    assert!(sim.organisms[2].receive_gear(Gear::Net, 0));
    sim.organisms[0].alive = false;
    sim.leave_gear_behind(0);
    assert_eq!(held(&sim.organisms[2], Gear::Axe), 1, "the child was passed over");
    assert_eq!(
        sim.organisms[2].gear_worn[Gear::Axe as usize],
        13,
        "it was made new"
    );
    assert_eq!(held(&sim.organisms[1], Gear::Net), 1, "the net went to waste");
    assert_eq!(held(&sim.organisms[2], Gear::Net), 1);
    assert!(!sim.organisms[0].holds(Gear::Axe) && !sim.organisms[0].holds(Gear::Net));
    assert!(!sim.organisms[3].holds(Gear::Axe) && !sim.organisms[3].holds(Gear::Net));
    assert_eq!(sim.people.gear_tally.passed_on, 2);
}

#[test]
fn a_death_in_the_world_passes_the_gear_on() {
    let mut sim = camp(2);
    sim.organisms[1].energy = 1.0;
    sim.organisms[1].hydration = 1.0;
    sim.organisms[1].health = 1.0;
    sim.organisms[0].receive_gear(Gear::Bow, 0);
    sim.organisms[0].health = -1.0;
    sim.tick();
    assert!(!sim.organisms[0].alive);
    assert!(sim.organisms[1].holds(Gear::Bow));
}

#[test]
fn a_world_from_before_gear_is_outfitted_once() {
    let mut sim = camp(2);
    sim.organisms[0].discover("spear");
    sim.organisms[0].discover("axe");
    sim.organisms[1].discover("axe");
    sim.organisms[1].age = 10;
    let mut old = serde_json::to_value(sim.to_save_state()).unwrap();
    old.as_object_mut().unwrap().remove("gear_is_real");
    let mut loaded = Simulation::from_save(23, serde_json::from_value(old).unwrap());
    assert!(loaded.organisms[0].holds(Gear::Spear) && loaded.organisms[0].holds(Gear::Axe));
    assert!(!loaded.organisms[0].holds(Gear::Net), "a net they never heard of");
    assert!(!loaded.organisms[1].holds(Gear::Axe), "a child was armed");

    loaded.organisms[0].lay_down_gear(Gear::Spear);
    loaded.organisms[0].gear_worn[Gear::Axe as usize] = 12;
    let again = Simulation::from_save(23, loaded.to_save_state());
    assert!(!again.organisms[0].holds(Gear::Spear), "a lost spear came back");
    assert_eq!(again.organisms[0].gear_worn[Gear::Axe as usize], 12);
}

/// Food landed by `casts` casts beside a shoal kept at `shoal` fish, and fish taken from it.
fn fishing(shoal: usize, casts: usize, outfit: impl Fn(&mut Organism)) -> (u64, usize) {
    use crate::organism::animal::{Animal, AnimalKind};
    let mut sim = camp(1);
    sim.wildlife.clear_animals();
    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
        sim.grid.set(100 + dx, 100 + dy, crate::world::tiles::Tile::Water);
    }
    outfit(&mut sim.organisms[0]);
    let (mut food, mut taken) = (0, 0);
    for _ in 0..casts {
        sim.wildlife.retain_animals(|a| a.alive);
        taken += shoal - sim.wildlife.animals().len().min(shoal);
        while sim.wildlife.animals().len() < shoal {
            let id = sim.wildlife.animals().len() + 1;
            sim.wildlife
                .release(Animal::new(id, 101.0, 100.0, AnimalKind::Fish));
        }
        sim.organisms[0].belongings.set_food(0);
        sim.organisms[0].water.set_weir(None);
        let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
        let mut ctx = crate::sim::actions::ctx::ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
        crate::sim::actions::resources::fish::apply(&mut ctx);
        food += u64::from(sim.organisms[0].belongings.food());
    }
    (food, taken - shoal)
}

#[test]
fn a_net_lands_more_than_knowing_of_nets_and_every_fish_comes_from_the_shoal() {
    let knows = |o: &mut Organism| {
        o.discover("net");
    };
    let holds = |o: &mut Organism| {
        o.discover("net");
        o.receive_gear(Gear::Net, 0);
        o.gear_worn = [0; KINDS];
    };
    let (known, _) = fishing(6, 50, knows);
    let (held, taken) = fishing(6, 50, holds);
    assert!(held > known + 10, "{held} against {known}");
    assert!(taken > 0);
    // With no shoal there is nothing for a net to sweep.
    assert_eq!(fishing(0, 50, holds).0, fishing(0, 50, knows).0);
}

fn work_at(sim: &mut Simulation, apply: fn(&mut crate::sim::actions::ctx::ActionCtx) -> f32) {
    let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
    let mut ctx = crate::sim::actions::ctx::ActionCtx::new(sim, 0, 100, 100, &spatial);
    apply(&mut ctx);
}

/// Wood felled in `swings` swings, each with a new axe if they hold one.
fn felling(swings: usize, outfit: fn(&mut Organism)) -> u32 {
    let mut sim = camp(1);
    sim.grid.set(100, 100, crate::world::tiles::Tile::Grass);
    let mut wood = 0;
    for _ in 0..swings {
        outfit(&mut sim.organisms[0]);
        work_at(&mut sim, crate::sim::actions::resources::chop_wood::apply);
        wood += u32::from(std::mem::take(
            sim.organisms[0].belongings.staple_mut("wood").unwrap(),
        ));
    }
    wood
}

#[test]
fn an_axe_in_hand_fells_more_than_knowing_of_axes() {
    let known = felling(60, |o| {
        o.discover("axe");
    });
    let held = felling(60, |o| {
        o.discover("axe");
        o.receive_gear(Gear::Axe, 0);
    });
    assert!(held > known + 30, "{held} against {known}");
}

#[test]
fn a_basket_brings_a_second_real_patch_and_wears_out() {
    use crate::world::tiles::Tile;
    let mut sim = camp(1);
    sim.organisms[0].receive_gear(Gear::Basket, 0);
    for _ in 0..400 {
        if !sim.organisms[0].holds(Gear::Basket) {
            break;
        }
        for (x, y) in [(100, 101), (101, 100)] {
            sim.grid.set(x, y, Tile::Food);
        }
        sim.organisms[0].belongings.set_food(0);
        work_at(&mut sim, crate::sim::actions::resources::forage_berries::apply);
        let left = [(100, 101), (101, 100)]
            .iter()
            .filter(|&&(x, y)| sim.grid.get(x, y) == Tile::Food)
            .count();
        // Both patches are cleared for two berries or more, or neither.
        let food = sim.organisms[0].belongings.food();
        assert!(
            (left == 0 && food >= 2) || (left == 2 && food == 0),
            "{left} {food}"
        );
    }
    assert!(!sim.organisms[0].holds(Gear::Basket));
    assert_eq!(sim.people.gear_tally.broken[Gear::Basket as usize], 1);
}

#[test]
fn a_net_or_basket_never_adds_more_than_there_is_room_for() {
    use crate::organism::animal::{Animal, AnimalKind};
    use crate::sim::actions::resources::{fish, forage_berries};
    use crate::world::tiles::Tile;
    for (gear, apply) in [
        (
            Gear::Net,
            fish::apply as fn(&mut crate::sim::actions::ctx::ActionCtx) -> f32,
        ),
        (Gear::Basket, forage_berries::apply),
    ] {
        // The most brought in with each amount of room, by hand and with the gear.
        let mut most = [[0u8; 5]; 2];
        for (with, most) in most.iter_mut().enumerate() {
            let mut sim = camp(1);
            for (room, most) in most.iter_mut().enumerate() {
                for _ in 0..150 {
                    sim.wildlife.replace_animals(
                        (1..=6)
                            .map(|id| Animal::new(id, 101.0, 100.0, AnimalKind::Fish))
                            .collect(),
                    );
                    for (dx, dy) in [(1, 0), (0, 1), (-1, 0), (0, -1)] {
                        let tile = if gear == Gear::Net {
                            Tile::Water
                        } else {
                            Tile::Food
                        };
                        sim.grid.set(100 + dx, 100 + dy, tile);
                    }
                    sim.grid.set(100, 100, Tile::Grass);
                    let o = &mut sim.organisms[0];
                    o.skills.set(Skill::Fishing, 1.0);
                    o.skills.set(Skill::Foraging, 1.0);
                    o.water.set_weir(None);
                    o.belongings.tools_mut().clear();
                    if with == 1 {
                        o.receive_gear(gear, 0);
                    }
                    let held = o.carry_max() as u8 - room as u8;
                    o.belongings.set_food(held);
                    work_at(&mut sim, apply);
                    *most = (*most).max(sim.organisms[0].belongings.food() - held);
                }
            }
        }
        let [by_hand, geared] = most;
        for room in 0..5 {
            assert!(
                geared[room] <= by_hand[room].max(room as u8),
                "{} with room for {room}: {by_hand:?} {geared:?}",
                gear.name()
            );
        }
        assert_eq!((by_hand[4], geared[4]), (2, 3), "{} was no help", gear.name());
    }
}

#[test]
fn every_piece_of_the_fallen_passes_on() {
    let mut sim = camp(3);
    sim.organisms[0].receive_gear(Gear::Spear, 3);
    sim.organisms[0].receive_gear(Gear::Spear, 0);
    sim.organisms[0].alive = false;
    take_from_the_fallen(&mut sim.organisms, 0, 1, 9);
    assert_eq!(held(&sim.organisms[1], Gear::Spear), 2, "the spare was lost");
    assert_eq!(sim.organisms[1].gear_worn[Gear::Spear as usize], 3);

    sim.organisms[2].x = 200.0;
    sim.organisms[0].receive_gear(Gear::Axe, 0);
    sim.organisms[0].receive_gear(Gear::Axe, 0);
    sim.leave_gear_behind(0);
    assert_eq!(held(&sim.organisms[1], Gear::Axe), 2, "nobody took the spare axe");
}

#[test]
fn those_who_fall_together_in_battle_leave_all_they_held() {
    use crate::sim::war::warfare::{Battle, BattleScale};
    let mut sim = camp(4);
    sim.wildlife.clear_animals();
    for (i, o) in sim.organisms.iter_mut().enumerate() {
        (o.energy, o.hydration, o.health) = (1.0, 1.0, if i < 2 { 0.01 } else { 1.0 });
    }
    sim.organisms[1].lineage_id = "hill".into();
    for gear in [Gear::Spear, Gear::Axe] {
        sim.organisms[0].receive_gear(gear, 0);
        sim.organisms[1].receive_gear(gear, 0);
    }
    let side = |i: usize| {
        (
            sim.organisms[i].lineage_id.to_string(),
            sim.organisms[i].id.to_string(),
        )
    };
    let (ours, theirs) = (side(0), side(1));
    sim.war.clear_battles();
    sim.war.mobilize(vec![Battle {
        id: "river-hill".into(),
        attackers: vec![ours.0],
        defenders: vec![theirs.0],
        attacker_orgs: vec![ours.1],
        defender_orgs: vec![theirs.1],
        scale: BattleScale::Skirmish,
        location: (100, 100),
        started_tick: 0,
        ended_tick: None,
        casualties_a: 0,
        casualties_d: 0,
        outcome: None,
        initial_a: 1,
        initial_d: 1,
    }]);
    sim.tick();
    assert!(!sim.organisms[0].alive && !sim.organisms[1].alive, "both fell");
    assert_eq!(sim.organisms[0].death_cause, "war");
    for gear in [Gear::Spear, Gear::Axe] {
        assert!(!sim.organisms[0].holds(gear) && !sim.organisms[1].holds(gear));
        let found = held(&sim.organisms[2], gear) + held(&sim.organisms[3], gear);
        assert_eq!(found, 2, "a {} was left on the field", gear.name());
    }
}
