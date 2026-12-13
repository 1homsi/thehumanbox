// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { SpriteLayer, type LayerAtlas } from 'xipjs'
import type { WorldState } from '../../../../shared/types'
import { TILE } from '../../../model/palette'
import { TILE_ID } from '../../../model/terrain-ids'
import { CellAtlas, type AtlasPageSlot } from '../atlas/cell-atlas'
import { makeFrame } from '../frame'
import { TradePathPlanner } from '../../trade-paths'
import { ROAD_CLASSES, RoadDriver, resolveCell, stationCells } from './road-driver'
import {
  CORNER_NE,
  CORNER_SW,
  ROAD_BRIDGE,
  ROAD_CANAL,
  ROAD_NW,
  ROAD_SE,
  ROAD_E,
  ROAD_N,
  ROAD_RAIL,
  ROAD_S,
  ROAD_TRACK,
  ROAD_W,
  railCellKey,
  railCornersKey,
  railJoinKey,
  roadCellKey,
} from './road-art'

function permissive(): CanvasRenderingContext2D {
  return new Proxy({} as Record<string, unknown>, {
    get: (t, key: string) => t[key] ?? (() => undefined),
    set: (t, key: string, value) => ((t[key] = value), true),
  }) as unknown as CanvasRenderingContext2D
}

function atlas(): CellAtlas {
  const slot: AtlasPageSlot = {
    maxWidth: 512,
    maxHeight: 512,
    open: (width, height) => {
      const canvas = { width, height }
      return {
        id: `page${width}x${height}`,
        canvas,
        ctx: permissive(),
        resize: (w, h) => Object.assign(canvas, { width: w, height: h }),
        markDirty: () => undefined,
      }
    },
  }
  const atlases: LayerAtlas[] = []
  return new CellAtlas([slot], ROAD_CLASSES, atlases)
}

const W = 40
const H = 12

function world(over: Partial<WorldState> = {}, roads?: number[][]): WorldState {
  const tiles = Array.from({ length: H }, () => Array(W).fill(TILE_ID.GRASS))
  return {
    grid: { width: W, height: H, origin_x: 0, origin_y: 0, tiles, roads, road_revision: roads ? 1 : 0 },
    frame_id: 1,
    tick: 100,
    current_era: 'classical',
    trade_routes: [
      {
        id: 1,
        lineage_a: 'a',
        lineage_b: 'b',
        a_center: [3, 5],
        b_center: [36, 5],
        established_tick: 0,
        last_dispatch_tick: 0,
        deliveries: 0,
        volume: 0,
      },
    ],
    lineage_eras: [
      { lineage_id: 'a', era_name: 'industrial' },
      { lineage_id: 'b', era_name: 'stone' },
    ],
    buildings: [],
    ...over,
  } as unknown as WorldState
}

function frame(w: WorldState, revision = 1, showTrade = true) {
  return makeFrame(
    w,
    undefined,
    { x: (W * TILE) / 2, y: (H * TILE) / 2, zoom: 2 },
    { w: 800, h: 300 },
    1000,
    2,
    revision,
    showTrade,
  )
}

const layer = () => new SpriteLayer({ atlases: [{ dynamicSrc: 'a' }] })

/** The cells the layer draws, as `col,row`. */
function drawn(l: SpriteLayer): Set<string> {
  const out = new Set<string>()
  for (let i = 0; i < l.count; i++)
    out.add(`${Math.round((l.x[i]! - TILE / 2) / TILE)},${Math.round((l.y[i]! - TILE / 2) / TILE)}`)
  return out
}

describe('what a cell is drawn as', () => {
  const kindOf = (spec: number) => (spec >> 4) & 0xf
  const styleOf = (spec: number) => spec >> 8

  it('is no road where neither the simulation nor a plan put one', () => {
    expect(resolveCell(0, 0, 0)).toBe(-1)
  })

  it('keeps a simulated road in the era style, and paints a planned one in its own', () => {
    expect(styleOf(resolveCell(ROAD_TRACK, 0, 1))).toBe(1)
    // Planned code 3 is paved (style 2); it also wins over the era style on a village road it follows.
    expect(styleOf(resolveCell(0, 3, 0))).toBe(2)
    expect(styleOf(resolveCell(ROAD_TRACK, 3, 0))).toBe(2)
    expect(kindOf(resolveCell(0, 3, 0))).toBe(ROAD_TRACK)
  })

  it('draws a planned crossing of water as a bridge', () => {
    expect(kindOf(resolveCell(0, 1 | 4, 0))).toBe(ROAD_BRIDGE)
  })

  it('leaves simulated bridges, rails and canals as they are, and bridges a planned canal crossing', () => {
    expect(kindOf(resolveCell(ROAD_BRIDGE, 2, 0))).toBe(ROAD_BRIDGE)
    expect(kindOf(resolveCell(ROAD_RAIL, 0, 0))).toBe(ROAD_RAIL)
    expect(kindOf(resolveCell(ROAD_CANAL, 0, 0))).toBe(ROAD_CANAL)
    expect(kindOf(resolveCell(ROAD_CANAL, 1 | 4, 0))).toBe(ROAD_BRIDGE)
    // A level crossing is a road over the rails.
    expect(kindOf(resolveCell(ROAD_RAIL, 2, 0))).toBe(ROAD_TRACK)
  })
})

