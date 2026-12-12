import type { Building } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { buildingSortKey } from '../cf/buildings/building-visuals'
import { resolveBuildingFootprint } from './footprints'

// Keep the carpenter's feet and the baked planks on the same discrete lifts.
export function platformLift(height: number, progress: number) {
  return 4 + Math.floor(Math.round(progress * 48) / 16) * Math.max(2, Math.round(height / 4))
}

export function crewPositions(buildings: readonly Building[]) {
  const positions = new Map<string, { x: number; y: number; depth: number }>()
  for (const b of buildings) {
    if (!b.occupants?.length || b.ruined || (b.condition ?? 1) >= 1) continue
    const [w, h] = resolveBuildingFootprint(b)
    const slots = Math.min(b.occupants.length, Math.max(1, Math.floor((w * TILE) / 10)))
    for (let i = 0; i < b.occupants.length; i++) {
      positions.set(b.occupants[i], {
        x:
          b.x * TILE +
          (i < slots ? Math.round((w * TILE * (i + 0.5)) / slots) : (i - slots) % 2 ? w * TILE + 4 : -4),
        y:
          (b.y + h) * TILE +
          (i < slots ? -platformLift(h * TILE, b.condition ?? 0) : 2 + 5 * Math.floor((i - slots) / 2)),
        depth: buildingSortKey(b) + 0.0001,
      })
    }
  }
  return positions
}
