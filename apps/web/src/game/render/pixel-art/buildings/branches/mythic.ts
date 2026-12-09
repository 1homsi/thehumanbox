import { Art, C, finish, isLit, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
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

function tri(a: Art, cx: number, base: number, half: number, rise: number, r: Ramp) {
  for (let j = 0; j < rise; j++) {
    const hw = Math.max(1, Math.round(((j + 1) * half) / rise))
    const y = base - rise + j
    for (let i = -hw + 1; i <= hw; i++)
      a.set(cx + i, y, j === rise - 1 ? r[3] : i === -hw + 1 ? r[0] : i <= 0 ? r[1] : r[2])
  }
}

function slope(a: Art, x: number, base: number, w: number, rh: number, r: Ramp, ridge: number) {
  for (let j = 0; j < rh; j++) {
    const inset = rh - 1 - j
    const y = base - rh + j
    for (let px = x + inset; px < x + w - inset; px++)
      a.set(px, y, j === 0 ? ridge : j === rh - 1 ? r[3] : px >= x + w - inset - 2 ? r[2] : r[1])
  }
}

function windows(x: number, top: number, w: number, bottom: number, paint: (wx: number, wy: number) => void) {
  for (let f = 0; top + 2 + f * 5 + 2 < bottom; f++)
    for (let i = 2; i + 2 < w; i += 5) paint(x + i, top + 2 + f * 5)
}

const SCORCH: Ramp = [C.tan2, C.tan1, C.tan0, C.gold0]
const KEEP: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const GOUGE = C.tan4

function claws(a: Art, x: number, y: number, len: number, dir: number) {
  for (let k = 0; k < 3; k++)
    for (let j = 0; j < len; j++) a.set(x + dir * (k * 3 + j), y + j, j === 0 ? C.tan5 : GOUGE)
}

function barredHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const half = (w >> 1) + 2
  const rise = clamp(Math.round(w / 3), 4, 10)
  const h = clamp(st * 6 + 3, 6, H - rise - 1)
  const top = g - h
  wall(a, x, top, w, h, SCORCH)
  tri(a, cx, top, half, rise, roof)
  const bx = flip ? cx - (half >> 1) : cx + (half >> 1)
  for (const [dy, hw] of [
    [1, 2],
    [2, 2],
    [3, 1],
  ] as const)
    if (dy < rise) a.hline(bx - hw + 1, top - dy, hw * 2, 0)
  a.hline(x, top, w, C.grey2)
  if (w >= 14)
    windows(x, top, w, g - 6, (wx, wy) => {
      a.rect(wx, wy, 3, 3, lit ? C.red4 : C.grey0).vline(wx + 1, wy, 3, C.grey6)
    })
  if (h >= 6) claws(a, flip ? x + w - 2 : x + 1, top + 1, Math.min(4, h - 2), flip ? -1 : 1)
  a.rect(cx - 1, g - 5, 4, 5, C.grey0)
  a.hline(cx - 2, g - 4, 6, C.tan4).hline(cx - 2, g - 2, 6, C.tan4)
  return finish(a)
}

function clawStockade(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.grey6, C.grey5, C.grey4, C.grey3])
  const kw = clamp(w - 6, 4, 30)
  const sh = clamp(st * 3 + 4, 5, 14)
  const rise = clamp(kw >> 2, 2, 6)
  const kh = clamp(st * 4 + 3, 3, H - sh - rise - 2)
  const kx = cx + 1 - (kw >> 1)
  const ktop = g - sh - kh
  wall(a, kx, ktop, kw, kh + sh, KEEP)
  tri(a, cx, ktop, (kw >> 1) + 1, rise, roof)
  if (kh >= 3) a.vline(cx, ktop + 1, Math.min(3, kh - 1), lit ? C.gold4 : C.grey0)
  for (let i = 0; i < w; i += 2) {
    const hgt = sh - (wrap(i >> 1, 3) === 1 ? 1 : 0)
    a.rect(x + i, g - hgt, 2, hgt, SCORCH[1]).vline(x + i + 1, g - hgt, hgt, SCORCH[2])
    a.set(x + i, g - hgt - 1, SCORCH[0])
  }
  a.hline(x, g - sh + 2, w, C.grey2)
  claws(a, flip ? x + w - 2 : x + 1, g - sh + 1, Math.min(6, sh - 2), flip ? -1 : 1)
  a.rect(cx - 1, g - sh + 3, 4, sh - 3, C.grey0)
  a.vline(cx, g - sh + 3, sh - 3, C.grey6).vline(cx + 2, g - sh + 3, sh - 3, C.grey6)
  return finish(a)
}

