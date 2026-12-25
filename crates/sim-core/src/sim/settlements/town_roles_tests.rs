use super::*;

#[test]
fn the_land_round_a_town_decides_its_role() {
    let farm = TownLand {
        fertile: 400,
        ..Default::default()
    };
    assert_eq!(farm.role(false), TownRole::Farming);
    let mine = TownLand {
        fertile: 100,
        rock: 60,
        mineral: 20,
        ..Default::default()
    };
    assert_eq!(mine.role(false), TownRole::Mining);
    let harbour = TownLand {
        fertile: 100,
        coast: 40,
        ..Default::default()
    };
    assert_eq!(harbour.role(false), TownRole::Harbour);
    let wood = TownLand {
        fertile: 60,
        forest: 500,
        ..Default::default()
    };
    assert_eq!(wood.role(false), TownRole::Timber);
    let poor = TownLand {
        fertile: 40,
        ..Default::default()
    };
    assert_eq!(poor.role(false), TownRole::Mixed);
    let hub = TownLand { junction: 3, ..farm };
    assert_eq!(hub.role(false), TownRole::Trade);
    assert_eq!(hub.role(true), TownRole::Capital);
}
