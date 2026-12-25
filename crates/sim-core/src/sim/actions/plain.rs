//! The everyday actions. Most things people do have the same few effects: a little comfort, a skill practised, something
//! made or used up. Each of those is one line in its category's `apply`; an action that does more has a file of its own.

use super::ctx::ActionCtx;

const JOY_CAP: u32 = 1200;

impl ActionCtx<'_> {
    /// Thinks `thought`, tells the world `told` as an event of `kind`, and gives `reward` back.
    pub(super) fn done(&mut self, thought: &str, kind: &str, told: &str, reward: f32) -> f32 {
        self.think(thought);
        self.event(kind, told);
        reward
    }

    fn cheer(&mut self, comfort: f32, joy: u32) {
        let o = self.org_mut();
        o.comfort = (o.comfort + comfort).min(1.0);
        o.joy_ticks = (o.joy_ticks + joy).min(JOY_CAP);
    }

    /// One more of a thing made, up to `most`.
    fn made(&mut self, thing: &str, most: u8) {
        let o = self.org_mut();
        let have = o.belongings.tools().get(thing).copied().unwrap_or(0);
        o.belongings
            .tools_mut()
            .insert(thing.to_string(), (have + 1).min(most));
    }

    /// A small thing done for its own sake.
    pub fn pastime(&mut self, what: &str) -> f32 {
        self.org_mut().comfort = (self.org().comfort + 0.02).min(1.0);
        self.done(what, "life", what, 0.005)
    }

    /// Work that leaves a `thing` behind.
    pub fn handiwork(&mut self, what: &str, thing: &str) -> f32 {
        self.cheer(0.03, 5);
        self.made(thing, 12);
        self.done(what, "life", what, 0.008)
    }

    /// Everyday work that leaves a `thing` behind, a little less of a joy.
    pub fn plain_handiwork(&mut self, what: &str, thing: &str) -> f32 {
        self.cheer(0.03, 4);
        self.made(thing, 12);
        self.done(what, "life", what, 0.007)
    }

    /// Work that does the ground around it good.
    pub fn tend_soil(&mut self, what: &str) -> f32 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                self.sim.grid.restore_fertility(self.ix + dx, self.iy + dy, 0.012);
            }
        }
        self.cheer(0.03, 6);
        self.done(what, "life", what, 0.008)
    }

    /// A dish cooked over a fire from one portion of food.
    pub fn cook(&mut self, what: &str, dish: &str, told: &str, energy: f32) -> f32 {
        if !self.fire_near || self.org().belongings.food() == 0 {
            return 0.0;
        }
        self.serve(what, dish, told, energy)
    }

    /// A dish cooked over a fire from one portion of food and one of water.
    pub fn stew(&mut self, what: &str, dish: &str, told: &str, energy: f32) -> f32 {
        if !self.fire_near || self.org().belongings.food() == 0 || self.org().belongings.water() == 0 {
            return 0.0;
        }
        self.org_mut().belongings.take_water(1);
        self.serve(what, dish, told, energy)
    }

    fn serve(&mut self, what: &str, dish: &str, told: &str, energy: f32) -> f32 {
        let o = self.org_mut();
        o.belongings.take_food(1);
        self.finish_dish(what, dish, told, energy)
    }

    pub(super) fn emulsify(&mut self, what: &str, dish: &str, told: &str) -> f32 {
        if self.org().belongings.food() == 0 {
            return 0.0;
        }
        self.serve(what, dish, told, 0.08)
    }

    pub(super) fn saute(&mut self, what: &str, dish: &str, told: &str) -> f32 {
        if !self.fire_near {
            return 0.0;
        }
        self.finish_dish(what, dish, told, 0.04)
    }

    fn finish_dish(&mut self, what: &str, dish: &str, told: &str, energy: f32) -> f32 {
        let o = self.org_mut();
        o.energy = (o.energy + energy).min(1.0);
        o.comfort = (o.comfort + 0.04).min(1.0);
        self.made(dish, 15);
        self.done(what, "life", told, 0.010)
    }

    /// Something learned by doing it.
    pub fn study(&mut self, literacy: f32, thought: &str, told: &str, reward: f32) -> f32 {
        self.add_literacy(literacy);
        self.done(thought, "chore", told, reward)
    }

    /// Something learned from a `good` at hand, or `lacking` when there is none.
    pub fn study_good(
        &mut self,
        good: &str,
        lacking: &str,
        literacy: f32,
        thought: &str,
        told: &str,
        reward: f32,
    ) -> f32 {
        if self.good(good) == 0 {
            self.think(lacking);
            return 0.005;
        }
        self.study(literacy, thought, told, reward)
    }

    pub fn unwind(&mut self, comfort: f32, thought: &str, told: &str, reward: f32) -> f32 {
        self.add_comfort(comfort);
        self.done(thought, "chore", told, reward)
    }

    pub fn rest(&mut self, energy: f32, comfort: f32, thought: &str, told: &str, reward: f32) -> f32 {
        self.add_energy(energy);
        self.unwind(comfort, thought, told, reward)
    }

    /// Making a `thing` that counts as a craft known from then on.
    pub fn craft_thinking(&mut self, thing: &str, base: f32, thought: &str) -> f32 {
        let reward = self.craft(thing, base);
        self.think(thought);
        reward
    }
}

