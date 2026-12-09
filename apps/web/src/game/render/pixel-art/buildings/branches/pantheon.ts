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

function pediment(a: Art, x: number, base: number, w: number, r: Ramp, hmax: number): number {
  const h = clamp(Math.ceil(w / 4), 2, hmax)
  const mid = x + (w >> 1)
  for (let j = 0; j < h; j++) {
    const half = Math.max(1, Math.round(((j + 1) * w) / (2 * h)))
    for (let i = -half; i < half; i++) {
      const px = mid + i
      if (px < x || px >= x + w) continue
      a.set(px, base - h + j, j === 0 ? r[0] : j === h - 1 ? r[3] : i < 0 ? r[1] : r[2])
    }
  }
  return h
}

function column(a: Art, x: number, top: number, h: number, r: Ramp) {
  a.vline(x, top, h, r[0]).vline(x + 1, top, h, r[2])
}

function steps(a: Art, x: number, g: number, w: number, n: number, r: Ramp) {
  for (let j = 0; j < n; j++)
    a.hline(x - n + j + 1, g - 1 - j, w + 2 * (n - j - 1), j === n - 1 ? r[0] : r[1])
}

const MARBLE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const DARK_STONE: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]

function barredTemple(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, DARK_STONE)
  const ph = clamp(st, 1, 3)
  steps(a, x, g, w, ph, MARBLE)
  const rh = clamp(Math.ceil((w + 2) / 4), 2, 8)
  const colH = clamp(st * 5 + 4, 6, H - ph - rh - 3)
  const top = g - ph - colH
  a.rect(x, top, w, colH, lit ? C.red1 : C.grey1)
  for (let i = 0; i + 1 < w; i += 4) column(a, x + i, top, colH, MARBLE)
  for (let i = 2; i < w - 1; i += 4) a.vline(x + i, top, colH, C.grey5)
  a.hline(x, top + 2, w, C.grey5).hline(x, g - ph - 3, w, C.grey5)
  a.rect(cx, g - ph - 5, 2, 2, C.gold4)
    .set(cx, g - ph - 6, C.gold3)
    .set(cx + 1, g - ph - 6, C.gold3)
  a.set(cx, g - ph - 4, C.gold2)
  a.rect(x - 1, top - 2, w + 2, 2, C.grey8).hline(x - 1, top - 1, w + 2, C.grey6)
  pediment(a, x - 1, top - 2, w + 2, roof, rh)
  return finish(a)
}

function cagedIdol(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DARK_STONE)
  const bh = clamp(st * 3 + 3, 5, (H >> 1) - 2)
  a.rect(x, g - bh, w, bh, MARBLE[1]).rect(x + w - 2, g - bh, 2, bh, MARBLE[2])
  a.hline(x, g - bh, w, C.gold4).hline(x, g - 1, w, MARBLE[3])
  const dx = flip ? x + 1 : x + w - 4
  a.rect(dx, g - 4, 3, 4, C.grey1).vline(dx + 1, g - 4, 4, C.grey5)
  const cw = clamp(w - 4, 6, 18)
  const ch = clamp(st * 4 + 6, 7, H - bh - 4)
  const cx0 = cx + 1 - (cw >> 1)
  const base = g - bh
  const ih = clamp(ch - 3, 4, 10)
  a.rect(cx0, base - ch, cw, ch, lit ? C.red2 : C.red1)
  a.rect(cx, base - ih, 2, ih, C.gold4).vline(cx + 1, base - ih, ih, C.gold3)
  a.hline(cx - 1, base - ih + 2, 4, C.gold4).rect(cx, base - ih - 1, 2, 2, C.gold5)
  if (lit) a.set(cx, base - ih - 1, C.grey9)
  for (let i = 0; i < cw; i += 3) a.vline(cx0 + i, base - ch, ch, C.grey7)
  a.vline(cx0 + cw - 1, base - ch, ch, C.grey6)
  a.hline(cx0, base - 1, cw, C.grey6).hline(cx0, base - ch, cw, C.grey6)
  a.rect(cx0 - 1, base - ch - 2, cw + 2, 2, roof[1]).hline(cx0 - 1, base - ch - 2, cw + 2, roof[0])
  a.set(cx, base - ch - 3, roof[2]).set(cx + 1, base - ch - 3, roof[2])
  return finish(a)
}

