import { isFreshWaterAt, shorelineColors, vegetationSeason, landscapeHash } from './landscape-style'
import { FRESH_WATER, OCEAN, SHADOW, hex } from './art-palette'
/**
 * Cosmetic / atmospheric decorations rendered onto the 2D world
 * canvas: trees (drawn into the cached base layer), clouds, and
 * shared scratch buffers. Extracted from WorldView.tsx so the
 * orchestrator file can stay focused on the per-frame pipeline.
 */

import { drawVegetationSprite } from './vegetation-sprites'
import { isHighAt } from './mountains'
import { SPRITE, ATLAS_TOWN, drawTile } from '../../shared/sprites'
import type { WorldState } from '../../shared/types'
import { TILE } from '../model/palette'
import { BIOME_ID, TILE_ID, isWaterTile } from '../model/terrain-ids'
import {
  EDGE_EAST,
  EDGE_NORTH,
  EDGE_SOUTH,
  EDGE_WEST,
  permanentWaterLandEdgeMask,
  permanentWaterNeighborMask,
} from '../model/terrain-visuals'

/**
 * Clouds are laid out on this grid (world px, half a tile), so their edges are whole steps, never soft. On the
 * tile grid the steps were eight pixels tall and a cloud read as a stack of dark blocks; at four it is a
 * rounded patch of shade in the same staircase as the sprites' own curves.
 */
export const CLOUD_CELL = TILE / 2

export interface Puff {
  x: number
  y: number
  rx: number
  ry: number
}

/** The puffs that make one cloud: a wide flat base and a row of bumps along its top, from `seed`. */
function cloudPuffs(cx: number, cy: number, cloudW: number, cloudH: number, seed: number): Puff[] {
  let state = seed | 0 || 1
  const rand = () => {
    state = (state * 1664525 + 1013904223) | 0
    return ((state >>> 0) % 10000) / 10000
  }
  const puffs: Puff[] = [{ x: cx, y: cy + cloudH * 0.2, rx: cloudW * 0.72, ry: cloudH * 0.3 }]
  const n = 6 + Math.floor(rand() * 4)
  for (let p = 0; p < n; p++) {
    const t = p / (n - 1)
    const edgeBias = 1 - Math.abs(t - 0.5) * 1.6
    const r = cloudH * (0.45 + rand() * 0.55 * edgeBias)
    puffs.push({
      x: cx + (t - 0.5) * cloudW * 1.55 + (rand() - 0.5) * cloudW * 0.25,
      y: cy - cloudH * (0.05 + rand() * 0.5 * edgeBias),
      rx: r,
      ry: r * 0.62,
    })
  }
  return puffs
}

const inside = (puffs: readonly Puff[], x: number, y: number, scale: number) =>
  puffs.some((p) => {
    const dx = (x - p.x) / (p.rx * scale)
    const dy = (y - p.y) / (p.ry * scale)
    return dx * dx + dy * dy <= 1
  })

/** A row run of cloud cells: from cell `c` for `n` cells in row `r`, relative to the cloud's anchor cell. */
type CloudRun = readonly [r: number, c: number, n: number]

/**
 * The runs of CLOUD_CELL cells whose centres fall inside the puffs (grown or shrunk by `scale`). Runs never overlap,
 * so a translucent fill is one flat tone.
 */
export function cloudRuns(puffs: readonly Puff[], scale: number): CloudRun[] {
  let x0 = Infinity
  let x1 = -Infinity
  let y0 = Infinity
  let y1 = -Infinity
  for (const p of puffs) {
    x0 = Math.min(x0, p.x - p.rx * scale)
    x1 = Math.max(x1, p.x + p.rx * scale)
    y0 = Math.min(y0, p.y - p.ry * scale)
    y1 = Math.max(y1, p.y + p.ry * scale)
  }
  const runs: CloudRun[] = []
  const c0 = Math.floor(x0 / CLOUD_CELL)
  const c1 = Math.ceil(x1 / CLOUD_CELL)
  for (let r = Math.floor(y0 / CLOUD_CELL); r <= Math.ceil(y1 / CLOUD_CELL); r++) {
    const cy = (r + 0.5) * CLOUD_CELL
    // Cells left of the anchor are negative, so an open run is marked by null, not by -1.
    let run: number | null = null
    for (let c = c0; c <= c1 + 1; c++) {
      const on = c <= c1 && inside(puffs, (c + 0.5) * CLOUD_CELL, cy, scale)
      if (on && run === null) run = c
      else if (!on && run !== null) {
        runs.push([r, run, c - run])
        run = null
      }
    }
  }
  return runs
}

export const CLOUD_DOT = TILE / 4

export type CloudRect = readonly [x: number, y: number, w: number, h: number]

export interface CloudShape {
  solid: CloudRect[]
  body: CloudRect[]
  rim: CloudRect[]
  box: readonly [number, number, number, number]
}

