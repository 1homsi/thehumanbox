import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const ORANGE: Tones = ['#f39446', '#d86c2c', '#a64e1e']
const COMMS: Pair = ['#eee8da', '#6b5440']
const QUILT: Tones = ['#939061', '#777344', '#58552e']
const USHANKA: Pair = ['#8a6a4a', '#5e4630']
const PATCH = '#c23a2e'
const PATCH_GOLD = '#e8c24a'
const RAG: Tones = ['#9a8462', '#7a6648', '#5a4a34']
const HULL: Pair = ['#ecece6', '#b6b6ae']
const HULL_GLASS = '#3a3a36'
const NAVY: Tones = ['#3a4a80', '#2c3a68', '#1f294c']
const BRAID = '#e2b84a'
const MEDAL = '#d23c34'
const PILGRIM: Tones = ['#fbfaff', '#e6e2f0', '#bdb6cc']
const VIOLET = '#b07ae0'
const ANTENNA = '#c8ccd4'
const INMATE: Tones = ['#a0a2a4', '#828486', '#646668']
const NUMBER = '#f4f4f2'
const SILVER: Tones = ['#f1f3f7', '#d1d6de', '#a9b1bd']
const MIRROR = '#e8c04a'

const launchCoast: Make = () => ({
  chest: (x, r, waist) => {
    if (waist) return x === 0 ? '#e8e4dc' : ORANGE[2]
    if (r === 1 && x === -1) return '#2f63b0'
    if (x === 1 && r > 0) return '#c8c4bc'
    return x < 0 ? ORANGE[0] : ORANGE[1]
  },
  arm: (side) => (side < 0 ? ORANGE[1] : ORANGE[2]),
  hand: (side) => (side < 0 ? '#ece6da' : '#c8c2b4'),
  hem: 0,
  skirt: (x) => (x < 0 ? ORANGE[0] : ORANGE[1]),
  leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#3a3632' : x < 0 ? ORANGE[1] : ORANGE[2]),
  shoe: '#2a2622',
  head: { kind: 'hood', c: COMMS },
  stick: null,
  wrap: [ORANGE[0], COMMS[0]],
})

const cosmodromeSteppe: Make = (w) => {
  const hem = w.small ? 0 : 1
  return {
    chest: (x, r, waist) => {
      if (waist) return QUILT[2]
      if (r === 1 && x === -2) return PATCH
      if (r === 2 && x === -2) return PATCH_GOLD
      if (r % 2 === 0) return QUILT[2]
      return x < 0 ? QUILT[0] : QUILT[1]
    },
    arm: (side, r) => (r % 2 === 0 ? QUILT[2] : side < 0 ? QUILT[0] : QUILT[1]),
    hem,
    skirt: (x) => (x < 0 ? QUILT[1] : QUILT[2]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#2e2a24' : x < 0 ? '#4a4e58' : '#383c44'),
    shoe: '#2e2a24',
    head: { kind: 'hood', c: USHANKA },
    wrap: [QUILT[1], PATCH],
  }
}

const debrisAge: Make = (w) => {
  const hem = w.small ? 1 : 2
  const rag = (x: number, r: number) =>
    (x * 3 + r * 5 + w.appearance) % 4 === 0 ? RAG[2] : x < 0 ? RAG[0] : RAG[1]
  return {
    chest: (x, r, waist) => {
      if (r === 0 && (x === -2 || x === 2)) return x < 0 ? HULL[0] : HULL[1]
      if (r === 1 && x === 0) return '#2a2a28'
      if (waist) return x === -1 ? HULL[1] : '#4a3e2e'
      return rag(x, r)
    },
    arm: (side, r) => (r === 1 ? (side < 0 ? HULL[0] : HULL[1]) : rag(side * 2, r)),
    hem,
    skirt: (x, r) => ((x + r) % 3 === 0 ? RAG[2] : rag(x, r + 2)),
    leg: (x, _r, fromFoot) => (fromFoot === 3 ? HULL[0] : x < 0 ? RAG[1] : RAG[2]),
    shoe: HULL[1],
    head:
      w.appearance % 3 === 0 && !w.small
        ? { kind: 'helmet', shell: [HULL[0], HULL[1], '#8a8a84'], glass: HULL_GLASS }
        : { kind: 'hood', c: [RAG[1], RAG[2]] },
    wrap: [RAG[1], HULL[0]],
  }
}

const flagPlanters: Make = (w) => {
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? BRAID : NAVY[2]
      if (x === -1 && (r === 1 || r === 2)) return r === 1 ? MEDAL : BRAID
      if (x === 1 && r < 3) return BRAID
      return x < 0 ? NAVY[0] : NAVY[1]
    },
    arm: (side, r) => (r === 0 ? BRAID : side < 0 ? NAVY[1] : NAVY[2]),
    hand: () => '#f2f0ea',
    hem,
    skirt: (x) => (x < 0 ? NAVY[0] : NAVY[1]),
    leg: (x) => (x === -2 || x === 2 ? MEDAL : x < 0 ? NAVY[1] : NAVY[2]),
    shoe: '#151820',
    head: w.small
      ? { kind: 'band', c: MEDAL, gem: BRAID }
      : { kind: 'hat', c: [NAVY[1], NAVY[2]], tall: true, plume: MEDAL },
    wrap: [NAVY[1], BRAID],
  }
}

