import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const RUBBER: Tones = ['#5c6249', '#464b38', '#31352a']
const FILTER: Pair = ['#c2c6b2', '#7a7e6c']
const DRAB: Tones = ['#8d8768', '#716c53', '#555140']
const TAG = '#eeece2'
const TAG_RED = '#b8392f'
const BRIGHT: readonly Tones[] = [
  ['#7fe0d6', '#4fc4b8', '#36968c'],
  ['#f7a6c8', '#ec7aaa', '#bf5584'],
  ['#f6de6a', '#e8c03c', '#b8922a'],
  ['#a8e6a0', '#7ccf72', '#56a24e'],
  ['#f8a88a', '#ee8260', '#bf5c40'],
  ['#c8b4f4', '#a68ae6', '#7c62b8'],
]
const BUBBLE: Tones = ['#eef9fc', '#cdebf3', '#9cc8d6']
const BUBBLE_GLASS: Pair = ['#e2f5fa', '#b4e0ec']
const COVERALL: Tones = ['#f5f5ef', '#dedfd4', '#b2b3a6']
const DOSIMETER = '#f2d23a'
const FLIGHT: Tones = ['#7f95b2', '#617795', '#475a72']
const PEAK: Pair = ['#34405a', '#222a3c']
const WINGS = '#d8b24a'
const GLOW: Tones = ['#46b2e8', '#2b8bc6', '#1e649a']
const LEAD = '#6d7179'
const HALO = '#a6f2ff'
const WOOL = '#e9dec4'
const STRIPES = ['#b43c32', '#2f6a48', '#d8a83a', '#33427a']
const WRAPPED: Pair = ['#d6cbb2', '#a6987c']

const bunkerAge: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === 0 ? FILTER[0] : RUBBER[2]
    if (r === 1 && x === 0) return FILTER[1]
    return x < 0 ? RUBBER[0] : RUBBER[1]
  },
  arm: (side) => (side < 0 ? RUBBER[1] : RUBBER[2]),
  hand: (side) => (side < 0 ? RUBBER[1] : RUBBER[2]),
  hem: 0,
  skirt: (x) => (x < 0 ? RUBBER[0] : RUBBER[1]),
  leg: (x, _r, fromFoot) => (fromFoot <= 2 ? '#26291f' : x < 0 ? RUBBER[1] : RUBBER[2]),
  shoe: '#1f211a',
  head: w.small ? { kind: 'hood', c: [RUBBER[0], RUBBER[1]] } : { kind: 'mask', c: FILTER },
  stick: null,
  wrap: [RUBBER[1], FILTER[0]],
})

const duckAndCover: Make = (w) => {
  const hem = w.small ? 1 : 2
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === -1) return TAG
      if (r === 2 && x === -1) return TAG_RED
      if (waist) return DRAB[2]
      if (x === 0 && r > 0) return DRAB[2]
      return x < 0 ? DRAB[0] : DRAB[1]
    },
    arm: (side) => (side < 0 ? DRAB[1] : DRAB[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? DRAB[2] : x === 0 ? DRAB[2] : x < 0 ? DRAB[0] : DRAB[1]),
    leg: (x) => (x < 0 ? w.dye.legs[0] : w.dye.legs[1]),
    shoe: '#3d3a30',
    head:
      w.appearance % 3 === 0
        ? w.small
          ? { kind: 'hood', c: [DRAB[0], DRAB[1]] }
          : { kind: 'hat', c: [DRAB[1], DRAB[2]] }
        : w.appearance % 3 === 1
          ? { kind: 'band', c: DRAB[2], gem: TAG }
          : undefined,
    wrap: [DRAB[1], TAG],
  }
}

const atomicOptimists: Make = (w) => {
  const pop = BRIGHT[w.appearance]
  const dress = w.female && !w.small
  const hem = dress ? 3 : 0
  return {
    chest: (x, r, waist) => {
      if (waist) return dress ? '#f8f4ea' : pop[2]
      if (r === 0 && Math.abs(x) <= 1) return '#f8f4ea'
      return x < 0 ? pop[0] : pop[1]
    },
    arm: (side, r) => (r <= 1 ? (side < 0 ? pop[1] : pop[2]) : w.skin[side < 0 ? 0 : 1]),
    hem,
    skirt: (x, r) => (r >= 1 && (x + r) % 2 === 0 ? '#f8f4ea' : x < 0 ? pop[0] : x > 0 ? pop[2] : pop[1]),
    leg: (x) => (dress ? w.skin[x < 0 ? 0 : 1] : x < 0 ? '#4a4f66' : '#383c52'),
    shoe: dress ? pop[2] : '#f8f4ea',
    head: w.small
      ? { kind: 'band', c: pop[1] }
      : w.appearance % 2 === 0
        ? { kind: 'dome', shell: BUBBLE, visor: BUBBLE_GLASS }
        : { kind: 'visor', c: BUBBLE_GLASS[1] },
    wrap: ['#4fd0c8', '#f590b8'],
  }
}

