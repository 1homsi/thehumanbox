import { deepen, mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Head, Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const SUIT_DARK: Tones = ['#1e2638', '#161c2c', '#0e1320']
const THREADS = ['#7af0c8', '#8ad8ff', '#c8f07a', '#f0a8ff', '#ffe27a', '#7ac8f0'] as const

const WOOL: readonly Tones[] = [
  ['#cfc3a8', '#b3a68a', '#8a7e66'],
  ['#b9b2a4', '#9c9586', '#767062'],
  ['#c9b08e', '#ab9270', '#836e52'],
]
const CORD_TROUSER: Pair = ['#6e5a42', '#54432f']
const TOOL = '#8c9298'
const HANDLE = '#9a6a3a'

const MIRROR: Tones = ['#f4f9fc', '#bccad6', '#7b8b9a']
const COMMAND = ['#d8283c', '#e8a020', '#3a5ad8', '#20a878', '#a838c8', '#e8e8e8'] as const

const CORD = '#b8263a'
const CORD_DARK = '#7a1626'

const GRAIN: Tones = ['#5c636c', '#474d55', '#33383f']
const GRAIN_SPECK = ['#c8a040', '#a8b4c0', '#6c7682'] as const

const PERIOD: readonly Tones[] = [
  ['#3a4a7a', '#2c3a62', '#1e2848'],
  ['#f2ece0', '#d8d0bc', '#aea690'],
  ['#8a2a3a', '#6c1e2c', '#4c1420'],
  ['#3a6a4a', '#2c523a', '#1e3a28'],
  ['#c88a3a', '#a86c26', '#7c4e1a'],
  ['#5a3a6a', '#462c54', '#30203c'],
]
const PERIOD_HEAD: readonly (Head | undefined)[] = [
  { kind: 'hat', c: ['#2a2a2e', '#18181c'], tall: true },
  { kind: 'wreath', c: ['#7aa83a', '#5a8a2a'] },
  { kind: 'hat', c: ['#e8d8a0', '#c8b478'], plume: '#d83a3a' },
  { kind: 'cap', c: ['#4a3a2a', '#342818'] },
  undefined,
  { kind: 'hood', c: ['#7a5a8a', '#5a4068'] },
]
const TAG = '#fcfcf8'
const TAG_INK = '#2a2a2a'

const RUST: Tones = ['#c0703a', '#9a4a22', '#6a3016']
const SEAM = '#4a2a18'
const OIL = '#1c1814'
const EYE_GLOW = '#9cf07a'

const uploaded: Make = (w) => {
  const glow = THREADS[w.appearance]
  const hem = 0
  return {
    chest: (x, r, waist) => {
      if (waist) return glow
      if (Math.abs(x) === 1) return (r + w.appearance) % 2 ? glow : mix(glow, SUIT_DARK[1], 0.5)
      if (r === 2 && x === 0) return glow
      return x < 0 ? SUIT_DARK[0] : x === 0 ? SUIT_DARK[1] : SUIT_DARK[2]
    },
    arm: (side, r) => (r % 2 ? glow : side < 0 ? SUIT_DARK[0] : SUIT_DARK[2]),
    hand: () => glow,
    hem,
    skirt: () => SUIT_DARK[1],
    leg: (x, r) => (r % 2 === 0 && x < 0 ? glow : x < 0 ? SUIT_DARK[0] : SUIT_DARK[2]),
    shoe: glow,
    head: { kind: 'band', c: SUIT_DARK[2], gem: glow },
    stick: null,
    wrap: [SUIT_DARK[0], '#7af0c8'],
  }
}

const theObsolete: Make = (w) => {
  const wool = WOOL[w.appearance % 3]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  const knit = (x: number, r: number) => ((x + r) % 2 === 0 ? wool[0] : wool[1])
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? w.skin[1] : wool[2]
      if (waist) return wool[2]
      return x === 2 ? wool[2] : knit(x, r)
    },
    arm: (side, r) => (r === 3 ? wool[2] : side < 0 ? wool[1] : wool[2]),
    hand: (side) => (side > 0 && !w.small ? (w.appearance % 2 ? TOOL : HANDLE) : undefined),
    hem,
    skirt: (x, r) => (r === last ? wool[2] : x < 0 ? wool[1] : wool[2]),
    leg: (x) => (x < 0 ? CORD_TROUSER[0] : CORD_TROUSER[1]),
    shoe: '#3e2c1e',
    head: w.appearance % 3 === 1 ? { kind: 'cap', c: [wool[1], wool[2]] } : undefined,
    stick: '#7a5a34',
    wrap: [WOOL[0][0], '#7a6a52'],
  }
}

