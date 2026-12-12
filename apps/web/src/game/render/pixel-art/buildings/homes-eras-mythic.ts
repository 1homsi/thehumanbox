import { Art, C, ROOF, WALL, finish, isLit } from './kit.ts'
import type { Look, Ramp } from './kit.ts'
import type { EraHomes } from './home-by-era.ts'
import { accent, roofOf, wallW } from './homes.ts'
import { cone } from './shapes.ts'

interface Stage {
  a: Art
  g: number
  cx: number
  w: number
  lit: boolean
  tone: number
  shade: number
  v: number
  size: number
}

const SIZE: Record<string, number> = { Hut: 0, House: 1, TownHouse: 2, Manor: 3, Apartment: 4, Skyscraper: 5 }

function stage(look: Look): Stage {
  const a = new Art(look.fw * 8 + 16, look.fh * 8 + 26)
  const [tone, shade] = accent(look)
  return {
    a,
    g: a.h - 1,
    cx: (a.w >> 1) - 1,
    w: wallW(look),
    lit: isLit(look),
    tone,
    shade,
    v: look.variant,
    size: SIZE[look.kind] ?? 1,
  }
}

const curve = (h: number, f: (t: number) => number): number[] =>
  Array.from({ length: h }, (_, j) => Math.max(1, Math.round(f((j + 0.5) / h))))

function lathe(a: Art, cx: number, y: number, halves: readonly number[], ramp: Ramp) {
  halves.forEach((half, j) => {
    for (let i = -half + 1; i <= half; i++) {
      const t = (i + half - 0.5) / (half * 2)
      a.set(cx + i, y + j, t < 0.2 ? ramp[0] : t < 0.62 ? ramp[1] : t < 0.86 ? ramp[2] : ramp[3])
    }
  })
}

function disc(a: Art, cx: number, cy: number, r: number, ramp: readonly number[]) {
  for (let dy = -r + 1; dy <= r; dy++)
    for (let dx = -r + 1; dx <= r; dx++) {
      const fx = dx - 0.5
      const fy = dy - 0.5
      if (fx * fx + fy * fy > r * r) continue
      const s = fx + fy
      a.set(cx + dx, cy + dy, s > r * 0.7 ? ramp[2] : s < -r * 0.7 ? ramp[0] : ramp[1])
    }
}

function box(a: Art, x: number, y: number, w: number, h: number, ramp: Ramp) {
  a.rect(x, y, w, h, ramp[1])
  a.vline(x, y, h, ramp[0])
  a.rect(x + w - Math.max(1, Math.round(w * 0.25)), y, Math.max(1, Math.round(w * 0.25)), h, ramp[2])
  a.hline(x, y + h - 1, w, ramp[3])
}

const VOID: Ramp = [C.grey4, C.grey2, C.grey1, C.grey0]

const seedCurve = (h: number, r: number) =>
  curve(h, (t) => (t < 0.55 ? r * Math.pow(t / 0.55, 0.7) : r * (1 - 0.5 * ((t - 0.55) / 0.45) ** 2)))

function voidSeed(s: Stage, cx: number, r: number, h: number) {
  const { a, g } = s
  const glow = s.lit ? C.grey9 : C.blue4
  const top = g - h - 1
  const halves = seedCurve(h, r)
  lathe(a, cx, top, halves, VOID)
  a.hline(cx - r + 2, g - 1, r * 2 - 2, C.grey3)
  const by = top + Math.round(h * 0.55)
  a.hline(cx - r + 1, by, r * 2, s.tone).hline(cx + r - 2, by, 3, s.shade)
  for (let i = -r + 3; i < r - 1; i += 3) a.set(cx + i, by - 2, glow)
  a.rect(cx, g - 5, 2, 4, s.lit ? C.blue5 : C.blue2).hline(cx, g - 5, 2, glow)
  a.vline(cx, top - 3, 3, C.grey3).set(cx, top - 4, glow)
}

function voidLantern(s: Stage, cx: number, w: number, h: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const pane = s.lit ? C.blue4 : C.blue1
  const core = s.lit ? C.grey9 : C.blue4
  a.hline(cx - 1, top, 4, C.grey3)
    .set(cx - 1, top + 1, C.grey3)
    .set(cx + 2, top + 1, C.grey3)
  a.hline(x + 3, top + 2, w - 6, C.grey4)
  a.hline(x + 1, top + 3, w - 2, C.grey2).hline(x + w - 4, top + 3, 3, C.grey1)
  a.hline(x, top + 4, w, C.grey2).hline(x + w - 3, top + 4, 3, C.grey1)
  a.rect(x + 1, top + 5, w - 2, h - 10, pane)
  a.rect(cx - 1, top + 7, 4, h - 13, s.lit ? C.blue5 : C.blue2)
  a.rect(cx, top + 8, 2, h - 14, core)
  for (let i = x + 1; i < x + w - 1; i += Math.max(4, (w - 3) >> 1)) a.vline(i, top + 5, h - 10, C.grey1)
  a.vline(x + w - 2, top + 5, h - 10, C.grey0)
  a.hline(x, g - 5, w, s.tone).hline(x + w - 3, g - 5, 3, s.shade)
  a.rect(x, g - 4, w, 2, C.grey2)
    .hline(x + w - 3, g - 4, 3, C.grey1)
    .hline(x, g - 3, w, C.grey1)
  a.rect(x + 1, g - 2, 3, 2, C.grey3).rect(x + w - 4, g - 2, 3, 2, C.grey2)
}

function voidSpindle(s: Stage, cx: number, r: number, h: number, rings: number) {
  const { a, g } = s
  const glow = s.lit ? C.grey9 : C.blue4
  const top = g - h - 1
  const halves = curve(h, (t) =>
    t < 0.3 ? r * Math.pow(t / 0.3, 0.75) : r * (1 - 0.45 * Math.pow((t - 0.3) / 0.7, 1.6)),
  )
  lathe(a, cx, top, halves, VOID)
  a.hline(cx - r + 1, g - 1, r * 2, C.grey3)
  for (let k = 0; k < rings; k++) {
    const j = Math.round(h * (0.3 + (0.5 * k) / Math.max(1, rings - 1)))
    const half = halves[j]
    a.hline(cx - half - 1, top + j, half * 2 + 4, s.tone).hline(cx + half, top + j, 3, s.shade)
    a.hline(cx - half + 1, top + j + 1, half * 2, C.grey0)
  }
  for (let j = Math.round(h * 0.2) + (s.v % 3); j < h - 8; j += 5) {
    if (a.get(cx - 1, top + j) !== VOID[1] || a.get(cx - 1, top + j + 1) !== VOID[1]) continue
    a.set(cx - 2, top + j, glow).set(cx + 1, top + j, s.lit ? C.blue5 : C.blue3)
  }
  a.rect(cx, g - 5, 2, 4, s.lit ? C.blue5 : C.blue2).hline(cx, g - 5, 2, glow)
  a.vline(cx, top - 4, 4, C.grey3).set(cx, top - 5, glow)
}

function voidborn(look: Look): Art {
  const s = stage(look)
  const { cx, g, a } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) voidLantern(s, cx, 10, 15)
    else voidSeed(s, cx, 6, 14)
  } else if (s.size === 1) {
    if (odd) voidLantern(s, cx, 14, 21)
    else voidSeed(s, cx, 9, 21)
  } else if (s.size === 2) {
    if (odd) {
      voidSeed(s, cx - 5, 5, 14)
      voidSpindle(s, cx + 5, 6, 38, 2)
    } else voidSpindle(s, cx, 7, 42, 2)
  } else if (s.size === 3) {
    a.hline(cx - 14, g - 6, 30, C.grey3)
    voidSeed(s, cx - 17, 6, 16)
    voidSeed(s, cx + 17, 6, 16)
    if (odd) voidSeed(s, cx, 12, 30)
    else voidLantern(s, cx, 20, 32)
  } else if (s.size === 4) {
    a.hline(cx - 12, g - 12, 26, C.grey3).hline(cx - 12, g - 11, 26, C.grey1)
    voidSpindle(s, cx - 15, 5, 30, 1)
    voidSpindle(s, cx + 15, 5, 30, 1)
    voidSpindle(s, cx, 9, 54, 3)
  } else {
    voidSpindle(s, cx, 9 + (odd ? -1 : 0), 46, odd ? 2 : 3)
    if (odd) voidSeed(s, cx + 14, 5, 13)
  }
  return finish(a)
}

const BRASS: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const CASE: Ramp = [C.tan2, C.tan1, C.tan0, C.gold0]
const GLASS: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]

function dial(s: Stage, cx: number, cy: number, r: number) {
  const { a } = s
  disc(a, cx, cy, r, [C.gold5, C.gold4, C.gold2])
  const face = s.lit ? C.gold5 : C.grey9
  disc(a, cx, cy, r - 1, [face, face, s.lit ? C.gold4 : C.grey8])
  const hand = s.v % 4
  const long = Math.max(1, r - 2)
  const short = Math.max(1, r - 3)
  if (hand === 0 || hand === 3) a.vline(cx, cy - long + 1, long, C.gold0)
  else a.vline(cx, cy + 1, long, C.gold0)
  if (hand < 2) a.hline(cx + 1, cy + 1, short, C.red2)
  else a.hline(cx - short, cy + 1, short, C.red2)
}

