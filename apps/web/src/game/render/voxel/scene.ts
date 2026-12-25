import * as THREE from 'three'
import { SPRITE_FLIP_X, SPRITE_HIDDEN, SPRITE_UNTEXTURED, type SpriteLayer } from 'xipjs'
import type { Building, WorldState } from '../../../shared/types'
import { motionTime } from '../../../shared/motion'
import { TILE } from '../../model/palette'
import { normKind, resolveBuildingFootprint } from '../building-draw/footprints'
import { atmosphereTints } from '../cf/overlays/atmosphere'
import { lightningFlash } from '../cf/overlays/weather-fx'
import { peopleLabelSource } from '../cf/picking'
import { Effects, Flames, Weather } from './fx'
import { Folk } from './folk'
import { Sprouts } from './sprouts'
import { buildPuff, buildRide, rideKey } from './vehicles'
import { buildCone, mouthsOf, Plumes, VENT, type Mouth } from './volcano'
import { QualityControl } from './quality'
import {
  exposedLayer,
  regionSize,
  smooth,
  voxelRegion,
  voxelState,
  type VoxelHit,
  Z_FADE0,
  Z_FADE1,
  Z_FULL,
} from './bridge'
import { cellSource, Ground } from './ground'
import {
  groundMaterial,
  groundPickMaterial,
  modelDepthMaterial,
  modelMaterial,
  modelPickMaterial,
  pickUniforms,
  retire,
  uniforms,
} from './materials'
import { buildModel, type ModelSpec, type VoxelModel } from './models'

/** Kinds whose sprite goes round (a drum, a dome) or is square in plan (a tower). From the launch reel. */
const LATHE = /^(Silo|Lighthouse|Observatory|Biodome|NeuralHub|WaterTower|Stupa|OrbitalLift|Fountain|Well)/
const SQUARE =
  /^(OfficeTower|Skyscraper|ClockTower|Pagoda|Pyramid|Ziggurat|Tower$|Monument|Obelisk|Watchtower|Mausoleum|RadioTower)/
/** Kinds drawn from above: they lie on the ground, one voxel thick. */
const LYING =
  /^(Plaza|Pond|Garden|Orchard|Vineyard|MushroomFarm|Reservoir|SolarArray|Aquaculture|Cemetery|PlayGround|ParkingLot|Dock|Harbou?r|Road|Bridge|Field|Farm$)/

/** Of those, the ones with things drawn standing in rows on them. */
const STANDING = /^(Orchard|Vineyard|MushroomFarm|Cemetery|PlayGround|ParkingLot)/

interface Batch {
  mesh: THREE.InstancedMesh
  ground: THREE.InstancedBufferAttribute
  n: number
  seen: number
}

type SpecOf = (layer: SpriteLayer, i: number) => ModelSpec | null

/** New solids carved per frame: enough to be ready by the switch, few enough not to hitch. */
const CARVE_MS = 5
/** How far the camera moves (map pixels) before what is in view is worked out again. */
const SLACK = 28

export class VoxelScene {
  private readonly renderer: THREE.WebGLRenderer
  private readonly scene = new THREE.Scene()
  private readonly camera = new THREE.PerspectiveCamera()
  private readonly sun = new THREE.DirectionalLight(0xffffff, 1)
  private readonly sky = new THREE.HemisphereLight(0xffffff, 0x8a7a70, 1)
  private readonly fires: THREE.PointLight[] = []
  private readonly ground = new Ground()
  private readonly land: THREE.Mesh
  private readonly material = modelMaterial()
  private readonly spriteFolk = modelMaterial(true)
  private readonly pickers = {
    building: modelPickMaterial('building'),
    other: modelPickMaterial('foot'),
    cones: modelPickMaterial('slope'),
    ground: groundPickMaterial(),
  }
  private readonly pickTargets = new Map<number, THREE.WebGLRenderTarget>()
  readonly folk = new Folk()
  readonly effects = new Effects()
  private readonly weather = new Weather()
  private readonly flames = new Flames()
  private readonly plumes = new Plumes()
  private readonly sprouts = new Sprouts(modelMaterial(false, 'map'), modelDepthMaterial('map'))
  private mouths: Mouth[] = []
  private conesKey = ''
  readonly quality = new QualityControl()
  /** The ground in view, in the camera's turned frame: across at the far and near edges, and both edges. */
  private view = { x: 0, y: 0, c: 1, s: 0, far: 0, near: 0, wFar: 0, wNear: 0, key: '', stamp: 0 }
  private dims = { w: 1, h: 1 }
  private readonly depth = modelDepthMaterial()
  private readonly models = new Map<string, VoxelModel>()
  private readonly batches = new Map<string, Batch>()
  private readonly groups = new Map<string, { key: string; used: Set<string> }>()
  private buildings: { list: unknown; byId: Map<number, Building> } = { list: null, byId: new Map() }
  private readonly spot = new THREE.Vector3()
  private readonly m4 = new THREE.Matrix4()
  private carveUntil = 0
  private owed = false
  private lastPaint = -Infinity
  private frameNo = 0
  private warm: 'cold' | 'building' | 'built' | 'ready' = 'cold'
  private size = ''

