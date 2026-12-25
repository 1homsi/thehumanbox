//! Where gear comes from and where it goes (see `organism::gear`): people make
//! what their work needs before they set out, make one for a relative who has
//! none, and take up what the dead leave behind.

use crate::organism::gear::{Gear, KINDS, MOST_HELD};
use crate::organism::organism::Organism;
use crate::organism::skills::Skill;
use crate::sim::people::lessons::close_kin;
use crate::sim::simulation::Simulation;

/// How far from a body its gear is still found, in tiles.
const FOUND_WITHIN: f32 = 10.0;
/// How close a neighbour with wood or stone to spare must be, in tiles.
const NEIGHBOURS: i32 = 8;
/// What a neighbour keeps of their own.
const NEIGHBOUR_KEEPS: u8 = 2;

/// What work came to, split by whether the worker held gear for it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkCount {
    pub tries: u64,
    pub landed: u64,
    pub units: u64,
}

/// Counts since the world was started or loaded. Runtime only, for tests and probes.
#[derive(Clone, Debug, Default)]
pub struct GearTally {
    pub made: [u64; KINDS],
    pub broken: [u64; KINDS],
    /// Made for a relative.
    pub given: u64,
    /// Taken up from the dead.
    pub passed_on: u64,
    /// Work of each skill: without gear, then with it.
    pub work: [[WorkCount; 2]; 4],
    /// Catches people make of animals they come upon: without a weapon, then with one.
    pub passing: [WorkCount; 2],
}

impl GearTally {
    fn row(skill: Skill) -> Option<usize> {
        match skill {
            Skill::Hunting => Some(0),
            Skill::Fishing => Some(1),
            Skill::Woodcutting => Some(2),
            Skill::Foraging => Some(3),
            _ => None,
        }
    }
}

fn can_pay(o: &Organism, gear: Gear) -> bool {
    let (wood, stone) = gear.cost();
    o.inv_wood >= wood && o.inv_stone >= stone
}

impl Simulation {
    /// Makes one piece of `gear` from the maker's own wood and stone, for `wearer`.
    pub(crate) fn make_gear(&mut self, maker: usize, wearer: usize, gear: Gear) -> bool {
        if !can_pay(&self.organisms[maker], gear) || !self.organisms[wearer].receive_gear(gear, 0) {
            return false;
        }
        let (wood, stone) = gear.cost();
        let o = &mut self.organisms[maker];
        o.inv_wood -= wood;
        o.inv_stone -= stone;
        self.people.gear_tally.made[gear as usize] += 1;
        if wearer != maker {
            self.people.gear_tally.given += 1;
            let (id, name) = (
                self.organisms[maker].id.to_string(),
                self.organisms[maker].name.clone(),
            );
            let tick = self.tick_count;
            self.organisms[wearer].log_life_rel(
                tick,
                "family",
                format!("{name} made me a {}", gear.name()),
                Some(id),
                Some(name),
            );
        }
        true
    }

    /// Someone setting out to work without gear for it makes the best they know, from what they
    /// carry or what a neighbour of their tribe can spare. With wood of their own left they arm
    /// themselves too: anyone may meet game on the way.
    pub(crate) fn ready_gear(&mut self, idx: usize, skill: Skill) {
        if !self.organisms[idx].can_use_gear() {
            return;
        }
        if self.organisms[idx].gear_for(skill).is_none() {
            let known: Vec<Gear> = Gear::for_work(skill)
                .iter()
                .copied()
                .filter(|&g| self.organisms[idx].knows_gear(g))
                .collect();
            let own = known.iter().copied().find(|&g| can_pay(&self.organisms[idx], g));
            if let Some(gear) = own.or_else(|| known.into_iter().find(|&g| self.borrow_makings(idx, g))) {
                self.make_own(idx, gear);
            }
        }
        let o = &self.organisms[idx];
        if skill != Skill::Hunting && o.gear_for(Skill::Hunting).is_none() {
            let weapon = Gear::for_work(Skill::Hunting)
                .iter()
                .copied()
                .find(|&g| o.knows_gear(g) && can_pay(o, g));
            if let Some(weapon) = weapon {
                self.make_own(idx, weapon);
            }
        }
    }

    fn make_own(&mut self, idx: usize, gear: Gear) {
        if self.make_gear(idx, idx, gear) {
            self.learn_from_work(idx, Skill::Crafting, true, &[]);
        }
    }

