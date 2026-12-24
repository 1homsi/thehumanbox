use super::*;

pub(crate) fn apply_repairs(sim: &mut Simulation, exposed: &HashSet<usize>) {
    let mut assigned_workers = HashSet::default();
    let mut restored_events = Vec::new();
    let living_lineages: HashSet<String> = sim
        .organisms
        .iter()
        .filter(|o| o.alive)
        .map(|o| o.lineage_id.to_string())
        .collect();
    let orphans = crate::sim::transport::networks::orphans(sim);
    let mut crews: Option<RepairCrews> = None;

    for building_index in 0..sim.settlements.buildings.len() {
        if exposed.contains(&building_index) {
            continue;
        }
        let building = &sim.settlements.buildings[building_index];
        if !building.is_complete()
            || building.decorative
            || !building.is_damaged()
            || !supports_damage(building.kind)
            || orphans.contains_key(&building.id)
        {
            continue;
        }
        // Do not spend whole material units on imperceptible daily wear.
        if building.damage_fraction() < 0.08 && !building.is_ruined() {
            continue;
        }
        let reclaimable = building.is_ruined()
            && building
                .owner_lineage
                .as_ref()
                .is_none_or(|owner| !living_lineages.contains(owner.as_str()));
        let (x, y, kind) = (building.x, building.y, building.kind);
        let funded = building.owner_lineage.is_some_and(|owner| {
            sim.economy.labor.get(owner.as_str()).is_some_and(|m| m.recession)
                && sim
                    .tribes
                    .governments
                    .get(owner.as_str())
                    .is_some_and(|g| g.treasury > 5)
        }) && !reclaimable;
        let applicant = |index: usize| {
            funded
                && crate::sim::economy::livelihoods::seeking(&sim.organisms[index])
                && sim.organisms[index].wealth < u32::MAX
        };
        let crews = crews.get_or_insert_with(|| RepairCrews::gather(&sim.organisms));
        let Some(worker_index) = crews
            .near(x, y)
            .filter(|&&(index, _, _, _)| !assigned_workers.contains(&index))
            .filter(|&&(_, _, _, tribe)| reclaimable || building.owner_lineage == Some(tribe))
            .filter_map(|&(index, ox, oy, _)| {
                let distance = (ox - x as f32).abs() + (oy - y as f32).abs();
                (distance <= REPAIR_REACH).then_some((distance, index))
            })
            .min_by(|(distance_a, index_a), (distance_b, index_b)| {
                // Give local job seekers first refusal without diverting distant crews.
                let priority = |d: f32, i| !(d <= 3. && applicant(i));
                priority(*distance_a, *index_a)
                    .cmp(&priority(*distance_b, *index_b))
                    .then_with(|| distance_a.total_cmp(distance_b))
                    .then_with(|| index_a.cmp(index_b))
            })
            .map(|(_, index)| index)
        else {
            continue;
        };
        let lineage = sim.organisms[worker_index].lineage_id;
        let plan = repair_plan(kind);
        let Some(unit) = plan.next_unit(building.damage_fraction()) else {
            continue;
        };
        if !pooled_resource_available(sim, &lineage, unit) {
            continue;
        }
        // Recruiting reach is not working reach. Repairs should create real
        // journeys just like new construction, rather than happen remotely.
        let (width, height) = building.footprint();
        let worker = &sim.organisms[worker_index];
        let distance = (worker.x - worker.x.clamp(x as f32, x as f32 + f32::from(width) - 1.0)).abs()
            + (worker.y - worker.y.clamp(y as f32, y as f32 + f32::from(height) - 1.0)).abs();
        if distance > 3.0 {
            // Check the whole perimeter: a blocked corner needn't close
            // the entire frontage of a factory or airport.
            let right = x + i32::from(width);
            let bottom = y + i32::from(height);
            let target = (y..bottom)
                .flat_map(|ty| [(x - 1, ty), (right, ty)])
                .chain((x..right).flat_map(|tx| [(tx, y - 1), (tx, bottom)]))
                .filter(|&(tx, ty)| {
                    let tile = sim.grid.get(tx, ty);
                    tile.walkable()
                        && !matches!(tile, Tile::Fire | Tile::Water | Tile::Flooded)
                        && sim.grid.hazard_at(tx, ty) < 0.45
                })
                .min_by_key(|&(tx, ty)| (worker.x as i32).abs_diff(tx) + (worker.y as i32).abs_diff(ty));
            if let Some(target) = target {
                assigned_workers.insert(worker_index);
                let worker = &mut sim.organisms[worker_index];
                if worker
                    .journey
                    .as_ref()
                    .is_none_or(|journey| journey.target != target)
                {
                    worker.begin_journey(
                        target,
                        &format!("going to repair a {}", kind.name()),
                        sim.tick_count,
                    );
                }
            }
            continue;
        }
        let repair_amount = 1.0 / plan.total_units() as f32;
        let paid = applicant(worker_index);

        consume_pooled_resource(sim, &lineage, unit);
        if paid {
            sim.tribes.governments.get_mut(lineage.as_str()).unwrap().treasury -= 1;
            sim.organisms[worker_index].wealth += 1;
        }
        assigned_workers.insert(worker_index);
        sim.organisms[worker_index].energy = (sim.organisms[worker_index].energy - 0.008).max(0.0);

        sim.organisms[worker_index].thought = if paid {
            format!("earning a town wage repairing the {}", kind.name())
        } else if reclaimable {
            format!("reclaiming an abandoned {}", kind.name())
        } else {
            format!("repairing our {}", kind.name())
        };
        let parent = crate::sim::settlements::town::parent_for(sim, &lineage, x, y);
        let building = &mut sim.settlements.buildings[building_index];
        if reclaimable {
            building.owner_lineage = Some(lineage.to_string().into());
            building.town = parent;
        }
        let was_ruined = building.is_ruined();
        if was_ruined && building.ruined_at_tick.is_none() {
            // Damage at 100% is independently recognized as a ruin. Latch
            // that state before the first repair so one paid unit cannot make
            // an imported or command-authored ruin operational immediately.
            building.ruined_at_tick = Some(building.last_damage_tick.unwrap_or(sim.tick_count));
        }
        building.damage = (building.damage_fraction() - repair_amount).max(0.0);
        building.last_repair_tick = Some(sim.tick_count);
        if was_ruined && building.damage_fraction() <= RUIN_REOPEN_DAMAGE {
            building.ruined_at_tick = None;
            restored_events.push((lineage, kind, x, y));
        }
        sim.settlements.building_state_revision = sim.settlements.building_state_revision.wrapping_add(1);
    }

    for (lineage, kind, x, y) in restored_events {
        push_event(
            &mut sim.events,
            sim.tick_count,
            "building_restored",
            &lineage,
            &format!("rebuilt the {} ruins at ({},{})", kind.name(), x, y),
        );
        let lineage_name = sim
            .tribes
            .lineage_names
            .get(lineage.as_str())
            .cloned()
            .unwrap_or(lineage.to_string());
        sim.add_headline((
            sim.tick_count,
            format!(
                "\u{1F6E0}\u{FE0F} The {} rebuilt their {} from the ruins.",
                lineage_name,
                kind.name()
            ),
        ));
    }
}

