import * as THREE from 'three'
import { SPRITE_FLIP_X, SPRITE_HIDDEN, SPRITE_UNTEXTURED, type SpriteLayer } from 'xipjs'
import type { WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { exposedLayer } from './bridge'
import { cellSource, type Ground } from './ground'

/** A block of a small thing: left edge, height off the ground, foot row, width, tall, deep, colour. */
export type Bit = [x: number, up: number, foot: number, w: number, h: number, d: number, colour: number]

/** The small things scattered on the land. Their flat marks leave the ground picture once these stand. */
export const SCATTER = ['decor', 'patches', 'cattails'] as const

/** Deepest a small thing gets, in voxels. */
const DEEP = 5

/** Redder than green: a petal rather than a leaf. */
const isPetal = (c: number) => ((c >> 16) & 255) > ((c >> 8) & 255) + 8

/**
 * What a cell of scattered detail holds, stood up: every separate mark (a flower, a stone, a mushroom) rises
 * from its own lowest row, and each of its rows is as deep as it is wide, so a cap is round and a stem thin.
 */
export function standBits(px: Int32Array, w: number, h: number, least = 1): Bit[] {
  const out: Bit[] = []
  const seen = new Uint8Array(w * h)
  for (let start = 0; start < px.length; start++) {
    if (!px[start] || seen[start]) continue
    const mark = [start]
    seen[start] = 1
    let foot = 0
    let top = h
    for (let k = 0; k < mark.length; k++) {
      const x = mark[k] % w
      const y = (mark[k] / w) | 0
      foot = Math.max(foot, y)
      top = Math.min(top, y)
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nx = x + dx
          const ny = y + dy
          const n = ny * w + nx
          if (nx < 0 || ny < 0 || nx >= w || ny >= h || seen[n] || !px[n]) continue
          seen[n] = 1
          mark.push(n)
        }
    }
    if (foot - top + 1 < least) continue
    const mine = new Set(mark)
    const tiny = foot - top < 3
    for (let y = foot; y >= top; y--)
      for (let x = 0; x < w; x++) {
        if (!mine.has(y * w + x)) continue
        let end = x
        while (end + 1 < w && mine.has(y * w + end + 1)) end++
        const deep = Math.min(tiny && end - x < 3 ? 2 : DEEP, end - x + 1)
        while (x <= end) {
          const c = px[y * w + x]
          const from = x
          while (x <= end && px[y * w + x] === c) x++
          // The same run a row below grows taller instead.
          // A blossom sits on top of its leaves.
          const up = foot - y + (tiny && end - from < 3 && isPetal(c) ? 1 : 0)
          const below = out.find(
            (b) => b[0] === from && b[3] === x - from && b[5] === deep && b[6] === c && b[1] + b[4] === up,
          )
          if (below && below[2] === foot) below[4]++
          else out.push([from, up, foot, x - from, 1, deep, c])
        }
      }
  }
  return out
}

const near = (c: number, r: number, g: number, b: number) =>
  Math.abs(((c >> 16) & 255) - r) + Math.abs(((c >> 8) & 255) - g) + Math.abs((c & 255) - b) < 26
/** The tilled earth, banks, paddy water and snow of a field: what the crop stands on. */
const SOIL = [
  [0x8a, 0x64, 0x40],
  [0x6e, 0x4e, 0x30],
  [0x4e, 0x36, 0x22],
  [0x9a, 0x74, 0x48],
  [0x7d, 0x5a, 0x38],
  [0x5e, 0x41, 0x28],
  [0x3a, 0x2a, 0x1c],
  [0x7d, 0xa3, 0x9a],
  [0x60, 0x8d, 0x84],
  [0x4d, 0x76, 0x6f],
  [0xe6, 0xea, 0xe0],
] as const

