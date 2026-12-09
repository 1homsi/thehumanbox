import { deepen, mix } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const COIN_GOLD: Tones = ['#e6b445', '#c48e2a', '#8f621b']
const COIN_TEAL: Tones = ['#3fa6a0', '#2a7f7b', '#1b5754']
const PURSE = '#f4d878'
const TRIMS = ['#b4382f', '#f1e4c0', '#4a5aa8', '#7a3f6e', '#5d8a34', '#e07a2a'] as const

const SMOCK: Tones = ['#bcc6a4', '#a0ab88', '#79836a']
const TALLY = '#7c2626'

const WARD_WHITE: Tones = ['#f6f6f2', '#dcdcd6', '#b4b4ae']
const WARD_BLACK: Tones = ['#2c2c34', '#1e1e26', '#121218']
const WARD_SEAM = '#c65cc8'
const RANKS = ['#e8c050', '#c8ccd4', '#d0603a', '#58b0d8', '#9ad050', '#e070b0'] as const

const OLD_WORLD: readonly Tones[] = [
  ['#8a6a4a', '#6e5238', '#4e3a28'],
  ['#6a7a5a', '#525f44', '#3a4430'],
  ['#8a5a5a', '#6e4444', '#4e3030'],
]
const NEW_WORLD: readonly Tones[] = [
  ['#7ad0e0', '#58aec0', '#3a8090'],
  ['#e0d07a', '#c0ae58', '#90803a'],
  ['#c09ae0', '#a07ac0', '#705490'],
]
const TEAR = '#2a2228'

const GLASS_SILVER: Tones = ['#eef2f8', '#c4ccd8', '#8e98a8']
const GLASS_VIOLET: Tones = ['#a882c8', '#8662a8', '#5e4280']
const MASK: Pair = ['#f8fbff', '#b8c4d4']

const RAG: Tones = ['#5a5652', '#46423e', '#32302c']
const BANDAGE: Pair = ['#ece4cc', '#c8bea2']
const BLOOD = '#8a3a34'

const branchMerchants: Make = (w) => {
  const swap = w.appearance % 2 === 1
  const L = swap ? COIN_TEAL : COIN_GOLD
  const R = swap ? COIN_GOLD : COIN_TEAL
  const trim = TRIMS[w.appearance]
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 1 ? PURSE : trim
      if (x === 0) return r === 0 ? trim : r % 2 ? COIN_GOLD[0] : L[2]
      return x < 0 ? L[r === 0 ? 0 : 1] : R[r === 0 ? 0 : 1]
    },
    arm: (side) => (side < 0 ? L[2] : R[2]),
    hand: (side) => (side > 0 && !w.small ? PURSE : undefined),
    hem,
    skirt: (x, r) => (r === last ? trim : x < 0 ? L[1] : x > 0 ? R[2] : L[2]),
    leg: (x) => (x < 0 ? '#3a3228' : '#2a2620'),
    shoe: '#5a3a1e',
    head: w.appearance % 3 === 2 ? undefined : { kind: 'hat', c: [L[1], R[1]], tall: w.appearance % 3 === 0 },
    wrap: ['#e2ae3c', '#2c8682'],
  }
}

const theDuplicated: Make = (w) => {
  const marks = w.appearance + 1
  const tally = (x: number, r: number) => {
    if (r < 1 || r > 3) return false
    const k = x + 2 + (r - 1) * 5
    return k < marks * 2 && k % 2 === 0
  }
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return SMOCK[2]
      if (tally(x, r)) return TALLY
      return x < 0 ? SMOCK[0] : x === 0 ? SMOCK[1] : SMOCK[2]
    },
    arm: (side) => (side < 0 ? SMOCK[1] : SMOCK[2]),
    hem,
    skirt: (x) => (x < 0 ? SMOCK[1] : SMOCK[2]),
    leg: (x) => (x < 0 ? SMOCK[1] : SMOCK[2]),
    shoe: '#5c6450',
    head: { kind: 'cap', c: [SMOCK[0], SMOCK[2]] },
    stick: '#79836a',
    wrap: ['#bcc6a5', '#7c2627'],
  }
}

