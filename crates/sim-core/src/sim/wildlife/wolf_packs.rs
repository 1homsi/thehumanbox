use super::animal::{Animal, AnimalKind, PREDATOR_HUNGRY_ENERGY};

pub(crate) const PACK_LINK: f32 = 4.0;
const PACK_SIGHT: f32 = 20.0;
pub(crate) const SWITCH_RATIO: f32 = 0.7;

fn hunts(a: &Animal) -> bool {
    a.alive
        && a.kind == AnimalKind::Wolf
        && !a.sleeping
        && !a.away
        && !a.is_kept()
        && a.bonded_org.is_none()
        && (a.energy <= PREDATOR_HUNGRY_ENERGY || a.hunting)
}

fn is_game(a: &Animal, raid: bool) -> bool {
    a.alive && !a.away && !a.sleeping && a.kind.is_prey() && (raid || !a.is_kept())
}

pub(crate) fn assign_pack_quarries(animals: &mut [Animal]) {
    let wolves: Vec<usize> = (0..animals.len()).filter(|&i| hunts(&animals[i])).collect();
    let mut previous: Vec<Option<usize>> = Vec::with_capacity(wolves.len());
    for &w in &wolves {
        previous.push(animals[w].pack_quarry.map(|(id, _, _)| id));
    }
    for a in animals.iter_mut() {
        a.pack_quarry = None;
    }

    let mut seen = vec![false; wolves.len()];
    let mut pack: Vec<usize> = Vec::new();
    for start in 0..wolves.len() {
        if seen[start] {
            continue;
        }
        pack.clear();
        pack.push(start);
        seen[start] = true;
        let mut next = 0;
        while next < pack.len() {
            let a = &animals[wolves[pack[next]]];
            for (j, seen_j) in seen.iter_mut().enumerate() {
                let b = &animals[wolves[j]];
                if !*seen_j && (a.x - b.x).abs() + (a.y - b.y).abs() <= PACK_LINK {
                    *seen_j = true;
                    pack.push(j);
                }
            }
            next += 1;
        }
        if pack.len() < 2 {
            continue;
        }
        pack.sort_unstable();

        let n = pack.len() as f32;
        let cx = pack.iter().map(|&p| animals[wolves[p]].x).sum::<f32>() / n;
        let cy = pack.iter().map(|&p| animals[wolves[p]].y).sum::<f32>() / n;
        let raid = pack.iter().all(|&p| animals[wolves[p]].hunting);
        let dist = |a: &Animal| (a.x - cx).abs() + (a.y - cy).abs();

        let best = animals
            .iter()
            .filter(|a| is_game(a, raid))
            .map(|a| (dist(a), a.id, a.x, a.y))
            .filter(|&(d, ..)| d < PACK_SIGHT)
            .min_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        let Some(best) = best else {
            continue;
        };
        let current = pack.iter().filter_map(|&p| previous[p]).find_map(|id| {
            animals
                .iter()
                .find(|a| a.id == id && is_game(a, raid))
                .map(|a| (dist(a), a.id, a.x, a.y))
                .filter(|&(d, ..)| d < PACK_SIGHT)
        });
        let (_, id, x, y) = match current {
            Some(cur) if best.0 >= cur.0 * SWITCH_RATIO => cur,
            _ => best,
        };
        for &p in &pack {
            animals[wolves[p]].pack_quarry = Some((id, x, y));
        }
    }
}

#[cfg(test)]
#[path = "wolf_packs_tests.rs"]
mod tests;