function pendulum(s: Stage, cx: number, y: number, h: number) {
  const { a } = s
  a.rect(cx - 1, y, 4, h, C.gold0)
  const swing = (s.v % 3) - 1
  a.vline(cx + (swing > 0 ? 1 : 0), y, h - 3, C.gold3)
  a.rect(cx + swing, y + h - 3, 2, 2, s.lit ? C.gold5 : C.gold4)
}

function clockHouse(s: Stage, cx: number, w: number, bh: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const r = Math.min(7, (w >> 1) - 1)
  box(a, x, g - bh, w, bh, CASE)
  a.hline(x - 1, g - bh, w + 2, C.gold4).hline(x - 1, g - bh + 1, w + 2, C.gold2)
  a.hline(x - 1, g - 2, w + 2, s.tone).hline(x - 1, g - 1, w + 2, s.shade)
  disc(a, cx, g - bh - 1, r + 1, [C.tan2, C.tan1, C.tan0])
  dial(s, cx, g - bh - 1, r)
  pendulum(s, cx, g - bh + r + 2, bh - r - 4)
  if (w >= 20) {
    const win = s.lit ? C.gold5 : C.blue4
    a.rect(x + 2, g - 8, 3, 4, win).rect(x + w - 5, g - 8, 3, 4, s.lit ? C.gold4 : C.blue2)
    a.hline(x + 2, g - 9, 3, C.gold3).hline(x + w - 5, g - 9, 3, C.gold3)
  }
}

function hourglass(s: Stage, cx: number, w: number, h: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const r = (w >> 1) - 2
  const gh = h - 9
  const halves = curve(gh, (t) => 1 + (r - 1) * Math.pow(Math.abs(2 * t - 1), 0.8))
  lathe(a, cx, top + 3, halves, GLASS)
  const sand = s.lit ? C.gold5 : C.gold4
  for (let j = 0; j < gh; j++) {
    const upper = j < gh / 2
    const full = upper ? j > gh * 0.22 : j > gh * 0.72
    if (!full) continue
    for (let i = -halves[j] + 2; i <= halves[j] - 1; i++)
      a.set(cx + i, top + 3 + j, i > halves[j] * 0.4 ? C.gold3 : sand)
  }
  a.vline(cx, top + 3 + (gh >> 1), Math.round(gh * 0.22), sand)
  a.vline(x, top + 3, gh, C.gold4).vline(x + w - 1, top + 3, gh, C.gold2)
  a.rect(x - 1, top, w + 2, 3, C.gold4)
    .hline(x - 1, top, w + 2, C.gold5)
    .hline(x - 1, top + 2, w + 2, C.gold2)
  a.hline(x + w - 2, top + 1, 3, C.gold3)
  box(a, x - 1, g - 6, w + 2, 6, CASE)
  a.hline(x - 1, g - 6, w + 2, C.gold4).hline(x - 1, g - 1, w + 2, s.tone)
  a.rect(cx, g - 4, 2, 4, C.gold0)
  a.rect(x + 1, g - 4, 2, 2, s.lit ? C.gold5 : C.blue4)
}

function clockTower(s: Stage, cx: number, tw: number, h: number) {
  const { a, g } = s
  const x = cx - (tw >> 1) + 1
  const r = (tw >> 1) - 1
  const head = tw + 4
  const top = g - h
  const capH = Math.min(7, (head >> 1) - 1)
  const hy = top + capH + 1
  box(a, x, hy + head, tw, g - hy - head, CASE)
  a.vline(x, hy + head, g - hy - head, C.gold4).vline(x + tw - 1, hy + head, g - hy - head, C.gold2)
  pendulum(s, cx, hy + head + 2, g - hy - head - 10)
  const win = s.lit ? C.gold5 : C.blue4
  for (let y = hy + head + 4; y < g - 12; y += 7) {
    a.rect(x + 2, y, 2, 3, win).rect(x + tw - 4, y, 2, 3, s.lit ? C.gold4 : C.blue2)
  }
  box(a, x - 2, g - 6, tw + 4, 6, CASE)
  a.hline(x - 2, g - 6, tw + 4, C.gold4).hline(x - 2, g - 1, tw + 4, s.tone)
  a.rect(cx, g - 4, 2, 4, C.gold0).hline(cx, g - 5, 2, C.gold3)
  box(a, x - 2, hy, head, head, CASE)
  a.hline(x - 3, hy + head - 1, head + 2, C.gold2).hline(x - 3, hy, head + 2, C.gold4)
  dial(s, cx, hy + (head >> 1) - 1, r + 1)
  for (let j = 0; j < capH; j++) {
    const half = Math.round(((head >> 1) * (j + 1)) / capH)
    a.hline(cx - half + 1, top + 1 + j, half, s.tone).hline(cx + 1, top + 1 + j, half, s.shade)
  }
  a.vline(cx, top - 2, 3, C.gold4)
}

function chronal(look: Look): Art {
  const s = stage(look)
  const { cx, a, g } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) hourglass(s, cx, 10, 17)
    else clockHouse(s, cx, 12, 10)
  } else if (s.size === 1) {
    if (odd) hourglass(s, cx, 14, 25)
    else clockHouse(s, cx, 20, 14)
  } else if (s.size === 2) {
    if (odd) {
      hourglass(s, cx, 18, 42)
    } else clockTower(s, cx, 12, 44)
  } else if (s.size === 3) {
    hourglass(s, cx - 18, 10, 22)
    hourglass(s, cx + 18, 10, 22)
    clockHouse(s, cx, 28, 18)
    a.rect(cx - 12, g - 8, 3, 4, s.lit ? C.gold5 : C.blue4).rect(
      cx + 11,
      g - 8,
      3,
      4,
      s.lit ? C.gold4 : C.blue2,
    )
  } else if (s.size === 4) {
    clockHouse(s, cx - 15, 14, 16)
    clockHouse(s, cx + 15, 14, 16)
    clockTower(s, cx, 14, 56)
  } else {
    if (odd) hourglass(s, cx + 14, 10, 20)
    clockTower(s, cx - (odd ? 4 : 0), 14, 50)
  }
  return finish(a)
}

const COVERS: readonly (readonly [number, number, number])[] = [
  [C.red4, C.red3, C.red2],
  [C.blue3, C.blue2, C.blue1],
  [C.green3, C.green2, C.green1],
  [C.plum3, C.plum2, C.plum1],
  [C.gold4, C.gold3, C.gold2],
]

function book(s: Stage, x: number, y: number, w: number, h: number, k: number, flip: boolean) {
  const { a } = s
  const cover = k < 0 ? ([s.tone, s.shade, s.shade] as const) : COVERS[k % COVERS.length]
  a.rect(x, y, w, h, C.tan5)
  a.hline(x, y + (h >> 1), w, C.tan4)
  a.hline(x, y, w, cover[0]).hline(x, y + h - 1, w, cover[2])
  const sx = flip ? x + w - 3 : x
  a.rect(sx, y, 3, h, cover[1]).vline(flip ? sx + 2 : sx, y + 1, h - 2, flip ? cover[2] : cover[0])
  a.hline(sx, y + 1, 3, C.gold4)
  if (h > 5) a.hline(sx, y + h - 2, 3, C.gold4)
  a.vline(flip ? x : x + w - 1, y + 1, h - 2, 0)
}

function scroll(s: Stage, x: number, y: number, w: number) {
  const { a } = s
  a.rect(x + 1, y, w - 2, 3, C.tan5).hline(x + 1, y + 2, w - 2, C.tan3)
  a.dots(x + 3, y + 1, w - 6, 2, C.blue2)
  a.rect(x, y, 1, 3, C.gold3).rect(x + w - 1, y, 1, 3, C.gold2)
}

function bookStack(s: Stage, cx: number, w: number, n: number, bh: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const win = s.lit ? C.gold5 : C.blue4
  for (let k = 0; k < n; k++) {
    const y = g - (k + 1) * bh
    const off = k === 0 ? 0 : ((k + s.v) % 3) - 1
    const flip = (k + s.v) % 2 === 1
    book(s, x + off, y, w, bh, k === 1 ? -1 : k + s.v, flip)
    if (k > 0 && bh >= 5 && w >= 12) {
      const wx = x + off + (flip ? 3 : w - 6)
      a.rect(wx, y + 2, 2, 2, win)
      if (w >= 20) a.rect(wx + (flip ? 5 : -5), y + 2, 2, 2, s.lit ? C.gold4 : C.blue2)
    }
  }
  a.rect(cx, g - bh + 1, 2, bh - 1, C.gold0).hline(cx, g - bh + 1, 2, C.gold2)
  scroll(s, cx - 3 + ((n + s.v) % 3), g - n * bh - 3, Math.min(w - 4, 9))
}

