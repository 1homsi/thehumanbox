import type { Wearer } from '../figure.ts'
import { deepen } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const bare = (w: Wearer) => (side: number) => (side < 0 ? w.skin[0] : w.skin[1])
const bareLeg = (w: Wearer) => (x: number) => (x < 0 ? w.skin[0] : w.skin[1])
const skinAt = (w: Wearer, x: number) => (x < 0 ? w.skin[0] : x === 0 ? w.skin[1] : w.skin[2])
const even = (n: number) => (n & 1) === 0

const BLEACHED: Tones = ['#f5eedc', '#e0d5ba', '#b9ac8c']
const KILT: Tones = ['#fdf9ee', '#ebe3cd', '#c6ba9c']
const SASH = ['#d98f4a', '#c4623c', '#d9a93a', '#b0724c', '#e0a05e', '#a8553a'] as const
const CARVER_SANDAL = '#a9743f'

const sandstoneCarvers: Make = (w) => {
  const sash = SASH[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return sash
      if (x <= -r) return x === -r ? BLEACHED[2] : BLEACHED[0]
      if (w.female) return x < 0 ? KILT[0] : KILT[1]
      return skinAt(w, x)
    },
    arm: (side, r) => (side < 0 && r === 1 ? BLEACHED[1] : bare(w)(side)),
    hem: w.small ? 1 : w.female ? 3 : 2,
    skirt: (x) => (even(x) ? (x < 0 ? KILT[0] : KILT[1]) : KILT[2]),
    leg: bareLeg(w),
    shoe: CARVER_SANDAL,
    head:
      w.appearance % 2 === 0
        ? { kind: 'cap', c: [BLEACHED[0], BLEACHED[2]] }
        : w.appearance === 1
          ? { kind: 'band', c: sash }
          : undefined,
    wrap: [KILT[0], sash],
  }
}

const SHAG: Tones = ['#b89872', '#93744f', '#6b5238']
const DARK_FUR: Tones = ['#7a5a42', '#5c4230', '#3f2d21']
const BEAD = '#f6f1e2'
const OLD_BEAD = '#c9b48a'
const FUR_WRAP: Pair = ['#8f7256', '#6c5540']
const FUR_BOOT = '#4d3b2e'

const mammothBoneCamp: Make = (w) => {
  const flip = w.appearance % 2
  const layer = (r: number) => ((r + flip) % 2 === 0 ? DARK_FUR : SHAG)
  return {
    chest: (x, r, waist) => {
      if (waist) return DARK_FUR[2]
      if (r === (w.small ? 0 : 1) && Math.abs(x) <= 1) return x === 0 ? OLD_BEAD : BEAD
      return x < 0 ? layer(r)[0] : layer(r)[1]
    },
    arm: (side, r) => (side < 0 ? layer(r)[1] : layer(r)[2]),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 0 ? (x < 0 ? SHAG[0] : SHAG[1]) : even(x) ? DARK_FUR[1] : SHAG[2]),
    leg: (_x, _r, fromFoot) => (even(fromFoot) ? FUR_WRAP[0] : FUR_WRAP[1]),
    shoe: FUR_BOOT,
    head:
      w.appearance % 3 === 0
        ? { kind: 'band', c: BEAD, gem: OLD_BEAD }
        : { kind: 'hood', c: [SHAG[1], DARK_FUR[1]] },
    wrap: [SHAG[0], BEAD],
  }
}

const BARK_CLOTH: readonly Tones[] = [
  ['#c9966a', '#a87448', '#7c5332'],
  ['#b98a70', '#986a52', '#6e4a38'],
  ['#d0a878', '#ad8656', '#80603a'],
]
const MOSS = '#6f9a4a'
const PRINT = '#5a3a22'
const ANTLER = '#f2ead6'

