use crate::sim::nature::world_events::push_event;
use crate::sim::settlements::buildings::BuildingKind;
use crate::sim::simulation::Simulation;
use crate::sim::tribes::eras::Era;
use crate::sim::tribes::government::GovernmentKind;
use crate::sim::tribes::world_milestones::Milestone;

pub(crate) fn tick_milestones(sim: &mut Simulation) {
    let tick = sim.tick_count;
    let max_era = sim
        .tribes
        .lineage_eras
        .values()
        .copied()
        .max()
        .unwrap_or(Era::PreStone);
    let alive_count = sim.organisms.iter().filter(|o| o.alive).count();
    let mut new_ms: Vec<Milestone> = Vec::new();

    let any_discoveries = |key: &str| {
        sim.organisms
            .iter()
            .any(|o| o.alive && o.knowledge.discoveries().contains(key))
    };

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
    if !sim.culture.books().is_empty() {
        new_ms.push(Milestone::FirstBook);
    }
    if !sim.culture.religions().is_empty() {
        new_ms.push(Milestone::FirstReligion);
    }
    if !sim.war.battles().is_empty() {
        new_ms.push(Milestone::FirstWar);
    }
    if !sim.war.treaties().is_empty() {
        new_ms.push(Milestone::FirstTreaty);
    }

    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::School))
    {
        new_ms.push(Milestone::FirstSchool);
    }
    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::University))
    {
        new_ms.push(Milestone::FirstUniversity);
    }
    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::Factory))
    {
        new_ms.push(Milestone::FirstFactory);
    }
    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::Hospital))
    {
        new_ms.push(Milestone::FirstHospital);
    }
    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::TrainStation))
    {
        new_ms.push(Milestone::FirstTrain);
    }
    if sim
        .settlements
        .buildings
        .iter()
        .any(|b| b.is_operational() && matches!(b.kind, BuildingKind::Airport))
    {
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
        .tribes
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Republic))
    {
        new_ms.push(Milestone::RepublicBorn);
    }
    if sim
        .tribes
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Democracy | GovernmentKind::Federation))
    {
        new_ms.push(Milestone::DemocracyBorn);
    }
    if sim
        .tribes
        .governments
        .values()
        .any(|g| matches!(g.kind, GovernmentKind::Empire))
    {
        new_ms.push(Milestone::EmpireBorn);
    }

    if !sim.health.outbreaks().is_empty() {
        new_ms.push(Milestone::FirstPlague);
    }

    let mut headlines: Vec<(u64, String)> = Vec::new();
    for ms in new_ms {
        let key = ms.name().to_string();
        if sim.milestones_achieved.insert(key.clone()) {
            push_event(&mut sim.events, tick, "milestone", "the world", ms.description());
            headlines.push((tick, format!("{}: {}", ms.name(), ms.description())));
        }
    }
    for h in headlines {
        sim.add_headline(h);
    }
}
