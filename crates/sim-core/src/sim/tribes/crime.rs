//! Crime and justice. In a tribe whose wealth is uneven (see `inequality.rs`),
//! an adult from the poorest quarter sometimes steals from a richer neighbor.
//! Some thefts are seen, and the tribe's government answers each one: a tribe
//! with no state gets the goods back and the thief is shamed, a monarchy, empire
//! or theocracy fines the thief into its treasury and flogs them, and a
//! republic, democracy, federation or corporation tries the thief and keeps the
//! fine. A thief may kill the victim to get away; a killer who is seen is
//! executed by a state, and in a tribe the goods are taken back. The tribe's laws matter:
//! one against theft makes thieves easier to catch, one against murder makes killings
//! rarer and killers easier to catch, and property rights send half of the recovered goods back to
//! their owner instead of the treasury. Every theft and
//! killing is written into the chronicle and counted on the tribe card.

use super::government::Laws;
use super::government::{Government, GovernmentKind, LawKind};
use super::ports::*;
use rand::RngExt;
use serde::{Deserialize, Serialize};

/// Fewest living people in a tribe for crime to count (as for unrest).
const MIN_PEOPLE_FOR_CRIME: usize = 8;
/// How much more than the poorest quarter a person must hold to be robbed.
const ROBBABLE_GAP: u32 = 3;
/// Gap at which a tribe starts to see thefts, and the gap at which it sees the most.
/// Wealth starts even (everyone holds the same), so a small gap already counts.
const THEFT_FROM_GINI: f32 = 0.08;
const THEFT_FULL_GINI: f32 = 0.3;
/// Chance per day that a tribe with the widest gap has a theft.
const THEFT_PER_DAY: f32 = 0.15;
/// Chance that a theft ends with the victim killed.
const MURDER_SHARE: f32 = 0.05;
/// Added to the chance that a theft is seen where the law forbids theft: people watch for it.
const THEFT_LAW_WATCH: f32 = 0.15;
/// The same for a killing, where the law forbids murder: people look for the killer.
const MURDER_LAW_HUNT: f32 = 0.2;
/// Share of the killings that still happen where the law forbids murder.
const MURDER_LAW_LEFT: f32 = 0.6;

/// What a tribe's crime has come to, kept for the tribe card.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CrimeTally {
    /// Thefts, seen or not.
    pub thefts: u32,
    /// Victims killed by a thief.
    pub murders: u32,
    /// Thefts that were seen and answered by the tribe's government.
    pub punished: u32,
}

/// How a seen theft is answered, by the kind of government.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Verdict {
    /// Nobody saw it.
    Unseen,
    /// No state: the goods go back to the victim and the thief is shamed.
    Returned,
    /// Monarchy, empire or theocracy: the thief pays the fine into the treasury and is flogged.
    Fined,
    /// Republic, democracy, federation or corporation: a trial, the fine goes to the treasury.
    Tried,
}

/// The outcome of one theft, rolled before it is settled.
#[derive(Clone, Copy, Debug)]
struct Roll {
    caught: bool,
    murder: bool,
}

/// Chance that a theft is seen, by the kind of government (no government counts as tribal).
fn caught_chance(kind: GovernmentKind) -> f32 {
    match kind {
        GovernmentKind::Tribal | GovernmentKind::Chiefdom => 0.4,
        GovernmentKind::Monarchy | GovernmentKind::Empire | GovernmentKind::Theocracy => 0.6,
        GovernmentKind::Republic
        | GovernmentKind::Democracy
        | GovernmentKind::Federation
        | GovernmentKind::Corporate => 0.8,
    }
}

fn target_near(sim: &impl World, members: &[usize], thief: usize) -> Option<usize> {
    let me = &sim.people()[thief];
    members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &sim.people()[i];
            o.alive()
                && o.health() > 0.
                && o.can_teach()
                && o.wealth().saturating_sub(me.wealth()) >= ROBBABLE_GAP
                && (o.x() - me.x()).abs().max((o.y() - me.y()).abs()) <= 3.
                && !me.close_kin(o)
                && !me.friend(o.id().as_str())
                && !o.friend(me.id().as_str())
                && me.trust().get(o.id().as_str()).is_none_or(|&t| t < 0.4)
        })
        .max_by_key(|&i| (sim.people()[i].wealth(), std::cmp::Reverse(i)))
}

fn witnesses(sim: &impl World, members: &[usize], thief: usize, victim: usize) -> f32 {
    let at = &sim.people()[victim];
    members
        .iter()
        .copied()
        .filter(|&i| {
            let o = &sim.people()[i];
            i != thief
                && i != victim
                && o.alive()
                && o.can_teach()
                && o.health() > 0.4
                && o.fear_level() < 0.6
                && (o.x() - at.x()).abs().max((o.y() - at.y()).abs()) <= 4.
        })
        .map(|i| {
            if matches!(sim.people()[i].specialty(), Some("guard" | "officer")) {
                0.6
            } else {
                0.15
            }
        })
        .sum::<f32>()
        .min(1.)
}

