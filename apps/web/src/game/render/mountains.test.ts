import { describe, expect, it } from 'vitest'
import { TILE } from '../model/palette'
import { TILE_ID } from '../model/terrain-ids'
import { SHADOW, SNOW } from './art-palette'
import {
  MASS_CELL,
  MASS_SHADOW,
  MAX_HEIGHT,
  drawMassTile,
  isHighAt,
  massTileKey,
  mountainHeights,
} from './mountains'

/** A square range of rock `size` tiles across, centred in a map of `map` tiles. */
function range(size: number, map: number) {
  const start = Math.floor((map - size) / 2)
  const tiles = Array.from({ length: map }, (_, y) =>
    Array.from({ length: map }, (_, x) =>
      x >= start && x < start + size && y >= start && y < start + size ? TILE_ID.ROCK : TILE_ID.GRASS,
    ),
  )
  return { tiles, h: mountainHeights(tiles, map, map), start }
}

/** Paints one tile's cell and returns its pixels as CSS colours ('' where nothing was drawn). */
function paint(h: Uint8Array, map: number, x: number, y: number): string[][] {
  const px = Array.from({ length: MASS_CELL }, () => Array<string>(MASS_CELL).fill(''))
  const ctx = {
    fillStyle: '',
    fillRect(x0: number, y0: number, w: number, hh: number) {
      for (let yy = y0; yy < y0 + hh; yy++) for (let xx = x0; xx < x0 + w; xx++) px[yy][xx] = this.fillStyle
    },
  }
  drawMassTile(ctx as unknown as CanvasRenderingContext2D, h, map, map, x, y, false, 0, 0)
  return px
}

const brightness = (css: string) => {
  const [r, g, b] = css.match(/\d+/g)!.map(Number)
  return r + g + b
}

/** Mean brightness of the tile's own 8x8 pixels. */
function tileBrightness(px: string[][]): number {
  let sum = 0
  for (let y = 0; y < TILE; y++) for (let x = 0; x < TILE; x++) sum += brightness(px[y][x])
  return sum / (TILE * TILE)
}

describe('mountain relief', () => {
  it('lights the faces turned to the north-west and shades those turned to the south-east', () => {
    const map = 24
    const { h, start } = range(12, map)
    const nw = tileBrightness(paint(h, map, start + 2, start + 2))
    const se = tileBrightness(paint(h, map, start + 9, start + 9))
    expect(nw).toBeGreaterThan(se + 60)
  })

  it('puts snow on the high core of a wide range only', () => {
    // Every snow tone is brighter than the brightest rock (the ridge line included).
    const snowy = (px: string[][]) => px.flat().some((c) => c.startsWith('rgb(') && brightness(c) > 600)
    expect(SNOW.lit[0] + SNOW.lit[1] + SNOW.lit[2]).toBeGreaterThan(600)
    const narrow = range(6, 16)
    for (let y = narrow.start; y < narrow.start + 6; y++)
      for (let x = narrow.start; x < narrow.start + 6; x++)
        expect(snowy(paint(narrow.h, 16, x, y))).toBe(false)
    const wide = range(30, 40)
    const mid = wide.start + 15
    expect(snowy(paint(wide.h, 40, mid, mid))).toBe(true)
    expect(snowy(paint(wide.h, 40, wide.start + 1, mid))).toBe(false)
  })

  it('casts a flat shadow onto the lowland to the south-east and nowhere else', () => {
    const map = 16
    const { h, start } = range(4, map)
    const corner = paint(h, map, start + 3, start + 3)
    const shade = `rgba(${SHADOW.rgb.join(',')},${SHADOW.alpha})`
    let shadowed = 0
    for (let y = 0; y < MASS_CELL; y++)
      for (let x = 0; x < MASS_CELL; x++) {
        if (corner[y][x] !== shade) continue
        shadowed++
        expect(x >= TILE || y >= TILE).toBe(true)
        expect(x).toBeGreaterThan(0)
        expect(y).toBeGreaterThan(0)
      }
    expect(shadowed).toBeGreaterThan(MASS_SHADOW * TILE)
    // An inner tile has no lowland beside it to shade.
    const inner = paint(h, map, start + 1, start + 1)
    expect(inner.flat().includes(shade)).toBe(false)
  })

  it('shades the pixels a neighbour shadows only once: each lowland pixel has one owner', () => {
    const map = 16
    const { h, start } = range(4, map)
    const shade = `rgba(${SHADOW.rgb.join(',')},${SHADOW.alpha})`
    const owners = new Map<string, number>()
    for (let y = start; y < start + 4; y++)
      for (let x = start; x < start + 4; x++) {
        const px = paint(h, map, x, y)
        for (let py = 0; py < MASS_CELL; py++)
          for (let pxx = 0; pxx < MASS_CELL; pxx++) {
            if (px[py][pxx] !== shade) continue
            const at = `${x * TILE + pxx},${y * TILE + py}`
            owners.set(at, (owners.get(at) ?? 0) + 1)
          }
      }
    expect(owners.size).toBeGreaterThan(0)
    expect([...owners.values()].every((n) => n === 1)).toBe(true)
  })

  it('gives tiles with the same surroundings the same cell key', () => {
    const map = 30
    const { h, start } = range(20, map)
    expect(massTileKey(h, map, map, start + 10, start, false)).toBe(
      massTileKey(h, map, map, start + 11, start, false),
    )
    expect(massTileKey(h, map, map, start, start + 10, false)).not.toBe(
      massTileKey(h, map, map, start + 10, start, false),
    )
    expect(massTileKey(h, map, map, start + 5, start + 5, true)).not.toBe(
      massTileKey(h, map, map, start + 5, start + 5, false),
    )
  })
})

