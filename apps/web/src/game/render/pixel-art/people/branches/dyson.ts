import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const COVERALL: Tones = ['#5d6a7e', '#4a5568', '#384152']
const HARNESS: Pair = ['#c9934a', '#9a6c30']
const TOOLS = ['#d8d8d0', '#e05a2a', '#7ab0d8', '#f0c43c', '#9acd5a', '#c070c0']
const GOLD_VISOR = '#f6c934'
const LAYER: Tones = ['#34323a', '#26252b', '#19181d']
const HEAT: Pair = ['#ff8a3a', '#d8502a']
const ARMOUR: Tones = ['#e0604a', '#b83c2c', '#80281e']
const TRIM: Pair = ['#ffd84a', '#d8a020']
const LENS = '#c8ecfa'
const LENS_RIM = '#8ab8d4'
const ROBE: Tones = ['#ffe45a', '#f2c826', '#c89a14']
const DISC: Pair = ['#fff6b8', '#f39a1c']
const FOIL_CLOAK: Tones = ['#eef1f5', '#c3c9d3', '#959eab']
const FOIL_GLINT = ['#f6e7a8', '#bfe3f0', '#f0c0d8', '#c8f0c0', '#e0d0f8', '#f8d0b0']
const UNDER: Pair = ['#5a5e66', '#44474e']
const PLATE: Tones = ['#a8842e', '#7c5e1e', '#553f14']
const ECLIPSE = '#121014'
const CORONA = '#ffd84a'

const shellBuilders: Make = (w) => {
  const tool = TOOLS[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? tool : HARNESS[1]
      if (x === r - 1 || x === 1 - r) return HARNESS[0]
      return x < 0 ? COVERALL[0] : COVERALL[1]
    },
    arm: (side, r) => (r === 2 ? HARNESS[1] : side < 0 ? COVERALL[1] : COVERALL[2]),
    hand: () => '#3a3630',
    hem: 0,
    skirt: (x) => (x < 0 ? COVERALL[0] : COVERALL[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? HARNESS[1] : x < 0 ? COVERALL[1] : COVERALL[2]),
    shoe: '#2e2a26',
    head: w.small ? { kind: 'band', c: GOLD_VISOR } : { kind: 'visor', c: GOLD_VISOR },
    stick: null,
    wrap: [COVERALL[0], GOLD_VISOR],
  }
}

const shadowWorlds: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === (w.appearance % 2 ? 1 : -1)) return HEAT[0]
      if (waist) return LAYER[2]
      return r % 2 ? LAYER[1] : x < 0 ? LAYER[0] : LAYER[1]
    },
    arm: (side, r) => (r % 2 ? LAYER[2] : side < 0 ? LAYER[0] : LAYER[1]),
    hand: (side) => (side < 0 && w.appearance % 3 === 0 ? HEAT[1] : LAYER[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? LAYER[2] : x < 0 ? LAYER[0] : LAYER[1]),
    leg: (x) => (x < 0 ? LAYER[1] : LAYER[2]),
    shoe: '#0f0e12',
    head: { kind: 'hood', c: [LAYER[0], LAYER[2]] },
    wrap: [LAYER[1], HEAT[0]],
  }
}

const sunWardens: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return w.small ? ARMOUR[2] : TRIM[1]
    if (r === 0 && !w.small) return x < 0 ? TRIM[0] : TRIM[1]
    if (r === 2 && x === 0) return LENS
    return x < 0 ? ARMOUR[1] : x === 0 ? ARMOUR[0] : ARMOUR[2]
  },
  arm: (side, r) => (r === 1 ? ARMOUR[0] : side < 0 ? ARMOUR[1] : ARMOUR[2]),
  hand: (side) => (side < 0 ? LENS : LENS_RIM),
  hem: 0,
  skirt: (x) => (x < 0 ? ARMOUR[1] : ARMOUR[2]),
  leg: (x, r) => (r === 1 ? TRIM[1] : x < 0 ? ARMOUR[2] : '#5c1c16'),
  shoe: '#3a1410',
  head: w.small
    ? { kind: 'band', c: TRIM[0], gem: LENS }
    : { kind: 'helmet', shell: ARMOUR, glass: w.appearance % 2 ? LENS : LENS_RIM },
  stick: null,
  wrap: [ARMOUR[1], TRIM[0]],
})

const lightTithe: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 0) return DISC[0]
      if (r === 1 && Math.abs(x) === 1) return DISC[1]
      if (waist) return DISC[1]
      return x < 0 ? ROBE[0] : x === 0 ? ROBE[1] : ROBE[2]
    },
    arm: (side) => (side < 0 ? ROBE[1] : ROBE[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? DISC[1] : x < 0 ? ROBE[0] : x > 0 ? ROBE[2] : ROBE[1]),
    leg: (x) => (x < 0 ? ROBE[1] : ROBE[2]),
    shoe: '#b0761a',
    head: w.appearance % 2 === 0 ? { kind: 'dot', c: DISC[0] } : { kind: 'band', c: ROBE[0], gem: DISC[1] },
    stick: '#d8a838',
    wrap: [ROBE[0], DISC[1]],
  }
}

const swarmDrift: Make = (w) => {
  const glint = FOIL_GLINT[w.appearance]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return UNDER[1]
      if ((x + r * 2) % 3 === 0) return glint
      return x < 0 ? FOIL_CLOAK[0] : x > 0 ? FOIL_CLOAK[2] : FOIL_CLOAK[1]
    },
    arm: (side, r) => (r % 2 ? FOIL_CLOAK[1] : side < 0 ? FOIL_CLOAK[0] : FOIL_CLOAK[2]),
    hand: () => UNDER[0],
    hem,
    skirt: (x, r) => ((x + r) % 2 ? FOIL_CLOAK[1] : x < 0 ? FOIL_CLOAK[0] : FOIL_CLOAK[2]),
    leg: (x) => (x < 0 ? UNDER[0] : UNDER[1]),
    shoe: '#33363c',
    head: { kind: 'hood', c: [FOIL_CLOAK[0], FOIL_CLOAK[2]] },
    stick: '#9aa0a8',
    wrap: [FOIL_CLOAK[1], glint],
  }
}

const eclipseWar: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return ECLIPSE
    if (r === 1 && x === 0) return ECLIPSE
    if (r === 1 && Math.abs(x) === 1) return CORONA
    if (r === 0) return PLATE[0]
    return x < 0 ? PLATE[1] : PLATE[2]
  },
  arm: (side, r) => (r === 1 ? PLATE[0] : side < 0 ? PLATE[1] : PLATE[2]),
  hand: () => ECLIPSE,
  hem: 0,
  skirt: (x) => (x < 0 ? PLATE[1] : PLATE[2]),
  leg: (x, r) => (r === 1 ? PLATE[0] : x < 0 ? PLATE[2] : '#3e2e0e'),
  shoe: ECLIPSE,
  head: w.small
    ? { kind: 'band', c: PLATE[1], gem: ECLIPSE }
    : w.appearance % 2
      ? { kind: 'crest', shell: [PLATE[0], PLATE[2]], c: ECLIPSE }
      : { kind: 'mask', c: [PLATE[1], PLATE[2]] },
  stick: null,
  wrap: [PLATE[1], ECLIPSE],
})

export const OUTFITS: Record<string, Make> = {
  shell_builders: shellBuilders,
  shadow_worlds: shadowWorlds,
  sun_wardens: sunWardens,
  light_tithe: lightTithe,
  swarm_drift: swarmDrift,
  eclipse_war: eclipseWar,
}