  constructor(canvas: HTMLCanvasElement) {
    // Colours stay in the sprites' own space end to end, so the flat view matches the map to the byte.
    THREE.ColorManagement.enabled = false
    this.renderer = new THREE.WebGLRenderer({
      canvas,
      antialias: this.quality.level < 3,
      alpha: false,
      powerPreference: 'high-performance',
    })
    const gl = this.renderer.getContext()
    const info = gl.getExtension('WEBGL_debug_renderer_info')
    this.quality.startSoft(String(gl.getParameter(info ? info.UNMASKED_RENDERER_WEBGL : gl.RENDERER)))
    this.renderer.outputColorSpace = THREE.LinearSRGBColorSpace
    this.renderer.toneMapping = THREE.NoToneMapping
    this.renderer.setClearColor(uniforms.uFog.value)
    this.renderer.shadowMap.autoUpdate = false
    this.renderer.shadowMap.type = THREE.PCFShadowMap
    this.sun.shadow.bias = -0.0006
    this.sun.shadow.normalBias = 0.6
    this.scene.add(this.sun, this.sun.target, this.sky)
    for (let i = 0; i < 4; i++) {
      const l = new THREE.PointLight(0xff9a4a, 0, 110, 1)
      this.fires.push(l)
    }
    this.land = new THREE.Mesh(this.ground.geometry, groundMaterial(this.ground.texture))
    this.land.receiveShadow = this.land.castShadow = true
    this.land.frustumCulled = false
    this.scene.add(
      this.land,
      this.folk.root,
      this.effects.root,
      this.weather.mesh,
      this.flames.mesh,
      this.plumes.mesh,
      this.sprouts.mesh,
    )
    this.applyQuality()
  }

  /** Sets up shadows, lights and detail for the current level (materials recompile: only when it changes). */
  private applyQuality() {
    const q = this.quality.now
    const shadows = q.shadow > 0
    this.renderer.shadowMap.enabled = this.sun.castShadow = shadows
    if (shadows && this.sun.shadow.mapSize.x !== q.shadow) {
      this.sun.shadow.mapSize.set(q.shadow, q.shadow)
      this.sun.shadow.map?.dispose()
      this.sun.shadow.map = null
    }
    for (const l of this.fires) {
      if (q.lights) this.scene.add(l)
      else this.scene.remove(l)
    }
    uniforms.uSeams.value = q.seams ? 1 : 0
    this.scene.traverse((o) => {
      const m = (o as THREE.Mesh).material
      if (m instanceof THREE.Material) m.needsUpdate = true
    })
    this.size = ''
    for (const g of this.groups.values()) g.key = ''
  }

  dispose() {
    this.folk.dispose()
    this.effects.dispose()
    this.weather.dispose()
    this.flames.dispose()
    this.plumes.dispose()
    this.sprouts.dispose()
    for (const t of this.pickTargets.values()) t.dispose()
    for (const b of this.batches.values()) {
      b.mesh.geometry.dispose()
      b.mesh.dispose()
    }
    for (const m of this.models.values()) m.geometry.dispose()
    this.ground.geometry.dispose()
    this.ground.texture.dispose()
    this.renderer.dispose()
  }

