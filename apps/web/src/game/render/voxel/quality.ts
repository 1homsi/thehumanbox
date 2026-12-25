import { LOW_PERF } from '../../../shared/perf'
import { voxelState } from './bridge'

export interface Quality {
  /** Most device pixels per CSS pixel. */
  dpr: number
  /** Shadow map size, 0 for round blobs under people only. */
  shadow: number
  /** Redraw shadows every this many frames. */
  shadowEvery: number
  /** Trees in big voxels: never, when zoomed out, or always. */
  coarse: 'never' | 'far' | 'always'
  /** Fires light what is round them. */
  lights: boolean
  seams: boolean
  /** Share of the rain and snow. */
  weather: number
}

export const LEVELS: readonly Quality[] = [
  { dpr: 2, shadow: 2048, shadowEvery: 1, coarse: 'never', lights: true, seams: true, weather: 1 },
  { dpr: 1.5, shadow: 2048, shadowEvery: 2, coarse: 'far', lights: true, seams: true, weather: 0.7 },
  { dpr: 1.25, shadow: 1024, shadowEvery: 4, coarse: 'always', lights: false, seams: true, weather: 0.45 },
  { dpr: 1, shadow: 0, shadowEvery: 1, coarse: 'always', lights: false, seams: false, weather: 0.3 },
  { dpr: 0.7, shadow: 0, shadowEvery: 1, coarse: 'always', lights: false, seams: false, weather: 0.2 },
]

/** Frames measured before each decision, after the first few of a level are let go (they compile and upload). */
const SAMPLE = 50
const SETTLE = 25
/** Slower than this (ms) at the median and a level is too much: about 42 frames a second. */
const TOO_SLOW = 24
/** At the lowest level, slower than this and the device keeps the flat map: 20 frames a second. */
const HOPELESS = 50

/**
 * Picks how much the 3D view draws. It starts by what the device says it is, then steps down while frames come
 * late, and hands back to the flat map if even the lowest level cannot keep up.
 */
export class QualityControl {
  level = LOW_PERF ? 2 : 0
  /** Without a graphics card the processor draws every pixel: start near the bottom, not at the top. */
  startSoft(renderer: string) {
    if (/swiftshader|llvmpipe|softpipe|basic render|software/i.test(renderer))
      this.level = Math.max(this.level, 3)
  }

  private samples: number[] = []
  private skip = SETTLE
  private last = 0

  get now(): Quality {
    return LEVELS[this.level]
  }

  /** Call once per drawn frame; true when the level just changed. */
  tick(at: number): boolean {
    const dt = at - this.last
    this.last = at
    // A gap is a hidden tab or a pause, not a slow frame.
    if (dt > 400 || dt <= 0) return false
    if (this.skip > 0) {
      this.skip--
      return false
    }
    this.samples.push(dt)
    if (this.samples.length < SAMPLE) return false
    const mid = this.samples.sort((a, b) => a - b)[SAMPLE >> 1]
    this.samples = []
    if (mid <= TOO_SLOW) return false
    if (this.level < LEVELS.length - 1) {
      // Far too slow: do not make the player wait through every level.
      this.level = Math.min(LEVELS.length - 1, this.level + (mid > 45 ? 2 : 1))
      this.skip = SETTLE
      return true
    }
    if (mid > HOPELESS) voxelState.off = true
    return false
  }
}