describe('road driver with planned trade routes', () => {
  it('draws the planned road as tiles, in the style of the tribes, joined end to end', () => {
    const l = layer()
    const a = atlas()
    const driver = new RoadDriver(l, a, new TradePathPlanner())
    const w = world()
    let guard = 0
    while (driver.update(frame(w)) || (driver.plan.pending > 0 && guard++ < 10)) {
      // Keep going until the route is planned.
    }
    expect(driver.plan.planned).toBe(1)
    expect(l.count).toBeGreaterThan(20)
    // Every cell is on row 5: open ground, so the road runs straight between the two centres.
    for (const cell of drawn(l)) expect(cell.endsWith(',5')).toBe(true)
    // The more advanced tribe (industrial) paved it; straight cells in the middle join east and west.
    expect(a.get(roadCellKey('paved', ROAD_E | ROAD_W))).toBeDefined()
    expect(a.get(roadCellKey('track', ROAD_E | ROAD_W))).toBeUndefined()
  })

  it('joins the village roads: they are one network with the same junction masks', () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    // A village road leaving the route's start northwards, from the cell the road passes.
    for (let r = 2; r <= 5; r++) roads[r]![8] = ROAD_TRACK
    const l = layer()
    const a = atlas()
    const driver = new RoadDriver(l, a, new TradePathPlanner())
    const w = world({}, roads)
    for (let i = 0; i < 6; i++) driver.update(frame(w))
    const cells = drawn(l)
    expect(cells.has('8,2')).toBe(true)
    // Where the village road meets the trade road is a T: the cell joins west, east and north.
    expect(a.get(roadCellKey('paved', ROAD_N | ROAD_E | ROAD_W))).toBeDefined()
  })

  it('shows no planned road with the trade lens off, and draws them again with it on', () => {
    const l = layer()
    const driver = new RoadDriver(l, atlas(), new TradePathPlanner())
    const w = world()
    for (let i = 0; i < 6; i++) driver.update(frame(w))
    const withLens = l.count
    expect(withLens).toBeGreaterThan(0)
    driver.update(frame(w, 1, false))
    expect(l.count).toBe(0)
    driver.update(frame(w, 1, true))
    expect(l.count).toBe(withLens)
  })

  it('rebuilds only when the roads, the plan, the window or the era change', () => {
    const l = layer()
    const driver = new RoadDriver(l, atlas(), new TradePathPlanner())
    const w = world()
    for (let i = 0; i < 6; i++) driver.update(frame(w))
    const rebuilds = driver.stats.rebuilds
    expect(driver.update(frame(w))).toBe(false)
    expect(driver.stats.rebuilds).toBe(rebuilds)
    expect(driver.update(frame({ ...w, current_era: 'stone' }))).toBe(true)
  })

  it('still draws the simulation roads alone when there are no routes', () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    roads[3]![4] = ROAD_TRACK
    roads[3]![5] = ROAD_TRACK
    const l = layer()
    const driver = new RoadDriver(l, atlas(), new TradePathPlanner())
    driver.update(frame(world({ trade_routes: [] }, roads)))
    expect(drawn(l)).toEqual(new Set(['4,3', '5,3']))
  })

  it('draws each road of the network in its own grade, and the rest in the era style', () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    const grades = Array.from({ length: H }, () => Array(W).fill(0))
    for (let x = 2; x <= 8; x++) roads[3]![x] = ROAD_TRACK
    for (let x = 2; x <= 8; x++) roads[7]![x] = ROAD_TRACK
    for (let x = 2; x <= 8; x++) grades[7]![x] = 3
    for (let x = 2; x <= 8; x++) roads[9]![x] = ROAD_TRACK
    for (let x = 2; x <= 8; x++) grades[9]![x] = 1
    const w = world({ trade_routes: [] }, roads)
    w.grid.road_grades = grades
    const a = atlas()
    new RoadDriver(layer(), a, new TradePathPlanner()).update(frame(w))
    expect(a.get(roadCellKey('cobble', ROAD_E | ROAD_W))).toBeDefined()
    expect(a.get(roadCellKey('paved', ROAD_E | ROAD_W))).toBeDefined()
    expect(a.get(roadCellKey('track', ROAD_E | ROAD_W))).toBeDefined()
  })

  it('keeps the rail where a route crosses it: the crossing joins only its own road', () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    for (let r = 0; r < H; r++) roads[r]![20] = ROAD_RAIL
    const l = layer()
    const a = atlas()
    const driver = new RoadDriver(l, a, new TradePathPlanner())
    const w = world({}, roads)
    for (let i = 0; i < 6; i++) driver.update(frame(w))
    const cells = drawn(l)
    expect(cells.has('20,5')).toBe(true)
    // The road runs east to west through it and the rail cells above and below keep running north to south.
    expect(a.get(roadCellKey('paved', ROAD_E | ROAD_W))).toBeDefined()
    expect(cells.has('20,4')).toBe(true)
    expect(cells.has('20,6')).toBe(true)
    expect(a.get(railCellKey(true))).toBeDefined()
    expect(a.get(railCellKey(false))).toBeUndefined()
  })
})

