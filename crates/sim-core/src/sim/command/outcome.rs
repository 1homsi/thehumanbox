//! What a command did, sent back to the client so its status line can say so
//! ("healed 3 people", "no one to revive here") instead of only "applied".
//!
//! A handler records its result with `Simulation::report`. Handlers that do not
//! report get the generic `applied` or `failed` code.

use super::{Command, Simulation, MAX_BRUSH_RADIUS, MAX_BRUSH_REACH};

/// A handler's own note on what it did. `code` is a fixed word the client maps to a sentence.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Report {
    pub code: &'static str,
    pub count: u32,
    pub name: Option<String>,
    /// Buildings a disaster damaged or destroyed, told beside whom it killed or hurt.
    pub buildings: u32,
    pub tribe: Option<String>,
    pub homes: bool,
}

/// The result of one command, as the client receives it.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct CommandOutcome {
    /// Whether the command changed the world (the same answer `apply_command` gives).
    pub applied: bool,
    /// What happened: a result code such as `healed`, `none_hurt` or `revived`, or `applied` / `failed`.
    pub code: &'static str,
    /// How many people or animals it touched, where that makes sense.
    pub count: u32,
    /// The one person it touched, when it touched exactly one.
    pub name: Option<String>,
    /// Buildings a disaster damaged or destroyed alongside the people it hit.
    pub buildings: u32,
    pub tribe: Option<String>,
    pub homes: bool,
}

impl CommandOutcome {
    pub(crate) fn failed() -> Self {
        Self {
            applied: false,
            code: "failed",
            count: 0,
            name: None,
            buildings: 0,
            tribe: None,
            homes: false,
        }
    }
}

impl Simulation {
    /// Record what the command in progress did. The last report wins.
    pub(crate) fn report(&mut self, code: &'static str, count: u32, name: Option<&str>) {
        self.divine.command_report = Some(Report {
            code,
            count,
            name: name.map(str::to_owned),
            buildings: 0,
            tribe: None,
            homes: false,
        });
    }

    /// Reports a result that touched `count` people. `name` is the person's name, given only when
    /// exactly one was touched; nobody touched reports `none_here`.
    pub(crate) fn report_people(&mut self, code: &'static str, count: u32, name: Option<&str>) {
        if count == 0 {
            self.report("none_here", 0, None);
        } else {
            self.report(code, count, if count == 1 { name } else { None });
        }
    }
}

/// The people and buildings a disaster could hit, as they were just before it, so the report after it
/// can say whom it hit rather than only that it happened.
pub(crate) struct DisasterBefore {
    /// Index into `organisms`, with health, infection and stored food, for everyone alive.
    people: Vec<(usize, f32, f32, u8)>,
    /// Building id, damage and whether it already lay in ruins.
    buildings: Vec<(u32, f32, bool, Option<String>, bool)>,
    /// Where the disaster lands and how far it reaches, when it lands somewhere.
    area: Option<(f32, f32, f32)>,
    /// Whether its handler's own report is the one to keep (smite and thunder name whom they struck).
    own_report: bool,
}

/// The least and most a tsunami's wave reaches from its coast point.
pub(super) const TSUNAMI_MIN_REACH: i32 = 6;
pub(super) const TSUNAMI_MAX_REACH: i32 = 20;