const OAK: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const TROPHY_RED: Ramp = [C.red4, C.red3, C.red2, C.red1]

function shield(a: Art, x: number, y: number, c: number) {
  a.hline(x, y, 3, c)
    .hline(x, y + 1, 3, c)
    .set(x + 1, y + 2, c)
    .set(x + 1, y + 1, C.grey9)
}

function trophyHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, TROPHY_RED)
  const half = (w >> 1) + 3
  const rise = clamp(Math.round(w / 2.2), 4, 14)
  const h = clamp(st * 6 + 4, 7, H - rise - 4)
  const top = g - h
  wall(a, x, top, w, h, OAK)
  tri(a, cx, top, half, rise, roof)
  for (let j = 0; j < rise - 1; j++) {
    const hw = Math.max(1, Math.round(((j + 1) * half) / rise))
    a.set(cx - hw + 1, top - rise + j, C.gold5).set(cx + hw, top - rise + j, C.gold3)
  }
  a.hline(x, top, w, C.gold3)
  for (let i = 1; i + 3 <= w - 1; i += 4) shield(a, x + i, top + 2, wrap(i, 8) === 1 ? C.red4 : C.gold4)
  if (h >= 12) windows(x, top + 4, w, g - 6, (wx, wy) => a.rect(wx, wy, 2, 2, lit ? C.gold5 : C.blue3))
  const ty = top - 3
  a.rect(cx, ty, 2, 2, C.grey9)
    .set(cx, ty + 1, C.grey3)
    .set(cx + 1, ty + 1, C.grey3)
  a.set(cx - 1, ty, C.grey8)
    .set(cx - 2, ty - 1, C.grey8)
    .set(cx - 2, ty - 2, C.grey9)
    .set(cx + 2, ty, C.grey8)
    .set(cx + 3, ty - 1, C.grey8)
    .set(cx + 3, ty - 2, C.grey9)
  if (w >= 20)
    for (const sx of [x + 1, x + w - 6]) {
      line(a, sx, g - 1, sx + 4, g - 6, C.grey6)
      line(a, sx + 4, g - 1, sx, g - 6, C.grey6)
      a.set(sx, g - 6, C.grey9).set(sx + 4, g - 6, C.grey9)
    }
  a.rect(cx - 1, g - 5, 4, 5, C.gold1)
    .vline(cx - 1, g - 5, 5, C.gold4)
    .vline(cx + 2, g - 5, 5, C.gold4)
    .vline(cx, g - 4, 4, lit ? C.gold5 : C.gold0)
  return finish(a)
}

function antlerHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, TROPHY_RED)
  const rh = clamp(Math.round(w / 4), 3, 8)
  const ah = clamp(Math.round(w / 3), 4, 9)
  const h = clamp(st * 6 + 3, 6, H - rh - ah)
  const top = g - h
  wall(a, x, top, w, h, OAK)
  slope(a, x - 2, top, w + 4, rh, roof, C.gold4)
  const by = top - rh
  for (let k = 0; k < ah; k++) {
    const lx = cx - (k >> 1) - 1
    const rx = cx + 2 + (k >> 1)
    a.set(lx, by - 1 - k, k === ah - 1 ? C.gold5 : C.grey9).set(
      rx,
      by - 1 - k,
      k === ah - 1 ? C.gold5 : C.grey8,
    )
    if (k >= 2 && wrap(k, 2) === 0) a.set(lx + 1, by - 2 - k, C.grey9).set(rx - 1, by - 2 - k, C.grey8)
  }
  a.rect(cx, by - 2, 2, 2, C.grey9)
    .set(cx, by - 1, C.grey3)
    .set(cx + 1, by - 1, C.grey3)
  const bl = Math.min(4, h - 3)
  for (let i = 1; i + 2 < w; i += 5) {
    const c = wrap(i, 10) === 1 ? C.red4 : C.red3
    a.rect(x + i, top + 1, 2, bl, c).set(x + i, top + 1 + bl, C.red2)
  }
  if (h >= 12) windows(x, top + 5, w, g - 6, (wx, wy) => a.rect(wx, wy, 2, 2, lit ? C.gold5 : C.blue3))
  a.rect(cx - 1, g - 5, 4, 5, C.gold0).hline(cx - 1, g - 5, 4, C.gold4)
  a.set(cx + 1, g - 3, lit ? C.gold5 : C.gold3)
  return finish(a)
}

const BLIGHT: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const STORM = [C.grey7, C.grey5, C.grey4, C.plum1] as const
const CURSE_ROOF: Ramp = [C.plum2, C.plum1, C.plum0, C.grey1]

function stormCloud(a: Art, cx: number, y: number, half: number, rows: number) {
  const base = y + rows - 1
  const n = Math.max(2, Math.round((half * 2) / 8) + 1)
  const step = (half * 2 - 5) / (n - 1)
  const body = (i: number) => (i > half * 0.5 ? STORM[2] : STORM[1])
  for (let j = 1; j <= 2; j++) for (let i = -half + 1; i <= half; i++) a.set(cx + i, base - j, body(i))
  for (let k = 0; k < n; k++) {
    const lx = Math.round(cx - half + 3 + k * step)
    const r = k === n >> 1 ? rows - 3.5 : k === 0 || k === n - 1 ? rows - 5.5 : rows - 4.5
    for (let j = -Math.ceil(r); j <= 0; j++)
      for (let i = -Math.ceil(r); i <= Math.ceil(r); i++) {
        if (i * i + j * j > r * r + 0.5) continue
        const edge = (i - 1) * (i - 1) + (j - 1) * (j - 1) > r * r
        a.set(lx + i, base - 2 + j, edge && i <= 0 && j < 0 ? STORM[0] : body(lx + i - cx))
      }
  }
  for (let i = -half + 1; i <= half; i++) a.set(cx + i, base, STORM[3])
}

function bolt(a: Art, x: number, y0: number, y1: number) {
  for (let y = y0; y <= y1; y++) a.set(x + (wrap(y - y0, 4) < 2 ? 0 : 1), y, C.gold5)
}

function rain(a: Art, x: number, y0: number, y1: number) {
  for (let y = y0; y <= y1; y++) if (wrap(y + x * 2, 5) < 3) a.set(x, y, wrap(y, 2) === 0 ? C.blue3 : C.blue2)
}

function stormHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, CURSE_ROOF)
  const half = (w >> 1) + 2
  const ch = 8
  const gap = 3
  const rise = clamp(Math.round(w / 3), 3, 9)
  const h = clamp(st * 6 + 3, 6, H - rise - ch - gap)
  const top = g - h
  const cy = top - rise - gap - ch
  const ch2 = clamp((w >> 1) + 4, 6, 22)
  for (let i = -ch2 + 3; i < ch2 - 1; i += 3) rain(a, cx + i, cy + ch, g - 1)
  stormCloud(a, cx, cy, ch2, ch)
  wall(a, x, top, w, h, BLIGHT)
  tri(a, cx, top, half, rise, roof)
  a.hline(x, top, w, C.grey0)
  if (w >= 14)
    windows(x, top, w, g - 6, (wx, wy) => a.rect(wx, wy, 2, 2, lit ? C.red3 : C.grey2).set(wx, wy, C.grey0))
  bolt(a, flip ? cx - 3 : cx + 3, cy + ch, top - rise + 2)
  a.rect(cx - 1, g - 5, 4, 5, C.grey1)
    .vline(cx - 1, g - 5, 5, C.grey0)
    .vline(cx + 2, g - 5, 5, C.grey0)
  line(a, cx - 1, g - 4, cx + 2, g - 1, C.red3)
  line(a, cx + 2, g - 4, cx - 1, g - 1, C.red3)
  return finish(a)
}

