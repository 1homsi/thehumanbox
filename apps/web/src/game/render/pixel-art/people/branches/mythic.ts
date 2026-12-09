import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const DENTED: Tones = ['#a8845a', '#86663e', '#5c4428']
const DENT = '#3e2c1a'
const BANDAGE: Pair = ['#ece4cc', '#c8bc9c']
const BLOOD = '#9a3228'
const TATTER: Pair = ['#6a5038', '#4e3a28']

const GILT: Tones = ['#ffe486', '#eab845', '#b88528']
const PLUME = '#d42a26'
const PLUME_SHADE = '#9a1c1c'

const CLOAKS: readonly Tones[] = [
  ['#5a3a48', '#46283a', '#30182a'],
  ['#3c4656', '#2c3444', '#1e2430'],
  ['#3e4a36', '#2e3826', '#20281a'],
]
const BORDER = '#121014'
const PALLOR = '#d8d2c8'

const MANTLES = ['#e84a3c', '#3a90e6', '#f2c230', '#3eb86a', '#c652d2', '#f07a2e'] as const
const TUNIC: Tones = ['#fbf6ea', '#eee6d2', '#cfc4aa']
const CIRCLET = '#f6da6c'
const LYRE = '#d8a43a'

const SACK: Tones = ['#958058', '#78643f', '#58482c']
const IRON: Pair = ['#8c9198', '#5c6066']
const CHAIN: Pair = ['#e4e8ee', '#2e3036']

const PEPLOS: Tones = ['#f1eef6', '#d9d3e4', '#b2a9c2']
const FUME = ['#9a90aa', '#7c7290', '#5e5672'] as const
const VEIL: Pair = ['#e6dff0', '#bfb3cf']
const LAUREL = ['#6aa242', '#4e8232', '#8ec25a'] as const

const ageOfMonsters: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 2 : 1
  const last = lastOf(w, hem)
  const dent = (x: number, r: number) => wrap(x * 2 + r + w.appearance, 5) === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return TATTER[0]
      if (x === r - 2) return BANDAGE[0]
      if (dent(x, r)) return DENT
      return x < 0 ? DENTED[0] : x === 0 ? DENTED[1] : DENTED[2]
    },
    arm: (side, r) => (wrap(r, 2) === 1 ? BANDAGE[side < 0 ? 0 : 1] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) =>
      r === last && wrap(x + w.appearance, 2) === 0 ? w.skin[1] : x < 0 ? TATTER[0] : TATTER[1],
    leg: (x, _r, fromFoot) =>
      fromFoot === 2 || fromFoot === 3 ? BANDAGE[x < 0 ? 0 : 1] : x < 0 ? w.skin[0] : w.skin[1],
    shoe: TATTER[1],
    head: { kind: 'band', c: BANDAGE[0], gem: w.appearance % 2 ? BLOOD : undefined },
    stick: '#5e4a36',
    wrap: ['#86663f', '#ece4cd'],
  }
}

const heroKings: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? GILT[0] : PLUME
      if (x === 0 && r === 1 && w.appearance >= 3) return PLUME
      if (x === -2 || x === 2) return x < 0 ? PLUME : PLUME_SHADE
      return x < 0 ? GILT[0] : x === 0 ? GILT[1] : GILT[2]
    },
    arm: (side) => (side < 0 ? PLUME : PLUME_SHADE),
    hand: (side) => (side > 0 && w.appearance % 2 === 0 ? GILT[1] : undefined),
    hem,
    skirt: (x, r) => (r === last ? GILT[1] : wrap(x, 2) === 0 ? PLUME : GILT[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 3 ? (x < 0 ? GILT[0] : GILT[2]) : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: GILT[2],
    head: { kind: 'hat', c: [GILT[0], GILT[2]], tall: !w.female, plume: PLUME },
    stick: GILT[1],
    wrap: ['#eab846', '#d42a27'],
  }
}

