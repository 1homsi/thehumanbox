import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const mod = (n: number, m: number) => ((n % m) + m) % m

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const IMPERIAL: Tones = ['#8a4ab4', '#6a3292', '#48206a']
const REGAL_GOLD: Tones = ['#f6dc78', '#dcae3e', '#a8782a']
const IMPERIAL_HAT: Pair = ['#7a3fa4', '#56287a']

const DUSTER: Tones = ['#c09a68', '#9a7648', '#6e5232']
const SHIRT_BLUE = '#7a92a8'
const CHART = '#d2e6f6'
const CHART_INK = '#4a6a9a'
const BRIM: Pair = ['#7a5a3a', '#56402a']
const DUST_BOOT = '#4a3626'

const BLACKCOAT: Tones = ['#2c2c34', '#1e1e26', '#121218']
const SILVER: Pair = ['#e4e8ec', '#a8b0b8']
const INQ_RED = '#a82a32'
const INQ_HAT: Pair = ['#26262e', '#14141a']

const ASHCLOTH: Tones = ['#a8a298', '#848076', '#5e5a52']
const SOOT = '#3a3632'
const SCORCH = '#6a4a3a'

const PILGRIM: Tones = ['#f2dcc8', '#dab8a0', '#b28c78']
const SPIRAL = '#8a3a5a'
const SPIRAL_LIT = '#c25a80'
const PILGRIM_HOOD: Pair = ['#e6c8b4', '#c4a08a']

const FADED_ROSE: Tones = ['#caa2b2', '#a88294', '#826274']
const FADED_TEAL: Tones = ['#8eb0aa', '#6e908a', '#52706a']
const TARNISH = '#b8a060'
const MOTH = '#5a4a52'
const MASK_GOLD = '#d8b868'
const PLUMED: Pair = ['#7a5a6a', '#5a4050']

const coreWorlds: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return Math.abs(x) <= 1 ? REGAL_GOLD[0] : IMPERIAL[0]
      if (x === 0) return waist ? REGAL_GOLD[2] : REGAL_GOLD[1]
      if (waist) return REGAL_GOLD[1]
      return x < 0 ? IMPERIAL[0] : x === 2 ? IMPERIAL[2] : IMPERIAL[1]
    },
    arm: (side, r) => (r === 3 ? REGAL_GOLD[1] : side < 0 ? IMPERIAL[1] : IMPERIAL[2]),
    hem,
    skirt: (x, r) =>
      r === last ? REGAL_GOLD[1] : x === 0 ? REGAL_GOLD[2] : x < 0 ? IMPERIAL[0] : IMPERIAL[1],
    leg: (x) => (x < 0 ? IMPERIAL[1] : IMPERIAL[2]),
    shoe: REGAL_GOLD[2],
    head: w.small
      ? { kind: 'band', c: REGAL_GOLD[1] }
      : w.appearance % 3 === 0
        ? { kind: 'hat', c: IMPERIAL_HAT, tall: true, plume: REGAL_GOLD[0] }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: REGAL_GOLD[0], gem: IMPERIAL[0] }
          : undefined,
    stick: REGAL_GOLD[1],
    wrap: ['#7a3fa0', '#f2d16b'],
  }
}

const rimFrontier: Make = (w) => {
  const hem = w.small ? 0 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (x === 0) return waist ? DUST_BOOT : SHIRT_BLUE
      if (r === 0 && Math.abs(x) === 1) return DUSTER[2]
      return x < 0 ? DUSTER[0] : x === 2 ? DUSTER[2] : DUSTER[1]
    },
    arm: (side) => (side < 0 ? DUSTER[1] : DUSTER[2]),
    hand: (side) => (side > 0 ? CHART : undefined),
    hem,
    skirt: (x, r) => (x === 0 ? w.dye.legs[1] : r === last ? DUSTER[2] : x < 0 ? DUSTER[0] : DUSTER[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? DUST_BOOT : x < 0 ? w.dye.legs[0] : w.dye.legs[1]),
    shoe: DUST_BOOT,
    head: w.appearance % 3 === 2 ? { kind: 'band', c: CHART_INK, gem: CHART } : { kind: 'hat', c: BRIM },
    wrap: ['#b08a5a', '#cfe4f4'],
  }
}

