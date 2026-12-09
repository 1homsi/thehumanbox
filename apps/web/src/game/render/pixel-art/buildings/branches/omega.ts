import { Art, C, finish, isLit } from '../kit.ts'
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

const BLACK: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const WHITE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const JUDGE: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]

function block(a: Art, x: number, y: number, w: number, h: number, r: Ramp) {
  a.rect(x, y, w, h, r[1])
    .vline(x, y, h, r[0])
    .vline(x + w - 1, y, h, r[2])
    .hline(x, y + h - 1, w, r[3])
}

function arch(a: Art, x: number, g: number, w: number, h: number, t: number, left: number, right: number) {
  const r = w / 2
  const cxf = x + r
  const spring = g - h + Math.ceil(r)
  for (let py = g - h; py < g; py++)
    for (let px = x; px < x + w; px++) {
      const fx = px + 0.5 - cxf
      let on: boolean
      if (py < spring) {
        const fy = spring - (py + 0.5)
        const d = Math.sqrt(fx * fx + fy * fy)
        on = d <= r && d > r - t
      } else on = Math.abs(fx) > r - t
      if (on) a.set(px, py, fx < 0 ? left : right)
    }
}

function blackGate(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, JUDGE)
  const gh = clamp(st * 6 + 10, 12, H - 4)
  const pw = w >= 14 ? 3 : 2
  block(a, x, g - gh, pw, gh, BLACK)
  block(a, x + w - pw, g - gh, pw, gh, BLACK)
  a.rect(x + pw, g - gh + 3, w - 2 * pw, gh - 3, lit ? C.red1 : C.grey3)
  for (let i = x + pw + 1; i < x + w - pw; i += 2) a.vline(i, g - gh + 3, gh - 3, C.grey0)
  a.hline(x + pw, g - gh + 6, w - 2 * pw, C.grey0).hline(x + pw, g - 4, w - 2 * pw, C.grey0)
  a.vline(cx, g - gh + 3, gh - 3, C.grey1).vline(cx + 1, g - gh + 3, gh - 3, C.grey2)
  a.rect(x - 1, g - gh, w + 2, 3, C.grey1)
    .hline(x - 1, g - gh, w + 2, roof[1])
    .hline(x - 1, g - gh + 2, w + 2, roof[3])
  a.hline(cx - 2, g - gh - 3, 6, roof[0])
    .vline(cx, g - gh - 4, 3, roof[1])
    .vline(cx + 1, g - gh - 4, 3, roof[2])
  a.set(cx - 2, g - gh - 2, roof[2]).set(cx + 3, g - gh - 2, roof[2])
  return finish(a)
}

function scaleHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, JUDGE)
  const bh = clamp(st * 4 + 4, 6, (H >> 1) - 1)
  const half = w >> 1
  block(a, x, g - bh, half, bh, WHITE)
  block(a, x + half, g - bh, w - half, bh, BLACK)
  a.rect(x - 1, g - bh - 2, w + 2, 2, roof[1]).hline(x - 1, g - bh - 2, w + 2, roof[0])
  a.rect(cx, g - 4, 2, 4, lit ? C.gold5 : C.grey4)
  const ph = clamp(st * 3 + 8, 8, H - bh - 6)
  const beamY = g - bh - 2 - ph
  a.vline(cx, beamY, ph, C.gold4).vline(cx + 1, beamY, ph, C.gold2)
  a.rect(cx - 1, beamY - 2, 4, 2, roof[0])
  const reach = clamp(half + 3, 5, half + 5)
  const tilt = flip ? -1 : 1
  for (let i = 0; i <= reach; i++) {
    const dy = Math.round((i * tilt * 3) / reach)
    a.set(cx - i, beamY - dy, C.gold4).set(cx + 1 + i, beamY + dy, C.gold3)
  }
  const ly = beamY - tilt * 3
  const ry = beamY + tilt * 3
  for (const [px, py, pan] of [
    [cx - reach, ly, WHITE],
    [cx + 1 + reach, ry, BLACK],
  ] as const) {
    a.vline(px, py + 1, 3, C.gold2)
    a.hline(px - 2, py + 4, 5, pan[1]).hline(px - 1, py + 5, 3, pan[2])
  }
  return finish(a)
}

const CANDLE = (a: Art, x: number, y: number, lit: boolean) => {
  a.vline(x, y - 3, 3, C.grey9)
    .set(x, y - 4, lit ? C.gold5 : C.gold4)
    .set(x, y - 5, lit ? C.grey9 : C.red5)
}