const PASTEL: Ramp = [C.red5, C.plum4, C.plum3, C.plum2]
const FOOD = [C.red3, C.green3, C.gold4, C.plum3, C.red5, C.green4] as const

function feast(a: Art, x: number, y: number, w: number, k: number) {
  a.hline(x, y, w, C.tan3).hline(x, y + 1, w, C.tan1)
  for (let i = 1; i < w - 1; i += 3) a.set(x + i, y + 2, C.tan1)
  for (let i = 0; i < w; i++) if (wrap(i + k, 3) !== 2) a.set(x + i, y - 1, FOOD[wrap(i + k, FOOD.length)])
}

function openPavilion(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, PASTEL)
  steps(a, x, g, w, 2, MARBLE)
  const rh = clamp(Math.ceil((w + 2) / 4), 2, 8)
  const colH = clamp(st * 4 + 6, 8, H - rh - 5)
  const top = g - 2 - colH
  a.rect(x, top, w, colH, lit ? C.gold5 : C.blue5)
  a.hline(x, top + colH - 1, w, C.green4)
  const n = Math.max(2, Math.floor(w / 6) + 1)
  for (let k = 0; k < n; k++) column(a, Math.round(x + (k * (w - 2)) / (n - 1)), top, colH, MARBLE)
  feast(a, x + 2, g - 5, w - 4, look.variant)
  a.rect(x - 1, top - 2, w + 2, 2, C.grey9).hline(x - 1, top - 1, w + 2, C.gold4)
  for (let i = 0; i < w + 2; i += 2) a.set(x - 1 + i, top, i % 4 ? C.green3 : C.plum4)
  pediment(a, x - 1, top - 2, w + 2, roof, rh)
  a.set(cx, top - rh - 2, C.gold5).set(cx + 1, top - rh - 2, C.gold4)
  return finish(a)
}

function feastTerrace(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, PASTEL)
  const tiers = clamp(st, 1, Math.min(Math.floor((H - 2) / 9), Math.floor((w - 8) / 6) + 1))
  let base = g
  for (let k = 0; k < tiers; k++) {
    const tw = w - k * 6
    const tx = x + k * 3
    a.rect(tx, base - 2, tw, 2, MARBLE[1]).hline(tx, base - 1, tw, MARBLE[3])
    feast(a, tx + 1, base - 4, tw - 2, k + look.variant)
    a.vline(tx, base - 8, 6, MARBLE[2]).vline(tx + tw - 1, base - 8, 6, MARBLE[2])
    for (let i = 0; i < tw; i++) a.set(tx + i, base - 9, (i >> 1) % 2 ? roof[1] : C.grey9)
    for (let i = 0; i < tw; i += 2) a.set(tx + i, base - 8, (i >> 1) % 2 ? roof[2] : C.grey8)
    if (lit) a.set(tx + (tw >> 1), base - 7, C.gold5)
    base -= 9
  }
  return finish(a)
}

const SOOT: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const BURNT_MARBLE: Ramp = [C.grey8, C.grey7, C.grey6, C.grey4]

