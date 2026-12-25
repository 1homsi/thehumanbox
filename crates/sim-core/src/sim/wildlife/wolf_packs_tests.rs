use super::*;

fn wolf(id: usize, x: f32, y: f32) -> Animal {
    let mut a = Animal::new(id, x, y, AnimalKind::Wolf);
    a.energy = 0.5;
    a
}

fn rabbit(id: usize, x: f32, y: f32) -> Animal {
    Animal::new(id, x, y, AnimalKind::Rabbit)
}

#[test]
fn wolves_in_range_share_one_quarry() {
    let mut animals = vec![
        wolf(1, 100.0, 100.0),
        wolf(2, 103.0, 100.0),
        rabbit(10, 95.0, 100.0),
        rabbit(11, 109.0, 100.0),
    ];
    assign_pack_quarries(&mut animals);
    let q1 = animals[0].pack_quarry.expect("a pack picks a quarry");
    assert_eq!(animals[1].pack_quarry, Some(q1));
    assert_eq!(q1.0, 10);
    assert!(animals[2].pack_quarry.is_none() && animals[3].pack_quarry.is_none());
}

#[test]
fn a_lone_or_fed_wolf_keeps_its_own_hunt() {
    let mut animals = vec![
        wolf(1, 100.0, 100.0),
        wolf(2, 140.0, 100.0),
        rabbit(10, 105.0, 100.0),
    ];
    assign_pack_quarries(&mut animals);
    assert!(animals[0].pack_quarry.is_none() && animals[1].pack_quarry.is_none());

    let mut animals = vec![
        wolf(1, 100.0, 100.0),
        wolf(2, 102.0, 100.0),
        rabbit(10, 105.0, 100.0),
    ];
    animals[1].energy = 1.0;
    assign_pack_quarries(&mut animals);
    assert!(
        animals[0].pack_quarry.is_none(),
        "a fed wolf does not hunt, so no pack"
    );
}

#[test]
fn a_pack_keeps_its_quarry_until_another_is_clearly_nearer() {
    let mut animals = vec![
        wolf(1, 100.0, 100.0),
        wolf(2, 102.0, 100.0),
        rabbit(10, 111.0, 100.0),
    ];
    assign_pack_quarries(&mut animals);
    assert_eq!(animals[0].pack_quarry.map(|q| q.0), Some(10));

    animals.push(rabbit(11, 93.0, 100.0));
    assign_pack_quarries(&mut animals);
    assert_eq!(animals[0].pack_quarry.map(|q| q.0), Some(10));
    assert_eq!(animals[1].pack_quarry.map(|q| q.0), Some(10));

    animals.push(rabbit(12, 98.0, 100.0));
    assign_pack_quarries(&mut animals);
    assert_eq!(animals[0].pack_quarry.map(|q| q.0), Some(12));
    assert_eq!(animals[1].pack_quarry.map(|q| q.0), Some(12));

    animals[4].alive = false;
    assign_pack_quarries(&mut animals);
    assert_eq!(animals[0].pack_quarry.map(|q| q.0), Some(11));
}

#[test]
fn packs_join_by_chains() {
    let mut animals = vec![
        wolf(1, 100.0, 100.0),
        wolf(2, 104.0, 100.0),
        wolf(3, 108.0, 100.0),
        rabbit(10, 112.0, 100.0),
    ];
    assign_pack_quarries(&mut animals);
    let q = animals[0].pack_quarry;
    assert!(q.is_some());
    assert_eq!(animals[1].pack_quarry, q);
    assert_eq!(animals[2].pack_quarry, q);
}
