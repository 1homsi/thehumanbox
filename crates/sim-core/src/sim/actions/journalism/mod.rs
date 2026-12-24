pub mod appeal_foia;
pub mod chase_lead;
pub mod corroborate_lead;
pub mod draft_body;
pub mod draft_kicker;
pub mod draft_lead_paragraph;
pub mod draft_nut_graf;
pub mod draft_quotes;
pub mod escalate_foia;
pub mod file_foia;
pub mod interview_official;
pub mod interview_official_2;
pub mod interview_protester;
pub mod interview_victim;
pub mod interview_witness;
pub mod litigate_foia;
pub mod pitch_editor;
pub mod publish_to_podcast;
pub mod publish_to_print;
pub mod publish_to_radio;
pub mod publish_to_video;
pub mod publish_to_web;
pub mod question_lead;
pub mod request_court_records;
pub mod request_emails;
pub mod request_logs;
pub mod request_minutes;
pub mod request_records;
pub mod scout_lead;
pub mod track_foia;
pub mod verify_lead;

use super::ctx::ActionCtx;

pub fn apply(action: usize, ctx: &mut ActionCtx) -> f32 {
    match action {
        5700 => scout_lead::apply(ctx),
        5701 => chase_lead::apply(ctx),
        5702 => verify_lead::apply(ctx),
        5703 => corroborate_lead::apply(ctx),
        5704 => question_lead::apply(ctx),
        5705 => interview_official::apply(ctx),
        5706 => interview_witness::apply(ctx),
        5707 => interview_victim::apply(ctx),
        5708 => interview_protester::apply(ctx),
        5709 => interview_official_2::apply(ctx),
        5710 => request_records::apply(ctx),
        5711 => request_minutes::apply(ctx),
        5712 => request_emails::apply(ctx),
        5713 => request_logs::apply(ctx),
        5714 => request_court_records::apply(ctx),
        5715 => file_foia::apply(ctx),
        5716 => track_foia::apply(ctx),
        5717 => escalate_foia::apply(ctx),
        5718 => appeal_foia::apply(ctx),
        5719 => litigate_foia::apply(ctx),
        5720 => draft_lead_paragraph::apply(ctx),
        5721 => draft_nut_graf::apply(ctx),
        5722 => draft_body::apply(ctx),
        5723 => draft_quotes::apply(ctx),
        5724 => draft_kicker::apply(ctx),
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
        5735 => pitch_editor::apply(ctx),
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
        5745 => publish_to_web::apply(ctx),
        5746 => publish_to_print::apply(ctx),
        5747 => publish_to_radio::apply(ctx),
        5748 => publish_to_podcast::apply(ctx),
        5749 => publish_to_video::apply(ctx),
        _ => 0.0,
    }
}
