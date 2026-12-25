import * as THREE from 'three'
import type { Ride } from './anchors'
import type { VoxelModel } from './models'

/** A block: its middle along the way it travels, its underside, its middle across, then length, height, width. */
type Block = [
  x: number,
  y: number,
  z: number,
  long: number,
  high: number,
  wide: number,
  colour: number,
  glow?: 0 | 1 | 2,
]

/** Any CSS colour: tribes have theirs as `hsl(...)`. */
const hex = (c: string) => new THREE.Color(c).getHex(THREE.LinearSRGBColorSpace)
const shade = (c: number, k: number) => {
  const part = (s: number) => Math.min(255, Math.round(((c >> s) & 255) * k))
  return (part(16) << 16) | (part(8) << 8) | part(0)
}

const GLASS = 0x86c4e0
const TYRE = 0x26242c
const HUB = 0xb5bbc1
const LAMP = 0xfff0b0
const TAIL = 0xe8402f
const WOOD = 0x8a5a34
const DARK_WOOD = 0x5a3a22
const HIDE = 0x96613a
const HORN = 0xf2ead8
const SKIN = 0xe0b48a

/** Four road wheels, `w` across from side to side. */
function wheels(out: Block[], front: number, back: number, w: number, size = 2.6) {
  for (const x of [front, back])
    for (const side of [-1, 1]) {
      out.push([x, 0, side * (w / 2 - 0.35), size, size, 1.2, TYRE])
      out.push([x, size / 2 - 0.5, side * (w / 2 + 0.3), 1, 1, 0.3, HUB])
    }
}

/** A cartwheel: a cross of bars reads as round at this size. */
function cartwheel(out: Block[], x: number, z: number, d: number) {
  out.push([x, 0, z, d - 2, d, 0.8, DARK_WOOD])
  out.push([x, 1, z, d, d - 2, 0.7, DARK_WOOD])
  out.push([x, d / 2 - 0.5, z, 1, 1, 1.2, 0xc09058])
}

function ox(out: Block[], x: number, step: boolean) {
  const s = step ? 0.7 : -0.7
  for (const side of [-1, 1]) {
    out.push([x - 2.2 + s * side, 0, side * 1.1, 1.1, 2.8, 1.1, DARK_WOOD])
    out.push([x + 2.2 - s * side, 0, side * 1.1, 1.1, 2.8, 1.1, DARK_WOOD])
    out.push([x + 4.8, 6.6, side * 1.6, 0.7, 1.7, 0.7, HORN])
  }
  out.push([x, 2.6, 0, 6.6, 3.6, 3.6, HIDE])
  out.push([x + 1.8, 6.1, 0, 2.2, 0.8, 2.8, shade(HIDE, 0.85)])
  out.push([x + 4.6, 4, 0, 2.6, 2.8, 2.4, shade(HIDE, 1.1)])
  out.push([x + 6.1, 4, 0, 0.6, 1.3, 1.8, 0xd9b48c])
  out.push([x - 3.5, 3, 0, 0.5, 2.8, 0.6, DARK_WOOD])
}

function car(out: Block[], paint: number) {
  wheels(out, 4, -4, 6)
  out.push([0, 1.2, 0, 13, 2.9, 5.8, paint])
  out.push([0, 0.9, 0, 12.4, 0.5, 5, TYRE])
  out.push([-0.8, 4.1, 0, 7, 2.4, 5, GLASS])
  // Pillars and roof round the glass.
  for (const x of [-4.1, -0.8, 2.5]) out.push([x, 4.1, 0, 0.7, 2.4, 5.2, paint])
  out.push([-0.8, 6.5, 0, 7.2, 0.8, 5.3, shade(paint, 1.1)])
  for (const side of [-1, 1]) {
    out.push([6.5, 2.5, side * 2, 0.5, 1, 1.2, LAMP, 1])
    out.push([-6.5, 2.5, side * 2, 0.5, 1, 1.2, TAIL, 1])
  }
  out.push([6.6, 1.2, 0, 0.5, 0.8, 5.4, HUB])
  out.push([-6.6, 1.2, 0, 0.5, 0.8, 5.4, HUB])
}