function stormSpire(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, CURSE_ROOF)
  const tw = clamp(Math.round(w * 0.55), 6, 20)
  const ch = 8
  const rise = clamp(tw, 5, 14)
  const h = clamp(st * 7 + 6, 8, H - rise - ch + 2)
  const tx = cx + 1 - (tw >> 1)
  const top = g - h
  const cy = top - rise - ch + 2
  const half = clamp((w >> 1) + 3, 6, 22)
  for (let i = -half + 2; i < half; i += 3) rain(a, cx + i, cy + ch, g - 1)
  wall(a, tx, top, tw, h, BLIGHT)
  a.vline(tx, top, h, C.grey0).vline(tx + tw - 1, top, h, C.grey0)
  tri(a, cx, top, (tw >> 1) + 1, rise, roof)
  windows(tx, top, tw, g - 6, (wx, wy) => a.rect(wx, wy, 2, 2, lit ? C.red3 : C.grey2))
  stormCloud(a, cx, cy, half, ch)
  bolt(a, flip ? tx - 3 : tx + tw + 2, cy + ch, g - 2)
  a.rect(cx, g - 4, 2, 4, C.grey0)
  return finish(a)
}

const MANTLES = [C.red4, C.gold5, C.blue4, C.green3, C.plum3] as const
const MARBLE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]

function harp(a: Art, cx: number, base: number, hh: number) {
  a.vline(cx - 1, base - hh, hh, C.gold4)
  a.hline(cx - 1, base - hh, 3, C.gold5).set(cx + 2, base - hh + 1, C.gold4)
  line(a, cx + 2, base - hh + 1, cx, base - 1, C.gold3)
  for (let px = cx; px <= cx + 1; px++)
    for (let y = base - hh + 1; y < base - 1; y++)
      if (!a.get(px, y) || a.get(px, y) === C.tan1) a.set(px, y, C.grey9)
}

function pavilion(look: Look): Art {
  const { a, w, x, g, cx, st, H } = site(look)
  const roof = roofOf(look, [C.blue4, C.blue3, C.blue2, C.blue1])
  const rh = clamp(Math.round(w / 4), 3, 7)
  const h = clamp(st * 6 + 4, 7, H - rh - 2)
  const top = g - h
  a.rect(x - 1, g - 2, w + 2, 2, MARBLE[1])
    .hline(x - 1, g - 2, w + 2, MARBLE[0])
    .hline(x - 1, g - 1, w + 2, MARBLE[3])
  a.rect(x + 1, top, w - 2, h - 2, C.tan1)
  for (let f = 1; f < st; f++) a.hline(x, top + f * 6, w, MARBLE[2])
  const posts: number[] = []
  for (let px = x; px <= x + w - 2; px += Math.max(6, Math.floor((w - 2) / 4))) posts.push(px)
  if (posts[posts.length - 1] !== x + w - 2) posts.push(x + w - 2)
  for (const px of posts) a.rect(px, top, 2, h - 2, MARBLE[0]).vline(px + 1, top, h - 2, MARBLE[3])
  slope(a, x - 2, top, w + 4, rh, roof, C.gold5)
  for (let i = 0; i < w; i++) a.set(x + i, top, MANTLES[wrap(i >> 1, MANTLES.length)])
  for (let k = 0; k + 1 < posts.length; k++) {
    const bx = posts[k] + 2
    if (posts[k + 1] - bx < 3) continue
    a.vline(bx, top + 1, 3, MANTLES[wrap(k, 5)]).set(bx, top + 4, MANTLES[wrap(k + 2, 5)])
  }
  harp(a, cx, g - 2, clamp(h - 6, 3, 8))
  return finish(a)
}

