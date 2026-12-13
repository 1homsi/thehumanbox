import type { NetEdgeInfo, WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { buildPath, type PlannedPath } from '../trade-paths'
import { drawTraffic } from '../roads'
import { ROAD_TRACK, ROAD_BRIDGE } from '../cf/roads/road-art'

const paths = new WeakMap<NetEdgeInfo, { key: string; path: PlannedPath }>()

/** A town has local traffic even when there are no international trade deals. */
export function drawLocalTraffic(
  ctx: CanvasRenderingContext2D,
  world: WorldState,
  tiers: Map<string, number>,
  bounds: { c0: number; c1: number; r0: number; r1: number },
  time: number,
) {
  const { width, height, origin_x: ox = 0, origin_y: oy = 0, roads } = world.grid
  if (!roads) return
  const key = [ox, oy, width, height].join(',')
  for (const edge of world.net_edges ?? []) {
    const tier = tiers.get(edge.owner) ?? 0
    if (tier < 6 || edge.kind !== 'road' || !edge.complete || edge.path.length < 10 || edge.grade < 2)
      continue
    let entry = paths.get(edge)
    if (entry?.key !== key) {
      const cells = new Int32Array(edge.path.length / 2)
      let valid = true
      for (let i = 0; i < cells.length; i++) {
        const x = edge.path[i * 2]! - ox,
          y = edge.path[i * 2 + 1]! - oy
        if (
          x < 0 ||
          y < 0 ||
          x >= width ||
          y >= height ||
          (i > 0 &&
            Math.max(Math.abs(x + ox - edge.path[i * 2 - 2]!), Math.abs(y + oy - edge.path[i * 2 - 1]!)) > 1)
        ) {
          valid = false
          break
        }
        cells[i] = y * width + x
      }
      if (!valid) continue
      entry = { key, path: buildPath(cells, width, [0, 0], [0, 0]) }
      paths.set(edge, entry)
    }
    const p = entry.path
    if (p.maxX < bounds.c0 - 1 || p.minX > bounds.c1 + 1 || p.maxY < bounds.r0 - 1 || p.minY > bounds.r1 + 1)
      continue
    let intact = true
    for (let i = 0; i < edge.path.length; i += 2) {
      const road = roads[edge.path[i + 1]! - oy]?.[edge.path[i]! - ox]
      if (road !== ROAD_TRACK && road !== ROAD_BRIDGE) {
        intact = false
        break
      }
    }
    if (intact) drawTraffic(ctx, p, tier, TILE, time, edge.id)
  }
}
