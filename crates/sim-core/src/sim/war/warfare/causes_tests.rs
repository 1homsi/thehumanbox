use super::*;

fn facts(pop: usize) -> TribeFacts {
    TribeFacts {
        pop,
        water: 10,
        ..TribeFacts::default()
    }
}

#[test]
fn a_war_needs_a_reason_and_names_the_strongest() {
    let mut relations = Relations::default();
    let mut table: BTreeMap<String, TribeFacts> = BTreeMap::new();
    table.insert("a".into(), facts(20));
    table.insert("b".into(), facts(20));
    let sides = BTreeMap::new();
    let at_war = BTreeSet::new();
    let minds = WarMinds {
        relations: &relations,
        facts: &table,
        sides: &sides,
        at_war: &at_war,
    };
    assert_eq!(minds.casus("a", "b", false), None);
    assert_eq!(minds.casus("a", "b", true), Some(CasusBelli::Land));

    relations.remember("a", "b", MemoryKind::Raid, -0.5, 0);
    let minds = WarMinds {
        relations: &relations,
        facts: &table,
        sides: &sides,
        at_war: &at_war,
    };
    assert_eq!(minds.casus("a", "b", true), Some(CasusBelli::Revenge));

    table.get_mut("a").unwrap().water = 0;
    table.get_mut("b").unwrap().water = 20;
    let relations = Relations::default();
    let minds = WarMinds {
        relations: &relations,
        facts: &table,
        sides: &sides,
        at_war: &at_war,
    };
    assert_eq!(minds.casus("a", "b", false), Some(CasusBelli::Water));
    assert_eq!(minds.casus("b", "a", false), None);
}

#[test]
fn the_front_steps_toward_the_loser() {
    assert_eq!(step_toward([0, 0], (20, 0), 5), [5, 0]);
    assert_eq!(step_toward([0, 0], (3, 3), 5), [3, 3]);
    assert_eq!(step_toward([10, 10], (0, 20), 5), [5, 15]);
}
