use super::*;

#[test]
fn boundaries() {
    let max = 1000;
    assert_eq!(AgeStage::from_age(50, max), AgeStage::Infant);
    assert_eq!(AgeStage::from_age(150, max), AgeStage::Child);
    assert_eq!(AgeStage::from_age(280, max), AgeStage::Teen);
    assert_eq!(AgeStage::from_age(500, max), AgeStage::Adult);
    assert_eq!(AgeStage::from_age(800, max), AgeStage::Elder);
}

#[test]
fn zero_max_defaults_to_adult() {
    assert_eq!(AgeStage::from_age(123, 0), AgeStage::Adult);
}
