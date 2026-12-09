import type { Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'
import { lastRow, mod } from './entropic.ts'

const GOWN: Tones = ['#2a2230', '#1e1824', '#141018']
const LACE = '#5a4a62'
const ANTLER = '#d8c8a8'
const EYE = '#c83a3a'
const PJ: Tones = ['#34449a', '#283882', '#1c2a66']
const STAR = '#f2d84a'
const SLIPPER = '#f2a8c8'
const BLANKET: Tones = ['#a8c08a', '#8aa46e', '#6e8656']
const CHECK = '#e8c8c8'
const NIGHTSHIRT = '#e8e4d0'
const COAT: Tones = ['#6a2e7a', '#542464', '#3e1a4a']
const POCKET = '#e0a83a'
const LINING = '#2a8a8a'
const ROBE: Tones = ['#c0d8f0', '#a0c0e0', '#80a4c8']
const SILVER = '#f4f4f8'
const CRESCENT = '#e8d890'
const SHIRT = ['#d8d4c8', '#bcb8ac']
const TROUSER = ['#4a4a52', '#3a3a42']
const JACKET = ['#6a6458', '#565046']

const nightmareCourt: Make = (w) => {
  const hem = w.small ? 2 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return GOWN[2]
      if (r === 1 && x === 0) return EYE
      if (r === 0 && x >= -1 && x <= 1) return LACE
      return x < 0 ? GOWN[0] : GOWN[1]
    },
    arm: (side) => (side < 0 ? GOWN[0] : GOWN[1]),
    hem,
    skirt: (x, r) =>
      r === lastRow(w.small, w.stage, hem) ? (mod(x, 2) ? LACE : GOWN[2]) : x < 0 ? GOWN[0] : GOWN[1],
    leg: () => GOWN[2],
    shoe: '#0e0a10',
    head: w.small ? { kind: 'band', c: ANTLER, gem: EYE } : { kind: 'spikes', c: ANTLER },
    stick: '#3a2e40',
    wrap: [GOWN[1], EYE],
  }
}

const lucidOnes: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return PJ[2]
    if (mod(r, 2) === 1 && x === (mod(r, 4) === 1 ? -1 : 1) * (w.appearance % 2 ? -1 : 1)) return STAR
    return x < 0 ? PJ[0] : PJ[1]
  },
  arm: (side) => (side < 0 ? PJ[0] : PJ[1]),
  hem: 0,
  skirt: (x) => (x < 0 ? PJ[1] : PJ[2]),
  leg: (x, r) => (mod(x + r, 4) === 0 ? STAR : x < 0 ? PJ[1] : PJ[2]),
  shoe: SLIPPER,
  head: w.small || w.appearance % 2 === 0 ? { kind: 'nightcap', c: [PJ[0], PJ[2]], tip: STAR } : undefined,
  stick: '#c8a8e0',
  wrap: [PJ[0], STAR],
})

const sleepSickness: Make = (w) => {
  const hem = w.small ? 2 : 3
  const quilt = (x: number, r: number) => (mod(x + r, 2) ? BLANKET[x < 0 ? 0 : 1] : CHECK)
  return {
    chest: (x, r, waist) => {
      if (waist) return BLANKET[2]
      if (x === 0 && r >= 1) return NIGHTSHIRT
      return quilt(x, r)
    },
    arm: (_side, r) => (mod(r, 2) ? BLANKET[1] : BLANKET[2]),
    hem,
    skirt: (x, r) => (r === lastRow(w.small, w.stage, hem) ? BLANKET[2] : quilt(x, r)),
    leg: () => '#d8d0b8',
    shoe: '#c8b89a',
    head: w.small || w.appearance % 3 !== 1 ? { kind: 'hood', c: [BLANKET[0], BLANKET[2]] } : undefined,
    stick: '#9a8a6a',
    wrap: [BLANKET[0], CHECK],
  }
}

const dreamMerchants: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (waist) return '#2a1a30'
      if ((r === 1 || r === 3) && (x === -2 || x === 1)) return POCKET
      if (x === 0) return LINING
      return x < 0 ? COAT[0] : COAT[1]
    },
    arm: (side, r) => (r === 1 ? POCKET : side < 0 ? COAT[1] : COAT[2]),
    hem,
    skirt: (x, r) => {
      if (r === 0 && (x === -2 || x === 2)) return POCKET
      if (r === lastRow(w.small, w.stage, hem)) return COAT[2]
      return x === 0 ? LINING : x < 0 ? COAT[0] : COAT[1]
    },
    leg: (x) => (x < 0 ? '#3a3040' : '#2c2432'),
    shoe: '#5a3a22',
    head: w.small
      ? { kind: 'band', c: POCKET, gem: LINING }
      : { kind: 'hat', c: [COAT[0], COAT[2]], tall: true, plume: LINING },
    stick: '#7a5a3a',
    wrap: [COAT[0], POCKET],
  }
}

const moonChurch: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return SILVER
      if (r === 1 && x === -1) return CRESCENT
      return x < 0 ? ROBE[0] : x === 0 ? ROBE[1] : ROBE[2]
    },
    arm: (side) => (side < 0 ? ROBE[1] : ROBE[2]),
    hem,
    skirt: (x, r) => (r === lastRow(w.small, w.stage, hem) ? SILVER : x < 0 ? ROBE[0] : ROBE[1]),
    leg: () => ROBE[2],
    shoe: '#8a9ab0',
    head: { kind: 'hood', c: [ROBE[0], CRESCENT] },
    stick: SILVER,
    wrap: [ROBE[1], SILVER],
  }
}

const theWaking: Make = (w) => {
  const coat = w.appearance % 2 === 1
  return {
    chest: (x, r, waist) => {
      if (waist) return '#2a2a2a'
      if (x === 0 && r > 0) return SHIRT[0]
      if (coat && x !== 0) return x < 0 ? JACKET[0] : JACKET[1]
      return x < 0 ? SHIRT[0] : SHIRT[1]
    },
    arm: (side) => (coat ? (side < 0 ? JACKET[0] : JACKET[1]) : side < 0 ? SHIRT[0] : SHIRT[1]),
    hem: w.female && !w.small ? 2 : 0,
    skirt: (x) => (x < 0 ? TROUSER[0] : TROUSER[1]),
    leg: (x) => (x < 0 ? TROUSER[0] : TROUSER[1]),
    shoe: '#22201e',
    head: !w.small && w.appearance % 3 === 0 ? { kind: 'cap', c: ['#5a5448', '#46403a'] } : undefined,
    stick: '#5a4a3a',
    wrap: [SHIRT[1], TROUSER[0]],
  }
}

export const OUTFITS: Record<string, Make> = {
  nightmare_court: nightmareCourt,
  lucid_ones: lucidOnes,
  sleep_sickness: sleepSickness,
  dream_merchants: dreamMerchants,
  moon_church: moonChurch,
  the_waking: theWaking,
}