  /** Draws one frame; returns how opaque the 3D view should be over the map. */
  frame(
    world: WorldState,
    cam: { x: number; y: number; zoom: number },
    dims: { w: number; h: number },
    now: number,
  ): number {
    const t0 = performance.now()
    if (!world.grid.tiles || world.grid.tiles.length < world.grid.height) return 0
    this.frameNo++
    this.dims = dims
    const pop = smooth(Z_FADE1 - 0.1, Z_FULL, cam.zoom)
    const fade = smooth(Z_FADE0, Z_FADE1, cam.zoom)
    voxelState.pop = pop
    this.carveUntil = t0 + (fade > 0 ? CARVE_MS : CARVE_MS * 1.6)
    this.owed = false

    const region = voxelRegion(cam, world.grid.width, world.grid.height, dims)
    // The small things rise out of the ground picture part of the way in, and sink back into it on the way out.
    const enough = this.quality.now.coarse !== 'always'
    const g = this.ground
    const bare = enough && pop > (g.bare ? 0.08 : 0.15)
    const turned = bare !== g.bare
    g.bare = bare
    if (
      // The picture and the solids change over in the same frame.
      turned ||
      region.c0 !== g.region.c0 ||
      region.r0 !== g.region.r0 ||
      region.c1 !== g.region.c1 ||
      region.r1 !== g.region.r1 ||
      now - this.lastPaint > (this.quality.level > 1 ? 2600 : 700)
    ) {
      if (g.update(world, region, regionSize(dims))) this.lastPaint = now
    }

    uniforms.uPop.value = Math.max(0.0001, pop)
    // Kept small: phones lose precision on large numbers.
    uniforms.uTime.value = (now / 1000) % 600
    uniforms.uMotion.value = (motionTime(now) / 1000) % 600
    uniforms.uMorph.value = smooth(0.1, 0.4, pop)
    this.aim(cam, dims, pop)
    this.place(world)
    this.sprouts.update(world, this.ground, this.ground.bare)
    this.volcanoes(world, now)
    this.traffic(motionTime(now))
    const q = this.quality.now
    const high = (x: number, y: number) => g.heightAt(x, y)
    const near = (x: number, y: number) => this.inView(x, y, 40)
    this.folk.update(now, pop, q.shadow > 0, (x, y) => g.heightAt(x, y, true), near)
    this.effects.face(this.camera, THREE.MathUtils.lerp(Math.SQRT2, 1, pop))
    this.effects.update(g.revision, high, near, this.view.stamp)
    this.flames.update(world, now, region, high, near)
    const reach = Math.max(dims.w, dims.h * 1.5) / cam.zoom
    this.weather.update(
      world,
      cam,
      this.camera.position.y,
      g.heightAt(cam.x, cam.y) * pop,
      reach,
      pop,
      q.weather,
    )
    this.land.scale.y = Math.max(0.0001, pop)
    this.light(world, cam, dims, pop, now)
    // The map stays in charge until the 3D view is ready to take over.
    if (fade > 0) {
      this.renderer.shadowMap.needsUpdate = q.shadow > 0 && pop > 0.02 && this.frameNo % q.shadowEvery === 0
      this.renderer.render(this.scene, this.camera)
      if (this.quality.tick(now)) this.applyQuality()
      return fade
    }
    this.quality.rest()
    if (this.warm === 'cold' && !this.folk.owed && !this.owed && this.frameNo > 20) {
      // Shaders are built in the background while the player is still on the map...
      this.warm = 'building'
      void this.renderer.compileAsync(this.scene, this.camera).then(() => (this.warm = 'built'))
    } else if (this.warm === 'built' && !this.owed) {
      // ...and one unseen frame uploads the rest, so nothing is left to do when the switch comes.
      this.warm = 'ready'
      this.renderer.shadowMap.needsUpdate = q.shadow > 0
      const shown = this.folk.root.visible
      this.folk.root.visible = true
      this.renderer.render(this.scene, this.camera)
      this.folk.root.visible = shown
    }
    return fade
  }

  /** Where a point `up` voxels above the ground shows on screen. */
  project(x: number, y: number, up: number, dims: { w: number; h: number }) {
    const pop = voxelState.pop
    const h = this.ground.heightAt(x, y, true) * pop
    const v = this.spot.set(x, h + up, y).project(this.camera)
    return { x: ((v.x + 1) / 2) * dims.w, y: ((1 - v.y) / 2) * dims.h, ahead: v.z < 1 }
  }

  // ---------------------------------------------------------------- camera

  /**
   * The map shows the ground from straight above and everything on it from the front. A camera looking down at
   * 45 degrees, its picture stretched upright by the square root of two, shows exactly that. So the switch
   * starts there, with a lens so long it has no perspective, and eases to an ordinary camera.
   */
  private aim(cam: { x: number; y: number; zoom: number }, dims: { w: number; h: number }, pop: number) {
    const size = `${dims.w}x${dims.h}`
    if (size !== this.size) {
      this.size = size
      this.renderer.setPixelRatio(Math.min(this.quality.now.dpr, devicePixelRatio || 1))
      this.renderer.setSize(dims.w, dims.h, true)
    }
    const pitch = THREE.MathUtils.lerp(45, 37, pop) * THREE.MathUtils.DEG2RAD
    const stretch = THREE.MathUtils.lerp(Math.SQRT2, 1, pop)
    const fov = THREE.MathUtils.lerp(0.6, 26, pop)
    const yaw = (-0.42 + voxelState.userYaw) * pop
    voxelState.yaw = yaw
    voxelState.squash = Math.sin(pitch) * stretch
    const tall = dims.h / (cam.zoom * stretch)
    const dist = tall / 2 / Math.tan((fov * THREE.MathUtils.DEG2RAD) / 2)
    const lift = this.ground.heightAt(cam.x, cam.y, true) * pop
    const c = this.camera
    c.fov = fov
    c.aspect = dims.w / cam.zoom / tall
    c.near = Math.max(4, dist - 1400)
    c.far = dist + 1800
    c.updateProjectionMatrix()
    const back = Math.cos(pitch) * dist
    c.position.set(cam.x + Math.sin(yaw) * back, lift + Math.sin(pitch) * dist, cam.y + Math.cos(yaw) * back)
    c.lookAt(cam.x, lift, cam.y)
    c.updateMatrixWorld()

    this.look(cam, dims, pop, yaw, lift)

    voxelState.pick = (sx, sy) => {
      const ray = new THREE.Vector3((sx / dims.w) * 2 - 1, 1 - (sy / dims.h) * 2, 0.5)
        .unproject(c)
        .sub(c.position)
      let level = lift
      let x = cam.x
      let y = cam.y
      for (let i = 0; i < 5; i++) {
        const k = (level - c.position.y) / ray.y
        x = c.position.x + ray.x * k
        y = c.position.z + ray.z * k
        level = this.ground.heightAt(x, y) * pop
      }
      return { x, y }
    }
  }