function bookRoofHouse(s: Stage, cx: number, w: number, wh: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const half = (w >> 1) + 2
  const rh = Math.ceil(half / 2)
  const top = g - wh - rh - 2
  const win = s.lit ? C.gold5 : C.blue4
  for (let d = 0; d < half; d++) {
    const y = top + (d >> 1)
    a.set(cx - d, y, s.tone).set(cx + 1 + d, y, s.shade)
    a.set(cx - d, y + 1, C.grey9).set(cx + 1 + d, y + 1, C.grey8)
    a.set(cx - d, y + 2, C.tan4).set(cx + 1 + d, y + 2, C.tan3)
    if (d < half - 2) for (let j = y + 3; j < g - wh; j++) a.set(cx - d, j, C.tan5).set(cx + 1 + d, j, C.tan5)
  }
  a.vline(cx, top - 1, 3, C.gold4).vline(cx + 1, top - 1, 3, C.gold3)
  a.rect(x, g - wh, w, wh, C.tan5).rect(x + w - 2, g - wh, 2, wh, C.tan4)
  a.hline(x, g - 1, w, C.tan3)
  a.hline(x, g - wh, w, C.tan3).dots(x + 1, g - wh, w - 2, 2, s.lit ? C.gold4 : C.blue2)
  a.rect(cx, g - 5, 2, 5, C.gold1).hline(cx, g - 6, 2, C.gold3)
  a.rect(x + 2, g - 5, 2, 3, win).rect(x + w - 4, g - 5, 2, 3, s.lit ? C.gold4 : C.blue2)
  if (w >= 20) a.rect(cx, g - wh - 4, 2, 2, win)
}

function recordPillar(s: Stage, cx: number, w: number, h: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const glyph = s.lit ? C.gold5 : C.blue4
  box(a, x, top + 5, w, h - 8, WALL.stone)
  for (let y = top + 9; y < g - 9; y += 7) {
    a.rect(x, y, w, 3, C.blue1).hline(x, y + 2, w, C.blue0)
    a.dots(x + 1 + ((y + s.v) % 2), y + 1, w - 2, 2, glyph)
    if (y + 5 < g - 9) a.vline(cx, y + 4, 2, C.grey4)
  }
  a.rect(x - 2, g - 3, w + 4, 3, C.grey7)
    .hline(x - 2, g - 3, w + 4, C.grey9)
    .hline(x - 2, g - 1, w + 4, C.grey6)
  a.rect(cx, g - 8, 2, 5, C.gold0).hline(cx, g - 9, 2, s.tone)
  a.rect(x - 2, top + 2, w + 4, 3, C.tan5).hline(x - 2, top + 4, w + 4, C.tan3)
  a.rect(x - 3, top + 3, 2, 3, C.tan4).rect(x + w + 1, top + 3, 2, 3, C.tan3)
  a.set(x - 2, top + 4, C.gold3).set(x + w + 1, top + 4, C.gold3)
  a.hline(x - 1, top + 2, w + 2, s.tone)
  a.rect(cx - 2, top - 1, 6, 2, C.tan5)
    .set(cx - 3, top - 2, C.tan5)
    .set(cx + 4, top - 2, C.tan4)
  a.hline(cx - 2, top, 6, s.shade)
    .vline(cx, top - 1, 1, C.gold4)
    .vline(cx + 1, top - 1, 1, C.gold3)
}

function akashic(look: Look): Art {
  const s = stage(look)
  const { cx, a } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) bookRoofHouse(s, cx, 12, 6)
    else bookStack(s, cx, 14, 3, 4)
  } else if (s.size === 1) {
    if (odd) bookRoofHouse(s, cx, 20, 9)
    else bookStack(s, cx, 20, 3, 6)
  } else if (s.size === 2) {
    if (odd) recordPillar(s, cx, 10, 42)
    else bookStack(s, cx, 20, 6, 6)
  } else if (s.size === 3) {
    recordPillar(s, cx - 19, 8, 30)
    recordPillar(s, cx + 19, 8, 30)
    bookRoofHouse(s, cx, 26, 13)
  } else if (s.size === 4) {
    bookStack(s, cx - 8, 28, 8, 6)
    recordPillar(s, cx + 17, 8, 56)
  } else {
    if (odd) bookStack(s, cx - 12, 14, 4, 5)
    recordPillar(s, cx + (odd ? 9 : 0), 14, 50)
  }
  return finish(a)
}

const RUST: Ramp = [C.red5, C.gold3, C.gold2, C.gold1]
const LEAF = [C.green4, C.green3, C.green2] as const

function bed(s: Stage, x: number, w: number) {
  s.a.rect(x, s.g - 2, w, 2, C.green2).hline(x, s.g - 2, w, C.green3)
  s.a.dots(x + 1, s.g - 2, w - 1, 2, s.tone)
}

function ruinWall(s: Stage, x: number, w: number, h: number, arches: number, jag: readonly number[]) {
  const { a, g } = s
  const n = jag.length
  const seg = (i: number) => Math.min(n - 1, Math.floor((i * n) / w))
  let low = 0
  for (let k = 1; k < n; k++) if (jag[k] > jag[low]) low = k
  const tx = x + Math.round(((low + 0.5) * w) / n) - 1
  const tr = w >= 30 ? 5 : w >= 20 ? 4 : 3
  disc(a, tx, g - h + jag[low] - tr + 2, tr, LEAF)
  for (let i = 0; i < w; i++) {
    const top = g - h + jag[seg(i)]
    a.vline(x + i, top, g - top, i >= w - 2 ? C.grey6 : C.grey7).set(x + i, top, C.grey9)
    if (seg(i) === n - 1) {
      a.set(x + i, top, C.green3)
      if (i % 2 === 0) a.set(x + i, top + 1, C.green2)
    }
  }
  a.hline(x, g - 1, w, C.grey5)
  a.hline(x + 1, g - 4, 2, C.grey6).hline(x + w - 5, g - 6, 2, C.grey6)
  const aw = w >= 30 ? 6 : 4
  const ah = w >= 30 ? 9 : w >= 20 ? 7 : 5
  const gap = (w - arches * aw) / (arches + 1)
  for (let k = 0; k < arches; k++) {
    const ax = Math.round(x + gap + k * (aw + gap))
    const door = k === arches >> 1
    a.rect(ax, g - ah, aw, ah, door ? C.grey2 : s.lit ? C.gold4 : C.green1)
    if (!door || s.lit) a.rect(ax, g - ah, aw, 2, s.lit ? C.gold5 : C.blue2)
    a.set(ax, g - ah, C.grey6).set(ax + aw - 1, g - ah, C.grey6)
    a.hline(ax, g - ah - 1, aw, C.grey8)
  }
  const rw = Math.round(w * 0.55)
  const ry = g - h + jag[0] - 2
  a.rect(x - 1, ry, rw, 2, RUST[1])
    .hline(x - 1, ry, rw, RUST[0])
    .hline(x - 1, ry + 1, rw, RUST[2])
  a.dots(x + 1, ry + 1, rw - 2, 3, RUST[3])
}

function rustDome(s: Stage, cx: number, r: number) {
  const { a, g } = s
  const top = g - r - 2
  const halves = curve(r, (t) => r * Math.sqrt(1 - (1 - t) ** 2))
  a.vline(cx + 2, top - 3, 4, C.tan1)
  disc(a, cx + 2, top - 5, 2, LEAF)
  lathe(a, cx, top, halves, RUST)
  for (let j = 3; j < r; j += 4) {
    a.swap(RUST[2], RUST[3], cx - r, top + j, r * 2 + 2, 1)
    a.swap(RUST[1], RUST[2], cx - r, top + j, r * 2 + 2, 1)
    a.swap(RUST[0], RUST[1], cx - r, top + j, r * 2 + 2, 1)
  }
  for (let j = 0; j < 3; j++)
    for (let i = -halves[j] + 1; i <= (j === 2 ? -2 : 0); i++)
      a.set(cx + i, top + j, j === 0 ? C.green4 : C.green3)
  a.set(cx - halves[2] + 1, top + 3, C.green2).set(cx - halves[2] + 3, top + 3, C.green2)
  a.rect(cx - r + 1, g - 2, r * 2, 2, C.grey6).hline(cx - r + 1, g - 2, r * 2, C.grey8)
  a.rect(cx - 1, g - 7, 4, 5, C.grey2).hline(cx - 1, g - 7, 4, s.lit ? C.gold5 : C.grey4)
  a.set(cx - 1, g - 7, RUST[2]).set(cx + 2, g - 7, RUST[2])
  if (s.lit) a.rect(cx, g - 6, 2, 4, C.gold4)
  if (r >= 9) {
    const win = s.lit ? C.gold5 : C.blue2
    a.rect(cx - r + 4, g - 7, 2, 2, win).rect(cx + r - 5, g - 7, 2, 2, s.lit ? C.gold4 : C.blue1)
  }
  bed(s, cx + r - 1, 4)
}