    /// A neighbour of `idx`'s tribe with plenty hands over what `gear` still needs.
    fn borrow_makings(&mut self, idx: usize, gear: Gear) -> bool {
        let o = &self.organisms[idx];
        let (wood, stone) = gear.cost();
        let (wood, stone) = (wood.saturating_sub(o.inv_wood), stone.saturating_sub(o.inv_stone));
        let giver = self
            .organisms
            .iter()
            .enumerate()
            .filter(|&(i, n)| {
                i != idx
                    && n.alive
                    && n.lineage_id == o.lineage_id
                    && (wood == 0 || n.inv_wood >= wood + NEIGHBOUR_KEEPS)
                    && (stone == 0 || n.inv_stone >= stone + NEIGHBOUR_KEEPS)
            })
            .map(|(i, n)| ((n.x - o.x).abs().max((n.y - o.y).abs()) as i32, i))
            .filter(|&(distance, _)| distance <= NEIGHBOURS)
            .min();
        let Some((_, giver)) = giver else { return false };
        self.organisms[giver].inv_wood -= wood;
        self.organisms[giver].inv_stone -= stone;
        self.organisms[idx].inv_wood += wood;
        self.organisms[idx].inv_stone += stone;
        true
    }

    /// What `idx` fishes with: a net sweeps a shoal and is no use without one, a hook draws the odd fish anywhere.
    pub(crate) fn fishing_gear(&self, idx: usize) -> Option<Gear> {
        let o = &self.organisms[idx];
        if o.holds(Gear::Net) && self.fish_school_near(o.x, o.y) > 0 {
            Some(Gear::Net)
        } else {
            o.holds(Gear::Hook).then_some(Gear::Hook)
        }
    }

    /// Records a try at `skill`, and wears the gear that helped when it came to something.
    pub(crate) fn note_work(&mut self, idx: usize, skill: Skill, gear: Option<Gear>, units: u8) {
        if let Some(row) = GearTally::row(skill) {
            let count = &mut self.people.gear_tally.work[row][usize::from(gear.is_some())];
            count.tries += 1;
            count.landed += u64::from(units > 0);
            count.units += u64::from(units);
        }
        if let Some(gear) = gear.filter(|_| units > 0) {
            self.use_gear(idx, gear);
        }
    }

    pub(crate) fn use_gear(&mut self, idx: usize, gear: Gear) {
        if self.organisms[idx].wear_gear(gear) {
            self.people.gear_tally.broken[gear as usize] += 1;
            let tick = self.tick_count;
            self.organisms[idx].think(&format!("my {} broke", gear.name()), tick);
        }
    }

    /// What the dead held goes to whoever finds it: family first, then their
    /// tribe, then anyone near enough to come across it. Those with none come first, then those with
    /// room for a spare. What nobody near can carry is lost.
    pub(crate) fn leave_gear_behind(&mut self, dead: usize) {
        if !Gear::ALL.iter().any(|&g| self.organisms[dead].holds(g)) {
            return;
        }
        let (x, y) = (self.organisms[dead].x, self.organisms[dead].y);
        let body = &self.organisms[dead];
        let mut finders: Vec<(bool, bool, i32, usize)> = self
            .organisms
            .iter()
            .enumerate()
            .filter(|&(i, o)| i != dead && o.alive && o.can_use_gear())
            .filter_map(|(i, o)| {
                let distance = (o.x - x).abs().max((o.y - y).abs());
                (distance <= FOUND_WITHIN).then_some((
                    !close_kin(o, body),
                    o.lineage_id != body.lineage_id,
                    distance as i32,
                    i,
                ))
            })
            .collect();
        finders.sort_unstable();
        for gear in Gear::ALL {
            let (held, mut worn) = self.organisms[dead].lay_down_gear(gear);
            for _ in 0..held {
                let finder = (0..MOST_HELD).find_map(|most| {
                    finders
                        .iter()
                        .map(|&(_, _, _, i)| i)
                        .find(|&i| self.organisms[i].tools.get(gear.key()).copied().unwrap_or(0) <= most)
                });
                let Some(finder) = finder else { break };
                hand_over(&mut self.organisms, dead, finder, gear, worn, self.tick_count);
                self.people.gear_tally.passed_on += 1;
                worn = 0;
            }
        }
    }

    /// The set of gear a world saved before gear was real owes its people: what
    /// each grown person knows how to make and would have been using.
    pub(crate) fn outfit_everyone(&mut self) {
        for o in self.organisms.iter_mut().filter(|o| o.alive && o.can_use_gear()) {
            for skill in [
                Skill::Hunting,
                Skill::Fishing,
                Skill::Woodcutting,
                Skill::Foraging,
            ] {
                if o.gear_for(skill).is_some() {
                    continue;
                }
                let known = Gear::for_work(skill).iter().copied().find(|&g| o.knows_gear(g));
                if let Some(gear) = known {
                    o.receive_gear(gear, 0);
                }
            }
        }
    }
}

