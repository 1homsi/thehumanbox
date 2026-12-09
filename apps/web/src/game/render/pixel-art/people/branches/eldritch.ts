import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const WET: Tones = ['#4f8a6e', '#3b6e58', '#2a5243']
const SHEEN = '#9fe0c8'
const WEB: Pair = ['#62b89c', '#3f8f78']
const DRIP = '#7fd0c0'
const TATTER: Tones = ['#ecc94c', '#c9a22e', '#8f7020']
const GILT: Pair = ['#f6d040', '#b88a18']
const EYES = ['#f4f4e8', '#e04848', '#7ae07a', '#f0a030', '#a070f0', '#40c8e8']
const PLAIN: Tones = ['#8b8b87', '#737371', '#5b5b59']
const CHALK = '#f3f1e8'
const DUST = '#dedcd2'
const CLOAK: Tones = ['#b0485a', '#8e3448', '#6a2236']
const VEIN = '#4a0f22'
const PLUM: Tones = ['#7a3a7c', '#5e2a60', '#431c46']
const STOLE: Pair = ['#5aa070', '#3e7a52']
const SUCKER = '#c8e0b0'
const RAG: Tones = ['#2e3a26', '#232c1e', '#181f14']
const SLIME = '#7aa040'
const SLIME_DARK = '#4e6e2a'

const deepOnes: Make = (w) => {
  const hem = w.small ? 1 : 3
  const glint = w.appearance % 3
  return {
    chest: (x, r, waist) => {
      if (waist) return WET[2]
      if (r === glint && x === (w.appearance % 2 ? 1 : -1)) return SHEEN
      return x < 0 ? WET[0] : x === 0 ? WET[1] : WET[2]
    },
    arm: (side, r) => (r === 1 ? SHEEN : side < 0 ? WET[1] : WET[2]),
    hand: (side) => (side < 0 ? WEB[0] : WEB[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 && (x & 1) === 0 ? DRIP : x < 0 ? WET[0] : x > 0 ? WET[2] : WET[1]),
    leg: (x) => (x < 0 ? WEB[1] : WET[2]),
    shoe: '#24483a',
    head:
      w.appearance % 2 === 0 ? { kind: 'hood', c: [WET[0], WET[2]] } : { kind: 'mask', c: [WEB[0], WEB[1]] },
    stick: '#2f5a4a',
    wrap: [WET[1], SHEEN],
  }
}

const madKings: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return (x & 1) === 0 ? GILT[1] : TATTER[2]
      if (r % 2 === 1 && (x === -2 || x === 2)) return TATTER[2]
      return x < 0 ? TATTER[0] : x === 0 ? TATTER[1] : TATTER[2]
    },
    arm: (side, r) => (r % 2 ? TATTER[2] : side < 0 ? TATTER[0] : TATTER[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ((x & 1) === 0 ? TATTER[2] : GILT[1]) : x < 0 ? TATTER[0] : TATTER[1]),
    leg: (x) => (x < 0 ? '#7a5e1a' : '#5e4612'),
    shoe: '#3e2e0c',
    head: { kind: 'band', c: GILT[0], gem: EYES[w.appearance] },
    stick: GILT[1],
    wrap: [TATTER[0], '#7a1f2a'],
  }
}

const saneRemnant: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  const ring = (x: number, r: number) => (r === 1 && Math.abs(x) === 1) || ((r === 0 || r === 2) && x === 0)
  return {
    chest: (x, r, waist) => {
      if (ring(x, r)) return CHALK
      if (waist) return PLAIN[2]
      return x < 0 ? PLAIN[0] : PLAIN[1]
    },
    arm: (side, r) =>
      side > 0 && r === 1 && w.appearance % 2 === 1 ? CHALK : side < 0 ? PLAIN[1] : PLAIN[2],
    hand: () => DUST,
    hem,
    skirt: (x, r) => (r === hem - 1 && x === 0 ? CHALK : x < 0 ? PLAIN[1] : PLAIN[2]),
    leg: (x) => (x < 0 ? '#4c4c4a' : '#3c3c3a'),
    shoe: '#2c2c2a',
    head: w.appearance % 3 === 0 ? undefined : { kind: 'cap', c: [PLAIN[1], PLAIN[2]] },
    wrap: [PLAIN[0], CHALK],
  }
}

const fleshTowers: Make = (w) => {
  const hem = w.small ? 1 : 3
  const off = w.appearance % 3
  const vein = (x: number, r: number) => (((x + r + off) % 3) + 3) % 3 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return CLOAK[2]
      if (vein(x, r)) return VEIN
      return x < 0 ? CLOAK[0] : CLOAK[1]
    },
    arm: (side, r) => (vein(side, r) ? VEIN : side < 0 ? CLOAK[1] : CLOAK[2]),
    hem,
    skirt: (x, r) => (vein(x, r + 1) ? VEIN : x < 0 ? CLOAK[1] : CLOAK[2]),
    leg: (x) => (x < 0 ? '#5a1c2c' : '#461422'),
    shoe: '#2e0c16',
    head: { kind: 'hood', c: [CLOAK[0], CLOAK[2]] },
    stick: '#8e3448',
    wrap: [CLOAK[0], VEIN],
  }
}

const starSpawnCult: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (Math.abs(x) === 1) return r % 2 === 1 ? SUCKER : x < 0 ? STOLE[0] : STOLE[1]
      if (waist) return PLUM[2]
      return x < 0 ? PLUM[0] : x === 0 ? PLUM[1] : PLUM[2]
    },
    arm: (side) => (side < 0 ? PLUM[1] : PLUM[2]),
    hem,
    skirt: (x, r) =>
      Math.abs(x) === 1 && r < hem - 1
        ? STOLE[1]
        : r === hem - 1 && Math.abs(x) === 1
          ? SUCKER
          : x < 0
            ? PLUM[1]
            : PLUM[2],
    leg: (x) => (x < 0 ? '#3a1840' : '#2c1232'),
    shoe: '#1e0c22',
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: [PLUM[0], PLUM[2]] }
        : { kind: 'hat', c: [PLUM[1], PLUM[2]], tall: true, plume: STOLE[0] },
    stick: STOLE[1],
    wrap: [PLUM[0], STOLE[0]],
  }
}

const theConsumed: Make = (w) => {
  const hem = w.small ? 0 : 2
  const drip = w.appearance % 5
  return {
    chest: (x, r, waist) => {
      if (x + 2 === drip && r <= 1) return SLIME
      if (waist) return (x & 1) === 0 ? RAG[2] : SLIME_DARK
      return ((x + r) & 1) === 0 ? RAG[1] : x < 0 ? RAG[0] : RAG[2]
    },
    arm: (side, r) => (r % 2 ? w.skin[side < 0 ? 1 : 2] : RAG[1]),
    hand: (side) => (side > 0 ? SLIME_DARK : undefined),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ((x & 1) === 0 ? SLIME_DARK : RAG[2]) : x < 0 ? RAG[0] : RAG[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? w.skin[x < 0 ? 1 : 2] : RAG[2]),
    shoe: '#101408',
    head: w.appearance % 2 === 1 ? { kind: 'hood', c: [RAG[0], RAG[2]] } : undefined,
    stick: '#3a2e1e',
    wrap: ['#2a3622', SLIME],
  }
}

export const OUTFITS: Record<string, Make> = {
  deep_ones: deepOnes,
  mad_kings: madKings,
  sane_remnant: saneRemnant,
  flesh_towers: fleshTowers,
  star_spawn_cult: starSpawnCult,
  the_consumed: theConsumed,
}