  private light(
    world: WorldState,
    cam: { x: number; y: number; zoom: number },
    dims: { w: number; h: number },
    pop: number,
    now: number,
  ) {
    const mul = uniforms.uTintMul.value.set(1, 1, 1)
    const add = uniforms.uTintAdd.value.set(0, 0, 0)
    for (const t of atmosphereTints(world, now)) {
      mul.multiplyScalar(1 - t.a)
      add.multiplyScalar(1 - t.a)
      add.x += (t.r / 255) * t.a
      add.y += (t.g / 255) * t.a
      add.z += (t.b / 255) * t.a
    }
    const night = world.is_day ? 0 : 1
    uniforms.uNight.value += (night - uniforms.uNight.value) * 0.04
    const n = uniforms.uNight.value
    const reach = Math.max(dims.w, dims.h * 1.5) / cam.zoom
    uniforms.uFocus.value.set(cam.x, cam.y, reach * 0.95, reach * 1.5)
    const s = Math.min(620, reach * 0.95)
    const dp = world.day_progress ?? 0.4
    const slide = world.is_day ? (dp - 0.35) * 1.1 : 0.2
    this.sun.position.set(cam.x - (0.62 - slide * 0.5) * 800, 900, cam.y + 420)
    this.sun.target.position.set(cam.x, 0, cam.y)
    this.sun.intensity = Math.PI * THREE.MathUtils.lerp(0.78, 0.5, n)
    this.sun.color.setRGB(1, THREE.MathUtils.lerp(0.95, 0.9, n), THREE.MathUtils.lerp(0.84, 1, n))
    this.sky.intensity = Math.PI * 0.44
    this.sky.color.setRGB(0.86, 0.93, 1.08)
    const sc = this.sun.shadow.camera
    if (Math.abs(sc.right - s) > 12) {
      sc.left = sc.bottom = -s
      sc.right = sc.top = s
      sc.near = 100
      sc.far = 2600
      sc.updateProjectionMatrix()
    }
    const flash = lightningFlash(world, Date.now(), {
      cx: cam.x - (world.grid.origin_x ?? 0) * TILE,
      cy: cam.y - (world.grid.origin_y ?? 0) * TILE,
      hw: dims.w / cam.zoom / 2,
      hh: dims.h / cam.zoom / 2,
    })
    uniforms.uFlash.value = flash * 0.55
    if (!this.quality.now.lights) return

    // The nearest fires light what is round them.
    const props = exposedLayer('props')?.layer
    const near: { d: number; x: number; y: number }[] = []
    if (props && pop > 0.05)
      for (let i = 0; i < props.count; i++) {
        if (props.flags[i] & (SPRITE_UNTEXTURED | SPRITE_HIDDEN) || props.w[i] > 14) continue
        near.push({ d: Math.hypot(props.x[i] - cam.x, props.y[i] - cam.y), x: props.x[i], y: props.y[i] })
      }
    for (const f of this.flames.fires) near.push({ d: Math.hypot(f.x - cam.x, f.y - cam.y), ...f })
    for (const m of this.mouths) near.push({ d: Math.hypot(m.x - cam.x, m.z - cam.y), x: m.x, y: m.z })
    near.sort((a, b) => a.d - b.d)
    this.fires.forEach((l, i) => {
      const f = near[i]
      if (!f || f.d > reach) {
        l.intensity = 0
        return
      }
      l.position.set(f.x, this.ground.heightAt(f.x, f.y) * pop + 9, f.y + 3)
      l.intensity = pop * (8 + n * 46) * (0.9 + Math.sin(now * 0.011 + i * 2.1) * 0.1)
    })
  }

