use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5640 => ctx.unwind(0.03, "rock on the porch", "rock on the porch", 0.04),
        5641 => ctx.unwind(0.03, "knit on the porch", "knit on the porch", 0.04),
        5642 => ctx.unwind(0.03, "carve on the porch", "carve on the porch", 0.04),
        5643 => ctx.unwind(0.03, "read on the porch", "read on the porch", 0.04),
        5644 => ctx.unwind(0.03, "nap on the porch", "nap on the porch", 0.04),
        5645 => ctx.pass_down("nobody to teach", "a recipe", "passed down a recipe", "a recipe"),
        5646 => ctx.pass_down("nobody to teach", "a story", "passed down a story", "a story"),
        5647 => ctx.pass_down("nobody to teach", "a song", "passed down a song", "a song"),
        5648 => ctx.pass_down(
            "nobody to teach",
            "a blessing",
            "passed down a blessing",
            "a blessing",
        ),
        5649 => ctx.pass_down(
            "nobody to tell",
            "pass down a grudge",
            "passed down a grudge",
            "passed down a grudge",
        ),
        5650 => ctx.teach_grandchild("tell a grandchild a story"),
        5651 => ctx.teach_grandchild("sing a grandchild a lullaby"),
        5652 => ctx.teach_grandchild("teach a grandchild a song"),
        5653 => ctx.teach_grandchild("teach a grandchild a chant"),
        5654 => ctx.teach_grandchild("teach a grandchild a chore"),
        5655 => ctx.rest(0.01, 0.02, "walk to the well", "walked to the well", 0.03),
        5656 => ctx.rest(0.01, 0.02, "walk to the garden", "walked to the garden", 0.03),
        5657 => ctx.rest(0.01, 0.02, "walk to a grave", "walked to a grave", 0.03),
        5658 => ctx.rest(0.01, 0.02, "walk to the temple", "walked to the temple", 0.03),
        5659 => ctx.rest(0.01, 0.02, "walk to the hearth", "walked to the hearth", 0.03),
        5660 => ctx.unwind(0.03, "watch the river", "watched the river pass", 0.03),
        5661 => ctx.unwind(0.03, "watch the clouds", "watched the clouds pass", 0.03),
        5662 => ctx.unwind(0.03, "watch the birds", "watched the birds pass", 0.03),
        5663 => ctx.unwind(0.03, "watch the kids", "watched the kids pass", 0.03),
        5664 => ctx.unwind(0.03, "watch the seasons", "watched the seasons pass", 0.03),
        5665 => ctx.recall("recall youth"),
        5666 => ctx.recall("recall courting"),
        5667 => ctx.recall("recall the first kin met"),
        5668 => ctx.recall("recall the first winter"),
        5669 => ctx.recall("recall the first loss"),
        5670 => ctx.comfort_together(0.015, 0.02, 0.03, 0.005, ("hum song", "hummed an old song")),
        5671 => ctx.comfort_together(0.015, 0.02, 0.03, 0.005, ("hum chant", "hummed an old chant")),
        5672 => ctx.comfort_together(0.015, 0.02, 0.03, 0.005, ("hum dance", "hummed an old dance")),
        5673 => ctx.comfort_together(0.015, 0.02, 0.03, 0.005, ("hum lullaby", "hummed an old lullaby")),
        5674 => ctx.comfort_together(0.015, 0.02, 0.03, 0.005, ("hum lament", "hummed an old lament")),
        5675 => ctx.rest(0.04, 0.02, "nap in the afternoon", "nap in the afternoon", 0.04),
        5676 => ctx.rest(0.04, 0.02, "sleep through dawn", "sleep through dawn", 0.04),
        5677 => ctx.rest(0.04, 0.02, "sleep through dusk", "sleep through dusk", 0.04),
        5678 => ctx.rest(0.04, 0.02, "nap after a meal", "nap after a meal", 0.04),
        5679 => ctx.rest(0.04, 0.02, "sleep through grief", "sleep through grief", 0.04),
        5680 => ctx.pray("pray at the window", "prayed at the window"),
        5681 => ctx.pray("pray at the threshold", "prayed at the threshold"),
        5682 => ctx.pray("pray at the river", "prayed at the river"),
        5683 => ctx.pray("pray at a grave", "prayed at a grave"),
        5684 => ctx.pray("pray at the hearth", "prayed at the hearth"),
        5685 => ctx.bless("bless a grandchild", "blessed a grandchild"),
        5686 => ctx.bless("bless a great-grandchild", "blessed a great-grandchild"),
        5687 => ctx.bless("bless a grandkid's marriage", "blessed a grandkid's marriage"),
        5688 => ctx.bless("bless kin leaving home", "blessed kin leaving home"),
        5689 => ctx.bless("bless kin returning home", "blessed kin returning home"),
        _ => 0.0,
    }
}

impl ActionCtx<'_> {
    fn bless(&mut self, thought: &str, detail: &str) -> f32 {
        if self.kin.is_empty() {
            self.think("no kin to bless");
            return 0.02;
        }
        let n = self.comfort_kin(0.04);
        self.add_piety(0.02);
        self.done(thought, "life", detail, 0.06 + n as f32 * 0.01)
    }

    fn pass_down(&mut self, missing: &str, thought: &str, detail: &str, fallback: &str) -> f32 {
        let owned: Vec<String> = self.org().knowledge.discoveries().iter().cloned().collect();
        if owned.is_empty() || self.kin.is_empty() {
            self.think(missing);
            return 0.02;
        }
        let pick = owned[self.tick as usize % owned.len()].clone();

        let mut passed = 0;
        for &k in &self.kin {
            let o = &mut self.sim.organisms[k];
            if !o.alive {
                continue;
            }
            if !o.knowledge.discoveries().contains(&pick) {
                o.knowledge.discoveries_mut().insert(pick.clone());
                passed += 1;
                if passed >= 2 {
                    break;
                }
            }
        }
        if passed > 0 {
            return self.done(thought, "life", detail, 0.12);
        }
        self.done(thought, "chore", fallback, 0.03)
    }

    fn pray(&mut self, thought: &str, detail: &str) -> f32 {
        self.add_piety(0.02);
        self.add_comfort(0.01);
        self.done(thought, "chore", detail, 0.04)
    }

    fn recall(&mut self, thought: &str) -> f32 {
        if self.kin.is_empty() {
            self.think("no one to tell");
            return 0.02;
        }
        let n = self.comfort_kin(0.02);
        self.literacy_kin(0.003);
        self.done(thought, "chore", thought, 0.04 + n as f32 * 0.005)
    }

    fn teach_grandchild(&mut self, thought: &str) -> f32 {
        if self.kin.is_empty() {
            self.think("no kin nearby");
            return 0.02;
        }
        let n = self.literacy_kin(0.005);
        self.comfort_kin(0.02);
        self.done(thought, "chore", thought, 0.05 + n as f32 * 0.01)
    }
}
