import { FUR, GOLD, LEATHER, deepen, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const INDIGO: Tones = ['#4a58a6', '#36428a', '#262f68']
const VEIL: Pair = ['#7f8fd0', '#5a69b4']
const SALT = '#e9eef2'
const HIDE: Tones = ['#9a6c44', '#7a5232', '#573a24']
const IRON: Tones = ['#9aa4ab', '#6c767e', '#4a5259']
const LIME = '#f4f1e2'
const TARTAN_RED: Tones = ['#c25a40', '#9c4030', '#6f2c24']
const TARTAN_GREEN: Tones = ['#5a9460', '#3f7a4a', '#2b5a36']
const TARTAN_BLUE: Tones = ['#5f7fc0', '#43609c', '#2f4574']
const SEA: Tones = ['#3f9a92', '#2c7770', '#1f5750']
const SAIL: Tones = ['#e6dcc0', '#cdbf9c', '#a39674']
const SILVER: Pair = ['#e8edf0', '#b9c3ca']
const GOAT: Tones = ['#d9d4c4', '#b3ad9c', '#7d776b']
const GOAT_DARK = '#4e4a44'
const FELT_CAP: Pair = ['#e2d2a8', '#bda67a']
const RIDER_RED: Pair = ['#a8452f', '#7d3122']
const SACK: Tones = ['#9c8860', '#806e4c', '#5e5038']
const ROPE = '#d8c8a0'
const SHIFT: Tones = ['#cfc6ac', '#b8ae94', '#948b74']
const COLLAR: Pair = ['#4e565e', '#353b42']

const saltCaravans: Make = (w) => {
  const robe = tint(INDIGO, w.dye.cloth, 0.12)
  const hem = w.small ? 1 : 4
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 1 ? SALT : robe[2]
      if (x === 0 && r > 0) return robe[2]
      return x < 0 ? robe[0] : robe[1]
    },
    arm: (side) => (side < 0 ? robe[1] : robe[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? SALT : x === 1 ? robe[2] : x < 0 ? robe[0] : robe[1]),
    leg: (x) => (x < 0 ? robe[1] : robe[2]),
    shoe: LEATHER[2],
    head: w.small ? { kind: 'hood', c: [VEIL[0], VEIL[1]] } : { kind: 'mask', c: VEIL },
    wrap: [INDIGO[0], SALT],
  }
}

const frostSmiths: Make = (w) => {
  const hide = tint(HIDE, w.dye.cloth, 0.12)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? hide[2] : FUR
      if (r === 1 && x === -1) return IRON[1]
      if (waist) return x === 0 ? IRON[0] : hide[2]
      if (x === 0) return FUR
      return x < 0 ? hide[0] : hide[1]
    },
    arm: (side, r) => (r >= 3 ? FUR : side < 0 ? hide[1] : hide[2]),
    hem: w.small ? 0 : 1,
    skirt: (x) => ((x & 1) === 0 ? FUR : '#cfc4a8'),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? (x < 0 ? FUR : '#cfc4a8') : x < 0 ? hide[1] : hide[2]),
    shoe: '#b9ad90',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [FUR, '#cfc4a8'] } : undefined,
    wrap: [HIDE[0], '#efe6d0'],
  }
}

const hillfortTribes: Make = (w) => {
  const [warp, weft] = (
    [
      [TARTAN_RED, TARTAN_GREEN],
      [TARTAN_GREEN, TARTAN_BLUE],
      [TARTAN_BLUE, TARTAN_RED],
    ] as const
  )[w.appearance % 3]
  const check = (x: number, r: number) =>
    x === 0 && r % 2 === 0 ? GOLD[0] : x === 0 || r % 2 === 0 ? weft[1] : x < 0 ? warp[0] : warp[1]
  return {
    chest: (x, r, waist) => {
      if (waist) return LEATHER[2]
      if (x > 2 - r - (w.small ? 1 : 0) && x > 0) return x === 2 ? w.skin[2] : w.skin[1]
      return check(x, r)
    },
    arm: (side, r) => (side < 0 ? check(-1, r + 1) : w.skin[1]),
    hem: w.female && !w.small ? 3 : 1,
    skirt: (x, r) => check(x, r + 1),
    leg: (x, r) => (r % 2 ? warp[2] : x < 0 ? weft[0] : weft[1]),
    shoe: LEATHER[2],
    head: w.small
      ? { kind: 'dot', c: LIME }
      : w.female
        ? { kind: 'mohawk', c: LIME }
        : { kind: 'spikes', c: LIME },
    wrap: [TARTAN_RED[0], TARTAN_GREEN[1]],
  }
}