  /** Works out the patch of ground in view, only once the camera has moved enough to matter. */
  private look(
    cam: { x: number; y: number; zoom: number },
    dims: { w: number; h: number },
    pop: number,
    yaw: number,
    level: number,
  ) {
    const v = this.view
    const key = `${Math.round(Math.log(cam.zoom) * 14)}|${Math.round(yaw * 14)}|${dims.w}x${dims.h}|${Math.round(level / 20)}`
    if (key === v.key && Math.hypot(cam.x - v.x, cam.y - v.y) < SLACK) return
    v.key = key
    v.stamp++
    v.x = cam.x
    v.y = cam.y
    v.c = Math.cos(yaw)
    v.s = Math.sin(yaw)
    const p = this.camera.position
    const edge = (ny: number) => {
      const ray = new THREE.Vector3(1, ny, 0.5).unproject(this.camera).sub(p)
      // The far edge meets the low ground, the near edge the high.
      const k = ((ny > 0 ? 0 : level + 40 * pop) - p.y) / Math.min(-0.01, ray.y)
      const x = p.x + ray.x * k - cam.x
      const y = p.z + ray.z * k - cam.y
      return { across: Math.abs(x * v.c - y * v.s), down: x * v.s + y * v.c }
    }
    const far = edge(1)
    const near = edge(-1)
    v.far = far.down
    v.near = Math.max(near.down, dims.h / cam.zoom / 3)
    v.wFar = far.across
    v.wNear = near.across
  }

  /** Whether something at a map point, reaching `m` pixels round itself, can show (or throw a shadow) on screen. */
  private inView(x: number, y: number, m: number): boolean {
    const v = this.view
    const dx = x - v.x
    const dy = y - v.y
    const d = dx * v.s + dy * v.c
    const pad = m + SLACK * 1.3
    if (d < v.far * 1.06 - pad || d > v.near * 1.06 + pad * 1.4) return false
    const t = Math.max(0, Math.min(1, (d - v.far) / Math.max(1, v.near - v.far)))
    return Math.abs(dx * v.c - dy * v.s) < (v.wFar + (v.wNear - v.wFar) * t) * 1.06 + pad
  }

  // ---------------------------------------------------------------- clicks

  /**
   * What the picture shows at a point: the few pixels round it are drawn once more with every pixel saying what
   * it is. So a click means exactly what the player sees, whoever stands behind what.
   */
  probe(sx: number, sy: number, reach = 5): VoxelHit | null {
    const n = reach * 2 + 1
    // Half floats count people exactly only up to 2048, so they are for devices that cannot do better.
    const full = this.renderer.extensions.has('EXT_color_buffer_float')
    let target = this.pickTargets.get(n)
    if (!target) {
      target = new THREE.WebGLRenderTarget(n, n, {
        type: full ? THREE.FloatType : THREE.HalfFloatType,
        minFilter: THREE.NearestFilter,
        magFilter: THREE.NearestFilter,
      })
      this.pickTargets.set(n, target)
    }
    const at = pickUniforms.uAt.value.set(Math.round(this.view.x), Math.round(this.view.y))
    const own = new Map<THREE.Mesh, THREE.Material | THREE.Material[]>()
    const wear = (mesh: THREE.Mesh, m: THREE.Material) => {
      own.set(mesh, mesh.material)
      mesh.material = m
    }
    const shown = [
      this.effects.root,
      this.weather.mesh,
      this.flames.mesh,
      this.plumes.mesh,
      this.sprouts.mesh,
      this.folk.root,
    ].map((o) => [o, o.visible] as const)
    for (const [o] of shown) o.visible = false
    this.folk.root.visible = true
    const blobs = this.folk.root.children[0]
    const blobsShown = blobs.visible
    blobs.visible = false
    for (const o of this.folk.root.children) if (o !== blobs) wear(o as THREE.Mesh, this.folk.pickMaterial)
    wear(this.land, this.pickers.ground)
    const spriteFolk: THREE.Object3D[] = []
    for (const b of this.batches.values()) {
      if (!b.mesh.visible) continue
      const as = b.mesh.userData.as as string
      if (as === 'people') {
        b.mesh.visible = false
        spriteFolk.push(b.mesh)
      } else {
        const { building, cones, other } = this.pickers
        wear(b.mesh, as === 'buildings' ? building : as === 'cones' ? cones : other)
      }
    }
    const r = this.renderer
    r.shadowMap.needsUpdate = false
    this.camera.setViewOffset(this.dims.w, this.dims.h, sx - reach - 0.5, sy - reach - 0.5, n, n)
    r.setClearColor(0, 0)
    r.setRenderTarget(target)
    r.clear()
    r.render(this.scene, this.camera)
    const read = full ? new Float32Array(n * n * 4) : new Uint16Array(n * n * 4)
    r.readRenderTargetPixels(target, 0, 0, n, n, read)
    r.setRenderTarget(null)
    r.setClearColor(uniforms.uFog.value, 1)
    this.camera.clearViewOffset()
    for (const [mesh, m] of own) mesh.material = m
    for (const [o, v] of shown) o.visible = v
    blobs.visible = blobsShown
    for (const o of spriteFolk) o.visible = true

    const get = (px: number, py: number, k: number) => {
      const v = read[(py * n + px) * 4 + k]
      return full ? v : THREE.DataUtils.fromHalfFloat(v)
    }
    let person: string | null = null
    let best = Infinity
    for (let y = 0; y < n; y++)
      for (let x = 0; x < n; x++) {
        const id = Math.round(get(x, y, 3))
        const d = Math.hypot(x - reach, y - reach)
        if (id > 0 && d <= reach && d < best) {
          best = d
          person = this.folk.ids[id - 1] ?? null
        }
      }
    if (!get(reach, reach, 3)) {
      const p = voxelState.pick?.(sx, sy)
      return p ? { person, x: p.x, y: p.y, groundX: p.x, groundY: p.y } : null
    }
    const x = at.x + get(reach, reach, 0)
    return { person, x, y: at.y + get(reach, reach, 1), groundX: x, groundY: at.y + get(reach, reach, 2) }
  }

