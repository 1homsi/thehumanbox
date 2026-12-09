import { Art, C, finish, isLit } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(v, Math.max(lo, hi)))
const wrap = (v: number, n: number) => ((v % n) + n) % n

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  st: number
  H: number
  lit: boolean
  flip: boolean
}

const FLOORS: Record<string, number> = {
  Hut: 1,
  House: 1,
  TownHouse: 3,
  Manor: 2,
  Apartment: 5,
  Skyscraper: 7,
}

function site(look: Look): Site {
  const w = Math.max(8, look.fw * 8 - 2)
  const H = look.fh * 8 + 22
  const a = new Art(w + 22, H + 20)
  const x = 11
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st: Math.max(1, Math.min(FLOORS[look.kind] ?? 1, Math.floor((H - 16) / 6))),
    H,
    lit: isLit(look),
    flip: side(look) === 0,
  }
}

function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let i = 0; i <= n; i++)
    a.set(Math.round(x0 + ((x1 - x0) * i) / n), Math.round(y0 + ((y1 - y0) * i) / n), c)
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

function world(a: Art, cx: number, cy: number, r: number, sea: readonly number[], land: readonly number[]) {
  disc(a, cx, cy, r, sea)
  disc(a, cx - (r >> 1) + 1, cy - (r >> 2), Math.max(1, Math.round(r / 3)), land)
  if (r >= 6) disc(a, cx + (r >> 2), cy + (r >> 1), Math.max(1, r >> 2), land)
}

function cottage(a: Art, cx: number, base: number, roof: Ramp, lit: boolean) {
  a.rect(cx - 1, base - 3, 4, 3, C.tan5).vline(cx + 2, base - 3, 3, C.tan3)
  a.set(cx, base - 2, lit ? C.gold5 : C.tan0).set(cx, base - 1, lit ? C.gold5 : C.tan0)
  for (let j = 0; j < 2; j++)
    a.hline(cx - 1 - j, base - 5 + j, 2 + j, j === 0 ? roof[0] : roof[1]).hline(
      cx + 1,
      base - 5 + j,
      1 + j,
      roof[2],
    )
}

const SEA_DULL = [C.blue3, C.blue2, C.blue1] as const
const LAND_DULL = [C.green2, C.green2, C.green1] as const
const STAIN: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const CORE = [C.red2, C.tan1] as const

function benchWorld(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const bh = clamp(st * 3 + 3, 5, H - 12)
  const r = clamp(Math.min((w >> 1) - 1, (H - bh - 7) >> 1), 3, 12)
  const by = g - bh
  a.hline(x - 1, by, w + 2, STAIN[0]).hline(x - 1, by + 1, w + 2, STAIN[2])
  for (const lx of [x, x + w - 2])
    a.rect(lx, by + 2, 2, bh - 2, STAIN[1]).vline(lx + 1, by + 2, bh - 2, STAIN[3])
  if (bh >= 7) a.hline(x + 2, g - 3, w - 4, STAIN[2])
  const gx = flip ? cx + 2 : cx - 1
  const cy = by - r
  world(a, gx, cy, r, SEA_DULL, LAND_DULL)
  const dir = flip ? -1 : 1
  for (let dy = -r + 1; dy <= r; dy++) {
    const cut = Math.round(r * 0.3) + [0, 1, 2, 1][wrap(dy, 4)]
    for (let dx = cut; dx <= r; dx++) a.set(gx + dir * dx, cy + dy, 0)
    if (a.get(gx + dir * (cut - 1), cy + dy)) a.set(gx + dir * (cut - 1), cy + dy, CORE[wrap(dy, 2)])
  }
  line(a, gx - dir * (r >> 1), cy - (r >> 1), gx - dir * 1, cy + 1, C.grey1)
  cottage(a, gx - dir * (r >> 1), cy - r + 3, roof, lit)
  const tx = flip ? x + 1 : x + w - 6
  a.hline(tx, by - 1, 4, C.tan4).rect(flip ? tx + 3 : tx, by - 3, 2, 2, C.grey6)
  a.dots(x + 1, by, w - 2, 3, C.grey7)
  return finish(a)
}