function brokenTower(s: Stage, cx: number, w: number, h: number, flip: boolean) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const dropMax = Math.round(w * 0.6)
  const dropAt = (i: number) => Math.floor(((flip ? w - 1 - i : i) >> 1) * 2 * (dropMax / w))
  const cr = Math.max(3, Math.min(5, (w >> 1) - 2))
  a.vline(cx, top + cr, 6, C.tan1)
  disc(a, cx + (flip ? -1 : 1), top + cr - 1, cr, LEAF)
  for (let i = 0; i < w; i++) {
    const ct = top + cr + 2 + dropAt(i)
    a.vline(x + i, ct, g - ct, i >= w - Math.round(w * 0.3) ? C.grey6 : C.grey7).set(x + i, ct, C.grey9)
  }
  const vx = flip ? x + w - 1 : x
  const vt = top + cr + 2
  for (let j = 0; j < Math.round(h * 0.35); j++) {
    a.set(vx, vt + j, C.green3)
    if (j % 3 !== 2) a.set(vx + (flip ? -1 : 1), vt + j, j % 3 ? C.green2 : C.green3)
  }
  a.rect(x - 1, g - 2, w + 2, 2, C.grey6)
    .hline(x - 1, g - 2, w + 2, C.grey8)
    .hline(x - 1, g - 1, w + 2, C.grey5)
  const win = s.lit ? C.gold5 : C.grey3
  let f = 0
  for (let y = vt + dropMax + 3; y < g - 12; y += 8, f++) {
    const lx = x + 3
    const rx = x + w - 5
    a.rect(lx, y, 2, 3, win).rect(rx, y, 2, 3, s.lit ? C.gold4 : C.grey3)
    const px = f % 2 ? lx : rx
    a.hline(px - 1, y + 3, 4, C.green3).hline(px - 1, y + 4, 4, RUST[2])
  }
  const gy = top + Math.round(h * 0.55)
  const gx = flip ? x - 3 : x + w
  a.hline(gx, gy, 3, RUST[1]).hline(flip ? gx + 1 : gx, gy + 1, 2, RUST[3])
  a.rect(cx, g - 8, 2, 6, C.grey2).hline(cx, g - 9, 2, s.tone)
  if (s.lit) a.rect(cx, g - 7, 2, 5, C.gold4)
}

function entropic(look: Look): Art {
  const s = stage(look)
  const { cx, a, g } = s
  const odd = s.v % 2 === 1
  const jag = [
    [0, 1, 3, 5],
    [0, 2, 5, 3],
    [0, 0, 4, 2],
    [0, 3, 6, 4],
  ][(s.v >> 1) % 4]
  if (s.size === 0) {
    if (odd) rustDome(s, cx, 7)
    else {
      ruinWall(s, cx - 6, 14, 11, 1, jag)
      bed(s, cx + 8, 3)
    }
  } else if (s.size === 1) {
    if (odd) rustDome(s, cx, 10)
    else {
      ruinWall(s, cx - 10, 22, 15, 1, jag)
      bed(s, cx + 12, 4)
    }
  } else if (s.size === 2) {
    brokenTower(s, cx, 14, 40, odd)
    bed(s, cx + (odd ? -12 : 9), 5)
  } else if (s.size === 3) {
    ruinWall(
      s,
      cx - 18,
      38,
      22,
      3,
      [0, 0, 2, 6, 9, 5].map((d, k) => d + (k > 1 ? jag[1] : 0)),
    )
    bed(s, cx - 23, 5)
    bed(s, cx + 20, 5)
  } else if (s.size === 4) {
    a.rect(cx - 3, g - 24, 12, 3, C.grey7)
      .hline(cx - 3, g - 24, 12, C.grey9)
      .hline(cx - 3, g - 22, 12, C.grey5)
    a.set(cx - 2, g - 21, C.grey6).set(cx + 7, g - 21, C.grey6)
    a.hline(cx - 1, g - 25, 8, C.green3)
    brokenTower(s, cx - 10, 16, 56, false)
    brokenTower(s, cx + 13, 12, 38, true)
    bed(s, cx, 6)
  } else {
    brokenTower(s, cx, 18, 50, odd)
    bed(s, cx + (odd ? -15 : 10), 6)
  }
  return finish(a)
}

const DREAM: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]
const PUFF = [C.grey9, C.grey9, C.blue5] as const
const MOON = [C.grey9, C.gold5, C.gold4] as const
const HOLE = [0, 0, 0] as const

function cloud(a: Art, cx: number, y: number, w: number) {
  const x = cx - (w >> 1) + 1
  a.rect(x, y + 1, w, 3, C.grey9).hline(x + 1, y + 3, w - 2, C.blue5)
  a.set(x, y + 3, 0).set(x + w - 1, y + 3, 0)
  for (let i = 1; i + 4 <= w - 1; i += 5) disc(a, x + i + 1, y, 2, PUFF)
}

function hat(s: Stage, cx: number, base: number, w: number, lean: number): number {
  const { a } = s
  const rh = Math.max(5, Math.round(w * 0.65))
  for (let j = 0; j < rh; j++) {
    const t = (j + 1) / rh
    const half = Math.max(1, Math.round(((w >> 1) + 2) * Math.pow(t, 1.2)))
    const mid = cx + Math.round(-lean * 3 * (1 - t) ** 2)
    for (let i = -half + 1; i <= half; i++)
      a.set(mid + i, base - rh + j, j === rh - 1 ? C.blue3 : i <= 0 ? C.blue5 : C.blue4)
    if (j === rh - 3)
      a.hline(mid - half + 1, base - rh + j, half, s.tone).hline(mid + 1, base - rh + j, half, s.shade)
  }
  return base - rh
}

function stairs(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++)
    a.hline(x + k * 2, y - k * 2, 2, C.grey9).rect(x + k * 2, y - k * 2 + 1, 2, 2, C.blue3)
}

function dreamHouse(s: Stage, cx: number, w: number, wh: number, lean: number) {
  const { a } = s
  const gy = s.g - 3
  const shift = (j: number) => lean * Math.floor((wh - 1 - j) / 3)
  for (let j = 0; j < wh; j++) {
    const x = cx - (w >> 1) + 1 + shift(j)
    a.hline(x, gy - wh + j, w, DREAM[1]).set(x, gy - wh + j, DREAM[0])
    a.hline(x + w - 3, gy - wh + j, 3, DREAM[2])
  }
  const win = s.lit ? C.gold5 : C.blue5
  const wy = gy - wh + 2
  const wx = cx + shift(2)
  a.rect(wx - (w >> 2) - 1, wy, 2, 3, win).rect(wx + (w >> 2), wy, 2, 3, s.lit ? C.gold4 : C.blue4)
  a.rect(cx, gy - 5, 2, 5, C.plum0).hline(cx, gy - 6, 2, s.tone)
  hat(s, cx + shift(0), gy - wh, w, lean)
}

function moonHouse(s: Stage, cx: number, r: number) {
  const { a, g } = s
  const cy = g - 3 - r
  disc(a, cx, cy, r, MOON)
  const off = Math.round(r * 0.35)
  disc(a, cx + off, cy - off, r - 2, HOLE)
  const hw = r >= 9 ? 7 : 5
  const hx = cx + off - (hw >> 1)
  const hy = cy - off + r - 3 - (r >= 9 ? 1 : 0)
  a.rect(hx, hy - 4, hw, 5, DREAM[1])
    .vline(hx, hy - 4, 5, DREAM[0])
    .vline(hx + hw - 1, hy - 4, 5, DREAM[2])
  a.rect(hx + (hw >> 1), hy - 2, 1, 3, s.lit ? C.gold5 : C.plum0)
  if (hw > 5) a.set(hx + 1, hy - 3, s.lit ? C.gold5 : C.blue5).set(hx + 5, hy - 3, s.lit ? C.gold4 : C.blue4)
  for (let j = 0; j < 3; j++)
    a.hline(hx - 1 + (2 - j), hy - 7 + j, hw + 2 - (2 - j) * 2, j === 2 ? s.tone : C.blue5)
  a.set(hx + hw, hy - 5, s.shade)
}

function dreamTower(s: Stage, cx: number, w: number, n: number) {
  const { a, g } = s
  const win = s.lit ? C.gold5 : C.blue5
  let off = 0
  let bw = w
  for (let k = 0; k < n; k++) {
    bw = Math.max(8, w - k * 2)
    off = k === 0 ? 0 : Math.round(Math.sin((k + s.v) * 1.9) * 2)
    const x = cx - (bw >> 1) + 1 + off
    const y = g - 3 - (k + 1) * 8
    a.rect(x, y, bw, 8, DREAM[1])
      .vline(x, y, 8, DREAM[0])
      .rect(x + bw - 3, y, 3, 8, DREAM[2])
    a.hline(x - 1, y, bw + 2, C.blue5)
      .hline(x + bw - 2, y, 3, C.blue4)
      .hline(x, y + 1, bw, DREAM[3])
    a.rect(k % 2 ? x + 2 : x + bw - 5, y + 3, 2, 3, win)
    if (bw >= 14) a.rect(k % 2 ? x + bw - 5 : x + 2, y + 3, 2, 3, s.lit ? C.gold4 : C.blue4)
    if (k === 1) stairs(a, x + bw, y + 6, Math.min(4, (a.w - 2 - (x + bw)) >> 1))
  }
  a.rect(cx, g - 8, 2, 5, C.plum0).hline(cx, g - 9, 2, s.tone)
  hat(s, cx + off, g - 3 - n * 8, bw + 2, s.v % 2 ? 1 : -1)
  if (n >= 5) cloud(a, cx + (s.v % 2 ? -3 : 3), g - 3 - Math.round(n * 4.4), w + 2)
}

