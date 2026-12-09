import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const ISSUE: Tones = ['#9a9ea6', '#7c8088', '#5e626a']
const SASH = '#f2f0e6'
const NUMERAL = '#c22e2e'
const RINGS = ['#e85a48', '#f0a838', '#e8d848', '#58b858', '#4a92e0', '#8a5ad0']
const RING_CORE = '#f8f4ec'
const COAT: Tones = ['#3a6e68', '#2c5852', '#1f403c']
const BRASS: Pair = ['#e8c050', '#a8802c']
const DIAL_FACE = '#fbf8ee'
const FADED: Tones = ['#c4a676', '#a68a5c', '#846c46']
const WEIGHT = '#4c4c54'
const PATCH = '#7a8aa0'
const SANDROBE: Tones = ['#e6c890', '#cca870', '#aa8650']
const STOLE: Pair = ['#80407e', '#5e2c5c']
const MITRE: Pair = ['#f4dca4', '#caa264']
const NAVY: Tones = ['#38465e', '#2a364c', '#1e2738']
const SPYGLASS: Pair = ['#d4a848', '#8c6c2c']

const greatCensus: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  const digit = (w.appearance % 3) + 1
  return {
    chest: (x, r, waist) => {
      if (waist) return ISSUE[2]
      if (x - 1 === r - 2 || x - 2 === r - 2) return x === 0 && r === digit ? NUMERAL : SASH
      return x < 0 ? ISSUE[0] : ISSUE[1]
    },
    arm: (side, r) => (r === 0 && side > 0 ? SASH : side < 0 ? ISSUE[1] : ISSUE[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ISSUE[2] : x < 0 ? ISSUE[0] : ISSUE[1]),
    leg: (x) => (x < 0 ? ISSUE[1] : ISSUE[2]),
    shoe: '#2a2c30',
    head: w.small ? { kind: 'band', c: SASH, gem: NUMERAL } : { kind: 'cap', c: [ISSUE[0], ISSUE[2]] },
    stick: '#6a6c72',
    wrap: ['#8e929a', '#efede2'],
  }
}

const unifiedField: Make = (w) => {
  const hem = w.small ? 1 : 3
  const ring = (n: number) => RINGS[(n + w.appearance) % RINGS.length]
  return {
    chest: (x, r, waist) => (waist ? RING_CORE : x === 0 && r === 1 ? RING_CORE : ring(r)),
    arm: (side, r) => ring(r + (side > 0 ? 1 : 0)),
    hem,
    skirt: (x, r) => (x === 0 ? RING_CORE : ring(r + 4)),
    leg: (x) => (x < 0 ? '#e8e2d6' : '#cec6b6'),
    shoe: '#8a7a9a',
    head: w.appearance % 2 === 0 ? { kind: 'halo', c: ring(5) } : { kind: 'band', c: ring(2), gem: ring(4) },
    stick: ring(3),
    wrap: [RINGS[0], RINGS[4]],
  }
}

const fineTuners: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  const pendant = 1 + (w.appearance % 2)
  return {
    chest: (x, r, waist) => {
      if (waist) return '#1a2c2a'
      if (x === 0 && r === pendant) return DIAL_FACE
      if (Math.abs(x) === 1 && r === pendant) return BRASS[0]
      if (x === 0 && r === pendant - 1) return BRASS[1]
      if (x === 0 && r > pendant) return r % 2 ? BRASS[0] : COAT[2]
      return x < 0 ? COAT[0] : COAT[1]
    },
    arm: (side, r) => (r === 2 ? COAT[2] : side < 0 ? COAT[1] : COAT[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? COAT[2] : x < 0 ? COAT[0] : COAT[1]),
    leg: (x) => (x < 0 ? '#3c3c48' : '#2c2c36'),
    shoe: '#18181e',
    head:
      w.small || w.appearance % 3 === 1
        ? { kind: 'band', c: BRASS[1], gem: DIAL_FACE }
        : { kind: 'hat', c: [COAT[1], COAT[2]], tall: w.appearance % 3 === 2 },
    stick: BRASS[1],
    wrap: ['#306a64', '#e4ba4a'],
  }
}

const constantDrift: Make = (w) => {
  const hem = w.small ? 1 : 3
  const tilt = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (waist) return x * tilt > 0 ? WEIGHT : FADED[2]
      if (x === tilt * 2 && r === 0) return w.skin[1]
      if (x - tilt === r - 1) return FADED[2]
      if (x === -tilt && r === 2) return PATCH
      return x < 0 ? FADED[0] : FADED[1]
    },
    arm: (side, r) => (side === tilt ? (r === 0 ? w.skin[1] : FADED[1]) : r === 2 ? PATCH : FADED[2]),
    hand: (side) => (side === -tilt ? WEIGHT : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 && x * tilt >= 0 ? WEIGHT : r === 0 && x === -tilt ? PATCH : FADED[1]),
    leg: (x) => (x * tilt > 0 ? FADED[2] : '#6a5a44'),
    shoe: '#3a3028',
    head: w.small ? { kind: 'hood', c: [FADED[0], FADED[2]] } : { kind: 'cap', c: [FADED[1], PATCH] },
    stick: '#7a6a52',
    wrap: ['#c2a674', '#4e4e56'],
  }
}

const cosmicChurch: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return STOLE[1]
      if (Math.abs(x) === 1 && r >= 1) return STOLE[0]
      if (x === 0 && r === 0) return MITRE[1]
      return x < 0 ? SANDROBE[0] : x > 0 ? SANDROBE[2] : SANDROBE[1]
    },
    arm: (side) => (side < 0 ? SANDROBE[1] : SANDROBE[2]),
    hem,
    skirt: (x, r) => (Math.abs(x) === 1 ? STOLE[r === hem - 1 ? 1 : 0] : x < 0 ? SANDROBE[0] : SANDROBE[2]),
    leg: (x) => (x < 0 ? SANDROBE[1] : SANDROBE[2]),
    shoe: '#8a6a40',
    head: w.small
      ? { kind: 'band', c: MITRE[0], gem: STOLE[0] }
      : { kind: 'hat', c: MITRE, tall: true, plume: w.appearance % 2 ? STOLE[0] : '#f0c848' },
    stick: '#c8a060',
    wrap: ['#dec08a', '#7e3e7a'],
  }
}

const edgeWatchers: Make = (w) => {
  const hem = w.small ? 1 : 3
  const glass = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (waist) return '#4a3a28'
      if (x === 0 && r % 2 === 1) return SPYGLASS[1]
      if (r === 0) return x < 0 ? '#566680' : NAVY[1]
      return x < 0 ? NAVY[0] : NAVY[1]
    },
    arm: (side, r) => (side === glass && r >= 2 ? SPYGLASS[0] : side < 0 ? NAVY[1] : NAVY[2]),
    hand: (side) => (side === glass ? SPYGLASS[1] : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 ? NAVY[2] : x < 0 ? NAVY[0] : NAVY[1]),
    leg: (x) => (x < 0 ? '#4a3a2a' : '#382c20'),
    shoe: '#1c1610',
    head:
      w.small || w.appearance % 3 === 2
        ? { kind: 'hood', c: [NAVY[0], NAVY[2]] }
        : { kind: 'hat', c: ['#4a4a52', '#2e2e34'] },
    stick: SPYGLASS[1],
    wrap: ['#2e3a54', '#caa24c'],
  }
}

export const OUTFITS: Record<string, Make> = {
  great_census: greatCensus,
  unified_field: unifiedField,
  fine_tuners: fineTuners,
  constant_drift: constantDrift,
  cosmic_church: cosmicChurch,
  edge_watchers: edgeWatchers,
}
