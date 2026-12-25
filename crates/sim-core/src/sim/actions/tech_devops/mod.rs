pub mod draft_postmortem;
pub mod hotfix_emergency;
pub mod roll_back;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5520 => ctx.study_and_find(
            0.006,
            0.3,
            "incident",
            0.05,
            ("triage pager", "triaged a pager alert"),
        ),
        5521 => ctx.inspect_incident("pull logs"),
        5522 => ctx.inspect_incident("grep logs"),
        5523 => ctx.inspect_incident("filter logs"),
        5524 => ctx.inspect_incident("annotate logs"),
        5525 => draft_postmortem::apply(ctx),
        5526 => ctx.teach(0.004, 0.005, "write a runbook", "write a runbook", 0.05),
        5527 => ctx.teach(0.004, 0.005, "update a runbook", "update a runbook", 0.05),
        5528 => ctx.teach(0.004, 0.005, "share a runbook", "share a runbook", 0.05),
        5529 => ctx.release("tag a release"),
        5530 => ctx.release("cut a release"),
        5531 => ctx.release("roll a release"),
        5532 => roll_back::apply(ctx),
        5533 => hotfix_emergency::apply(ctx),
        5534 => ctx.study(0.004, "patch a library", "patch a library", 0.04),
        5535 => ctx.study(0.004, "bump a dependency", "bump a dependency", 0.04),
        5536 => ctx.study(0.004, "vendor a dependency", "vendor a dependency", 0.04),
        5537 => ctx.study(0.004, "lock dependencies", "lock dependencies", 0.04),
        5538 => ctx.study(0.004, "audit a dependency", "audit a dependency", 0.04),
        5539 => ctx.study(0.004, "scan dependencies", "scan dependencies", 0.04),
        5540 => ctx.duty(0.005, "scan for secrets", "scan for secrets", 0.05),
        5541 => ctx.duty(0.005, "rotate a secret", "rotate a secret", 0.05),
        5542 => ctx.duty(0.005, "revoke a token", "revoke a token", 0.05),
        5543 => ctx.duty(0.005, "grant a token", "grant a token", 0.05),
        5544 => ctx.duty(0.005, "audit iam", "audit iam", 0.05),
        5545 => ctx.duty(0.005, "audit roles", "audit roles", 0.05),
        5546 => ctx.duty(0.005, "audit perms", "audit perms", 0.05),
        5547 => ctx.duty(0.005, "audit a policy", "audit a policy", 0.05),
        5548 => ctx.teach(0.004, 0.005, "author a policy", "author a policy", 0.05),
        5549 => ctx.teach(0.004, 0.005, "review a policy", "review a policy", 0.05),
        5550 => ctx.study(0.005, "open a pull request", "open a pull request", 0.04),
        5551 => ctx.study(0.005, "review a pull request", "review a pull request", 0.04),
        5552 => ctx.study(0.005, "approve a pull request", "approve a pull request", 0.04),
        5553 => ctx.study(0.005, "merge a pull request", "merge a pull request", 0.04),
        5554 => ctx.study(0.005, "close a pull request", "close a pull request", 0.04),
        5555 => ctx.study(0.004, "rebase a branch", "rebase a branch", 0.04),
        5556 => ctx.study(0.004, "squash commits", "squash commits", 0.04),
        5557 => ctx.study(0.004, "cherry-pick a commit", "cherry-pick a commit", 0.04),
        5558 => ctx.study(0.004, "revert a commit", "revert a commit", 0.04),
        5559 => ctx.study(0.004, "bisect a bug", "bisect a bug", 0.04),
        5560 => ctx.study(0.005, "create an index", "create an index", 0.05),
        5561 => ctx.study(0.005, "drop an index", "drop an index", 0.05),
        5562 => ctx.study(0.005, "repartition a table", "repartition a table", 0.05),
        5563 => ctx.study(0.005, "backfill data", "backfill data", 0.05),
        5564 => ctx.study(0.005, "dual-write data", "dual-write data", 0.05),
        5565 => ctx.study(0.005, "shadow traffic", "shadow traffic", 0.05),
        5566 => ctx.study(0.003, "warm cache", "warm cache", 0.03),
        5567 => ctx.study(0.003, "prime cache", "prime cache", 0.03),
        5568 => ctx.study(0.003, "flush cache", "flush cache", 0.03),
        5569 => ctx.study(0.003, "stamp etag", "stamp etag", 0.03),
        _ => 0.0,
    }
}

impl ActionCtx<'_> {
    fn inspect_incident(&mut self, thought: &str) -> f32 {
        if self.good("incident") == 0 {
            self.add_literacy(0.003);
            return 0.03;
        }
        self.add_literacy(0.005);
        self.done(thought, "chore", thought, 0.04)
    }

    fn release(&mut self, thought: &str) -> f32 {
        self.add_literacy(0.005);
        self.add_wealth(1);
        self.done(thought, "chore", thought, 0.06)
    }
}
