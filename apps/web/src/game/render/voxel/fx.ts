import * as THREE from 'three'
import { SPRITE_HIDDEN, SPRITE_UNTEXTURED, type SpriteLayer } from 'xipjs'
import type { WorldState } from '../../../shared/types'
import { TILE } from '../../model/palette'
import { TILE_ID } from '../../model/terrain-ids'
import { peopleLabelSource } from '../cf/picking'
import { exposedLayer } from './bridge'
import { uniforms } from './materials'

interface Source {
  name: string
  /** `foot`: stands where its painter said (`anchor`), else lies flat. `owner`: hangs on a person, `animal`: on an animal. `flat`: lies. */
  by: 'foot' | 'owner' | 'animal' | 'flat'
  /** Leave out what has no foot (screen furniture the 3D view draws itself). */
  footOnly?: boolean
}

/** The map's effect layers, bottom to top. */
const SOURCES: Source[] = [
  { name: 'fx-still', by: 'flat' },
  { name: 'fx-ground', by: 'foot' },
  { name: 'fx-lanes', by: 'foot' },
  { name: 'people-soft', by: 'flat' },
  { name: 'fx-traffic', by: 'foot' },
  { name: 'fx-smoke', by: 'foot' },
  { name: 'people-emote', by: 'owner' },
  { name: 'animals-sleep', by: 'animal' },
  { name: 'fx-poses', by: 'foot', footOnly: true },
  { name: 'fx-effects', by: 'foot' },
  { name: 'fx-effects-text', by: 'foot' },
  { name: 'fx-hud', by: 'foot', footOnly: true },
  { name: 'fx-hud-text', by: 'foot', footOnly: true },
]

const VERT = /* glsl */ `
attribute vec4 iAt;    // map x, ground height, map y, metres up
attribute vec4 iBox;   // offset right and down, width, height
attribute vec3 iTurn;  // rotation, 1 upright or 0 flat, textured
attribute vec4 iUv;
attribute vec4 iCol;
uniform float uPop;
uniform vec3 uRight, uUp, uToCam;
varying vec2 vUv; varying vec4 vC; varying float vTex;
void main() {
  float c = cos(iTurn.x), s = sin(iTurn.x);
  vec2 q = position.xy * iBox.zw;
  q = vec2(c * q.x - s * q.y, s * q.x + c * q.y) + iBox.xy;
  vec3 p = vec3(iAt.x, iAt.y * uPop + iAt.w * uPop, iAt.z + iAt.w * uPop);
  if (iTurn.y > .5) p += uRight * q.x - uUp * q.y + uToCam * 3.;
  else p += vec3(q.x, .45, q.y);
  vUv = iUv.xy + (position.xy + .5) * iUv.zw;
  vC = iCol; vTex = iTurn.z;
  gl_Position = projectionMatrix * viewMatrix * vec4(p, 1.);
}`
const FRAG = /* glsl */ `
uniform sampler2D uMap;
varying vec2 vUv; varying vec4 vC; varying float vTex;
void main() {
  vec4 c = vC;
  if (vTex > .5) c *= texture2D(uMap, vUv);
  if (c.a < .012) discard;
  gl_FragColor = c;
}`

const camera = {
  uRight: { value: new THREE.Vector3(1, 0, 0) },
  uUp: { value: new THREE.Vector3(0, 1, 0) },
  uToCam: { value: new THREE.Vector3(0, 0, 1) },
}

interface Sheet {
  texture: THREE.CanvasTexture
  epoch: number
  w: number
  h: number
}

/** One map layer drawn from one of its picture sheets. */
interface Batch {
  mesh: THREE.Mesh
  geometry: THREE.InstancedBufferGeometry
  at: THREE.InstancedBufferAttribute
  box: THREE.InstancedBufferAttribute
  turn: THREE.InstancedBufferAttribute
  uv: THREE.InstancedBufferAttribute
  col: THREE.InstancedBufferAttribute
  n: number
}

const CORNERS = new THREE.Float32BufferAttribute([-0.5, -0.5, 0, 0.5, -0.5, 0, 0.5, 0.5, 0, -0.5, 0.5, 0], 3)