const groveKeepers: Make = (w) => {
  const cloth = BARK_CLOTH[w.appearance % 3]
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return MOSS
      if ((r === 0 && x === 1) || (r === 1 && x === 0 && !w.small)) return ANTLER
      if (r === 2 && even(x)) return PRINT
      return x < 0 ? cloth[0] : x === 0 ? cloth[1] : cloth[2]
    },
    arm: (side, r) => (r === 1 ? MOSS : bare(w)(side)),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? (even(x) ? PRINT : cloth[1]) : x < 0 ? cloth[0] : x > 0 ? cloth[2] : cloth[1],
    leg: bareLeg(w),
    shoe: w.skin[2],
    head:
      w.appearance % 3 === 0
        ? { kind: 'spikes', c: ANTLER }
        : w.appearance % 3 === 1
          ? { kind: 'dot', c: ANTLER }
          : { kind: 'band', c: MOSS },
    wrap: [cloth[0], MOSS],
  }
}

const NET = '#ded8be'
const LAKE_TUNIC: Tones = ['#86a5b8', '#6788a0', '#4d6a80']
const ROPE = '#b59a5c'
const REEDS: Tones = ['#c3c184', '#9d9c60', '#747544']
const REED_HAT: Pair = ['#e6d590', '#bda864']

const lakeStiltFolk: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return ROPE
    if (r <= 1 && even(x + r)) return NET
    return x < 0 ? LAKE_TUNIC[0] : x === 0 ? LAKE_TUNIC[1] : LAKE_TUNIC[2]
  },
  arm: (side, r) => (r === 1 ? NET : bare(w)(side)),
  hem: w.small ? 1 : w.female ? 3 : 2,
  skirt: (x) => (even(x) ? (x > 0 ? REEDS[1] : REEDS[0]) : REEDS[2]),
  leg: bareLeg(w),
  shoe: w.skin[2],
  head:
    w.appearance === 3 || w.appearance === 5
      ? undefined
      : { kind: 'hat', c: REED_HAT, tall: w.appearance % 2 === 1 },
  wrap: [LAKE_TUNIC[0], NET],
})

const WOOLS: readonly Tones[] = [
  ['#cdcfca', '#a6aaa6', '#797e7d'],
  ['#bfc4c9', '#989fa6', '#6d757d'],
  ['#d6d1c6', '#b0aa9d', '#837d72'],
]
const SLATE: Pair = ['#4a5a6e', '#33414f']
const WOOL_BELT = '#5b5348'
const WOOL_LEG: Pair = ['#6f6a62', '#55514b']
const WOOL_SHOE = '#4a4038'

const menhirRaisers: Make = (w) => {
  const wool = WOOLS[w.appearance % 3]
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return WOOL_BELT
      if (x === 0 && r === 0) return SLATE[1]
      if (x === 0 && r === 1) return SLATE[0]
      if (x === 0 && r === 2 && !w.small) return SLATE[1]
      return x < 0 ? wool[0] : wool[1]
    },
    arm: (side) => (side < 0 ? wool[1] : wool[2]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? (even(x) ? SLATE[0] : wool[2]) : x < 0 ? wool[0] : x > 0 ? wool[2] : wool[1],
    leg: (x) => (x < 0 ? WOOL_LEG[0] : WOOL_LEG[1]),
    shoe: WOOL_SHOE,
    head:
      w.appearance % 3 === 2
        ? { kind: 'hood', c: [wool[1], wool[2]] }
        : w.appearance % 3 === 0
          ? { kind: 'band', c: SLATE[0] }
          : undefined,
    wrap: [wool[0], SLATE[0]],
  }
}

const FELTS: readonly Tones[] = [
  ['#c96a55', '#a84c3c', '#7a3329'],
  ['#6f82b8', '#52659a', '#394a75'],
  ['#dcb055', '#bb8e38', '#8a6626'],
  ['#7fa06c', '#61824f', '#445f37'],
  ['#a86d92', '#874f73', '#613652'],
  ['#5fa39c', '#43847d', '#2e605b'],
]
const FELT_CREAM: Pair = ['#f0e4c4', '#cbbd9a']
const BRAID: Pair = ['#e2b64a', '#a8402c']
const RIDING: Pair = ['#8a6f52', '#69533c']
const RIDING_BOOT = '#3d2f26'

