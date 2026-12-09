import type { Wearer } from '../figure.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const bare = (w: Wearer) => (side: number) => (side < 0 ? w.skin[0] : w.skin[1])
const bareLeg = (w: Wearer) => (x: number) => (x < 0 ? w.skin[0] : w.skin[1])
const even = (n: number) => (n & 1) === 0

const RAW: Tones = ['#d9cfb2', '#bfb391', '#998c6c']
const TWINE = '#8c7a52'
const PETALS = ['#f7a6c8', '#fff3a0', '#f2f2ff', '#ffb27a', '#c7a6f7', '#9fe0ff'] as const
const STEM = '#6fae4c'

const firstDawn: Make = (w) => {
  const petal = PETALS[w.appearance]
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return x === -1 ? petal : TWINE
      if (r === 0 && Math.abs(x) === 2) return w.skin[1]
      return x < 0 ? RAW[0] : RAW[1]
    },
    arm: (side) => (side < 0 ? RAW[0] : RAW[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && even(x) ? RAW[2] : x < 0 ? RAW[0] : RAW[1]),
    leg: bareLeg(w),
    shoe: w.skin[2],
    head: w.appearance % 2 === 0 ? { kind: 'spikes', c: petal } : { kind: 'band', c: STEM, gem: petal },
    wrap: ['#d3c9ab', petal],
  }
}

const WHITE: Tones = ['#fbfbf6', '#e4e4dc', '#bdbdb2']
const CHARMS = ['#3fd0e8', '#e83f9a', '#c8d23a', '#ff7a1c', '#9a8cff', '#41e08a'] as const
const STRAP = '#a8a89c'

const rememberedSins: Make = (w) => {
  const charm = CHARMS[w.appearance]
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === 0 && !w.small) return charm
      if (w.small && r === 0 && x === 0) return charm
      if (waist) return STRAP
      if (x === r - 2 || x === r - 3) return WHITE[2]
      return x < 0 ? WHITE[0] : WHITE[1]
    },
    arm: (side, r) => (r % 2 === 1 ? WHITE[2] : side < 0 ? WHITE[0] : WHITE[1]),
    hem,
    skirt: (x, r) => (x === r - 1 ? WHITE[2] : x < 0 ? WHITE[0] : WHITE[1]),
    leg: (x, _r, fromFoot) => (even(fromFoot) ? WHITE[1] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: WHITE[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'hood', c: [WHITE[0], WHITE[2]] }
        : { kind: 'band', c: WHITE[1], gem: charm },
    wrap: ['#f9f9f1', charm],
  }
}

const SHIRT: Tones = ['#c9a87e', '#a8875e', '#7f6644']
const APRON: Tones = ['#5fa04a', '#4a8238', '#356127']
const POUCH = '#7a5430'
const SEED = '#e8d27a'
const BOOT = '#5a4128'

const seedVaults: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const pouchSide = w.appearance % 2 ? 2 : -2
  return {
    chest: (x, r, waist) => {
      if (waist && x === pouchSide) return POUCH
      if (waist) return Math.abs(x) <= 1 ? APRON[2] : POUCH
      if (r === 0 && Math.abs(x) === 1) return APRON[2]
      if (r >= 1 && Math.abs(x) <= 1) return x < 0 ? APRON[0] : APRON[1]
      return x < 0 ? SHIRT[0] : SHIRT[1]
    },
    arm: (side, r) => (r >= 2 ? (side < 0 ? w.skin[0] : w.skin[1]) : side < 0 ? SHIRT[1] : SHIRT[2]),
    hand: (side) => (side * 2 === pouchSide ? POUCH : undefined),
    hem,
    skirt: (x, r) => {
      if (r === 0 && x === pouchSide) return SEED
      if (Math.abs(x) <= 1) return r === hem - 1 ? APRON[2] : x < 0 ? APRON[0] : APRON[1]
      return SHIRT[2]
    },
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? BOOT : x < 0 ? SHIRT[1] : SHIRT[2]),
    shoe: BOOT,
    head:
      w.appearance % 3 === 0
        ? { kind: 'hat', c: ['#e2c873', '#bfa250'] }
        : w.appearance % 3 === 1
          ? { kind: 'cap', c: [APRON[0], APRON[2]] }
          : undefined,
    wrap: [APRON[0], SEED],
  }
}

const FRESH: Tones = ['#f3ecd8', '#ddd3b8', '#b8ad90']
const SOOT: Tones = ['#4a4744', '#33312f', '#1f1e1d']
const EMBER = '#d2542a'