const starPilgrims: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return VIOLET
      if (x === 0 && r === 1) return VIOLET
      return x < 0 ? PILGRIM[0] : PILGRIM[1]
    },
    arm: (side) => (side < 0 ? PILGRIM[1] : PILGRIM[2]),
    hand: (side) => (side > 0 ? ANTENNA : undefined),
    hem,
    skirt: (x, r) => (r >= 1 && x === 0 ? VIOLET : x < 0 ? PILGRIM[0] : x > 0 ? PILGRIM[2] : PILGRIM[1]),
    leg: (x) => (x < 0 ? PILGRIM[1] : PILGRIM[2]),
    shoe: '#d8d2e4',
    head: { kind: 'dot', c: VIOLET },
    stick: ANTENNA,
    wrap: [PILGRIM[0], VIOLET],
  }
}

const NUMERALS = [0b1101, 0b0111, 0b1011, 0b1110, 0b0110, 0b1001]

const grounded: Make = (w) => {
  const mark = NUMERALS[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return INMATE[2]
      if ((r === 1 || r === 2) && (x === -1 || x === 0)) {
        const bit = (r - 1) * 2 + (x + 1)
        return (mark >> bit) & 1 ? NUMBER : INMATE[2]
      }
      return x < 0 ? INMATE[0] : INMATE[1]
    },
    arm: (side) => (side < 0 ? INMATE[1] : INMATE[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? INMATE[0] : INMATE[1]),
    leg: (x) => (x < 0 ? INMATE[1] : INMATE[2]),
    shoe: '#3a3c3e',
    head: w.small ? undefined : { kind: 'cap', c: [INMATE[1], INMATE[2]] },
    stick: '#4a4c4e',
    wrap: [INMATE[1], NUMBER],
  }
}

const orbitalRich: Make = (w) => {
  const hem = w.female && !w.small && w.appearance % 2 === 0 ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return MIRROR
      if (r === 0 && x === 0) return w.skin[1]
      return x < 0 ? SILVER[0] : x === 0 ? SILVER[2] : SILVER[1]
    },
    arm: (side, r) => (r <= 1 ? (side < 0 ? SILVER[1] : SILVER[2]) : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x) => (x < 0 ? SILVER[0] : x > 0 ? SILVER[2] : SILVER[1]),
    leg: (x) => (hem ? w.skin[x < 0 ? 0 : 1] : x < 0 ? '#f6f6f2' : '#d8d8d2'),
    shoe: MIRROR,
    head: { kind: 'visor', c: MIRROR },
    wrap: [SILVER[1], MIRROR],
  }
}

export const OUTFITS: Record<string, Make> = {
  launch_coast: launchCoast,
  cosmodrome_steppe: cosmodromeSteppe,
  debris_age: debrisAge,
  flag_planters: flagPlanters,
  star_pilgrims: starPilgrims,
  grounded,
  orbital_rich: orbitalRich,
}