function swallowtail(a: Art, x: number, y: number, len: number, dir: number, c: number, sh: number) {
  for (let i = 0; i < len; i++) {
    a.set(x + dir * i, y, c)
    if (i < len - 1 || len < 3) a.set(x + dir * i, y + 1, sh)
  }
  a.set(x + dir * (len - 1), y + 2, sh)
}

function bannerHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.plum3, C.plum2, C.plum1, C.plum0])
  const rh = clamp(Math.round(w / 5), 3, 6)
  const ph = clamp(st + 4, 5, 9)
  const h = clamp(st * 6 + 3, 6, H - rh - ph - 1)
  const top = g - h
  wall(a, x, top, w, h, [C.tan5, C.tan4, C.tan4, C.tan3])
  windows(x, top, w, g - 6, (wx, wy) =>
    a.rect(wx, wy, 2, 3, lit ? C.gold5 : C.blue3).hline(wx, wy, 2, C.gold4),
  )
  for (let j = 0; j < rh; j++) {
    const inset = Math.max(0, rh - 2 - j)
    for (let px = x - 1 + inset; px < x + w + 1 - inset; px++)
      a.set(px, top - rh + j, wrap(px - x, 4) < 2 ? roof[j === 0 ? 0 : 1] : C.grey9)
  }
  for (let px = x - 1; px < x + w + 1; px += 2) a.set(px, top, roof[2])
  const pole = top - rh - ph
  for (const [px, dir] of [
    [x, -1],
    [x + w - 1, 1],
  ] as const) {
    a.vline(px, pole, g - pole, C.gold3).set(px, pole - 1, C.gold5)
    swallowtail(
      a,
      px + dir,
      pole + 1,
      Math.min(5, (w >> 2) + 2),
      dir,
      dir < 0 ? C.red4 : C.blue4,
      dir < 0 ? C.red3 : C.blue3,
    )
  }
  a.rect(cx - 1, g - 5, 4, 5, C.tan0).hline(cx - 1, g - 6, 4, C.gold5)
  a.set(cx, g - 7, C.gold4).set(cx + 1, g - 7, C.gold4)
  return finish(a)
}

const MUD: Ramp = [C.tan3, C.tan1, C.tan0, C.gold0]
const THRALL_ROOF: Ramp = [C.gold4, C.gold3, C.gold2, C.gold1]

function hutling(a: Art, cx: number, base: number, roof: Ramp) {
  a.rect(cx - 1, base - 3, 4, 3, C.tan5)
    .vline(cx + 2, base - 3, 3, C.tan4)
    .vline(cx, base - 2, 2, C.grey0)
  for (let j = 0; j < 3; j++) {
    const hw = j + 1
    a.hline(cx - hw + 1, base - 6 + j, hw, j === 0 ? roof[0] : roof[1]).hline(
      cx + 1,
      base - 6 + j,
      hw,
      roof[2],
    )
  }
}

function soleWidth(t: number): number {
  if (t < 0.06) return 0.7
  if (t < 0.32) return 1
  if (t < 0.42) return 0.8
  if (t < 0.7) return 0.55
  if (t < 0.9) return 0.75
  return 0.5
}

function outerWidth(t: number): number {
  if (t < 0.06) return 0.6
  if (t < 0.4) return 0.95
  if (t < 0.9) return 0.8
  return 0.55
}