function mergeRuns(runs: readonly CloudRun[]): CloudRect[] {
  const rects: CloudRect[] = []
  const open = new Map<number, [number, number, number, number]>()
  for (const [r, c, n] of runs) {
    const key = c * 65536 + n
    const y = r * CLOUD_CELL
    const prev = open.get(key)
    if (prev && prev[1] + prev[3] === y) prev[3] += CLOUD_CELL
    else {
      if (prev) rects.push(prev)
      open.set(key, [c * CLOUD_CELL, y, n * CLOUD_CELL, CLOUD_CELL])
    }
  }
  for (const rect of open.values()) rects.push(rect)
  return rects
}

export function cloudShape(puffs: readonly Puff[]): CloudShape {
  const outline = cloudRuns(puffs, 1)
  const covered = new Set<number>()
  const at = (r: number, c: number) => (r + 32768) * 65536 + c + 32768
  for (const [r, c, n] of outline) for (let i = 0; i < n; i++) covered.add(at(r, c + i))
  const has = (r: number, c: number) => covered.has(at(r, c))
  const edge = (r: number, c: number) => !has(r - 1, c) || !has(r + 1, c) || !has(r, c - 1) || !has(r, c + 1)
  const inner: CloudRun[] = []
  const rim: CloudRect[] = []
  let x0 = Infinity
  let x1 = -Infinity
  for (const [r, c0, n] of outline) {
    x0 = Math.min(x0, c0 * CLOUD_CELL)
    x1 = Math.max(x1, (c0 + n) * CLOUD_CELL)
    let start: number | null = null
    for (let c = c0; c <= c0 + n; c++) {
      const inside = c < c0 + n && !edge(r, c)
      if (c < c0 + n && !inside) {
        const off = ((r + c) & 1) * CLOUD_DOT
        rim.push([c * CLOUD_CELL + off, r * CLOUD_CELL + off, CLOUD_DOT, CLOUD_DOT])
      }
      if (inside && start === null) start = c
      else if (!inside && start !== null) {
        inner.push([r, start, c - start])
        start = null
      }
    }
  }
  const y0 = outline.length > 0 ? outline[0][0] * CLOUD_CELL : 0
  const y1 = outline.length > 0 ? (outline[outline.length - 1][0] + 1) * CLOUD_CELL : 0
  return { solid: mergeRuns(outline), body: mergeRuns(inner), rim, box: [x0, y0, x1, y1] }
}

const cloudShapes = new Map<string, CloudShape>()

export interface CloudView {
  x0: number
  y0: number
  x1: number
  y1: number
}

export function drawCloudShape(
  ctx: Pick<CanvasRenderingContext2D, 'fillRect' | 'fillStyle'>,
  cx: number,
  cy: number,
  cloudW: number,
  cloudH: number,
  alpha: number,
  color: string,
  bumpSeed: number,
  view: CloudView | null = null,
  dither = true,
) {
  const key = `${Math.round(cloudW)}|${Math.round(cloudH)}|${bumpSeed}`
  let shape = cloudShapes.get(key)
  if (!shape) {
    shape = cloudShape(cloudPuffs(0, 0, cloudW, cloudH, bumpSeed))
    if (cloudShapes.size > 64) cloudShapes.clear()
    cloudShapes.set(key, shape)
  }
  const ax = Math.round(cx / CLOUD_CELL) * CLOUD_CELL
  const ay = Math.round(cy / CLOUD_CELL) * CLOUD_CELL
  const vx0 = view ? view.x0 - ax : -Infinity
  const vy0 = view ? view.y0 - ay : -Infinity
  const vx1 = view ? view.x1 - ax : Infinity
  const vy1 = view ? view.y1 - ay : Infinity
  const [bx0, by0, bx1, by1] = shape.box
  if (bx1 <= vx0 || bx0 >= vx1 || by1 <= vy0 || by0 >= vy1) return
  ctx.fillStyle = `rgba(${color},${alpha})`
  const fill = (rects: readonly CloudRect[]) => {
    for (const [x, y, w, h] of rects)
      if (x + w > vx0 && x < vx1 && y + h > vy0 && y < vy1) ctx.fillRect(ax + x, ay + y, w, h)
  }
  if (dither) {
    fill(shape.body)
    fill(shape.rim)
  } else fill(shape.solid)
}

export interface DecorRegion {
  /** Inclusive tile bounds; sprites anchored outside are not painted. */
  x0: number
  y0: number
  x1: number
  y1: number
}

export type PlacedTree = { cx: number; cy: number; sz: number; sprite: typeof SPRITE.trees.oak_mid }

// The placement order is a fixed shuffle of the cell indices that depends only on how
// many cells the grid has, so it is built once per grid size, not once per repaint.
let treeOrderCache: { n: number; order: Int32Array } | null = null
export function treePlacementOrder(n: number): Int32Array {
  if (treeOrderCache && treeOrderCache.n === n) return treeOrderCache.order
  const order = new Int32Array(n)
  for (let i = 0; i < n; i++) order[i] = i
  for (let i = n - 1; i > 0; i--) {
    const r = (i * 2654435761) >>> 0
    const j = r % (i + 1)
    const tmp = order[i]
    order[i] = order[j]
    order[j] = tmp
  }
  treeOrderCache = { n, order }
  return order
}

