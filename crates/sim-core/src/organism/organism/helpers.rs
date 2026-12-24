use super::*;

pub(super) fn best_remembered_cell(
    memory: &FxHashMap<(i32, i32), f32>,
    cx: f32,
    cy: f32,
    danger: &FxHashMap<(i32, i32), f32>,
    urgency: f32,
    usable: impl Fn((i32, i32)) -> bool,
) -> Option<(i32, i32)> {
    let mut best_score = 0.03f32;
    let mut best: Option<(i32, i32)> = None;
    let urgency = urgency.clamp(0.0, 1.0);
    let max_dist = 180.0 + urgency * 260.0;
    let distance_weight = 0.85 - urgency * 0.45;
    let danger_weight = 1.25 + urgency * 1.75;
    for (&cell, &strength) in memory.iter() {
        if strength < 0.15 {
            continue;
        }
        // Distance only lowers the score (its weight is at least 0.4), so a cell whose strength alone cannot
        // beat the best is passed over before its distance is worked out.
        let pull = strength * (1.0 + urgency * 0.35);
        if pull <= best_score {
            continue;
        }
        let tx = cell.0 as f32;
        let ty = cell.1 as f32;
        let dist = ((tx - cx) * (tx - cx) + (ty - cy) * (ty - cy)).sqrt();
        if dist > max_dist {
            continue;
        }
        let base = pull - (dist / max_dist) * distance_weight;
        // Danger only lowers the score, so skip its 9 lookups when this cell
        // can't win anyway or nothing dangerous is remembered.
        if base <= best_score {
            continue;
        }
        let local_danger = if danger.is_empty() {
            0.0
        } else {
            nearby_memory_strength(danger, cell, 1)
        };
        let score = base - local_danger * danger_weight;
        if score > best_score && usable(cell) {
            best_score = score;
            best = Some(cell);
        }
    }
    best
}

pub(super) fn nearby_memory_strength(
    memory: &FxHashMap<(i32, i32), f32>,
    cell: (i32, i32),
    radius: i32,
) -> f32 {
    let mut best = memory.get(&cell).copied().unwrap_or(0.0);
    // A handful of remembered cells is quicker to walk once than to look
    // up the other (2r+1)^2 - 1 neighbours one by one; the strongest wins
    // either way.
    if memory.len() <= 16 {
        for (&(x, y), &v) in memory {
            if (x, y) != cell && (x - cell.0).abs() <= radius && (y - cell.1).abs() <= radius && v > best {
                best = v;
            }
        }
        return best;
    }
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            if dx == 0 && dy == 0 {
                continue;
            }
            if let Some(v) = memory.get(&(cell.0 + dx, cell.1 + dy)) {
                if *v > best {
                    best = *v;
                }
            }
        }
    }
    best
}

/// The lookup-per-neighbour version, kept to check the walk against.
#[cfg(test)]
pub(super) fn nearby_memory_strength_reference(
    memory: &FxHashMap<(i32, i32), f32>,
    cell: (i32, i32),
    radius: i32,
) -> f32 {
    let mut best = memory.get(&cell).copied().unwrap_or(0.0);
    for dx in -radius..=radius {
        for dy in -radius..=radius {
            if dx == 0 && dy == 0 {
                continue;
            }
            if let Some(v) = memory.get(&(cell.0 + dx, cell.1 + dy)) {
                if *v > best {
                    best = *v;
                }
            }
        }
    }
    best
}

pub(super) fn remembered_dir_char(
    memory: &FxHashMap<(i32, i32), f32>,
    cx: f32,
    cy: f32,
    danger: &FxHashMap<(i32, i32), f32>,
    urgency: f32,
) -> char {
    if let Some((tx, ty)) = best_remembered_cell(memory, cx, cy, danger, urgency, |_| true) {
        dir_char(tx - cx as i32, ty - cy as i32)
    } else {
        'X'
    }
}

pub(super) fn dir_char(dx: i32, dy: i32) -> char {
    if dx == 0 && dy == 0 {
        return 'O';
    }
    if dx.abs() >= dy.abs() {
        if dx > 0 {
            'E'
        } else {
            'W'
        }
    } else {
        if dy > 0 {
            'S'
        } else {
            'N'
        }
    }
}

pub(super) fn reserve_char(count: u8, stocked_at: u8) -> char {
    if count == 0 {
        '0'
    } else if count >= stocked_at {
        '2'
    } else {
        '1'
    }
}

#[cfg(test)]
mod memory_tests {
    use super::*;

    #[test]
    fn nearby_strength_walk_matches_the_lookups() {
        let mut state = 0x2545_F491_4F6C_DD1Du64;
        let mut next = move || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        let mut found = 0;
        for round in 0..20_000 {
            let n = [0usize, 1, 3, 8, 16, 17, 30][(next() % 7) as usize];
            let mut memory = FxHashMap::default();
            for _ in 0..n {
                let k = ((next() % 9) as i32 - 4, (next() % 9) as i32 - 4);
                let v = match next() % 12 {
                    0 => f32::NAN,
                    1 => 0.0,
                    _ => (next() % 1000) as f32 / 1000.0,
                };
                memory.insert(k, v);
            }
            let cell = ((next() % 9) as i32 - 4, (next() % 9) as i32 - 4);
            for radius in [0, 1, 2] {
                let a = nearby_memory_strength(&memory, cell, radius);
                let b = nearby_memory_strength_reference(&memory, cell, radius);
                assert!(
                    a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                    "round {round}: {a} vs {b}"
                );
                found += usize::from(a > 0.0);
            }
        }
        assert!(found > 10_000);
    }
}