function cleftWorld(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const r = clamp(Math.min((w + 4) >> 1, (H - 8) >> 1), 4, 14)
  const ph = clamp(st * 3 - 1, 2, H - r * 2 - 6)
  const cy = g - ph - r
  a.rect(cx - r + 2, g - ph, r * 2 - 2, ph, STAIN[2]).hline(cx - r + 2, g - ph, r * 2 - 2, STAIN[0])
  world(a, cx, cy, r, SEA_DULL, LAND_DULL)
  for (let y = cy - r + 1; y <= cy + r; y++) {
    for (let px = cx + r + 2; px > cx; px--) a.set(px + 2, y, a.get(px, y))
    const jag = [0, 1, 0, -1][wrap(y, 4)]
    a.set(cx + 1 + jag, y, 0)
      .set(cx + 2 + jag, y, 0)
      .set(cx + 3 + jag, y, 0)
    if (jag < 0) a.set(cx + 3, y, 0)
    if (a.get(cx + jag, y)) a.set(cx + jag, y, CORE[0])
    if (a.get(cx + 4 + jag, y)) a.set(cx + 4 + jag, y, CORE[1])
  }
  a.rect(cx + 1, g - ph - 2, 2, 2, C.gold3)
  const top = cy - r + 2
  for (let k = 0; k < Math.max(1, r >> 2); k++) {
    const fx = cx - 3 - k * 4
    a.vline(fx, top - 3 + k, 3, C.grey7)
      .vline(fx + 2, top - 3 + k, 3, C.grey7)
      .hline(fx, top - 3 + k, 3, roof[1])
  }
  cottage(a, cx + 5, top + 1, roof, lit)
  return finish(a)
}

const BRASS: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const SEA = [C.blue4, C.blue3, C.blue2] as const
const LAND = [C.green3, C.green3, C.green2] as const
const POLE = [C.tan3, C.tan1] as const

function scaffold(a: Art, x0: number, x1: number, top: number, bottom: number) {
  a.vline(x0, top, bottom - top, POLE[0]).vline(x1, top, bottom - top, POLE[1])
  for (let y = bottom - 3; y > top; y -= 4) a.hline(x0, y, x1 - x0 + 1, C.tan4)
  for (let y = bottom - 1, k = 0; y - 4 > top; y -= 4, k++)
    line(a, k % 2 ? x0 : x1, y, k % 2 ? x1 : x0, y - 3, POLE[1])
}

function cradleGlobe(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.red4, C.red3, C.red2, C.red1])
  const r = clamp(Math.min(w >> 1, (H - 12) >> 1), 3, 13)
  const lift = clamp(st * 2 + 1, 3, H - r * 2 - 8)
  const cy = g - lift - r
  const s0 = flip ? cx - r - 4 : cx + r + 2
  scaffold(a, s0, s0 + 3, cy - r + 1, g)
  world(a, cx, cy, r, SEA, LAND)
  for (let dx = -r; dx <= r + 1; dx++) {
    const t = (dx - 0.5) / (r + 1)
    if (Math.abs(t) > 1) continue
    const dy = Math.round(Math.sqrt(1 - t * t) * (r + 1))
    a.set(cx + dx, cy + dy, dx < 1 ? BRASS[1] : BRASS[2])
  }
  for (const s of [-1, 1]) a.vline(s < 0 ? cx - r : cx + r + 1, cy - 1, 3, BRASS[0])
  a.rect(cx - 1, cy + r + 1, 4, g - cy - r - 1, BRASS[2]).vline(cx - 1, cy + r + 1, g - cy - r - 1, BRASS[0])
  a.hline(cx - 3, g - 1, 8, BRASS[3])
  a.hline(flip ? s0 + 3 : cx + r - 1, cy - r + 1, 3, C.tan4)
  cottage(a, cx, cy - r + 2, roof, lit)
  return finish(a)
}

