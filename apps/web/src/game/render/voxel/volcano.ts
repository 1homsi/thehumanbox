import * as THREE from 'three'
import type { WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { TILE_ID } from '../../model/terrain-ids'
import { coneErupting, coneGeometry, findVents, type VolcanoCone } from '../cf/overlays/eruption'
import type { Region } from './ground'
import { uniforms } from './materials'
import { faceCorners, meshVoxels } from './mesher'
import type { VoxelModel } from './models'

/** A cone as the 3D view needs it: its middle on the map, and its shape in voxels. */
export interface Cone {
  id: string
  x: number
  z: number
  /** Map row of its foot on the flat picture. */
  foot: number
  top: number
  base: number
  tall: number
  erupting: boolean
}

/** How the flanks flare, the same curve the flat map draws: steep at the crater, easing into the plain. */
const FLARE = 1.7

export function conesOf(world: WorldState, region: Region): Cone[] {
  const ox = world.grid.origin_x ?? 0
  const oy = world.grid.origin_y ?? 0
  const view = { ...region, ox, oy }
  const out: Cone[] = []
  for (const v of (world.volcanoes ?? []) as VolcanoCone[]) {
    const [x, y, r] = v
    if (x - ox + r < region.c0 || x - ox - r > region.c1 || y - oy + r < region.r0 || y - oy - r > region.r1)
      continue
    const g = coneGeometry(v, view)
    out.push({
      id: `${x},${y},${r}`,
      x: g.mx,
      z: g.row * TILE + TILE / 2,
      foot: g.baseY,
      top: g.topHalf,
      base: g.baseHalf,
      tall: g.baseY - g.peakY,
      erupting: coneErupting(v, world.grid.tiles, view),
    })
  }
  return out
}

/** How high a cone's flank is `d` map pixels from its middle. */
export function coneHeight(c: Pick<Cone, 'top' | 'base' | 'tall'>, d: number): number {
  if (d >= c.base) return 0
  if (d <= c.top) return c.tall
  return c.tall * (1 - ((d - c.top) / (c.base - c.top)) ** (1 / FLARE))
}

const ROCK = [0x6b5e56, 0x5c5049, 0x4e433d, 0x433934]
const ASH = [0x8d847c, 0x7d746c]
const PIT = 0x2e2522
const LAVA = 0xe2572c
const HOT = 0xffb84a
const hash = (a: number, b: number, c = 0) => {
  const n = Math.sin(a * 127.1 + b * 311.7 + c * 74.7) * 43758.5453
  return n - Math.floor(n)
}

/**
 * A volcano in voxels: rough basalt with ash round the rim, a crater sunk into the top, and, while it erupts,
 * lava in the crater and in streams down every side. `unit` is the size of a voxel in map pixels.
 */
export function buildCone(c: Pick<Cone, 'top' | 'base' | 'tall' | 'erupting'>, seed: number, unit = 2) {
  const R = Math.ceil(c.base / unit) + 1
  const H = Math.max(2, Math.round(c.tall / unit))
  const D = R * 2 + 1
  const pit = Math.max(1, Math.min(3, Math.round(H * 0.14)))
  const inner = c.top - unit
  const solid = new Uint8Array(D * D * H)
  const at = (x: number, y: number, z: number) => (y * D + z) * D + x
  for (let z = 0; z < D; z++)
    for (let x = 0; x < D; x++) {
      const dx = (x - R) * unit
      const dz = (z - R) * unit
      const d = Math.hypot(dx, dz)
      const turn = Math.atan2(dx, dz)
      // Ribs run down the flanks, so it is a mountain and not a turned bowl.
      const rib = Math.sin(turn * 5 + seed) * 0.05 + Math.sin(turn * 11 + seed * 2) * 0.03
      const rough = (hash(x >> 1, z >> 1, seed) - 0.5) * 0.05
      let h = Math.round(coneHeight(c, d * (1 + (d > c.top ? rib + rough : 0))) / unit)
      if (d < inner) h = H - pit
      else if (d <= c.top && hash(x >> 1, z >> 1, seed + 3) < 0.3) h--
      for (let y = 0; y < Math.min(H, h); y++) solid[at(x, y, z)] = 1
    }
  const streams = Array.from({ length: c.tall > 12 ? 6 : 0 }, (_, i) => ({
    turn: i * (Math.PI / 3) + hash(i, seed) * 0.5,
    len: c.tall * (0.35 + hash(i, seed, 5) * 0.45),
  }))
  const colour = (x: number, y: number, z: number): number => {
    const dx = (x - R) * unit
    const dz = (z - R) * unit
    const d = Math.hypot(dx, dz)
    if (d < inner) return !c.erupting ? PIT : d < inner * 0.55 ? HOT : LAVA
    const down = (H - 1 - y) * unit
    if (c.erupting)
      for (const s of streams) {
        if (down > s.len) continue
        let off = Math.atan2(dx, dz) - s.turn - Math.sin(down * 0.13 + s.turn * 7) * 0.16
        off = Math.atan2(Math.sin(off), Math.cos(off))
        if (Math.abs(off) * d < (down < s.len * 0.4 ? 1.9 : 1.3) * Math.min(1.5, unit))
          return down < s.len * 0.3 && Math.abs(off) * d < 0.8 * unit ? HOT : LAVA
      }
    const n = hash(x >> 1, y >> 1, (z >> 1) + seed)
    if (down < c.tall * 0.26 + n * 6 && c.tall > 12) return ASH[n < 0.6 ? 0 : 1]
    return ROCK[Math.min(3, Math.floor(n * 2.4 + (down / c.tall) * 1.6))]
  }

  const pos: number[] = []
  const nor: number[] = []
  const col: number[] = []
  const col2: number[] = []
  const idx: number[] = []
  meshVoxels(
    [D, H, D],
    (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x < D && y < H && z < D && solid[at(x, y, z)] === 1,
    (x, y, z) => colour(x, y, z) + 1,
    (axis, sign, x, y, z, du, dv, key) => {
      const rgb = key - 1
      const glow = rgb === LAVA || rgb === HOT ? 255 : 0
      const b = pos.length / 3
      for (const p of faceCorners(axis, sign, x, y, z, du, dv).p) {
        pos.push((p[0] - R - 0.5) * unit, p[1] * unit, (p[2] - R - 0.5) * unit)
        nor.push(axis === 0 ? sign * 127 : 0, axis === 1 ? 127 : 0, axis === 2 ? sign * 127 : 0, 0)
        col.push(rgb >> 16, (rgb >> 8) & 255, rgb & 255, glow)
        col2.push(rgb >> 16, (rgb >> 8) & 255, rgb & 255, 0)
      }
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3)
    },
  )
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
  geometry.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(nor), 4, true))
  geometry.setAttribute('aCol', new THREE.BufferAttribute(new Uint8Array(col), 4, true))
  geometry.setAttribute('aCol2', new THREE.BufferAttribute(new Uint8Array(col2), 4, true))
  geometry.setIndex(idx)
  return { geometry, baseRow: 0, tall: c.tall, empty: false } satisfies VoxelModel
}

