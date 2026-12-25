//! Gear people make, own, use and wear out: spears, bows, axes, nets, hooks
//! and baskets. Each piece is counted in [`Organism::tools`] beside the other
//! things a person holds, so it is traded and shown like them. Only the piece
//! in use wears, one step for each catch, tree or picking it helped with, and
//! it breaks when its uses are spent.
//!
//! Knowing how a thing is made is not the same as holding one: the full help
//! goes to the hand that holds it.

use super::organism::Organism;
use super::skills::Skill;
use crate::sim::people::age_stage::AgeStage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gear {
    Spear,
    Bow,
    Axe,
    Net,
    Hook,
    Basket,
}

/// How many kinds of gear there are, and the size of a person's wear record.
pub const KINDS: usize = 6;
/// The piece in use and one spare to hand on or trade.
pub const MOST_HELD: u8 = 2;

impl Gear {
    pub const ALL: [Gear; KINDS] = [
        Gear::Spear,
        Gear::Bow,
        Gear::Axe,
        Gear::Net,
        Gear::Hook,
        Gear::Basket,
    ];

    /// The name it is held under in [`Organism::tools`].
    pub fn key(self) -> &'static str {
        match self {
            Gear::Spear => "spear",
            Gear::Bow => "bow",
            Gear::Axe => "axe",
            Gear::Net => "net",
            Gear::Hook => "fishing_hook",
            Gear::Basket => "basket",
        }
    }

    pub fn from_key(key: &str) -> Option<Gear> {
        Gear::ALL.into_iter().find(|g| g.key() == key)
    }

    /// How a person speaks of it.
    pub fn name(self) -> &'static str {
        match self {
            Gear::Hook => "hook and line",
            other => other.key(),
        }
    }

    /// The discovery that teaches how to make it.
    pub fn craft(self) -> &'static str {
        match self {
            Gear::Hook => "fishing-hook",
            other => other.key(),
        }
    }

    /// Wood and stone one piece takes.
    pub fn cost(self) -> (u8, u8) {
        match self {
            Gear::Axe => (1, 1),
            Gear::Bow | Gear::Net => (2, 0),
            Gear::Spear | Gear::Hook | Gear::Basket => (1, 0),
        }
    }

    /// How many catches, trees or pickings it lasts: one to two ordinary lives' worth. Most people
    /// land a handful of catches and fell a dozen trees in a lifetime, while someone who lives by
    /// the work wears out several.
    pub fn uses(self) -> u8 {
        match self {
            Gear::Hook | Gear::Spear => 8,
            Gear::Bow | Gear::Net => 12,
            Gear::Basket => 16,
            Gear::Axe => 20,
        }
    }

    /// The gear that helps with a kind of work, best first.
    pub fn for_work(skill: Skill) -> &'static [Gear] {
        match skill {
            Skill::Hunting => &[Gear::Bow, Gear::Spear],
            Skill::Fishing => &[Gear::Net, Gear::Hook],
            Skill::Woodcutting => &[Gear::Axe],
            Skill::Foraging => &[Gear::Basket],
            _ => &[],
        }
    }
}

impl Organism {
    pub fn holds(&self, gear: Gear) -> bool {
        self.has_tool(gear.key())
    }

    pub fn knows_gear(&self, gear: Gear) -> bool {
        self.knowledge.discoveries().contains(gear.craft())
            || (gear == Gear::Hook && self.knowledge.discoveries().contains("fishing-line"))
    }

    /// The best piece this person holds for a kind of work.
    pub fn gear_for(&self, skill: Skill) -> Option<Gear> {
        Gear::for_work(skill).iter().copied().find(|&g| self.holds(g))
    }

    /// Old enough to be trusted with a blade or a net.
    pub fn can_use_gear(&self) -> bool {
        !matches!(self.age_stage(), AgeStage::Infant | AgeStage::Child)
    }

    /// Takes one new piece, or one already worn by `worn` uses. `false` when their hands are full of them.
    /// The wear of a spare adds to that of the piece in hand; two pieces with only one's use left make one.
    pub fn receive_gear(&mut self, gear: Gear, worn: u8) -> bool {
        let held = self.belongings.tools().get(gear.key()).copied().unwrap_or(0);
        if held >= MOST_HELD {
            return false;
        }
        let in_hand = if held == 0 {
            0
        } else {
            self.gear_worn[gear as usize]
        };
        let worn = in_hand + worn.min(gear.uses() - 1);
        if worn >= gear.uses() {
            self.gear_worn[gear as usize] = worn - gear.uses();
            return true;
        }
        self.gear_worn[gear as usize] = worn;
        self.belongings
            .tools_mut()
            .insert(gear.key().to_string(), held + 1);
        true
    }

    /// Gives up every piece of `gear`: how many there were, and how worn the one in use was.
    pub fn lay_down_gear(&mut self, gear: Gear) -> (u8, u8) {
        let held = self.belongings.tools_mut().remove(gear.key()).unwrap_or(0);
        (held, std::mem::take(&mut self.gear_worn[gear as usize]))
    }

