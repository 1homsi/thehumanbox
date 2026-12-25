import { afterEach, describe, expect, it, vi } from 'vitest'
import type { SpriteLayer } from 'xipjs'
import { anchor, AnchorTrack, hover, unanchor } from './anchors'
import {
  exposedLayer,
  exposeLayer,
  mapToScreen,
  uncover,
  restWhenCovered,
  voxelDelta,
  voxelRegion,
  voxelState,
  REGION_H,
  REGION_W,
} from './bridge'
import { faceCorners, meshVoxels } from './mesher'
import { LEVELS, QualityControl } from './quality'

afterEach(() => {
  Object.assign(voxelState, { pop: 0, yaw: 0, squash: 1, off: false, project: null })
})

describe('meshVoxels', () => {
  const faces = (
    dims: [number, number, number],
    solid: (x: number, y: number, z: number) => boolean,
    key = () => 1,
  ) => {
    const out: number[][] = []
    meshVoxels(
      dims,
      (x, y, z) => x >= 0 && y >= 0 && z >= 0 && x < dims[0] && y < dims[1] && z < dims[2] && solid(x, y, z),
      key,
      (...f) => out.push(f),
    )
    return out
  }

  it('joins a plain box into one face per side and leaves out the underside', () => {
    expect(faces([4, 3, 2], () => true)).toHaveLength(5)
  })

  it('covers exactly the open faces, whatever the shape', () => {
    const solid = (x: number, y: number, z: number) => (x * 7 + y * 5 + z * 3) % 4 !== 0
    const dims: [number, number, number] = [6, 5, 4]
    const full = (x: number, y: number, z: number) =>
      x >= 0 && y >= 0 && z >= 0 && x < 6 && y < 5 && z < 4 && solid(x, y, z)
    let open = 0
    for (let x = 0; x < 6; x++)
      for (let y = 0; y < 5; y++)
        for (let z = 0; z < 4; z++)
          if (full(x, y, z))
            for (const [a, b, c] of [
              [1, 0, 0],
              [-1, 0, 0],
              [0, 1, 0],
              [0, 0, 1],
              [0, 0, -1],
            ])
              if (!full(x + a, y + b, z + c)) open++
    expect(faces(dims, solid).reduce((sum, f) => sum + f[5] * f[6], 0)).toBe(open)
  })

  it('winds every face so that it is seen from outside', () => {
    for (const [axis, sign] of [
      [0, 1],
      [0, -1],
      [1, 1],
      [2, 1],
      [2, -1],
    ]) {
      const [a, b, c] = faceCorners(axis, sign, 0, 0, 0, 2, 3).p
      const u = a.map((v, i) => b[i] - v)
      const w = a.map((v, i) => c[i] - v)
      const n = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]]
      expect(Math.sign(n[axis])).toBe(sign)
    }
  })
})

const HD = { w: 1920, h: 1080 }

