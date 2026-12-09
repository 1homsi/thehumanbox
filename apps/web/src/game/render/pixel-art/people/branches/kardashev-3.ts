import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const GOWN: Tones = ['#92dcc4', '#5eb8aa', '#3a8c8c']
const SEED = '#fff1a0'
const SEED_GLOW = '#f6d860'
const LEAFY: readonly string[] = ['#7fcf8c', SEED, '#5eb8aa']
const CLOAK: Tones = ['#1d1e2a', '#13141c', '#0b0b11']
const CLOAK_MASK: Pair = ['#16161f', '#0a0a0f']
const ROYAL: Tones = ['#2c3c90', '#1f2b6e', '#151d4e']
const CROWN: Pair = ['#f2ca4a', '#c89a30']
const CROWN_GEM = '#e0405e'
const PALE: Tones = ['#dceef6', '#b4d4e2', '#8cb0c6']
const EAR: Tones = ['#f6fafe', '#cadeea', '#9cbace']
const EAR_GLASS = '#5a7c98'
const RAGS: Tones = ['#2b3247', '#1b2030', '#11141e']
const GEMS = ['#6c4c8c', '#3c6c8c', '#5c3c6c']
const VEIL: Tones = ['#f2eaf6', '#d6c6e6', '#aa9ac6']
const SPIRAL: Pair = ['#9c4c9c', '#74367a']
const STAFF = '#c8a872'

const lastRow = (small: boolean, stage: string, hem: number) =>
  Math.min(hem, small ? 1 : stage === 'adult' ? 3 : 2) - 1

const galaxyGardeners: Make = (w) => {
  const seedAt = (x: number, r: number) => (x * 3 + r * 2 + w.appearance) % 5 === 0
  const hem = w.small ? 1 : 3
  const trim = lastRow(w.small, w.stage, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return GOWN[2]
      if (r === 0 && x === 0) return SEED_GLOW
      if (seedAt(x, r)) return SEED
      return x < 0 ? GOWN[0] : x === 0 ? GOWN[1] : GOWN[2]
    },
    arm: (side) => (side < 0 ? GOWN[0] : GOWN[1]),
    hand: (side) => (side > 0 ? SEED_GLOW : undefined),
    hem,
    skirt: (x, r) => (r === trim ? '#2c7070' : seedAt(x, r + 5) ? SEED : x < 0 ? GOWN[0] : GOWN[1]),
    leg: (x) => (x < 0 ? GOWN[1] : GOWN[2]),
    shoe: '#2c6a62',
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'wreath', c: LEAFY }
        : { kind: 'band', c: GOWN[1], gem: SEED },
    stick: '#6a8c4a',
    wrap: [GOWN[0], SEED_GLOW],
  }
}

const darkForest: Make = (w) => ({
  chest: (x, _r, waist) => (waist ? CLOAK[2] : x === 2 ? CLOAK[2] : x < 0 ? CLOAK[0] : CLOAK[1]),
  arm: (side) => (side < 0 ? CLOAK[1] : CLOAK[2]),
  hand: () => CLOAK[2],
  hem: w.small ? 1 : 3,
  skirt: (x) => (x < 0 ? CLOAK[0] : CLOAK[1]),
  leg: (x) => (x < 0 ? CLOAK[1] : CLOAK[2]),
  shoe: '#060609',
  head:
    w.appearance % 2 === 1 && !w.small
      ? { kind: 'mask', c: CLOAK_MASK }
      : { kind: 'hood', c: [CLOAK[0], CLOAK[2]] },
  stick: '#1a1a20',
  wrap: [CLOAK[0], CLOAK[2]],
})