function oneiric(look: Look): Art {
  const s = stage(look)
  const { cx, a, g } = s
  const odd = s.v % 2 === 1
  const lean = s.v & 2 ? -1 : 1
  if (s.size === 0) {
    if (odd) moonHouse(s, cx, 7)
    else dreamHouse(s, cx, 10, 6, lean)
    cloud(a, cx, g - 4, 16)
  } else if (s.size === 1) {
    if (odd) moonHouse(s, cx, 10)
    else {
      dreamHouse(s, cx - 2, 14, 9, lean)
      stairs(a, cx + 6, g - 6, 4)
    }
    cloud(a, cx, g - 4, 26)
  } else if (s.size === 2) {
    dreamTower(s, cx - 2, 14, 4)
    cloud(a, cx - 1, g - 4, 26)
  } else if (s.size === 3) {
    dreamHouse(s, cx - 12, 16, 11, 1)
    dreamHouse(s, cx + 12, 16, 14, -1)
    disc(a, cx, g - 34, 4, MOON)
    disc(a, cx + 2, g - 36, 3, HOLE)
    stairs(a, cx - 3, g - 7, 4)
    cloud(a, cx, g - 4, 46)
  } else if (s.size === 4) {
    dreamTower(s, cx + 10, 14, 4)
    dreamTower(s, cx - 8, 18, 6)
    cloud(a, cx, g - 4, 46)
  } else {
    dreamTower(s, cx - 3, 18, 5)
    cloud(a, cx - 1, g - 4, 36)
  }
  return finish(a)
}

function prow(a: Art, x: number, y: number, dir: number) {
  const neck = [
    [0, -1],
    [1, -1],
    [1, -2],
    [2, -2],
    [2, -3],
    [2, -4],
  ]
  for (const [dx, dy] of neck) a.set(x + dir * dx, y + dy, C.gold2)
  a.set(x + dir * 3, y - 4, C.gold4)
    .set(x + dir * 4, y - 4, C.gold4)
    .set(x + dir * 4, y - 3, C.gold3)
}

function pitched(a: Art, x: number, y: number, w: number, h: number, r: Ramp, slope: number) {
  for (let j = 0; j < h; j++) {
    const inset = Math.round((h - 1 - j) * slope)
    for (let px = x + inset; px < x + w - inset; px++)
      a.set(
        px,
        y + j,
        j === 0 ? r[0] : j === h - 1 ? r[3] : px >= x + w - inset - 2 || j % 3 === 0 ? r[2] : r[1],
      )
  }
}

function pennant(s: Stage, x: number, y: number, h: number) {
  s.a
    .rect(x, y, 2, h, s.tone)
    .vline(x + 1, y, h, s.shade)
    .set(x, y + h - 1, s.shade)
}

function carvedBeam(a: Art, x: number, y: number, w: number) {
  a.hline(x, y, w, C.gold1).dots(x + 1, y, w - 2, 2, C.gold4)
}

function hallEave(s: Stage, cx: number, w: number, wh: number, rh: number, roof: Ramp) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  box(a, x, g - wh, w, wh, WALL.wood)
  a.vline(x, g - wh, wh, C.gold1).vline(x + w - 1, g - wh, wh, C.gold1)
  carvedBeam(a, x, g - wh, w)
  a.rect(cx - 1, g - 6, 4, 6, C.gold0).hline(cx - 1, g - 6, 4, C.gold3)
  a.set(cx - 1, g - 6, C.gold1)
    .set(cx + 2, g - 6, C.gold1)
    .set(cx + 1, g - 3, C.gold4)
  const win = s.lit ? C.gold5 : C.blue4
  a.rect(cx - 5, g - 5, 2, 2, win).rect(cx + 5, g - 5, 2, 2, s.lit ? C.gold4 : C.blue2)
  if (w >= 20) {
    pennant(s, x + 2, g - wh + 2, 4)
    pennant(s, x + w - 4, g - wh + 2, 4)
  }
  if (w >= 30) a.rect(x + 8, g - 5, 2, 2, win).rect(x + w - 10, g - 5, 2, 2, s.lit ? C.gold4 : C.blue2)
  const top = g - wh - rh
  pitched(a, x - 2, top, w + 4, rh, roof, 0.35)
  const inset = Math.round((rh - 1) * 0.35)
  a.hline(x - 2 + inset, top, w + 4 - inset * 2, C.gold3)
  prow(a, x - 2 + inset, top, -1)
  prow(a, x + w + 1 - inset, top, 1)
}

function hallGable(s: Stage, cx: number, w: number, wh: number, roof: Ramp) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const half = (w >> 1) + 2
  const top = g - wh - half
  for (let d = 0; d < half; d++) {
    const y = top + d
    a.set(cx - d, y, C.gold4).set(cx + 1 + d, y, C.gold2)
    a.vline(cx - d, y + 1, 2, roof[1]).vline(cx + 1 + d, y + 1, 2, roof[2])
    a.set(cx - d, y + 3, roof[3]).set(cx + 1 + d, y + 3, roof[3])
    if (d < half - 2)
      for (let j = y + 4; j < g - wh + 2; j++) a.set(cx - d, j, C.tan3).set(cx + 1 + d, j, C.tan3)
  }
  for (let k = 0; k < 3; k++)
    a.vline(cx + 1 + k, top - 2 - k, 2, C.gold4).vline(cx - k, top - 2 - k, 2, C.gold2)
  box(a, x, g - wh, w, wh, WALL.wood)
  for (let j = g - wh + 2; j < g - 1; j += 2) a.hline(x + 1, j, w - 2, C.tan2)
  carvedBeam(a, x, g - wh, w)
  a.rect(cx - 1, g - 6, 4, 6, C.gold0)
    .hline(cx - 1, g - 6, 4, C.gold3)
    .set(cx + 1, g - 3, C.gold4)
  a.rect(cx, g - wh - 4, 2, 2, s.lit ? C.gold5 : C.blue4)
  pennant(s, x + 1, g - wh + 2, Math.min(4, wh - 3))
  if (w >= 16) pennant(s, x + w - 3, g - wh + 2, 4)
}

function staveTower(s: Stage, cx: number, w: number, n: number, roof: Ramp) {
  const { a, g } = s
  const win = s.lit ? C.gold5 : C.blue4
  let y = g
  let tw = w
  for (let k = 0; k < n; k++) {
    tw = w - k * 4
    const x = cx - (tw >> 1) + 1
    box(a, x, y - 5, tw, 5, WALL.wood)
    a.vline(x, y - 5, 5, C.gold1).vline(x + tw - 1, y - 5, 5, C.gold1)
    if (k === 0) a.rect(cx - 1, y - 4, 4, 4, C.gold0).hline(cx - 1, y - 4, 4, C.gold3)
    else a.rect(cx, y - 4, 2, 2, win)
    if (tw >= 14) a.rect(x + 3, y - 4, 2, 2, win).rect(x + tw - 5, y - 4, 2, 2, s.lit ? C.gold4 : C.blue2)
    pitched(a, x - 3, y - 9, tw + 6, 4, roof, 1)
    if (k === 0 || k === n - 1) {
      prow(a, x - 3, y - 6, -1)
      prow(a, x + tw + 2, y - 6, 1)
    }
    y -= 9
  }
  const sh = 8
  for (let j = 0; j < sh; j++) {
    const half = Math.max(1, Math.round((((tw - 4) >> 1) * (j + 1)) / sh))
    a.hline(cx - half + 1, y - sh + j, half, j === 0 ? roof[0] : roof[1]).hline(
      cx + 1,
      y - sh + j,
      half,
      roof[2],
    )
  }
  a.vline(cx, y - sh - 4, 4, C.grey6)
  a.rect(cx + 1, y - sh - 4, 3, 2, s.tone).set(cx + 3, y - sh - 3, s.shade)
}

function mythic(look: Look): Art {
  const s = stage(look)
  const { cx, a } = s
  const roof = roofOf(look, ROOF.tile)
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) hallGable(s, cx, 12, 5, roof)
    else hallEave(s, cx, 14, 7, 6, roof)
  } else if (s.size === 1) {
    if (odd) hallGable(s, cx, 18, 7, roof)
    else hallEave(s, cx, 22, 8, 9, roof)
  } else if (s.size === 2) {
    staveTower(s, cx, odd ? 20 : 18, odd ? 4 : 3, roof)
  } else if (s.size === 3) {
    staveTower(s, cx, 20, 3, roof)
    hallEave(s, cx, 38, 9, 10, roof)
  } else if (s.size === 4) {
    staveTower(s, cx, 30, 5, roof)
  } else {
    staveTower(s, cx, 26, 4, roof)
  }
  return finish(a)
}

const IRON: Ramp = [C.grey7, C.grey5, C.grey4, C.grey3]
const SEA = [C.blue4, C.blue3, C.blue2] as const
const LAND = [C.green3, C.green3, C.green2] as const