/** The low rim of an open vent in the ground. */
export const VENT = { top: 3, base: 6, tall: 4, erupting: true }

/** A mouth that smokes: `size` 1 for a volcano, less for a crack in the ground. */
export interface Mouth {
  x: number
  z: number
  size: number
}

/** The smoking mouths in the region: every erupting cone's, and the vents of volcanic ground outside the cones. */
export function mouthsOf(world: WorldState, region: Region, cones: readonly Cone[]): Mouth[] {
  const out: Mouth[] = cones.filter((c) => c.erupting).map((c) => ({ x: c.x, z: c.z, size: 1 }))
  const { tiles, biomes, origin_x: ox = 0, origin_y: oy = 0 } = world.grid
  for (const { row, col } of findVents(tiles, biomes, { ...region, ox, oy })) {
    const x = col * TILE + TILE / 2
    const z = row * TILE + TILE / 2
    if (cones.some((c) => Math.hypot(c.x - x, c.z - z) < c.base)) continue
    out.push({ x, z, size: tiles[row]?.[col] === TILE_ID.LAVA ? 0.75 : 0.45 })
  }
  return out
}

const PUFFS = 34
const MAX_MOUTHS = 28

/** Smoke in tumbling blocks, and embers, out of every smoking mouth. */
export class Plumes {
  readonly mesh: THREE.Mesh
  private readonly geometry = new THREE.InstancedBufferGeometry()
  private readonly at = new THREE.InstancedBufferAttribute(new Float32Array(MAX_MOUTHS * PUFFS * 4), 4)
  private readonly size = new THREE.InstancedBufferAttribute(new Float32Array(MAX_MOUTHS * PUFFS), 1)

