use super::*;
use crate::organism::organism::generalization_key;
use crate::sim::simulation::Simulation;

/// A full 21-character perception with only the parts a custom keeps set.
fn seen(
    hunger: char,
    thirst: char,
    food: char,
    water: char,
    fire: char,
    harm: char,
    danger: char,
    beast: char,
    ground: char,
) -> String {
    format!("{hunger}{thirst}{food}{water}XX{fire}0000N{harm}{danger}N000S{beast}{ground}")
}

fn calm() -> String {
    seen('0', '0', 'X', 'X', '0', '0', 'S', '.', '.')
}

fn tags_of(perception: &str) -> Vec<&'static str> {
    situation_tags(&generalization_key(perception).unwrap())
}

#[test]
fn a_situation_is_told_by_what_matters_in_it() {
    assert_eq!(calm().len(), 21);
    assert_eq!(tags_of(&calm()), ["calm"]);
    assert_eq!(
        tags_of(&seen('1', '0', 'O', 'X', '0', '0', 'S', '.', '.')),
        ["hungry", "food_here"]
    );
    assert_eq!(
        tags_of(&seen('2', '2', 'N', 'W', '1', '7', 'D', 'A', 'h')),
        [
            "starving",
            "parched",
            "food_north",
            "water_west",
            "fire",
            "ailing",
            "badly_hurt",
            "danger",
            "beast",
            "hazard"
        ]
    );
    assert_eq!(
        tags_of(&seen('0', '1', 'E', 'S', '0', '5', 'S', '.', 'H')),
        ["thirsty", "food_east", "water_south", "sick", "hurt", "hazard"]
    );
    assert!(situation_tags("not a key").is_empty());
}

#[test]
fn a_tribe_is_told_by_what_it_does_most_readily_and_what_it_avoids() {
    let mut sim = Simulation::new(4);
    let hungry_on_food = seen('1', '0', 'O', 'X', '0', '0', 'S', '.', '.');
    let thirsty_at_water = seen('0', '1', 'X', 'O', '0', '0', 'S', '.', '.');
    let in_danger = seen('0', '0', 'X', 'X', '0', '0', 'D', '.', '.');
    for _ in 0..40 {
        sim.learn_custom("river", &hungry_on_food, 8, 0.4, 0.0, false);
        sim.learn_custom("river", &calm(), 8, 0.2, 0.0, false);
        sim.learn_custom("river", &thirsty_at_water, 9, 0.3, 0.0, false);
        sim.learn_custom("river", &calm(), 121, -0.3, 0.0, false);
        sim.learn_custom("river", &in_danger, 211, -0.1, 0.0, false);
        sim.learn_custom("river", &calm(), 17, 0.01, 0.0, false);
        sim.learn_custom("river", &calm(), 12, -0.2, 0.0, false);
    }
    let (readily, avoided) = ways_of(sim.customs_of("river").unwrap());
    let told: Vec<_> = readily.iter().map(|w| (w.action, w.when.clone())).collect();
    assert_eq!(
        told,
        [
            ("eat", vec!["hungry", "food_here"]),
            ("drink", vec!["thirsty", "water_here"])
        ]
    );
    let told: Vec<_> = avoided.iter().map(|w| (w.action, w.when.clone())).collect();
    assert_eq!(told, [("explore", vec!["calm"]), ("challenge", vec!["calm"])]);
}

#[test]
fn the_account_is_short() {
    let mut sim = Simulation::new(4);
    for action in 0..60 {
        let value = if action % 2 == 0 { 0.3 } else { -0.3 };
        sim.learn_custom("river", &calm(), action, value, 0.0, false);
    }
    let (readily, avoided) = ways_of(sim.customs_of("river").unwrap());
    assert_eq!(readily.len(), READILY);
    assert_eq!(avoided.len(), AVOIDED);
}

#[test]
fn the_card_has_words_for_everything_the_account_can_say() {
    let panels: serde_json::Value = serde_json::from_str(include_str!(
        "../../../../../apps/web/src/i18n/locales/en/panels.json"
    ))
    .unwrap();
    let words = &panels["tribe"]["lore"]["ways"];
    let mut tags = std::collections::BTreeSet::new();
    let parts: [&[char]; 9] = [
        &['0', '1', '2'],
        &['0', '1', '2'],
        &['X', 'O', 'N', 'S', 'E', 'W'],
        &['X', 'O', 'N', 'S', 'E', 'W'],
        &['0', '1'],
        &['0', '1', '2', '3', '4', '5', '6', '7', '8'],
        &['S', 'D'],
        &['.', 'A'],
        &['.', 'h', 'H'],
    ];
    for (part, options) in parts.iter().enumerate() {
        for &c in *options {
            let mut p = ['0', '0', 'X', 'X', '0', '0', 'S', '.', '.'];
            p[part] = c;
            let perception = seen(p[0], p[1], p[2], p[3], p[4], p[5], p[6], p[7], p[8]);
            tags.extend(tags_of(&perception));
        }
    }
    for tag in tags {
        assert!(words["when"][tag].is_string(), "no words for the situation {tag}");
    }
    let kinds: std::collections::BTreeSet<_> = (0..crate::organism::organism::ACTION_ID_SPACE)
        .map(action_kind)
        .collect();
    for kind in kinds {
        assert!(words["do"][kind].is_string(), "no words for the action {kind}");
    }
}
