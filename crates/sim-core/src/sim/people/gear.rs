//! Where gear comes from and where it goes (see `organism::gear`): people make
//! what their work needs before they set out, make one for a relative who has
//! none, and take up what the dead leave behind.

use crate::organism::gear::{Gear, KINDS, MOST_HELD};
use crate::organism::organism::Organism;
use crate::organism::skills::Skill;
use crate::sim::people::lessons::close_kin;
use crate::sim::people::ports::*;
use crate::sim::people::skills::learn_from_work;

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
    o.wood() >= wood && o.stone() >= stone
}

/// Makes one piece of `gear` from the maker's own wood and stone, for `wearer`.
pub(crate) fn make_gear(world: &mut impl World, maker: usize, wearer: usize, gear: Gear) -> bool {
    if !can_pay(&world.people()[maker], gear) || !world.people_mut()[wearer].receive_gear(gear, 0) {
        return false;
    }
    let (wood, stone) = gear.cost();
    let o = &mut world.people_mut()[maker];
    o.take_wood(wood);
    o.take_stone(stone);
    world.life_mut().gear_tally.made[gear as usize] += 1;
    if wearer != maker {
        world.life_mut().gear_tally.given += 1;
        let (id, name) = (
            world.people()[maker].id.to_string(),
            world.people()[maker].name.clone(),
        );
        let tick = world.now();
        world.people_mut()[wearer].log_life_rel(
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
pub(crate) fn ready_gear(world: &mut impl World, idx: usize, skill: Skill) {
    if !world.people()[idx].can_use_gear() {
        return;
    }
    if world.people()[idx].gear_for(skill).is_none() {
        let known: Vec<Gear> = Gear::for_work(skill)
            .iter()
            .copied()
            .filter(|&g| world.people()[idx].knows_gear(g))
            .collect();
        let own = known.iter().copied().find(|&g| can_pay(&world.people()[idx], g));
        if let Some(gear) = own.or_else(|| known.into_iter().find(|&g| borrow_makings(world, idx, g))) {
            make_own(world, idx, gear);
        }
    }
    let o = &world.people()[idx];
    if skill != Skill::Hunting && o.gear_for(Skill::Hunting).is_none() {
        let weapon = Gear::for_work(Skill::Hunting)
            .iter()
            .copied()
            .find(|&g| o.knows_gear(g) && can_pay(o, g));
        if let Some(weapon) = weapon {
            make_own(world, idx, weapon);
        }
    }
}

fn make_own(world: &mut impl World, idx: usize, gear: Gear) {
    if make_gear(world, idx, idx, gear) {
        learn_from_work(world, idx, Skill::Crafting, true, &[]);
    }
}

/// A neighbour of `idx`'s tribe with plenty hands over what `gear` still needs.
fn borrow_makings(world: &mut impl World, idx: usize, gear: Gear) -> bool {
    let o = &world.people()[idx];
    let (wood, stone) = gear.cost();
    let (wood, stone) = (wood.saturating_sub(o.wood()), stone.saturating_sub(o.stone()));
    let giver = world
        .people()
        .iter()
        .enumerate()
        .filter(|&(i, n)| {
            i != idx
                && n.alive
                && n.lineage_id == o.lineage_id
                && (wood == 0 || n.wood() >= wood + NEIGHBOUR_KEEPS)
                && (stone == 0 || n.stone() >= stone + NEIGHBOUR_KEEPS)
        })
        .map(|(i, n)| ((n.x - o.x).abs().max((n.y - o.y).abs()) as i32, i))
        .filter(|&(distance, _)| distance <= NEIGHBOURS)
        .min();
    let Some((_, giver)) = giver else { return false };
    world.people_mut()[giver].take_wood(wood);
    world.people_mut()[giver].take_stone(stone);
    world.people_mut()[idx].add_wood(wood);
    world.people_mut()[idx].add_stone(stone);
    true
}

/// What `idx` fishes with: a net sweeps a shoal and is no use without one, a hook draws the odd fish anywhere.
pub(crate) fn fishing_gear(world: &impl World, idx: usize) -> Option<Gear> {
    let o = &world.people()[idx];
    if o.holds(Gear::Net) && world.fish_school_near(o.x, o.y) > 0 {
        Some(Gear::Net)
    } else {
        o.holds(Gear::Hook).then_some(Gear::Hook)
    }
}

/// Records a try at `skill`, and wears the gear that helped when it came to something.
pub(crate) fn note_work(world: &mut impl World, idx: usize, skill: Skill, gear: Option<Gear>, units: u8) {
    if let Some(row) = GearTally::row(skill) {
        let count = &mut world.life_mut().gear_tally.work[row][usize::from(gear.is_some())];
        count.tries += 1;
        count.landed += u64::from(units > 0);
        count.units += u64::from(units);
    }
    if let Some(gear) = gear.filter(|_| units > 0) {
        use_gear(world, idx, gear);
    }
}

pub(crate) fn use_gear(world: &mut impl World, idx: usize, gear: Gear) {
    if world.people_mut()[idx].wear_gear(gear) {
        world.life_mut().gear_tally.broken[gear as usize] += 1;
        let tick = world.now();
        world.people_mut()[idx].think(&format!("my {} broke", gear.name()), tick);
    }
}

/// What the dead held goes to whoever finds it: family first, then their
/// tribe, then anyone near enough to come across it. Those with none come first, then those with
/// room for a spare. What nobody near can carry is lost.
pub(crate) fn leave_gear_behind(world: &mut impl World, dead: usize) {
    if !Gear::ALL.iter().any(|&g| world.people()[dead].holds(g)) {
        return;
    }
    let (x, y) = (world.people()[dead].x, world.people()[dead].y);
    let body = &world.people()[dead];
    let mut finders: Vec<(bool, bool, i32, usize)> = world
        .people()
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
        let (held, mut worn) = world.people_mut()[dead].lay_down_gear(gear);
        for _ in 0..held {
            let finder = (0..MOST_HELD).find_map(|most| {
                finders
                    .iter()
                    .map(|&(_, _, _, i)| i)
                    .find(|&i| world.people()[i].tools().get(gear.key()).copied().unwrap_or(0) <= most)
            });
            let Some(finder) = finder else { break };
            let now = world.now();
            hand_over(world.people_mut(), dead, finder, gear, worn, now);
            world.life_mut().gear_tally.passed_on += 1;
            worn = 0;
        }
    }
}

/// The set of gear a world saved before gear was real owes its people: what
/// each grown person knows how to make and would have been using.
pub(crate) fn outfit_everyone(world: &mut impl World) {
    for o in world
        .people_mut()
        .iter_mut()
        .filter(|o| o.alive && o.can_use_gear())
    {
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
/// like it. The rest is left for whoever finds it (see [`leave_gear_behind`]).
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
#[path = "gear_tests.rs"]
mod tests;
