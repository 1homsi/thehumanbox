import { mix, tint } from '../colours.ts'
import type { Pair, Tones } from '../colours.ts'
import type { Wearer } from '../figure.ts'
import type { Make } from '../outfits.ts'

const lastOf = (w: Wearer, hem: number) =>
  Math.min(hem, w.stage === 'adult' ? 3 : w.stage === 'child' ? 1 : 2) - 1

const SHIFT: Tones = ['#d4c2ee', '#b8a4dc', '#9682bc']
const COLLAR = '#4e3482'
const LINK = '#7af0ff'

const HOMESPUN: Tones = ['#ddd0ae', '#c2b28a', '#9a8a66']
const WEAVE = '#b0a07a'
const ROPE = '#7a5a3a'
const CLOG = '#5a4028'

const GOWN: Tones = ['#e8d2e0', '#ccb0c4', '#a4889c']
const EYE_BAND = '#5a2a6a'
const DRIP = '#a8e86a'

const PALE_SUIT: Tones = ['#f4f0e4', '#dcd6c4', '#b4ac94']
const HALO = '#8ff0ff'
const IDEA = ['#ffd84a', '#8ff0ff', '#ff8ad8', '#a8ff7a', '#ffa45a', '#c8a8ff'] as const

const WHITE_ROBE: Tones = ['#ffffff', '#e8eaee', '#c4c8d0']
const STONE = '#2a9ae8'
const STONE_SHADE = '#1a62a0'

const PADDED: Tones = ['#727a4e', '#5a6040', '#42462e']
const QUILT_LINE = '#353824'
const FOIL_CAP: Pair = ['#f2f6fa', '#a8b4c0']

const NOTE = '#ffe860'
const NOTE_WHITE = '#fbfbf4'
const PIN = '#d83a3a'

const hiveMind: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x === 0 ? LINK : COLLAR
      if (waist) return SHIFT[2]
      return x < 0 ? SHIFT[0] : x === 2 ? SHIFT[2] : SHIFT[1]
    },
    arm: (side) => (side < 0 ? SHIFT[1] : SHIFT[2]),
    hem,
    skirt: (x, r) => (r === last ? SHIFT[2] : x < 0 ? SHIFT[0] : SHIFT[1]),
    leg: (x) => (x < 0 ? SHIFT[1] : SHIFT[2]),
    shoe: COLLAR,
    wrap: [SHIFT[0], LINK],
  }
}

const theUnplugged: Make = (w) => {
  const hem = w.small ? 1 : w.female ? 3 : 1
  const last = lastOf(w, hem)
  const patch = mix(HOMESPUN[1], w.dye.cloth[2], 0.5)
  return {
    chest: (x, r, waist) => {
      if (waist) return ROPE
      if (r === 0 && x === 0) return w.skin[1]
      if (r === 2 && x === 1) return patch
      if ((x + r) % 3 === 0) return WEAVE
      return x < 0 ? HOMESPUN[0] : HOMESPUN[1]
    },
    arm: (side, r) => (r >= 3 ? (side < 0 ? w.skin[0] : w.skin[1]) : side < 0 ? HOMESPUN[1] : HOMESPUN[2]),
    hem,
    skirt: (x, r) =>
      r === last ? HOMESPUN[2] : (x + r) % 3 === 0 ? WEAVE : x < 0 ? HOMESPUN[0] : HOMESPUN[1],
    leg: (x) => (x < 0 ? '#8a7656' : '#6e5c40'),
    shoe: CLOG,
    head: { kind: 'hood', c: [w.skin[0], w.skin[1]] },
    wrap: [HOMESPUN[0], ROPE],
  }
}

const dreamAddicts: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return GOWN[1]
      if (r === 0 && Math.abs(x) <= 1) return x === 0 ? w.skin[1] : GOWN[2]
      return x < 0 ? GOWN[0] : x === 2 ? GOWN[2] : GOWN[1]
    },
    arm: (side, r) => (side < 0 && r === 2 ? DRIP : r >= 2 ? (side < 0 ? w.skin[0] : w.skin[1]) : GOWN[1]),
    hem,
    skirt: (x, r) => (r === last ? GOWN[2] : x < 0 ? GOWN[0] : x > 0 ? GOWN[2] : GOWN[1]),
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#d8c8d0',
    head: { kind: 'visor', c: EYE_BAND },
    wrap: [GOWN[0], EYE_BAND],
  }
}