/// Settles the two draws of a theft from the share of the act that bystanders `seen` and the tribe's laws.
fn roll_theft(government: Option<&Government>, seen: f32, caught: f32, murder: f32) -> Roll {
    let law = |kind| government.is_some_and(|g| g.has_law(kind));
    let murder_law = law(LawKind::NoMurder);
    let murder_left = if murder_law { MURDER_LAW_LEFT } else { 1.0 };
    let murder = murder < MURDER_SHARE * (1. - seen) * murder_left;
    let mut chance = caught_chance(government.map_or(GovernmentKind::Tribal, |g| g.kind));
    if law(LawKind::NoTheft) {
        chance += THEFT_LAW_WATCH;
    }
    if murder && murder_law {
        chance += MURDER_LAW_HUNT;
    }
    Roll {
        caught: caught < chance * (0.25 + 0.75 * seen),
        murder,
    }
}

fn verdict_for(kind: GovernmentKind, caught: bool) -> Verdict {
    if !caught {
        return Verdict::Unseen;
    }
    match kind {
        GovernmentKind::Tribal | GovernmentKind::Chiefdom => Verdict::Returned,
        GovernmentKind::Monarchy | GovernmentKind::Empire | GovernmentKind::Theocracy => Verdict::Fined,
        GovernmentKind::Republic
        | GovernmentKind::Democracy
        | GovernmentKind::Federation
        | GovernmentKind::Corporate => Verdict::Tried,
    }
}

/// Once a day: in each tribe whose wealth is uneven, a theft may happen. Tribes are visited
/// in id order and the random draws happen only for tribes that are uneven enough, so the
/// same seed gives the same crimes on every run.
pub(crate) fn tick_crime(sim: &mut impl World, tick: u64) {
    let mut tribes: Vec<(String, f32)> = sim
        .inequality()
        .into_iter()
        .filter(|(_, _, people)| *people >= MIN_PEOPLE_FOR_CRIME)
        .map(|(lid, gini, _)| (lid, gini))
        .collect();
    tribes.sort_by(|a, b| a.0.cmp(&b.0));
    for (lid, gini) in tribes {
        let uneven = ((gini - THEFT_FROM_GINI) / (THEFT_FULL_GINI - THEFT_FROM_GINI)).clamp(0.0, 1.0);
        if uneven <= 0.0 || sim.draws().random::<f32>() >= THEFT_PER_DAY * uneven {
            continue;
        }
        let members: Vec<usize> = sim
            .people()
            .iter()
            .enumerate()
            .filter(|(_, o)| o.alive() && o.lineage_id() == lid)
            .map(|(i, _)| i)
            .collect();
        // Draw one potential offender. No nearby target means no theft.
        let mut wealth: Vec<u32> = members.iter().map(|&i| sim.people()[i].wealth()).collect();
        wealth.sort_unstable();
        let poor_line = wealth[wealth.len() / 4];
        let thieves: Vec<usize> = members
            .iter()
            .copied()
            .filter(|&i| {
                let o = &sim.people()[i];
                o.wealth() <= poor_line
                    && o.age_stage() == AgeStage::Adult
                    && o.health() > 0.4
                    && !o.has_journey()
                    && !o.has_work()
                    && !o.has_mounted_vehicle()
            })
            .collect();
        if thieves.is_empty() {
            continue;
        }
        let thief = thieves[sim.draws().random_range(0..thieves.len())];
        let Some(victim) = target_near(sim, &members, thief) else {
            continue;
        };
        let seen = witnesses(sim, &members, thief, victim);
        let (caught, murder) = (sim.draws().random::<f32>(), sim.draws().random::<f32>());
        let roll = roll_theft(sim.tribes().governments.get(&lid), seen, caught, murder);
        settle_theft(sim, &lid, thief, victim, roll, tick);
    }
}