function whiteArch(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey8, C.grey7, C.grey6, C.grey5])
  const aw = clamp(w, 8, 26)
  const ax = cx + 1 - (aw >> 1)
  const ah = clamp(st * 6 + aw, aw, H - 4)
  a.rect(ax - 2, g - 2, aw + 4, 2, WHITE[1]).hline(ax - 2, g - 1, aw + 4, roof[2])
  arch(a, ax, g - 2, aw, ah - 2, aw >= 14 ? 3 : 2, C.grey9, C.grey8)
  a.rect(cx, g - ah - 1, 2, 2, roof[1])
  a.rect(cx - 1, g - 4, 4, 2, C.grey8)
  CANDLE(a, cx, g - 4, lit)
  return finish(a)
}

function archRow(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.grey8, C.grey7, C.grey6, C.grey5])
  const n = clamp(Math.floor((w + 1) / 7), 1, 6)
  const unit = Math.floor((w + 1) / n)
  const ah = clamp(st * 3 + 8, 8, H - 6)
  a.rect(x, g - ah, w, ah, C.grey9)
  a.hline(x, g - 1, w, C.grey8).vline(x + w - 1, g - ah, ah, C.grey8)
  const mid = Math.floor((n - 1) / 2)
  for (let k = 0; k < n; k++) {
    const ox = x + k * unit + 1
    const ow = unit - 2
    const oh = ah - 4
    const fill = k === mid ? (lit ? C.gold3 : C.grey5) : C.grey3
    for (let py = g - 1 - oh; py < g - 1; py++)
      for (let px = ox; px < ox + ow; px++) {
        const fx = px + 0.5 - (ox + ow / 2)
        const fy = g - 1 - oh + ow / 2 - (py + 0.5)
        if (fy > 0 && fx * fx + fy * fy > (ow / 2) * (ow / 2)) continue
        a.set(px, py, fill)
      }
    if (k === mid) CANDLE(a, ox + (ow >> 1), g - 1, lit)
  }
  a.rect(x - 1, g - ah - 2, w + 2, 2, roof[1]).hline(x - 1, g - ah - 2, w + 2, roof[0])
  a.set(cx, g - ah - 3, roof[2]).set(cx + 1, g - ah - 3, roof[2])
  return finish(a)
}

const RUIN: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const LIVE: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]

function slabField(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, [C.tan4, C.tan3, C.tan2, C.tan1])
  const n = clamp(Math.floor((w + 2) / 5), 2, 7)
  const sw = Math.max(3, Math.floor((w - (n - 1)) / n))
  const keep = wrap(look.variant >> 1, n)
  const tall = clamp(st * 5 + 8, 9, H - 4)
  for (let k = 0; k < n; k++) {
    const sx = x + k * (sw + 1)
    const sh = clamp(tall - wrap(k * 5 + look.variant, 4) * 3, 5, tall)
    const r = k === keep ? LIVE : RUIN
    block(a, sx, g - sh, sw, sh, r)
    a.set(sx + sw - 1, g - sh, 0)
    for (let y = g - sh + 2; y < g - 2; y += 3)
      if (k === keep) a.hline(sx + 1, y, sw - 2, lit ? C.gold5 : C.gold4)
      else a.set(sx + 1, y, C.grey2)
    if (k === keep) {
      a.rect(sx - 1, g - sh - 1, sw + 2, 2, roof[1]).hline(sx - 1, g - sh - 1, sw + 2, roof[0])
      a.set(sx - 1, g - sh + 1, roof[2]).set(sx + sw, g - sh + 1, roof[2])
      a.rect(sx + (sw >> 1), g - 3, 1, 3, C.tan1)
    }
  }
  return finish(a)
}

function lastTower(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.tan4, C.tan3, C.tan2, C.tan1])
  const tw = clamp(w - 4, 6, 18)
  const tx = flip ? x + w - tw : x
  const th = clamp(st * 6 + 12, 14, H - 2)
  block(a, tx, g - th, tw, th, RUIN)
  for (let i = 0; i < tw; i++) {
    const bite = wrap(i * 7 + look.variant, 5)
    for (let j = 0; j < bite; j++) a.set(tx + i, g - th + j, 0)
  }
  const floor = g - 6
  for (let y = g - th + 6; y < g - 8; y += 5) for (let i = 1; i + 1 < tw; i += 3) a.set(tx + i, y, C.grey2)
  a.rect(tx + 1, floor - 2, tw - 2, 3, C.grey1)
  for (let i = 1; i + 1 < tw; i += 3)
    a.set(tx + i, floor - 1, lit ? C.gold5 : C.gold4).set(tx + i + 1, floor - 1, C.gold3)
  a.hline(tx - 1, floor - 3, tw + 2, roof[1])
    .set(tx - 1, floor - 2, roof[2])
    .set(tx + tw, floor - 2, roof[2])
  const lx = flip ? tx - 6 : tx + tw
  for (let j = 0; j < 4; j++) a.hline(flip ? lx + j : lx, g - 1 - j, 6 - j, j === 3 ? roof[0] : C.grey4)
  a.rect(flip ? tx + 1 : tx + tw - 3, g - 3, 2, 3, C.tan1)
  return finish(a)
}