function crackedDome(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SOOT)
  const wh = clamp(st * 4 + 4, 6, (H >> 1) - 1)
  a.rect(x, g - wh, w, wh, BURNT_MARBLE[1]).rect(x + w - 2, g - wh, 2, wh, BURNT_MARBLE[2])
  for (let i = 1; i + 1 < w; i += 4) column(a, x + i, g - wh + 1, wh - 1, BURNT_MARBLE)
  a.hline(x - 1, g - wh - 1, w + 2, BURNT_MARBLE[0])
  const r = clamp((w >> 1) + 1, 4, 14)
  const dh = Math.min(r, H - wh - 2)
  const mid = x + (w >> 1)
  for (let j = 0; j < dh; j++) {
    const dy = r - j - 0.5
    const half = Math.round(Math.sqrt(Math.max(0, r * r - dy * dy)))
    for (let i = -half; i < half; i++) {
      const t = (i + half) / (2 * half)
      a.set(mid + i, g - wh - 2 - (dh - 1 - j), t < 0.3 ? roof[0] : t < 0.7 ? roof[1] : roof[2])
    }
  }
  const dir = flip ? -1 : 1
  const br = Math.max(2, Math.round(r * 0.45))
  const bcx = mid + dir * Math.round(r * 0.6) - (dir < 0 ? 1 : 0)
  const bcy = g - wh - 2 - dh + Math.round(dh * 0.15)
  const dome = g - wh - 2
  for (let j = -br - 1; j <= br + 1; j++)
    for (let i = -br - 1; i <= br + 1; i++) {
      const y = bcy + j
      if (y > dome || !a.get(bcx + i, y)) continue
      const d = Math.hypot(i, j)
      if (d <= br) a.set(bcx + i, y, 0)
      else if (d <= br + 1.2) a.set(bcx + i, y, C.grey1)
    }
  let px = mid - dir
  for (let y = g - wh - 1 - dh; y < g - 1; y++) {
    px += wrap(y, 3) === 0 ? dir : wrap(y, 3) === 1 ? -dir : 0
    a.set(px, y, C.grey1)
  }
  a.rect(x + 1, g - 3, 3, 2, C.grey2).set(x + w - 3, g - wh + 2, C.grey2)
  const fx = flip ? x - 6 : x + w + 1
  a.rect(fx, g - 3, 5, 3, BURNT_MARBLE[1])
    .hline(fx, g - 3, 5, BURNT_MARBLE[0])
    .vline(fx + 4, g - 3, 3, C.grey4)
  if (lit) a.set(x + 2, g - 4, C.red5)
  return finish(a)
}

function brokenColonnade(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SOOT)
  a.hline(x - 1, g - 1, w + 2, BURNT_MARBLE[2]).hline(x, g - 2, w, BURNT_MARBLE[0])
  const tall = clamp(st * 5 + 8, 10, H - 4)
  const n = Math.max(2, Math.floor(w / 5) + 1)
  let hiX = x
  for (let k = 0; k < n; k++) {
    const cxk = Math.round(x + (k * (w - 2)) / (n - 1))
    const h = k === (flip ? n - 1 : 0) ? tall : clamp(tall - 3 - wrap(k * 7 + look.variant, 5) * 2, 3, tall)
    column(a, cxk, g - 2 - h, h, BURNT_MARBLE)
    a.set(cxk + wrap(k, 2), g - 3 - h, BURNT_MARBLE[1]).set(cxk, g - 2 - h, C.grey3)
    a.set(cxk + 1, g - 4, C.grey2)
    if (h === tall) hiX = cxk
  }
  const lw = clamp((w >> 1) + 1, 4, 12)
  const dir = flip ? -1 : 1
  for (let j = 0; j < lw; j++) {
    const lx = hiX + dir * (2 + j)
    const ly = g - 2 - tall + Math.round((j * (tall - 2)) / lw)
    a.vline(lx, ly, g - 2 - ly, j === 0 ? roof[0] : roof[1]).set(lx, ly, roof[2])
  }
  const bx = flip ? x + w : x - 6
  a.rect(bx, g - 2, 6, 2, BURNT_MARBLE[1]).hline(bx, g - 2, 6, BURNT_MARBLE[0])
  if (lit) a.set(hiX + dir * 3, g - 3, C.gold5)
  return finish(a)
}

const MOTLEY = [C.red4, C.gold4, C.green3, C.blue4, C.plum3] as const

