import { afterEach, describe, expect, it } from 'vitest'
import { anchor, AnchorTrack, hover, unanchor } from './anchors'
import { mapToScreen, voxelDelta, voxelRegion, voxelState, REGION_H, REGION_W } from './bridge'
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

describe('bridge', () => {
  it('keeps the 3D region inside the world', () => {
    expect(voxelRegion({ x: 0, y: 0 }, 800, 400)).toEqual({ c0: 0, r0: 0, c1: REGION_W, r1: REGION_H })
    expect(voxelRegion({ x: 99999, y: 99999 }, 800, 400)).toMatchObject({ c1: 800, r1: 400 })
    expect(voxelRegion({ x: 0, y: 0 }, 50, 40)).toEqual({ c0: 0, r0: 0, c1: 50, r1: 40 })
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

  it('starts low without a graphics card', () => {
    const q = new QualityControl()
    q.startSoft('ANGLE (Google, Vulkan (SwiftShader Device))')
    expect(q.level).toBeGreaterThanOrEqual(3)
  })
})