function scaffoldTower(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.red4, C.red3, C.red2, C.red1])
  const tw = clamp(w - 2, 6, 26)
  const r = clamp((tw >> 1) - 1, 3, 7)
  const th = clamp(st * 7 + 6, 10, H - r * 2 - 6)
  const tx = cx + 1 - (tw >> 1)
  const top = g - th
  const fill = top + (th >> 1)
  a.rect(tx + 1, fill, tw - 2, g - fill, C.tan4).vline(tx + tw - 2, fill, g - fill, C.tan3)
  for (let y = fill + 2; y + 2 < g - 3; y += 4)
    for (let px = tx + 2; px + 2 < tx + tw - 1; px += 4) a.rect(px, y, 2, 2, lit ? C.gold5 : C.blue3)
  a.rect(cx, g - 4, 2, 4, C.tan0)
  for (let px = tx; px < tx + tw; px += 6) a.vline(px, top, th, POLE[0])
  a.vline(tx + tw - 1, top, th, POLE[1])
  for (let y = g - 4; y >= top; y -= 4) a.hline(tx, y, tw, C.tan2)
  for (let y = fill - 1, k = 0; y - 4 >= top; y -= 4, k++) {
    const bx = tx + (k % 2 ? 0 : tw - 6 > 0 ? (tw >> 1) - 3 : 0)
    line(a, bx, y, bx + Math.min(5, tw - 1), y - 3, POLE[1])
  }
  a.hline(tx - 1, top, tw + 2, C.tan5)
  a.hline(cx - 2, top - 1, 6, BRASS[2])
    .set(cx - 2, top - 2, BRASS[0])
    .set(cx + 3, top - 2, BRASS[0])
  const cy = top - 2 - r
  world(a, cx, cy, r, SEA, LAND)
  cottage(a, cx, cy - r + 2, roof, lit)
  const jx = flip ? tx : tx + tw - 1
  const dir = flip ? -1 : 1
  a.vline(jx, top - 4, 4, POLE[1]).hline(Math.min(jx, jx + dir * 5), top - 4, 6, C.tan4)
  a.vline(jx + dir * 5, top - 3, 3, C.grey5).set(jx + dir * 5, top, C.grey7)
  return finish(a)
}

const KILN: Ramp = [C.red3, C.red2, C.red1, C.red0]
const CLAY = [C.grey7, C.grey6, C.grey5] as const
const MARK = C.red4

function figures(a: Art, x: number, base: number, n: number) {
  a.hline(x - 1, base, n * 3 + 1, C.tan1)
  for (let k = 0; k < n; k++) {
    const fx = x + k * 3
    a.hline(fx, base - 5, 2, CLAY[0])
    a.rect(fx, base - 4, 2, 3, CLAY[1]).vline(fx + 1, base - 4, 3, CLAY[2])
    a.set(fx, base - 3, MARK)
    a.set(fx, base - 1, CLAY[2]).set(fx + 1, base - 1, CLAY[2])
  }
}

function kilnFire(a: Art, cx: number, base: number, lit: boolean) {
  a.rect(cx - 1, base - 3, 4, 3, lit ? C.gold5 : C.gold4).hline(cx, base - 4, 2, C.red4)
  a.hline(cx - 1, base - 1, 4, C.red4)
}

function beehiveKiln(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2])
  const kw = clamp(Math.round(w * 0.55), 6, 22)
  const kh = clamp(st * 4 + 4, 5, H - 10)
  const kx = flip ? x + w - kw : x
  const kc = kx + (kw >> 1) - 1
  for (let j = 0; j < kh; j++) {
    const t = (kh - j) / kh
    const hw = Math.max(1, Math.round((kw / 2) * Math.sqrt(Math.max(0, 1 - t * t * 0.85))))
    for (let i = -hw + 1; i <= hw; i++)
      a.set(
        kc + i,
        g - kh + j,
        wrap(j, 3) === 2 ? KILN[2] : i < -hw + 2 ? KILN[0] : i > hw - 2 ? KILN[2] : KILN[1],
      )
  }
  a.rect(kc, g - kh - 3, 2, 3, KILN[3])
    .hline(kc - 1, g - kh - 4, 4, roof[1])
    .set(kc + 2, g - kh - 4, roof[2])
  a.hline(kc - 1, g - kh - 5, 4, roof[0])
  a.set(kc + 1, g - kh - 7, C.grey7)
    .set(kc, g - kh - 8, C.grey8)
    .set(kc + 1, g - kh - 9, C.grey8)
  kilnFire(a, kc, g, lit)
  const rest = w - kw
  const fx0 = flip ? x - 3 : kx + kw + 1
  const n = Math.max(1, Math.floor((rest + 3) / 3))
  const rows = clamp(st, 1, Math.floor((kh + 2) / 6))
  for (let k = 0; k < rows; k++) {
    const base = g - 1 - k * 6
    figures(a, flip ? Math.max(x - 4, fx0 - (n - 1) * 3 + 3) : fx0, base, n)
  }
  return finish(a)
}

