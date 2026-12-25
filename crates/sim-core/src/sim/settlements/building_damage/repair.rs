use super::*;

pub(crate) fn apply_repairs(world: &mut impl World, exposed: &HashSet<usize>) {
    let mut assigned_workers = HashSet::default();
    let mut restored_events = Vec::new();
    let living_lineages: HashSet<String> = world
        .people()
        .iter()
        .filter(|o| o.alive())
        .map(|o| o.lineage_id().to_string())
        .collect();
    let orphans = world.orphans();
    let mut crews: Option<RepairCrews> = None;

    for building_index in 0..world.settlements().buildings.len() {
        if exposed.contains(&building_index) {
            continue;
        }
        let building = &world.settlements().buildings[building_index];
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
            world.in_recession(owner.as_str())
                && world.treasury(owner.as_str()).is_some_and(|coins| coins > 5)
        }) && !reclaimable;
        let applicant = |index: usize| {
            funded && world.people()[index].seeks_work() && world.people()[index].wealth() < u32::MAX
        };
        let crews = crews.get_or_insert_with(|| RepairCrews::gather(world.people()));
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
        let lineage = world.people()[worker_index].lineage_id();
        let plan = repair_plan(kind);
        let Some(unit) = plan.next_unit(building.damage_fraction()) else {
            continue;
        };
        if !pooled_resource_available(world, &lineage, unit) {
            continue;
        }
        // Recruiting reach is not working reach. Repairs should create real
        // journeys just like new construction, rather than happen remotely.
        let (width, height) = building.footprint();
        let worker = &world.people()[worker_index];
        let distance = (worker.x() - worker.x().clamp(x as f32, x as f32 + f32::from(width) - 1.0)).abs()
            + (worker.y() - worker.y().clamp(y as f32, y as f32 + f32::from(height) - 1.0)).abs();
        if distance > 3.0 {
            // Check the whole perimeter: a blocked corner needn't close
            // the entire frontage of a factory or airport.
            let right = x + i32::from(width);
            let bottom = y + i32::from(height);
            let target = (y..bottom)
                .flat_map(|ty| [(x - 1, ty), (right, ty)])
                .chain((x..right).flat_map(|tx| [(tx, y - 1), (tx, bottom)]))
                .filter(|&(tx, ty)| {
                    let tile = world.tile(tx, ty);
                    tile.walkable()
                        && !matches!(tile, Tile::Fire | Tile::Water | Tile::Flooded)
                        && world.hazard_at(tx, ty) < 0.45
                })
                .min_by_key(|&(tx, ty)| (worker.x() as i32).abs_diff(tx) + (worker.y() as i32).abs_diff(ty));
            if let Some(target) = target {
                assigned_workers.insert(worker_index);
                let now = world.now();
                let worker = &mut world.people_mut()[worker_index];
                if worker.destination() != Some(target) {
                    worker.begin_journey(target, &format!("going to repair a {}", kind.name()), now);
                }
            }
            continue;
        }
        let now = world.now();
        let repair_amount = 1.0 / plan.total_units() as f32;
        let paid = applicant(worker_index);

        consume_pooled_resource(world, &lineage, unit);
        if paid {
            world.spend_treasury(lineage.as_str(), 1);
            world.people_mut()[worker_index].earn(1);
        }
        assigned_workers.insert(worker_index);
        let value = (world.people()[worker_index].energy() - 0.008).max(0.0);
        world.people_mut()[worker_index].set_energy(value);

        world.people_mut()[worker_index].set_thought(if paid {
            format!("earning a town wage repairing the {}", kind.name())
        } else if reclaimable {
            format!("reclaiming an abandoned {}", kind.name())
        } else {
            format!("repairing our {}", kind.name())
        });
        let parent = parent_for(world, &lineage, x, y);
        let building = &mut world.settlements_mut().buildings[building_index];
        if reclaimable {
            building.owner_lineage = Some(lineage.to_string().into());
            building.town = parent;
        }
        let was_ruined = building.is_ruined();
        if was_ruined && building.ruined_at_tick.is_none() {
            // Damage at 100% is independently recognized as a ruin. Latch
            // that state before the first repair so one paid unit cannot make
            // an imported or command-authored ruin operational immediately.
            building.ruined_at_tick = Some(building.last_damage_tick.unwrap_or(now));
        }
        building.damage = (building.damage_fraction() - repair_amount).max(0.0);
        building.last_repair_tick = Some(now);
        if was_ruined && building.damage_fraction() <= RUIN_REOPEN_DAMAGE {
            building.ruined_at_tick = None;
            restored_events.push((lineage, kind, x, y));
        }
        world.settlements_mut().buildings_changed();
    }

    for (lineage, kind, x, y) in restored_events {
        world.event(
            "building_restored",
            &lineage,
            &format!("rebuilt the {} ruins at ({},{})", kind.name(), x, y),
        );
        let lineage_name = world.tribe_name(&lineage, &lineage);
        world.headline(format!(
            "\u{1F6E0}\u{FE0F} The {} rebuilt their {} from the ruins.",
            lineage_name,
            kind.name()
        ));
    }
}

const CREW_CELL: i32 = 32;

type Crew = (usize, f32, f32, crate::intern::Sym);

struct RepairCrews {
    cells: crate::hashing::FxHashMap<(i32, i32), Vec<Crew>>,
}

impl RepairCrews {
    fn gather(organisms: &[impl Resident]) -> Self {
        let mut cells: crate::hashing::FxHashMap<(i32, i32), Vec<_>> = Default::default();
        for (index, org) in organisms.iter().enumerate().filter(|(_, org)| can_repair(*org)) {
            cells.entry(Self::cell(org.x(), org.y())).or_default().push((
                index,
                org.x(),
                org.y(),
                org.lineage_id(),
            ));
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