describe('road driver with diagonal railways', () => {
  const staircase = () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    for (let i = 0; i < 8; i++) roads[2 + i]![10 + i] = ROAD_RAIL
    return roads
  }

  it('joins a staircase of rail cells across the corners and draws the corners it cuts', () => {
    const l = layer()
    const a = atlas()
    const driver = new RoadDriver(l, a, new TradePathPlanner())
    driver.update(frame(world({ trade_routes: [] }, staircase())))
    expect(a.get(railJoinKey(ROAD_NW | ROAD_SE))).toBeDefined()
    expect(a.get(railCornersKey(CORNER_SW))).toBeDefined()
    expect(a.get(railCornersKey(CORNER_NE))).toBeDefined()
    expect(drawn(l).has('11,2')).toBe(true)
    expect(drawn(l).has('10,3')).toBe(true)
  })

  it('keeps the tiling while only the window moves, and tiles again when the roads change', () => {
    const l = layer()
    const driver = new RoadDriver(l, atlas(), new TradePathPlanner())
    const w = world({ trade_routes: [] }, staircase())
    const at = (x: number) =>
      makeFrame(w, undefined, { x, y: (H * TILE) / 2, zoom: 8 }, { w: 800, h: 300 }, 1000, 2, 1)
    driver.update(at(10 * TILE))
    const blocks = driver.stats.blocks
    expect(blocks).toBeGreaterThan(0)
    expect(driver.update(at(14 * TILE))).toBe(true)
    expect(driver.stats.blocks).toBe(blocks)
    const roads = staircase()
    roads[0]![0] = ROAD_RAIL
    driver.update(frame({ ...w, grid: { ...w.grid, roads, road_revision: 2 } }))
    expect(driver.stats.blocks).toBeGreaterThan(blocks)
  })

  it('runs the end of a line into the train station beside it', () => {
    const roads = Array.from({ length: H }, () => Array(W).fill(0))
    roads[8]![10] = ROAD_RAIL
    roads[9]![10] = ROAD_RAIL
    const station = { id: 1, kind: 'train_station', x: 5, y: 4, footprint: [5, 4] }
    expect(stationCells([station] as never, 0, 0, W).cells.has(7 * W + 9)).toBe(true)
    const a = atlas()
    const w = world({ trade_routes: [], buildings: [station] } as unknown as Partial<WorldState>, roads)
    new RoadDriver(layer(), a, new TradePathPlanner()).update(frame(w))
    expect(a.get(railJoinKey(ROAD_S | ROAD_NW))).toBeDefined()
    const ruined = world(
      { trade_routes: [], buildings: [{ ...station, ruined_at_tick: 10 }] } as unknown as Partial<WorldState>,
      roads,
    )
    const b = atlas()
    new RoadDriver(layer(), b, new TradePathPlanner()).update(frame(ruined))
    expect(b.get(railJoinKey(ROAD_S | ROAD_NW))).toBeUndefined()
  })
})

it('keeps local asphalt when a dirt trade route shares a street', () => {
  expect(resolveCell(ROAD_TRACK, 1, 2) >> 8).toBe(2)
})