function bottleKiln(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2])
  const bw = clamp(w - 4, 6, 26)
  const kh = clamp(st * 6 + 10, 12, H - 3)
  const half = bw >> 1
  for (let j = 0; j < kh; j++) {
    const t = j / kh
    const hw = t > 0.55 ? half : Math.max(2, Math.round(2 + (half - 2) * Math.pow(t / 0.55, 1.6)))
    for (let i = -hw + 1; i <= hw; i++)
      a.set(cx + i, g - kh + j, i < -hw + 2 ? KILN[0] : i > hw - 2 ? KILN[2] : KILN[1])
    if (j > 1 && wrap(kh - j, 4) === 0) a.hline(cx - hw + 1, g - kh + j, hw * 2, C.grey2)
  }
  a.hline(cx - 2, g - kh, 6, roof[0]).hline(cx - 2, g - kh + 1, 6, roof[2])
  const my = g - Math.round(kh * 0.3) - 2
  a.rect(cx, my, 2, 2, KILN[1])
    .hline(cx, my - 1, 2, MARK)
    .hline(cx, my + 2, 2, MARK)
  a.vline(cx - 1, my, 2, MARK).vline(cx + 2, my, 2, MARK)
  kilnFire(a, cx, g, lit)
  const n = Math.max(1, Math.min(3, ((w - bw) >> 2) + 1))
  figures(a, x - 2 - (n - 1) * 3 + 2, g - 1, n)
  figures(a, x + w - 1, g - 1, n)
  return finish(a)
}

const TOY = [C.red4, C.blue4, C.gold5, C.green3, C.plum3] as const
const SHELF: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]

function toyHouse(a: Art, x: number, base: number, k: number, roof: Ramp) {
  const body = TOY[wrap(k, TOY.length)]
  const rc = wrap(k, 2) === 0 ? roof[1] : TOY[wrap(k + 2, TOY.length)]
  a.hline(x + 1, base - 5, 2, rc).hline(x, base - 4, 4, rc)
  a.rect(x, base - 3, 4, 3, body)
    .set(x + 1, base - 1, C.tan0)
    .set(x + 2, base - 3, C.grey9)
}

function shelfHouses(look: Look): Art {
  const { a, w, x, g, st, H } = site(look)
  const roof = roofOf(look, [C.red5, C.red4, C.red3, C.red2])
  const n = clamp(st, 1, Math.floor((H - 4) / 8))
  const top = g - 3 - n * 8
  a.rect(x, top, 2, g - top, SHELF[1]).rect(x + w - 2, top, 2, g - top, SHELF[2])
  const per = Math.max(1, Math.floor((w - 4) / 5))
  for (let k = 0; k < n; k++) {
    const py = g - 3 - k * 8
    a.hline(x - 1, py, w + 2, SHELF[0]).hline(x - 1, py + 1, w + 2, SHELF[2])
    const x0 = x + 2 + Math.floor((w - 4 - per * 5 + 1) / 2)
    for (let i = 0; i < per; i++) toyHouse(a, x0 + i * 5, py, i + k * 2, roof)
  }
  a.hline(x - 1, top, w + 2, SHELF[0])
  return finish(a)
}

function tieredStand(look: Look): Art {
  const { a, w, x, g, st, H } = site(look)
  const roof = roofOf(look, [C.red5, C.red4, C.red3, C.red2])
  const n = clamp(Math.min(st + 1, Math.floor((w - 4) / 10) + 1), 1, Math.floor((H - 8) / 6))
  const ped = clamp((st - n) * 6, 0, H - n * 6 - 8)
  if (ped > 0) {
    a.rect(x, g - ped, w, ped, SHELF[1])
      .hline(x, g - ped, w, SHELF[0])
      .vline(x + w - 1, g - ped, ped, SHELF[3])
    for (let y = g - ped + 2; y + 3 <= g; y += 5)
      for (let i = 2; i + 3 < w; i += 6) a.hline(x + i, y + 1, 4, SHELF[2]).set(x + i + 1, y + 2, C.gold4)
  }
  for (let s = 0; s < n; s++) {
    const tx = x + s * 5
    const tw = w - s * 10
    const ty = g - ped - 2 - s * 6
    a.rect(tx, ty, tw, g - ped - ty, s % 2 ? C.green3 : C.green2)
      .hline(tx, ty, tw, C.tan4)
      .hline(tx, ty + 1, tw, C.tan2)
    a.vline(tx + tw - 1, ty + 2, g - ped - ty - 2, C.green1)
    if (s === n - 1) {
      const per = Math.max(1, Math.floor((tw + 1) / 5))
      const x0 = tx + Math.floor((tw - per * 5 + 1) / 2)
      for (let i = 0; i < per; i++) toyHouse(a, x0 + i * 5, ty, i + s, roof)
    } else {
      toyHouse(a, tx, ty, s, roof)
      toyHouse(a, tx + tw - 4, ty, s + 3, roof)
    }
  }
  return finish(a)
}