function jesterBall(a: Art, mid: number, g: number, w: number): number {
  const br = clamp(Math.round(w / 7), 2, 4)
  for (let j = 0; j < br * 2; j++)
    for (let i = -br; i < br; i++) {
      const dx = i + 0.5
      const dy = j - br + 0.5
      if (dx * dx + dy * dy > br * br) continue
      a.set(mid + i, g - 1 - j, i < 0 === j < br ? MOTLEY[0] : MOTLEY[1])
    }
  return br
}

function invertedTemple(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.plum4, C.plum3, C.plum2, C.plum1])
  const ph = clamp(Math.ceil((w + 2) / 4), 3, 8)
  const mid = x + (w >> 1)
  const br = jesterBall(a, mid, g, w)
  const tip = g - br * 2
  for (let j = 0; j < ph; j++) {
    const half = Math.max(1, Math.round(((j + 1) * (w + 2)) / (2 * ph)))
    for (let i = -half; i < half; i++) {
      const edge = i === -half || i === half - 1 || j === ph - 1
      a.set(mid + i, tip - 1 - j, edge ? C.grey9 : i < 0 ? roof[1] : roof[2])
    }
  }
  const base = tip - ph
  a.rect(x - 1, base - 2, w + 2, 2, C.grey9).hline(x - 1, base - 1, w + 2, C.gold4)
  const colH = clamp(st * 4 + 5, 6, H - ph - br * 2 - 8)
  const top = base - 2 - colH
  a.rect(x, top, w, colH, C.grey6)
  const n = Math.max(2, Math.floor(w / 5) + 1)
  for (let k = 0; k < n; k++) {
    const c = MOTLEY[wrap(k + look.variant, MOTLEY.length)]
    const px = Math.round(x + (k * (w - 2)) / (n - 1))
    a.vline(px, top, colH, c).vline(px + 1, top, colH, C.grey9)
  }
  a.rect(cx, top, 2, 4, C.tan2).set(cx + 1, top + 2, C.gold5)
  if (w >= 12) a.rect(cx - 3, top + colH - 4, 2, 2, lit ? C.gold5 : C.blue2)
  for (let j = 0; j < 3; j++) a.hline(x - 1 - j, top - 1 - j, w + 2 + 2 * j, j === 2 ? C.grey9 : C.grey8)
  return finish(a)
}

function topsyBowl(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, [C.plum4, C.plum3, C.plum2, C.plum1])
  const r = clamp((w >> 1) + 1, 4, 12)
  const bh = Math.min(r - 1, (H >> 1) - 3)
  const mid = x + (w >> 1)
  const br = jesterBall(a, mid, g, w)
  const top = g - br * 2 - bh
  for (let j = 0; j < bh; j++) {
    const dy = (j + 0.5) / bh
    const half = Math.max(1, Math.round(r * Math.sqrt(Math.max(0, 1 - dy * dy))))
    for (let i = -half; i < half; i++) {
      const band = wrap((i + half) >> 1, 2)
      a.set(mid + i, top + j, band ? roof[1] : MOTLEY[wrap(((i + half) >> 2) + look.variant, MOTLEY.length)])
    }
  }
  a.hline(mid - r, top - 1, r * 2, C.grey9)
  const colH = clamp(st * 4 + 4, 5, H - bh - br * 2 - 6)
  const ctop = top - 1 - colH
  const n = Math.max(2, Math.floor((r * 2 - 2) / 5) + 1)
  for (let k = 0; k < n; k++) {
    const px = Math.round(mid - r + 1 + (k * (r * 2 - 4)) / (n - 1))
    a.vline(px, ctop, colH, MOTLEY[wrap(k + 2, MOTLEY.length)]).vline(px + 1, ctop, colH, C.grey8)
  }
  a.rect(mid - r, ctop - 2, r * 2, 2, C.grey9).hline(mid - r, ctop - 1, r * 2, C.gold4)
  a.vline(cx, ctop - 2, 1, C.gold4)
    .hline(cx - 2, ctop + 1, 2, roof[2])
    .set(cx - 2, ctop + 2, roof[3])
  a.set(cx + 2, ctop + 2, lit ? C.gold5 : C.red4)
  return finish(a)
}