function globe(a: Art, cx: number, cy: number, r: number, half: boolean) {
  disc(a, cx, cy, r, SEA)
  disc(a, cx - (r >> 1) + 1, cy - (r >> 2), Math.max(1, Math.round(r / 3)), LAND)
  if (r >= 6) disc(a, cx, cy + (r >> 1), Math.max(1, r >> 2), LAND)
  if (!half) return
  for (let dy = -r + 1; dy <= r; dy++)
    for (let dx = Math.ceil(r * 0.3); dx <= r; dx++) {
      const fx = dx - 0.5
      const fy = dy - 0.5
      if (fx * fx + fy * fy > r * r) continue
      a.set(cx + dx, cy + dy, dx % 3 === 0 || (dy + 30) % 3 === 0 ? C.gold3 : C.grey2)
    }
}

function tinyHouse(s: Stage, cx: number, y: number, w: number) {
  const { a } = s
  const x = cx - (w >> 1) + 1
  a.rect(x, y - 4, w, 4, C.tan5).vline(x + w - 1, y - 4, 4, C.tan3)
  a.rect(cx, y - 3, 2, 3, s.lit ? C.gold5 : C.tan0)
  for (let j = 0; j < 3; j++) {
    const half = (w >> 1) - 1 + j
    a.hline(cx - half + 1, y - 7 + j, half, s.tone).hline(cx + 1, y - 7 + j, half, s.shade)
  }
}

function globeHome(s: Stage, cx: number, r: number) {
  const { a, g } = s
  const cy = g - 4 - r
  globe(a, cx, cy, r, true)
  tinyHouse(s, cx - (r >> 2), cy - r + 2, r >= 9 ? 8 : 6)
  a.hline(cx - (r >> 1), g - 4, r + 2, C.gold4).hline(cx - (r >> 1) + 1, g - 3, r, C.gold2)
  a.rect(cx - 1, g - 3, 4, 2, C.gold3).vline(cx + 2, g - 3, 2, C.gold2)
  a.hline(cx - (r >> 1) - 1, g - 1, r + 4, s.tone).hline(cx + 2, g - 1, (r >> 1) + 1, s.shade)
}

function anvilHome(s: Stage, cx: number, w: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const wsH = w >= 18 ? 6 : 4
  const slab = w >= 18 ? 5 : 4
  const ww = Math.max(6, (w >> 2) * 2)
  const ty = g - 3 - wsH - slab
  a.rect(x + 1, g - 3, w - 2, 3, IRON[1]).hline(x + 1, g - 3, w - 2, IRON[0])
  a.vline(x + w - 2, g - 2, 2, IRON[2]).hline(x + 1, g - 1, w - 2, s.tone)
  a.hline(cx + 1, g - 1, (w >> 1) - 1, s.shade)
  const wx = cx - (ww >> 1) + 1
  a.rect(wx, g - 3 - wsH, ww, wsH, IRON[1]).rect(wx + ww - 2, g - 3 - wsH, 2, wsH, IRON[2])
  a.hline(wx, g - 3 - wsH, ww, IRON[3])
  a.rect(cx, g - 2 - wsH, 2, wsH + 1, s.lit ? C.gold5 : C.red4).hline(
    cx,
    g - 2 - wsH,
    2,
    s.lit ? C.grey9 : C.red5,
  )
  a.rect(x, ty, w, slab, IRON[1]).hline(x, ty, w, C.grey8)
  a.rect(x + w - 3, ty + 1, 3, slab - 1, IRON[2]).hline(x, ty + slab - 1, w, IRON[3])
  a.hline(x - 2, ty, 2, C.grey8)
    .hline(x - 4, ty + 1, 4, IRON[1])
    .hline(x - 2, ty + 2, 2, IRON[2])
  a.dots(x + 2, ty + 2, w - 6, 3, s.lit ? C.gold5 : C.red3)
  const hx = cx + 1
  a.rect(hx, ty - 4, 5, 4, C.grey8)
    .vline(hx + 4, ty - 4, 4, C.grey6)
    .hline(hx, ty - 1, 5, C.grey6)
  for (let k = 0; k < 6; k++) a.hline(hx - 1 - k, ty - 5 - k, 2, k < 5 ? C.tan2 : C.tan1)
  a.set(hx - 1, ty - 1, C.gold5)
}

function makerTower(s: Stage, cx: number, w: number, h: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const by = top + 10
  const split = x + Math.round(w * 0.55)
  const rest = x + w - split
  const win = s.lit ? C.gold5 : C.blue4
  box(a, x, by, split - x, g - by, WALL.sand)
  a.hline(x, by, split - x, s.tone).hline(x, by + 1, split - x, s.shade)
  for (let y = by + 5; y < g - 9; y += 7) {
    a.rect(x + 2, y, 2, 3, win)
    if (split - x >= 11) a.rect(x + 6, y, 2, 3, s.lit ? C.gold4 : C.blue2)
  }
  a.rect(x + 2, g - 5, 3, 5, C.tan0).hline(x + 2, g - 6, 3, C.gold3)
  a.rect(split, by + 6, rest, g - by - 6, C.tan0)
  for (let px = split + 2; px < x + w - 1; px += 4) a.vline(px, by + 6, g - by - 6, C.gold2)
  a.vline(x + w - 1, by + 3, g - by - 3, C.gold2)
  for (let y = by + 6; y < g; y += 5) a.hline(split, y, rest, C.gold3)
  a.hline(split, g - 1, rest, C.gold2)
  a.vline(x + 2, top + 2, by - top - 2, C.gold2).vline(x + 1, top + 6, by - top - 6, C.gold1)
  a.hline(x, top + 2, w - 1, C.gold3).hline(x, top + 3, 3, C.gold2)
  a.rect(x + 3, top - 1, 3, 2, s.tone)
    .set(x + 5, top, s.shade)
    .vline(x + 2, top - 1, 3, C.gold2)
  const jx = split + (rest >> 1) - 1
  const gr = w >= 20 ? 4 : 3
  a.vline(jx, top + 3, 3, C.grey5).vline(jx + 1, top + 3, 3, C.grey5)
  globe(a, jx, top + 5 + gr, gr, false)
}

function demiurge(look: Look): Art {
  const s = stage(look)
  const { cx, a } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) anvilHome(s, cx + 1, 12)
    else globeHome(s, cx, 6)
  } else if (s.size === 1) {
    if (odd) anvilHome(s, cx + 1, 20)
    else globeHome(s, cx, 9)
  } else if (s.size === 2) {
    makerTower(s, cx, odd ? 18 : 14, odd ? 34 : 42)
  } else if (s.size === 3) {
    globeHome(s, cx - 9, 13)
    anvilHome(s, cx + 17, 16)
  } else if (s.size === 4) {
    makerTower(s, cx - 6, 26, 56)
    globeHome(s, cx + 19, 6)
  } else {
    makerTower(s, cx, 22, 48)
  }
  return finish(a)
}

const MARBLE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]

function brazier(s: Stage, x: number) {
  const { a, g } = s
  a.hline(x, g - 4, 3, C.gold4)
    .vline(x + 1, g - 3, 2, C.gold2)
    .hline(x, g - 1, 3, C.gold3)
  a.set(x + 1, g - 5, s.lit ? C.gold5 : C.red5).set(x + 1, g - 6, s.lit ? C.gold5 : C.red4)
  if (s.lit) a.set(x, g - 5, C.red5).set(x + 2, g - 5, C.red5)
}

function colonnade(s: Stage, cx: number, base: number, w: number, colH: number, n: number): number {
  const { a } = s
  const x = cx - (w >> 1) + 1
  const y = base - colH
  a.rect(x, y, w, colH, C.grey6).hline(x, y, w, C.grey5)
  for (let k = 0; k < n; k++) {
    const px = Math.round(x + (k * (w - 2)) / (n - 1))
    a.vline(px, y, colH, C.grey9)
      .vline(px + 1, y, colH, C.grey8)
      .hline(px, y, 2, C.gold4)
  }
  a.rect(x - 1, y - 2, w + 2, 2, C.grey9).hline(x - 1, y - 1, w + 2, C.gold4)
  a.hline(x + w - 2, y - 1, 3, C.gold3).set(x + w, y - 2, C.grey8)
  return y - 2
}

function curtain(s: Stage, cx: number, base: number, dw: number, dh: number) {
  const { a } = s
  const x = cx - (dw >> 1) + 1
  a.rect(x, base - dh, dw, dh, s.tone).rect(x + (dw >> 1), base - dh, dw >> 1, dh, s.shade)
  if (s.lit) a.rect(x + (dw >> 1) - (dw > 2 ? 1 : 0), base - dh + 1, dw > 2 ? 2 : 1, dh - 1, C.gold5)
}

function podium(s: Stage, cx: number, base: number, w: number, h: number): number {
  const { a } = s
  const x = cx - (w >> 1) + 1
  box(a, x, base - h, w, h, MARBLE)
  a.hline(x - 1, base - h, w + 2, C.grey9).hline(x, base - h + 1, w, C.grey7)
  const n = Math.max(2, Math.floor(w / 7))
  for (let k = 0; k < n; k++) {
    const px = Math.round(x + ((k + 0.5) * w) / n) - 1
    if (Math.abs(px - cx) < 3 && h >= 10) continue
    a.rect(px, base - h + 3, 2, Math.min(4, h - 5), s.lit ? C.gold5 : C.blue2)
  }
  return base - h
}

