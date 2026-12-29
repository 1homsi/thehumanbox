use super::*;

const FISH: usize = 28;

fn fishing() -> Doing {
    Doing::of(FISH).unwrap()
}

#[test]
fn one_lucky_try_is_a_hunch_and_several_are_an_insight() {
    let mut mind = Insights::default();
    assert!(mind
        .feel(When::Hungry, fishing(), 0.3, 1.0, 1, How::Tried, "")
        .is_none());
    assert!(!mind.knows_what_helps(When::Hungry));
    let mut told = None;
    for tick in 2..10 {
        if let Some(idea) = mind.feel(When::Hungry, fishing(), 0.3, 1.0, tick, How::Tried, "") {
            assert!(told.is_none(), "it is told once");
            told = Some(idea.told());
        }
    }
    assert_eq!(told.as_deref(), Some("worked out what helps when hungry: fish"));
    assert!(mind.knows_what_helps(When::Hungry));
    assert!(!mind.knows_what_helps(When::Thirsty));
}

#[test]
fn what_goes_badly_is_avoided_and_what_changes_is_unlearned() {
    let mut mind = Insights::default();
    for tick in 0..12 {
        mind.feel(When::Sick, fishing(), -0.3, 1.0, tick, How::Tried, "");
    }
    assert!(mind.leanings(When::Sick).of(FISH) < 0.0);
    assert_eq!(mind.leanings(When::Calm).of(FISH), 0.0);
    assert_eq!(mind.leanings(When::Sick).of(3), 0.0, "a step is not an idea");
    for tick in 12..40 {
        mind.feel(When::Sick, fishing(), 0.3, 1.0, tick, How::Tried, "");
    }
    assert!(
        mind.leanings(When::Sick).of(FISH) > 0.0,
        "they changed their mind"
    );
}

#[test]
fn an_idea_can_be_shown_and_the_pupil_has_someone_to_thank() {
    let mut elder = Insights::default();
    for tick in 0..30 {
        elder.feel(When::Hungry, fishing(), 0.3, 1.0, tick, How::Tried, "");
    }
    let mut child = Insights::default();
    let idea = elder.to_show(&child).unwrap().clone();
    let told = child.be_shown(&idea, "Ama", 40).told();
    assert_eq!(told, "was shown by Ama what helps when hungry: fish");
    assert!(elder.to_show(&child).is_none(), "nothing left to show");
    assert!(child.known()[0].seen < elder.known()[0].seen);
}

#[test]
fn the_night_keeps_the_days_biggest_surprises() {
    let mut mind = Insights::default();
    for n in 0..10u16 {
        mind.keep_moment(f32::from(n) * 0.1, || Moment {
            perception: "p".into(),
            action: n,
            outcome: 0.0,
            advantage: 0.0,
            surprise: f32::from(n) * 0.1,
        });
    }
    let mut kept: Vec<u16> = mind.take_day().iter().map(|m| m.action).collect();
    kept.sort_unstable();
    assert_eq!(kept, [6, 7, 8, 9]);
    assert!(mind.take_day().is_empty());
}

#[test]
fn ideas_are_bounded_and_survive_saving() {
    let mut mind = Insights::default();
    for action in (10..60).filter(|&a| a != 17) {
        for need in [When::Calm, When::Hungry, When::Danger] {
            for tick in 0..4 {
                mind.feel(
                    need,
                    Doing::of(action).unwrap(),
                    0.2,
                    1.0,
                    tick,
                    How::Watched,
                    "Bo",
                );
            }
        }
    }
    assert!(mind.ideas.len() <= MOST_IDEAS);
    let back: Insights = serde_json::from_str(&serde_json::to_string(&mind).unwrap()).unwrap();
    assert_eq!(back, mind);
}

#[test]
fn the_most_urgent_need_is_the_one_felt() {
    let key = |hunger: char, thirst: char, danger: char| {
        let mut k: Vec<char> = "000000000000000000000".chars().collect();
        (k[0], k[1], k[13]) = (hunger, thirst, danger);
        When::of(&k.into_iter().collect::<String>())
    };
    assert_eq!(key('0', '0', '0'), Some(When::Calm));
    assert_eq!(key('2', '1', '0'), Some(When::Hungry));
    assert_eq!(key('1', '1', '0'), Some(When::Thirsty));
    assert_eq!(key('2', '2', 'D'), Some(When::Danger));
    assert_eq!(When::of("state"), None);
}

#[test]
fn a_bad_morning_is_not_blamed_on_the_season() {
    use rand::{rngs::StdRng, RngExt, SeedableRng};
    let mut rng = StdRng::seed_from_u64(5);
    let mut mind = Insights::default();
    for tick in 0..400 {
        // Fishing here is poor in the morning and good later. The season makes no difference.
        let morning = tick % 4 != 0;
        let odds = if morning { 0.3 } else { 0.7 };
        let caught = f32::from(u8::from(rng.random::<f32>() < odds));
        let hour = if morning { When::Morning } else { When::Afternoon };
        mind.feel_work(
            Skill::Fishing,
            &[hour, When::Decline],
            caught - 0.5,
            1.0,
            tick,
            How::Tried,
            "",
        );
    }
    let known: Vec<(When, bool)> = mind.known().iter().map(|i| (i.when, i.good())).collect();
    assert!(known.contains(&(When::Morning, false)), "{known:?}");
    assert!(known.contains(&(When::Afternoon, true)), "{known:?}");
    assert!(mind.work_pull(Skill::Fishing, &[When::Afternoon]) > 0.1);
    assert!(mind.work_pull(Skill::Fishing, &[When::Morning]) < -0.1);
    assert!(mind.work_pull(Skill::Fishing, &[When::Decline]).abs() < 0.12);
}

#[test]
fn danger_is_not_blamed_on_whatever_they_were_doing() {
    let mut mind = Insights::default();
    let (dig, talk) = (Doing::of(20).unwrap(), Doing::of(FISH).unwrap());
    for tick in 0..60 {
        for doing in [dig, talk] {
            let advantage = mind.advantage(When::Danger, -0.3);
            mind.feel(When::Danger, doing, advantage, 1.0, tick, How::Tried, "");
        }
    }
    assert!(mind.known().is_empty(), "it hurts the same either way");
    for tick in 60..90 {
        for (doing, hurt) in [(dig, -0.3), (talk, 0.1)] {
            let advantage = mind.advantage(When::Danger, hurt);
            mind.feel(When::Danger, doing, advantage, 1.0, tick, How::Tried, "");
        }
    }
    assert!(mind.leanings(When::Danger).of(FISH) > 0.0, "this is what helps");
}

#[test]
fn only_what_could_matter_to_a_need_is_put_down_to_it() {
    assert!(fishing().bears_on(When::Hungry) && fishing().bears_on(When::Calm));
    assert!(!fishing().bears_on(When::Sick) && !fishing().bears_on(When::Danger));
    // Every kind named for a need is one people really do.
    for (need, least) in [
        (When::Hungry, 12),
        (When::Thirsty, 8),
        (When::Sick, 7),
        (When::Danger, 9),
    ] {
        let names = &doings().names;
        let n = (0..names.len())
            .filter(|&i| Doing(i as u8).bears_on(need))
            .count();
        assert!(n >= least, "{need:?} {n}");
    }
}
