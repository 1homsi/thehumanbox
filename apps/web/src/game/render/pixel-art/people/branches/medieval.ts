import { LEATHER, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const KAFTAN: Tones = ['#2f8a96', '#226c78', '#174e58']
const KAFTAN_GOLD = '#e8c454'
const TURBAN: Pair = ['#f6f2e6', '#d6ccb4']
const FJORD_WOOL: Tones = ['#4f7f8e', '#3c6472', '#2b4a55']
const FJORD_FUR: Pair = ['#ebdfc6', '#bfae8c']
const BROOCH = '#e2b84a'
const HOOD_GREEN: Tones = ['#4a7a2e', '#365e22', '#264418']
const JERKIN: Tones = ['#8c5f38', '#6e4828', '#4e321c']
const SOOT_SPOT = '#2e2b28'
const VELVET: Tones = ['#9a2244', '#781a36', '#541226']
const VELVET_CAP: Pair = ['#3b2440', '#26162a']
const GOLD_CHAIN = '#e6c66a'
const HABIT: Tones = ['#c9bea6', '#aa9f86', '#83796a']
const ROPE_BELT = '#e4d8ac'
const DEEL: Tones = ['#3f6fd6', '#2e55ae', '#213e80']
const SASH = '#ec8c2c'
const KHAN_FUR: Pair = ['#cfa676', '#9c7546']
const KHAN_BOOT = '#7a2a22'
const WAXED: Tones = ['#3d352b', '#2c261e', '#1e1a14']
const BEAK: Pair = ['#dccfa2', '#b6a776']
const SACKCLOTH: Tones = ['#7c7262', '#625a4d', '#4a4439']
const YOKE: Pair = ['#a26e3c', '#7a5028']
const STRAW = '#bfa66a'

const caliphateGardens: Make = (w) => {
  const robe = tint(KAFTAN, w.dye.cloth, 0.18)
  const hem = w.small ? 1 : 3
  const motif = (x: number, r: number) => ((x + r) % 3 === 0 ? KAFTAN_GOLD : x < 0 ? robe[0] : robe[1])
  return {
    chest: (x, r, waist) => (waist ? KAFTAN_GOLD : x === 0 ? robe[2] : motif(x, r)),
    arm: (side, r) => (r === 3 ? KAFTAN_GOLD : side < 0 ? robe[1] : robe[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? robe[2] : motif(x, r + 1)),
    leg: (x) => (x < 0 ? TURBAN[1] : robe[2]),
    shoe: '#c8a040',
    head: w.small
      ? { kind: 'hood', c: TURBAN }
      : w.female
        ? { kind: 'hood', c: [robe[0], robe[2]] }
        : { kind: 'nightcap', c: TURBAN, tip: robe[1] },
    wrap: [KAFTAN[0], KAFTAN_GOLD],
  }
}

const fjordHolds: Make = (w) => {
  const wool = tint(FJORD_WOOL, w.dye.cloth, 0.12)
  const hem = w.female && !w.small ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? FJORD_FUR[0] : FJORD_FUR[1]
      if (r === 1 && (w.female ? x === -1 || x === 1 : x === -1)) return BROOCH
      if (waist) return LEATHER[2]
      return x < 0 ? wool[0] : wool[1]
    },
    arm: (side) => (side < 0 ? wool[1] : wool[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? FJORD_FUR[1] : x < 0 ? wool[0] : wool[2]),
    leg: (x, r) => (r % 2 ? FJORD_FUR[1] : x < 0 ? wool[1] : wool[2]),
    shoe: LEATHER[2],
    head: w.small ? { kind: 'band', c: BROOCH } : w.female ? undefined : { kind: 'cap', c: FJORD_FUR },
    wrap: [FJORD_WOOL[0], FJORD_FUR[0]],
  }
}

const charcoalBurners: Make = (w) => {
  const hood = HOOD_GREEN
  const hem = w.female && !w.small ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 0 ? hood[0] : hood[1]
      if (waist) return JERKIN[2]
      if ((x * 3 + r * 2 + w.appearance) % 7 === 0) return SOOT_SPOT
      return x < 0 ? JERKIN[0] : x === 0 ? JERKIN[2] : JERKIN[1]
    },
    arm: (side) => (side < 0 ? hood[1] : hood[2]),
    hem,
    skirt: (x) => (x < 0 ? hood[1] : hood[2]),
    leg: (x) => (x < 0 ? hood[1] : JERKIN[2]),
    shoe: SOOT_SPOT,
    head: { kind: 'hood', c: [hood[0], hood[1]] },
    wrap: [HOOD_GREEN[0], JERKIN[0]],
  }
}

