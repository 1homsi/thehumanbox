import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const SMOCK: Tones = ['#6a4434', '#563628', '#40281e']
const APRON: Tones = ['#dc4e2c', '#ba3c22', '#8c2c1a']
const APRON_GOLD = '#f2b232'
const SHIELD = '#24242c'
const GLOVE = '#3c2c22'
const DULL: Tones = ['#7c3c36', '#60302c', '#462222']
const EMBERS = ['#c8583a', '#a84a34']
const STRIPE: Pair = ['#eaeef2', '#2a2e3c']
const TICK: Pair = ['#f2c232', '#c23232']
const BEAT = '#7ad8f2'
const NOVA: Tones = ['#fdfcf8', '#eceef2', '#c8ccd6']
const BURST = '#f8b232'
const FLASH = '#ff7a3a'
const QUILT: Tones = ['#9a6a48', '#84583a', '#6a4228']
const STITCH = '#4e3020'
const GUNMETAL: Tones = ['#7c7e84', '#5c5e64', '#3e4046']
const SCORCHED = '#26201e'
const SEAM = '#d0502c'

const lastRow = (small: boolean, stage: string, hem: number) =>
  Math.min(hem, small ? 1 : stage === 'adult' ? 3 : 2) - 1

const starForgers: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return APRON[2]
    if (r === 0) return x === 0 ? APRON_GOLD : SMOCK[x < 0 ? 0 : 1]
    if (x === -2 || x === 2) return SMOCK[x < 0 ? 0 : 2]
    if (x === -1 && r === 1) return APRON_GOLD
    return x < 0 ? APRON[0] : x === 0 ? APRON[1] : APRON[2]
  },
  arm: (side) => (side < 0 ? SMOCK[0] : SMOCK[1]),
  hand: () => GLOVE,
  hem: w.small ? 1 : 2,
  skirt: (x, r) =>
    r === lastRow(w.small, w.stage, 2) ? APRON_GOLD : x < 0 ? APRON[0] : x > 1 ? SMOCK[2] : APRON[1],
  leg: (x) => (x < 0 ? SMOCK[1] : SMOCK[2]),
  shoe: '#2c1e16',
  head: w.small ? { kind: 'band', c: APRON_GOLD, gem: APRON[0] } : { kind: 'visor', c: SHIELD },
  stick: '#8a5a30',
  wrap: [APRON[0], APRON_GOLD],
})

const dyingLight: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return DULL[2]
    if (x === r - 2 || x === r - 1) return DULL[2]
    return x < 0 ? DULL[0] : DULL[1]
  },
  arm: (side, r) => (r === 1 ? DULL[2] : side < 0 ? DULL[1] : DULL[2]),
  hand: (side) => (side > 0 && w.appearance % 2 ? EMBERS[0] : undefined),
  hem: 1,
  skirt: (x) => (x < 0 ? DULL[1] : DULL[2]),
  leg: (x, r) => (r % 2 ? DULL[2] : x < 0 ? DULL[0] : DULL[1]),
  shoe: '#2c1a18',
  head: w.appearance % 2 === 0 || w.small ? { kind: 'hood', c: [DULL[0], DULL[2]] } : undefined,
  stick: '#4e3a30',
  wrap: [DULL[0], EMBERS[1]],
})

const pulsarClock: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return STRIPE[1]
    if (x === -1 && r === 1) return TICK[0]
    if (x === -1 && r === 2) return TICK[1]
    return r % 2 === 0 ? (x === 2 ? '#c4c8ce' : STRIPE[0]) : STRIPE[1]
  },
  arm: (_side, r) => (r % 2 === 0 ? STRIPE[0] : STRIPE[1]),
  hem: 0,
  skirt: (x) => (x < 0 ? STRIPE[0] : STRIPE[1]),
  leg: (x, r) => (r === 0 ? STRIPE[0] : x < 0 ? STRIPE[1] : '#1c1e28'),
  shoe: '#101218',
  head: w.small
    ? { kind: 'band', c: STRIPE[1], gem: TICK[0] }
    : w.appearance % 2 === 0
      ? { kind: 'cap', c: [STRIPE[1], '#1c1e28'] }
      : { kind: 'visor', c: BEAT },
  stick: STRIPE[1],
  wrap: [STRIPE[0], TICK[1]],
})

const supernovaCult: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (waist) return BURST
      if (r === 1 && x === 0) return FLASH
      return x < 0 ? NOVA[0] : x === 0 ? NOVA[1] : NOVA[2]
    },
    arm: (side) => (side < 0 ? NOVA[1] : NOVA[2]),
    hand: (side) => (side < 0 && w.appearance % 3 === 0 ? BURST : undefined),
    hem,
    skirt: (x, r) =>
      r === lastRow(w.small, w.stage, hem) ? (x % 2 ? FLASH : BURST) : x < 0 ? NOVA[0] : NOVA[1],
    leg: (x) => (x < 0 ? NOVA[1] : NOVA[2]),
    shoe: '#d8b070',
    head: w.small ? { kind: 'halo', c: BURST } : { kind: 'spikes', c: w.appearance % 2 ? FLASH : BURST },
    stick: '#e8dcc0',
    wrap: [NOVA[0], FLASH],
  }
}

const brownDwarfHolds: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return STITCH
    if (r % 2 === 1) return x === 0 ? STITCH : QUILT[2]
    return x < 0 ? QUILT[0] : x === 0 ? STITCH : QUILT[1]
  },
  arm: (side, r) => (r % 2 ? STITCH : side < 0 ? QUILT[0] : QUILT[1]),
  hand: () => QUILT[2],
  hem: w.small ? 1 : 2,
  skirt: (x, r) => (r === lastRow(w.small, w.stage, 2) ? STITCH : x < 0 ? QUILT[0] : QUILT[1]),
  leg: (x) => (x < 0 ? '#5a4030' : '#463224'),
  shoe: '#2e2018',
  head:
    w.appearance % 2 === 0 || w.small
      ? { kind: 'hood', c: [QUILT[0], STITCH] }
      : { kind: 'nightcap', c: [QUILT[1], QUILT[2]], tip: '#a8607a' },
  stick: '#6a4a30',
  wrap: [QUILT[0], STITCH],
})

const stellarWar: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return SEAM
    if ((x * 3 + r * 2 + w.appearance) % 5 === 0) return SCORCHED
    if (r === 1) return x === 0 ? SEAM : GUNMETAL[2]
    return x < 0 ? GUNMETAL[0] : GUNMETAL[1]
  },
  arm: (side, r) => (r === 2 ? SCORCHED : side < 0 ? GUNMETAL[0] : GUNMETAL[1]),
  hand: () => GUNMETAL[2],
  hem: 0,
  skirt: (x) => (x < 0 ? GUNMETAL[0] : GUNMETAL[1]),
  leg: (x, r) => (r === 2 ? SCORCHED : x < 0 ? GUNMETAL[1] : GUNMETAL[2]),
  shoe: '#1c1c20',
  head: w.small
    ? { kind: 'hood', c: [GUNMETAL[0], SCORCHED] }
    : { kind: 'crest', shell: [GUNMETAL[0], GUNMETAL[2]], c: SEAM },
  stick: null,
  wrap: [GUNMETAL[1], SEAM],
})

export const OUTFITS: Record<string, Make> = {
  star_forgers: starForgers,
  dying_light: dyingLight,
  pulsar_clock: pulsarClock,
  supernova_cult: supernovaCult,
  brown_dwarf_holds: brownDwarfHolds,
  stellar_war: stellarWar,
}