function bus(out: Block[], paint: number) {
  wheels(out, 5.5, -5.5, 6.6, 3)
  out.push([0, 1.4, 0, 18, 3.6, 6.4, paint])
  out.push([0, 5, 0, 17.6, 3, 6, GLASS, 1])
  for (const x of [-8.6, -5, -1.6, 1.8, 5.2, 8.6]) out.push([x, 5, 0, 0.7, 3, 6.3, paint])
  out.push([0, 8, 0, 18, 1, 6.5, shade(paint, 1.12)])
  out.push([-2, 9, 0, 5, 0.7, 3.4, HUB])
  out.push([0, 3.4, 0, 18.1, 0.6, 6.6, 0xfff5dc])
  for (const side of [-1, 1]) {
    out.push([9, 2, side * 2.2, 0.5, 1, 1.3, LAMP, 1])
    out.push([-9, 2, side * 2.2, 0.5, 1, 1.3, TAIL, 1])
  }
}

function truck(out: Block[], paint: number) {
  wheels(out, 5.6, -5, 6.8, 3)
  out.push([0, 1.5, 0, 17, 1, 4.6, TYRE])
  out.push([-2.8, 2.5, 0, 11.4, 8, 7, paint])
  out.push([-2.8, 4.6, 0, 11.5, 1.2, 7.1, shade(paint, 0.72)])
  out.push([-2.8, 10.5, 0, 11, 0.5, 6.6, shade(paint, 1.15)])
  out.push([5.9, 2.5, 0, 5, 3, 6.4, 0xd8dde2])
  out.push([5.6, 5.5, 0, 4.2, 2.4, 5.8, GLASS])
  out.push([5.5, 7.9, 0, 4.6, 0.8, 6.2, 0xe8ecef])
  for (const side of [-1, 1]) out.push([8.5, 3, side * 2.2, 0.5, 1, 1.2, LAMP, 1])
}

/** A trader's wagon: goods under a cloth in the sender's colour, an ox before it and the driver behind. */
function wagon(out: Block[], cloth: number, load: number, step: boolean) {
  ox(out, 8, step)
  out.push([3.2, 3, 0, 5, 0.7, 0.7, DARK_WOOD])
  out.push([-3.5, 2.4, 0, 10, 1, 5.6, WOOD])
  for (const side of [-1, 1]) {
    out.push([-3.5, 3.4, side * 2.6, 10, 1.4, 0.5, shade(WOOD, 0.85)])
    cartwheel(out, -3.5, side * 3.3, 5)
  }
  out.push([-3.5, 3.4, 0, 9.2, 3.4, 4.6, load])
  out.push([-3.5, 6.8, 0, 9.6, 0.9, 5.2, cloth])
  out.push([-3.5, 7.7, 0, 7, 0.8, 3.4, shade(cloth, 1.12)])
  const s = step ? 0.6 : -0.6
  out.push([-12 + s, 0, -0.9, 1.3, 4, 1.2, DARK_WOOD])
  out.push([-12 - s, 0, 0.9, 1.3, 4, 1.2, DARK_WOOD])
  out.push([-12, 4, 0, 2.2, 5, 3.6, cloth])
  out.push([-12, 9, 0, 3, 3.2, 3, SKIN])
  out.push([-12.2, 11.6, 0, 3.4, 1.2, 3.4, 0x4a3020])
}

function cart(out: Block[], loaded: boolean, step: boolean) {
  ox(out, 4.6, step)
  out.push([0.4, 3, 0, 4, 0.6, 0.7, DARK_WOOD])
  out.push([-5, 2.2, 0, 7.4, 0.9, 4.8, WOOD])
  for (const side of [-1, 1]) {
    out.push([-5, 3.1, side * 2.2, 7.4, 1.5, 0.5, shade(WOOD, 0.85)])
    cartwheel(out, -5, side * 2.9, 4.4)
  }
  out.push([-8.5, 3.1, 0, 0.5, 1.5, 4.2, shade(WOOD, 0.85)])
  if (loaded) {
    out.push([-5, 3.1, 0, 6.4, 2.2, 3.8, 0xe0c050])
    out.push([-5, 5.3, 0, 4.2, 1, 2.6, 0xf0d468])
  }
}