/**
 * The map's own effects (weather marks, battles, festivals, smoke, god powers, badges and tools) in the 3D view:
 * the same sprites from the same layers, standing up on the spot they belong to.
 */
export class Effects {
  readonly root = new THREE.Group()
  private readonly batches = new Map<string, Batch>()
  private readonly sheets = new Map<unknown, Sheet>()
  private readonly keys = new Map<string, string>()

  dispose() {
    for (const b of this.batches.values()) b.geometry.dispose()
    for (const s of this.sheets.values()) s.texture.dispose()
  }

  /** The camera's own axes; `stretch` is how much taller than true the picture is drawn. */
  face(cam: THREE.Camera, stretch: number) {
    const e = cam.matrixWorld.elements
    camera.uRight.value.set(e[0], e[1], e[2])
    camera.uUp.value.set(e[4], e[5], e[6]).divideScalar(stretch)
    camera.uToCam.value.set(e[8], e[9], e[10])
  }

  update(
    groundRevision: number,
    heightAt: (x: number, y: number) => number,
    inView: (x: number, y: number) => boolean,
    stamp: number,
  ) {
    const people = peopleLabelSource()
    SOURCES.forEach((source, order) => {
      const exposed = exposedLayer(source.name)
      if (!exposed) return
      const { layer } = exposed
      const epoch = exposed.epoch()
      const key = `${layer.version}|${layer.count}|${epoch}|${groundRevision}|${stamp}|${layer.visible}`
      const mine = [...this.batches].filter(([k]) => k.startsWith(`${source.name}#`))
      if (this.keys.get(source.name) !== key) {
        this.keys.set(source.name, key)
        for (const [, b] of mine) b.n = 0
        if (layer.visible) this.fill(source, order, layer, epoch, exposed.anchors, people, heightAt, inView)
        for (const [k, b] of this.batches) {
          if (!k.startsWith(`${source.name}#`)) continue
          b.geometry.instanceCount = b.n
          b.mesh.visible = b.n > 0
          if (b.n) for (const a of [b.at, b.box, b.turn, b.uv, b.col]) a.needsUpdate = true
        }
      }
    })
  }

  private fill(
    source: Source,
    order: number,
    layer: SpriteLayer,
    epoch: number,
    anchors: { x: Float32Array; y: Float32Array; lift: Float32Array } | undefined,
    people: ReturnType<typeof peopleLabelSource>,
    heightAt: (x: number, y: number) => number,
    inView: (x: number, y: number) => boolean,
  ) {
    const herd = source.by === 'animal' ? exposedLayer('animals')?.layer : undefined
    for (let i = 0; i < layer.count; i++) {
      const f = layer.flags[i]
      const rgba = layer.color[i]
      if (f & SPRITE_HIDDEN || (rgba & 255) < 4) continue
      let x = layer.x[i]
      let y = layer.y[i]
      let offX = 0
      let offY = 0
      let up = 0
      let stands = false
      if (source.by === 'owner') {
        const o = layer.ids[i]
        if (!people || o < 0) continue
        const ax = Math.round(people.px[o])
        const ay = Math.round(people.py[o])
        offX = x - ax
        offY = y - ay
        x = ax
        y = ay
        stands = true
      } else if (source.by === 'animal') {
        let o = 0
        while (herd && o < herd.count && herd.ids[o] !== layer.ids[i]) o++
        if (!herd || o >= herd.count) continue
        const foot = herd.y[o] + herd.h[o] / 2
        offX = x - herd.x[o]
        offY = y - foot
        x = herd.x[o]
        y = foot
        stands = true
      } else if (source.by === 'foot' && anchors) {
        const ax = anchors.x[i]
        if (ax === ax) {
          offX = x - ax
          offY = y - anchors.y[i]
          x = ax
          y = anchors.y[i]
          stands = true
        } else {
          if (source.footOnly) continue
          up = anchors.lift[i]
        }
      }
      if (!inView(x, y)) continue
      const plain = (f & SPRITE_UNTEXTURED) !== 0
      const sheet = plain ? null : this.sheet(layer, layer.atlas[i], epoch)
      if (!plain && !sheet) continue
      const b = this.batch(`${source.name}#${plain ? 0 : layer.atlas[i]}`, order, layer, epoch)
      const n = b.n++
      let level = heightAt(x, y + up)
      const half = Math.min(60, Math.max(layer.w[i], layer.h[i]) / 2)
      if (!stands && half > 5)
        for (const k of [-0.7, 0.7])
          level = Math.max(level, heightAt(x + half * k, y), heightAt(x, y + half * k))
      b.at.setXYZW(n, x, level, y, up)
      b.box.setXYZW(n, offX, offY, layer.w[i], layer.h[i])
      b.turn.setXYZ(n, layer.rotation[i], stands ? 1 : 0, plain ? 0 : 1)
      if (sheet) {
        const atlas = layer.atlases[layer.atlas[i]]
        const fw = atlas.frameWidth ?? sheet.w
        const fh = atlas.frameHeight ?? sheet.h
        const cols = atlas.frameColumns ?? Math.max(1, Math.floor(sheet.w / fw))
        const c = layer.frame[i] % cols
        const r = Math.floor(layer.frame[i] / cols)
        b.uv.setXYZW(n, (c * fw) / sheet.w, (r * fh) / sheet.h, fw / sheet.w, fh / sheet.h)
      }
      const a = b.col.array as Uint8Array
      a[n * 4] = rgba >>> 24
      a[n * 4 + 1] = (rgba >>> 16) & 255
      a[n * 4 + 2] = (rgba >>> 8) & 255
      a[n * 4 + 3] = rgba & 255
    }
  }