function giantPrint(look: Look): Art {
  const { a, w, g, cx, st, H, flip } = site(look)
  const roof = roofOf(look, THRALL_ROOF)
  const half = (w >> 1) + 1
  const n = half >= 7 ? 5 : 4
  const big = clamp(Math.round(half / 3), 2, 5)
  const toes = [big, ...Array.from({ length: n - 1 }, (_, k) => clamp(big - 1 - (k >> 1), 1, big))]
  const reach = toes.reduce((s, t) => s + t + 1, -1)
  const ph = clamp(Math.max(st * 6 + 6, Math.round(half * 2.4)), 8, H - big - 6)
  const top = g - ph
  const dir = flip ? -1 : 1
  for (let j = 0; j < ph; j++) {
    const t = j / ph
    const lo = 1 - Math.max(2, Math.round(half * soleWidth(t)))
    const hi = Math.max(2, Math.round(half * outerWidth(t)))
    for (let i = lo; i <= hi; i++) {
      const edge = i === lo || i === hi || j === 0 || j === ph - 1
      a.set(cx + dir * i + (flip ? 1 : 0), top + j, edge ? MUD[0] : i < lo + 2 ? MUD[1] : MUD[2])
    }
  }
  let tx = 1 - (reach >> 1)
  toes.forEach((t, k) => {
    const th = t + (k === 0 ? 1 : 0)
    let ground = top
    while (
      ground < g &&
      [...Array(t).keys()].every((i) => !a.get(cx + dir * (tx + i) + (flip ? 1 : 0), ground))
    )
      ground++
    const ty = ground - 2 - th
    for (let i = 0; i < t; i++) {
      const px = cx + dir * (tx + i) + (flip ? 1 : 0)
      a.vline(px, ty, th, MUD[1]).set(px, ty, MUD[0])
    }
    if (t >= 3) {
      a.set(cx + dir * tx + (flip ? 1 : 0), ty, 0)
      a.set(cx + dir * (tx + t - 1) + (flip ? 1 : 0), ty, 0)
    }
    tx += t + 1
  })
  for (let base = g - 2; base - 6 > top + 1; base -= 8) {
    const t = (base - 6 - top) / ph
    const hw = Math.max(2, Math.round(half * Math.min(soleWidth(t), outerWidth(t))))
    const n = Math.max(1, Math.floor((hw * 2 - 2) / 7))
    for (let k = 0; k < n; k++) hutling(a, cx + Math.round(k * 7 - ((n - 1) * 7) / 2), base, roof)
  }
  return finish(a)
}

function chainLine(a: Art, x0: number, y0: number, x1: number, y1: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let i = 0; i <= n; i++)
    a.set(
      Math.round(x0 + ((x1 - x0) * i) / n),
      Math.round(y0 + ((y1 - y0) * i) / n),
      wrap(i, 2) ? C.grey4 : C.grey7,
    )
}

function chainStake(look: Look): Art {
  const { a, w, x, g, cx, st, H } = site(look)
  const roof = roofOf(look, THRALL_ROOF)
  const sh = clamp(st * 6 + 8, 10, H - 4)
  const ring = g - sh
  let base = g - 1
  if (st >= 3) {
    const th = 6
    a.rect(x - 1, g - th, w + 2, th, MUD[1])
      .hline(x - 1, g - th, w + 2, MUD[0])
      .hline(x - 1, g - 1, w + 2, MUD[3])
    for (let i = 3; i < w; i += 6) a.rect(x + i, g - 3, 2, 3, C.grey0)
    base = g - th - 1
  }
  a.rect(cx, ring, 2, g - ring, C.grey5).vline(cx + 1, ring, g - ring, C.grey3)
  a.rect(cx - 1, ring - 4, 4, 4, C.grey7).rect(cx, ring - 3, 2, 2, 0)
  a.rect(cx - 2, g - 3, 6, 3, C.grey3).hline(cx - 2, g - 3, 6, C.grey5)
  const n = Math.max(1, Math.floor(((w >> 1) - 3) / 7) + 1)
  for (let k = 0; k < n; k++)
    for (const s of [-1, 1]) {
      const hx = s < 0 ? cx - 4 - k * 7 : cx + 5 + k * 7
      if (hx - 2 < x - 5 || hx + 3 > x + w + 4) continue
      chainLine(a, cx + (s < 0 ? -1 : 2), ring - 1, hx + (s < 0 ? 1 : 0), base - 6)
      hutling(a, hx, base, roof)
    }
  return finish(a)
}

const BRONZE: Ramp = [C.gold4, C.gold3, C.gold2, C.gold1]
const SMOKE = [C.grey9, C.grey8, C.plum4] as const

