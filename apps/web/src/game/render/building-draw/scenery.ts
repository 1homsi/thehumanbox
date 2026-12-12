import type { Building } from '../../../shared/types'
import { normKind, resolveBuildingFootprint } from './footprints'
import type { BuildingVisualDetail } from './types'

/** Reserve the skyline of real buildings first. Nearby decorative stalls, tents
 * and carts must not obscure entrances, even on crowded older saves. */
export function visibleScenery(buildings: readonly Building[], detail: BuildingVisualDetail) {
  const occupied = new Set<number>()
  const keep = new Set<number>()
  const decorative: Building[] = []
  const mark = (b: Building) => {
    const [w, h] = resolveBuildingFootprint(b)
    for (let y = b.y; y < b.y + h; y++) for (let x = b.x; x < b.x + w; x++) occupied.add(y * 65536 + x)
  }
  for (const b of buildings) {
    if (b.decorative && normKind(b.kind) !== 'GraveStone') decorative.push(b)
    else {
      mark(b)
      if (b.decorative) keep.add(b.id)
    }
  }
  if (detail === 'overview') return keep
  const gap = detail === 'detail' ? 1 : 2
  next: for (const b of decorative) {
    const [w, h] = resolveBuildingFootprint(b)
    for (let y = b.y - gap; y < b.y + h + gap; y++)
      for (let x = b.x - gap; x < b.x + w + gap; x++) if (occupied.has(y * 65536 + x)) continue next
    mark(b)
    keep.add(b.id)
  }
  return keep
}