const worldlineWardens: Make = (w) => {
  const rank = RANKS[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (x === 0) return waist ? rank : WARD_SEAM
      if (waist) return x < 0 ? WARD_BLACK[1] : WARD_WHITE[1]
      if (r === 1 && x === -1) return rank
      return x < 0 ? WARD_WHITE[x === -2 ? 0 : 1] : WARD_BLACK[x === 2 ? 2 : 1]
    },
    arm: (side, r) =>
      r === 1 ? (side < 0 ? WARD_BLACK[0] : WARD_WHITE[2]) : side < 0 ? WARD_WHITE[1] : WARD_BLACK[1],
    hem: 0,
    skirt: () => WARD_BLACK[1],
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? WARD_BLACK[2] : x < 0 ? WARD_WHITE[2] : WARD_BLACK[0]),
    shoe: WARD_BLACK[2],
    head: { kind: 'crest', shell: [WARD_WHITE[1], WARD_BLACK[1]], c: WARD_SEAM },
    stick: WARD_SEAM,
    wrap: ['#f5f5f1', '#1f1f27'],
  }
}

const lostBetween: Make = (w) => {
  const old = OLD_WORLD[w.appearance % 3]
  const neu = NEW_WORLD[Math.floor(w.appearance / 2) % 3]
  const torn = (x: number) => wrap(x + w.appearance, 2) === 0
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return torn(x) ? TEAR : neu[1]
      if (r === w.rows - 2 && !torn(x)) return TEAR
      return x < 0 ? old[0] : x === 0 ? old[1] : old[2]
    },
    arm: (side, r) => (side > 0 ? (r === 1 ? old[2] : w.skin[1]) : old[1]),
    hem,
    skirt: (x, r) => (r === last && torn(x) ? TEAR : x < 0 ? neu[0] : neu[2]),
    leg: (x, r) => (r % 3 === 2 && x > 0 ? TEAR : x < 0 ? neu[0] : neu[2]),
    shoe: old[2],
    head: w.appearance % 2 === 0 ? { kind: 'band', c: neu[1], gem: old[0] } : undefined,
    wrap: ['#8a6a4b', '#7ad0e1'],
  }
}

const manySelves: Make = (w) => {
  const mid = mix(GLASS_SILVER[1], GLASS_VIOLET[1], (w.appearance % 3) / 3)
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      const ax = Math.abs(x)
      if (waist) return ax === 2 ? GLASS_VIOLET[2] : GLASS_SILVER[0]
      if (ax === 0) return r % 2 ? GLASS_SILVER[0] : mid
      if (ax === 1) return GLASS_VIOLET[r === 0 ? 0 : 1]
      return GLASS_SILVER[1]
    },
    arm: (_side, r) => (r === 1 ? GLASS_VIOLET[1] : GLASS_SILVER[1]),
    hand: () => (w.appearance % 2 ? GLASS_SILVER[0] : undefined),
    hem,
    skirt: (x, r) => (r === last ? GLASS_VIOLET[2] : Math.abs(x) === 1 ? GLASS_VIOLET[1] : GLASS_SILVER[1]),
    leg: () => GLASS_VIOLET[2],
    shoe: GLASS_SILVER[2],
    head: { kind: 'mask', c: MASK },
    stick: GLASS_SILVER[2],
    wrap: ['#eef2f9', '#8662a9'],
  }
}

const prunedBranches: Make = (w) => {
  const cut = w.appearance % 2 === 0 ? 1 : -1
  const wound = w.appearance % 3 === 0 ? BLOOD : deepen(BANDAGE[1])
  const wrapRow = (x: number, r: number) => (r % 2 === 0 ? BANDAGE[0] : x === 0 ? wound : BANDAGE[1])
  return {
    chest: (x, r, waist) => {
      if (x * cut > 0 || (x === 0 && r % 2 === 0)) return wrapRow(x, r)
      if (waist) return RAG[2]
      return wrap(x + r, 3) === 0 ? RAG[2] : x === 0 ? RAG[1] : RAG[0]
    },
    arm: (side, r) => (side === cut ? wrapRow(1, r) : RAG[1]),
    hand: (side) => (side === cut ? BANDAGE[1] : undefined),
    hem: 0,
    skirt: () => RAG[1],
    leg: (x, r) => (x * cut > 0 ? (r % 2 ? BANDAGE[1] : BANDAGE[0]) : RAG[2]),
    shoe: '#2a2624',
    head:
      w.appearance % 3 === 1
        ? undefined
        : { kind: 'band', c: BANDAGE[0], gem: w.appearance % 3 === 0 ? BLOOD : undefined },
    wrap: ['#ece4cd', '#46423f'],
  }
}

export const OUTFITS: Record<string, Make> = {
  branch_merchants: branchMerchants,
  the_duplicated: theDuplicated,
  worldline_wardens: worldlineWardens,
  lost_between: lostBetween,
  many_selves: manySelves,
  pruned_branches: prunedBranches,
}