const PENCIL = [C.grey8, C.grey7] as const

function ghostHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H, flip } = site(look)
  const roof = roofOf(look, [C.grey8, C.grey7, C.grey6, C.grey5])
  const rise = clamp((w >> 2) + 1, 3, 8)
  const h = clamp(st * 6 + 3, 6, H - rise - 2)
  const top = g - h
  const band = Math.round(h * 0.6)
  const erased = (px: number, py: number) => {
    const d = (flip ? x + w - px : px - x) + (g - py) - band - (w >> 1)
    return d >= 0 && d < 4
  }
  const put = (px: number, py: number, c: number, i: number) => {
    if (wrap(i, 4) !== 3 && !erased(px, py)) a.set(px, py, c)
  }
  for (let j = 0; j < h; j++) {
    put(x, top + j, PENCIL[0], j)
    put(x + w - 1, top + j, PENCIL[1], j + 2)
  }
  for (let i = 0; i < w; i++) put(x + i, top, PENCIL[0], i + 1)
  for (let d = 0; d < rise; d++) {
    const off = Math.round(((d + 1) * ((w >> 1) + 1)) / rise)
    put(cx - off + 1, top - rise + d, roof[0], d)
    put(cx + off, top - rise + d, roof[1], d + 1)
  }
  for (let j = 0; j < 5; j++) {
    put(cx - 1, g - 1 - j, PENCIL[1], j + 1)
    put(cx + 2, g - 1 - j, PENCIL[1], j + 1)
  }
  put(cx, g - 5, PENCIL[1], 0)
  put(cx + 1, g - 5, PENCIL[1], 1)
  const fill = Math.min(h - 2, Math.max(2, w >> 2))
  const fx = flip ? x + w - 2 : x + 1
  for (let j = 0; j < fill; j++)
    for (let i = 0; i < fill - j; i++)
      if (wrap(i + j, 2) === 0) a.set(fx + (flip ? -i : i), g - 1 - j, C.grey6)
  for (let i = -2; i < w + 2; i += 3) a.set(x + i, g - 1, C.grey5)
  return finish(a)
}

function ghostTower(look: Look): Art {
  const { a, w, x, g, cx, st, H, flip } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const tw = clamp(Math.round(w * 0.6), 6, 18)
  const th = clamp(st * 7 + 8, 10, H - 4)
  const tx = cx + 1 - (tw >> 1)
  const top = g - th
  a.rect(x - 1, g - 2, w + 2, 2, C.grey2).hline(x - 1, g - 2, w + 2, C.grey3)
  const faint = (py: number, i: number) => (py < top + (th >> 1) ? wrap(i, 2) === 0 : wrap(i, 5) !== 4)
  for (let py = top; py < g - 2; py++) {
    if (faint(py, py)) a.set(tx, py, PENCIL[0])
    if (faint(py, py + 1) && py > top + 3) a.set(tx + tw - 1, py, PENCIL[1])
  }
  for (let i = 0; i < tw - 3; i++) if (faint(top, i)) a.set(tx + i, top, PENCIL[0])
  for (let i = 0; i < tw; i += 3) a.set(tx + i, top - 1, PENCIL[0])
  for (let wy = top + 3; wy + 3 < g - 4; wy += 5)
    for (let wx = tx + 2; wx + 2 < tx + tw - 1; wx += 4)
      if (faint(wy, wx)) a.set(wx, wy, PENCIL[1]).set(wx + 1, wy + 1, PENCIL[1])
  const sx = flip ? x + w - 3 : x
  const sh = clamp(Math.round(th * 0.45), 5, th - 2)
  a.rect(sx, g - 2 - sh, 3, sh, C.grey5).vline(sx + 2, g - 2 - sh, sh, C.grey4)
  a.hline(sx, g - 3 - sh, 3, roof[1])
    .set(sx + 2, g - 3 - sh, roof[2])
    .hline(sx - 1, g - 4 - sh, 2, roof[0])
  return finish(a)
}

const PAPER = [C.blue3, C.blue2, C.blue1] as const
const RULE = C.gold5
const RULE_SHADE = C.gold3

