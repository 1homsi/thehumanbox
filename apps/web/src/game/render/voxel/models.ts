import * as THREE from 'three'
import { faceCorners, meshVoxels } from './mesher'

/** How a flat sprite becomes a solid. */
export interface ModelSpec {
  /** 'relief' and 'planted' are plots drawn from above: they lie down, with what is on them raised. */
  shape: 'extrude' | 'lathe' | 'square' | 'tree' | 'relief' | 'planted'
  /** Voxels deep (extrude only). */
  depth: number
  /** 0 none, 1 lit windows at night, 2 always bright (fire). */
  glow: 0 | 1 | 2
  /** Close up the ink outline is gone, so its colours need not be kept: fewer, larger faces. */
  lean?: boolean
  /** Voxels twice the size. */
  coarse?: boolean
  /** Mirrored left to right. */
  flip?: boolean
}

export interface VoxelModel {
  geometry: THREE.BufferGeometry
  /** Sprite column of the model's x = 0, and the row just under its lowest pixel. */
  baseRow: number
  /** Voxels high. */
  tall: number
  empty: boolean
}

/** The warm dark outline (INK): flat art needs it, solids get their edges from the light. */
const isInk = (c: number) => {
  const r = c >> 16
  const g = (c >> 8) & 255
  const b = c & 255
  return r + g + b < 135 && r >= b
}
const isLamp = (c: number) => {
  const r = c >> 16
  const g = (c >> 8) & 255
  const b = c & 255
  return r > 215 && g > 165 && b < 175 && r - b > 60
}

const lum = (c: number) => ((c >> 16) & 255) * 0.3 + ((c >> 8) & 255) * 0.59 + (c & 255) * 0.11
const isLeaf = (c: number) => ((c >> 8) & 255) >= ((c >> 16) & 255) - 6

/** Smooth 3D value noise, 0..1: leaf clumps a few voxels across. */
function clump(x: number, y: number, z: number): number {
  const h = (a: number, b: number, c: number) => {
    const n = Math.sin(a * 127.1 + b * 311.7 + c * 74.7) * 43758.5453
    return n - Math.floor(n)
  }
  const X = Math.floor(x)
  const Y = Math.floor(y)
  const Z = Math.floor(z)
  const e = (t: number) => t * t * (3 - 2 * t)
  const u = e(x - X)
  const v = e(y - Y)
  const w = e(z - Z)
  let sum = 0
  for (let i = 0; i < 8; i++) {
    const a = i & 1
    const b = (i >> 1) & 1
    const c = i >> 2
    sum += h(X + a, Y + b, Z + c) * (a ? u : 1 - u) * (b ? v : 1 - v) * (c ? w : 1 - w)
  }
  return sum
}

/** Colours of a plot that lie lower or higher than its plain ground. */
function rise(c: number): number {
  const r = (c >> 16) & 255
  const g = (c >> 8) & 255
  const b = c & 255
  if (b > r + 24 && b >= g - 12) return 1
  if (g > r && g > b) return r + g + b < 190 ? 3 : 2
  // Petals, painted wood, roofs: bright and strongly coloured.
  if (Math.max(r, g, b) - Math.min(r, g, b) > 105 || (r > 215 && g > 205 && b > 190)) return 3
  return 1
}

/**
 * A plot seen from above, raised by what is on it: hedges and kerbs stand up, water lies low. When it is
 * `planted`, each thing drawn standing on it (a vine, a headstone, a parked car) stands on its lowest row.
 */