function smoke(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) {
    const px = x + Math.round(Math.sin(k * 0.8) * 1.5)
    const c = SMOKE[wrap(k, 3)]
    a.set(px, y - k, c).set(px + 1, y - k, c)
    if (k >= n - 3) a.set(px - 1, y - k, SMOKE[1]).set(px + 2, y - k, SMOKE[2])
  }
}

function tripod(a: Art, cx: number, base: number) {
  line(a, cx - 2, base - 1, cx, base - 3, BRONZE[2])
  line(a, cx + 3, base - 1, cx + 1, base - 3, BRONZE[2])
  a.hline(cx - 2, base - 4, 6, BRONZE[0]).hline(cx - 1, base - 3, 4, BRONZE[1])
}

function tholos(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, BRONZE)
  const tw = clamp(w - 2, 6, 26)
  const tx = cx + 1 - (tw >> 1)
  const rise = clamp((tw >> 2) + 1, 3, 6)
  const sm = clamp(Math.round(H / 6), 3, 8)
  const h = clamp(st * 6 + 3, 6, H - rise - 4 - sm - 2)
  const top = g - 2 - h
  a.hline(x - 1, g - 1, w + 2, MARBLE[2]).hline(x, g - 2, w, MARBLE[1])
  wall(a, tx, top, tw, h, MARBLE)
  for (let px = tx + 1; px < tx + tw - 1; px += 3) a.vline(px, top + 1, h - 1, C.grey7)
  a.hline(tx, top, tw, C.green3).dots(tx, top, tw, 2, C.green2)
  a.rect(cx, g - 2 - Math.min(5, h - 1), 2, Math.min(5, h - 1), lit ? C.gold5 : C.grey1)
  tri(a, cx, top, (tw >> 1) + 1, rise, roof)
  tripod(a, cx, top - rise)
  smoke(a, cx, top - rise - 5, sm)
  return finish(a)
}

function ventTripod(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, BRONZE)
  const bw = clamp(w - 2, 6, 26)
  const bh = clamp((bw >> 2) + 2, 3, 8)
  const rr = clamp(bw >> 2, 2, 5)
  const sm = clamp(Math.round(H / 6), 3, 8)
  const lh = clamp(st * 4 + 4, 5, H - bh - rr - sm)
  const bowlTop = g - lh - bh
  smoke(a, cx, g - 2, g - bowlTop + rr + sm - 1)
  a.hline(cx - 3, g - 1, 8, C.grey0)
    .set(cx - 4, g - 2, C.grey0)
    .set(cx + 5, g - 2, C.grey0)
  line(a, x + 1, g - 1, cx - (bw >> 2), g - lh, BRONZE[2])
  line(a, x + w - 2, g - 1, cx + 1 + (bw >> 2), g - lh, BRONZE[2])
  a.vline(cx + 1, g - lh, Math.max(1, lh - 3), BRONZE[3])
  for (let j = 0; j < bh; j++) {
    const hw = (bw >> 1) - Math.max(0, j - bh + 3)
    for (let i = -hw + 1; i <= hw; i++)
      a.set(cx + i, bowlTop + j, i < -hw + 3 ? BRONZE[0] : i > hw - 3 ? BRONZE[2] : BRONZE[1])
  }
  a.hline(cx - (bw >> 1) + 1, bowlTop, bw, C.gold5)
  a.dots(cx - (bw >> 1) + 1, bowlTop + 1, bw, 2, C.green3)
  a.rect(cx, bowlTop + 2, 2, Math.max(1, bh - 2), lit ? C.gold5 : C.tan0)
  tri(a, cx, bowlTop, (bw >> 1) - 1, rr, roof)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  age_of_monsters: (look) => pick(look, [barredHall, clawStockade])(look),
  hero_kings: (look) => pick(look, [trophyHall, antlerHall])(look),
  cursed_bloodlines: (look) => pick(look, [stormHall, stormSpire])(look),
  bard_courts: (look) => pick(look, [pavilion, bannerHall])(look),
  titan_thralls: (look) => pick(look, [giantPrint, chainStake])(look),
  oracle_smoke: (look) => pick(look, [tholos, ventTripod])(look),
}
