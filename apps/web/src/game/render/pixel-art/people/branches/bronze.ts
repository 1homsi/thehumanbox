import { BRONZE, GOLD, LEATHER, LINEN, deepen, mix, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const WHITE: Tones = ['#fbf7ea', '#e9e2cc', '#c3bba2']
const LAPIS: Tones = ['#4f82d2', '#2f5fa8', '#21437c']
const WOOL: Tones = ['#8d9aa6', '#6c7985', '#4e5964']
const AMBER: Pair = ['#f6b23e', '#d97f1f']
const CEDAR: Tones = ['#5f9a52', '#427a3c', '#2c5a2e']
const STRIPE = ['#d8503e', '#f4f0e0', '#2f7fa0'] as const
const FEATHER = ['#f4f0e0', '#d8503e', '#2f7fa0', '#f2c14a', '#f4f0e0', '#7fbf6a'] as const
const SOOT: Tones = ['#5a544e', '#433e3a', '#2f2b29']
const DRAB: Tones = ['#8a7f6c', '#6f6555', '#544c40']
const DUST: Tones = ['#c2b9a6', '#a69d8a', '#857c6c']
const CHARRED: Pair = ['#40342c', '#2a221d']
const SINGED = '#9a6a3c'
const OXBLOOD: Pair = ['#8a3a30', '#6a2a24']

const bareArm =
  (skin: Tones) =>
  (side: number): string =>
    side < 0 ? skin[0] : skin[1]

const oasisKings: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 4 : 3
  const bead = w.appearance % 2 ? GOLD[0] : '#3fb7a6'
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? bead : x < 0 ? LAPIS[0] : LAPIS[1]
      if (r === 1 && !w.small && (x === -1 || x === 1)) return LAPIS[x < 0 ? 0 : 1]
      if (waist) return x === 0 ? GOLD[1] : LAPIS[2]
      return x < 0 ? WHITE[0] : x === 0 ? WHITE[0] : WHITE[1]
    },
    arm: (side, r) => (r === 2 ? GOLD[1] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? LAPIS[1] : x === 0 && r > 0 ? WHITE[2] : x < 0 ? WHITE[0] : WHITE[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: GOLD[2],
    head: w.appearance % 3 === 2 ? undefined : { kind: 'band', c: LAPIS[1], gem: GOLD[0] },
    wrap: [WHITE[0], LAPIS[1]],
  }
}

const amberCoast: Make = (w) => {
  const wool = tint(WOOL, w.dye.cloth, 0.22)
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === -1 ? AMBER[0] : x === 0 ? AMBER[1] : x < 0 ? wool[0] : wool[1]
      if (x === 1 - r || x === r - 1) return wool[2]
      if (waist) return x < 0 ? wool[1] : wool[2]
      return x < 0 ? wool[0] : wool[1]
    },
    arm: (side) => (side < 0 ? wool[1] : wool[2]),
    hand: (side) => (side < 0 ? wool[1] : undefined),
    hem,
    skirt: (x, r) =>
      r === hem - 1 ? ((x & 1) === 0 ? wool[2] : wool[0]) : x < 0 ? wool[0] : x > 0 ? wool[2] : wool[1],
    leg: (_x, r) => (r % 2 ? '#d8d2c2' : '#b7b09e'),
    shoe: '#7b5f45',
    head: w.appearance % 2 === 0 ? { kind: 'hood', c: [wool[1], wool[2]] } : undefined,
    wrap: [WOOL[0], AMBER[1]],
  }
}

const cedarLords: Make = (w) => {
  const green = tint(CEDAR, w.dye.cloth, 0.15)
  const hem = w.small ? 1 : w.female ? 3 : 1
  return {
    chest: (x, r, waist) => {
      if (r === 0)
        return x === -2 || x === 2
          ? green[x < 0 ? 0 : 1]
          : x < 0
            ? BRONZE[0]
            : x === 0
              ? w.skin[1]
              : BRONZE[1]
      if (waist) return x === 0 ? BRONZE[0] : LEATHER[2]
      if (x === 0 && r === 2) return green[2]
      return x < 0 ? green[0] : green[1]
    },
    arm: (side, r) => (r === 1 ? (side < 0 ? green[1] : green[2]) : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? green[2] : x < 0 ? green[0] : green[1]),
    leg: (x, _r, fromFoot) => (fromFoot <= 2 ? LEATHER[x < 0 ? 1 : 2] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: LEATHER[2],
    head: w.appearance % 3 === 1 ? { kind: 'wreath', c: [CEDAR[0], CEDAR[2], CEDAR[1]] } : undefined,
    wrap: [CEDAR[0], BRONZE[1]],
  }
}

const seaPeoples: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 2
  const feather = FEATHER[w.appearance]
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? GOLD[1] : STRIPE[2]
      if (w.female && r <= 1) return r === 0 ? STRIPE[0] : STRIPE[1]
      if (x === r - 1) return LEATHER[2]
      return x < 0 ? w.skin[0] : x === 0 ? w.skin[1] : w.skin[2]
    },
    arm: bareArm(w.skin),
    hem,
    skirt: (x, r) => (x === 2 ? deepen(STRIPE[r % 3]) : STRIPE[r % 3]),
    leg: (x, _r, fromFoot) => (fromFoot === 2 ? STRIPE[2] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: LEATHER[1],
    head: w.small ? { kind: 'band', c: STRIPE[0] } : { kind: 'spikes', c: feather },
    wrap: [STRIPE[0], STRIPE[1]],
  }
}

