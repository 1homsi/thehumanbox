import { drawTraffic, drawShuttle } from '../roads'
import { buildPath } from '../trade-paths'
import { expect, it, vi } from 'vitest'
import type { WorldState } from '../../../shared/types'
import { drawTradeNetwork2D } from './trade-network'

it('moves cars on completed local asphalt with no trade deal or lens, stopping at a washout', () => {
  const grid = { width: 8, height: 1, origin_x: 10, origin_y: 8, roads: [[1, 1, 1, 1, 1, 1, 1, 1]] }
  const edge = {
    id: 1,
    kind: 'road',
    grade: 2,
    owner: 'oak',
    from_town: 1,
    complete: true,
    path: [10, 8, 11, 8, 12, 8, 13, 8, 14, 8, 15, 8],
  }
  const world = {
    grid,
    net_edges: [edge],
    lineage_eras: { oak: 'modern' },
    day_progress: 0.5,
    organisms: [{ alive: true, home_x: 4, home_y: 2 }],
    buildings: [
      { town: 1, kind: 'apartment', x: 3, y: 2 },
      { town: 1, kind: 'factory' },
    ],
  } as unknown as WorldState
  const fillRect = vi.fn()
  const draw = (time: number) => {
    fillRect.mockClear()
    drawTradeNetwork2D(
      { fillRect } as unknown as CanvasRenderingContext2D,
      world,
      { c0: 0, c1: 8, r0: 0, r1: 1 },
      time,
      'caravans',
    )
    return fillRect.mock.calls[0]?.[0]
  }
  const x = draw(0)
  expect(x).toBeDefined()
  expect(draw(500)).not.toEqual(x)
  // Nobody drives at night, or to a town with no work.
  world.day_progress = 0.95
  expect(draw(500)).toBeUndefined()
  world.day_progress = 0.5
  world.buildings![1]!.ruined = true
  expect(draw(500)).toBeUndefined()
  world.buildings![1]!.ruined = false
  edge.complete = false
  expect(draw(500)).toBeUndefined()
  edge.complete = true
  grid.roads[0]![2] = 0
  expect(draw(500)).toBeUndefined()
  grid.roads[0]![2] = 1
  world.lineage_eras = { oak: 'industrial' }
  expect(draw(500)).toBeUndefined()
  world.lineage_era_progress = [
    { lineage_id: 'oak', era_name: 'industrial', supported_era: 'industrial', historical_era: 'Motor' },
  ] as WorldState['lineage_era_progress']
  expect(draw(500)).toBeDefined()
  world.lineage_era_progress = [{ ...world.lineage_era_progress![0]!, infrastructure_missing: ['factory'] }]
  expect(draw(500)).toBeUndefined()
})

it('keeps cars in opposite lanes and turns back without jumping to the far end', () => {
  const path = buildPath(Int32Array.from([0, 1, 2, 3, 4, 5, 6, 7]), 8, [0, 0], [7, 0])
  const positions = new Set<number>()
  let last: number | undefined
  for (let t = 0; t < 14000; t += 50) {
    const pixels: number[][] = []
    drawTraffic(
      { fillRect: (...r: number[]) => pixels.push(r) } as unknown as CanvasRenderingContext2D,
      path,
      6,
      8,
      t,
      1,
    )
    const [x, y, w, h] = pixels[0]!
    expect(x!).toBeGreaterThanOrEqual(0)
    expect(x! + w!).toBeLessThanOrEqual(64)
    expect(y!).toBeGreaterThanOrEqual(1)
    expect(y! + h!).toBeLessThanOrEqual(7)
    if (x! > 14 && x! < 44) positions.add(y!)
    if (last !== undefined) expect(Math.abs(x! - last)).toBeLessThanOrEqual(1)
    last = x
  }
  expect([...positions].sort()).toEqual([1, 4])
})

import { commuteStops, commuterLoad } from './local-traffic'

it('runs shuttles between occupied homes and working destinations, with peak demand and closures', () => {
  const world = {
    organisms: Array.from({ length: 4 }, () => ({ alive: true, home_x: 4, home_y: 2 })),
    buildings: [
      { town: 1, kind: 'apartment', x: 3, y: 2 },
      { town: 2, kind: 'factory' },
    ],
  } as unknown as WorldState
  const road = { from_town: 1, to_town: 2 } as import('../../../shared/types').NetEdgeInfo
  const load = (phase: number) => commuterLoad(road, commuteStops(world), phase)
  expect([load(0.1), load(0.5), load(0.7), load(0.9)]).toEqual([2, 1, 2, 0])
  const colors: string[] = []
  const ctx = {
    set fillStyle(c: string) {
      colors.push(c)
    },
    fillRect: vi.fn(),
  } as unknown as CanvasRenderingContext2D
  const path = buildPath(
    Int32Array.from({ length: 16 }, (_, i) => i),
    16,
    [0, 0],
    [15, 0],
  )
  drawTraffic(ctx, path, 6, 8, 100, 1, load(0.1))
  const peak = colors.length
  drawShuttle(ctx, 10, 20, [1, 0])
  expect(colors).toContain('#edaa38')
  world.buildings![1]!.ruined = true
  expect(load(0.1)).toBe(0)
  colors.length = 0
  drawTraffic(ctx, path, 6, 8, 100, 1, load(0.1))
  expect(colors.length).toBeLessThan(peak)
  expect(colors).not.toContain('#edaa38')
})
