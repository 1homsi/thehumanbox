// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { SpriteLayer } from 'xipjs'
import type { WorldState } from '../../../../shared/types'
import { BIOME_ID, TILE_ID } from '../../../model/terrain-ids'
import type { CellAtlas, CellRef } from '../atlas/cell-atlas'
import { makeFrame } from '../frame'
import { MountainsDriver } from './mountains-driver'

const W = 48
const H = 32

function fakeAtlas() {
  const cells = new Map<string, CellRef>()
  const keys: string[] = []
  const atlas = {
    epoch: 0,
    get: (key: string) => cells.get(key),
    bake: (key: string, w: number, h: number) => {
      const cell = { atlas: 0, frame: keys.length, cw: w + 2, ch: h + 2 } as CellRef
      keys.push(key)
      cells.set(key, cell)
      return cell
    },
  }
  return { atlas, keys, bakes: () => keys.length }
}

function terrain() {
  const tiles = Array.from({ length: H }, () => new Array<number>(W).fill(TILE_ID.GRASS))
  const biomes = Array.from({ length: H }, () => new Array<number>(W).fill(BIOME_ID.GRASSLAND))
  for (let y = 6; y < 20; y++) for (let x = 8; x < 30; x++) tiles[y][x] = TILE_ID.ROCK
  for (let y = 10; y < 14; y++) for (let x = 14; x < 20; x++) tiles[y][x] = TILE_ID.SNOW
  return { tiles, biomes }
}

function frame(t: { tiles: number[][]; biomes: number[][] }) {
  const world = {
    grid: { width: W, height: H, origin_x: 0, origin_y: 0, tiles: t.tiles },
  } as unknown as WorldState
  return makeFrame(world, t.biomes, { x: 100, y: 100, zoom: 1 }, { w: 800, h: 500 }, 0, 2, 1)
}

function sprites(layer: SpriteLayer, keys: string[]) {
  const out: (string | number)[][] = []
  for (let i = 0; i < layer.count; i++) {
    out.push([
      layer.x[i],
      layer.y[i],
      layer.w[i],
      layer.h[i],
      keys[layer.frame[i]],
      layer.color[i],
      layer.ids[i],
    ])
  }
  return out
}

function freshSprites(t: { tiles: number[][]; biomes: number[][] }, fake: ReturnType<typeof fakeAtlas>) {
  const layer = new SpriteLayer()
  new MountainsDriver(layer, fake.atlas as unknown as CellAtlas).rebuild(frame(t))
  return sprites(layer, fake.keys)
}

function changed(t: { tiles: number[][]; biomes: number[][] }, edit: (c: typeof t) => void) {
  const c = { tiles: t.tiles.map((r) => r.slice()), biomes: t.biomes.map((r) => r.slice()) }
  edit(c)
  return c
}

describe('mountains driver', () => {
  it('keeps its sprites when the terrain changes away from any mountain', () => {
    const fake = fakeAtlas()
    const layer = new SpriteLayer()
    const driver = new MountainsDriver(layer, fake.atlas as unknown as CellAtlas)
    const before = terrain()
    driver.rebuild(frame(before))
    expect(layer.count).toBeGreaterThan(0)
    const version = layer.version
    const after = changed(before, (c) => {
      c.tiles[28][44] = TILE_ID.SAND
      c.tiles[2][2] = TILE_ID.WATER
      c.biomes[25][40] = BIOME_ID.VOLCANIC
      c.tiles[26][4] = TILE_ID.SNOW
      c.tiles[11][15] = TILE_ID.ROCK
    })
    driver.rebuild(frame(after))
    expect(driver.stats.skips).toBe(1)
    expect(driver.stats.rebuilds).toBe(1)
    expect(layer.version).toBe(version)
    expect(sprites(layer, fake.keys)).toEqual(freshSprites(after, fake))
  })

  it.each([
    [
      'a mountain tile is worn to grass',
      (c: ReturnType<typeof terrain>) => {
        c.tiles[12][9] = TILE_ID.GRASS
      },
    ],
    [
      'rock rises on the lowland',
      (c: ReturnType<typeof terrain>) => {
        c.tiles[25][40] = TILE_ID.ROCK
      },
    ],
    [
      'the ground under a mountain turns volcanic',
      (c: ReturnType<typeof terrain>) => {
        c.biomes[8][10] = BIOME_ID.VOLCANIC
      },
    ],
  ])('redraws exactly as a fresh build when %s', (_, edit) => {
    const fake = fakeAtlas()
    const layer = new SpriteLayer()
    const driver = new MountainsDriver(layer, fake.atlas as unknown as CellAtlas)
    const before = terrain()
    driver.rebuild(frame(before))
    const old = sprites(layer, fake.keys)
    const after = changed(before, edit)
    driver.rebuild(frame(after))
    expect(driver.stats.skips).toBe(0)
    expect(driver.stats.rebuilds).toBe(2)
    const now = sprites(layer, fake.keys)
    expect(now).not.toEqual(old)
    expect(now).toEqual(freshSprites(after, fake))
  })

  it('only works out the tiles near a change, and still matches a fresh build after many random edits', () => {
    let seed = 7
    const rand = () => {
      seed = (seed * 1103515245 + 12345) % 2147483648
      return seed / 2147483648
    }
    const fake = fakeAtlas()
    const layer = new SpriteLayer()
    const driver = new MountainsDriver(layer, fake.atlas as unknown as CellAtlas)
    let t = terrain()
    driver.rebuild(frame(t))
    const kinds = [TILE_ID.ROCK, TILE_ID.GRASS, TILE_ID.SNOW, TILE_ID.SAND]
    for (let step = 0; step < 40; step++) {
      t = changed(t, (c) => {
        const edits = 1 + Math.floor(rand() * 3)
        for (let e = 0; e < edits; e++) {
          const x = Math.floor(rand() * W)
          const y = Math.floor(rand() * H)
          if (rand() < 0.2) c.biomes[y][x] = rand() < 0.5 ? BIOME_ID.VOLCANIC : BIOME_ID.GRASSLAND
          else c.tiles[y][x] = kinds[Math.floor(rand() * kinds.length)]
        }
      })
      driver.rebuild(frame(t))
      expect(sprites(layer, fake.keys)).toEqual(freshSprites(t, fake))
      if (driver.stats.rebuilds > 1) expect(driver.stats.rekeyed).toBeLessThan(driver.stats.sprites)
    }
    expect(driver.stats.rebuilds + driver.stats.skips).toBe(41)
    expect(driver.stats.skips).toBeGreaterThan(0)
  })

  it('rebuilds when the atlas was cleared even if no mountain changed', () => {
    const fake = fakeAtlas()
    const layer = new SpriteLayer()
    const driver = new MountainsDriver(layer, fake.atlas as unknown as CellAtlas)
    const t = terrain()
    driver.rebuild(frame(t))
    fake.atlas.epoch++
    driver.rebuild(frame(t))
    expect(driver.stats.rebuilds).toBe(2)
    expect(driver.stats.skips).toBe(0)
  })

  it('retries tiles whose cell could not be baked', () => {
    const fake = fakeAtlas()
    const full = { ...fake.atlas, bake: () => undefined }
    const layer = new SpriteLayer()
    const driver = new MountainsDriver(layer, full as unknown as CellAtlas)
    const t = terrain()
    driver.rebuild(frame(t))
    expect(layer.count).toBe(0)
    driver.rebuild(frame(t))
    expect(driver.stats.rebuilds).toBe(2)
  })
})