impl ActionCtx<'_> {
    pub(super) fn comfort_together(
        &mut self,
        kin: f32,
        self_comfort: f32,
        base: f32,
        bonus: f32,
        (thought, detail): (&str, &str),
    ) -> f32 {
        let n = self.comfort_kin(kin);
        self.add_comfort(self_comfort);
        self.done(thought, "chore", detail, base + n as f32 * bonus)
    }

    /// Roll before studying. `study_and_find` studies before the roll.
    pub(super) fn try_make(
        &mut self,
        chance: f32,
        good: &str,
        literacy: f32,
        reward: f32,
        (thought, detail): (&str, &str),
    ) -> f32 {
        if self.chance(chance) {
            self.add_good(good, 1);
        }
        self.study(literacy, thought, detail, reward)
    }

    pub(super) fn study_and_find(
        &mut self,
        literacy: f32,
        chance: f32,
        good: &str,
        reward: f32,
        (thought, detail): (&str, &str),
    ) -> f32 {
        self.add_literacy(literacy);
        if self.chance(chance) {
            self.add_good(good, 1);
        }
        self.done(thought, "chore", detail, reward)
    }

    pub(super) fn process(
        &mut self,
        input: &str,
        missing: &str,
        output: &str,
        reward: f32,
        (thought, detail): (&str, &str),
    ) -> f32 {
        if !self.take_good(input, 1) {
            self.think(missing);
            return 0.005;
        }
        self.add_good(output, 1);
        self.done(thought, "chore", detail, reward)
    }

    pub(super) fn duty(&mut self, literacy: f32, thought: &str, detail: &str, reward: f32) -> f32 {
        self.add_piety(0.005);
        self.add_literacy(literacy);
        self.done(thought, "chore", detail, reward)
    }

    pub(super) fn work_with(
        &mut self,
        (input, missing): (&str, &str),
        (chance, output): (f32, &str),
        literacy: f32,
        reward: f32,
        words: (&str, &str),
    ) -> f32 {
        if self.good(input) == 0 {
            self.think(missing);
            return 0.005;
        }
        self.try_make(chance, output, literacy, reward, words)
    }

    pub(super) fn sell(
        &mut self,
        good: &str,
        missing: &str,
        price: u32,
        reward: f32,
        (thought, kind, detail): (&str, &str, &str),
    ) -> f32 {
        if !self.take_good(good, 1) {
            self.think(missing);
            return 0.005;
        }
        self.add_wealth(price);
        self.done(thought, kind, detail, reward)
    }

    pub(super) fn teach(&mut self, kin: f32, literacy: f32, thought: &str, detail: &str, base: f32) -> f32 {
        let n = self.literacy_kin(kin);
        self.add_literacy(literacy);
        self.done(thought, "chore", detail, base + n as f32 * 0.005)
    }

    pub(super) fn relax_with(
        &mut self,
        good: &str,
        missing: &str,
        comfort: f32,
        thought: &str,
        detail: &str,
    ) -> f32 {
        if self.good(good) == 0 {
            self.think(missing);
            return 0.005;
        }
        self.add_comfort(comfort);
        self.done(thought, "chore", detail, 0.03)
    }
}