export interface PlacedAcacia {
  x: number
  y: number
  s: number
}

/**
 * Where trees stand: a deterministic placement over the whole grid (a tree's
 * existence depends on every higher-priority neighbour), sorted back to front.
 * With `only`, trees anchored outside that region are skipped, as drawTrees repaints.
 */
export function placeTrees(
  width: number,
  height: number,
  tiles: ArrayLike<number>[],
  biomes: ArrayLike<number>[],
  originX = 0,
  originY = 0,
  only?: DecorRegion,
  season = 'summer',
): { trees: PlacedTree[]; acacias: PlacedAcacia[] } {
  season = vegetationSeason(season)
  const TREE_SIZE = 25
  const trees: PlacedTree[] = []
  const acacias: PlacedAcacia[] = []

  const placed: Uint8Array = new Uint8Array(width * height)
  const order = treePlacementOrder(width * height)

  for (const idx of order) {
    const x = idx % width
    const y = Math.floor(idx / width)
    const tRow = tiles[y]
    const bRow = biomes[y]
    if (!tRow || !bRow) continue
    const t = tRow[x]
    const biome = bRow[x] ?? 0
    const supportsTree =
      biome === BIOME_ID.DESERT
        ? t === TILE_ID.SAND || t === TILE_ID.GRASS
        : biome === BIOME_ID.TUNDRA
          ? t === TILE_ID.SNOW || t === TILE_ID.GRASS || t === TILE_ID.FOOD
          : biome === BIOME_ID.VOLCANIC
            ? t === TILE_ID.ASH || t === TILE_ID.SCORCHED || t === TILE_ID.GRASS
            : biome === BIOME_ID.SAVANNA || biome === BIOME_ID.BADLANDS
              ? t === TILE_ID.GRASS || t === TILE_ID.FOOD || t === TILE_ID.SAND
              : biome === BIOME_ID.TAIGA
                ? t === TILE_ID.GRASS || t === TILE_ID.FOOD || t === TILE_ID.SNOW
                : t === TILE_ID.GRASS || t === TILE_ID.FOOD
    if (!supportsTree) continue
    // Mountains own their ground: no trees on a range or at its foot,
    // where the canopy would poke out from behind the rock.
    let nearRange = false
    for (let dy = -1; dy <= 1 && !nearRange; dy++)
      for (let dx = -1; dx <= 1; dx++) if (isHighAt(tiles, x + dx, y + dy)) nearRange = true
    if (nearRange) continue

    const worldX = x + originX
    const worldY = y + originY
    const hash = landscapeHash(worldX, worldY)
    const r0 = (hash & 0xff) / 255
    const r1 = ((hash >>> 8) & 0xff) / 255

    let chance = 0
    let spacing = 2
    switch (biome) {
      case BIOME_ID.FOREST:
        chance = 0.42
        spacing = 2
        break
      case BIOME_ID.WETLAND:
        chance = 0.18
        spacing = 3
        break
      case BIOME_ID.GRASSLAND:
        chance = 0.06
        spacing = 5
        break
      case BIOME_ID.TUNDRA:
        chance = 0.1
        spacing = 4
        break
      case BIOME_ID.DESERT:
        chance = 0.03
        spacing = 6
        break
      case BIOME_ID.VOLCANIC:
        chance = 0.05
        spacing = 4
        break
      case BIOME_ID.JUNGLE:
        // A closed canopy: trees almost shoulder to shoulder.
        chance = 0.62
        spacing = 1
        break
      case BIOME_ID.SAVANNA:
        chance = 0.05
        spacing = 6
        break
      case BIOME_ID.TAIGA:
        // Close ranks of dark pines.
        chance = 0.45
        spacing = 2
        break
      case BIOME_ID.BADLANDS:
        chance = 0.025
        spacing = 7
        break
    }
    if (r0 > chance) continue

    let too_close = false
    for (let dy = -spacing; dy <= spacing && !too_close; dy++) {
      for (let dx = -spacing; dx <= spacing && !too_close; dx++) {
        if (dx === 0 && dy === 0) continue
        const nx = x + dx
        const ny = y + dy
        if (nx < 0 || ny < 0 || nx >= width || ny >= height) continue
        if (placed[ny * width + nx]) too_close = true
      }
    }
    if (too_close) continue

    placed[y * width + x] = 1

    // Region-filtered repaints still run the global placement pass
    // (tree existence depends on every higher-priority neighbour) but
    // only paint sprites anchored inside the region.
    if (only && (x < only.x0 - 3 || x > only.x1 + 3 || y < only.y0 - 3 || y > only.y1 + 3)) {
      continue
    }

    const sz = TREE_SIZE * (0.85 + ((r1 * 17) % 1) * 0.4)
    const cx = x * TILE + (TILE - sz) / 2 + (r1 - 0.5) * TILE * 0.5
    const cy = y * TILE + (TILE - sz) / 2 + (((r0 * 7) % 1) - 0.5) * TILE * 0.5

    let sprite = SPRITE.trees.oak_mid
    switch (biome) {
      case BIOME_ID.FOREST:
        sprite = r1 < 0.45 ? SPRITE.trees.conifer : r1 < 0.75 ? SPRITE.trees.oak_dark : SPRITE.trees.oak_mid
        break
      case BIOME_ID.WETLAND:
        sprite = r1 < 0.6 ? SPRITE.trees.bush : SPRITE.trees.oak_mid
        break
      case BIOME_ID.GRASSLAND:
        sprite = r1 < 0.6 ? SPRITE.trees.oak_light : SPRITE.trees.oak_mid
        break
      case BIOME_ID.TUNDRA:
        sprite = SPRITE.trees.conifer_dk
        break
      case BIOME_ID.DESERT:
        sprite = r1 < 0.5 ? SPRITE.trees.cactus : SPRITE.trees.dead
        break
      case BIOME_ID.VOLCANIC:
        sprite = SPRITE.trees.dead
        break
      case BIOME_ID.JUNGLE:
        sprite = r1 < 0.62 ? SPRITE.trees.oak_dark : SPRITE.trees.bush
        break
      case BIOME_ID.TAIGA:
        sprite = r1 < 0.7 ? SPRITE.trees.conifer_dk : SPRITE.trees.conifer
        break
      case BIOME_ID.BADLANDS:
        sprite = r1 < 0.5 ? SPRITE.trees.dead : SPRITE.trees.cactus
        break
      case BIOME_ID.SAVANNA:
        // Flat-topped acacias are drawn by hand; the atlas has none.
        if (r1 < 0.75) {
          acacias.push({
            x: x * TILE + TILE / 2 + (r1 - 0.5) * TILE * 0.5,
            y: y * TILE + TILE,
            s: 0.9 + r0 * 4,
          })
          continue
        }
        // A green thorn bush between the acacias: bare dead sticks scattered over the grass read as litter.
        sprite = SPRITE.trees.bush
        break
    }
    const deciduous =
      biome === BIOME_ID.GRASSLAND || biome === BIOME_ID.WETLAND || (biome === BIOME_ID.FOREST && r1 >= 0.45)
    if (deciduous && season === 'autumn') {
      sprite = r1 < 0.6 ? SPRITE.trees.autumn_yel : SPRITE.trees.autumn_red
    } else if (deciduous && season === 'winter') {
      sprite = SPRITE.trees.dead
    }
    trees.push({ cx, cy, sz, sprite })
  }
  // Place deterministically, then paint back-to-front so tree crowns overlap naturally.
  trees.sort((a, b) => a.cy + a.sz - (b.cy + b.sz))
  return { trees, acacias }
}