const reefRaiders: Make = (w) => {
  const cloak = tint(SEA, w.dye.cloth, 0.15)
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? SILVER[0] : LEATHER[2]
      if (r === 0 && x === 1) return SILVER[0]
      if (x <= 1 - r || x < 0) return x < -1 ? cloak[0] : x === -1 ? cloak[1] : cloak[2]
      return x === 2 ? SAIL[2] : SAIL[1]
    },
    arm: (side, r) => (side < 0 ? cloak[r % 2 ? 1 : 2] : r === 2 ? SILVER[1] : w.skin[1]),
    hem,
    skirt: (x, r) => (x < 0 ? cloak[1] : r === hem - 1 ? SAIL[2] : x === 0 ? cloak[2] : SAIL[1]),
    leg: (x, r) => (r % 2 ? LEATHER[2] : x < 0 ? SAIL[1] : SAIL[2]),
    shoe: deepen(SEA[2]),
    head:
      w.appearance % 3 === 0
        ? { kind: 'cap', c: [LEATHER[1], LEATHER[2]] }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: SEA[1], gem: SILVER[0] }
          : undefined,
    wrap: [SEA[0], '#e8c860'],
  }
}

const eyrieClans: Make = (w) => {
  const shag = (x: number, r: number) =>
    (x * 2 + r * 3 + 8) % 5 === 0 ? GOAT_DARK : (x + r) & 1 ? GOAT[1] : x < 0 ? GOAT[0] : GOAT[2]
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => (waist ? (x === 0 ? IRON[0] : GOAT_DARK) : shag(x, r)),
    arm: (side, r) => shag(side * 2, r + 1),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ((x & 1) === 0 ? GOAT[0] : GOAT_DARK) : shag(x, r + 1)),
    leg: (x, r) => (r % 2 ? '#6a6158' : x < 0 ? '#8a8074' : '#756c62'),
    shoe: '#4a433c',
    head: w.small ? { kind: 'band', c: IRON[1] } : { kind: 'hat', c: [IRON[0], IRON[1]] },
    wrap: [GOAT[0], IRON[1]],
  }
}

const horseLords: Make = (w) => {
  const coat = w.dye.cloth
  const trim = w.dye.accent
  return {
    chest: (x, r, waist) => {
      if (waist) return x === -1 ? GOLD[0] : RIDER_RED[1]
      if (x === 1 - r) return trim
      return x < 1 - r ? coat[0] : coat[1]
    },
    arm: (side, r) => (r === 3 ? trim : side < 0 ? coat[1] : coat[2]),
    hem: w.small ? 0 : 1,
    skirt: (x) => (x === -1 ? trim : x < 0 ? coat[0] : coat[2]),
    leg: (x, r, fromFoot) => (fromFoot <= 3 ? RIDER_RED[x < 0 ? 0 : 1] : r % 2 ? FELT_CAP[1] : FELT_CAP[0]),
    shoe: RIDER_RED[1],
    head: w.small
      ? { kind: 'nightcap', c: FELT_CAP, tip: RIDER_RED[0] }
      : { kind: 'crest', shell: FELT_CAP, c: FELT_CAP[0] },
    wrap: [FELT_CAP[0], RIDER_RED[0]],
  }
}

const ironFamine: Make = (w) => {
  const hem = w.small ? 1 : 2
  const weave = (x: number, r: number) => ((x + r * 2) % 3 === 0 ? SACK[2] : x < 0 ? SACK[0] : SACK[1])
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x === 0) return w.skin[2]
      if (waist) return (x & 1) === 0 ? ROPE : SACK[2]
      return weave(x, r)
    },
    arm: (side) => (side < 0 ? w.skin[1] : w.skin[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 && (x & 1) !== 0 ? SACK[2] : weave(x, r + 1)),
    leg: (x) => (x < 0 ? w.skin[1] : w.skin[2]),
    shoe: SACK[2],
    head: { kind: 'hood', c: [SACK[1], SACK[2]] },
    wrap: [SACK[0], SACK[2]],
  }
}

const theEnslaved: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === -2 || x === 2 ? w.skin[x < 0 ? 0 : 2] : x < 0 ? COLLAR[0] : COLLAR[1]
      if (r === 1 && x === 0) return COLLAR[0]
      if (waist) return x < 0 ? SHIFT[1] : SHIFT[2]
      return x < 0 ? SHIFT[0] : x === 0 ? SHIFT[0] : SHIFT[1]
    },
    arm: (side) => (side < 0 ? w.skin[0] : w.skin[1]),
    hand: (side) => (side < 0 ? COLLAR[0] : COLLAR[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? SHIFT[2] : x < 0 ? SHIFT[0] : x > 0 ? SHIFT[2] : SHIFT[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? COLLAR[0] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    stick: null,
    wrap: [SHIFT[0], COLLAR[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  salt_caravans: saltCaravans,
  frost_smiths: frostSmiths,
  hillfort_tribes: hillfortTribes,
  reef_raiders: reefRaiders,
  eyrie_clans: eyrieClans,
  horse_lords: horseLords,
  iron_famine: ironFamine,
  the_enslaved: theEnslaved,
}