describe('mountain heights', () => {
  it('raises rock and the snow lying on it, never a snowfield away from rock', () => {
    const size = 20
    const tiles = Array.from({ length: size }, (_, y) =>
      Array.from({ length: size }, (_, x): number => {
        if (x >= 4 && x < 10 && y >= 4 && y < 10) return TILE_ID.ROCK
        if (x < 14 && y < 14) return TILE_ID.SNOW
        if (x >= 16 && y >= 16) return TILE_ID.SNOW
        return TILE_ID.GRASS
      }),
    )
    const h = mountainHeights(tiles, size, size)
    for (let y = 0; y < size; y++) {
      for (let x = 0; x < size; x++) expect(h[y * size + x] > 0).toBe(isHighAt(tiles, x, y))
    }
    expect(h[2 * size + 2]).toBeGreaterThan(0)
    expect(h[1 * size + 1]).toBe(0)
    expect(h[18 * size + 18]).toBe(0)
  })

  it('matches a plain erosion over every tile of the map, on the whole map and inside a window', () => {
    const w = 70
    const hh = 50
    let seed = 3
    const rand = () => {
      seed = (seed * 1103515245 + 12345) % 2147483648
      return seed / 2147483648
    }
    const tiles = Array.from({ length: hh }, () => Array.from({ length: w }, (): number => TILE_ID.GRASS))
    for (let k = 0; k < 12; k++) {
      const cx = Math.floor(rand() * w)
      const cy = Math.floor(rand() * hh)
      const r = 2 + Math.floor(rand() * 14)
      for (let y = cy - r; y <= cy + r; y++)
        for (let x = cx - r; x <= cx + r; x++) {
          if (!tiles[y] || x < 0 || x >= w) continue
          tiles[y][x] = rand() < 0.85 ? TILE_ID.ROCK : rand() < 0.5 ? TILE_ID.SNOW : TILE_ID.GRASS
        }
    }
    for (let i = 0; i < 200; i++) tiles[Math.floor(rand() * hh)][Math.floor(rand() * w)] = TILE_ID.SNOW
    const expected = new Uint8Array(w * hh)
    for (let y = 0; y < hh; y++)
      for (let x = 0; x < w; x++) if (isHighAt(tiles, x, y)) expected[y * w + x] = MAX_HEIGHT
    for (let pass = 0; pass < MAX_HEIGHT; pass++) {
      for (let y = 0; y < hh; y++) {
        for (let x = 0; x < w; x++) {
          const i = y * w + x
          if (expected[i] === 0) continue
          const low = Math.min(
            x <= 0 ? 0 : expected[i - 1],
            x + 1 >= w ? 0 : expected[i + 1],
            y <= 0 ? 0 : expected[i - w],
            y + 1 >= hh ? 0 : expected[i + w],
          )
          if (low + 1 < expected[i]) expected[i] = low + 1
        }
      }
    }
    expect(expected.some((v) => v > 3)).toBe(true)
    expect(Array.from(mountainHeights(tiles, w, hh))).toEqual(Array.from(expected))
    const region = { x0: 20, y0: 15, x1: 45, y1: 33 }
    const windowed = mountainHeights(tiles, w, hh, region)
    for (let y = region.y0; y <= region.y1; y++)
      for (let x = region.x0; x <= region.x1; x++) expect(windowed[y * w + x]).toBe(expected[y * w + x])
  })
})