function plotColumns(px: Int32Array, w: number, h: number, planted: boolean) {
  const count = new Map<number, number>()
  for (const c of px) if (c) count.set(c, (count.get(c) ?? 0) + 1)
  const base = [...count].sort((a, b) => b[1] - a[1])[0]?.[0] ?? 0
  const baseAt = px.indexOf(base) + 1
  const high = new Uint8Array(w * h)
  const owner = new Map<number, number>()
  let tall = 2
  const edge = (x: number, y: number) =>
    !px[y * w + x - 1] || !px[y * w + x + 1] || !px[(y - 1) * w + x] || !px[(y + 1) * w + x] || x === 0
  for (let i = 0; i < px.length; i++) {
    if (!px[i]) continue
    const kerb = edge(i % w, (i / w) | 0)
    high[i] = planted ? (kerb ? 3 : 1) : Math.max(kerb ? 2 : 1, rise(px[i]))
    tall = Math.max(tall, high[i])
  }
  const standing = new Uint8Array(w * h)
  if (planted) {
    const seen = new Uint8Array(w * h)
    for (let start = 0; start < px.length; start++) {
      if (!px[start] || seen[start] || px[start] === base || high[start] === 3) continue
      const mark = [start]
      seen[start] = 1
      let l = w
      let r = 0
      let t = h
      let b = 0
      for (let k = 0; k < mark.length; k++) {
        const x = mark[k] % w
        const y = (mark[k] / w) | 0
        l = Math.min(l, x)
        r = Math.max(r, x)
        t = Math.min(t, y)
        b = Math.max(b, y)
        for (const n of [mark[k] - 1, mark[k] + 1, mark[k] - w, mark[k] + w])
          if (px[n] && !seen[n] && px[n] !== base && high[n] !== 3) {
            seen[n] = 1
            mark.push(n)
          }
      }
      const wide = r - l + 1
      const up = b - t + 1
      // Paths, painted lines and sandpits are part of the ground.
      if (
        up > 11 ||
        wide > 14 ||
        wide === 1 ||
        up < 2 ||
        (mark.length > 30 && mark.length > wide * up * 0.85)
      )
        continue
      const deep = Math.max(2, Math.min(4, Math.round(wide * 0.6)))
      for (const i of mark) {
        standing[i] = 1
        const z = b - ((i / w) | 0) + 1
        tall = Math.max(tall, z + 1)
        for (let d = 0; d < deep && b - d >= 0; d++) owner.set(((b - d) * w + (i % w)) * 32 + z, i + 1)
      }
    }
  }
  return {
    tall,
    /** Index of the pixel that colours the voxel `z` up over (x, y), plus one; 0 when there is none. */
    at: (x: number, y: number, z: number): number => {
      const i = y * w + x
      if (!px[i]) return 0
      if (z < high[i]) return standing[i] ? baseAt : i + 1
      return owner.get(i * 32 + z) ?? 0
    },
  }
}