const bodyTyrants: Make = (w) => {
  const crest = COMMAND[w.appearance]
  const hem = 0
  return {
    chest: (x, r, waist) => {
      if (waist) return crest
      if ((x + r) % 4 === 0) return '#ffffff'
      return x < 0 ? MIRROR[0] : x === 0 ? MIRROR[1] : MIRROR[2]
    },
    arm: (side, r) => (r === 1 ? crest : side < 0 ? MIRROR[1] : MIRROR[2]),
    hand: () => MIRROR[1],
    hem,
    skirt: () => MIRROR[1],
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? crest : x < 0 ? MIRROR[1] : MIRROR[2]),
    shoe: MIRROR[2],
    head: w.small ? { kind: 'dot', c: crest } : { kind: 'crest', shell: [MIRROR[0], MIRROR[2]], c: crest },
    stick: null,
    wrap: [MIRROR[0], '#d8283c'],
  }
}

const fleshHeretics: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  const skin = (x: number) => (x < 0 ? w.skin[0] : x === 0 ? w.skin[1] : w.skin[2])
  return {
    chest: (x, r, waist) => {
      if (waist) return CORD
      if (x === r - 2 || x === 2 - r) return CORD
      if (w.female && r === 1 && Math.abs(x) <= 1) return CORD_DARK
      return skin(x)
    },
    arm: (side, r) => (r === 2 ? CORD : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === last ? CORD : x < 0 ? CORD_DARK : deepen(CORD_DARK)),
    leg: (x, _r, fromFoot) => (fromFoot === 2 ? CORD : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    head: { kind: 'band', c: CORD, gem: w.appearance % 2 ? '#f0e8d8' : undefined },
    stick: '#e8dcc0',
    wrap: [CORD, '#e8b8a0'],
  }
}

const swarmBodies: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const grain = (x: number, r: number) => {
    const n = (x * 3 + r * 5 + w.appearance * 7 + 20) % 7
    return n === 0
      ? GRAIN_SPECK[0]
      : n === 3
        ? GRAIN_SPECK[1]
        : n === 5
          ? GRAIN_SPECK[2]
          : x < 0
            ? GRAIN[0]
            : GRAIN[1]
  }
  return {
    chest: (x, r, waist) => (waist ? GRAIN[2] : grain(x, r)),
    arm: (side, r) => (r % 2 ? GRAIN_SPECK[2] : side < 0 ? GRAIN[1] : GRAIN[2]),
    hem,
    skirt: (x, r) => (r === last ? GRAIN_SPECK[0] : grain(x, r + 7)),
    leg: (x) => (x < 0 ? GRAIN[1] : GRAIN[2]),
    shoe: GRAIN[2],
    head: { kind: 'hood', c: [GRAIN[0], GRAIN[2]] },
    wrap: [GRAIN[0], GRAIN_SPECK[0]],
  }
}

const museumOfMan: Make = (w) => {
  const cloth = PERIOD[w.appearance]
  const hem = w.small ? 1 : w.female ? 3 : w.appearance === 1 ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 1) return TAG
      if (r === 1 && x === 2) return TAG_INK
      if (r === 0) return x === 0 ? '#f6f2e8' : cloth[0]
      if (waist) return cloth[2]
      return x < 0 ? cloth[0] : x === 0 ? cloth[1] : cloth[2]
    },
    arm: (side) => (side < 0 ? cloth[1] : cloth[2]),
    hem,
    skirt: (x, r) => (r === last ? cloth[2] : x < 0 ? cloth[0] : cloth[1]),
    leg: (x) => (x < 0 ? mix(cloth[1], '#2a2a2a', 0.5) : mix(cloth[2], '#2a2a2a', 0.5)),
    shoe: '#2a2018',
    head: PERIOD_HEAD[w.appearance],
    wrap: [TAG, TAG_INK],
  }
}

const rustSouls: Make = (w) => {
  const hem = w.small ? 0 : 2
  const last = lastOf(w, hem)
  const oil = (x: number, r: number) => (x + r * 2 + w.appearance) % 6 === 0
  return {
    chest: (x, r, waist) => {
      if (waist || r === 2) return SEAM
      if (oil(x, r)) return OIL
      return x < 0 ? RUST[0] : x === 0 ? RUST[1] : RUST[2]
    },
    arm: (side, r) => (r === 2 ? SEAM : side < 0 ? RUST[1] : RUST[2]),
    hand: () => SEAM,
    hem,
    skirt: (x, r) => (r === last ? OIL : (x & 1) === 0 ? RUST[1] : SEAM),
    leg: (x, r) => (r === 2 ? OIL : x < 0 ? RUST[1] : RUST[2]),
    shoe: OIL,
    head: w.small ? { kind: 'dot', c: EYE_GLOW } : { kind: 'mask', c: [RUST[1], EYE_GLOW] },
    stick: SEAM,
    wrap: [RUST[1], OIL],
  }
}

export const OUTFITS: Record<string, Make> = {
  uploaded,
  the_obsolete: theObsolete,
  body_tyrants: bodyTyrants,
  flesh_heretics: fleshHeretics,
  swarm_bodies: swarmBodies,
  museum_of_man: museumOfMan,
  rust_souls: rustSouls,
}