const merchantLagoon: Make = (w) => {
  const gown = tint(VELVET, w.dye.cloth, 0.12)
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 || Math.abs(x) === 2 ? GOLD_CHAIN : gown[1]
      if (r === 1 && x === 0) return GOLD_CHAIN
      if (waist) return gown[2]
      return x < 0 ? gown[0] : gown[1]
    },
    arm: (side, r) => (r === 3 ? '#efe6d4' : side < 0 ? gown[1] : gown[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? '#efe6d4' : x < 0 ? gown[0] : x > 0 ? gown[2] : gown[1]),
    leg: (x) => (x < 0 ? gown[1] : gown[2]),
    shoe: VELVET_CAP[1],
    head: w.small ? { kind: 'nightcap', c: VELVET_CAP, tip: GOLD_CHAIN } : { kind: 'cap', c: VELVET_CAP },
    wrap: [VELVET[0], GOLD_CHAIN],
  }
}

const cloisterPeaks: Make = (w) => {
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? HABIT[2] : ROPE_BELT
      if (r === 0) return HABIT[2]
      return x < 0 ? HABIT[0] : x === 0 ? HABIT[1] : HABIT[1]
    },
    arm: (side) => (side < 0 ? HABIT[1] : HABIT[2]),
    hem,
    skirt: (x, r) => (x === 0 && r < 2 ? ROPE_BELT : x < 0 ? HABIT[0] : HABIT[2]),
    leg: (x) => (x < 0 ? HABIT[1] : HABIT[2]),
    shoe: LEATHER[1],
    head: w.appearance % 2 === 0 || w.small ? { kind: 'hood', c: [HABIT[1], HABIT[2]] } : undefined,
    wrap: [HABIT[0], ROPE_BELT],
  }
}

const khanate: Make = (w) => {
  const silk = tint(DEEL, w.dye.cloth, 0.2)
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return SASH
      if (x === r - 1) return KAFTAN_GOLD
      return x < r - 1 ? silk[0] : silk[1]
    },
    arm: (side, r) => (r === 3 ? KAFTAN_GOLD : side < 0 ? silk[1] : silk[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? silk[2] : x === 2 ? KAFTAN_GOLD : x < 0 ? silk[0] : silk[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 3 ? KHAN_BOOT : x < 0 ? silk[1] : silk[2]),
    shoe: KHAN_BOOT,
    head: w.small ? { kind: 'band', c: KHAN_FUR[0] } : { kind: 'hat', c: KHAN_FUR, plume: SASH },
    wrap: [DEEL[0], SASH],
  }
}

const theBlackDeath: Make = (w) => {
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (r === 0 && !w.small && (x === -1 || x === 0)) return BEAK[r === 0 && x === 0 ? 1 : 0]
      if (waist) return WAXED[2]
      if (x === 0) return WAXED[2]
      return x < 0 ? WAXED[0] : WAXED[1]
    },
    arm: (side) => (side < 0 ? WAXED[1] : WAXED[2]),
    hand: () => BEAK[1],
    hem,
    skirt: (x) => (x < 0 ? WAXED[0] : x > 0 ? WAXED[2] : WAXED[1]),
    leg: (x) => (x < 0 ? WAXED[1] : WAXED[2]),
    shoe: WAXED[2],
    head: w.small
      ? { kind: 'hood', c: [WAXED[0], WAXED[1]] }
      : w.appearance % 2
        ? { kind: 'hat', c: [WAXED[0], WAXED[2]] }
        : { kind: 'mask', c: BEAK },
    stick: WAXED[2],
    wrap: [WAXED[1], BEAK[0]],
  }
}

const serfWinter: Make = (w) => {
  const hem = w.small ? 1 : 2
  const weave = (x: number, r: number) =>
    (x * 2 + r) % 4 === 0 ? SACKCLOTH[2] : x < 0 ? SACKCLOTH[0] : SACKCLOTH[1]
  return {
    chest: (x, r, waist) => {
      if (r === 0 && !w.small) return x === 0 ? YOKE[1] : YOKE[0]
      if (waist) return STRAW
      return weave(x, r)
    },
    arm: (side, r) => (r === 0 ? YOKE[0] : side < 0 ? SACKCLOTH[1] : SACKCLOTH[2]),
    hand: (side) => (w.small ? undefined : side < 0 ? YOKE[1] : SACKCLOTH[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && x % 2 ? SACKCLOTH[2] : weave(x, r + 2)),
    leg: (x, r) => (r % 2 ? STRAW : x < 0 ? SACKCLOTH[1] : SACKCLOTH[2]),
    shoe: STRAW,
    head: w.female || w.small ? { kind: 'hood', c: [SACKCLOTH[1], SACKCLOTH[2]] } : undefined,
    wrap: [SACKCLOTH[0], YOKE[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  caliphate_gardens: caliphateGardens,
  fjord_holds: fjordHolds,
  charcoal_burners: charcoalBurners,
  merchant_lagoon: merchantLagoon,
  cloister_peaks: cloisterPeaks,
  khanate,
  the_black_death: theBlackDeath,
  serf_winter: serfWinter,
}
