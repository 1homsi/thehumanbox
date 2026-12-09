import { GOLD, PASTEL, deepen, tint } from '../colours.ts'
import type { Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const wrap = (v: number, n: number) => ((v % n) + n) % n
const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const ROBE: Tones = ['#f7f5ee', '#e4e0d4', '#bdb8aa']
const IRON = '#4a4a52'
const CHAIN = '#c89a34'

const SASH = ['#c08aa8', '#7fa0c8', '#d0a070', '#80b088', '#a088c8', '#e0909a'] as const

const SCORCHED: Tones = ['#e6e0d2', '#c8c0ae', '#9a9282']
const SOOT = '#4a4240'
const EMBERS = ['#e07a3a', '#c84a32', '#f0a848'] as const
const DEAD_LEAF = '#8a7a4a'

const MOTLEY = ['#d0403a', '#e8c040', '#3a9a50', '#3a6ac8', '#9a4aa8', '#f08a30'] as const
const FACES = [
  ['#f8f4ec', '#d8d0c0'],
  ['#2a2228', '#504048'],
  ['#e8c040', '#b08a28'],
  ['#f8f4ec', '#c03a3a'],
  ['#3a6ac8', '#f8f4ec'],
  ['#1a1a1e', '#e8c040'],
] as const

const FADED: Tones = ['#b9b3a2', '#9d9786', '#7b7566']
const MOSS: readonly string[] = ['#6c8c3c', '#54742e', '#87a650']

const SHROUD: Tones = ['#fcfbf6', '#e9e6dc', '#c9c5b8']
const SEAL = '#e0b23e'
const WAX_RED = '#b83a32'

const jealousGods: Make = (w) => {
  const hem = w.small ? 1 : 3
  const link = wrap(w.appearance, 5) - 2
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? IRON : GOLD[1]
      if (r === 0) return x === 0 ? GOLD[0] : IRON
      if (r === 2 && x === link) return CHAIN
      return x < 0 ? ROBE[0] : x === 0 ? ROBE[1] : ROBE[2]
    },
    arm: (side, r) => (r === 0 ? ROBE[0] : side < 0 ? ROBE[1] : ROBE[2]),
    hand: () => GOLD[0],
    hem,
    skirt: (x) => (x < 0 ? ROBE[0] : x > 0 ? ROBE[2] : ROBE[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? GOLD[1] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: IRON,
    head:
      w.appearance % 3 === 0
        ? { kind: 'band', c: IRON, gem: GOLD[0] }
        : w.appearance % 3 === 1
          ? { kind: 'hood', c: [ROBE[0], ROBE[2]] }
          : undefined,
    stick: GOLD[2],
    wrap: ['#f7f5ef', '#d9a13b'],
  }
}

const goldenAge: Make = (w) => {
  const gown = tint(PASTEL[wrap(w.appearance + 2, PASTEL.length)], '#fff4e0', 0.2)
  const sash = SASH[w.appearance]
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? GOLD[0] : sash
      if (r === 0 && Math.abs(x) <= 1) return w.skin[1]
      if (x === -1 && r > 0) return sash
      return x < 0 ? gown[0] : x === 0 ? gown[1] : gown[2]
    },
    arm: (side, r) => (r === 0 ? gown[0] : side < 0 ? w.skin[0] : w.skin[1]),
    hand: (side) => (side > 0 && !w.small && w.appearance % 2 === 0 ? GOLD[0] : undefined),
    hem,
    skirt: (x, r) => (r === last ? GOLD[1] : x < 0 ? gown[0] : x > 0 ? gown[2] : gown[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: GOLD[2],
    head: { kind: 'wreath', c: [GOLD[0], '#9cc06a', GOLD[0], '#9cc06a', GOLD[0]] },
    wrap: ['#f9ddc6', '#f2d16d'],
  }
}

const twilightOfGods: Make = (w) => {
  const ember = EMBERS[w.appearance % EMBERS.length]
  const burnt = (x: number, r: number) => wrap(x * 3 + r * 2 + w.appearance, 5) === 0
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 1 ? ember : SOOT
      if (r === 0 && x === 0) return w.skin[1]
      if (burnt(x, r)) return SOOT
      return x < 0 ? SCORCHED[0] : x === 0 ? SCORCHED[1] : SCORCHED[2]
    },
    arm: (side, r) => (r === 1 && side > 0 ? SOOT : side < 0 ? SCORCHED[1] : SCORCHED[2]),
    hem,
    skirt: (x, r) => (r === last ? (wrap(x, 2) ? SOOT : SCORCHED[2]) : x < 0 ? SCORCHED[0] : SCORCHED[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[2]),
    shoe: SOOT,
    head: {
      kind: 'wreath',
      c: [DEAD_LEAF, GOLD[2], SOOT, GOLD[1], DEAD_LEAF].map((c, i) => (i === w.appearance % 5 ? SOOT : c)),
    },
    stick: SOOT,
    wrap: ['#e6e0d3', '#4a4241'],
  }
}