describe('bridge', () => {
  it('takes in more land on a very wide screen', () => {
    const { c0, c1 } = voxelRegion({ x: 4000, y: 4000 }, 1000, 1000, { w: 5120, h: 1440 })
    // The middle of the screen's sides at the zoom where the flat map is gone.
    expect(c0 * 8).toBeLessThan(3212)
    expect(c1 * 8).toBeGreaterThan(4788)
  })

  it('forgets a layer when its owner goes, but not the one that replaced it', () => {
    const [a, b] = [{}, {}] as SpriteLayer[]
    const forgetA = exposeLayer('test', a)
    const forgetB = exposeLayer('test', b)
    forgetA()
    expect(exposedLayer('test')?.layer).toBe(b)
    forgetB()
    expect(exposedLayer('test')).toBeUndefined()
  })

  it('has the flat map draw again as soon as it is uncovered', () => {
    vi.useFakeTimers()
    const markDirty = vi.fn()
    const draw = vi.fn()
    const engine = { activeRenderSystem: { update: draw }, loop: { markDirty } }
    restWhenCovered(engine)
    voxelState.covers = true
    engine.activeRenderSystem.update()
    expect(draw).not.toHaveBeenCalled()
    uncover()
    vi.runAllTimers()
    vi.useRealTimers()
    expect(markDirty).toHaveBeenCalledOnce()
    engine.activeRenderSystem.update()
    expect(draw).toHaveBeenCalledOnce()
  })

  it('keeps the 3D region inside the world', () => {
    expect(voxelRegion({ x: 0, y: 0 }, 800, 400, HD)).toEqual({ c0: 0, r0: 0, c1: REGION_W, r1: REGION_H })
    expect(voxelRegion({ x: 99999, y: 99999 }, 800, 400, HD)).toMatchObject({ c1: 800, r1: 400 })
    expect(voxelRegion({ x: 0, y: 0 }, 50, 40, HD)).toEqual({ c0: 0, r0: 0, c1: 50, r1: 40 })
  })

  it('places a map point flat, or through the 3D camera while that is showing', () => {
    const at = () => mapToScreen(110, 95, { x: 100, y: 100, zoom: 2 }, { w: 200, h: 100 })
    expect(at()).toEqual({ x: 120, y: 40 })
    voxelState.project = () => ({ x: 1, y: 2 })
    expect(at()).toEqual({ x: 120, y: 40 })
    voxelState.pop = 1
    expect(at()).toEqual({ x: 1, y: 2 })
  })

  it('turns a drag with the camera', () => {
    expect(voxelDelta(3, 4)).toEqual({ x: 3, y: 4 })
    Object.assign(voxelState, { pop: 1, yaw: Math.PI / 2, squash: 0.5 })
    const d = voxelDelta(3, 4)
    expect(d.x).toBeCloseTo(8)
    expect(d.y).toBeCloseTo(-3)
  })
})

describe('anchors', () => {
  it('grow past their first size and keep what they hold', () => {
    const track = new AnchorTrack()
    track.set(3, 1, 2, 0)
    track.set(5000, 7, 8, 9)
    expect([track.x[3], track.y[3]]).toEqual([1, 2])
    expect([track.x[5000], track.y[5000], track.lift[5000]]).toEqual([7, 8, 9])
    expect(track.x[4]).toBeNaN()
  })

  it('mean nothing to a plain canvas', () => {
    expect(() => {
      anchor({}, 1, 2)
      hover({}, 3)
      unanchor({})
    }).not.toThrow()
  })
})

describe('QualityControl', () => {
  const run = (q: QualityControl, ms: number, frames: number) => {
    let t = 1000
    for (let i = 0; i < frames; i++) q.tick((t += ms))
  }

  it('holds its level while frames come on time', () => {
    const q = new QualityControl()
    const before = q.level
    run(q, 16.7, 500)
    expect(q.level).toBe(before)
  })

  it('steps down while frames come late, but keeps a slow device going', () => {
    const q = new QualityControl()
    run(q, 40, 1000)
    expect(q.level).toBe(LEVELS.length - 1)
    expect(voxelState.off).toBe(false)
  })

  it('hands back to the flat map when even the lowest level crawls', () => {
    run(new QualityControl(), 90, 1000)
    expect(voxelState.off).toBe(true)
  })

  it('hands back just as well when frames take half a second or more', () => {
    run(new QualityControl(), 600, 60)
    expect(voxelState.off).toBe(true)
  })

  it('does not take a pause for a slow frame', () => {
    const q = new QualityControl()
    const before = q.level
    for (let i = 0; i < 200; i++) {
      q.rest()
      q.tick(1000 + i * 5000)
      q.tick(1016 + i * 5000)
    }
    expect(q.level).toBe(before)
  })

  it('starts low without a graphics card', () => {
    const q = new QualityControl()
    q.startSoft('ANGLE (Google, Vulkan (SwiftShader Device))')
    expect(q.level).toBeGreaterThanOrEqual(3)
  })
})

describe('a model laid on its back', () => {
  it('shows its lower edge, which faces the player, and leaves out its back', () => {
    const seen = new Set<string>()
    const one = (x: number, y: number, z: number) => x === 0 && y === 0 && z === 0
    meshVoxels(
      [1, 1, 1],
      one,
      () => 1,
      (axis, sign) => seen.add(`${axis}${sign}`),
      'back',
    )
    expect(seen.has('1-1')).toBe(true)
    expect(seen.has('2-1')).toBe(false)
  })
})
