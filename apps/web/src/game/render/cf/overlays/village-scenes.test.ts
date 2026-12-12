import { expect, it } from 'vitest'
import { TILE_ID } from '../../../model/terrain-ids'
import { VillageScenes, printColor } from './village-scenes'
import type { CfFrame } from './frame'

it('tracks only soft ground and distinguishes wet soil from snow and sand', () => {
  expect(printColor(TILE_ID.GRASS, false)).toBe('')
  expect(printColor(TILE_ID.WATER, true)).toBe('')
  expect(
    new Set([
      printColor(TILE_ID.GRASS, true),
      printColor(TILE_ID.SAND, false),
      printColor(TILE_ID.SNOW, false),
    ]).size,
  ).toBe(3)
})
it('shows relief when a storm ends, then clears it on a rewind', () => {
  const scene = new VillageScenes()
  let marks = 0
  const ctx = {
    save() {},
    restore() {},
    fillRect() {
      marks++
    },
  } as unknown as CanvasRenderingContext2D
  const paint = (tick: number, kind: string) =>
    scene.paint(ctx, {
      world: { tick, weather: { kind }, grid: {} },
      zoom: 2,
      t: 100,
      ox: 0,
      oy: 0,
      bounds: { c0: 0, r0: 0, c1: 20, r1: 20 },
      organisms: [{ alive: true, id: 'a', x: 1, y: 2 }],
    } as unknown as CfFrame)
  paint(20, 'storm')
  expect(marks).toBe(0)
  paint(21, 'clear')
  expect(marks).toBeGreaterThan(0)
  marks = 0
  paint(1, 'clear')
  expect(marks).toBe(0)
})