  private sheet(layer: SpriteLayer, index: number, epoch: number): Sheet | null {
    const atlas = layer.atlases[index]
    const canvas = atlas && (layer.pixelSource?.(atlas) as unknown as HTMLCanvasElement | undefined)
    if (!canvas?.width) return null
    const old = this.sheets.get(canvas)
    if (old && old.epoch === epoch && old.h === canvas.height) return old
    // A sheet that grew needs a new texture; one that was painted on needs a new upload.
    if (old && old.h === canvas.height) {
      old.epoch = epoch
      old.texture.needsUpdate = true
      return old
    }
    old?.texture.dispose()
    const texture = new THREE.CanvasTexture(canvas)
    texture.flipY = false
    texture.generateMipmaps = false
    texture.magFilter = THREE.NearestFilter
    texture.minFilter = THREE.LinearFilter
    const next = { texture, epoch, w: canvas.width, h: canvas.height }
    this.sheets.set(canvas, next)
    return next
  }

  private batch(key: string, order: number, layer: SpriteLayer, epoch: number): Batch {
    const old = this.batches.get(key)
    const index = Number(key.split('#')[1])
    const map = this.sheet(layer, index, epoch)?.texture ?? null
    if (old && old.n < old.at.count) {
      ;(old.mesh.material as THREE.ShaderMaterial).uniforms.uMap.value = map
      return old
    }
    const cap = old ? old.at.count * 2 : 128
    const make = (size: number, bytes = false) => {
      const a = new THREE.InstancedBufferAttribute(
        bytes ? new Uint8Array(cap * size) : new Float32Array(cap * size),
        size,
        bytes,
      )
      a.setUsage(THREE.DynamicDrawUsage)
      return a
    }
    const geometry = new THREE.InstancedBufferGeometry()
    geometry.setAttribute('position', CORNERS)
    geometry.setIndex([0, 1, 2, 0, 2, 3])
    const next: Batch = {
      geometry,
      at: make(4),
      box: make(4),
      turn: make(3),
      uv: make(4),
      col: make(4, true),
      n: old?.n ?? 0,
      mesh: null as unknown as THREE.Mesh,
    }
    if (old)
      for (const k of ['at', 'box', 'turn', 'uv', 'col'] as const)
        (next[k].array as Float32Array).set(old[k].array as Float32Array)
    geometry.setAttribute('iAt', next.at)
    geometry.setAttribute('iBox', next.box)
    geometry.setAttribute('iTurn', next.turn)
    geometry.setAttribute('iUv', next.uv)
    geometry.setAttribute('iCol', next.col)
    const material = new THREE.ShaderMaterial({
      vertexShader: VERT,
      fragmentShader: FRAG,
      uniforms: { uMap: { value: map }, uPop: uniforms.uPop, ...camera },
      transparent: true,
      depthWrite: false,
      side: THREE.DoubleSide,
    })
    next.mesh = new THREE.Mesh(geometry, material)
    next.mesh.frustumCulled = false
    next.mesh.renderOrder = 10 + order
    if (old) {
      this.root.remove(old.mesh)
      old.geometry.dispose()
      ;(old.mesh.material as THREE.Material).dispose()
    }
    this.root.add(next.mesh)
    this.batches.set(key, next)
    return next
  }
}