export function drawTrees(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  tiles: ArrayLike<number>[],
  biomes?: ArrayLike<number>[],
  originX = 0,
  originY = 0,
  season = 'summer',
) {
  if (!biomes || !ATLAS_TOWN.complete) return
  const { trees, acacias } = placeTrees(width, height, tiles, biomes, originX, originY, undefined, season)
  for (const { cx, cy, sz } of trees) {
    const shadowWidth = Math.max(4, Math.round(sz * 0.48))
    ctx.fillStyle = 'rgba(20,24,18,0.24)'
    ctx.fillRect(
      Math.round(cx + (sz - shadowWidth) / 2),
      Math.round(cy + sz * 0.88),
      shadowWidth,
      Math.max(1, Math.round(sz * 0.1)),
    )
  }
  for (const { cx, cy, sz, sprite } of trees) {
    if (!drawVegetationSprite(ctx, sprite, cx, cy, sz)) {
      drawTile(ctx, ATLAS_TOWN, sprite, Math.round(cx), Math.round(cy), Math.round(sz))
    }
  }
  acacias.sort((a, b) => a.y - b.y)
  for (const a of acacias) drawAcacia(ctx, a.x, a.y, a.s)
}

/** A savanna acacia: thin forked trunk under a wide, flat canopy. */
export function drawAcacia(ctx: CanvasRenderingContext2D, x: number, baseY: number, scale: number) {
  const cx = Math.round(x)
  const by = Math.round(baseY)
  const trunk = Math.round(9 * Math.min(1.3, scale))
  const half = Math.round(8 * Math.min(1.3, scale))
  ctx.fillStyle = 'rgba(0,0,0,0.22)'
  ctx.fillRect(cx - half + 2, by - 1, half * 2 - 2, 2)
  ctx.fillStyle = '#5a3b22'
  ctx.fillRect(cx, by - trunk, 1, trunk)
  ctx.fillRect(cx - 2, by - trunk, 2, 1)
  ctx.fillRect(cx + 1, by - trunk - 1, 2, 1)
  const top = by - trunk - 4
  ctx.fillStyle = '#3f4f22'
  ctx.fillRect(cx - half, top + 2, half * 2, 2)
  ctx.fillStyle = '#6e7d34'
  ctx.fillRect(cx - half + 1, top + 1, half * 2 - 2, 2)
  ctx.fillStyle = '#93a14a'
  ctx.fillRect(cx - half + 3, top, half * 2 - 7, 1)
}

