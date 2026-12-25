// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { SpriteRecorder } from '../cf/overlays/recorder'
import { flatOnly, travel, type Ride } from './anchors'
import { buildModel } from './models'
import { cropBits, standBits } from './sprouts'
import { buildRide, rideKey } from './vehicles'
import { buildCone, coneHeight } from './volcano'

const GREEN = 0x1335522
const RED = 0x1c54a4a
const SOIL = 0x16e4e30

function box(geometry: ReturnType<typeof buildRide>['geometry']) {
  geometry.computeBoundingBox()
  const { min, max } = geometry.boundingBox!
  return { long: max.x - min.x, high: max.y - min.y, wide: max.z - min.z, low: min.y }
}

describe('volcanoes', () => {
  const cone = { top: 8, base: 40, tall: 36, erupting: true }

  it('rise from nothing at the foot to a flat top', () => {
    expect(coneHeight(cone, 40)).toBe(0)
    expect(coneHeight(cone, 0)).toBe(36)
    expect(coneHeight(cone, 12)).toBeGreaterThan(coneHeight(cone, 30))
  })

  it('glow only while they erupt', () => {
    const shining = (erupting: boolean) => {
      const col = buildCone({ ...cone, erupting }, 1).geometry.getAttribute('aCol')
      for (let i = 0; i < col.count; i++) if (col.getW(i) > 0.9) return true
      return false
    }
    expect(shining(true)).toBe(true)
    expect(shining(false)).toBe(false)
  })
})

describe('vehicles', () => {
  const ride = (kind: Ride['kind'], more: Partial<Ride> = {}): Ride => ({ kind, x: 0, y: 0, dir: 0, ...more })

  it('are longer than wide, have height, and stand on the ground', () => {
    for (const kind of ['car', 'bus', 'truck', 'wagon', 'cart', 'train'] as const) {
      const b = box(buildRide(ride(kind), false).geometry)
      expect(b.long, kind).toBeGreaterThan(b.wide)
      expect(b.high, kind).toBeGreaterThan(5)
      expect(b.low, kind).toBeCloseTo(0)
    }
  })

  it('take tribe colours, which are not hex', () => {
    const col = buildRide(ride('truck', { paint: 'hsl(0, 100%, 50%)' }), false).geometry.getAttribute('aCol')
    let red = false
    for (let i = 0; i < col.count; i++) red ||= col.getX(i) > 0.99 && col.getY(i) === 0 && col.getZ(i) === 0
    expect(red).toBe(true)
  })

  it('share a model when they look alike; only what has legs steps', () => {
    expect(rideKey(ride('car', { paint: '#fff', x: 5 }), true)).toBe(
      rideKey(ride('car', { paint: '#fff' }), false),
    )
    expect(rideKey(ride('cart'), true)).not.toBe(rideKey(ride('cart'), false))
  })

  it('are told apart from what is drawn only for the flat map', () => {
    // A plain canvas knows nothing of either.
    expect(() => travel({}, ride('car'))).not.toThrow()
    expect(() => flatOnly({})).not.toThrow()
    const rides: Ride[] = []
    const hovers: number[] = []
    travel({ ride: (r: Ride) => rides.push(r), hover: (h: number) => hovers.push(h) }, ride('bus'))
    expect(rides).toHaveLength(1)
    expect(hovers).toEqual([-1])
    expect(typeof SpriteRecorder.prototype.ride).toBe('function')
  })
})

describe('small things on the land', () => {
  it('stand on their own lowest row, each mark by itself', () => {
    // A mushroom (cap over stem) and, apart from it, a single pebble.
    const px = new Int32Array(8 * 4)
    for (const x of [0, 1, 2]) px[8 + x] = RED
    px[16 + 1] = GREEN
    px[7] = GREEN
    const bits = standBits(px, 8, 4)
    const stem = bits.find((b) => b[6] === GREEN && b[0] === 1)!
    const cap = bits.find((b) => b[6] === RED)!
    expect(stem.slice(1, 3)).toEqual([0, 2])
    expect(cap[1]).toBeGreaterThan(stem[1])
    expect(cap[5]).toBeGreaterThan(stem[5])
    expect(bits.find((b) => b[0] === 7)!.slice(1, 3)).toEqual([0, 0])
  })

  it('raise the crop and leave the soil flat', () => {
    const px = new Int32Array(64).fill(SOIL)
    px[8 * 1 + 2] = px[8 * 2 + 2] = 0x16a8344
    const bits = cropBits(px, 8, 8)
    expect(bits).toHaveLength(1)
    expect(bits[0].slice(0, 5)).toEqual([2, 0, 2, 1, 4])
    expect(cropBits(new Int32Array(64).fill(SOIL), 8, 8)).toEqual([])
  })
})

describe('plots seen from above', () => {
  const plot = (paint: (x: number, y: number) => number, shape: 'relief' | 'planted') => {
    const data = new Uint8ClampedArray(12 * 12 * 4)
    for (let y = 0; y < 12; y++)
      for (let x = 0; x < 12; x++) {
        const c = paint(x, y)
        data.set([c >> 16, (c >> 8) & 255, c & 255, 255], (y * 12 + x) * 4)
      }
    const m = buildModel({ width: 12, height: 12, data } as ImageData, { shape, depth: 1, glow: 0 })
    m.geometry.computeBoundingBox()
    return m.geometry.boundingBox!.max.z
  }
  const grass = 0x6a9a4a

  it('raise a hedge and stand up what is planted', () => {
    const edge = (x: number, y: number) => x === 0 || y === 0 || x === 11 || y === 11
    expect(plot((x, y) => (edge(x, y) ? 0x1f4a2a : grass), 'relief')).toBe(3)
    // A headstone three wide and five tall.
    const stone = (x: number, y: number) => x > 3 && x < 7 && y > 3 && y < 9
    expect(plot((x, y) => (stone(x, y) ? 0x909090 : grass), 'planted')).toBeGreaterThanOrEqual(5)
  })
})