// -------------------------------------------------------------------- weather

const DROPS = 2600
const FALL = 230

/** Rain and snow falling through the scene, round wherever the camera looks. */
export class Weather {
  readonly mesh: THREE.Mesh
  private readonly geometry = new THREE.InstancedBufferGeometry()
  private readonly u = {
    uTime: uniforms.uTime,
    uAt: { value: new THREE.Vector3() },
    uSpan: { value: 400 },
    uFall: { value: FALL },
    uWind: { value: new THREE.Vector2() },
    uSnow: { value: 0 },
    uTone: { value: new THREE.Vector4() },
  }
  private strength = 0

  constructor() {
    const box = new THREE.BoxGeometry(1, 1, 1)
    this.geometry.setIndex(box.getIndex())
    this.geometry.setAttribute('position', box.getAttribute('position'))
    const seed = new Float32Array(DROPS * 4)
    for (let i = 0; i < seed.length; i++) seed[i] = Math.random()
    this.geometry.setAttribute('iSeed', new THREE.InstancedBufferAttribute(seed, 4))
    this.mesh = new THREE.Mesh(
      this.geometry,
      new THREE.ShaderMaterial({
        uniforms: this.u,
        transparent: true,
        depthWrite: false,
        vertexShader: /* glsl */ `
          attribute vec4 iSeed;
          uniform float uTime, uSpan, uSnow, uFall; uniform vec3 uAt; uniform vec2 uWind;
          void main() {
            float speed = mix(230., 26., uSnow) * (.8 + iSeed.w * .4);
            float y = uFall * fract(iSeed.y - uTime * speed / uFall);
            vec2 drift = uWind * (uFall - y) * mix(.22, .9, uSnow);
            drift += uSnow * vec2(sin(uTime * 1.1 + iSeed.w * 40.), cos(uTime * .9 + iSeed.x * 40.)) * 5.;
            vec2 at = (fract(iSeed.xz + (drift - uAt.xz) / uSpan) - .5) * uSpan + uAt.xz;
            vec3 size = mix(vec3(.32, 7., .32), vec3(1.15), uSnow);
            vec3 p = position * size;
            p.xz -= uWind * p.y * .22 * (1. - uSnow);
            gl_Position = projectionMatrix * viewMatrix * vec4(p + vec3(at.x, y + uAt.y, at.y), 1.);
          }`,
        fragmentShader: `uniform vec4 uTone; void main() { gl_FragColor = uTone; }`,
      }),
    )
    this.mesh.frustumCulled = false
    this.mesh.renderOrder = 40
    this.mesh.visible = false
  }

  dispose() {
    this.geometry.dispose()
    ;(this.mesh.material as THREE.Material).dispose()
  }

  update(
    world: WorldState,
    at: { x: number; y: number },
    camUp: number,
    level: number,
    reach: number,
    pop: number,
    share: number,
  ) {
    const w = world.weather
    const winter = !!world.hard_winter && world.season === 'scarcity'
    const wet = w?.kind === 'rain' || w?.kind === 'storm'
    const snow =
      winter || w?.kind === ('snow' as string) || (wet && w?.kind !== 'storm' && world.season === 'scarcity')
    const force = wet || snow ? 0.35 + 0.65 * Math.max(0, Math.min(1, w?.intensity ?? 0.5)) : 0
    this.strength += (force - this.strength) * 0.04
    const n = Math.round(DROPS * share * Math.min(1, this.strength * (w?.kind === 'storm' ? 1.2 : 0.8)))
    this.mesh.visible = pop > 0.05 && this.strength > 0.03
    if (!this.mesh.visible) return
    this.geometry.instanceCount = n
    this.u.uAt.value.set(at.x, level, at.y)
    // From under the camera, so no drop falls past the lens.
    this.u.uFall.value = Math.round(Math.max(50, Math.min(FALL, camUp * 0.6)) / 20) * 20
    this.u.uSpan.value = Math.min(900, reach * 1.7)
    this.u.uWind.value.set(w?.wind_x ?? 0.3, w?.wind_y ?? 0)
    this.u.uSnow.value = snow ? 1 : 0
    if (snow) this.u.uTone.value.set(0.96, 0.98, 1, 0.9 * pop)
    else this.u.uTone.value.set(0.72, 0.82, 0.95, 0.42 * pop)
  }
}

