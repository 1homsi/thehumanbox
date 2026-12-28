import type { NetEdgeInfo, WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { buildPath, type PlannedPath } from '../trade-paths'
import { drawTraffic } from '../roads'
import { ROAD_TRACK, ROAD_BRIDGE } from '../cf/roads/road-art'

const paths = new WeakMap<NetEdgeInfo, { key: string; path: PlannedPath }>()

const housing = new Set(['hut', 'house', 'longhouse', 'manor', 'townhouse', 'apartment', 'skyscraper'])
const jobs = new Set([
  'market',
  'school',
  'hospital',
  'factory',
  'office_tower',
  'datacenter',
  'university',
  'airport',
  'power_plant',
  'refinery',
  'stadium',
  'supermarket',
])
type Stops = Map<number, { homes: number; jobs: number }>

export function commuteStops(world: WorldState): Stops {
  const stops: Stops = new Map()
  const residents = new Map<number, number>()
  for (const o of world.organisms ?? []) {
    if (!o.alive) continue
    const cell = Math.floor(o.home_y) * 65536 + Math.floor(o.home_x)
    residents.set(cell, (residents.get(cell) ?? 0) + 1)
  }
  for (const b of world.buildings ?? []) {
    if (
      b.town == null ||
      b.decorative ||
      b.ruined ||
      (b.damage ?? 0) >= 0.5 ||
      (b.construction_progress ?? b.condition ?? 1) < 1
    )
      continue
    if (!housing.has(b.kind) && !jobs.has(b.kind)) continue
    const stop = stops.get(b.town) ?? { homes: 0, jobs: 0 }
    if (housing.has(b.kind)) {
      for (let y = 0; y < (b.fh ?? 2); y++)
        for (let x = 0; x < (b.fw ?? 2); x++) {
          stop.homes += residents.get((b.y + y) * 65536 + b.x + x) ?? 0
        }
    } else stop.jobs++
    stops.set(b.town, stop)
  }
  return stops
}

export function commuterLoad(edge: NetEdgeInfo, stops: Stops, phase: number) {
  if (!(phase >= 0.1 && phase < 0.8)) return 0
  const a = stops.get(edge.from_town),
    // A road that stays in one town carries its own people to its own jobs.
    b = stops.get(edge.to_town ?? edge.from_town)
  if (!a || !b) return 0
  const demand = Math.min(a.homes, b.jobs * 4) + Math.min(b.homes, a.jobs * 4)
  if (!demand) return 0
  const peak = phase < 0.25 || phase >= 0.65
  return peak && demand >= 4 ? 2 : 1
}

/** Cars on a town's roads, while there are people with homes on them and somewhere to work: none at night. */
export function drawLocalTraffic(
  ctx: CanvasRenderingContext2D,
  world: WorldState,
  tiers: Map<string, number>,
  bounds: { c0: number; c1: number; r0: number; r1: number },
  time: number,
) {
  const { width, height, origin_x: ox = 0, origin_y: oy = 0, roads } = world.grid
  if (!roads) return
  if (!world.net_edges?.length) return
  const stops = commuteStops(world)
  const key = [ox, oy, width, height].join(',')
  for (const edge of world.net_edges ?? []) {
    const tier = tiers.get(edge.owner) ?? 0
    if (tier < 6 || edge.kind !== 'road' || !edge.complete || edge.path.length < 10 || edge.grade < 2)
      continue
    const demand = commuterLoad(edge, stops, world.day_progress)
    if (demand === 0) continue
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
    if (intact) drawTraffic(ctx, p, tier, TILE, time, edge.id, demand)
  }
}
