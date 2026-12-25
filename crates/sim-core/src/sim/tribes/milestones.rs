use super::eras::Era;
use super::government::GovernmentKind;
use super::ports::*;
use super::world_milestones::Milestone;

pub(crate) fn tick_milestones(sim: &mut impl World) {
    let tick = sim.now();
    let max_era = sim
        .tribes()
        .lineage_eras
        .values()
        .copied()
        .max()
        .unwrap_or(Era::PreStone);
    let alive_count = sim.people().iter().filter(|o| o.alive()).count();
    let mut new_ms: Vec<Milestone> = Vec::new();

    let any_discoveries = |key: &str| sim.people().iter().any(|o| o.alive() && o.knows(key));

    if any_discoveries("fire") {
        new_ms.push(Milestone::FirstFire);
    }
    if any_discoveries("stone_tools") {
        new_ms.push(Milestone::FirstTool);
    }
    if any_discoveries("shelter") {
        new_ms.push(Milestone::FirstShelter);
    }
    if any_discoveries("writing") {
        new_ms.push(Milestone::FirstWriting);
    }
    if sim.has_books() {
        new_ms.push(Milestone::FirstBook);
    }
    if sim.has_religions() {
        new_ms.push(Milestone::FirstReligion);
    }
    if sim.has_battles() {
        new_ms.push(Milestone::FirstWar);
    }
    if sim.pacts().next().is_some() {
        new_ms.push(Milestone::FirstTreaty);
    }

    if sim.operating(BuildingKind::School) {
        new_ms.push(Milestone::FirstSchool);
    }
    if sim.operating(BuildingKind::University) {
        new_ms.push(Milestone::FirstUniversity);
    }
    if sim.operating(BuildingKind::Factory) {
        new_ms.push(Milestone::FirstFactory);
    }
    if sim.operating(BuildingKind::Hospital) {
        new_ms.push(Milestone::FirstHospital);
    }
    if sim.operating(BuildingKind::TrainStation) {
        new_ms.push(Milestone::FirstTrain);
    }
    if sim.operating(BuildingKind::Airport) {
        new_ms.push(Milestone::FirstPlane);
    }

    if alive_count >= 100 {
        new_ms.push(Milestone::Pop100);
    }
    if alive_count >= 500 {
        new_ms.push(Milestone::Pop500);
    }
    if alive_count >= 1000 {
        new_ms.push(Milestone::Pop1000);
    }
    if alive_count >= 5000 {
        new_ms.push(Milestone::Pop5000);
    }

    if max_era >= Era::Renaissance {
        new_ms.push(Milestone::Renaissance);
    }
    if max_era >= Era::Industrial {
        new_ms.push(Milestone::Enlightenment);
    }
    if max_era >= Era::Information {
        new_ms.push(Milestone::InternetAge);
    }

    if sim
        .tribes()
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Republic))
    {
        new_ms.push(Milestone::RepublicBorn);
    }
    if sim
        .tribes()
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Democracy | GovernmentKind::Federation))
    {
        new_ms.push(Milestone::DemocracyBorn);
    }
    if sim
        .tribes()
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Empire))
    {
        new_ms.push(Milestone::EmpireBorn);
    }

    if sim.has_outbreaks() {
        new_ms.push(Milestone::FirstPlague);
    }

    let mut headlines: Vec<(u64, String)> = Vec::new();
    for ms in new_ms {
        let key = ms.name().to_string();
        if sim.first(key) {
            sim.event(tick, "milestone", Who::Named("the world"), ms.description());
            headlines.push((tick, format!("{}: {}", ms.name(), ms.description())));
        }
    }
    for h in headlines {
        sim.add_headline(h);
    }
}
