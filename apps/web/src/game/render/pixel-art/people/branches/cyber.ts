import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const GRAPHITE: Tones = ['#4a4f60', '#3a3f4e', '#2a2e3a']
const SHIRT_WHITE = '#f2f4f8'
const LAPEL = '#ffcf40'
const LAPEL_GLOW = '#fff2a8'
const CORP_TIE: readonly string[] = ['#ffcf40', '#c82848', '#3a8ad8', '#2ab890', '#9a52d8', '#f08a2a']

const RAINCAPE: Tones = ['#c4e4dc', '#9cc2b8', '#78a096']
const SCRAP: Pair = ['#a89a86', '#6a5040']
const GRIME_LEG: Pair = ['#5a5248', '#433c34']
const SCRAP_LEDS = ['#ff7a3a', '#7aff6a', '#ff4a6a', '#5ad8ff', '#ffd04a', '#d07aff'] as const

const LEATHER: Tones = ['#3a3640', '#24222a', '#16141a']
const CHROME: Tones = ['#eef2f6', '#c8d0d8', '#8890a0']
const STUD = '#f4f6fa'
const GANG_JEANS: Pair = ['#7a2a34', '#5a1e26']
const GANG_HAIR = ['#ff3a5a', '#d8f03a', '#3ae0ff', '#ff8a2a', '#c45aff', '#f4f6fa'] as const

const BAZAAR: readonly (readonly [string, string, string])[] = [
  ['#ff5ab0', '#ff9a3a', '#36e0c8'],
  ['#36e0c8', '#ffe04a', '#ff5ab0'],
  ['#ff9a3a', '#7a6aff', '#ffe04a'],
  ['#7a6aff', '#36e0c8', '#ff9a3a'],
  ['#ffe04a', '#ff5ab0', '#7a6aff'],
  ['#5ae86a', '#ff5ab0', '#36e0c8'],
]
const SHADES = '#1a1830'

const MAROON: Tones = ['#a83048', '#8a2438', '#621a2a']
const WIRE = '#1c1e24'
const LED = '#4cff8a'
const LED_ALT = '#5ac8ff'

const MATTE: Tones = ['#22252e', '#16181e', '#0e1014']
const BLANK: Pair = ['#dde4ec', '#b4bcc8']
const ICE_SEAM = '#9ad8f0'

const SEALED: Tones = ['#eef0dc', '#d2d6bc', '#a8ae90']
const PORT = '#d83030'
const PORT_RIM = '#7a1a1a'
const VISOR_GLASS = '#f0a898'

const corpSovereign: Make = (w) => {
  const tie = CORP_TIE[w.appearance]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return GRAPHITE[2]
      if (x === 0) return r === 0 ? SHIRT_WHITE : tie
      if (Math.abs(x) === 1 && r <= 1) return r === 0 ? SHIRT_WHITE : x < 0 ? LAPEL_GLOW : LAPEL
      return x < 0 ? GRAPHITE[0] : GRAPHITE[1]
    },
    arm: (side, r) => (r >= 3 ? SHIRT_WHITE : side < 0 ? GRAPHITE[1] : GRAPHITE[2]),
    hem,
    skirt: (x, r) => (r === last ? GRAPHITE[2] : x < 0 ? GRAPHITE[0] : GRAPHITE[1]),
    leg: (x) => (x < 0 ? GRAPHITE[1] : GRAPHITE[2]),
    shoe: '#101218',
    head: w.appearance % 3 === 2 ? { kind: 'band', c: GRAPHITE[2], gem: LAPEL } : undefined,
    wrap: [GRAPHITE[1], LAPEL],
  }
}

const undercity: Make = (w) => {
  const led = SCRAP_LEDS[w.appearance]
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return RAINCAPE[2]
      if ((x + r * 3 + w.appearance) % 4 === 0) return '#e4f4f0'
      return x < 0 ? RAINCAPE[0] : x === 2 ? RAINCAPE[2] : RAINCAPE[1]
    },
    arm: (side, r) => (r >= 2 ? RAINCAPE[2] : side < 0 ? RAINCAPE[1] : RAINCAPE[2]),
    hand: (side) => (side > 0 ? SCRAP[0] : undefined),
    hem,
    skirt: (x, r) =>
      r === last ? ((x & 1) === 0 ? RAINCAPE[2] : '#e4f4f0') : x < 0 ? RAINCAPE[0] : RAINCAPE[1],
    leg: (x) => (x < 0 ? GRIME_LEG[0] : GRIME_LEG[1]),
    shoe: '#2a2620',
    head:
      w.appearance % 2 === 0 || w.small
        ? { kind: 'hood', c: [RAINCAPE[0], RAINCAPE[2]] }
        : { kind: 'mask', c: [SCRAP[0], led] },
    wrap: [RAINCAPE[1], SCRAP[1]],
  }
}