const thoughtMarket: Make = (w) => {
  const idea = IDEA[w.appearance]
  const hem = w.female && !w.small ? 2 : 0
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return PALE_SUIT[2]
      if (x === 0) return r === 0 ? '#ffffff' : PALE_SUIT[2]
      if (r === 1 && x === -1) return idea
      return x < 0 ? PALE_SUIT[0] : PALE_SUIT[1]
    },
    arm: (side) => (side < 0 ? PALE_SUIT[1] : PALE_SUIT[2]),
    hem,
    skirt: (x, r) => (r === last ? PALE_SUIT[2] : x < 0 ? PALE_SUIT[0] : PALE_SUIT[1]),
    leg: (x) => (x < 0 ? PALE_SUIT[1] : PALE_SUIT[2]),
    shoe: '#8a8270',
    head: { kind: 'halo', c: w.appearance % 2 ? HALO : idea },
    wrap: [PALE_SUIT[0], HALO],
  }
}

const oneVoice: Make = (w) => {
  const hem = w.small ? 1 : 3
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (r === 0 && x === 0) return STONE
      if (r === 0 && Math.abs(x) === 1) return STONE_SHADE
      if (waist) return WHITE_ROBE[1]
      return x < 0 ? WHITE_ROBE[0] : x === 2 ? WHITE_ROBE[2] : WHITE_ROBE[1]
    },
    arm: (side) => (side < 0 ? WHITE_ROBE[1] : WHITE_ROBE[2]),
    hem,
    skirt: (x, r) =>
      r === last ? WHITE_ROBE[2] : x < 0 ? WHITE_ROBE[0] : x > 0 ? WHITE_ROBE[2] : WHITE_ROBE[1],
    leg: (x) => (x < 0 ? w.skin[0] : w.skin[1]),
    shoe: '#e0e2e6',
    head: w.appearance % 3 === 0 ? { kind: 'hood', c: [WHITE_ROBE[0], WHITE_ROBE[2]] } : undefined,
    wrap: [WHITE_ROBE[0], STONE],
  }
}

const mindWar: Make = (w) => {
  const hem = w.small ? 1 : 2
  const last = lastOf(w, hem)
  return {
    chest: (x, r, waist) => {
      if (waist) return QUILT_LINE
      if (r % 2 === 1) return x === 2 ? PADDED[2] : QUILT_LINE
      return x < 0 ? PADDED[0] : x === 2 ? PADDED[2] : PADDED[1]
    },
    arm: (side, r) => (r % 2 ? QUILT_LINE : side < 0 ? PADDED[1] : PADDED[2]),
    hem,
    skirt: (x, r) => (r === last ? QUILT_LINE : x < 0 ? PADDED[0] : PADDED[1]),
    leg: (x) => (x < 0 ? '#4a4a3e' : '#38382e'),
    shoe: '#24221c',
    head: w.small
      ? { kind: 'hood', c: FOIL_CAP }
      : { kind: 'hat', c: FOIL_CAP, tall: w.appearance % 2 === 1 },
    wrap: [PADDED[1], FOIL_CAP[0]],
  }
}

const forgetting: Make = (w) => {
  const cloth = tint(w.dye.cloth, '#a8a49a', 0.55)
  const hem = w.small ? 1 : w.female ? 3 : 2
  const last = lastOf(w, hem)
  const spot = (x: number, r: number) => (x * 3 + r * 5 + w.appearance) % 7
  return {
    chest: (x, r, waist) => {
      if (waist) return cloth[2]
      const k = spot(x, r)
      if (k === 0) return NOTE
      if (k === 3) return NOTE_WHITE
      if (k === 5 && r > 0) return PIN
      return x < 0 ? cloth[0] : cloth[1]
    },
    arm: (side, r) => (r === 1 ? (side < 0 ? NOTE_WHITE : NOTE) : side < 0 ? cloth[1] : cloth[2]),
    hem,
    skirt: (x, r) =>
      r === last
        ? x === 1
          ? NOTE
          : cloth[2]
        : spot(x, r + 4) === 0
          ? NOTE_WHITE
          : x < 0
            ? cloth[0]
            : cloth[1],
    leg: (x) => (x < 0 ? '#8a847a' : '#6c665c'),
    shoe: '#4a443c',
    head: w.appearance % 3 === 1 ? { kind: 'band', c: NOTE_WHITE, gem: NOTE } : undefined,
    wrap: ['#b0a898', NOTE],
  }
}

export const OUTFITS: Record<string, Make> = {
  hive_mind: hiveMind,
  the_unplugged: theUnplugged,
  dream_addicts: dreamAddicts,
  thought_market: thoughtMarket,
  one_voice: oneVoice,
  mind_war: mindWar,
  forgetting,
}