const firstRiders: Make = (w) => {
  const coat = FELTS[w.appearance]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return even(x) ? BRAID[0] : BRAID[1]
      if (x === 1 - r) return FELT_CREAM[0]
      return x < 0 ? coat[0] : coat[1]
    },
    arm: (side, r) => (r === 3 ? FELT_CREAM[0] : side < 0 ? coat[1] : coat[2]),
    hem,
    skirt: (x, r) => (x === 0 ? RIDING[1] : r === hem - 1 ? coat[2] : x < 0 ? coat[0] : coat[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? RIDING_BOOT : x < 0 ? RIDING[0] : RIDING[1]),
    shoe: RIDING_BOOT,
    head:
      w.appearance % 2 === 0
        ? { kind: 'hat', c: FELT_CREAM, tall: true, plume: coat[1] }
        : { kind: 'nightcap', c: [coat[0], coat[1]], tip: BRAID[0] },
    wrap: [coat[0], BRAID[0]],
  }
}

const THIN_HIDE: readonly Tones[] = [
  ['#b3a898', '#8e8474', '#676055'],
  ['#a9a79e', '#85837b', '#5f5e58'],
  ['#b8a48e', '#93806c', '#6b5c4e'],
]
const FROST = '#e6ecee'

const boneWinter: Make = (w) => {
  const hide = THIN_HIDE[w.appearance % 3]
  const dark = deepen(hide[2])
  return {
    chest: (x, r, waist) => {
      if (r === 0 && Math.abs(x) === 2) return FROST
      if (waist) return hide[2]
      if (x === 0 && r % 2 === 1) return dark
      if (x === -1 && r === 2) return w.skin[2]
      return x < 0 ? hide[0] : hide[1]
    },
    arm: (side, r) => (r === 2 ? (side < 0 ? w.skin[1] : w.skin[2]) : side < 0 ? hide[1] : hide[2]),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 1 ? (even(x) ? hide[2] : w.skin[2]) : x < 0 ? hide[0] : hide[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 1 ? hide[2] : x < 0 ? w.skin[1] : w.skin[2]),
    shoe: dark,
    head: { kind: 'hood', c: [hide[1], dark] },
    wrap: [hide[0], dark],
  }
}

const WAR_RED = '#c2362b'
const WAR_DARK = '#8a231f'
const TOOTH = '#fbf5e6'
const CHALK = '#efe9dc'
const WAR_HIDE: Tones = ['#6e4a38', '#4a352b', '#33241d']

const skullTakers: Make = (w) => {
  const chalked = w.appearance % 2 === 1
  return {
    chest: (x, r, waist) => {
      if (r === 0) return even(x) ? TOOTH : w.skin[1]
      if (waist) return x === 0 ? CHALK : WAR_HIDE[1]
      if (w.female && r === 1) return x < 0 ? WAR_HIDE[0] : WAR_HIDE[1]
      if (chalked ? Math.abs(x) === 1 : x === r - 3 || x === r - 1) return chalked ? CHALK : WAR_RED
      return skinAt(w, x)
    },
    arm: (side, r) => (r === 1 ? WAR_RED : bare(w)(side)),
    hem: w.small ? 1 : 2,
    skirt: (x, r) => (r === 1 ? (even(x) ? WAR_RED : WAR_HIDE[2]) : x < 0 ? WAR_HIDE[0] : WAR_HIDE[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 2 ? WAR_RED : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: WAR_HIDE[2],
    head: chalked ? { kind: 'mohawk', c: WAR_RED } : { kind: 'mask', c: [WAR_RED, WAR_DARK] },
    wrap: [WAR_RED, TOOTH],
  }
}

export const OUTFITS: Record<string, Make> = {
  sandstone_carvers: sandstoneCarvers,
  mammoth_bone_camp: mammothBoneCamp,
  grove_keepers: groveKeepers,
  lake_stilt_folk: lakeStiltFolk,
  menhir_raisers: menhirRaisers,
  first_riders: firstRiders,
  bone_winter: boneWinter,
  skull_takers: skullTakers,
}