const GRASS_EDGE_ORDER = [EDGE_NORTH, EDGE_SOUTH, EDGE_WEST, EDGE_EAST] as const
function isGrassLand(n: number | undefined): boolean {
  return n === TILE_ID.GRASS || n === TILE_ID.FOOD
}

/**
 * The scattered detail of one ground tile (rocks, flowers, tufts, ...), painted with
 * the tile's top-left at (px, py). The pattern depends on the world position only
 * through `worldX`/`worldY`, so the same call can bake a tile into a sprite atlas.
 */
export function paintDecorTile(
  ctx: CanvasRenderingContext2D,
  t: number,
  biome: number,
  worldX: number,
  worldY: number,
  px: number,
  py: number,
) {
  // Only these ground types carry scattered detail; skip the hash for water and the rest.
  if (
    t !== TILE_ID.GRASS &&
    t !== TILE_ID.FOOD &&
    t !== TILE_ID.ROCK &&
    t !== TILE_ID.SAND &&
    t !== TILE_ID.SNOW
  ) {
    return
  }
  const hash = landscapeHash(worldX, worldY)
  const r0 = (hash & 0xff) / 255
  const r1 = ((hash >>> 8) & 0xff) / 255
  const r2 = ((hash >>> 16) & 0xff) / 255

  if ((t === TILE_ID.ROCK && r0 < 0.25) || (t === TILE_ID.SAND && biome === BIOME_ID.DESERT && r0 < 0.04)) {
    const sz = 2 + Math.floor(r1 * 2)
    const rockX = Math.round(px + TILE / 2 + (r2 - 0.5) * TILE * 0.4 - sz / 2)
    const rockY = Math.round(py + TILE / 2 + (r0 - 0.5) * TILE * 0.4)
    ctx.fillStyle = t === TILE_ID.ROCK ? '#443f3b' : '#705f45'
    ctx.fillRect(rockX, rockY, sz + 1, 2)
    ctx.fillStyle = t === TILE_ID.ROCK ? '#77706a' : '#a58a5e'
    ctx.fillRect(rockX + 1, rockY - 1, Math.max(1, sz - 1), 1)
    return
  }
  if (t === TILE_ID.SNOW && r0 < 0.18) {
    const snowX = Math.round(px + TILE / 2 + (r2 - 0.5) * TILE * 0.3)
    const snowY = Math.round(py + TILE / 2 + (r1 - 0.5) * TILE * 0.3)
    ctx.fillStyle = '#f2f5f9'
    ctx.fillRect(snowX - 2, snowY, 4, 1)
    ctx.fillRect(snowX - 1, snowY - 1, 3, 1)
    return
  }
  if (biome === BIOME_ID.BADLANDS && t === TILE_ID.SAND && r0 < 0.07) {
    // A wind-cut red rock pillar with a lit face and a flat cap.
    const bx = Math.round(px + TILE / 2 + (r1 - 0.5) * TILE * 0.4)
    const by = Math.round(py + TILE - 1)
    const hgt = 4 + Math.floor(r2 * 5)
    ctx.fillStyle = '#6a4a30'
    ctx.fillRect(bx - 2, by, 6, 1)
    ctx.fillStyle = '#8a3f22'
    ctx.fillRect(bx - 2, by - hgt, 4, hgt)
    ctx.fillStyle = '#c26a3e'
    ctx.fillRect(bx - 2, by - hgt, 2, hgt)
    ctx.fillStyle = '#e09160'
    ctx.fillRect(bx - 3, by - hgt - 1, 6, 1)
    return
  }
  if (t !== TILE_ID.GRASS && t !== TILE_ID.FOOD) return

  if (biome === BIOME_ID.SAVANNA && r0 < 0.07) {
    // Tall dry grass in tufts, one tone darker than the ground. One tile in five with a bright-tipped tuft
    // covered the savanna in a speckle that hid the huts and animals standing on it.
    const gx = Math.round(px + TILE / 2 + (r1 - 0.5) * TILE * 0.5)
    const gy = Math.round(py + TILE / 2 + (r2 - 0.5) * TILE * 0.4)
    ctx.fillStyle = '#9c8a4e'
    ctx.fillRect(gx - 2, gy - 2, 1, 3)
    ctx.fillRect(gx, gy - 3, 1, 4)
    ctx.fillRect(gx + 2, gy - 2, 1, 3)
    return
  }
  if (biome === BIOME_ID.JUNGLE && r0 < 0.14) {
    // Ferns in the undergrowth.
    const fx = Math.round(px + TILE / 2 + (r1 - 0.5) * TILE * 0.5)
    const fy = Math.round(py + TILE / 2 + (r2 - 0.5) * TILE * 0.4)
    ctx.fillStyle = '#1f5a28'
    ctx.fillRect(fx - 2, fy, 5, 1)
    ctx.fillRect(fx - 1, fy - 1, 3, 1)
    ctx.fillStyle = '#3f8a3a'
    ctx.fillRect(fx, fy - 2, 1, 2)
    return
  }

  if (
    biome === BIOME_ID.GRASSLAND &&
    // Flowers grow in meadows (where two slow waves meet), not one by one over every field.
    Math.sin(worldX * 0.13) + Math.sin(worldY * 0.17) > 1 &&
    r0 < 0.08
  ) {
    const colors = ['#f1b9bf', '#f6e3a0', '#cfc0e9', '#f5eade']
    ctx.fillStyle = colors[Math.floor(r2 * colors.length)]
    const fx = px + TILE / 2 + (r1 - 0.5) * TILE * 0.4
    const fy = py + TILE / 2 + (r2 - 0.5) * TILE * 0.4
    ctx.fillRect(Math.round(fx) - 1, Math.round(fy), 3, 1)
    ctx.fillRect(Math.round(fx), Math.round(fy) - 1, 1, 3)
    ctx.fillStyle = '#e4bc68'
    ctx.fillRect(Math.round(fx), Math.round(fy), 1, 1)
    ctx.fillStyle = '#3a6b32'
    ctx.fillRect(Math.round(fx), Math.round(fy) + 2, 1, 1)
  } else if (biome === BIOME_ID.FOREST && r0 < 0.06) {
    // A mushroom in whole pixels: a three-wide cap with a lit corner, over a pale stem.
    const mx = Math.round(px + TILE / 2 + (r2 - 0.5) * TILE * 0.4)
    const my = Math.round(py + TILE / 2 + (r1 - 0.5) * TILE * 0.4)
    const red = r1 < 0.5
    ctx.fillStyle = red ? '#a83c3c' : '#b9ae8e'
    ctx.fillRect(mx - 1, my, 3, 1)
    ctx.fillStyle = red ? '#c54a4a' : '#ddd5b8'
    ctx.fillRect(mx, my - 1, 2, 1)
    ctx.fillRect(mx - 1, my, 2, 1)
    ctx.fillStyle = '#f0e8d8'
    ctx.fillRect(mx, my + 1, 1, 1)
  } else if ((biome === BIOME_ID.GRASSLAND || biome === BIOME_ID.WETLAND) && r1 < 0.06) {
    // A tuft of two blades, a pixel apart, the taller one leaning with the hash: a darker tone of the grass,
    // not a brighter green, so it textures the ground without reading as an object.
    ctx.fillStyle = biome === BIOME_ID.WETLAND ? '#4f6a3e' : '#687a3e'
    const gx = Math.round(px + TILE / 2 + (r0 - 0.5) * TILE * 0.5)
    const gy = py + TILE - 1
    const lean = r2 < 0.33 ? -1 : r2 > 0.66 ? 1 : 0
    ctx.fillRect(gx, gy - 1, 1, 2)
    ctx.fillRect(gx + lean, gy - 2, 1, 1)
    ctx.fillRect(gx + 2, gy - 1, 1, 2)
  } else if (biome === BIOME_ID.TUNDRA && r0 < 0.08) {
    // A patch of frost: two short rows, not a soft translucent oval.
    const fx = Math.round(px + TILE / 2 + (r2 - 0.5) * TILE * 0.4)
    const fy = Math.round(py + TILE / 2 + (r1 - 0.5) * TILE * 0.4)
    ctx.fillStyle = '#d6dbe3'
    ctx.fillRect(fx - 2, fy, 5, 1)
    ctx.fillRect(fx - 1, fy - 1, 3, 1)
  }

  if (r2 < 0.003) {
    ctx.fillStyle = '#a9a48a'
    ctx.fillRect(px + TILE / 2 - 1, py + TILE / 2, 3, 1)
    ctx.fillRect(px + TILE / 2 - 1, py + TILE / 2 + 1, 2, 1)
  }
}

