use super::medicine::{DiseaseKind, Outbreak, TreatmentKind};
use super::ports::{Age, Chance, Healing, News, Patients};
use super::Health;
use std::collections::BTreeMap;

/// Diseases progress and spread on this cadence.
pub(crate) const DISEASE_STEP: u64 = 100;

/// Health a disease takes per step, per point of lethality, untreated.
const DISEASE_HARM: f32 = 4.0;

/// Chance per step and contact, per point of contagion.
const DISEASE_SPREAD: f32 = 0.25;

/// How often each disease turns up: colds all the time, plague rarely.
fn introduction_weight(kind: DiseaseKind) -> u32 {
    match kind {
        DiseaseKind::Cold => 10,
        DiseaseKind::Flu | DiseaseKind::Fever => 6,
        DiseaseKind::Influenza | DiseaseKind::Scurvy => 3,
        DiseaseKind::Pox | DiseaseKind::Malaria => 2,
        DiseaseKind::Cholera | DiseaseKind::Tuberculosis => 2,
        DiseaseKind::Plague => 1,
    }
}

fn disease_kind(name: &str) -> Option<DiseaseKind> {
    Some(match name {
        "cold" => DiseaseKind::Cold,
        "flu" => DiseaseKind::Flu,
        "fever" => DiseaseKind::Fever,
        "plague" => DiseaseKind::Plague,
        "cholera" => DiseaseKind::Cholera,
        "pox" => DiseaseKind::Pox,
        "tuberculosis" => DiseaseKind::Tuberculosis,
        "influenza" => DiseaseKind::Influenza,
        "malaria" => DiseaseKind::Malaria,
        "scurvy" => DiseaseKind::Scurvy,
        _ => return None,
    })
}

/// The share of a disease's harm the best treatment of an age removes.
fn treatment_relief(age: Age, kind: DiseaseKind) -> f32 {
    use TreatmentKind::*;
    [
        Herbal,
        Bloodletting,
        Quinine,
        Antibiotics,
        Vaccine,
        Surgery,
        GeneTherapy,
    ]
    .into_iter()
    .filter(|t| t.first_age() <= age)
    .map(|t| t.effectiveness(kind))
    .fold(0.0f32, f32::max)
    .clamp(0.0, 0.98)
}

/// How near two people must be for one to catch what the other has, squared.
const CONTACT_REACH_SQUARED: f32 = 6.0;

/// How long someone who got over a disease cannot catch it again.
const IMMUNITY_TICKS: u64 = 50000;

/// Those who know medicine keep their distance and wash: they catch less and suffer less.
fn own_care(world: &impl Healing, who: usize) -> f32 {
    if world.knows_medicine(who) {
        0.6
    } else {
        1.0
    }
}

/// Half the time nothing new turns up; when something does, mild illnesses are far likelier than
/// deadly ones.
pub(crate) fn introduce_disease(world: &mut (impl Patients + Healing + Chance + News), tick: u64) {
    let age = world.newest_age();
    if world.roll() < 0.5 {
        return;
    }
    let candidates: Vec<DiseaseKind> = [
        DiseaseKind::Cold,
        DiseaseKind::Flu,
        DiseaseKind::Fever,
        DiseaseKind::Plague,
        DiseaseKind::Cholera,
        DiseaseKind::Pox,
        DiseaseKind::Tuberculosis,
        DiseaseKind::Influenza,
        DiseaseKind::Malaria,
        DiseaseKind::Scurvy,
    ]
    .into_iter()
    .filter(|k| k.first_age() <= age)
    .collect();
    let total: u32 = candidates.iter().map(|&k| introduction_weight(k)).sum();
    if total == 0 {
        return;
    }
    let mut roll = world.weight(total);
    let Some(kind) = candidates.iter().copied().find(|&k| {
        let w = introduction_weight(k);
        if roll < w {
            true
        } else {
            roll -= w;
            false
        }
    }) else {
        return;
    };
    let alive: Vec<usize> = (0..world.count()).filter(|&who| world.alive(who)).collect();
    if alive.is_empty() {
        return;
    }
    let who = alive[world.pick(alive.len())];
    if world.protected(who) || !world.sickness_mut(who).catch(kind.name(), tick) {
        return;
    }
    let name = world.name(who);
    world.event("got_sick", &name, &format!("contracted {}", kind.name()));
}