const CREW_CELL: i32 = 32;

type Crew = (usize, f32, f32, crate::intern::Sym);

struct RepairCrews {
    cells: crate::hashing::FxHashMap<(i32, i32), Vec<Crew>>,
}

impl RepairCrews {
    fn gather(organisms: &[crate::organism::organism::Organism]) -> Self {
        let mut cells: crate::hashing::FxHashMap<(i32, i32), Vec<_>> = Default::default();
        for (index, org) in organisms.iter().enumerate().filter(|(_, org)| can_repair(org)) {
            cells
                .entry(Self::cell(org.x, org.y))
                .or_default()
                .push((index, org.x, org.y, org.lineage_id));
        }
        Self { cells }
    }

    fn cell(x: f32, y: f32) -> (i32, i32) {
        (
            (x.floor() as i32).div_euclid(CREW_CELL),
            (y.floor() as i32).div_euclid(CREW_CELL),
        )
    }

    fn near(&self, x: i32, y: i32) -> impl Iterator<Item = &Crew> {
        let reach = REPAIR_REACH as i32 + 2;
        let span = |at: i32| {
            (
                at.saturating_sub(reach).div_euclid(CREW_CELL),
                at.saturating_add(reach).div_euclid(CREW_CELL),
            )
        };
        let ((x0, x1), (y0, y1)) = (span(x), span(y));
        (y0..=y1)
            .flat_map(move |cy| (x0..=x1).map(move |cx| (cx, cy)))
            .filter_map(|cell| self.cells.get(&cell))
            .flatten()
    }
}
