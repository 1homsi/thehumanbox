use super::ports::{News, Patients};

/// Tells the world when a large share of it is gravely ill.
pub(crate) fn watch_for_plague(world: &mut (impl Patients + News)) {
    let mut alive = 0u32;
    let mut sick = 0u32;
    for who in (0..world.count()).filter(|&who| world.alive(who)) {
        alive += 1;
        sick += u32::from(world.sickness(who).infection() > 0.3);
    }
    if alive >= 20 && (sick as f32) / (alive as f32) > 0.15 {
        let line = format!("\u{1F912} A plague spreads — {sick} of {alive} are gravely ill.");
        world.event("outbreak", "world", &line);
        world.headline(line);
    }
}