  /** Whether the land hides a point `up` voxels above the ground from the camera. */
  hidden(x: number, y: number, up: number): boolean {
    const pop = voxelState.pop
    if (pop < 0.3) return false
    const p = this.camera.position
    const from = this.ground.heightAt(x, y, true) * pop + up
    const run = Math.hypot(p.x - x, p.z - y)
    const climb = (p.y - from) / run
    for (let d = 12; d < 220; d += 8) {
      const k = d / run
      if (this.ground.heightAt(x + (p.x - x) * k, y + (p.z - y) * k) * pop > from + climb * d + 2) return true
    }
    return false
  }

  // ---------------------------------------------------------------- things

  private place(world: WorldState) {
    if (this.buildings.list !== world.buildings) {
      this.buildings.list = world.buildings
      this.buildings.byId = new Map((world.buildings ?? []).map((b) => [b.id, b]))
    }
    const byId = this.buildings.byId
    this.group('trees', false, () => ({ shape: 'tree', depth: 0, glow: 0 }))
    this.group('buildings', false, (layer, i) => {
      const b = byId.get(layer.ids[i])
      const kind = b ? normKind(b.kind) : ''
      const [, fh] = b ? resolveBuildingFootprint(b) : [1, 1]
      if (LYING.test(kind)) return { shape: STANDING.test(kind) ? 'planted' : 'relief', depth: -1, glow: 0 }
      if (LATHE.test(kind)) return { shape: 'lathe', depth: 0, glow: 1 }
      if (SQUARE.test(kind)) return { shape: 'square', depth: 0, glow: 1 }
      return { shape: 'extrude', depth: Math.max(3, fh * TILE - 1), glow: 1 }
    })
    this.group('props', false, (layer, i) =>
      layer.w[i] > 14 ? { shape: 'extrude', depth: 9, glow: 1 } : { shape: 'lathe', depth: 0, glow: 2 },
    )
    this.group('afloat', false, () => ({ shape: 'extrude', depth: 7, glow: 0 }))
    this.group('animals', true, (layer, i) => ({
      shape: 'extrude',
      depth: Math.max(2, Math.min(6, Math.round(layer.h[i] * 0.4))),
      glow: 0,
      flip: (layer.flags[i] & SPRITE_FLIP_X) !== 0,
    }))
    // At the switch people are their own sprites, cut out; as the land rises they turn into solid figures.
    const folk = peopleLabelSource()?.orgs.length ?? 0
    const morphing = uniforms.uMorph.value < 1
    const flat = (layer: SpriteLayer, i: number): ModelSpec => ({
      shape: 'extrude',
      depth: layer.atlas[i] === 1 ? 7 : 4,
      glow: 0,
      flip: (layer.flags[i] & SPRITE_FLIP_X) !== 0,
    })
    this.group('people', true, (layer, i) => (i < folk && morphing ? flat(layer, i) : null))
    this.group('people', true, (layer, i) => (i < folk ? null : flat(layer, i)), 'rafts')
    if (this.models.size > 1400) this.prune()
  }