/**
 * The shoreline work of one tile, painted with its top-left at (px, py): beach banks on land
 * next to permanent water, a thin surf line on sea next to land (a pale bank line on rivers and
 * lakes), mud marks on floodwater. Permanent water creates beaches and surf; temporary floodwater
 * stays a separate muddy overlay. Which edges and colours are drawn depends only on `shoreTileKey`.
 * Without a depth map every shore counts as sea.
 */
export function paintShoreTile(
  ctx: CanvasRenderingContext2D,
  tiles: ArrayLike<number>[],
  biomes: ArrayLike<number>[] | undefined,
  x: number,
  y: number,
  originX: number,
  originY: number,
  px: number,
  py: number,
  depth?: ArrayLike<number>[],
) {
  const t = tiles[y]?.[x]
  if (t === undefined) return
  if (!isWaterTile(t)) {
    const beach = permanentWaterNeighborMask(tiles, y, x)
    if (beach === 0) return
    const [bank, rim] = shorelineColors(t, biomes?.[y]?.[x] ?? 0)
    ctx.fillStyle = bank
    if (beach & EDGE_NORTH) ctx.fillRect(px, py, TILE, 2)
    if (beach & EDGE_SOUTH) ctx.fillRect(px, py + TILE - 2, TILE, 2)
    if (beach & EDGE_WEST) ctx.fillRect(px, py, 2, TILE)
    if (beach & EDGE_EAST) ctx.fillRect(px + TILE - 2, py, 2, TILE)
    // Banks facing away from the light (south and east) are in shade.
    ctx.fillStyle = BANK_SHADE
    if (beach & EDGE_SOUTH) ctx.fillRect(px, py + TILE - 2, TILE, 2)
    if (beach & EDGE_EAST) ctx.fillRect(px + TILE - 2, py, 2, TILE)
    ctx.fillStyle = rim
    if (beach & EDGE_NORTH) ctx.fillRect(px + 1, py, TILE - 2, 1)
    if (beach & EDGE_SOUTH) ctx.fillRect(px + 1, py + TILE - 1, TILE - 2, 1)
    if (beach & EDGE_WEST) ctx.fillRect(px, py + 1, 1, TILE - 2)
    if (beach & EDGE_EAST) ctx.fillRect(px + TILE - 1, py + 1, 1, TILE - 2)
  } else if (t === TILE_ID.WATER) {
    const shore = permanentWaterLandEdgeMask(tiles, y, x)
    if (shore === 0) return
    const fresh = depth && isFreshWaterAt(tiles, depth, y, x)
    // A broken second crest just offshore. Keep lakes still and share two atlas variants.
    if (depth && !fresh) {
      const offset = crestOffset(x + originX, y + originY)
      if (offset !== 0) {
        ctx.fillStyle = CREST
        if (shore & EDGE_NORTH) ctx.fillRect(px + offset, py + 2, 3, 1)
        if (shore & EDGE_SOUTH) ctx.fillRect(px + 5 - offset, py + TILE - 3, 3, 1)
        if (shore & EDGE_WEST) ctx.fillRect(px + 2, py + offset, 1, 3)
        if (shore & EDGE_EAST) ctx.fillRect(px + TILE - 3, py + 5 - offset, 1, 3)
      }
    }
    ctx.fillStyle = fresh ? FRESH_BANK_LINE : SURF
    if (shore & EDGE_NORTH) ctx.fillRect(px, py, TILE, 1)
    if (shore & EDGE_SOUTH) ctx.fillRect(px, py + TILE - 1, TILE, 1)
    if (shore & EDGE_WEST) ctx.fillRect(px, py, 1, TILE)
    if (shore & EDGE_EAST) ctx.fillRect(px + TILE - 1, py, 1, TILE)
  } else {
    const hash = landscapeHash(x + originX, y + originY)
    ctx.fillStyle = 'rgba(175,214,206,0.24)'
    ctx.fillRect(px + 1 + ((hash >>> 8) & 1), py + 2, 4, 1)
    ctx.fillStyle = 'rgba(74,101,91,0.3)'
    ctx.fillRect(px + 3, py + 5, 3, 1)
  }
}
const BANK_SHADE = `rgba(${SHADOW.rgb.join(',')},${SHADOW.alpha})`
const crestOffset = (x: number, y: number) => (landscapeHash(x, y) >>> 8) & 2
const CREST = `rgba(${OCEAN.surf.join(',')},0.48)`
const SURF = hex(OCEAN.surf)
const FRESH_BANK_LINE = hex(FRESH_WATER.edge)

