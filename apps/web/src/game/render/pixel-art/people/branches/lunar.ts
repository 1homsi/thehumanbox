import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const DYNASTY: Tones = ['#8e8c88', '#6f6d69', '#53514e']
const CRATER = ['#c9b48a', '#5d5b57', '#e0c860', '#5d5b57', '#c9b48a']
const SASH = '#d8b860'
const CAKED: Tones = ['#b8a888', '#9a8a6a', '#7a6a4e']
const RESPIRATOR: Pair = ['#4a4a44', '#2e2e2a']
const LEISURE: Tones = ['#fbfbf8', '#e8e8e2', '#c8c8c0']
const TINT = '#3fb0c8'
const CORAL = '#f08a7a'
const FAR: Tones = ['#2c3038', '#22252c', '#181a20']
const RADIO = '#e84040'
const AMBER: Tones = ['#f0b030', '#d08a1c', '#a0661a']
const TOOL = '#5c5c5c'
const HABIT: Tones = ['#f6f4ee', '#dedad0', '#b8b4a8']
const UNDERSUIT = '#9aa4b0'
const CORD = '#8a7650'
const TAPED: Tones = ['#9a9890', '#7c7a72', '#5e5c56']
const TAPE = '#d8d8d0'
const HOSE = '#4c6a50'

const regolithDynasty: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return SASH
      if (x === r - 1) return DYNASTY[2]
      return x < 0 ? DYNASTY[0] : DYNASTY[1]
    },
    arm: (side) => (side < 0 ? DYNASTY[1] : DYNASTY[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? SASH : x < 0 ? DYNASTY[0] : x > 0 ? DYNASTY[2] : DYNASTY[1]),
    leg: (x) => (x < 0 ? DYNASTY[1] : DYNASTY[2]),
    shoe: '#3a3836',
    head: { kind: 'wreath', c: CRATER },
    wrap: [DYNASTY[0], SASH],
  }
}

const dustLung: Make = (w) => {
  const caked = (x: number, r: number) =>
    (x * 5 + r * 3 + w.appearance) % 4 === 0 ? CAKED[2] : x < 0 ? CAKED[0] : CAKED[1]
  return {
    chest: (x, r, waist) => {
      if (waist) return '#5a5040'
      if (r === 0 && x === 0) return RESPIRATOR[0]
      if (r === 1 && (x === -1 || x === 0)) return RESPIRATOR[1]
      return caked(x, r)
    },
    arm: (side, r) => caked(side * 2, r),
    hand: () => CAKED[2],
    hem: 0,
    skirt: (x) => (x < 0 ? CAKED[1] : CAKED[2]),
    leg: (x, r) => caked(x, r + 3),
    shoe: '#4e4636',
    head: { kind: 'mask', c: RESPIRATOR },
    stick: '#7a6a4e',
    wrap: [CAKED[0], RESPIRATOR[0]],
  }
}

const earthriseResorts: Make = (w) => {
  const hem = w.female && !w.small && w.appearance % 2 === 1 ? 2 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return CORAL
      if (r === 0 && x === 0) return w.skin[1]
      return x < 0 ? LEISURE[0] : LEISURE[1]
    },
    arm: (side, r) => (r === 0 ? LEISURE[1] : side < 0 ? w.skin[0] : w.skin[1]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? CORAL : x < 0 ? LEISURE[0] : LEISURE[1]),
    leg: (x, _r, fromFoot) =>
      hem || fromFoot <= 1 ? w.skin[x < 0 ? 0 : 1] : x < 0 ? LEISURE[1] : LEISURE[2],
    shoe: TINT,
    head: { kind: 'visor', c: TINT },
    stick: LEISURE[2],
    wrap: [LEISURE[0], TINT],
  }
}

const farSide: Make = () => ({
  chest: (x, r, waist) => {
    if (waist) return FAR[2]
    if (x === 1 && r === 1) return RADIO
    if (x === 0) return FAR[2]
    return x < 0 ? FAR[0] : FAR[1]
  },
  arm: (side) => (side < 0 ? FAR[1] : FAR[2]),
  hand: () => '#3c414c',
  hem: 0,
  skirt: (x) => (x < 0 ? FAR[0] : FAR[1]),
  leg: (x) => (x < 0 ? FAR[1] : FAR[2]),
  shoe: '#0e1014',
  head: { kind: 'band', c: '#5a606c', gem: RADIO },
  stick: '#3c414c',
  wrap: [FAR[0], RADIO],
})

const heliumRush: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === -2 || x === 1 ? '#c8c8c8' : TOOL
    if (x === r - 1 || x === 1 - r) return TOOL
    return x < 0 ? AMBER[0] : AMBER[1]
  },
  arm: (side, r) => (r === 2 ? TOOL : side < 0 ? AMBER[1] : AMBER[2]),
  hand: (side) => (side > 0 ? '#c8c8c8' : '#3a3a3a'),
  hem: 0,
  skirt: (x) => (x < 0 ? AMBER[1] : AMBER[2]),
  leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#3a3a3a' : x < 0 ? AMBER[1] : AMBER[2]),
  shoe: '#2a2a2a',
  head:
    w.appearance % 2 === 0
      ? { kind: 'helmet', shell: AMBER, glass: '#3a3020' }
      : { kind: 'cap', c: [AMBER[0], AMBER[2]] },
  stick: TOOL,
  wrap: [AMBER[0], TOOL],
})

const tranquilOrder: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, _r, waist) => (waist ? CORD : x < 0 ? HABIT[0] : x > 0 ? HABIT[2] : HABIT[1]),
    arm: (side, r) => (r === 0 ? HABIT[1] : side < 0 ? UNDERSUIT : '#7c8694'),
    hand: () => UNDERSUIT,
    hem,
    skirt: (x, r) => (r === hem - 1 && x === 0 ? CORD : x < 0 ? HABIT[0] : x > 0 ? HABIT[2] : HABIT[1]),
    leg: (x) => (x < 0 ? UNDERSUIT : '#7c8694'),
    shoe: '#5c6470',
    head: { kind: 'hood', c: [HABIT[0], HABIT[1]] },
    stick: CORD,
    wrap: [HABIT[0], UNDERSUIT],
  }
}

const airlessPoor: Make = (w) => {
  const tapeAt = (x: number, r: number) => (x + r + w.appearance) % 3 === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return HOSE
      if (tapeAt(x, r)) return TAPE
      return x < 0 ? TAPED[0] : TAPED[1]
    },
    arm: (side, r) => (side > 0 ? (r % 2 ? HOSE : '#3a5240') : r === 1 ? TAPE : TAPED[1]),
    hem: 0,
    skirt: (x) => (x < 0 ? TAPED[1] : TAPED[2]),
    leg: (x, r) => (tapeAt(x, r + 1) ? TAPE : x < 0 ? TAPED[1] : TAPED[2]),
    shoe: '#44423c',
    head: w.appearance % 3 === 1 ? undefined : { kind: 'hood', c: [TAPED[1], TAPE] },
    stick: HOSE,
    wrap: [TAPED[1], TAPE],
  }
}

export const OUTFITS: Record<string, Make> = {
  regolith_dynasty: regolithDynasty,
  dust_lung: dustLung,
  earthrise_resorts: earthriseResorts,
  far_side: farSide,
  helium_rush: heliumRush,
  tranquil_order: tranquilOrder,
  airless_poor: airlessPoor,
}