const FADED: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const MOSS = [C.green3, C.green2, C.green1] as const

function mossShrine(look: Look): Art {
  const { a, w, x, g, cx, st, H, flip } = site(look)
  const roof = roofOf(look, FADED)
  const sw = clamp(w - 2, 6, 24)
  const sx = cx + 1 - (sw >> 1)
  steps(a, sx, g, sw, 1, FADED)
  const rh = clamp(Math.ceil((sw + 2) / 4), 2, 6)
  const colH = clamp(st * 4 + 5, 6, H - rh - 10)
  const top = g - 1 - colH
  a.rect(sx, top, sw, colH, C.grey3)
  for (let i = 0; i + 1 < sw; i += 4) {
    column(a, sx + i, top, colH, FADED)
    for (let y = top + wrap(i, 3); y < g - 1; y += 3) a.set(sx + i + wrap(y, 2), y, MOSS[1])
  }
  a.rect(sx - 1, top - 2, sw + 2, 2, FADED[1])
  pediment(a, sx - 1, top - 2, sw + 2, roof, rh)
  for (let i = 0; i < sw + 2; i += 3) a.set(sx - 1 + i, top - 2, MOSS[0]).set(sx + i, top - 1, MOSS[1])
  const tx = flip ? sx + sw - 3 : sx + 2
  const th = Math.max(2, Math.min(4, H - colH - rh - 9))
  const ty = top - rh - th
  a.rect(tx, ty, 2, th + 1, C.tan1).vline(tx + 1, ty, th + 1, C.tan0)
  a.set(tx - 1, top - rh, C.tan1).set(tx + 2, top - rh, C.tan0)
  const cy = ty - 3
  for (let j = -3; j <= 3; j++)
    for (let i = -4; i <= 5; i++) {
      const dx = i - 0.5
      if ((dx * dx) / 20 + (j * j) / 10 > 1) continue
      a.set(tx + i, cy + j, j < -1 || i < -1 ? MOSS[0] : dx + j > 3 ? MOSS[2] : MOSS[1])
    }
  a.set(tx - 2, cy - 1, C.green4).set(tx, cy - 2, C.green4)
  const ax = flip ? x - 5 : x + w + 1
  a.rect(ax, g - 3, 4, 3, FADED[2])
    .hline(ax, g - 3, 4, FADED[0])
    .set(ax + 1, g - 4, C.grey4)
  return finish(a)
}

function swallowedTemple(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, FADED)
  const mw = w + 4
  const mh = clamp(st * 5 + 10, 10, H - 2)
  const mx = x - 2
  for (let j = 0; j < mh; j++) {
    const t = j / mh
    const half = Math.round((mw / 2) * Math.sqrt(Math.max(0.15, 1 - (1 - t) * (1 - t))))
    const m = mx + (mw >> 1)
    for (let i = -half; i < half; i++)
      a.set(m + i, g - mh + j, i < -half / 3 ? MOSS[0] : wrap(i * 3 + j * 5, 7) === 0 ? MOSS[2] : MOSS[1])
  }
  const pw = clamp(w - 4, 6, 18)
  const px = cx + 1 - (pw >> 1)
  const colH = clamp(mh - 8, 4, 14)
  const top = g - 1 - colH
  a.rect(px + 2, top, pw - 4, colH, lit ? C.gold2 : C.grey2)
  column(a, px, top, colH, FADED)
  column(a, px + pw - 2, top, colH, FADED)
  a.rect(px - 1, top - 2, pw + 2, 2, FADED[1])
  pediment(a, px - 1, top - 2, pw + 2, roof, 4)
  a.set(px + 1, top - 2, MOSS[0])
    .set(px + pw - 3, top - 1, MOSS[0])
    .set(px, top + 2, MOSS[0])
  a.hline(px - 1, g - 1, pw + 2, FADED[2])
  return finish(a)
}