function pediment(a: Art, cx: number, base: number, w: number): number {
  const half = (w >> 1) + 1
  const ph = Math.ceil(half / 2)
  for (let d = 0; d < half; d++) {
    const y = base - ph + (d >> 1)
    a.set(cx - d, y, C.gold5).set(cx + 1 + d, y, C.gold3)
    for (let j = y + 1; j < base; j++) a.set(cx - d, j, C.grey9).set(cx + 1 + d, j, C.grey8)
  }
  if (w >= 18) disc(a, cx, base - 3, 2, [C.gold5, C.gold4, C.gold3])
  return base - ph
}

function statue(a: Art, cx: number, y: number) {
  a.vline(cx, y - 3, 3, C.gold4)
    .set(cx, y - 4, C.gold5)
    .hline(cx - 1, y - 3, 3, C.gold4)
  a.vline(cx + 2, y - 5, 5, C.gold3)
}

function goldDome(s: Stage, cx: number, base: number, r: number): number {
  const h = Math.round(r * 0.75)
  lathe(
    s.a,
    cx,
    base - h,
    curve(h, (t) => r * Math.sqrt(1 - (1 - t) ** 2)),
    BRASS,
  )
  s.a.vline(cx, base - h - 2, 2, C.gold4).set(cx, base - h - 3, s.lit ? C.gold5 : C.red5)
  return base - h - 3
}

function temple(s: Stage, cx: number, w: number, colH: number, n: number, round: boolean) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  a.hline(x - 2, g - 1, w + 4, C.grey7).hline(x - 1, g - 2, w + 2, C.grey9)
  if (w >= 30) a.hline(x, g - 3, w, C.grey9).hline(x - 1, g - 2, w + 2, C.grey8)
  const base = w >= 30 ? g - 3 : g - 2
  const top = colonnade(s, cx, base, w, colH, n)
  curtain(s, cx, base, w >= 30 ? 6 : w >= 20 ? 4 : 2, colH - 2)
  if (round) goldDome(s, cx, top, (w >> 1) + 1)
  else {
    const apex = pediment(a, cx, top, w)
    if (w >= 20) statue(a, cx, apex)
  }
  brazier(s, x - 6)
  brazier(s, x + w + 3)
}

function shrineTower(s: Stage, cx: number, w: number, tiers: number, round: boolean) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  a.hline(x - 2, g - 1, w + 4, C.grey7)
  const p1 = w >= 28 ? 14 : w >= 20 ? 12 : 10
  let y = podium(s, cx, g - 1, w, p1)
  curtain(s, cx, g - 1, w >= 28 ? 4 : 2, 7)
  a.hline(cx - (w >= 28 ? 2 : 1), g - 9, w >= 28 ? 6 : 4, C.gold4)
  let tw = w - 2
  y = colonnade(s, cx, y, tw, w >= 28 ? 10 : 9, Math.max(3, Math.round(tw / 6) + 1))
  if (tiers > 1) {
    y = podium(s, cx, y, w - 6, w >= 28 ? 10 : w >= 20 ? 8 : 6)
    tw = w - 8
    y = colonnade(s, cx, y, tw, w >= 28 ? 9 : w >= 20 ? 8 : 7, Math.max(3, Math.round(tw / 6) + 1))
  }
  if (round) goldDome(s, cx, y, (tw >> 1) + 1)
  else statue(a, cx, pediment(a, cx, y, tw))
}

function pantheon(look: Look): Art {
  const s = stage(look)
  const { cx, a } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) temple(s, cx, 14, 7, 4, odd)
  else if (s.size === 1) temple(s, cx, 22, 10, 4, odd)
  else if (s.size === 2) shrineTower(s, cx, 18, odd ? 1 : 2, odd)
  else if (s.size === 3) temple(s, cx, 38, 15, 6, odd)
  else if (s.size === 4) shrineTower(s, cx, 30, 2, odd)
  else shrineTower(s, cx, 22, 2, !odd)
  return finish(a)
}

const ROOM = [C.grey3, C.grey3, C.grey3] as const

function darken(a: Art, from: number, to: number) {
  a.swap(C.grey9, C.grey1, from, 0, to - from, a.h)
  a.swap(C.grey8, C.grey0, from, 0, to - from, a.h)
  a.swap(C.grey7, C.grey2, from, 0, to - from, a.h)
}

function omegaArch(s: Stage, cx: number, base: number, r: number, t: number) {
  const { a } = s
  const cy = base - 2 - r
  const gh = r - t - 1
  disc(a, cx, cy, r, [C.grey9, C.grey9, C.grey8])
  disc(a, cx, cy, r - t, ROOM)
  a.rect(cx - gh + 1, cy, gh * 2, base - cy, C.grey3)
  a.rect(cx - gh - t - 1, base - 2, t + 2, 2, C.grey9).rect(cx + gh + 1, base - 2, t + 2, 2, C.grey9)
  a.hline(cx - gh - t - 1, base - 1, t + 2, C.grey8).hline(cx + gh + 1, base - 1, t + 2, C.grey8)
  darken(a, cx + 1, cx + r + t + 3)
  const glow = s.lit ? C.gold5 : s.tone
  const ly = cy - (r - t) + 2
  a.rect(cx, ly, 2, base - ly, glow).vline(cx + 1, ly, base - ly, s.lit ? C.gold4 : s.shade)
  if (gh >= 5) {
    a.rect(cx - gh + 2, base - 6, 2, 3, s.lit ? C.gold5 : C.grey9)
    a.rect(cx + gh - 2, base - 6, 2, 3, s.lit ? C.gold4 : C.grey0)
  }
}

function slab(s: Stage, cx: number, base: number, w: number, h: number, mode: number) {
  const { a } = s
  const x = cx - (w >> 1) + 1
  const top = base - h
  a.rect(x, top, w, h, C.grey9)
  if (mode === 1) a.rect(x + w - 2, top, 2, h, C.grey8)
  a.hline(x, base - 1, w, C.grey7)
  a.rect(x + 1, top - 4, w - 2, 2, C.grey9)
  if (mode === 0) {
    darken(a, cx + 1, x + w)
    a.swap(C.grey1, C.grey9, cx + 1, top - 4, w, 2).swap(C.grey9, C.grey1, x, top - 4, cx + 1 - x, 2)
  } else if (mode === 2) {
    darken(a, x, x + w)
    a.vline(x, top, h, C.grey3).set(x + 1, top - 4, C.grey3)
  }
  const dark = (px: number) => mode === 2 || (mode === 0 && px > cx)
  for (let y = top + 4; y < base - 8 || y === top + 4; y += 6)
    for (let px = x + 2; px < x + w - 2; px++) {
      if (mode === 0 && (px === cx || px === cx + 1)) continue
      a.set(px, y, s.lit ? (dark(px) ? C.gold4 : C.gold5) : dark(px) ? C.grey9 : C.grey3)
    }
  a.rect(cx, base - 5, 2, 5, s.lit ? C.gold5 : s.tone).vline(cx + 1, base - 5, 5, s.lit ? C.gold4 : s.shade)
}

function omega(look: Look): Art {
  const s = stage(look)
  const { cx, a, g } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) slab(s, cx, g, 12, 12, s.v & 2 ? 2 : 0)
    else omegaArch(s, cx, g, 7, 3)
  } else if (s.size === 1) {
    if (odd) slab(s, cx, g, 18, 17, s.v & 2 ? 2 : 0)
    else omegaArch(s, cx, g, 10, 3)
  } else if (s.size === 2) {
    if (odd) {
      slab(s, cx - 6, g, 10, 44, 1)
      slab(s, cx + 6, g, 10, 34, 2)
    } else slab(s, cx, g, 14, 42, 0)
  } else if (s.size === 3) {
    slab(s, cx - 22, g, 8, odd ? 22 : 16, 1)
    slab(s, cx + 22, g, 8, odd ? 16 : 22, 2)
    omegaArch(s, cx, g, 15, 4)
  } else if (s.size === 4) {
    a.rect(cx - 4, g - 30, 10, 2, s.tone).hline(cx - 4, g - 29, 10, s.shade)
    slab(s, cx - 11, g, 14, 56, 1)
    slab(s, cx + 11, g, 14, 44, 2)
  } else {
    slab(s, cx, g, 16, 36, 0)
    omegaArch(s, cx, g - 40, odd ? 6 : 7, 2)
  }
  return finish(a)
}

const LUM: Ramp = [C.grey9, C.gold5, C.gold4, C.gold3]
const EGG: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]

const eggCurve = (h: number, r: number) =>
  curve(h, (t) => r * Math.sqrt(Math.max(0, 1 - (2 * Math.pow(t, 1.25) - 1) ** 2)))

function sun(s: Stage, cx: number, cy: number, r: number) {
  const { a } = s
  const c = s.lit ? C.grey9 : C.gold5
  disc(a, cx, cy, r, [c, c, s.lit ? C.grey8 : C.gold4])
  a.vline(cx, cy - r - 2, 3, c).vline(cx + 1, cy - r - 2, 3, c)
  for (const dir of [-1, 1]) {
    let k = 0
    while (a.get(cx + (dir > 0 ? 1 : 0) + dir * k, cy - k)) k++
    for (let n = 0; n < 2; n++) {
      const px = cx + (dir > 0 ? 1 : 0) + dir * (k + n)
      a.set(px, cy - k - n, c).set(px, cy - k - n + 1, c)
    }
  }
}

