import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const EMBER_ROBE = ['#ffcf4a', '#ff9a2e', '#ec6420', '#c83c1c', '#8e2416'] as const
const CROWNS = [
  ['#ffe26a', '#ff8a24', '#ffe26a', '#e8461c', '#ffe26a'],
  ['#ff8a24', '#ffe26a', '#e8461c', '#ffe26a', '#ff8a24'],
  ['#e8461c', '#ff8a24', '#ffe26a', '#ff8a24', '#e8461c'],
] as const
const SOOT: Tones = ['#6e665e', '#57504a', '#3f3a35']
const BRAND = '#ff5a1e'
const BRAND_SCAR = '#a83a26'
const APRON: Tones = ['#d8702e', '#b45624', '#7e3a1a']
const BURNT: Tones = ['#8a5a3e', '#6a4230', '#4a2c22']
const ASH_WRAP = '#b8aa98'
const BLISTER: Pair = ['#d88a6a', '#b4664e']
const WHITE_HOT: Tones = ['#fffef6', '#fbf3d8', '#e6d8b0']
const HALO = '#fff0a0'
const QUILT: Tones = ['#8f8486', '#74696b', '#5a5052']
const QUILT_RED: Pair = ['#a2524a', '#823e38']
const STITCH = '#c8b8b0'
const NOVA: Tones = ['#232027', '#18161b', '#0e0d10']
const SEAM = '#e0282c'
const SEAM_DIM = '#a0181e'

const starLifters: Make = (w) => {
  const hem = w.small ? 1 : 3
  const at = (i: number) => EMBER_ROBE[Math.max(0, Math.min(4, i))]
  return {
    chest: (x, r, waist) => (waist ? at(4) : at(r + (x > 0 ? 1 : 0) - 1)),
    arm: (_side, r) => at(r),
    hem,
    skirt: (x, r) => (x === 0 && r < hem - 1 ? at(1) : at(3 + (r === hem - 1 ? 1 : 0))),
    leg: (x) => (x < 0 ? at(3) : at(4)),
    shoe: '#5e1a12',
    head: { kind: 'wreath', c: CROWNS[w.appearance % 3] },
    wrap: [at(0), at(3)],
  }
}

const emberSerfs: Make = (w) => {
  const hem = w.small ? 1 : 2
  const skin = w.skin
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? BRAND : '#2e2a26'
      if (r === 0 && Math.abs(x) === 2) return skin[x < 0 ? 0 : 1]
      if (Math.abs(x) <= 1 && r > 0) return x < 0 ? APRON[0] : APRON[1]
      if ((x * 2 + r + w.appearance) % 5 === 0) return SOOT[2]
      return x < 0 ? SOOT[0] : SOOT[1]
    },
    arm: (side, r) =>
      r === 1 && side === (w.appearance % 2 ? 1 : -1) ? BRAND : side < 0 ? skin[0] : skin[1],
    hem,
    skirt: (x, r) =>
      Math.abs(x) <= 1
        ? r === hem - 1
          ? APRON[2]
          : x < 0
            ? APRON[0]
            : APRON[1]
        : r === hem - 1
          ? SOOT[2]
          : x < 0
            ? SOOT[0]
            : SOOT[1],
    leg: (x, r) => (r === 2 && x < 0 ? BRAND_SCAR : x < 0 ? skin[1] : skin[2]),
    shoe: '#2a2522',
    head: w.appearance % 3 === 2 ? { kind: 'band', c: SOOT[2], gem: BRAND } : undefined,
    wrap: [APRON[0], SOOT[2]],
  }
}