const WAX: Ramp = [C.tan5, C.gold5, C.tan4, C.tan3]

function seal(a: Art, x: number, y: number) {
  a.rect(x, y, 3, 3, C.red3)
    .set(x + 2, y + 2, C.red2)
    .set(x + 1, y + 1, C.gold4)
    .set(x, y, C.red4)
}

function waxSealed(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, WAX)
  steps(a, x, g, w, 2, MARBLE)
  const rh = clamp(Math.ceil((w + 2) / 4), 2, 8)
  const colH = clamp(st * 5 + 4, 8, H - rh - 5)
  const top = g - 2 - colH
  a.rect(x, top, w, colH, WAX[0]).rect(x + w - 2, top, 2, colH, WAX[2])
  for (let i = 0; i + 1 < w; i += 4) column(a, x + i, top, colH, MARBLE)
  a.rect(x - 1, top - 2, w + 2, 2, C.grey9).hline(x - 1, top - 1, w + 2, C.grey8)
  for (let i = 1; i < w; i += 2) a.vline(x + i, top, 1 + wrap(i * 5 + look.variant, 4), WAX[1])
  seal(a, cx, g - 6)
  a.hline(x + 2, g - 3, w - 4, C.red2)
  for (const sx of [x + 1, x + w - 2]) a.vline(sx, g - 4, 2, C.grey9).set(sx, g - 5, lit ? C.gold5 : C.red5)
  pediment(a, x - 1, top - 2, w + 2, roof, rh)
  return finish(a)
}

function sealedTholos(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, WAX)
  const tw = clamp(w - 2, 6, 22)
  const tx = cx + 1 - (tw >> 1)
  const rh = clamp(tw >> 2, 2, 6)
  const th = clamp(st * 5 + 5, 7, H - rh - 4)
  for (let i = 0; i < tw; i++) {
    const t = i / (tw - 1)
    a.vline(tx + i, g - th, th, t < 0.25 ? MARBLE[0] : t < 0.7 ? MARBLE[2] : MARBLE[3])
  }
  for (let y = g - th + 2; y < g - 1; y += 4)
    for (let i = 0; i < tw; i++) if (wrap(i - y, 6) < 3) a.set(tx + i, y, C.grey9).set(tx + i, y + 1, C.grey8)
  for (let y = g - th + 3, k = 0; y < g - 4; y += 4, k++)
    seal(a, tx + 1 + wrap(k * 5, Math.max(1, tw - 4)), y)
  a.rect(cx, g - 4, 2, 4, WAX[2]).vline(cx + 1, g - 4, 4, WAX[3])
  for (let j = 0; j < rh; j++) {
    const half = Math.max(1, Math.round(((j + 1) * (tw + 2)) / (2 * rh)))
    for (let i = -half; i < half; i++)
      a.set(cx + 1 + i, g - th - rh + j, j === 0 ? roof[0] : i < 0 ? roof[1] : roof[2])
  }
  a.set(cx, g - th - rh - 1, C.gold4).set(cx + 1, g - th - rh - 1, C.gold3)
  a.set(tx - 2, g - 2, C.grey9).set(tx - 2, g - 3, lit ? C.gold5 : C.red5)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  jealous_gods: (look) => pick(look, [barredTemple, cagedIdol])(look),
  golden_age: (look) => pick(look, [openPavilion, feastTerrace])(look),
  twilight_of_gods: (look) => pick(look, [crackedDome, brokenColonnade])(look),
  trickster_reign: (look) => pick(look, [invertedTemple, topsyBowl])(look),
  forgotten_gods: (look) => pick(look, [mossShrine, swallowedTemple])(look),
  god_plague: (look) => pick(look, [waxSealed, sealedTholos])(look),
}