/**
 * Everything `paintShoreTile` draws for this tile, as a string, or null when it draws nothing.
 * Two tiles with the same key paint the same pixels, so a sprite atlas can share one cell.
 */
export function shoreTileKey(
  tiles: ArrayLike<number>[],
  biomes: ArrayLike<number>[] | undefined,
  x: number,
  y: number,
  originX: number,
  originY: number,
  depth?: ArrayLike<number>[],
): string | null {
  const t = tiles[y]?.[x]
  if (t === undefined) return null
  if (!isWaterTile(t)) {
    const beach = permanentWaterNeighborMask(tiles, y, x)
    if (beach === 0) return null
    const [bank, rim] = shorelineColors(t, biomes?.[y]?.[x] ?? 0)
    return `B|${bank}|${rim}|${beach}`
  }
  if (t === TILE_ID.WATER) {
    const shore = permanentWaterLandEdgeMask(tiles, y, x)
    if (shore === 0) return null
    if (depth && isFreshWaterAt(tiles, depth, y, x)) return `F|${shore}`
    return `S|${shore}|${depth ? crestOffset(x + originX, y + originY) : 0}`
  }
  return `M|${(landscapeHash(x + originX, y + originY) >>> 8) & 1}`
}

/** A reed tuft on a water tile that touches grass: which side, how it leans, how far along the side. */
export interface ReedSpec {
  edge: number
  lean: number
  /** Whole pixels along the bank from the tile's corner. */
  offset: number
}