const cursedBloodlines: Make = (w) => {
  const c = CLOAKS[w.appearance % 3]
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return BORDER
      if (x === -2 || x === 2) return BORDER
      if (x === 0 && r <= 1) return r === 0 ? PALLOR : w.appearance >= 3 ? '#8a2a2a' : PALLOR
      return x < 0 ? c[0] : c[1]
    },
    arm: (side, r) => (r === 0 ? BORDER : side < 0 ? c[1] : c[2]),
    hand: () => PALLOR,
    hem,
    skirt: (x, r) => (r === last || x === -2 || x === 2 ? BORDER : x < 0 ? c[1] : c[2]),
    leg: () => BORDER,
    shoe: BORDER,
    head: { kind: 'hood', c: [c[2], BORDER] },
    stick: '#2a2228',
    wrap: ['#46283b', '#121015'],
  }
}

const bardCourts: Make = (w) => {
  const m = MANTLES[w.appearance]
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return CIRCLET
      if (x >= r - 2 && x <= r - 1) return m
      return x < 0 ? TUNIC[0] : x === 0 ? TUNIC[1] : TUNIC[2]
    },
    arm: (side) => (side > 0 ? m : TUNIC[1]),
    hand: (side) => (side < 0 && w.appearance % 2 === 1 ? LYRE : undefined),
    hem,
    skirt: (x, r) => (r === last ? m : x < 0 ? TUNIC[1] : TUNIC[2]),
    leg: (x) => (x < 0 ? TUNIC[1] : TUNIC[2]),
    shoe: CIRCLET,
    head: { kind: 'band', c: CIRCLET, gem: m },
    stick: LYRE,
    wrap: ['#fbf6eb', '#e84a3d'],
  }
}

const titanThralls: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return wrap(x, 2) === 0 ? IRON[0] : IRON[1]
      if (r === 0 && x !== 0) return IRON[1]
      if (r === 1 + (w.appearance % 2)) return wrap(x, 2) === 0 ? CHAIN[0] : CHAIN[1]
      if (w.female && r <= 2) return x < 0 ? SACK[0] : SACK[1]
      return x < 0 ? w.skin[0] : x === 0 ? w.skin[1] : w.skin[2]
    },
    arm: (side, r) => (r === 2 ? CHAIN[1] : side < 0 ? w.skin[0] : w.skin[1]),
    hand: () => IRON[0],
    hem,
    skirt: (x, r) => (r === last && wrap(x + w.appearance, 3) === 0 ? w.skin[1] : x < 0 ? SACK[1] : SACK[2]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? IRON[1] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    stick: '#6a5a44',
    wrap: ['#958059', '#5c6067'],
  }
}

const oracleSmoke: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  const veiled = w.female ? w.appearance % 3 !== 2 : w.appearance % 3 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return LAUREL[1]
      if (x === 1 - r || x === 2 - r) return FUME[wrap(r, 3)]
      return x < 0 ? PEPLOS[0] : x === 0 ? PEPLOS[1] : PEPLOS[2]
    },
    arm: (side) => (side < 0 ? PEPLOS[1] : PEPLOS[2]),
    hem,
    skirt: (x, r) =>
      r === last ? FUME[2] : r === last - 1 ? FUME[wrap(x, 2)] : x < 0 ? PEPLOS[1] : PEPLOS[2],
    leg: (x) => (x < 0 ? FUME[1] : FUME[2]),
    shoe: FUME[2],
    head: veiled ? { kind: 'hood', c: VEIL } : { kind: 'wreath', c: LAUREL },
    stick: '#a08a5a',
    wrap: ['#e6dff1', '#6aa243'],
  }
}

export const OUTFITS: Record<string, Make> = {
  age_of_monsters: ageOfMonsters,
  hero_kings: heroKings,
  cursed_bloodlines: cursedBloodlines,
  bard_courts: bardCourts,
  titan_thralls: titanThralls,
  oracle_smoke: oracleSmoke,
}