function blueprintPanel(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const [band, bandShade] = accent(look)
  const ph = clamp(st * 6 + 8, 10, H - 4)
  const top = g - 2 - ph
  a.vline(x + 1, g - 2, 2, C.tan1).vline(x + w - 2, g - 2, 2, C.tan1)
  a.rect(x, top, w, ph, PAPER[1])
    .vline(x, top, ph, PAPER[0])
    .hline(x, top + ph - 1, w, PAPER[2])
  for (let j = top + 2; j < top + ph - 1; j += 3)
    for (let i = x + 2; i < x + w - 1; i += 3) a.set(i, j, PAPER[0])
  a.hline(x - 1, top - 1, w + 2, band)
    .set(x - 1, top - 1, bandShade)
    .set(x + w, top - 1, bandShade)
  const m = w >= 14 ? 3 : 1
  const hx0 = x + m
  const hx1 = x + w - 1 - m
  const base = top + ph - 3
  const rise = clamp((hx1 - hx0) >> 1, 2, Math.max(2, (ph >> 1) - 1))
  const wallTop = clamp(base - Math.round(ph * 0.45), top + rise + 1, base - 3)
  a.hline(hx0, base, hx1 - hx0 + 1, RULE)
    .vline(hx0, wallTop, base - wallTop, RULE)
    .vline(hx1, wallTop, base - wallTop, RULE_SHADE)
  line(a, hx0, wallTop, cx, wallTop - rise, RULE)
  line(a, hx1, wallTop, cx + 1, wallTop - rise, RULE_SHADE)
  a.vline(cx, base - 3, 3, RULE)
    .vline(cx + 1, base - 3, 3, RULE_SHADE)
    .set(cx, base - 3, RULE)
  if (hx1 - hx0 >= 10)
    for (const wx of [hx0 + 2, hx1 - 3])
      a.hline(wx, wallTop + 2, 2, lit ? C.grey9 : RULE).hline(wx, wallTop + 3, 2, RULE_SHADE)
  return finish(a)
}

function wireHouse(look: Look): Art {
  const { a, w, x, g, st, H } = site(look)
  const [band, bandShade] = accent(look)
  const fw = clamp(Math.round(w * 0.6), 5, 22)
  const d = clamp(Math.round(fw / 3), 2, 6)
  const half = fw >> 1
  const fh = clamp(st * 6 + 3, 5, H - half - d - 4)
  const fx = x + Math.max(0, (w - fw - d) >> 1)
  const base = g - 3
  const ft = base - fh
  a.rect(x - 1, g - 2, w + 2, 2, PAPER[1]).hline(x - 1, g - 2, w + 2, PAPER[0])
  a.set(x - 1, g - 2, band)
    .set(x + w, g - 2, band)
    .set(x - 1, g - 1, bandShade)
    .set(x + w, g - 1, bandShade)
  const back = RULE_SHADE
  a.vline(fx + fw - 1 + d, ft - d, fh, back)
  line(a, fx + fw - 1, base - 1, fx + fw - 1 + d, base - 1 - d, back)
  line(a, fx + fw - 1, ft, fx + fw - 1 + d, ft - d, back)
  const ax = fx + (fw >> 1)
  line(a, ax, ft - half, ax + d, ft - half - d, back)
  line(a, ax + d, ft - half - d, fx + fw - 1 + d, ft - d, back)
  a.hline(fx, base - 1, fw, RULE).hline(fx, ft, fw, RULE)
  a.vline(fx, ft, fh, RULE).vline(fx + fw - 1, ft, fh, RULE)
  line(a, fx, ft, ax, ft - half, RULE)
  line(a, fx + fw - 1, ft, ax, ft - half, RULE)
  a.vline(ax - 1, base - 4, 3, RULE)
    .vline(ax + 1, base - 4, 3, RULE)
    .set(ax, base - 4, RULE)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  flawed_makers: (look) => pick(look, [benchWorld, cleftWorld])(look),
  master_builders: (look) => pick(look, [cradleGlobe, scaffoldTower])(look),
  clay_tyrants: (look) => pick(look, [beehiveKiln, bottleKiln])(look),
  toy_worlds: (look) => pick(look, [shelfHouses, tieredStand])(look),
  the_unmade: (look) => pick(look, [ghostHouse, ghostTower])(look),
  blueprint_cult: (look) => pick(look, [blueprintPanel, wireHouse])(look),
}