  constructor() {
    const box = new THREE.BoxGeometry(1, 1, 1)
    this.geometry.setIndex(box.getIndex())
    this.geometry.setAttribute('position', box.getAttribute('position'))
    this.geometry.setAttribute('normal', box.getAttribute('normal'))
    this.geometry.setAttribute('iAt', this.at)
    this.geometry.setAttribute('iSize', this.size)
    this.mesh = new THREE.Mesh(
      this.geometry,
      new THREE.ShaderMaterial({
        uniforms: {
          uMotion: uniforms.uMotion,
          uPop: uniforms.uPop,
          uMorph: uniforms.uMorph,
          uNight: uniforms.uNight,
          uTintMul: uniforms.uTintMul,
          uTintAdd: uniforms.uTintAdd,
        },
        vertexShader: /* glsl */ `
          attribute vec4 iAt; attribute float iSize;
          uniform float uMotion, uPop, uMorph; varying vec3 vC; varying float vLit;
          float h(float n) { return fract(sin(n) * 43758.5453); }
          void main() {
            float s = iAt.w, ember = step(.8, h(s + 9.));
            float k = fract(h(s) + uMotion * mix(.11, .32, ember) * (.8 + h(s + 3.) * .4));
            float wide = iSize * mix(5. + k * 17., 6. + k * 14., ember);
            vec3 to = vec3(h(s + 1.) - .5, 0., h(s + 2.) - .5) * wide;
            to.y = k * mix(66., 40., ember) * iSize;
            to.x += k * k * 20. * iSize + sin(uMotion * .6 + s) * k * 2.;
            float size = mix(mix(4., 11., k) * (.65 + h(s + 5.) * .7) * iSize, 1.3, ember);
            size *= smoothstep(0., .06, k) * (1. - smoothstep(.72, 1., k)) * uMorph;
            float dark = mix(.2, .42, k) + h(s + 6.) * .07;
            vec3 smoke = mix(vec3(.95, .42, .14), vec3(dark, dark * .96, dark * .93), smoothstep(.02, .13, k));
            vC = mix(smoke, mix(vec3(1., .78, .35), vec3(.9, .32, .1), k), ember);
            vLit = max(ember, 1. - smoothstep(.02, .13, k));
            vC *= mix(.72 + .28 * normal.y + .1 * normal.z, 1., vLit);
            vec3 p = iAt.xyz * vec3(1., uPop, 1.) + to * vec3(1., uPop, 1.) + position * size;
            gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.);
          }`,
        fragmentShader: /* glsl */ `
          uniform float uNight; uniform vec3 uTintMul, uTintAdd; varying vec3 vC; varying float vLit;
          void main() {
            vec3 c = (vC * uTintMul + uTintAdd) * mix(vec3(1.), vec3(.62, .68, .9), uNight);
            gl_FragColor = vec4(mix(c, vC, vLit), 1.);
          }`,
      }),
    )
    this.mesh.frustumCulled = false
    this.mesh.visible = false
  }

  update(mouths: readonly Mouth[], heightAt: (x: number, y: number) => number) {
    let n = 0
    for (const m of mouths.slice(0, MAX_MOUTHS)) {
      const h = heightAt(m.x, m.z)
      for (let k = 0; k < PUFFS; k++, n++) {
        this.at.setXYZW(n, m.x, h, m.z, (m.x * 0.37 + m.z * 0.73 + k * 1.917) % 97)
        this.size.setX(n, m.size)
      }
    }
    this.geometry.instanceCount = n
    this.mesh.visible = n > 0
    this.at.needsUpdate = this.size.needsUpdate = true
  }

  dispose() {
    this.geometry.dispose()
    ;(this.mesh.material as THREE.Material).dispose()
  }
}
