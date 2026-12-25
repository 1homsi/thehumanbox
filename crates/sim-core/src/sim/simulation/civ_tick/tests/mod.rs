//! Civilisation tick tests, grouped by what they cover. `test_org` is shared by
//! every group.

use super::*;
use crate::organism::organism::Organism;
use crate::sim::test_support::person;

pub(crate) fn test_org(id: &str, name: &str, lineage: &str, x: f32, y: f32) -> Organism {
    let mut org = person(id, name, lineage, (x, y), 0, 20_000);
    org.alive = true;
    org.age = 1500;
    org.energy = 0.8;
    org.loneliness = 0.85;
    org
}

mod building_budget;
mod construction;
mod people;
mod politics_and_faith;
mod scenery_and_homes;