const secondFall: Make = (w) => {
  const hem = w.small ? 1 : 2
  const smear = w.appearance % 3
  const sooty = (x: number, r: number) => (x + r + smear) % 3 === 0 || (r >= 3 && x > 0)
  return {
    chest: (x, r, waist) => {
      if (waist) return SOOT[2]
      if (r === 2 && x === 2 - smear) return EMBER
      if (sooty(x, r)) return x < 0 ? SOOT[0] : SOOT[1]
      return x < 0 ? FRESH[0] : FRESH[1]
    },
    arm: (side, r) => (r >= 2 ? SOOT[side < 0 ? 0 : 1] : side < 0 ? FRESH[1] : FRESH[2]),
    hand: () => SOOT[1],
    hem,
    skirt: (x, r) => (r === hem - 1 ? (even(x) ? SOOT[2] : SOOT[1]) : sooty(x, r + 1) ? SOOT[0] : FRESH[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? SOOT[1] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: SOOT[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'mask', c: [SOOT[0], SOOT[1]] }
        : { kind: 'band', c: FRESH[2], gem: SOOT[2] },
    wrap: [FRESH[0], SOOT[1]],
  }
}

const LEAF_CLOAK: readonly Tones[] = [
  ['#7cc24a', '#5a9a34', '#3b6e22'],
  ['#9ccf5a', '#73a83c', '#4f7c28'],
  ['#68b864', '#4b9447', '#326b30'],
]
const BARK = '#6b4a2e'
const MUD = '#4f3c2a'

const wildReturned: Make = (w) => {
  const leaf = LEAF_CLOAK[w.appearance % 3]
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return BARK
      if (r === 0) return even(x) ? leaf[0] : leaf[1]
      if (Math.abs(x) === 2) return (x + r) % 2 === 0 ? leaf[1] : leaf[2]
      if (x === 0 && r % 2 === 1) return leaf[2]
      return x < 0 ? leaf[0] : w.female ? leaf[1] : w.skin[1]
    },
    arm: (side, r) => (r <= 1 ? (side < 0 ? leaf[1] : leaf[2]) : bare(w)(side)),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? (even(x) ? leaf[2] : leaf[1]) : x < 0 ? leaf[0] : x > 0 ? leaf[2] : leaf[1],
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? MUD : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: MUD,
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [leaf[0], leaf[2]] } : { kind: 'dot', c: leaf[0] },
    wrap: [leaf[1], BARK],
  }
}

const HIDE_CAPE: Tones = ['#8a5a3a', '#6a4229', '#4a2d1c']
const FUR_TRIM: Pair = ['#cdb48c', '#a88f68']
const TUNIC: Tones = ['#9c3a2a', '#7a2b1f', '#561d15']
const ROUGH_GOLD = '#b89434'
const ROUGH_GEMS = ['#c23a2a', '#3a7ac2', '#2ab06a', '#e0c040', '#9a3ac2', '#e07a2a'] as const

const theSameMistakes: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return Math.abs(x) === 2 ? FUR_TRIM[1] : FUR_TRIM[0]
      if (waist) return x === 0 ? ROUGH_GOLD : HIDE_CAPE[2]
      if (Math.abs(x) === 2) return x < 0 ? HIDE_CAPE[0] : HIDE_CAPE[1]
      return x < 0 ? TUNIC[0] : x === 0 ? TUNIC[1] : TUNIC[2]
    },
    arm: (side) => (side < 0 ? HIDE_CAPE[1] : HIDE_CAPE[2]),
    hem,
    skirt: (x, r) => (Math.abs(x) === 2 ? HIDE_CAPE[2] : r === hem - 1 ? TUNIC[2] : TUNIC[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? HIDE_CAPE[2] : x < 0 ? HIDE_CAPE[0] : HIDE_CAPE[1]),
    shoe: HIDE_CAPE[2],
    head:
      w.appearance % 2 === 0
        ? { kind: 'spikes', c: ROUGH_GOLD }
        : { kind: 'band', c: ROUGH_GOLD, gem: ROUGH_GEMS[w.appearance] },
    wrap: [HIDE_CAPE[0], ROUGH_GOLD],
  }
}

export const OUTFITS: Record<string, Make> = {
  first_dawn: firstDawn,
  remembered_sins: rememberedSins,
  seed_vaults: seedVaults,
  second_fall: secondFall,
  wild_returned: wildReturned,
  the_same_mistakes: theSameMistakes,
}
