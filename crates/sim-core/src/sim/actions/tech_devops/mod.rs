pub mod annotate_logs;
pub mod audit_iam;
pub mod audit_perm;
pub mod audit_policy;
pub mod audit_role;
pub mod author_policy;
pub mod cut_release;
pub mod draft_postmortem;
pub mod filter_logs;
pub mod grant_token;
pub mod grep_logs;
pub mod hotfix_emergency;
pub mod pull_logs;
pub mod review_policy;
pub mod revoke_token;
pub mod roll_back;
pub mod roll_release;
pub mod rotate_secret_devops;
pub mod scan_secrets;
pub mod share_runbook;
pub mod tag_release;
pub mod triage_pager;
pub mod update_runbook;
pub mod write_runbook;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5520 => triage_pager::apply(ctx),
        5521 => pull_logs::apply(ctx),
        5522 => grep_logs::apply(ctx),
        5523 => filter_logs::apply(ctx),
        5524 => annotate_logs::apply(ctx),
        5525 => draft_postmortem::apply(ctx),
        5526 => write_runbook::apply(ctx),
        5527 => update_runbook::apply(ctx),
        5528 => share_runbook::apply(ctx),
        5529 => tag_release::apply(ctx),
        5530 => cut_release::apply(ctx),
        5531 => roll_release::apply(ctx),
        5532 => roll_back::apply(ctx),
        5533 => hotfix_emergency::apply(ctx),
        5534 => ctx.study(0.004, "patch a library", "patch a library", 0.04),
        5535 => ctx.study(0.004, "bump a dependency", "bump a dependency", 0.04),
        5536 => ctx.study(0.004, "vendor a dependency", "vendor a dependency", 0.04),
        5537 => ctx.study(0.004, "lock dependencies", "lock dependencies", 0.04),
        5538 => ctx.study(0.004, "audit a dependency", "audit a dependency", 0.04),
        5539 => ctx.study(0.004, "scan dependencies", "scan dependencies", 0.04),
        5540 => scan_secrets::apply(ctx),
        5541 => rotate_secret_devops::apply(ctx),
        5542 => revoke_token::apply(ctx),
        5543 => grant_token::apply(ctx),
        5544 => audit_iam::apply(ctx),
        5545 => audit_role::apply(ctx),
        5546 => audit_perm::apply(ctx),
        5547 => audit_policy::apply(ctx),
        5548 => author_policy::apply(ctx),
        5549 => review_policy::apply(ctx),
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