/** The crop of a field tile: each stalk rises from its furrow, twice as tall as the map has room to draw it. */
export function cropBits(px: Int32Array, w: number, h: number): Bit[] {
  const crop = (x: number, y: number) => {
    const c = px[y * w + x]
    return c !== 0 && !SOIL.some(([r, g, b]) => near(c, r, g, b))
  }
  const out: Bit[] = []
  for (let x = 0; x < w; x++)
    for (let y = h - 1; y >= 0; y--) {
      if (!crop(x, y)) continue
      const foot = y
      for (; y >= 0 && crop(x, y); y--) {
        const last = out[out.length - 1]
        const c = px[y * w + x]
        if (last && last[0] === x && last[2] === foot && last[6] === c) last[4] += 2
        else out.push([x, (foot - y) * 2, foot, 1, 2, 2, c])
      }
    }
  return out
}

const BOX = new THREE.BoxGeometry(1, 1, 1).translate(0.5, 0.5, 0)
const BOX_AT = BOX.getAttribute('position').array
const BOX_NORMAL = BOX.getAttribute('normal').array
// Nobody sees the underside: its two triangles are left out.
const BOX_INDEX = [...BOX.getIndex()!.array].filter((v) => BOX_NORMAL[v * 3 + 1] > -0.5)

/** Everything small that grows or lies about on the land, as one mesh, rebuilt when the land in view changes. */
export class Sprouts {
  readonly mesh: THREE.InstancedMesh
  private key = ''
  private epochs = ''
  private readonly cells = new Map<string, Bit[]>()

  constructor(material: THREE.Material, depth: THREE.Material) {
    this.mesh = new THREE.InstancedMesh(new THREE.BufferGeometry(), material, 1)
    this.mesh.setMatrixAt(0, new THREE.Matrix4())
    this.mesh.customDepthMaterial = depth
    this.mesh.castShadow = this.mesh.receiveShadow = true
    this.mesh.frustumCulled = false
    this.mesh.visible = false
  }

  /** `on` is false on weak devices and out at the switch: there they stay part of the ground picture. */
  update(world: WorldState, ground: Ground, on: boolean) {
    this.mesh.visible = on
    if (!on) return
    let epochs = ''
    let key = `${ground.revision}|${ground.region.c0},${ground.region.r0}`
    for (const n of [...SCATTER, 'structure', 'landuse']) {
      const e = exposedLayer(n)
      key += `|${e?.layer.version ?? '-'}`
      epochs += `|${e?.epoch() ?? '-'}`
    }
    key += epochs
    if (key === this.key) return
    this.key = key
    // An atlas that filled up starts over: its cells may hold other pictures now.
    if (epochs !== this.epochs) this.cells.clear()
    this.epochs = epochs
    this.build(world, ground)
  }