fn hand_over(organisms: &mut [Organism], dead: usize, finder: usize, gear: Gear, worn: u8, tick: u64) {
    let (id, name) = (organisms[dead].id.to_string(), organisms[dead].name.clone());
    let o = &mut organisms[finder];
    o.receive_gear(gear, worn);
    o.log_life_rel(
        tick,
        "inheritance",
        format!("took up the {} {name} left behind", gear.name()),
        Some(id),
        Some(name),
    );
}

/// The winner of a fight to the death takes the weapon of the fallen, spare and all, when they have none
/// like it. The rest is left for whoever finds it (see [`Simulation::leave_gear_behind`]).
pub(crate) fn take_from_the_fallen(organisms: &mut [Organism], dead: usize, victor: usize, tick: u64) {
    if !organisms[victor].alive {
        return;
    }
    for gear in [Gear::Bow, Gear::Spear] {
        if organisms[dead].holds(gear) && !organisms[victor].holds(gear) {
            let (held, worn) = organisms[dead].lay_down_gear(gear);
            hand_over(organisms, dead, victor, gear, worn, tick);
            for _ in 1..held {
                organisms[victor].receive_gear(gear, 0);
            }
            return;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::organism::Organism;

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
            o.tools.clear();
            o.inv_wood = 0;
            o.inv_stone = 0;
        }
        sim
    }

    fn held(o: &Organism, gear: Gear) -> u8 {
        o.tools.get(gear.key()).copied().unwrap_or(0)
    }

    #[test]
    fn someone_going_hunting_makes_the_weapon_they_know_from_what_they_carry() {
        let mut sim = camp(1);
        sim.ready_gear(0, Skill::Hunting);
        assert!(!sim.organisms[0].holds(Gear::Spear), "a spear nobody taught them");
        sim.organisms[0].discover("spear");
        sim.ready_gear(0, Skill::Hunting);
        assert!(!sim.organisms[0].holds(Gear::Spear), "a spear from no wood");
        sim.organisms[0].inv_wood = 3;
        sim.ready_gear(0, Skill::Hunting);
        sim.ready_gear(0, Skill::Hunting);
        assert_eq!(held(&sim.organisms[0], Gear::Spear), 1);
        assert_eq!(
            sim.organisms[0].inv_wood, 2,
            "a second spear was made for nothing"
        );
    }

    #[test]
    fn someone_with_no_wood_makes_gear_from_what_a_neighbour_can_spare() {
        let mut sim = camp(2);
        sim.organisms[0].discover("spear");
        sim.organisms[1].inv_wood = 2;
        sim.ready_gear(0, Skill::Hunting);
        assert!(
            !sim.organisms[0].holds(Gear::Spear),
            "the neighbour had none to spare"
        );
        sim.organisms[1].inv_wood = 5;
        sim.ready_gear(0, Skill::Hunting);
        assert!(sim.organisms[0].holds(Gear::Spear));
        assert_eq!((sim.organisms[0].inv_wood, sim.organisms[1].inv_wood), (0, 4));
    }

    #[test]
    fn someone_with_wood_in_hand_arms_themselves_whatever_their_work() {
        let mut sim = camp(1);
        sim.organisms[0].discover("spear");
        sim.organisms[0].inv_wood = 1;
        sim.ready_gear(0, Skill::Foraging);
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
            sim.organisms[0].inv_food = 0;
            sim.organisms[0].water.set_weir(None);
            let spatial = crate::sim::spatial::SpatialIndex::build(&sim.organisms, 10);
            let mut ctx = crate::sim::actions::ctx::ActionCtx::new(&mut sim, 0, 100, 100, &spatial);
            crate::sim::actions::resources::fish::apply(&mut ctx);
            food += u64::from(sim.organisms[0].inv_food);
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
            wood += u32::from(std::mem::take(&mut sim.organisms[0].inv_wood));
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
            sim.organisms[0].inv_food = 0;
            work_at(&mut sim, crate::sim::actions::resources::forage_berries::apply);
            let left = [(100, 101), (101, 100)]
                .iter()
                .filter(|&&(x, y)| sim.grid.get(x, y) == Tile::Food)
                .count();
            // Both patches are cleared for two berries or more, or neither.
            let food = sim.organisms[0].inv_food;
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
                        o.tools.clear();
                        if with == 1 {
                            o.receive_gear(gear, 0);
                        }
                        let held = o.carry_max() as u8 - room as u8;
                        o.inv_food = held;
                        work_at(&mut sim, apply);
                        *most = (*most).max(sim.organisms[0].inv_food - held);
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
}