const DISH = [C.red4, C.gold4, C.green3, C.blue4, C.plum4, C.tan4, C.red5, C.blue5] as const

function longTable(a: Art, x: number, y: number, w: number, cloth: Ramp, k: number) {
  a.hline(x, y, w, cloth[0]).hline(x, y + 1, w, cloth[1])
  for (let i = 0; i < w; i += 2) a.set(x + i, y + 2, cloth[2])
  a.vline(x + 1, y + 2, 2, C.tan1).vline(x + w - 2, y + 2, 2, C.tan1)
  for (let i = 0; i < w; i++) if (wrap(i, 2) === 0) a.set(x + i, y - 1, DISH[wrap(i + k, DISH.length)])
}

function feastArch(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, [C.red4, C.red3, C.red2, C.red1])
  const aw = w + 4
  const ah = clamp(st * 4 + (aw >> 1) + 6, 12, H - 1)
  arch(a, x - 2, g, aw, ah, 3, C.grey9, C.grey1)
  longTable(a, x + 1, g - 5, w - 2, roof, look.variant)
  for (let i = 0; i < w - 4; i += 4) {
    const lx = x + 2 + i
    a.set(lx, g - ah + 6, lit ? C.gold5 : C.gold3)
  }
  return finish(a)
}

function feastHall(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, [C.red4, C.red3, C.red2, C.red1])
  const hh = clamp(st * 3 + 9, 10, H - 5)
  a.rect(x, g - hh, w, hh, C.grey1)
  a.rect(x, g - hh, w, 2, C.grey9)
  for (let i = 0; i + 1 < w; i += Math.max(4, Math.floor(w / 4)))
    a.vline(x + i, g - hh, hh, C.grey9).vline(x + i + 1, g - hh, hh, C.grey8)
  a.vline(x + w - 2, g - hh, hh, C.grey9).vline(x + w - 1, g - hh, hh, C.grey8)
  longTable(a, x + 1, g - 5, w - 2, [C.grey9, C.grey8, C.grey7, C.grey6], look.variant + 3)
  for (let i = 0; i < w; i++) a.set(x + i, g - hh + 2 + wrap(i, 2), DISH[wrap(i >> 1, DISH.length)])
  if (lit) for (let i = 3; i < w - 3; i += 5) a.set(x + i, g - hh + 5, C.gold5)
  for (let j = 0; j < 3; j++)
    a.hline(x - 1 + j, g - hh - 1 - j, w + 2 - 2 * j, j === 2 ? roof[0] : roof[j === 0 ? 2 : 1])
  return finish(a)
}

const DAUB = C.red3

function scrawl(a: Art, x: number, y: number, k: number, c: number) {
  if (wrap(k, 3) === 0)
    a.set(x, y, c)
      .set(x + 2, y, c)
      .set(x + 1, y + 1, c)
      .set(x, y + 2, c)
      .set(x + 2, y + 2, c)
  else if (wrap(k, 3) === 1) a.vline(x + 1, y, 2, c).set(x + 1, y + 3, c)
  else
    a.hline(x, y, 3, c)
      .set(x + 1, y + 1, c)
      .set(x + 1, y + 2, c)
}

function daubedSlab(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.red5, C.red4, C.red3, C.red2])
  const sw = clamp(w - 2, 7, 20)
  const sx = cx + 1 - (sw >> 1)
  const sh = clamp(st * 6 + 14, 14, H - 2)
  block(a, sx, g - sh, sw, sh, BLACK)
  a.hline(sx, g - sh, sw, C.grey4)
  let k = look.variant
  for (let y = g - sh + 3; y + 3 < g - 5; y += 5)
    for (let px = sx + 1 + wrap(y, 2); px + 2 < sx + sw - 1; px += 4, k++)
      scrawl(a, px, y, k, wrap(k, 2) ? roof[1] : wrap(k, 3) ? DAUB : C.grey9)
  for (let i = 1; i < sw - 1; i += 3) a.vline(sx + i, g - sh + 1, 1 + wrap(i, 3), DAUB)
  const dx = flip ? sx + 1 : sx + sw - 4
  a.rect(dx, g - 4, 3, 4, lit ? C.gold3 : C.grey0)
  return finish(a)
}