/** Sprite pixels to a solid. Its front face, seen square on, is the sprite pixel for pixel. */
export function buildModel(img: ImageData, spec: ModelSpec): VoxelModel {
  const { width: w, height: h, data } = img
  // 0 is empty, else 0x1RRGGBB.
  const px = new Int32Array(w * h)
  let x0 = w
  let x1 = -1
  let y0 = h
  let y1 = -1
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const sx = spec.flip ? w - 1 - x : x
      const o = (y * w + sx) * 4
      if (data[o + 3] < 200) continue
      px[y * w + x] = 0x1000000 | (data[o] << 16) | (data[o + 1] << 8) | data[o + 2]
      if (x < x0) x0 = x
      if (x > x1) x1 = x
      if (y < y0) y0 = y
      if (y > y1) y1 = y
    }
  if (x1 < 0) return { geometry: new THREE.BufferGeometry(), baseRow: h, tall: 0, empty: true }
  const at = (x: number, y: number) => (x < 0 || y < 0 || x >= w || y >= h ? 0 : px[y * w + x])

  // What an outline pixel turns into as the model gains depth: the material beside it.
  const solid = px.slice()
  for (let y = y0; y <= y1; y++)
    for (let x = x0; x <= x1; x++) {
      const c = at(x, y)
      if (!c || !isInk(c & 0xffffff)) continue
      const edge = !at(x - 1, y) || !at(x + 1, y) || !at(x, y - 1) || !at(x, y + 1)
      if (!edge) continue
      for (const [dx, dy] of [
        [0, 1],
        [1, 0],
        [-1, 0],
        [1, 1],
        [-1, 1],
        [0, -1],
        [0, 2],
      ]) {
        const n = at(x + dx, y + dy)
        if (n && !isInk(n & 0xffffff)) {
          solid[y * w + x] = n
          break
        }
      }
    }

  // A lit window is a small bright patch; a broad one is a thatched roof or a yellow wall.
  const lamp = (src: number) => {
    const x = (src - 1) % w
    const y = Math.floor((src - 1) / w)
    const run = (dx: number, dy: number) => {
      let n = 0
      while (
        n < 5 &&
        at(x + dx * (n + 1), y + dy * (n + 1)) &&
        isLamp(at(x + dx * (n + 1), y + dy * (n + 1)) & 0xffffff)
      )
        n++
      return n
    }
    return isLamp(at(x, y) & 0xffffff) && run(1, 0) + run(-1, 0) < 3 && run(0, 1) + run(0, -1) < 4
  }

  const W = x1 - x0 + 1
  const H = y1 - y0 + 1
  // A tree: which rows are bare trunk (from the ground up), the crown's leaf tones, and how far the crown
  // rises off the ground as the model gains depth, so the trunk the flat sprite hides comes into view.
  let trunk = 0
  let lift = 0
  /** Column of a trunk that is a bare pole up to the leaves, or -1. */
  let post = -1
  const tones: number[] = []
  if (spec.shape === 'tree') {
    const leaves: number[] = []
    let crown = false
    for (let y = y1; y >= y0; y--) {
      let leaf = 0
      let wood = 0
      for (let x = x0; x <= x1; x++) {
        const c = at(x, y) & 0xffffff
        if (!at(x, y) || isInk(c)) continue
        if (isLeaf(c)) {
          leaf++
          leaves.push(c)
        } else wood++
      }
      if (!crown && leaf > wood && leaf > 2) crown = true
      if (!crown) trunk++
    }
    if (crown) {
      leaves.sort((a, b) => lum(a) - lum(b))
      for (const f of [0.08, 0.3, 0.55, 0.78, 0.95]) tones.push(leaves[Math.floor(f * (leaves.length - 1))])
      // An umbrella of leaves on a thin stem stands well clear of the ground.
      if (trunk > 5 && W > H * 1.1) {
        lift = 9
        for (let x = x0; x <= x1 && post < 0; x++) if (at(x, y1 - 2)) post = x
      } else if (trunk > 0) lift = W > H * 0.8 ? Math.max(2, Math.round(H * 0.22)) : 2
    } else trunk = 0
  }
  const isTree = tones.length > 0
  const round = W > H * 0.8
  /** Whether a sprite pixel belongs to the crown: every crown row, and leaves hanging beside the trunk. */
  const inCrown = (src: number) => {
    if (!isTree || !src) return false
    if (y1 - Math.floor((src - 1) / w) >= trunk) return true
    const c = solid[src - 1] & 0xffffff
    return isLeaf(c) || isInk(c)
  }
  const plot =
    spec.shape === 'relief' || spec.shape === 'planted'
      ? plotColumns(px, w, h, spec.shape === 'planted')
      : null
  // A bare tree is branches: a thin slab, not a drum.
  const D = plot
    ? plot.tall
    : Math.max(1, spec.shape === 'extrude' ? spec.depth : spec.shape === 'tree' && !isTree ? 2 : W)
  // Voxel (x, y up, z back to front): index of the sprite pixel that colours it, plus one.
  const vox = new Int32Array(W * H * D)
  if (plot)
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++)
        for (let z = 0; z < D; z++) {
          const src = plot.at(x, y, z)
          if (src) vox[((y1 - y) * D + z) * W + (x - x0)] = src
        }
  for (let r = 0; r < H && !plot; r++) {
    const sy = y1 - r
    let l = -1
    let rr = -1
    for (let x = x0; x <= x1; x++)
      if (at(x, sy)) {
        if (l < 0) l = x
        rr = x
      }
    if (l < 0) continue
    // A trunk one pixel thin on the map is a post two by two.
    if (post >= 0 && r < trunk) l = rr = post
    const thin = isTree && r < trunk && rr === l && l < x1
    if (thin) rr++
    const mid = (l + rr) / 2
    const rad = (rr - l) / 2 + 0.35
    const zc = (D - 1) / 2
    for (let x = l; x <= rr; x++) {
      if (!at(x, sy) && !thin) continue
      const dx = x - mid
      for (let z = 0; z < D; z++) {
        const dz = z - zc
        let src = sy * w + (thin ? l : x)
        if (isTree) {
          if (r < trunk) {
            if (Math.abs(dz) > (inCrown(src + 1) ? 0.5 : Math.max(1, Math.min(rad, 1.6)))) continue
          } else if (Math.abs(dz) > 0.5) {
            // Round in plan, with the outline broken into lobes. The middle slice keeps the sprite's outline.
            const k = 0.74 + 0.42 * clump(x * 0.24 + 5, r * 0.24, z * 0.24)
            if (dx * dx + dz * dz > rad * rad * Math.min(1, k * k)) continue
          }
        } else if (spec.shape === 'lathe') {
          if (dx * dx + dz * dz > rad * rad) continue
          // Round the back and sides the sprite's own columns turn with the solid.
          const front = Math.sqrt(Math.max(0, rad * rad - dx * dx))
          if (dz < front - 1.01) {
            const tx = Math.round(mid + dz)
            if (at(tx, sy)) src = sy * w + tx
          }
        } else if (spec.shape === 'square') {
          if (Math.abs(dz) > rad) continue
          if (Math.abs(dx) >= Math.abs(dz) && dz < rad - 1) {
            const tx = Math.round(mid + dz)
            if (at(tx, sy)) src = sy * w + tx
          }
        }
        vox[(r * D + z) * W + (x - x0)] = src + 1
      }
    }
  }

  /** A leaf's tone follows its place on the crown: light on top, dark beneath, in clumps. */
  const leafTone = (x: number, y: number, z: number) => {
    const up = (y - trunk) / Math.max(1, H - trunk - 1)
    const v = up * 0.62 + (clump(x * 0.38, y * 0.38 + 9, z * 0.38) - 0.5) * (round ? 0.62 : 0.4) + 0.19
    return 0x1000000 | tones[Math.max(0, Math.min(4, Math.floor(v * 5)))]
  }
  const dims: [number, number, number] = [W, H, D]
  let get = (x: number, y: number, z: number) =>
    x < 0 || y < 0 || z < 0 || x >= W || y >= H || z >= D ? 0 : vox[(y * D + z) * W + x]
  // Far off, or on a weak device: the same solid in voxels twice the size.
  const k = spec.coarse ? 2 : 1
  if (k > 1) {
    const fine = get
    const half = new Int32Array(
      (dims[0] = (W + 1) >> 1) * (dims[1] = (H + 1) >> 1) * (dims[2] = (D + 1) >> 1),
    )
    const [w2, h2, d2] = dims
    for (let y = 0; y < h2; y++)
      for (let z = 0; z < d2; z++)
        for (let x = 0; x < w2; x++) {
          let n = 0
          let src = 0
          for (let c = 7; c >= 0; c--) {
            const f = fine(x * 2 + (c & 1), y * 2 + ((c >> 1) & 1), z * 2 + (c >> 2))
            if (f) {
              n++
              src = f
            }
          }
          half[(y * d2 + z) * w2 + x] = n >= 3 ? src : 0
        }
    get = (x, y, z) =>
      x < 0 || y < 0 || z < 0 || x >= w2 || y >= h2 || z >= d2 ? 0 : half[(y * d2 + z) * w2 + x]
  }

  const C = 0x1000000
  const pos: number[] = []
  const nor: number[] = []
  const col: number[] = []
  const col2: number[] = []
  const idx: number[] = []
  meshVoxels(
    dims,
    (x, y, z) => get(x, y, z) !== 0,
    (x, y, z, axis, sign) => {
      const src = get(x, y, z)
      const leafy = inCrown(src)
      const c2 = (leafy ? leafTone(x * k, y * k, z * k) : solid[src - 1]) & 0xffffff
      // Only the face the flat map shows keeps its ink line; roofs and sides never had one.
      const c = axis === 2 && sign > 0 && !spec.lean ? px[src - 1] & 0xffffff : c2
      // Wood under the crown stretches up to meet it.
      const flags = leafy
        ? 1
        : isTree
          ? inCrown(get(x, y + 1, z))
            ? 2
            : 0
          : spec.glow === 1 && axis !== 1 && lamp(src)
            ? 3
            : 0
      return (c * C + c2) * 4 + flags + 1
    },
    (axis, sign, x, y, z, du, dv, key) => {
      const flags = (key - 1) % 4
      const pair = Math.floor((key - 1) / 4)
      const c2 = pair % C
      const c = Math.floor(pair / C)
      const glow = spec.glow === 2 ? 255 : flags === 3 ? 128 : 0
      const b = pos.length / 3
      const { p, top } = faceCorners(axis, sign, x, y, z, du, dv)
      for (let i = 0; i < 4; i++) {
        pos.push(p[i][0] * k + x0 - w / 2, p[i][1] * k, p[i][2] * k - (plot ? 0 : D))
        nor.push(axis === 0 ? sign * 127 : 0, axis === 1 ? sign * 127 : 0, axis === 2 ? sign * 127 : 0, 0)
        col.push(c >> 16, (c >> 8) & 255, c & 255, glow)
        col2.push(
          c2 >> 16,
          (c2 >> 8) & 255,
          c2 & 255,
          flags === 1 || (flags === 2 && (axis === 1 || top[i])) ? lift : 0,
        )
      }
      idx.push(b, b + 1, b + 2, b, b + 2, b + 3)
    },
    plot ? 'back' : 'under',
  )
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
  geometry.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(nor), 4, true))
  geometry.setAttribute('aCol', new THREE.BufferAttribute(new Uint8Array(col), 4, true))
  geometry.setAttribute('aCol2', new THREE.BufferAttribute(new Uint8Array(col2), 4, true))
  geometry.setIndex(idx)
  return { geometry, baseRow: y1 + 1, tall: H + lift, empty: false }
}