/// The tools that harm the world, where each lands and how far it reaches, as its handler works it out
/// (a radius of 0 means the handler's own default). `Some(None)` is a disaster with no one place (a
/// plague breaking out); `None` is any other command. Tornado and locusts move along a path, so their
/// reach is only the fallback when nothing changed.
fn disaster_area(cmd: &Command) -> Option<Option<(f32, f32, f32)>> {
    let or = |radius: i32, default: i32, max: i32| if radius <= 0 { default } else { radius.min(max) } as f32;
    let orf = |radius: f32, default: f32, max: f32| if radius <= 0.0 { default } else { radius.min(max) };
    let at = |x: f32, y: f32, r: f32| Some(Some((x, y, r.max(1.0))));
    match *cmd {
        Command::Hail { x, y, radius } => at(x as f32, y as f32, radius.clamp(2, 24) as f32),
        Command::Freeze { x, y, radius } => at(x as f32, y as f32, or(radius, 4, MAX_BRUSH_RADIUS)),
        Command::Ignite { x, y, radius } => at(x as f32, y as f32, radius.clamp(1, 21) as f32),
        Command::Earthquake { x, y, radius } => at(x as f32, y as f32, or(radius, 5, 16)),
        Command::Meteor { x, y, radius } => at(x as f32, y as f32, or(radius, 4, 12)),
        Command::Blight { x, y, radius } => at(x as f32, y as f32, or(radius, 5, MAX_BRUSH_RADIUS)),
        Command::Flood { x, y, radius } => at(x as f32, y as f32, or(radius, 4, MAX_BRUSH_RADIUS)),
        Command::Blizzard { x, y, radius } => at(x as f32, y as f32, or(radius, 6, MAX_BRUSH_RADIUS)),
        Command::Volcano { x, y, radius } => at(x as f32, y as f32, or(radius, 6, 12)),
        Command::Tornado { x, y, radius } => at(x as f32, y as f32, radius.clamp(4, 24) as f32),
        // Placeholder: the wave rises at the nearest sea, which `disaster_before` finds on the map.
        Command::Tsunami { x, y, radius } => at(
            x as f32,
            y as f32,
            radius.clamp(TSUNAMI_MIN_REACH, TSUNAMI_MAX_REACH) as f32,
        ),
        Command::Locusts { x, y, radius } => at(x as f32, y as f32, radius.clamp(6, 30) as f32),
        Command::Wildfire { x, y, radius } => at(x as f32, y as f32, radius.clamp(4, 20) as f32),
        Command::Smite { x, y, radius } | Command::Thunder { x, y, radius } => at(x, y, radius),
        Command::Poison { x, y, radius } => at(x, y, orf(radius, 3.0, MAX_BRUSH_REACH)),
        Command::Frenzy { x, y, radius } => at(x, y, orf(radius, 4.0, MAX_BRUSH_REACH)),
        Command::MeteorShower { x, y, radius } => at(x, y, orf(radius, 10.0, MAX_BRUSH_REACH)),
        Command::Nuke { x, y, radius } => at(
            x as f32,
            y as f32,
            super::nuke::NukeRings::of(radius).blast as f32,
        ),
        Command::Outbreak {
            x: Some(x),
            y: Some(y),
            radius,
            ..
        } => at(
            x,
            y,
            super::catastrophes::reach_f(radius, super::catastrophes::PLAGUE_REACH),
        ),
        Command::Outbreak { .. } => Some(None),
        Command::Sinkhole { x, y, radius } => at(
            x as f32,
            y as f32,
            super::catastrophes::reach_i(radius, super::catastrophes::SINKHOLE_REACH) as f32,
        ),
        Command::BlackHole { x, y, radius } => at(
            x,
            y,
            super::catastrophes::reach_f(radius, super::catastrophes::BLACK_HOLE_REACH),
        ),
        Command::AcidRain { x, y, radius } => at(
            x as f32,
            y as f32,
            super::catastrophes::reach_i(radius, super::catastrophes::ACID_REACH) as f32,
        ),
        _ => None,
    }
}