    /// One use of the piece in hand. `true` when that broke it.
    pub fn wear_gear(&mut self, gear: Gear) -> bool {
        let held = self.belongings.tools().get(gear.key()).copied().unwrap_or(0);
        if held == 0 {
            return false;
        }
        let worn = &mut self.gear_worn[gear as usize];
        *worn = worn.saturating_add(1);
        if *worn < gear.uses() {
            return false;
        }
        *worn = 0;
        if held == 1 {
            self.belongings.tools_mut().remove(gear.key());
        } else {
            self.belongings
                .tools_mut()
                .insert(gear.key().to_string(), held - 1);
        }
        true
    }

    /// The bow or spear a fighter without an issued weapon fights with.
    pub fn own_weapon(&self) -> Option<Gear> {
        let issued = ["rifle", "musket", "sword", "iron_sword"];
        if issued.iter().any(|weapon| self.has_tool(weapon)) {
            return None;
        }
        self.gear_for(Skill::Hunting)
    }

    /// What a weapon adds to the odds of a catch in passing. Someone who only
    /// knows spears hunts with sharpened stones, like anyone with stone tools.
    pub fn hunting_edge(&self) -> f32 {
        if self.gear_for(Skill::Hunting).is_some() {
            0.22
        } else {
            self.unarmed_edge()
        }
    }

    /// What someone with no weapon in hand adds to those odds.
    pub fn unarmed_edge(&self) -> f32 {
        if self.knowledge.discoveries().contains("stone_tools")
            || self.knowledge.discoveries().contains("spear")
        {
            0.12
        } else if self.knowledge.discoveries().contains("hunt") {
            0.06
        } else {
            0.0
        }
    }

    /// What a weapon adds to a blow against an attacking beast.
    pub fn defence_edge(&self) -> f32 {
        if self.gear_for(Skill::Hunting).is_some() {
            0.20
        } else if ["spear", "bow", "hunting"]
            .iter()
            .any(|known| self.knowledge.discoveries().contains(*known))
        {
            0.10
        } else {
            0.0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::organism::traits::Traits;

    fn person() -> Organism {
        let mut o = Organism::new(
            "p",
            "p".into(),
            0.0,
            0.0,
            0,
            String::new(),
            "clan",
            4000,
            Traits::default(),
        );
        o.age = 1800;
        o
    }

    #[test]
    fn every_piece_breaks_after_its_uses_and_the_spare_starts_fresh() {
        for gear in Gear::ALL {
            let mut o = person();
            assert!(o.receive_gear(gear, 0) && o.receive_gear(gear, 0));
            assert!(!o.receive_gear(gear, 0), "a third {}", gear.name());
            for piece in 0..2 {
                for _ in 1..gear.uses() {
                    assert!(!o.wear_gear(gear));
                }
                assert!(o.wear_gear(gear), "{} {piece} outlived its uses", gear.name());
            }
            assert!(!o.holds(gear) && !o.wear_gear(gear));
            assert_eq!(o.gear_worn, [0; KINDS]);
        }
    }

    #[test]
    fn holding_a_weapon_beats_knowing_of_one() {
        let mut o = person();
        let bare = (o.hunting_edge(), o.defence_edge());
        o.discover("spear");
        let knows = (o.hunting_edge(), o.defence_edge());
        o.receive_gear(Gear::Spear, 0);
        let holds = (o.hunting_edge(), o.defence_edge());
        assert!(bare.0 < knows.0 && knows.0 < holds.0);
        assert!(bare.1 < knows.1 && knows.1 < holds.1);
    }

    #[test]
    fn an_issued_weapon_spares_their_own() {
        let mut o = person();
        o.receive_gear(Gear::Spear, 0);
        assert_eq!(o.own_weapon(), Some(Gear::Spear));
        o.give_tool("sword");
        assert_eq!(o.own_weapon(), None);
    }

    #[test]
    fn a_worn_spare_does_not_come_back_new() {
        let uses = Gear::Axe.uses();
        let mut o = person();
        o.receive_gear(Gear::Axe, 5);
        o.receive_gear(Gear::Axe, 7);
        let left = |o: &Organism| {
            u8::from(o.holds(Gear::Axe)) * o.belongings.tools().get("axe").copied().unwrap_or(0) * uses
                - o.gear_worn[Gear::Axe as usize]
        };
        assert_eq!((o.belongings.tools()["axe"], left(&o)), (2, 2 * uses - 12));

        // Two with hardly a use left are worth one between them.
        let mut o = person();
        o.receive_gear(Gear::Axe, uses - 1);
        assert!(o.receive_gear(Gear::Axe, uses - 2));
        assert_eq!((o.belongings.tools()["axe"], left(&o)), (1, 3));
    }
}