  private build(world: WorldState, ground: Ground) {
    const { c0, r0, c1, r1 } = ground.region
    const placed: { bits: readonly Bit[]; x: number; y: number; level: number }[] = []
    // What a building stands on or a road covers is not to be seen on the map either.
    const covered = new Set<number>()
    const hits = exposedLayer('hits')?.layer
    if (hits)
      for (let i = 0; i < hits.count; i++)
        for (let r = Math.round(hits.y[i] / TILE); r < Math.round((hits.y[i] + hits.h[i]) / TILE); r++)
          for (let c = Math.round(hits.x[i] / TILE); c < Math.round((hits.x[i] + hits.w[i]) / TILE); c++)
            covered.add(r * 65536 + c)
    let blocks = 0
    const put = (bits: readonly Bit[], x: number, y: number, footX: number, footY: number) => {
      const c = Math.floor(footX / TILE)
      const r = Math.floor(footY / TILE)
      if (!bits.length || c < c0 || c >= c1 || r < r0 || r >= r1 || covered.has(r * 65536 + c)) return
      if (world.grid.roads?.[r]?.[c]) return
      placed.push({ bits, x, y, level: ground.heightAt(footX, footY) })
      blocks += bits.length
    }
    for (const name of [...SCATTER, 'structure', 'landuse']) {
      const layer = exposedLayer(name)?.layer
      if (!layer?.visible) continue
      for (let i = 0; i < layer.count; i++) {
        const f = layer.flags[i]
        const w = layer.w[i]
        const h = layer.h[i]
        if (f & SPRITE_HIDDEN) continue
        const x = layer.x[i] - w / 2
        const y = layer.y[i] - h / 2
        if (x > c1 * TILE || y > r1 * TILE || x + w < c0 * TILE || y + h < r0 * TILE) continue
        if (f & SPRITE_UNTEXTURED) {
          // A reed or its seed head: it stands on the last row of its tile.
          if (name !== 'cattails' || h < 2) continue
          const foot = Math.floor((y + h - 0.01) / TILE) * TILE + TILE - 1
          // Slimmer than drawn, and not all in one line, or a clump closes into a wall.
          const back = -((Math.floor(x) * 5) % 4)
          const thick = h > 4 ? 0.7 : 1.3
          put(
            [[(1 - thick) / 2, foot - y - h, back, thick, h, thick, layer.color[i] >>> 8]],
            x,
            foot,
            x + 0.5,
            foot,
          )
        } else {
          const bits = this.cell(name, layer, i)
          if (bits.length) put(bits, x, y, x + bits[0][0] + 0.5, y + bits[0][2])
        }
      }
    }
    const pos = new Float32Array(blocks * 72)
    const nor = new Int8Array(blocks * 96)
    const col = new Uint8Array(blocks * 96)
    const lift = new Float32Array(blocks * 24)
    const idx = new Uint32Array(blocks * BOX_INDEX.length)
    let v = 0
    let q = 0
    for (const { bits, x, y, level } of placed)
      for (const [bx, up, foot, w, h, d, c] of bits) {
        for (const k of BOX_INDEX) idx[q++] = v + k
        for (let k = 0; k < 24; k++, v++) {
          pos[v * 3] = x + bx + BOX_AT[k * 3] * w
          pos[v * 3 + 1] = up + BOX_AT[k * 3 + 1] * h
          pos[v * 3 + 2] = y + foot + 0.5 + BOX_AT[k * 3 + 2] * d
          nor[v * 4] = BOX_NORMAL[k * 3] * 127
          nor[v * 4 + 1] = BOX_NORMAL[k * 3 + 1] * 127
          nor[v * 4 + 2] = BOX_NORMAL[k * 3 + 2] * 127
          col[v * 4] = c >> 16
          col[v * 4 + 1] = c >> 8
          col[v * 4 + 2] = c
          lift[v] = level
        }
      }
    const g = new THREE.BufferGeometry()
    const colour = new THREE.BufferAttribute(col, 4, true)
    g.setAttribute('position', new THREE.BufferAttribute(pos, 3))
    g.setAttribute('normal', new THREE.BufferAttribute(nor, 4, true))
    g.setAttribute('aCol', colour)
    g.setAttribute('aCol2', colour)
    g.setAttribute('aGround', new THREE.BufferAttribute(lift, 1))
    g.setIndex(new THREE.BufferAttribute(idx, 1))
    this.mesh.geometry.dispose()
    this.mesh.geometry = g
  }

  private cell(name: string, layer: SpriteLayer, i: number): Bit[] {
    const flip = (layer.flags[i] & SPRITE_FLIP_X) !== 0
    const id = `${name}|${layer.atlas[i]}|${layer.frame[i]}|${flip}`
    const hit = this.cells.get(id)
    if (hit) return hit
    const s = cellSource(layer, i)
    const ctx = s?.canvas.getContext('2d') as CanvasRenderingContext2D | null | undefined
    if (!s || !ctx) return []
    const { data } = ctx.getImageData(s.sx, s.sy, s.fw, s.fh)
    const px = new Int32Array(s.fw * s.fh)
    for (let y = 0; y < s.fh; y++)
      for (let x = 0; x < s.fw; x++) {
        const o = (y * s.fw + (flip ? s.fw - 1 - x : x)) * 4
        if (data[o + 3] >= 200)
          px[y * s.fw + x] = 0x1000000 | (data[o] << 16) | (data[o + 1] << 8) | data[o + 2]
      }
    // Bare patches of earth are flat; the mounds among them are not.
    const bits =
      name === 'landuse' ? cropBits(px, s.fw, s.fh) : standBits(px, s.fw, s.fh, name === 'structure' ? 5 : 1)
    this.cells.set(id, bits)
    return bits
  }

  dispose() {
    this.mesh.geometry.dispose()
    this.mesh.dispose()
  }
}