function sprout(a: Art, x: number, y: number) {
  a.vline(x, y - 3, 3, C.green3)
  a.hline(x - 2, y - 4, 2, C.green4).hline(x + 1, y - 4, 2, C.green2)
  a.set(x - 2, y - 5, C.green4).set(x + 2, y - 5, C.green3)
}

function firstHut(s: Stage, cx: number, w: number, wh: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const rh = Math.round(w * 0.6)
  sun(s, cx, g - wh - rh + 1, Math.max(5, (w >> 2) + 2))
  a.rect(x, g - wh, w, wh, C.tan5).rect(x + w - 2, g - wh, 2, wh, C.tan4)
  a.hline(x, g - wh + 1, w, s.tone).hline(x + w - 3, g - wh + 1, 3, s.shade)
  a.rect(x - 1, g - 3, w + 2, 3, C.grey7)
    .hline(x - 1, g - 3, w + 2, C.grey9)
    .hline(x - 1, g - 1, w + 2, C.grey6)
  a.hline(x + w - 3, g - 2, 4, C.grey6)
    .hline(x - 1, g - 3, 4, C.green3)
    .set(x, g - 2, C.green2)
  a.rect(cx, g - wh + 3, 2, wh - 3, s.lit ? C.gold5 : C.tan0)
  if (w >= 18) {
    const win = s.lit ? C.gold5 : C.blue4
    a.rect(x + 3, g - wh + 3, 2, 2, win).rect(x + w - 5, g - wh + 3, 2, 2, s.lit ? C.gold4 : C.blue2)
  }
  cone(a, cx, g - wh - rh, w + 4, rh + 1, LUM, 2, true)
  sprout(a, x + w - 1, g - 3)
}

function eggHome(s: Stage, cx: number, r: number, h: number, ramp: Ramp = EGG) {
  const { a, g } = s
  const top = g - 2 - h
  const halves = eggCurve(h, r)
  lathe(a, cx, top, halves, ramp)
  const cy = Math.round(h * 0.28)
  for (let i = -halves[cy] + 2; i <= halves[cy] - 1; i++) a.set(cx + i, top + cy + (i & 1), C.tan2)
  sprout(a, cx, top + 1)
  a.rect(cx, g - 7, 2, 5, s.lit ? C.gold5 : C.tan0).hline(cx - 1, g - 8, 4, s.tone)
  if (r >= 8) {
    const win = s.lit ? C.gold5 : C.blue4
    a.rect(cx - r + 3, top + (h >> 1) + 2, 2, 3, win)
  }
  a.hline(cx - r, g - 2, r * 2 + 2, C.gold3).dots(cx - r + 1, g - 2, r * 2, 3, C.gold4)
  a.hline(cx - r + 1, g - 1, r * 2, C.gold2)
}

function sproutTower(s: Stage, cx: number, w: number, h: number) {
  const { a, g } = s
  const x = cx - (w >> 1) + 1
  const top = g - h
  const baseH = Math.round(h * 0.4)
  const by = g - baseH
  sun(s, cx + 1, top + 8, 7)
  a.rect(cx, top + 10, 3, by - top - 10, C.green3).vline(cx + 2, top + 10, by - top - 10, C.green2)
  for (let y = top + 22, k = s.v; y < by - 5; y += 9, k++) {
    const left = k % 2 === 0
    const lx = left ? cx - 8 : cx + 3
    a.hline(lx, y, 8, C.green3).hline(left ? lx + 1 : lx, y + 1, 7, C.green2)
    a.set(left ? lx : lx + 7, y - 1, C.green4)
    const ex = left ? cx - 5 : cx + 6
    lathe(a, ex, y - 6, eggCurve(6, 3), EGG)
    a.set(ex, y - 3, s.lit ? C.gold5 : C.tan1).set(ex + 1, y - 3, s.lit ? C.gold4 : C.tan1)
  }
  lathe(a, cx + 1, top + 3, eggCurve(11, 5), s.lit ? LUM : EGG)
  a.rect(cx + 1, top + 8, 2, 3, s.lit ? C.grey9 : C.gold2)
  a.hline(cx - 3, top + 14, 3, C.green4).hline(cx + 3, top + 14, 3, C.green2)
  box(a, x, by, w, baseH, WALL.darkStone)
  const lw = Math.max(3, Math.round(w * 0.3))
  a.rect(x, by - 3, lw, 3, C.grey6)
    .hline(x, by - 3, lw, C.green3)
    .set(x + 1, by - 2, C.green2)
  a.rect(x + w - 3, by - 1, 3, 1, C.grey5).hline(x + lw, by, w - lw - 3, C.grey8)
  a.hline(x + w - 5, by, 3, C.green3)
  const win = s.lit ? C.gold5 : C.blue2
  for (let y = by + 3; y < g - 9; y += 7) {
    a.rect(x + 2, y, 2, 3, win).rect(x + w - 4, y, 2, 3, s.lit ? C.gold4 : C.blue1)
    if (w >= 20) a.rect(cx - 4, y, 2, 3, win).rect(cx + 5, y, 2, 3, s.lit ? C.gold4 : C.blue1)
  }
  a.rect(cx, g - 6, 3, 6, s.lit ? C.gold5 : C.grey2).hline(cx - 1, g - 7, 5, s.tone)
  a.hline(x - 1, g - 1, w + 2, C.grey5)
  sprout(a, x + w, g - 1)
}

function rebirth(look: Look): Art {
  const s = stage(look)
  const { cx, a } = s
  const odd = s.v % 2 === 1
  if (s.size === 0) {
    if (odd) eggHome(s, cx, 6, 13)
    else firstHut(s, cx, 12, 7)
  } else if (s.size === 1) {
    if (odd) eggHome(s, cx, 9, 20)
    else firstHut(s, cx, 20, 9)
  } else if (s.size === 2) {
    sproutTower(s, cx, odd ? 16 : 12, odd ? 36 : 44)
  } else if (s.size === 3) {
    firstHut(s, cx, 26, 12)
    eggHome(s, cx - 19, 5, odd ? 14 : 12)
    eggHome(s, cx + 20, 5, odd ? 12 : 14)
  } else if (s.size === 4) {
    sproutTower(s, cx - 7, 24, 58)
    eggHome(s, cx + 17, 7, 16)
  } else {
    sproutTower(s, cx, 18, 50)
  }
  return finish(a)
}

function bloom(look: Look): Art {
  const s = stage(look)
  const { a, cx, g, size, v } = s
  const h = Math.min(g - 10, 14 + size * 8 + (v % 3))
  eggHome(s, cx, 7 + size, h)
  for (let y = g - h; y < g - 6; y += 8) {
    lathe(a, cx, y - 2, eggCurve(6, 9 + size), [C.green4, C.green4, C.green3, C.green2])
    for (let dx = -6; dx <= 6; dx += 4) {
      a.set(cx + dx, y + ((v + dx + 6) % 3), C.gold4)
      sprout(a, cx + dx, y - 1)
    }
  }
  return finish(a)
}

function confluence(look: Look): Art {
  const s = stage(look)
  const { a, cx, g, size, lit, v } = s
  const h = Math.min(g - 4, 18 + size * 8)
  const gap = 7 + size
  for (const d of [-1, 1])
    eggHome(s, cx + d * gap, 5 + size, h - ((v % 2 ? 1 : -1) === d ? 4 : 0), [
      C.grey9,
      C.blue4,
      C.blue3,
      C.blue2,
    ])
  for (let y = g - 10; y > g - h + 4; y -= 9) {
    a.rect(cx - gap, y, gap * 2, 4, C.blue2)
      .hline(cx - gap, y, gap * 2, C.grey9)
      .dots(cx - gap, y + 2, gap * 2, 3, lit ? C.gold5 : C.blue4)
  }
  return finish(a)
}

function starweave(look: Look): Art {
  const s = stage(look)
  const { a, cx, g, size, v } = s
  const h = Math.min(g - 12, 17 + size * 8)
  eggHome(s, cx, 7 + size, h, LUM)
  a.vline(cx, g - h - 5, 8, C.gold4)
  sun(s, cx, g - h - 5, 4)
  for (const d of [-1, 1]) {
    const x = cx + d * (8 + size)
    const top = g - h + 4 + ((v % 2 ? 1 : -1) === d ? 3 : 0)
    a.vline(x, top, g - top, C.gold3)
    a.hline(x - 2, top, 5, C.gold5).vline(x, top - 2, 5, C.gold5)
    for (let i = 0; i < 8 + size; i++)
      a.set(x - d * i, top + Math.round(Math.sin((i / (8 + size)) * Math.PI) * 4), C.gold4)
  }
  return finish(a)
}

export const MYTHIC_ERA_HOMES: EraHomes = {
  35: voidborn,
  36: chronal,
  37: akashic,
  38: entropic,
  39: oneiric,
  40: mythic,
  41: demiurge,
  42: pantheon,
  43: omega,
  44: rebirth,
  45: bloom,
  46: confluence,
  47: starweave,
}