/// One step of every disease: it passes to those nearby, wears the sick down and runs its course.
pub(crate) fn spread_disease(
    health: &mut Health,
    world: &mut (impl Patients + Healing + Chance + News),
    tick: u64,
) {
    pass_on(world, tick);
    let mut deaths: Vec<String> = Vec::new();
    for who in 0..world.count() {
        if !world.alive(who) {
            continue;
        }
        if world.sickness(who).has_disease() {
            suffer(world, who, tick);
        }
        if deaths.len() < 5 && world.dying(who) {
            deaths.push(world.name(who));
        }
    }
    for name in &deaths {
        world.event("disease_death", name, "succumbed to illness");
    }
    announce_outbreaks(health, world, tick);
}

fn pass_on(world: &mut (impl Patients + Healing + Chance), tick: u64) {
    let sick: Vec<usize> = (0..world.count())
        .filter(|&who| world.alive(who) && world.sickness(who).has_disease())
        .collect();
    let contacts = world.contacts(&sick, CONTACT_REACH_SQUARED);
    let mut caught: Vec<(usize, DiseaseKind)> = Vec::new();
    for (&from, near) in sick.iter().zip(&contacts) {
        let carried: Vec<DiseaseKind> = world
            .sickness(from)
            .diseases()
            .iter()
            .filter_map(|(d, _)| disease_kind(d))
            .collect();
        for &to in near {
            if world.protected(to) {
                continue;
            }
            let care = own_care(world, to);
            for &kind in &carried {
                if world.roll() < kind.contagion() * DISEASE_SPREAD * care {
                    caught.push((to, kind));
                }
            }
        }
    }
    for (who, kind) in caught {
        world.sickness_mut(who).catch(kind.name(), tick);
    }
}

/// Untreated, a plague usually kills; a cold never does. Medicine and the treatments of later ages take
/// most of the harm away.
fn suffer(world: &mut (impl Patients + Healing), who: usize, tick: u64) {
    let age = world.age_of(who);
    let care = own_care(world, who);
    let carried: Vec<DiseaseKind> = world
        .sickness(who)
        .diseases()
        .iter()
        .filter_map(|(d, _)| disease_kind(d))
        .collect();
    for kind in carried {
        let harm = kind.lethality() * DISEASE_HARM * care * (1.0 - treatment_relief(age, kind));
        let dying = world.harm(who, harm);
        let sickness = world.sickness_mut(who);
        sickness.worsen_to((kind.lethality() * 8.0).min(0.7));
        if dying {
            sickness.worsen_to(0.31);
        }
    }
    world
        .sickness_mut(who)
        .recover(tick + IMMUNITY_TICKS, |disease, started| {
            disease_kind(disease).is_some_and(|kind| tick - started > u64::from(kind.duration_ticks()))
        });
}

/// Once a disease takes hold of five people in a tribe, it is news.
fn announce_outbreaks(health: &mut Health, world: &mut (impl Patients + News), tick: u64) {
    let mut cases: BTreeMap<(String, String), (u32, f32, f32)> = BTreeMap::new();
    for who in (0..world.count()).filter(|&who| world.alive(who)) {
        for (disease, _) in world.sickness(who).diseases() {
            let (x, y) = world.position(who);
            let case = cases.entry((world.tribe(who), disease.clone())).or_default();
            case.0 += 1;
            case.1 += x;
            case.2 += y;
        }
    }
    for ((tribe, disease), (n, sx, sy)) in cases {
        let Some(kind) = disease_kind(&disease) else {
            continue;
        };
        if n < 5 || kind.lethality() < 0.01 || health.ongoing(tick).any(|o| o.kind == kind) {
            continue;
        }
        health.record(Outbreak {
            kind,
            epicenter: [(sx / n as f32) as i32, (sy / n as f32) as i32],
            started_tick: tick,
            affected_count: n,
            deaths: 0,
        });
        let tribe = world.tribe_name(&tribe).unwrap_or_else(|| "a tribe".into());
        world.event("outbreak", &tribe, &format!("{} spreads", kind.name()));
        let (first, rest) = kind.name().split_at(1);
        world.headline(format!(
            "\u{1F912} {}{rest} spreads among the {tribe}.",
            first.to_uppercase()
        ));
    }
}