/// Moves the goods, applies the verdict and writes the theft into the chronicle. A killing
/// takes the victim's life first. A killer who is seen is executed by a state; in a tribe
/// the goods are taken back from them instead.
fn settle_theft(sim: &mut impl World, lid: &str, thief: usize, victim: usize, roll: Roll, tick: u64) {
    let kind = sim
        .tribes()
        .governments
        .get(lid)
        .map(|g| g.kind)
        .unwrap_or(GovernmentKind::Tribal);
    let stolen = (sim.people()[victim].wealth() / 4)
        .max(1)
        .min(sim.people()[victim].wealth())
        .min(u32::MAX - sim.people()[thief].wealth());
    if stolen == 0 {
        return;
    }
    {
        let member = &mut sim.people_mut()[victim];
        member.set_wealth(member.wealth() - stolen);
    }
    {
        let member = &mut sim.people_mut()[thief];
        member.set_wealth(member.wealth() + stolen);
    }

    let tribe = sim
        .tribes()
        .lineage_names
        .get(lid)
        .cloned()
        .unwrap_or_else(|| "a tribe".into());
    let thief_name = sim.people()[thief].name().to_string();
    let victim_name = sim.people()[victim].name().to_string();

    let verdict = verdict_for(kind, roll.caught);
    let mut executed = false;
    let verdict_text = match verdict {
        Verdict::Unseen => "nobody saw it".to_string(),
        Verdict::Returned => {
            // The goods go back to the victim, or to their kin when the victim is dead.
            {
                let member = &mut sim.people_mut()[thief];
                member.set_wealth(member.wealth().saturating_sub(stolen));
            }
            {
                let member = &mut sim.people_mut()[victim];
                member.set_wealth(member.wealth().saturating_add(stolen));
            }
            {
                let member = &mut sim.people_mut()[thief];
                member.set_comfort((member.comfort() - 0.1).max(0.0));
            }
            "caught, the goods went back and the thief was shamed".to_string()
        }
        Verdict::Fined | Verdict::Tried => {
            {
                let member = &mut sim.people_mut()[thief];
                member.set_wealth(member.wealth().saturating_sub(stolen));
            }
            // Where property is protected by law half of the goods go back to their owner (or the owner's heirs).
            let restored = if sim.has_law(lid, LawKind::PropertyRights) {
                stolen.div_ceil(2)
            } else {
                0
            };
            {
                let member = &mut sim.people_mut()[victim];
                member.set_wealth(member.wealth().saturating_add(restored));
            }
            let fine = stolen - restored;
            if let Some(government) = sim.tribes_mut().governments.get_mut(lid) {
                government.treasury += u64::from(fine);
            }
            if roll.murder {
                executed = true;
                if verdict == Verdict::Tried {
                    "caught and tried, executed for the killing".to_string()
                } else {
                    "caught, executed for the killing".to_string()
                }
            } else if verdict == Verdict::Fined {
                {
                    let member = &mut sim.people_mut()[thief];
                    member.set_health((member.health() - 0.2).max(0.05));
                }
                if restored > 0 {
                    format!("caught, made to give back {restored}, fined {fine} and flogged")
                } else {
                    format!("caught, fined {stolen} into the treasury and flogged")
                }
            } else if restored > 0 {
                format!("caught and tried, made to give back {restored} and fined {fine}")
            } else {
                format!("caught and tried, the fine of {stolen} went to the treasury")
            }
        }
    };

    let detail = format!("stole {stolen} from {victim_name} of {tribe}; {verdict_text}");
    sim.event(tick, "theft", Who::Named(&thief_name), &detail);
    sim.people_mut()[thief].log_life(tick, "crime", detail.clone());
    if roll.caught {
        let id = sim.people()[thief].id().to_string();
        let o = &mut sim.people_mut()[victim];
        let trust = o.trust_mut(id);
        *trust = (*trust - 0.35).max(-1.);
        o.log_life(tick, "crime", format!("robbed by {thief_name}"));
    }
    {
        let tally = sim.tribes_mut().lineage_crime.entry(lid.to_string()).or_default();
        tally.thefts += 1;
        if verdict != Verdict::Unseen {
            tally.punished += 1;
        }
    }
    let mut headlines: Vec<String> = Vec::new();
    if verdict != Verdict::Unseen {
        headlines.push(format!(
            "\u{2696}\u{FE0F} {thief_name} of {tribe} was caught stealing from {victim_name}: {verdict_text}."
        ));
    }

    if roll.murder {
        // The victim dies of the wound here; the mortality phase writes the death.
        {
            let member = &mut sim.people_mut()[victim];
            member.set_health(0.0);
        }
        if roll.caught {
            let killer = sim.people()[thief].id();
            sim.people_mut()[victim].slain_by(killer, tick);
        } else {
            // Nobody saw who it was, so the family has nobody to blame.
            sim.people_mut()[victim].mark_harm(Harm::Murder, tick);
        }
        sim.tribes_mut()
            .lineage_crime
            .entry(lid.to_string())
            .or_default()
            .murders += 1;
        let text = format!("{thief_name} killed {victim_name} of {tribe} to get away with the goods");
        sim.event(tick, "murder", Who::Named(&thief_name), &text);
        headlines.push(format!("\u{1F5E1}\u{FE0F} {text}."));
    }
    if executed {
        // The state's sentence: the killer dies of the execution, not of a wound.
        {
            let member = &mut sim.people_mut()[thief];
            member.set_health(0.0);
        }
        sim.people_mut()[thief].mark_harm(Harm::Execution, tick);
    }

    for line in headlines {
        sim.add_headline((tick, line));
    }
}

#[cfg(test)]
#[path = "crime_tests.rs"]
mod tests;