const chromeGangs: Make = (w) => {
  const hair = GANG_HAIR[w.appearance]
  const hem = 0
  return {
    chest: (x, r, waist) => {
      if (r === 0 && Math.abs(x) === 2) return STUD
      if (waist) return x === 0 ? CHROME[1] : LEATHER[2]
      if (x === 0) return r === 1 ? hair : LEATHER[2]
      if (r === 2 && x === -1) return STUD
      return x < 0 ? LEATHER[0] : LEATHER[1]
    },
    arm: (side, r) =>
      side > 0 || w.appearance % 2 === 0 ? (r % 2 ? CHROME[2] : CHROME[1]) : r === 0 ? STUD : LEATHER[1],
    hand: (side) => (side > 0 || w.appearance % 2 === 0 ? CHROME[0] : undefined),
    hem,
    skirt: () => LEATHER[2],
    leg: (x, _r, fromFoot) =>
      w.appearance % 3 === 1 && x > 0
        ? fromFoot % 2
          ? CHROME[1]
          : CHROME[2]
        : x < 0
          ? GANG_JEANS[0]
          : GANG_JEANS[1],
    shoe: '#0c0c10',
    head: w.small
      ? { kind: 'dot', c: hair }
      : w.appearance % 2
        ? { kind: 'spikes', c: CHROME[0] }
        : { kind: 'mohawk', c: hair },
    wrap: [LEATHER[1], CHROME[1]],
  }
}

const neonBazaar: Make = (w) => {
  const [a, b, c] = BAZAAR[w.appearance]
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return c
      const band = (x - r + 8) % 3
      return band === 0 ? a : band === 1 ? b : x === 2 ? c : a
    },
    arm: (side, r) => (r === 0 ? b : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === last ? c : (x + r + 8) % 2 ? a : b),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: c,
    head: { kind: 'visor', c: SHADES },
    wrap: [BAZAAR[0][0], BAZAAR[0][2]],
  }
}

const ghostInTheShrine: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return WIRE
      if (x === r - 2 || x === r - 1) return (x + r) % 3 === 0 ? (w.appearance % 2 ? LED : LED_ALT) : WIRE
      if (x === 2 && !w.female) return w.skin[2]
      return x < 0 ? MAROON[0] : MAROON[1]
    },
    arm: (side, r) => (side < 0 ? (r === 2 ? WIRE : MAROON[1]) : w.skin[1]),
    hem,
    skirt: (x, r) => (r === last ? MAROON[2] : x === 0 ? WIRE : x < 0 ? MAROON[0] : MAROON[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#3a2a20',
    head: { kind: 'band', c: WIRE, gem: w.appearance % 2 ? LED : LED_ALT },
    wrap: [MAROON[1], LED],
  }
}

const blackIce: Make = (w) => {
  return {
    chest: (x, r, waist) => {
      if (waist) return MATTE[2]
      if (x === -2 && (r + w.appearance) % 3 === 0) return ICE_SEAM
      return x < 0 ? MATTE[0] : MATTE[1]
    },
    arm: (side) => (side < 0 ? MATTE[1] : MATTE[2]),
    hem: 0,
    skirt: () => MATTE[2],
    leg: (x) => (x < 0 ? MATTE[1] : MATTE[2]),
    shoe: '#050608',
    head: w.small ? { kind: 'hood', c: [MATTE[0], MATTE[1]] } : { kind: 'dome', shell: MATTE, visor: BLANK },
    wrap: [MATTE[1], ICE_SEAM],
  }
}

const plaguePatch: Make = (w) => {
  const hem = w.small ? 0 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return SEALED[2]
      if (r === 1 && x === 1) return PORT
      if (r === 1 && x === 0) return PORT_RIM
      if (r === 3 && x === -1 && w.appearance % 2) return PORT
      return x < 0 ? SEALED[0] : SEALED[1]
    },
    arm: (side, r) => (r === 1 && side < 0 ? PORT : side < 0 ? SEALED[1] : SEALED[2]),
    hand: () => '#5a6a48',
    hem,
    skirt: (x, r) => (r === last ? PORT_RIM : x < 0 ? SEALED[0] : SEALED[1]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? '#5a6a48' : x < 0 ? SEALED[1] : SEALED[2]),
    shoe: '#3a4430',
    head: w.small
      ? { kind: 'hood', c: [SEALED[0], SEALED[2]] }
      : { kind: 'helmet', shell: SEALED, glass: VISOR_GLASS },
    wrap: [SEALED[0], PORT],
  }
}

export const OUTFITS: Record<string, Make> = {
  corp_sovereign: corpSovereign,
  undercity,
  chrome_gangs: chromeGangs,
  neon_bazaar: neonBazaar,
  ghost_in_the_shrine: ghostInTheShrine,
  black_ice: blackIce,
  plague_patch: plaguePatch,
}