impl Simulation {
    /// The state a disaster command will be judged against, or None for a command that is not one.
    pub(crate) fn disaster_before(&self, cmd: &Command) -> Option<DisasterBefore> {
        let mut area = disaster_area(cmd)?;
        // A tsunami rises at the sea nearest the click, not at the click, and reaches its clamped radius from there.
        if let Command::Tsunami { x, y, radius } = *cmd {
            area = self.tsunami_coast(x, y).map(|(sx, sy)| {
                (
                    sx as f32,
                    sy as f32,
                    radius.clamp(TSUNAMI_MIN_REACH, TSUNAMI_MAX_REACH) as f32,
                )
            });
        }
        Some(DisasterBefore {
            people: self
                .organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| o.alive)
                .map(|(i, o)| (i, o.health, o.sickness.infection(), o.inv_food))
                .collect(),
            buildings: self
                .settlements
                .buildings
                .iter()
                .filter(|b| !b.decorative)
                .map(|b| {
                    (
                        b.id,
                        b.damage,
                        b.is_ruined(),
                        b.owner_lineage.map(String::from),
                        crate::sim::settlements::vacancy::is_home(b.kind),
                    )
                })
                .collect(),
            area,
            own_report: matches!(cmd, Command::Smite { .. } | Command::Thunder { .. }),
        })
    }

    /// Says whom a disaster hit: the people it killed, else those it hurt, else those it made sick,
    /// else those it took food from, else the buildings it damaged, else (for one that takes time, like
    /// a spreading fire or rising water) the people in its reach, else that nobody was in its way.
    /// Smite and thunder keep their own report; for the rest any report a nested strike left (a tornado
    /// smites each tile it crosses) is replaced by the whole disaster's count.
    pub(crate) fn report_disaster(&mut self, before: DisasterBefore) {
        let keep_report = before.own_report && self.divine.command_report.is_some();
        let (mut killed, mut hurt, mut sick, mut robbed) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
        for &(i, health, infection, food) in &before.people {
            let Some(o) = self.organisms.get(i) else { continue };
            // A handler can leave someone at no health for the next tick to bury: that is a death.
            if !o.alive || (health > 0.0 && o.health <= 0.0) {
                killed.push(i);
            } else if o.health < health - 0.001 {
                hurt.push(i);
            } else if o.sickness.infection() > infection + 0.001 {
                sick.push(i);
            } else if o.inv_food < food {
                robbed.push(i);
            }
        }
        let hit: Vec<&(u32, f32, bool, Option<String>, bool)> = before
            .buildings
            .iter()
            .filter(|&&(id, damage, ruined, _, _)| {
                self.settlements
                    .buildings
                    .iter()
                    .find(|b| b.id == id)
                    .is_none_or(|b| b.damage > damage + 0.001 || (b.is_ruined() && !ruined))
            })
            .collect();
        // A village remembers one calamity even if it struck many residents.
        let harmed: std::collections::BTreeSet<String> = killed
            .iter()
            .chain(&hurt)
            .chain(&sick)
            .chain(&robbed)
            .map(|&i| self.organisms[i].lineage_id.to_string())
            .chain(hit.iter().filter_map(|b| b.3.clone()))
            .filter(|id| !id.is_empty())
            .collect();
        if !harmed.is_empty() {
            for lineage in &harmed {
                self.adjust_faith(lineage, -2, "harm");
            }
            for o in &mut self.organisms {
                if o.alive && harmed.contains(o.lineage_id.as_str()) {
                    o.gratitude = (o.gratitude - 0.12).max(0.0);
                    if o.fear_level < 0.5 {
                        o.think("fearing the wrath of the gods", self.tick_count);
                    }
                }
            }
        }
        if keep_report {
            return;
        }
        let damaged = hit.len();
        let homes = !hit.is_empty() && hit.iter().all(|b| b.4);
        let tribe = match hit.first().and_then(|b| b.3.as_deref()) {
            Some(owner) if hit.iter().all(|b| b.3.as_deref() == Some(owner)) => self
                .tribes
                .lineage_names
                .get(owner)
                .cloned()
                .filter(|name| !name.is_empty()),
            _ => None,
        };
        let name_of =
            |sim: &Simulation, list: &[usize]| (list.len() == 1).then(|| sim.organisms[list[0]].name.clone());
        for (code, list) in [
            ("disaster_killed", &killed),
            ("disaster_hurt", &hurt),
            ("disaster_sick", &sick),
            ("disaster_food", &robbed),
        ] {
            if !list.is_empty() {
                let name = name_of(self, list);
                self.report(code, list.len() as u32, name.as_deref());
                if let Some(report) = self.divine.command_report.as_mut() {
                    report.buildings = damaged as u32;
                    report.tribe = tribe;
                    report.homes = homes;
                }
                return;
            }
        }
        if damaged > 0 {
            self.report("disaster_buildings", damaged as u32, None);
            if let Some(report) = self.divine.command_report.as_mut() {
                report.buildings = damaged as u32;
                report.tribe = tribe;
                report.homes = homes;
            }
            return;
        }
        let in_reach: Vec<usize> = match before.area {
            Some((x, y, r)) => self
                .organisms
                .iter()
                .enumerate()
                .filter(|(_, o)| o.alive && (o.x - x).hypot(o.y - y) <= r)
                .map(|(i, _)| i)
                .collect(),
            None => Vec::new(),
        };
        if !in_reach.is_empty() {
            let name = name_of(self, &in_reach);
            return self.report("disaster_in_reach", in_reach.len() as u32, name.as_deref());
        }
        self.report("disaster_none", 0, None);
    }
}