const tricksterReign: Make = (w) => {
  const a = MOTLEY[w.appearance]
  const b = MOTLEY[wrap(w.appearance + 2, MOTLEY.length)]
  const c = MOTLEY[wrap(w.appearance + 4, MOTLEY.length)]
  const check = (x: number, r: number) => (wrap(x + r, 2) === 0 ? a : b)
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => (waist ? (x === 0 ? GOLD[0] : c) : check(x, r)),
    arm: (side) => (side < 0 ? b : c),
    hand: (side) => (side < 0 && !w.small ? GOLD[0] : undefined),
    hem,
    skirt: (x, r) => check(x, r + 1),
    leg: (x) => (x < 0 ? a : c),
    shoe: deepen(b),
    head: { kind: 'mask', c: FACES[w.appearance] },
    wrap: ['#d0403b', '#3a9a51'],
  }
}

const forgottenGods: Make = (w) => {
  const moss = (x: number, r: number) => wrap(x * 2 + r * 3 + w.appearance, 4) === 0
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0 && Math.abs(x) === 2) return MOSS[0]
      if (waist) return FADED[2]
      if (moss(x, r)) return MOSS[1]
      return x < 0 ? FADED[0] : x === 0 ? FADED[1] : FADED[2]
    },
    arm: (side, r) => (r === 0 ? MOSS[0] : side < 0 ? FADED[1] : FADED[2]),
    hem,
    skirt: (x, r) =>
      r === last ? (wrap(x + w.appearance, 2) ? MOSS[2] : MOSS[1]) : x < 0 ? FADED[0] : FADED[2],
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#5a5446',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [FADED[0], MOSS[1]] } : { kind: 'dot', c: MOSS[2] },
    stick: '#6a6450',
    wrap: ['#b9b3a3', '#6c8c3d'],
  }
}

const godPlague: Make = (w) => {
  const sealAt = wrap(w.appearance, 3) - 1
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === sealAt) return SEAL
      if (r === 2 && x === sealAt) return WAX_RED
      if (waist) return x === 0 ? SEAL : SHROUD[2]
      if (r % 2 === 1) return SHROUD[x < 0 ? 1 : 2]
      return x < 0 ? SHROUD[0] : SHROUD[1]
    },
    arm: (_side, r) => (r % 2 ? SHROUD[2] : SHROUD[1]),
    hand: () => SHROUD[1],
    hem,
    skirt: (x, r) => (x === 0 && r === 0 && w.appearance % 2 ? SEAL : r % 2 ? SHROUD[2] : SHROUD[1]),
    leg: (_x, r) => (r % 2 ? SHROUD[2] : SHROUD[1]),
    shoe: SHROUD[2],
    head:
      w.appearance % 3 === 2
        ? { kind: 'band', c: SHROUD[0], gem: SEAL }
        : { kind: 'hood', c: [SHROUD[0], SHROUD[2]] },
    stick: SEAL,
    wrap: ['#fcfbf7', '#e0b23f'],
  }
}

export const OUTFITS: Record<string, Make> = {
  jealous_gods: jealousGods,
  golden_age: goldenAge,
  twilight_of_gods: twilightOfGods,
  trickster_reign: tricksterReign,
  forgotten_gods: forgottenGods,
  god_plague: godPlague,
}
