use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5700 => ctx.follow_lead("scout a lead"),
        5701 => ctx.follow_lead("chase a lead"),
        5702 => ctx.follow_lead("verify a lead"),
        5703 => ctx.follow_lead("corroborate a lead"),
        5704 => ctx.follow_lead("question a lead"),
        5705 => ctx.interview("an official", "interviewed an official"),
        5706 => ctx.interview("a witness", "interviewed a witness"),
        5707 => ctx.interview("a victim", "interviewed a victim"),
        5708 => ctx.interview("a protester", "interviewed a protester"),
        5709 => ctx.interview("an inside source", "interviewed an inside source"),
        5710 => ctx.request_records("request records"),
        5711 => ctx.request_records("request minutes"),
        5712 => ctx.request_records("request emails"),
        5713 => ctx.request_records("request logs"),
        5714 => ctx.request_records("request court records"),
        5715 => ctx.request_records("file a foia"),
        5716 => ctx.request_records("track a foia"),
        5717 => ctx.request_records("escalate a foia"),
        5718 => ctx.request_records("appeal a foia"),
        5719 => ctx.request_records("litigate a foia"),
        5720 => ctx.draft("draft a lead paragraph"),
        5721 => ctx.draft("draft a nut graf"),
        5722 => ctx.draft("draft the body"),
        5723 => ctx.draft("draft the quotes"),
        5724 => ctx.draft("draft a kicker"),
        5725 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "fact-check a paragraph",
            "fact-check a paragraph",
            0.04,
        ),
        5726 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "cite a source",
            "cite a source",
            0.04,
        ),
        5727 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "double-cite",
            "double-cite",
            0.04,
        ),
        5728 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "triple-cite",
            "triple-cite",
            0.04,
        ),
        5729 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "trace attribution",
            "trace attribution",
            0.04,
        ),
        5730 => ctx.study_good("draft", "no draft to edit", 0.004, "copy edit", "copy edit", 0.04),
        5731 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "polish copy",
            "polish copy",
            0.04,
        ),
        5732 => ctx.study_good("draft", "no draft to edit", 0.004, "line edit", "line edit", 0.04),
        5733 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "cut a word",
            "cut a word",
            0.04,
        ),
        5734 => ctx.study_good(
            "draft",
            "no draft to edit",
            0.004,
            "reorder a paragraph",
            "reorder a paragraph",
            0.04,
        ),
        5735 => ctx.write(
            "draft",
            "no draft to pitch",
            "article",
            "pitch editor",
            "pitched a draft to the editor",
            0.07,
        ),
        5736 => ctx.study_good(
            "article",
            "nothing to revise",
            0.004,
            "revise",
            "revised for the editor",
            0.04,
        ),
        5737 => ctx.study_good(
            "article",
            "nothing to revise",
            0.003,
            "incorporate edit",
            "incorporated the editor's notes",
            0.03,
        ),
        5738 => ctx.study_good(
            "article",
            "nothing to defend",
            0.004,
            "defend edit",
            "defended a passage",
            0.04,
        ),
        5739 => ctx.study_good(
            "article",
            "no article in play",
            0.003,
            "accept edit",
            "accepted the editor's cut",
            0.03,
        ),
        5740 => ctx.study(0.003, "shoot a photo", "shoot a photo", 0.03),
        5741 => ctx.study(0.003, "caption a photo", "caption a photo", 0.03),
        5742 => ctx.study(0.003, "crop a photo", "crop a photo", 0.03),
        5743 => ctx.study(0.003, "color-correct a photo", "color-correct a photo", 0.03),
        5744 => ctx.study(0.003, "run a photo", "run a photo", 0.03),
        5745 => ctx.publish("publish web", "published a story to the web"),
        5746 => ctx.publish("publish print", "published a story to the print"),
        5747 => ctx.publish("publish radio", "published a story to the radio"),
        5748 => ctx.publish("publish podcast", "published a story to the podcast"),
        5749 => ctx.publish("publish video", "published a story to the video"),
        _ => 0.0,
    }
}

impl ActionCtx<'_> {
    fn follow_lead(&mut self, thought: &str) -> f32 {
        self.try_make(0.4, "lead", 0.004, 0.04, (thought, thought))
    }

    fn request_records(&mut self, thought: &str) -> f32 {
        self.study_and_find(0.003, 0.25, "lead", 0.04, (thought, thought))
    }

    fn interview(&mut self, thought: &str, detail: &str) -> f32 {
        self.work_with(
            ("lead", "no lead to follow"),
            (0.5, "quote"),
            0.005,
            0.05,
            (thought, detail),
        )
    }

    fn draft(&mut self, thought: &str) -> f32 {
        self.write("lead", "no lead to write up", "draft", thought, thought, 0.06)
    }

    fn write(
        &mut self,
        input: &str,
        missing: &str,
        output: &str,
        thought: &str,
        detail: &str,
        reward: f32,
    ) -> f32 {
        if !self.take_good(input, 1) {
            self.think(missing);
            return 0.005;
        }
        self.add_good(output, 1);
        self.add_literacy(0.005);
        self.done(thought, "chore", detail, reward)
    }

    fn publish(&mut self, thought: &str, detail: &str) -> f32 {
        if !self.take_good("article", 1) {
            self.think("no article to publish");
            return 0.005;
        }
        self.add_wealth(2);
        let n = self.literacy_kin(0.004);
        self.done(thought, "life", detail, 0.10 + n as f32 * 0.005)
    }
}