  /** Cars, carts, caravans and trains, each a solid pointing the way it goes, once people are solid too. */
  private traffic(now: number) {
    let g = this.groups.get('traffic')
    if (!g) this.groups.set('traffic', (g = { key: '', used: new Set() }))
    for (const k of g.used) this.batches.get(k)!.n = 0
    const used = new Set<string>()
    const put = (id: string, make: () => VoxelModel, x: number, z: number, level: number) => {
      let model = this.models.get(id)
      if (!model) this.models.set(id, (model = make()))
      const batch = this.batch(id, model, true, 'traffic')
      this.m4.setPosition(x, 0, z)
      batch.mesh.setMatrixAt(batch.n, this.m4)
      batch.ground.setX(batch.n++, level)
      used.add(id)
    }
    const pop = voxelState.pop
    if (uniforms.uMorph.value > 0.15)
      for (const name of ['fx-lanes', 'fx-traffic'])
        for (const r of exposedLayer(name)?.anchors?.rides ?? []) {
          if (!this.inView(r.x, r.y, 50)) continue
          const step = !!r.moving && Math.floor(now / 190 + r.x * 0.1) % 2 === 1
          const level = this.ground.heightAt(r.x, r.y, true)
          this.m4.makeRotationY(-r.dir)
          put(rideKey(r, step), () => buildRide(r, step), r.x, r.y, level)
          if (r.kind !== 'train' || !r.steam || !r.moving) continue
          for (let k = 0; k < 6; k++) {
            const age = (now / 1500 + k / 6) % 1
            const size = (1.2 + age * 2.6) * Math.min(1, (1 - age) * 3)
            const back = 3.8 - age * 24
            this.m4.makeScale(size, size, size)
            put(
              'ride|puff',
              buildPuff,
              r.x + Math.cos(r.dir) * back,
              r.y + Math.sin(r.dir) * back,
              level + (12 + age * 13) * Math.max(0.01, pop),
            )
          }
        }
    for (const k of new Set([...g.used, ...used])) {
      const b = this.batches.get(k)!
      b.mesh.count = b.n
      b.mesh.visible = b.n > 0
      b.mesh.instanceMatrix.needsUpdate = b.ground.needsUpdate = true
    }
    g.used = used
  }

  /** The volcanoes and vents of the region, each its own solid, and where they smoke. */
  private volcanoes(world: WorldState, now: number) {
    const ground = this.ground
    // Vents open and close with the ground, which is looked over a few times a second at most.
    const key = `${ground.revision}|${Math.floor(now / 1000)}`
    if (key === this.conesKey) return
    this.conesKey = key
    let g = this.groups.get('cones')
    if (!g) this.groups.set('cones', (g = { key: '', used: new Set() }))
    for (const k of g.used) this.batches.get(k)!.n = 0
    const used = new Set<string>()
    const put = (id: string, make: () => VoxelModel, x: number, z: number, foot: number) => {
      let model = this.models.get(id)
      if (!model) this.models.set(id, (model = make()))
      const batch = this.batch(id, model, false, 'cones')
      // At the switch it is as flat as its picture, standing on the picture's foot.
      batch.mesh.setMatrixAt(batch.n, this.m4.makeTranslation(x, 0, foot))
      batch.ground.setX(batch.n++, ground.levelAt(x, z))
      used.add(id)
    }
    this.mouths = mouthsOf(world, ground.region, ground.cones)
    for (const c of ground.cones) {
      const seed = Math.abs(Math.round(c.x * 7 + c.z * 3)) % 89
      const make = () => {
        const m = buildCone(c, seed)
        m.geometry.translate(0, 0, c.z - c.foot)
        return m
      }
      put(`cone|${c.id}|${c.erupting}`, make, c.x, c.z, c.foot)
    }
    for (const m of this.mouths) if (m.size < 1) put('cone|vent', () => buildCone(VENT, 5, 1), m.x, m.z, m.z)
    for (const k of new Set([...g.used, ...used])) {
      const b = this.batches.get(k)!
      b.mesh.count = b.n
      b.mesh.visible = b.n > 0
      b.mesh.instanceMatrix.needsUpdate = b.ground.needsUpdate = true
    }
    g.used = used
    this.plumes.update(this.mouths, (x, y) => ground.heightAt(x, y))
  }

  /** Which version of a still thing to draw: '' as the map shows it, '+l' without ink lines, '+c' in big voxels. */
  private lod(name: string): string {
    const pop = voxelState.pop
    const { coarse } = this.quality.now
    if (name === 'trees' && pop > 0.12 && (coarse === 'always' || (coarse === 'far' && pop < 0.95)))
      return '+c'
    return pop > 0.52 && name !== 'props' ? '+l' : ''
  }

  private model(key: string, layer: SpriteLayer, i: number, spec: ModelSpec): VoxelModel | null {
    const hit = this.models.get(key)
    if (hit) return hit
    if (performance.now() > this.carveUntil) {
      this.owed = true
      return null
    }
    const s = cellSource(layer, i)
    if (!s) return null
    const ctx = s.canvas.getContext('2d') as CanvasRenderingContext2D | null
    if (!ctx) return null
    const made = buildModel(ctx.getImageData(s.sx, s.sy, s.fw, s.fh), spec)
    this.models.set(key, made)
    return made
  }

