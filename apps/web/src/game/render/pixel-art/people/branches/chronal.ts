import type { Pair, Tones } from '../colours.ts'
import type { Make } from '../outfits.ts'

const UNIFORM: Tones = ['#9aa0a6', '#7c838a', '#5c6268']
const CHAIN = '#e3bf4e'
const WATCH = '#f4ecc8'
const WORN: Tones = ['#8a7f6e', '#6f6555', '#544c40']
const TALLY: Pair = ['#ece6d6', '#3a3530']
const AMBER: Tones = ['#f7c35a', '#e8a23a', '#c97f22']
const SUNLIT = '#ffe08a'
const GOWN_HEM = '#fff0b8'
const COAT: Tones = ['#5a3a6a', '#462c54', '#32203e']
const POCKET: Pair = ['#f0d070', '#dcdcd2']
const NEW: Pair = ['#7fd0c8', '#5fb0a8']
const ROT: Pair = ['#7a6a50', '#5a4c38']
const ROBE: Tones = ['#2a2630', '#1e1b24', '#141218']
const DIAL = '#e8e4d8'
const STOPPED = '#c83a3a'

const wrap = (n: number, m: number) => ((n % m) + m) % m

const clockworkOrder: Make = (w) => {
  const side = w.appearance % 2 ? 1 : -1
  return {
    chest: (x, r, waist) => {
      if (x === side && r === w.rows - 2) return WATCH
      if (x === -side && r === 1) return CHAIN
      if (x === 0 && r === 2) return CHAIN
      if (waist) return UNIFORM[2]
      if (x === 0 && r % 2 === 1) return '#e8c25a'
      return r === 0 ? UNIFORM[0] : x < 0 ? UNIFORM[0] : UNIFORM[1]
    },
    arm: (s, r) => (r === 2 ? UNIFORM[2] : s < 0 ? UNIFORM[1] : UNIFORM[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? UNIFORM[1] : UNIFORM[2]),
    leg: (x, _r, fromFoot) => (fromFoot === 1 ? '#3c4046' : x < 0 ? UNIFORM[1] : UNIFORM[2]),
    shoe: '#24272b',
    head:
      w.appearance % 3 === 2
        ? { kind: 'band', c: UNIFORM[2], gem: CHAIN }
        : { kind: 'cap', c: [UNIFORM[1], w.appearance % 3 ? '#4a5056' : UNIFORM[2]] },
    stick: '#5c6268',
    wrap: [UNIFORM[1], CHAIN],
  }
}

const loopPrisoners: Make = (w) => {
  const hole = (x: number, r: number) => wrap(x * 3 + r * 5 + w.appearance, 7) === 0
  return {
    chest: (x, r, waist) => {
      if (r === 0) return wrap(x + w.appearance, 2) ? TALLY[1] : TALLY[0]
      if (r === 1 && x === -1) return TALLY[0]
      if (hole(x, r)) return w.skin[1]
      if (waist) return WORN[2]
      return x < 0 ? WORN[0] : WORN[1]
    },
    arm: (s, r) => (r === 2 && s > 0 ? w.skin[1] : s < 0 ? WORN[1] : WORN[2]),
    hem: 0,
    skirt: (x) => (x < 0 ? WORN[1] : WORN[2]),
    leg: (x, r) => (hole(x, r + 3) ? w.skin[2] : x < 0 ? WORN[1] : WORN[2]),
    shoe: '#3a332a',
    head: w.appearance % 2 ? { kind: 'band', c: TALLY[0], gem: TALLY[1] } : undefined,
    stick: '#7a6a52',
    wrap: [WORN[0], TALLY[0]],
  }
}

const goldenHour: Make = (w) => {
  const hem = w.small ? 1 : 3
  return {
    chest: (x, r, waist) => {
      if (r === 0) return x < 1 ? SUNLIT : AMBER[0]
      if (waist) return AMBER[2]
      return x < 0 ? AMBER[0] : x === 0 ? AMBER[1] : AMBER[2]
    },
    arm: (s, r) => (r === 1 ? SUNLIT : s < 0 ? AMBER[1] : AMBER[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? GOWN_HEM : x < 0 ? AMBER[0] : x > 0 ? AMBER[2] : AMBER[1]),
    leg: (x) => (x < 0 ? AMBER[1] : AMBER[2]),
    shoe: '#a8661a',
    head:
      w.appearance % 2
        ? { kind: 'halo', c: '#fff0a8' }
        : { kind: 'wreath', c: [SUNLIT, AMBER[1], '#f08a3c', AMBER[0]].slice(w.appearance % 3) },
    stick: '#c9933a',
    wrap: [AMBER[0], GOWN_HEM],
  }
}

const timeThieves: Make = (w) => {
  const hem = w.small ? 1 : 2
  const watch = (x: number, r: number) => wrap(x + r * 2 + w.appearance, 3) === 0
  return {
    chest: (x, r, waist) => {
      if (waist) return x === 0 ? POCKET[0] : COAT[2]
      if (watch(x, r)) return POCKET[wrap(r + x, 2)]
      return x < 0 ? COAT[0] : COAT[1]
    },
    arm: (s, r) => (watch(s, r + 1) ? POCKET[1] : s < 0 ? COAT[1] : COAT[2]),
    hand: () => '#2a1e32',
    hem,
    skirt: (x, r) => (watch(x, r + 4) ? POCKET[0] : x < 0 ? COAT[0] : COAT[2]),
    leg: (x) => (x < 0 ? '#3a3440' : '#2c2832'),
    shoe: '#1e1a22',
    head: w.small
      ? { kind: 'band', c: COAT[1], gem: POCKET[0] }
      : { kind: 'hat', c: ['#3a2a44', '#2a1e32'], tall: true, plume: POCKET[w.appearance % 2] },
    stick: '#d8b84a',
    wrap: [COAT[0], POCKET[0]],
  }
}

const paradoxRuins: Make = (w) => {
  const rot = (x: number, r: number) => wrap(x * 5 + r * 3 + w.appearance, 6) === 0
  return {
    chest: (x, r, waist) => {
      if (x < 0) return waist ? NEW[1] : r === 0 ? '#a8ece4' : NEW[0]
      if (x === 0) return r % 2 ? NEW[1] : ROT[0]
      if (rot(x, r)) return w.skin[2]
      return waist ? '#43392a' : ROT[x === 1 ? 0 : 1]
    },
    arm: (s, r) => (s < 0 ? NEW[0] : r === 1 ? w.skin[2] : ROT[1]),
    hem: 0,
    skirt: (x) => (x < 0 ? NEW[0] : ROT[1]),
    leg: (x, r) => (x < 0 ? NEW[1] : rot(x, r + 2) ? w.skin[2] : ROT[1]),
    shoe: '#3a3226',
    head: w.appearance % 2 ? { kind: 'band', c: NEW[0], gem: ROT[1] } : undefined,
    stick: '#6a5a40',
    wrap: [NEW[0], ROT[0]],
  }
}

const lastMinute: Make = (w) => {
  const hem = w.small ? 1 : 3
  const dx = (w.appearance % 3) - 1
  return {
    chest: (x, r, waist) => {
      if (r === 1 && x === dx) return DIAL
      if (r === 0 && x === dx) return STOPPED
      if (waist) return ROBE[2]
      return x < 0 ? ROBE[0] : ROBE[1]
    },
    arm: (s) => (s < 0 ? ROBE[1] : ROBE[2]),
    hem,
    skirt: (x, r) => (r === hem - 1 ? ROBE[2] : x < 0 ? ROBE[0] : ROBE[1]),
    leg: () => ROBE[2],
    shoe: '#0c0b0e',
    head: w.appearance % 2 ? { kind: 'hood', c: [ROBE[0], ROBE[2]] } : { kind: 'dot', c: STOPPED },
    stick: '#3a3440',
    wrap: [ROBE[1], DIAL],
  }
}

export const OUTFITS: Record<string, Make> = {
  clockwork_order: clockworkOrder,
  loop_prisoners: loopPrisoners,
  golden_hour: goldenHour,
  time_thieves: timeThieves,
  paradox_ruins: paradoxRuins,
  last_minute: lastMinute,
}
