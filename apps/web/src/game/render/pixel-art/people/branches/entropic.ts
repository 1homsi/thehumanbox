import type { Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

export const lastRow = (small: boolean, stage: string, hem: number) =>
  Math.min(hem, small ? 1 : stage === 'adult' ? 3 : 2) - 1
export const mod = (v: number, n: number) => ((v % n) + n) % n

const RUSTM: Tones = ['#c46a32', '#9a4e26', '#6e341c']
const MAIL = '#5a3a2a'
const CROWN = '#d8a03a'
const MOSS: Tones = ['#6a8a3a', '#52702c', '#3c5622']
const FLOWERS = ['#f27aa8', '#f2e04a', '#fafaf2']
const TUNIC = ['#d8c8a0', '#c0b088']
const ASHW: Tones = ['#c8c4bc', '#a8a49c', '#88847c']
const GOGGLE = '#e0a040'
const PATCH = ['#4a6ab0', '#c8943a', '#7a9a4a', '#b04a3a', '#8a6a4a']
const SHAWL: Tones = ['#d03a28', '#a82a1e', '#7a1e16']
const UNDER: Tones = ['#3a2a28', '#2c201e', '#201816']
const EMBER_PIN = '#f2b040'
const THIN: Tones = ['#8a9098', '#70767e', '#585e66']
const RIME = '#eef6fa'

const rustLords: Make = (w) => {
  const hem = w.small ? 1 : 2
  const mail = (x: number, r: number) => (mod(x + r, 2) ? (x < 0 ? RUSTM[0] : RUSTM[1]) : MAIL)
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? CROWN : '#3a2a22'
      if (r === 0) return x === -2 || x === 2 ? RUSTM[0] : RUSTM[1]
      return mail(x, r)
    },
    arm: (_side, r) => (r % 2 ? RUSTM[2] : RUSTM[1]),
    hand: () => '#4a3a30',
    hem,
    skirt: (x, r) => (r === lastRow(w.small, w.stage, hem) ? RUSTM[2] : mail(x, r)),
    leg: (x) => (x < 0 ? '#4a3a30' : '#382a22'),
    shoe: '#2a1e18',
    head: w.small
      ? { kind: 'band', c: CROWN, gem: '#c43a2a' }
      : w.appearance % 3 === 2
        ? { kind: 'helmet', shell: RUSTM, glass: '#2a1e18' }
        : { kind: 'spikes', c: CROWN },
    stick: RUSTM[2],
    wrap: [RUSTM[1], CROWN],
  }
}

const greenReturn: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return MOSS[2]
      if (r === 1) return FLOWERS[mod(x, 3)]
      if (x === -2) return MOSS[0]
      if (x === 2) return MOSS[2]
      return x < 0 ? TUNIC[0] : TUNIC[1]
    },
    arm: (side) => (side < 0 ? MOSS[0] : MOSS[1]),
    hem,
    skirt: (x, r) =>
      r === lastRow(w.small, w.stage, hem) ? MOSS[2] : x === -2 || x === 2 ? MOSS[2] : MOSS[mod(x + r, 2)],
    leg: (x) => (x < 0 ? '#7a5a3a' : '#634a30'),
    shoe: '#4a3622',
    head:
      w.small || w.appearance % 2 ? { kind: 'wreath', c: FLOWERS } : { kind: 'hood', c: [MOSS[0], MOSS[2]] },
    stick: '#6a5030',
    wrap: [MOSS[1], FLOWERS[0]],
  }
}

const ashWind: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return '#6a6660'
      if (mod(x + r, 3) === 0) return ASHW[2]
      return x < 0 ? ASHW[0] : ASHW[1]
    },
    arm: (_side, r) => (r % 2 ? ASHW[2] : ASHW[1]),
    hand: () => ASHW[2],
    hem,
    skirt: (x, r) => (r === lastRow(w.small, w.stage, hem) ? '#6a6660' : mod(x + r, 2) ? ASHW[1] : ASHW[2]),
    leg: (x) => (x < 0 ? ASHW[1] : ASHW[2]),
    shoe: '#5a5650',
    head: w.small ? { kind: 'hood', c: [ASHW[0], ASHW[2]] } : { kind: 'visor', c: GOGGLE },
    stick: '#7a766e',
    wrap: [ASHW[1], GOGGLE],
  }
}

const scavengerBands: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === -2 ? '#c0c4c8' : x === 1 ? '#e0b040' : '#3a2a1e'
    return PATCH[mod(x * 2 + r + w.appearance, 5)]
  },
  arm: (side, r) => PATCH[mod(side + r + 2, 5)],
  hand: () => '#5a4636',
  hem: 0,
  skirt: (x) => (x < 0 ? '#4a4a52' : '#3a3a42'),
  leg: (x, r) => (r === 1 && x < 0 ? PATCH[1] : x < 0 ? '#4a4a52' : '#3a3a42'),
  shoe: '#2e2a26',
  head: w.small
    ? { kind: 'band', c: PATCH[3] }
    : w.appearance % 2
      ? { kind: 'cap', c: [PATCH[2], '#5a7a3a'] }
      : { kind: 'hat', c: [PATCH[4], '#6a4e34'] },
  stick: PATCH[4],
  wrap: [PATCH[0], PATCH[1]],
})

const lastFire: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return UNDER[2]
      if (r === 1 && x === 0) return EMBER_PIN
      if (r === 0 || (r === 1 && x !== 0)) return x < 0 ? SHAWL[0] : x === 0 ? SHAWL[1] : SHAWL[2]
      if (r === 2 && (x === -2 || x === 2)) return SHAWL[2]
      return x < 0 ? UNDER[0] : UNDER[1]
    },
    arm: (side, r) => (r <= 1 ? (side < 0 ? SHAWL[1] : SHAWL[2]) : UNDER[1]),
    hem,
    skirt: (x, r) => (r === lastRow(w.small, w.stage, hem) ? SHAWL[2] : x < 0 ? UNDER[0] : UNDER[1]),
    leg: (x) => (x < 0 ? UNDER[1] : UNDER[2]),
    shoe: '#1a1210',
    head: w.small || w.appearance % 2 === 0 ? { kind: 'hood', c: [SHAWL[0], SHAWL[2]] } : undefined,
    stick: '#3a2a20',
    wrap: [SHAWL[0], UNDER[1]],
  }
}

const heatDeathVigil: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return THIN[2]
    if (r === 0) return x === 0 ? THIN[1] : RIME
    if (r === 1 && (x === -2 || x === 2)) return RIME
    return x < 0 ? THIN[0] : THIN[1]
  },
  arm: (side, r) => (r === 0 ? RIME : side < 0 ? THIN[1] : THIN[2]),
  hand: () => '#c8d8e0',
  hem: 0,
  skirt: (x) => (x < 0 ? THIN[1] : THIN[2]),
  leg: (x) => (x < 0 ? THIN[1] : THIN[2]),
  shoe: '#40464e',
  head: w.small
    ? { kind: 'hood', c: [RIME, THIN[1]] }
    : w.appearance % 2
      ? { kind: 'hood', c: [RIME, THIN[0]] }
      : undefined,
  stick: '#a8b4bc',
  wrap: [THIN[1], RIME],
})

export const OUTFITS: Record<string, Make> = {
  rust_lords: rustLords,
  green_return: greenReturn,
  ash_wind: ashWind,
  scavenger_bands: scavengerBands,
  last_fire: lastFire,
  heat_death_vigil: heatDeathVigil,
}