function slabTent(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, [C.red5, C.red4, C.red3, C.red2])
  const tw = clamp(w - 2, 7, 26)
  const th = clamp(Math.round(tw * 0.8) + st * 2, 7, H - 3)
  const mid = cx + 1
  for (let j = 0; j < th; j++) {
    const half = Math.max(1, Math.round(((j + 1) * tw) / (2 * th)))
    for (let i = -half; i < half; i++) {
      const plank = wrap(i + half, 4) === 0
      a.set(mid + i, g - th + j, plank ? C.grey0 : i < 0 ? BLACK[1] : BLACK[2])
    }
  }
  for (let j = 3; j < th - 2; j += 3) a.set(mid - 1 + wrap(j, 2), g - th + j, j % 2 ? roof[1] : C.grey9)
  a.rect(mid - 1, g - 4, 2, 4, lit ? C.gold3 : C.grey0)
  const px = flip ? x - 5 : x + w
  const ph = Math.min(10, th)
  a.vline(px + 2, g - ph, ph, C.tan1)
  a.rect(px, g - ph, 5, 4, C.tan4).hline(px, g - ph + 3, 5, C.tan2)
  a.vline(px + 2, g - ph + 1, 1, roof[2]).set(px + 2, g - ph + 2, roof[2])
  return finish(a)
}

const AGES: readonly Ramp[] = [
  [C.grey7, C.grey6, C.grey5, C.grey4],
  [C.red4, C.red3, C.red2, C.red1],
  [C.blue4, C.blue3, C.blue2, C.blue1],
  [C.tan3, C.tan2, C.tan1, C.tan0],
  [C.grey9, C.grey8, C.grey7, C.grey6],
]

function rampart(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, AGES[1])
  const layers = clamp(st + 1, 2, Math.min(AGES.length, Math.floor((H - 8) / 4)))
  let y = g
  for (let k = 0; k < layers; k++) {
    const inset = k
    const lh = k === 0 ? 5 : 4
    const r = AGES[k]
    block(a, x + inset, y - lh, w - 2 * inset, lh, r)
    for (let i = x + inset + 1 + wrap(k, 2) * 2; i < x + w - inset - 1; i += 4) a.set(i, y - 2, r[2])
    y -= lh
  }
  for (let i = 0; i < w - 2 * layers; i++)
    if (wrap(i, 3) < 2) a.set(x + layers + i, y - 1, AGES[layers % AGES.length][0])
  a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.grey0)
  const fx = flip ? x + layers : x + w - layers - 1
  a.vline(fx, y - 7, 6, C.grey3)
  a.rect(flip ? fx + 1 : fx - 3, y - 7, 3, 2, roof[1]).set(flip ? fx + 3 : fx - 3, y - 6, roof[2])
  return finish(a)
}

function bunkerKeep(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, AGES[1])
  const kw = clamp(Math.round(w * 0.55), 6, 16)
  const kx = cx + 1 - (kw >> 1)
  const kh = clamp(st * 5 + 9, 10, H - 6)
  const bh = Math.min(5, kh - 3)
  for (let j = 0; j < bh; j++) {
    a.hline(x - 2 + j, g - 1 - j, kx - x + 2 - j, C.tan2)
    a.hline(kx + kw, g - 1 - j, x + w + 2 - j - kx - kw, C.tan1)
  }
  block(a, kx, g - kh, kw, kh, AGES[0])
  for (let y = g - kh + 3; y < g - bh; y += 4) a.hline(kx + 1, y, kw - 2, AGES[2][2])
  for (let y = g - kh + 5; y < g - 2; y += 4) a.hline(kx + 2, y, kw - 4, lit ? C.gold4 : C.grey1)
  for (let i = 0; i < kw + 2; i++) if (wrap(i, 3) < 2) a.set(kx - 1 + i, g - kh - 1, AGES[1][1])
  a.hline(kx - 1, g - kh, kw + 2, AGES[3][1])
  a.vline(cx, g - kh - 7, 6, C.grey3)
  a.rect(cx + 1, g - kh - 7, 4, 2, roof[1]).set(cx + 1, g - kh - 6, roof[2])
  for (const [sx, sy] of [
    [x - 1, g - 3],
    [x + w - 2, g - 5],
  ] as const)
    a.set(sx, sy, C.grey3)
      .set(sx + 1, sy - 1, C.grey3)
      .set(sx + 2, sy, C.grey3)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  final_judgment: (look) => pick(look, [blackGate, scaleHouse])(look),
  quiet_end: (look) => pick(look, [whiteArch, archRow])(look),
  last_survivors: (look) => pick(look, [slabField, lastTower])(look),
  end_feast: (look) => pick(look, [feastArch, feastHall])(look),
  doomsayers: (look) => pick(look, [daubedSlab, slabTent])(look),
  refusal: (look) => pick(look, [rampart, bunkerKeep])(look),
}