  /** Mirrors one map layer: every sprite on it becomes an instance of its solid. */
  private group(name: string, moving: boolean, specOf: SpecOf, as = name) {
    const src = exposedLayer(name)
    if (!src) return
    const { layer } = src
    const epoch = src.epoch()
    let g = this.groups.get(as)
    if (!g) this.groups.set(as, (g = { key: '', used: new Set() }))
    const yaw = moving ? voxelState.yaw : 0
    const lod = moving ? '' : this.lod(name)
    const key = `${layer.version}|${epoch}|${this.ground.revision}|${layer.count}|${yaw.toFixed(3)}|${this.view.stamp}|${lod}`
    if (g.key === key) return
    const { c0, r0, c1, r1 } = this.ground.region
    const X0 = c0 * TILE
    const X1 = c1 * TILE
    const Y0 = r0 * TILE
    const Y1 = r1 * TILE
    for (const k of g.used) this.batches.get(k)!.n = 0
    const used = new Set<string>()
    let missing = false
    for (let i = 0; i < layer.count; i++) {
      const f = layer.flags[i]
      if (f & (SPRITE_HIDDEN | SPRITE_UNTEXTURED) || (layer.color[i] & 255) < 40) continue
      // Walker layers also hold copies of what stands in front of people on the flat map.
      if (moving && layer.ids[i] < 0) continue
      const x = layer.x[i]
      const y = layer.y[i]
      if (x < X0 || x > X1 || y < Y0 || y > Y1) continue
      if (!this.inView(x, y, layer.h[i] * 1.3 + 34)) continue
      const spec = specOf(layer, i)
      if (!spec) continue
      let id = `${as}|${epoch}|${layer.atlas[i]}|${layer.frame[i]}|${spec.shape[0]}${spec.depth}${spec.flip ? 'f' : ''}`
      const want = spec.depth < 0 ? { ...spec, depth: 1 } : spec
      let model: VoxelModel | null = null
      if (lod) {
        const better = id + lod
        model = this.model(better, layer, i, { ...want, lean: true, coarse: lod === '+c' })
        if (model) id = better
        else missing = true
      }
      // Until its lighter version is carved, the full one stands in.
      model ??= this.model(id, layer, i, want)
      if (!model) {
        missing = true
        continue
      }
      if (model.empty) continue
      const foot = y - layer.h[i] / 2 + model.baseRow
      const batch = this.batch(id, model, moving, as)
      if (spec.depth < 0) {
        // Drawn from above: tip it over so it lies on its plot.
        this.m4.makeRotationX(-Math.PI / 2)
        this.m4.setPosition(x, 0.3, foot)
      } else if (yaw) this.m4.makeRotationY(yaw).setPosition(x, 0, foot)
      else this.m4.makeTranslation(x, 0, foot)
      batch.mesh.setMatrixAt(batch.n, this.m4)
      batch.ground.setX(batch.n, this.ground.heightAt(x, foot - 2, moving))
      batch.n++
      used.add(id)
    }
    for (const k of new Set([...g.used, ...used])) {
      const b = this.batches.get(k)!
      b.mesh.count = b.n
      b.mesh.visible = b.n > 0
      b.seen = this.frameNo
      b.mesh.instanceMatrix.needsUpdate = true
      b.ground.needsUpdate = true
    }
    g.used = used
    g.key = missing ? '' : key
  }

  private batch(id: string, model: VoxelModel, moving: boolean, as: string): Batch {
    const old = this.batches.get(id)
    if (old && old.n < old.mesh.instanceMatrix.count) return old
    const cap = old ? old.mesh.instanceMatrix.count * 2 : moving ? 8 : 4
    const geometry = new THREE.BufferGeometry()
    for (const [k, a] of Object.entries(model.geometry.attributes)) geometry.setAttribute(k, a)
    geometry.setIndex(model.geometry.getIndex())
    const ground = new THREE.InstancedBufferAttribute(new Float32Array(cap), 1)
    geometry.setAttribute('aGround', ground)
    const mesh = new THREE.InstancedMesh(geometry, as === 'people' ? this.spriteFolk : this.material, cap)
    mesh.userData.as = as
    mesh.customDepthMaterial = this.depth
    mesh.castShadow = mesh.receiveShadow = true
    mesh.frustumCulled = false
    const next: Batch = { mesh, ground, n: 0, seen: this.frameNo }
    if (old) {
      ;(mesh.instanceMatrix.array as Float32Array).set(old.mesh.instanceMatrix.array as Float32Array)
      ;(ground.array as Float32Array).set(old.ground.array as Float32Array)
      next.n = old.n
      this.scene.remove(old.mesh)
      old.mesh.dispose()
      retire(old.mesh.geometry, Object.keys(model.geometry.attributes))
    }
    this.scene.add(mesh)
    this.batches.set(id, next)
    return next
  }

  private prune() {
    for (const [id, b] of this.batches) {
      if (b.mesh.visible) continue
      this.scene.remove(b.mesh)
      b.mesh.dispose()
      b.mesh.geometry.dispose()
      this.batches.delete(id)
      this.models.get(id)?.geometry.dispose()
      this.models.delete(id)
      for (const g of this.groups.values()) g.used.delete(id)
    }
  }
}