const superclusterThrone: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return CROWN[1]
    if (r === 0) return x === 0 ? CROWN_GEM : CROWN[0]
    if (x === 0) return CROWN[1]
    return x < 0 ? ROYAL[0] : ROYAL[1]
  },
  arm: (side, r) => (r === 0 ? CROWN[0] : side < 0 ? ROYAL[1] : ROYAL[2]),
  hand: (side) => (side > 0 ? CROWN[0] : undefined),
  hem: 3,
  skirt: (x, r) =>
    r === lastRow(w.small, w.stage, 3) ? CROWN[1] : x < 0 ? ROYAL[0] : x === 0 ? ROYAL[2] : ROYAL[1],
  leg: (x) => (x < 0 ? ROYAL[1] : ROYAL[2]),
  shoe: '#0e1236',
  head: w.small
    ? { kind: 'band', c: CROWN[0], gem: CROWN_GEM }
    : { kind: 'hat', c: CROWN, tall: true, plume: w.appearance % 2 ? CROWN_GEM : undefined },
  stick: CROWN[1],
  wrap: [ROYAL[0], CROWN[0]],
})

const theGreatSilence: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return PALE[2]
    if (r === 1 && x === 1) return EAR_GLASS
    return x < 0 ? PALE[0] : x === 0 ? PALE[1] : PALE[2]
  },
  arm: (side) => (side < 0 ? PALE[1] : PALE[2]),
  hem: 0,
  skirt: (x) => (x < 0 ? PALE[0] : PALE[1]),
  leg: (x) => (x < 0 ? PALE[1] : PALE[2]),
  shoe: '#6a8ca4',
  head: w.small
    ? { kind: 'band', c: EAR[1], gem: EAR_GLASS }
    : w.appearance % 2 === 0
      ? { kind: 'helmet', shell: EAR, glass: EAR_GLASS }
      : { kind: 'hat', c: [EAR[0], EAR[2]] },
  stick: EAR[2],
  wrap: [PALE[0], EAR_GLASS],
})

const starEaters: Make = (w) => {
  const gem = GEMS[w.appearance % GEMS.length]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return (x + w.appearance) % 2 ? RAGS[2] : RAGS[0]
      if (r === 1 && x === -1) return gem
      if ((x * 2 + r + w.appearance) % 4 === 0) return RAGS[2]
      return x < 0 ? RAGS[0] : RAGS[1]
    },
    arm: (side, r) => (r % 2 ? RAGS[2] : side < 0 ? RAGS[0] : RAGS[1]),
    hand: (side) => (side < 0 ? RAGS[2] : undefined),
    hem,
    skirt: (x, r) =>
      r === lastRow(w.small, w.stage, hem) && (x + w.appearance) % 2 ? '#0a0c12' : x < 0 ? RAGS[1] : RAGS[2],
    leg: (x, r) => (r === 1 ? RAGS[0] : x < 0 ? RAGS[1] : RAGS[2]),
    shoe: '#14161c',
    head:
      w.appearance % 2 === 0 ? { kind: 'hood', c: [RAGS[0], RAGS[2]] } : { kind: 'band', c: RAGS[1], gem },
    stick: '#3a3c44',
    wrap: [RAGS[1], gem],
  }
}

const pilgrimsOfTheArm: Make = (w) => {
  const hem = w.small ? 1 : 3
  const trim = lastRow(w.small, w.stage, hem)
  const swirl = (x: number, r: number) => (((x - r) % 4) + 4) % 4 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return SPIRAL[1]
      if (swirl(x, r)) return SPIRAL[0]
      return x < 0 ? VEIL[0] : x === 0 ? VEIL[1] : VEIL[2]
    },
    arm: (side, r) => (r === 2 ? SPIRAL[0] : side < 0 ? VEIL[1] : VEIL[2]),
    hem,
    skirt: (x, r) => (r === trim ? SPIRAL[1] : swirl(x, r + 1) ? SPIRAL[0] : x < 0 ? VEIL[0] : VEIL[1]),
    leg: (x) => (x < 0 ? VEIL[1] : VEIL[2]),
    shoe: '#8a7aa4',
    head: { kind: 'hood', c: [VEIL[0], w.appearance % 2 ? SPIRAL[0] : VEIL[2]] },
    stick: STAFF,
    wrap: [VEIL[0], SPIRAL[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  galaxy_gardeners: galaxyGardeners,
  dark_forest: darkForest,
  supercluster_throne: superclusterThrone,
  the_great_silence: theGreatSilence,
  star_eaters: starEaters,
  pilgrims_of_the_arm: pilgrimsOfTheArm,
}