const tinMiners: Make = (w) => {
  const tunic = tint(DRAB, w.dye.cloth, 0.2)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === -1 || x === 1 ? LEATHER[2] : x < 0 ? tunic[0] : tunic[1]
      if (x === -2 || x === 2) return tunic[x < 0 ? 0 : 2]
      if (waist) return LEATHER[2]
      return x < 0 ? LEATHER[0] : x === 0 ? LEATHER[1] : LEATHER[1]
    },
    arm: (side) => (side < 0 ? tunic[1] : tunic[2]),
    hand: (side) => (side < 0 ? SOOT[0] : SOOT[1]),
    hem: w.small ? 1 : 2,
    skirt: (x, r) =>
      x === -2 || x === 2 ? tunic[2] : r === 1 ? LEATHER[2] : x < 0 ? LEATHER[0] : LEATHER[1],
    leg: (x) => (x < 0 ? SOOT[0] : SOOT[1]),
    shoe: SOOT[2],
    head: { kind: 'hood', c: [SOOT[0], SOOT[2]] },
    wrap: [SOOT[0], LEATHER[1]],
  }
}

const chariotClans: Make = (w) => {
  const cloth = w.dye.cloth
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? GOLD[0] : OXBLOOD[0]
      if (x === -2 || x === 2) return x < 0 ? cloth[1] : cloth[2]
      return (x + r) & 1 ? BRONZE[2] : x < 0 ? BRONZE[0] : BRONZE[1]
    },
    arm: (side, r) => (r === 3 ? OXBLOOD[0] : side < 0 ? cloth[1] : cloth[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? BRONZE[0] : BRONZE[1]),
    leg: (x, r, fromFoot) =>
      fromFoot <= 2
        ? OXBLOOD[x < 0 ? 0 : 1]
        : r === 1
          ? mix(w.dye.legs[1], '#000000', 0.2)
          : w.dye.legs[x < 0 ? 0 : 1],
    shoe: OXBLOOD[1],
    head:
      w.appearance % 2 === 0 ? { kind: 'crest', shell: [BRONZE[0], BRONZE[1]], c: OXBLOOD[0] } : undefined,
    wrap: [BRONZE[0], OXBLOOD[0]],
  }
}

const theGreatDrought: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === r - 2 || x === r) return DUST[2]
      if (waist) return (x & 1) === 0 ? DUST[1] : DUST[2]
      return x < 0 ? DUST[0] : DUST[1]
    },
    arm: (side, r) => (r === 1 ? DUST[side < 0 ? 1 : 2] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) =>
      r === hem - 1 && (x & 1) === 0 ? DUST[2] : x === r - 1 ? DUST[2] : x < 0 ? DUST[0] : DUST[1],
    leg: (x) => (x < 0 ? w.skin[1] : w.skin[2]),
    shoe: DUST[2],
    head: w.small ? { kind: 'band', c: DUST[1] } : { kind: 'mask', c: [DUST[0], DUST[1]] },
    wrap: [DUST[0], DUST[2]],
  }
}

const palaceBurners: Make = (w) => {
  const hem = w.small ? 1 : 2
  const burnt = (x: number, r: number) => (x * 3 + r * 5 + w.appearance) % 7 === 0
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x >= 1) return x === 1 ? w.skin[1] : w.skin[2]
      if (burnt(x, r)) return CHARRED[0]
      if (waist) return SINGED
      if (x === 1 - r) return LINEN[2]
      return x < 0 ? LINEN[0] : LINEN[1]
    },
    arm: bareArm(w.skin),
    hand: (side) => (side > 0 ? CHARRED[0] : undefined),
    hem,
    skirt: (x, r) =>
      r === hem - 1
        ? (x & 1) === 0
          ? CHARRED[0]
          : SINGED
        : burnt(x, r + 2)
          ? CHARRED[1]
          : x < 0
            ? LINEN[0]
            : LINEN[2],
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? CHARRED[0] : x < 0 ? w.skin[0] : w.skin[1]),
    shoe: w.skin[2],
    head: w.appearance % 3 === 0 ? { kind: 'band', c: CHARRED[0] } : undefined,
    wrap: [LINEN[1], CHARRED[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  oasis_kings: oasisKings,
  amber_coast: amberCoast,
  cedar_lords: cedarLords,
  sea_peoples: seaPeoples,
  tin_miners: tinMiners,
  chariot_clans: chariotClans,
  the_great_drought: theGreatDrought,
  palace_burners: palaceBurners,
}