/** The reed on this water tile, or null (most water tiles have none). */
export function reedAt(
  tiles: ArrayLike<number>[],
  x: number,
  y: number,
  originX: number,
  originY: number,
): ReedSpec | null {
  const row = tiles[y]
  if (!row || row[x] !== TILE_ID.WATER) return null
  const above = tiles[y - 1]?.[x]
  const below = tiles[y + 1]?.[x]
  const left = row[x - 1]
  const right = row[x + 1]
  // Which sides touch grass, in north, south, west, east order.
  let grassMask = 0
  let grassCount = 0
  if (isGrassLand(above)) {
    grassMask |= EDGE_NORTH
    grassCount++
  }
  if (isGrassLand(below)) {
    grassMask |= EDGE_SOUTH
    grassCount++
  }
  if (isGrassLand(left)) {
    grassMask |= EDGE_WEST
    grassCount++
  }
  if (isGrassLand(right)) {
    grassMask |= EDGE_EAST
    grassCount++
  }
  if (grassCount === 0) return null
  const hash = landscapeHash(x + originX, y + originY)
  if ((hash & 0xff) > 110) return null
  const r1 = ((hash >>> 8) & 0xff) / 255
  const r2 = ((hash >>> 16) & 0xff) / 255
  // The (hash % count)-th set side, counting in the same order as above.
  let pick = hash % grassCount
  let edge: number = EDGE_NORTH
  for (const side of GRASS_EDGE_ORDER) {
    if ((grassMask & side) === 0) continue
    if (pick === 0) {
      edge = side
      break
    }
    pick--
  }
  const span = edge === EDGE_NORTH || edge === EDGE_SOUTH ? Math.max(1, TILE - 4) : Math.max(1, TILE - 6)
  return { edge, lean: Math.round((r1 - 0.5) * 2), offset: Math.round(r2 * span) }
}

/** Two thin blades of reed, painted for the tile whose top-left is (tilePx, tilePy). */
export function paintReed(ctx: CanvasRenderingContext2D, reed: ReedSpec, tilePx: number, tilePy: number) {
  const { edge, lean } = reed
  let px = tilePx + 2 + reed.offset
  let py = tilePy + TILE - 1
  if (edge === EDGE_NORTH) py = tilePy + 2
  else if (edge === EDGE_WEST) {
    px = tilePx + 1
    py = tilePy + 3 + reed.offset
  } else if (edge === EDGE_EAST) {
    px = tilePx + TILE - 1
    py = tilePy + 3 + reed.offset
  }
  ctx.strokeStyle = '#3e6b3a'
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(px, py)
  ctx.lineTo(px + lean, py - 4)
  ctx.moveTo(px + 1, py)
  ctx.lineTo(px + 1 + lean, py - 3)
  ctx.stroke()
}

export function drawNaturalDecor(
  ctx: CanvasRenderingContext2D,
  width: number,
  height: number,
  tiles: ArrayLike<number>[],
  biomes?: ArrayLike<number>[],
  originX = 0,
  originY = 0,
) {
  if (!biomes) return
  ctx.save()
  for (let y = 1; y < height - 1; y++) {
    const tRow = tiles[y]
    const bRow = biomes[y]
    if (!tRow || !bRow) continue
    for (let x = 1; x < width - 1; x++) {
      const t = tRow[x]
      paintDecorTile(ctx, t, bRow[x] ?? 0, x + originX, y + originY, x * TILE, y * TILE)
    }
  }

  // Crisp land/water transitions, then reeds where water meets grass.
  for (let y = 0; y < height; y++) {
    if (!tiles[y]) continue
    for (let x = 0; x < width; x++) {
      paintShoreTile(ctx, tiles, biomes, x, y, originX, originY, x * TILE, y * TILE)
    }
  }
  for (let y = 1; y < height - 1; y++) {
    if (!tiles[y]) continue
    for (let x = 1; x < width - 1; x++) {
      const reed = reedAt(tiles, x, y, originX, originY)
      if (reed) paintReed(ctx, reed, x * TILE, y * TILE)
    }
  }
  ctx.restore()
}

export function drawClouds(
  ctx: CanvasRenderingContext2D,
  W: number,
  H: number,
  weather: WorldState['weather'],
  t: number,
  view: CloudView | null = null,
  dither = true,
) {
  if (!weather || weather.kind === 'clear') return
  const isStorm = weather.kind === 'storm'
  const count = isStorm ? 9 : 5
  // The shade of a cloud is the map's one shadow colour, light enough that the ground and everything on it
  // stays readable under it: a cool navy at up to 0.6 turned storm clouds into dark holes in the map.
  const baseAlpha = weather.intensity * (isStorm ? 0.22 : 0.14)
  const color = SHADOW.rgb.join(',')

  ctx.save()
  for (let i = 0; i < count; i++) {
    const seed = (i + 1) * 137
    const baseX = (((seed * 73) % 1000) / 1000) * W
    const baseY = isStorm
      ? ((((seed * 41) % 750) / 750) * 0.75 + 0.1) * H
      : ((((seed * 41) % 600) / 600) * 0.6 + 0.05) * H
    const speed = 0.014 + (i % 5) * 0.006
    const cx = ((baseX + t * speed) % (W + 360)) - 180
    const cy = baseY

    const cloudW = W * (0.09 + (i % 4) * 0.055)
    const cloudH = cloudW * (0.28 + (i % 3) * 0.07)
    const alpha = baseAlpha * (0.75 + (0.25 * ((i * 13 + 7) % 10)) / 10)

    drawCloudShape(ctx, cx, cy, cloudW, cloudH, alpha, color, i * 7 + 3, view, dither)
  }
  ctx.restore()
}