function train(out: Block[], engine: number, wagons: number, trim: number, steam: boolean) {
  for (let i = 0; i < 3; i++) {
    const x = -10.5 - i * 11
    out.push([x, 1.8, 0, 10, 2.6, 6, wagons])
    out.push([x, 4.4, 0, 9.6, 2.4, 5.6, 0xffdf96, 1])
    for (const dx of [-4.6, -1.6, 1.6, 4.6]) out.push([x + dx, 4.4, 0, 1.2, 2.4, 6, wagons])
    out.push([x, 6.8, 0, 10.2, 0.9, 6.3, shade(wagons, 0.8)])
    out.push([x, 3.2, 0, 10.1, 0.6, 6.2, trim])
    out.push([x + 5.5, 1.6, 0, 1.2, 0.8, 1, TYRE])
    for (const dx of [-3.2, 3.2])
      for (const side of [-1, 1]) out.push([x + dx, 0, side * 2.6, 2.2, 2.2, 0.9, TYRE])
  }
  for (const dx of [-3, 0, 3]) for (const side of [-1, 1]) out.push([dx, 0, side * 2.7, 2.5, 2.5, 0.9, TYRE])
  if (steam) {
    out.push([1.2, 2, 0, 9, 4.2, 4.6, engine])
    out.push([1.2, 6.2, 0, 8.6, 0.8, 3, shade(engine, 1.25)])
    out.push([-3, 2, 0, 4, 6.4, 6, shade(engine, 1.15)])
    out.push([-3, 5.4, 0, 2.6, 2, 6.2, 0xffdf96, 1])
    out.push([-3, 8.4, 0, 5, 0.9, 6.8, trim])
    out.push([3.8, 7, 0, 1.6, 2.6, 1.6, engine])
    out.push([3.8, 9.6, 0, 2.4, 0.8, 2.4, trim])
    out.push([0.6, 7, 0, 1.4, 1.2, 1.4, trim])
    out.push([5.9, 1.2, 0, 1.2, 1.4, 5.6, trim])
  } else {
    out.push([0.4, 1.8, 0, 10.6, 5, 6, engine])
    out.push([-0.4, 6.8, 0, 9, 0.9, 5.2, shade(engine, 0.9)])
    out.push([6.1, 1.8, 0, 1.6, 3.2, 5.2, engine])
    out.push([4.6, 4.9, 0, 2.4, 1.5, 6.2, GLASS])
    out.push([0.5, 3.2, 0, 10.7, 0.7, 6.2, trim])
  }
  out.push([steam ? 5.8 : 7, 4, 0, 0.6, 1.1, 1.4, LAMP, 1])
}

/** Which model a ride needs: everything alike shares one. */
export const rideKey = (r: Ride, step: boolean) =>
  `ride|${r.kind}|${r.paint ?? ''}|${r.load ?? ''}|${r.trim ?? ''}|${r.loaded ? 1 : 0}|${
    (r.kind === 'wagon' || r.kind === 'cart') && step ? 1 : 0
  }`

export function buildRide(r: Ride, step: boolean): VoxelModel {
  const out: Block[] = []
  const paint = hex(r.paint ?? '#edaa38')
  if (r.kind === 'car') car(out, paint)
  else if (r.kind === 'bus') bus(out, paint)
  else if (r.kind === 'truck') truck(out, paint)
  else if (r.kind === 'wagon') wagon(out, paint, hex(r.load ?? '#8a6a48'), step)
  else if (r.kind === 'cart') cart(out, !!r.loaded, step)
  else train(out, paint, hex(r.load ?? '#7a4f34'), hex(r.trim ?? '#c9a043'), !!r.steam)
  return buildBlocks(out)
}

/** A puff of steam or dust, one voxel wide until it is scaled. */
export const buildPuff = () => buildBlocks([[0, -0.5, 0, 1, 1, 1, 0xdcdcdc]])

export function buildBlocks(blocks: readonly Block[]): VoxelModel {
  const pos: number[] = []
  const nor: number[] = []
  const col: number[] = []
  const col2: number[] = []
  const idx: number[] = []
  let tall = 0
  for (const [x, y, z, long, high, wide, c, glow = 0] of blocks) {
    const box = new THREE.BoxGeometry(long, high, wide).translate(x, y + high / 2, z)
    const base = pos.length / 3
    pos.push(...box.getAttribute('position').array)
    const n = box.getAttribute('normal').array
    for (let v = 0; v < 24; v++) {
      nor.push(n[v * 3] * 127, n[v * 3 + 1] * 127, n[v * 3 + 2] * 127, 0)
      col.push(c >> 16, (c >> 8) & 255, c & 255, glow === 2 ? 255 : glow * 128)
      col2.push(c >> 16, (c >> 8) & 255, c & 255, 0)
    }
    for (const k of box.getIndex()!.array) idx.push(base + k)
    tall = Math.max(tall, y + high)
  }
  const geometry = new THREE.BufferGeometry()
  geometry.setAttribute('position', new THREE.Float32BufferAttribute(pos, 3))
  geometry.setAttribute('normal', new THREE.BufferAttribute(new Int8Array(nor), 4, true))
  geometry.setAttribute('aCol', new THREE.BufferAttribute(new Uint8Array(col), 4, true))
  geometry.setAttribute('aCol2', new THREE.BufferAttribute(new Uint8Array(col2), 4, true))
  geometry.setIndex(idx)
  return { geometry, baseRow: 0, tall, empty: false }
}