// ----------------------------------------------------------------------- fire

const TONGUES = 7
const MAX_FIRES = 260

/** Flames on every burning tile near the camera. */
export class Flames {
  readonly mesh: THREE.Mesh
  private readonly geometry = new THREE.InstancedBufferGeometry()
  private readonly at = new THREE.InstancedBufferAttribute(new Float32Array(MAX_FIRES * TONGUES * 4), 4)
  private lastAt = -Infinity
  /** Burning tiles in view, nearest found first: the lights go to these too. */
  fires: { x: number; y: number }[] = []

  constructor() {
    const box = new THREE.BoxGeometry(1, 1, 1)
    this.geometry.setIndex(box.getIndex())
    this.geometry.setAttribute('position', box.getAttribute('position'))
    this.geometry.setAttribute('iAt', this.at)
    this.mesh = new THREE.Mesh(
      this.geometry,
      new THREE.ShaderMaterial({
        uniforms: { uTime: uniforms.uTime, uPop: uniforms.uPop },
        vertexShader: /* glsl */ `
          attribute vec4 iAt; uniform float uTime, uPop; varying float vK;
          float h(float n) { return fract(sin(n) * 43758.5453); }
          void main() {
            float s = iAt.w, k = fract(h(s) + uTime * (.7 + h(s + 3.) * .7));
            float size = mix(3.8, .7, k) * step(.02, k);
            vec3 at = vec3((h(s + 1.) - .5) * 7. * (1. - k * .6), k * (9. + 7. * h(s + 5.)), (h(s + 2.) - .5) * 7. * (1. - k * .6));
            at.x += sin(uTime * 5. + s) * k * 1.6;
            vK = k;
            gl_Position = projectionMatrix * viewMatrix * vec4(iAt.xyz * vec3(1., uPop, 1.) + (at + position * size) * vec3(1., uPop, 1.), 1.);
          }`,
        fragmentShader: /* glsl */ `
          varying float vK;
          void main() {
            vec3 c = vK < .22 ? vec3(1., .93, .6) : vK < .5 ? vec3(1., .68, .22) : vK < .78 ? vec3(.93, .36, .12) : vec3(.36, .3, .3);
            gl_FragColor = vec4(c, 1.);
          }`,
      }),
    )
    this.mesh.frustumCulled = false
  }

  dispose() {
    this.geometry.dispose()
    ;(this.mesh.material as THREE.Material).dispose()
  }

  update(
    world: WorldState,
    now: number,
    window: { c0: number; r0: number; c1: number; r1: number },
    heightAt: (x: number, y: number) => number,
    inView: (x: number, y: number) => boolean,
  ) {
    if (now - this.lastAt < 250) return
    this.lastAt = now
    this.fires = []
    const a = this.at.array as Float32Array
    const tiles = world.grid.tiles
    let n = 0
    scan: for (let r = window.r0; r < window.r1; r++) {
      const row = tiles[r]
      if (!row) continue
      for (let c = window.c0; c < window.c1; c++) {
        if (row[c] !== TILE_ID.FIRE) continue
        const x = (c + 0.5) * TILE
        const y = (r + 0.5) * TILE
        if (!inView(x, y)) continue
        const h = heightAt(x, y)
        this.fires.push({ x, y })
        for (let k = 0; k < TONGUES; k++, n++) a.set([x, h, y, c * 13.7 + r * 7.3 + k * 1.9], n * 4)
        if (this.fires.length >= MAX_FIRES) break scan
      }
    }
    this.geometry.instanceCount = n
    this.mesh.visible = n > 0
    this.at.needsUpdate = true
  }
}