const galacticInquisition: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return INQ_RED
      if (r === 0) return Math.abs(x) === 2 ? SILVER[1] : BLACKCOAT[0]
      if (x === 1 && r % 2 === 1) return SILVER[0]
      return x < 0 ? BLACKCOAT[0] : x === 2 ? BLACKCOAT[2] : BLACKCOAT[1]
    },
    arm: (side, r) => (r === 3 ? SILVER[1] : side < 0 ? BLACKCOAT[1] : BLACKCOAT[2]),
    hand: () => BLACKCOAT[2],
    hem,
    skirt: (x, r) => (r === last ? BLACKCOAT[2] : x < 0 ? BLACKCOAT[0] : BLACKCOAT[1]),
    leg: (x) => (x < 0 ? BLACKCOAT[1] : BLACKCOAT[2]),
    shoe: BLACKCOAT[2],
    head: w.small ? { kind: 'hood', c: INQ_HAT } : { kind: 'mask', c: SILVER },
    stick: SILVER[1],
    wrap: ['#18181c', '#c8ced4'],
  }
}

const burnedArm: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const smudge = w.appearance % 3
  return {
    chest: (x, r, waist) => {
      if (waist) return SOOT
      if (x === smudge - 1 && r === 2) return SOOT
      if (x === 1 - smudge && r === 3) return SCORCH
      return x < 0 ? ASHCLOTH[0] : x === 2 ? ASHCLOTH[2] : ASHCLOTH[1]
    },
    arm: (side, r) => (r === 3 ? SOOT : side < 0 ? ASHCLOTH[1] : ASHCLOTH[2]),
    hem,
    skirt: (x, r) => (r === last ? (mod(x, 2) ? SOOT : ASHCLOTH[2]) : x < 0 ? ASHCLOTH[0] : ASHCLOTH[1]),
    leg: (x) => (x < 0 ? SOOT : SCORCH),
    shoe: SOOT,
    head: w.appearance % 3 === 1 && !w.small ? undefined : { kind: 'hood', c: [ASHCLOTH[1], ASHCLOTH[2]] },
    stick: SCORCH,
    wrap: ['#8a857c', '#3a3632'],
  }
}

const spiralPilgrims: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const swirl = (x: number, r: number) =>
    (r === 1 && x >= -1 && x <= 1) || (r === 2 && (x === 1 || x === -1)) || (r === 3 && x >= -1 && x <= 0)
  return {
    chest: (x, r, waist) => {
      if (waist) return SPIRAL
      if (swirl(x, r)) return r === 2 && x === -1 ? SPIRAL_LIT : SPIRAL
      return x < 0 ? PILGRIM[0] : x === 2 ? PILGRIM[2] : PILGRIM[1]
    },
    arm: (side, r) => (r === 2 ? SPIRAL_LIT : side < 0 ? PILGRIM[1] : PILGRIM[2]),
    hem,
    skirt: (x, r) => (r === last ? (mod(x + r, 2) ? SPIRAL : SPIRAL_LIT) : x < 0 ? PILGRIM[0] : PILGRIM[1]),
    leg: (x) => (x < 0 ? PILGRIM[1] : PILGRIM[2]),
    shoe: '#8a6a58',
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: PILGRIM_HOOD }
        : { kind: 'band', c: SPIRAL, gem: SPIRAL_LIT },
    stick: '#a07850',
    wrap: ['#f0d8c8', '#8a3a5a'],
  }
}

const decadence: Make = (w) => {
  const cloth = w.appearance % 2 ? FADED_TEAL : FADED_ROSE
  const hem = w.small ? 1 : w.female ? 3 : 0
  const last = lastOf(w, hem)
  const hole = (w.appearance % 3) - 1
  return {
    chest: (x, r, waist) => {
      if (waist) return TARNISH
      if (r === 0) return Math.abs(x) === 2 ? TARNISH : x < 0 ? cloth[0] : cloth[1]
      if (x === hole && r === 2) return MOTH
      if (x === 0) return TARNISH
      return x < 0 ? cloth[0] : x === 2 ? cloth[2] : cloth[1]
    },
    arm: (side, r) => (r === 3 ? TARNISH : side < 0 ? cloth[1] : cloth[2]),
    hem,
    skirt: (x, r) => (r === last ? TARNISH : x === hole ? MOTH : x < 0 ? cloth[0] : cloth[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? TARNISH : x < 0 ? cloth[1] : cloth[2]),
    shoe: '#6a5048',
    head: w.small
      ? { kind: 'band', c: TARNISH }
      : w.appearance % 3 === 2
        ? { kind: 'hat', c: PLUMED, plume: FADED_ROSE[0] }
        : { kind: 'visor', c: MASK_GOLD },
    wrap: ['#c8a0b0', '#b8a060'],
  }
}

export const OUTFITS: Record<string, Make> = {
  core_worlds: coreWorlds,
  rim_frontier: rimFrontier,
  galactic_inquisition: galacticInquisition,
  burned_arm: burnedArm,
  spiral_pilgrims: spiralPilgrims,
  decadence: decadence,
}