const flareYears: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return ASH_WRAP
    if (x === r - 2 || x === r - 3) return ASH_WRAP
    if ((x + r * 3 + w.appearance) % 7 === 0) return BLISTER[0]
    return x < 0 ? BURNT[0] : BURNT[1]
  },
  arm: (side, r) => (r % 2 ? ASH_WRAP : side < 0 ? BURNT[1] : BURNT[2]),
  hand: () => BURNT[2],
  hem: 0,
  skirt: (x) => (x < 0 ? BURNT[0] : BURNT[1]),
  leg: (x, r) => (r % 2 ? ASH_WRAP : x < 0 ? BURNT[1] : BURNT[2]),
  shoe: '#2c1c16',
  head: { kind: 'hood', c: w.appearance % 2 ? [BLISTER[0], BURNT[2]] : [BURNT[0], BLISTER[1]] },
  stick: '#4a3020',
  wrap: [BURNT[1], ASH_WRAP],
})

const coronaChoir: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return HALO
      if (r === 0 && x === 0) return HALO
      return x < 0 ? WHITE_HOT[0] : x === 0 ? WHITE_HOT[1] : WHITE_HOT[2]
    },
    arm: (side) => (side < 0 ? WHITE_HOT[1] : WHITE_HOT[2]),
    hand: () => HALO,
    hem,
    skirt: (x, r) => (r === hem - 1 ? HALO : x < 0 ? WHITE_HOT[0] : x > 0 ? WHITE_HOT[2] : WHITE_HOT[1]),
    leg: (x) => (x < 0 ? WHITE_HOT[1] : WHITE_HOT[2]),
    shoe: '#d8c48a',
    head: w.appearance % 2 ? { kind: 'halo', c: HALO } : { kind: 'hood', c: [WHITE_HOT[0], HALO] },
    stick: '#f0e4c0',
    wrap: [WHITE_HOT[0], HALO],
  }
}

const coldFire: Make = (w) => {
  const hem = w.small ? 0 : 1
  return {
    chest: (x, r, waist) => {
      if (waist) return QUILT_RED[1]
      if (r % 2 === 0 && x % 2 === 0) return STITCH
      return (x + r) % 2 ? QUILT_RED[0] : x < 0 ? QUILT[0] : QUILT[1]
    },
    arm: (side, r) => (r % 2 ? QUILT_RED[side < 0 ? 0 : 1] : side < 0 ? QUILT[1] : QUILT[2]),
    hand: () => QUILT[2],
    hem,
    skirt: (x) => (x < 0 ? QUILT[1] : QUILT[2]),
    leg: (x) => (x < 0 ? QUILT[1] : QUILT[2]),
    shoe: '#3c3436',
    head:
      w.appearance % 2
        ? { kind: 'nightcap', c: [QUILT[0], QUILT[2]], tip: QUILT_RED[0] }
        : { kind: 'hood', c: [QUILT_RED[0], QUILT[2]] },
    wrap: [QUILT[0], QUILT_RED[0]],
  }
}

const novaBombers: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === 0 ? SEAM : NOVA[2]
    if (x === 0 && r > 0) return SEAM_DIM
    return x < 0 ? NOVA[0] : NOVA[1]
  },
  arm: (side, r) => (r === 2 ? SEAM : side < 0 ? NOVA[1] : NOVA[2]),
  hand: () => NOVA[2],
  hem: 0,
  skirt: (x) => (x < 0 ? NOVA[0] : NOVA[1]),
  leg: (x) => (x === -2 || x === 2 ? SEAM_DIM : x < 0 ? NOVA[1] : NOVA[2]),
  shoe: NOVA[2],
  head: w.small
    ? { kind: 'band', c: NOVA[0], gem: SEAM }
    : w.appearance % 2
      ? { kind: 'mask', c: [NOVA[0], SEAM] }
      : { kind: 'crest', shell: [NOVA[0], NOVA[2]], c: SEAM },
  stick: null,
  wrap: [NOVA[1], SEAM],
})

export const OUTFITS: Record<string, Make> = {
  star_lifters: starLifters,
  ember_serfs: emberSerfs,
  flare_years: flareYears,
  corona_choir: coronaChoir,
  cold_fire: coldFire,
  nova_bombers: novaBombers,
}