const testSite: Make = (w) => ({
  chest: (x, r, waist) => {
    if (r === 1 && x === 1) return DOSIMETER
    if (r === 2 && x === 1) return '#2a2a26'
    if (waist) return COVERALL[2]
    if (x === 0) return COVERALL[2]
    return x < 0 ? COVERALL[0] : COVERALL[1]
  },
  arm: (side) => (side < 0 ? COVERALL[1] : COVERALL[2]),
  hand: (side) => (side < 0 ? '#d8b830' : '#b8982a'),
  hem: 0,
  skirt: (x) => (x < 0 ? COVERALL[0] : COVERALL[1]),
  leg: (x, _r, fromFoot) =>
    fromFoot <= 2 ? (x < 0 ? '#d8b830' : '#b8982a') : x < 0 ? COVERALL[1] : COVERALL[2],
  shoe: '#9c7e22',
  head:
    w.appearance % 2 === 0 || w.small
      ? { kind: 'hood', c: [COVERALL[0], COVERALL[2]] }
      : { kind: 'visor', c: '#3c4a48' },
  stick: null,
  wrap: [COVERALL[0], DOSIMETER],
})

const missileTowns: Make = (w) => ({
  chest: (x, r, waist) => {
    if (waist) return x === 0 ? WINGS : FLIGHT[2]
    if (r === 1 && x === -2) return WINGS
    if (x === 0) return r === 0 ? FLIGHT[0] : '#c9ccd0'
    return x < 0 ? FLIGHT[0] : FLIGHT[1]
  },
  arm: (side, r) => (r === 2 ? '#c23a2e' : side < 0 ? FLIGHT[1] : FLIGHT[2]),
  hand: (side) => (side < 0 ? '#3a3226' : '#2a241c'),
  hem: 0,
  skirt: (x) => (x < 0 ? FLIGHT[0] : FLIGHT[1]),
  leg: (x, r) => (r % 3 === 1 && x < 0 ? FLIGHT[2] : x < 0 ? FLIGHT[1] : FLIGHT[2]),
  shoe: '#2a241c',
  head: w.small ? { kind: 'band', c: PEAK[0], gem: WINGS } : { kind: 'cap', c: PEAK },
  wrap: [FLIGHT[1], WINGS],
})

const glowChurch: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (x === -1 || x === 1) return r === 0 ? '#8a8e96' : LEAD
      if (waist) return GLOW[2]
      return x < 0 ? GLOW[0] : x === 0 ? '#b8f0ff' : GLOW[1]
    },
    arm: (side) => (side < 0 ? GLOW[1] : GLOW[2]),
    hem,
    skirt: (x, r) => (x === -1 || x === 1 ? (r === hem - 1 ? '#4c5058' : LEAD) : x < 0 ? GLOW[0] : GLOW[1]),
    leg: (x) => (x < 0 ? GLOW[1] : GLOW[2]),
    shoe: '#3c4048',
    head:
      w.appearance % 2 === 1 || w.small ? { kind: 'halo', c: HALO } : { kind: 'hood', c: [GLOW[0], GLOW[1]] },
    stick: '#9aa0aa',
    wrap: [GLOW[1], LEAD],
  }
}

const longWinter: Make = (w) => {
  const hem = w.small ? 1 : 2
  const band = STRIPES[w.appearance % STRIPES.length]
  const blanket = (x: number, r: number) =>
    r === 1 ? band : r === 3 ? STRIPES[(w.appearance + 1) % STRIPES.length] : x > 0 ? '#cfc3a8' : WOOL
  return {
    chest: (x, r, waist) => (waist ? '#5a4a3a' : blanket(x, r)),
    arm: (side, r) => (side < 0 ? blanket(-1, r) : '#cfc3a8'),
    hand: () => '#7a6450',
    hem,
    skirt: (x, r) => (r === hem - 1 ? band : x > 0 ? '#cfc3a8' : WOOL),
    leg: (x) => (x < 0 ? '#6a5a48' : '#52463a'),
    shoe: '#3e342a',
    head: w.small ? { kind: 'hood', c: WRAPPED } : { kind: 'mask', c: WRAPPED },
    stick: '#5a4632',
    wrap: [WOOL, '#b43c32'],
  }
}

export const OUTFITS: Record<string, Make> = {
  bunker_age: bunkerAge,
  duck_and_cover: duckAndCover,
  atomic_optimists: atomicOptimists,
  test_site: testSite,
  missile_towns: missileTowns,
  glow_church: glowChurch,
  long_winter: longWinter,
}
