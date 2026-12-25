import * as THREE from 'three'
import type { SpriteLayer } from 'xipjs'
import { SPRITE_FLIP_X, SPRITE_HIDDEN, SPRITE_UNTEXTURED } from 'xipjs'
import type { WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { TILE_ID, isWaterTile } from '../../model/terrain-ids'
import { paintTerritoryBorders } from '../cf/overlays/paint-ground'
import { useUIStore } from '../../../state/store'
import { mountainHeights } from '../mountains'
import { coneHeight, conesOf, type Cone } from './volcano'
import { SCATTER } from './sprouts'
import { exposedLayer, voxelTerrain, REGION_H, REGION_W } from './bridge'

/** The map's ground layers, bottom to top: everything that lies on the land rather than standing on it. */
const FLAT_LAYERS = [
  'fringe',
  'chart',
  'decor',
  'roads',
  'shore',
  'waterPlants',
  'mountains',
  'cattails',
  'accents',
  'patches',
  'structure',
  'landuse',
  'yards',
]

/** Kind of a low step in the grass: turf in the same light as the top, or the plain shows dark slits. */
const SOFT_STEP = 3

export interface Region {
  c0: number
  r0: number
  c1: number
  r1: number
}

export function cellSource(layer: SpriteLayer, i: number) {
  const atlas = layer.atlases[layer.atlas[i]]
  if (!atlas) return null
  const canvas = (layer.pixelSource?.(atlas) ?? undefined) as HTMLCanvasElement | undefined
  if (!canvas || !canvas.width) return null
  const fw = atlas.frameWidth ?? canvas.width
  const fh = atlas.frameHeight ?? canvas.height
  const cols = atlas.frameColumns ?? Math.floor(canvas.width / fw)
  const f = layer.frame[i]
  return { canvas, sx: (f % cols) * fw, sy: Math.floor(f / cols) * fh, fw, fh }
}

export class Ground {
  readonly canvas = document.createElement('canvas')
  readonly texture: THREE.CanvasTexture
  readonly geometry = new THREE.BufferGeometry()
  region: Region = { c0: -1, r0: 0, c1: 0, r1: 0 }
  /** Room for this many tiles; the land in it may be less on a small world. */
  private gw = REGION_W
  private gh = REGION_H
  heights = new Float32Array(REGION_W * REGION_H)
  revision = 0
  /** The volcanoes standing in the region. */
  cones: Cone[] = []
  private readonly ctx: CanvasRenderingContext2D
  private tilesetData: { image: unknown; data: ImageData } | null = null
  private territory: unknown = null
  /** The small things on the land stand as solids: their marks are left out of the picture. */
  bare = false
  private paintKey = ''
  private meshKey = ''
  private mountain: { tiles: unknown; h: Uint8Array } | null = null

  constructor() {
    this.canvas.width = REGION_W * TILE
    this.canvas.height = REGION_H * TILE
    this.ctx = this.canvas.getContext('2d', { alpha: false })!
    this.texture = new THREE.CanvasTexture(this.canvas)
    this.texture.magFilter = THREE.NearestFilter
    this.texture.minFilter = THREE.LinearMipmapLinearFilter
    this.texture.anisotropy = 8
    this.texture.flipY = false
  }

  /** Voxels above the plain at a map point, softened across steps so walkers do not jump. */
  heightAt(x: number, y: number, soft = false): number {
    if (soft)
      return (
        (this.heightAt(x - 3, y) +
          this.heightAt(x + 3, y) +
          this.heightAt(x, y - 3) +
          this.heightAt(x, y + 2)) /
        4
      )
    const c = Math.floor(x / TILE) - this.region.c0
    const r = Math.floor(y / TILE) - this.region.r0
    if (c < 0 || r < 0 || c >= this.gw || r >= this.gh) return 0
    let h = this.heights[r * this.gw + c]
    // On a volcano: people, trees and smoke stand on its flank.
    for (const v of this.cones)
      if (Math.abs(x - v.x) < v.base && Math.abs(y - v.z) < v.base)
        h = Math.max(h, this.levelAt(v.x, v.z) + coneHeight(v, Math.hypot(x - v.x, y - v.z)))
    return h
  }

  /** The plain ground at a map point, whatever stands on it. */
  levelAt(x: number, y: number): number {
    const c = Math.floor(x / TILE) - this.region.c0
    const r = Math.floor(y / TILE) - this.region.r0
    // A volcano's middle may lie just outside the region.
    return this.heights[
      Math.max(0, Math.min(this.gh - 1, r)) * this.gw + Math.max(0, Math.min(this.gw - 1, c))
    ]
  }

  /** Makes room for a bigger or smaller screen's worth of land; true when that changed. */
  private fit(size: { w: number; h: number }): boolean {
    if (size.w === this.gw && size.h === this.gh) return false
    this.gw = size.w
    this.gh = size.h
    this.canvas.width = size.w * TILE
    this.canvas.height = size.h * TILE
    this.heights = new Float32Array(size.w * size.h)
    this.texture.dispose()
    return true
  }

  update(world: WorldState, region: Region, size: { w: number; h: number }): boolean {
    let key = `${region.c0},${region.r0},${size.w},${size.h}`
    const moved = this.fit(size) || this.region.c0 !== region.c0 || this.region.r0 !== region.r0
    for (const n of FLAT_LAYERS) key += `|${exposedLayer(n)?.layer.version ?? '-'}`
    key += `|${voxelTerrain.current?.revision}`
    const ui = useUIStore.getState()
    key += `|${ui.focus}|${ui.viewFlags.territory ? 1 : 0}`
    const cones = conesOf(world, region)
    const coneKey = cones.map((v) => `${v.id}${v.erupting}`).join(' ')
    key += `|${coneKey}|${this.bare}`
    if (key === this.paintKey && this.territory === world.territory) return false
    this.territory = world.territory
    this.paintKey = key
    this.region = region
    this.cones = cones
    this.paint(world)
    const hits = exposedLayer('hits')?.layer
    const meshKey = `${region.c0},${region.r0}|${voxelTerrain.current?.revision}|${hits?.count}|${world.buildings?.length}|${coneKey}`
    if (moved || meshKey !== this.meshKey) {
      this.meshKey = meshKey
      this.cones = cones
      this.level(world)
      this.mesh(world)
      this.revision++
    }
    return true
  }

  private paint(world: WorldState) {
    const t = voxelTerrain.current
    if (!t) return
    const { c0, r0, c1, r1 } = this.region
    const img = t.tileset.image as HTMLCanvasElement
    if (this.tilesetData?.image !== img) {
      const c = document.createElement('canvas')
      c.width = img.width
      c.height = img.height
      const cx = c.getContext('2d')!
      cx.drawImage(img, 0, 0)
      this.tilesetData = { image: img, data: cx.getImageData(0, 0, img.width, img.height) }
    }
    const ts = this.tilesetData.data
    const cols = t.tileset.columns ?? Math.floor(ts.width / TILE)
    const W = this.canvas.width
    const out = this.ctx.createImageData(W, this.canvas.height)
    const px = new Uint32Array(out.data.buffer)
    const tints = t.tints
    for (let r = r0; r < r1; r++)
      for (let c = c0; c < c1; c++) {
        const i = r * t.width + c
        const id = t.tiles[i]
        if (!id) continue
        // Any pattern of the kind will do: the map picks one per cell, and they differ by a tone or two.
        const slot = id - 1 + ((((c * 73856093) ^ (r * 19349663)) >>> 0) % 32)
        const sx = (slot % cols) * TILE
        const sy = Math.floor(slot / cols) * TILE
        const tr = tints ? tints[i * 4] : 255
        const tg = tints ? tints[i * 4 + 1] : 255
        const tb = tints ? tints[i * 4 + 2] : 255
        for (let y = 0; y < TILE; y++) {
          let o = ((sy + y) * ts.width + sx) * 4
          let d = ((r - r0) * TILE + y) * W + (c - c0) * TILE
          for (let x = 0; x < TILE; x++, o += 4, d++)
            px[d] =
              0xff000000 |
              (((ts.data[o + 2] * tb) / 255) << 16) |
              (((ts.data[o + 1] * tg) / 255) << 8) |
              ((ts.data[o] * tr) / 255)
        }
      }
    this.ctx.putImageData(out, 0, 0)
    const ctx = this.ctx
    ctx.imageSmoothingEnabled = false
    ctx.save()
    ctx.translate(-c0 * TILE, -r0 * TILE)
    for (const name of FLAT_LAYERS) {
      const layer = exposedLayer(name)?.layer
      if (!layer?.visible || (this.bare && (SCATTER as readonly string[]).includes(name))) continue
      this.drawLayer(ctx, layer, this.bare && name === 'mountains')
    }
    const ui = useUIStore.getState()
    if (ui.viewFlags.territory) {
      ctx.translate((world.grid.origin_x ?? 0) * TILE, (world.grid.origin_y ?? 0) * TILE)
      paintTerritoryBorders(ctx, world, ui.focus)
    }
    ctx.restore()
    this.texture.needsUpdate = true
  }

  /** `clear` leaves out the rock a volcano stands on: its black outline would show round the cone. */
  drawLayer(ctx: CanvasRenderingContext2D, layer: SpriteLayer, clear = false) {
    const { c0, r0, c1, r1 } = this.region
    for (let i = 0; i < layer.count; i++) {
      const f = layer.flags[i]
      if (f & SPRITE_HIDDEN) continue
      const w = layer.w[i]
      const h = layer.h[i]
      const x = layer.x[i] - w / 2
      const y = layer.y[i] - h / 2
      if (x > c1 * TILE || y > r1 * TILE || x + w < c0 * TILE || y + h < r0 * TILE) continue
      if (clear && this.cones.some((v) => Math.hypot(v.x - layer.x[i], v.z - layer.y[i]) < v.base + TILE * 3))
        continue
      const c = layer.color[i]
      ctx.globalAlpha = (c & 255) / 255
      if (f & SPRITE_UNTEXTURED) {
        ctx.fillStyle = `rgb(${c >>> 24},${(c >>> 16) & 255},${(c >>> 8) & 255})`
        ctx.fillRect(x, y, w, h)
        continue
      }
      const s = cellSource(layer, i)
      if (!s) continue
      if (f & SPRITE_FLIP_X) {
        ctx.save()
        ctx.translate(x + w, y)
        ctx.scale(-1, 1)
        ctx.drawImage(s.canvas, s.sx, s.sy, s.fw, s.fh, 0, 0, w, h)
        ctx.restore()
      } else ctx.drawImage(s.canvas, s.sx, s.sy, s.fw, s.fh, x, y, w, h)
    }
    ctx.globalAlpha = 1
  }

  /**
   * How high each tile stands. Mountains use the map's own relief; the lowland rolls gently, down to the shore.
   * (The simulation has a real elevation per tile, but it is not sent to the client yet.)
   */
  private level(world: WorldState) {
    const { tiles, width, height } = world.grid
    if (this.mountain?.tiles !== tiles) this.mountain = { tiles, h: mountainHeights(tiles, width, height) }
    const m = this.mountain.h
    const { c0, r0 } = this.region
    const H = this.heights
    // A crater or a few loose rocks is rubble on the ground, not a mountain of its own.
    const rock = (i: number) => m[(((i / this.gw) | 0) + r0) * width + (i % this.gw) + c0] > 0
    const patch = new Uint8Array(this.gw * this.gh)
    const todo: number[] = []
    for (let start = 0; start < patch.length; start++) {
      if (patch[start] || !rock(start)) continue
      todo.length = 0
      todo.push(start)
      patch[start] = 1
      let edge = false
      for (let k = 0; k < todo.length; k++) {
        const i = todo[k]
        const c = i % this.gw
        const r = (i / this.gw) | 0
        edge ||= c === 0 || r === 0 || c === this.gw - 1 || r === this.gh - 1
        for (const [n, ok] of [
          [i - 1, c > 0],
          [i + 1, c < this.gw - 1],
          [i - this.gw, r > 0],
          [i + this.gw, r < this.gh - 1],
        ] as const)
          if (ok && !patch[n] && rock(n)) {
            patch[n] = 1
            todo.push(n)
          }
      }
      if (!edge && todo.length < 45) for (const i of todo) patch[i] = 2
    }
    const shore = new Uint8Array(this.gw * this.gh).fill(9)
    const wet = (c: number, r: number) => isWaterTile(tiles[r]?.[c]) || tiles[r]?.[c] === TILE_ID.ICE
    for (let pass = 0; pass < 2; pass++)
      for (let k = 0; k < H.length; k++) {
        const i = pass ? H.length - 1 - k : k
        const c = i % this.gw
        const r = (i - c) / this.gw
        if (wet(c + c0, r + r0)) shore[i] = 0
        else {
          const s = pass ? 1 : -1
          const a = c + s >= 0 && c + s < this.gw ? shore[i + s] : 9
          const b = r + s >= 0 && r + s < this.gh ? shore[i + s * this.gw] : 9
          shore[i] = Math.min(shore[i], a + 1, b + 1)
        }
      }
    for (let r = 0; r < this.gh; r++)
      for (let c = 0; c < this.gw; c++) {
        const i = r * this.gw + c
        const x = c + c0
        const y = r + r0
        const d = shore[i]
        if (d === 0) {
          H[i] = tiles[y]?.[x] === TILE_ID.ICE ? -1 : -3
          continue
        }
        const n =
          Math.sin(x * 0.11 + Math.sin(y * 0.07) * 2) + Math.sin(y * 0.13 + 1.7 + Math.sin(x * 0.05) * 2)
        let v = Math.max(0, Math.min(3, Math.floor(n * 1.1 + 1.6), Math.floor((d - 1) / 2)))
        const mh = m[y * width + x]
        if (mh > 0 && patch[i] === 2) v += (Math.imul(x, 7919) ^ Math.imul(y, 104729)) & 1
        else if (mh > 0) {
          // Steep and broken: nobody walks on rock in the simulation, so it must not look like a terrace.
          const crag = Math.sin(x * 0.9 + y * 0.35) + Math.sin(y * 0.8 - x * 0.45 + 2)
          v += 7 + Math.min(mh, 7) * 9 + Math.max(0, mh - 7) * 5
          v += Math.round(crag * Math.min(7, mh * 2.5)) + ((Math.imul(x, 7919) ^ Math.imul(y, 104729)) & 3)
        }
        H[i] = v
      }
    // A volcano is its own mountain: the land under it is level, whatever rock the map shows there.
    for (const v of this.cones) {
      const near = Math.ceil(v.base / TILE)
      const vc = Math.floor(v.x / TILE) - c0
      const vr = Math.floor(v.z / TILE) - r0
      for (let r = Math.max(0, vr - near); r <= Math.min(this.gh - 1, vr + near); r++)
        for (let c = Math.max(0, vc - near); c <= Math.min(this.gw - 1, vc + near); c++)
          if (shore[r * this.gw + c] && Math.hypot(c - vc, r - vr) * TILE < v.base + TILE)
            H[r * this.gw + c] = 0
    }
    // A building stands level: its plot takes the height of the ground at its door.
    const hits = exposedLayer('hits')?.layer
    if (hits)
      for (let i = 0; i < hits.count; i++) {
        const c = Math.round(hits.x[i] / TILE) - c0
        const r = Math.round(hits.y[i] / TILE) - r0
        const fw = Math.round(hits.w[i] / TILE)
        const fh = Math.round(hits.h[i] / TILE)
        if (c < 0 || r < 0 || c + fw > this.gw || r + fh > this.gh) continue
        const door = H[(r + fh - 1) * this.gw + c + (fw >> 1)]
        for (let y = r; y < r + fh; y++)
          for (let x = c; x < c + fw; x++) if (shore[y * this.gw + x]) H[y * this.gw + x] = door
      }
  }

  private mesh(world: WorldState) {
    const { c0, r0, c1, r1 } = this.region
    const { tiles } = world.grid
    const H = this.heights
    const pos: number[] = []
    const nor: number[] = []
    const uv: number[] = []
    const side: number[] = []
    const idx: number[] = []
    const TW = this.gw * TILE
    const TH = this.gh * TILE
    const quad = (p: number[], n: number[], t: number[], top: number, kind: number) => {
      const b = pos.length / 3
      for (let k = 0; k < 4; k++) {
        pos.push(p[k * 3], p[k * 3 + 1], p[k * 3 + 2])
        nor.push(n[0], n[1], n[2])
        uv.push(t[k * 2] / TW, t[k * 2 + 1] / TH)
        side.push(top, kind)
      }
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3)
    }
    const T = TILE
    const cols = c1 - c0
    const rows = r1 - r0
    const h = (lc: number, lr: number) => H[lr * this.gw + lc]
    const kinds = new Uint8Array(cols * rows)
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < cols; c++) {
        const t = tiles[r + r0]?.[c + c0]
        kinds[r * cols + c] = isWaterTile(t)
          ? 2
          : t === TILE_ID.ROCK || t === TILE_ID.SNOW || t === TILE_ID.SAND
            ? 1
            : 0
      }
    /** Rock sides take the middle of the tile: its rim is the flat map's black outline. */
    const step = (kind: number, top: number, low: number) =>
      kind === 0 && low >= 0 && top - low <= 2 ? SOFT_STEP : kind
    const rim = (kind: number) => (kind === 1 ? T / 2 : 0.5)
    // Tops: the largest rectangles of one height and kind.
    const done = new Uint8Array(cols * rows)
    for (let r = 0; r < rows; r++)
      for (let c = 0; c < cols; c++) {
        if (done[r * cols + c]) continue
        const top = h(c, r)
        const kind = kinds[r * cols + c]
        const same = (a: number, b: number) =>
          !done[b * cols + a] && h(a, b) === top && kinds[b * cols + a] === kind
        let w = 1
        while (c + w < cols && same(c + w, r)) w++
        let d = 1
        grow: for (; r + d < rows; d++) for (let a = 0; a < w; a++) if (!same(c + a, r + d)) break grow
        for (let b = 0; b < d; b++) done.fill(1, (r + b) * cols + c, (r + b) * cols + c + w)
        const x = (c + c0) * T
        const z = (r + r0) * T
        const u = c * T
        const v = r * T
        const X = w * T
        const Z = d * T
        quad(
          [x, top, z, x, top, z + Z, x + X, top, z + Z, x + X, top, z],
          [0, 1, 0],
          [u, v, u, v + Z, u + X, v + Z, u + X, v],
          top,
          kind,
        )
      }
    // Sides: runs along a step of one height.
    for (const s of [1, -1]) {
      for (let r = 0; r < rows; r++) {
        if (r + s < 0 || r + s >= rows) continue
        for (let c = 0; c < cols;) {
          const top = h(c, r)
          const low = h(c, r + s)
          const kind = kinds[r * cols + c]
          let w = 1
          while (
            c + w < cols &&
            h(c + w, r) === top &&
            h(c + w, r + s) === low &&
            kinds[r * cols + c + w] === kind
          )
            w++
          if (low < top) {
            const x = (c + c0) * T
            const X = x + w * T
            const z = (r + r0 + (s > 0 ? 1 : 0)) * T
            const u = c * T
            const U = u + w * T
            const v = s > 0 ? (r + 1) * T - rim(kind) : r * T + rim(kind)
            if (s > 0)
              quad(
                [x, top, z, x, low, z, X, low, z, X, top, z],
                [0, 0, 1],
                [u, v, u, v, U, v, U, v],
                top,
                step(kind, top, low),
              )
            else
              quad(
                [X, top, z, X, low, z, x, low, z, x, top, z],
                [0, 0, -1],
                [U, v, U, v, u, v, u, v],
                top,
                step(kind, top, low),
              )
          }
          c += w
        }
      }
      for (let c = 0; c < cols; c++) {
        if (c + s < 0 || c + s >= cols) continue
        for (let r = 0; r < rows;) {
          const top = h(c, r)
          const low = h(c + s, r)
          const kind = kinds[r * cols + c]
          let d = 1
          while (
            r + d < rows &&
            h(c, r + d) === top &&
            h(c + s, r + d) === low &&
            kinds[(r + d) * cols + c] === kind
          )
            d++
          if (low < top) {
            const x = (c + c0 + (s > 0 ? 1 : 0)) * T
            const z = (r + r0) * T
            const Z = z + d * T
            const v = r * T
            const V = v + d * T
            const u = s > 0 ? (c + 1) * T - rim(kind) : c * T + rim(kind)
            if (s > 0)
              quad(
                [x, top, Z, x, low, Z, x, low, z, x, top, z],
                [1, 0, 0],
                [u, V, u, V, u, v, u, v],
                top,
                step(kind, top, low),
              )
            else
              quad(
                [x, top, z, x, low, z, x, low, Z, x, top, Z],
                [-1, 0, 0],
                [u, v, u, v, u, V, u, V],
                top,
                step(kind, top, low),
              )
          }
          r += d
        }
      }
    }
    const g = this.geometry
    g.dispose()
    g.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
    g.setAttribute('normal', new THREE.Float32BufferAttribute(nor, 3))
    g.setAttribute('uv', new THREE.Float32BufferAttribute(uv, 2))
    g.setAttribute('aSide', new THREE.Float32BufferAttribute(side, 2))
    g.setIndex(idx)
  }
}
