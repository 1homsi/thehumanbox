import { Art, C, ROOF, WALL, finish, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'

export const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

const RISE: Record<string, number> = {
  Hut: 7,
  House: 10,
  TownHouse: 20,
  Manor: 13,
  Apartment: 34,
  Skyscraper: 38,
}
const TALL = new Set(['TownHouse', 'Apartment', 'Skyscraper'])

export function ground(look: Look) {
  const w = Math.max(12, look.fw * 8 - 2)
  const a = new Art(Math.max(look.fw * 8, w) + 20, look.fh * 8 + 34)
  const x = (a.w - w) >> 1
  const g = a.h - 3
  const h = Math.min(RISE[look.kind] ?? 10, look.fh * 8 + 4)
  return {
    a,
    tone: accent(look),
    w,
    x,
    g,
    h,
    cx: x + (w >> 1) - 1,
    tall: TALL.has(look.kind),
    lit: isLit(look),
    flip: side(look) === 0,
  }
}

export function shell(a: Art, cx: number, base: number, hw: number, h: number, r: Ramp) {
  for (let j = 0; j < h; j++) {
    const dy = (h - j - 0.5) / h
    const half = Math.max(1, Math.round(hw * Math.sqrt(1 - dy * dy)))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      a.set(cx + i, base - h + j, j === 0 || u < 0.25 ? r[0] : u < 0.62 ? r[1] : u < 0.85 ? r[2] : r[3])
    }
  }
}

export function disc(a: Art, cx: number, cy: number, r: number, c: number) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) if (i * i + j * j <= r * r + r) a.set(cx + i, cy + j, c)
}

export function topOf(a: Art, x: number, from: number, to: number) {
  let y = from
  while (y < to && !a.get(x, y)) y++
  return y
}

export function puff(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) a.set(x + (k % 2), y - k * 2, k % 2 ? C.grey8 : C.grey7)
}

const CONC: Ramp = WALL.concrete
const KHAKI: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const DRAB: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const TURQ: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const PINK: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const OLIVE: Ramp = [C.green3, C.green2, C.green1, C.green0]
const LEAD: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const LEAD_ROOF: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const TOWER: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const SNOW: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]

const HATCH = rows('hatch', 'yooy')
const SIGN = rows('sign', 'yyyyy', '.yky.', '..y..')
const BURST = rows('burst', 'y.y.y', '.yYy.', 'yYYYy', '.yYy.', 'y.y.y')
const MANNEQUIN = rows('mannequin', '.h.', 'hhh', '.h.', 'h.h')
const ATOM = rows('atom', '.l.', 'lil', '.l.')

function wedge(a: Art, edge: number, g: number, eh: number, dir: number) {
  const start = (j: number) => Math.floor((j * 4) / eh)
  for (let j = 0; j < eh; j++)
    for (let i = start(j); i <= 5; i++) {
      const top = j === eh - 1 || i < start(j + 1)
      a.set(edge - dir * 3 + dir * i, g - 1 - j, top ? C.green3 : (i + j) & 1 ? C.tan1 : C.tan2)
    }
}

function blastDoor(a: Art, cx: number, cy: number, r: number) {
  disc(a, cx, cy, r, C.grey4)
  for (let j = -r - 1; j <= r + 1; j++)
    for (let i = -r - 1; i <= r + 1; i++) {
      const d = i * i + j * j
      if (d > r * r - r && d <= r * r + r) a.set(cx + i, cy + j, (i + j) & 1 ? C.gold4 : C.grey1)
    }
  a.hline(cx - 1, cy, 3, C.grey7)
    .vline(cx, cy - 1, 3, C.grey7)
    .set(cx, cy, C.grey8)
}

function buriedDome(look: Look): Art {
  const { a, w, g, h, cx, lit, flip, tone } = ground(look)
  const hw = (w >> 1) - 1
  const sh = h + 4
  shell(a, cx, g, hw, sh, CONC)
  for (let y = g - sh + 4; y < g - 6; y += 6)
    for (let i = -hw + 3; i < hw - 2; i += 5)
      if (a.get(cx + i - 1, y) && a.get(cx + i + 2, y)) a.hline(cx + i, y, 2, lit ? C.gold4 : C.grey3)
  const bh = Math.max(3, Math.round(sh * 0.35))
  for (let j = 0; j < bh; j++) {
    const half = hw - 1 + ((bh - j) >> 1)
    const y = g - bh + j
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, y, j === 0 ? C.green3 : j === 1 ? C.green2 : (i + j) % 3 ? C.tan2 : C.tan1)
  }
  const dr = h >= 20 ? 4 : h >= 10 ? 3 : 2
  blastDoor(a, cx, g - dr - 1, dr)
  const vx = cx + (flip ? -1 : 1) * Math.round(hw * 0.5)
  const vy = topOf(a, vx, 0, g)
  a.vline(vx, vy - 3, 3, C.grey5)
    .hline(vx - 1, vy - 4, 3, C.grey6)
    .set(vx, vy - 5, lit ? C.gold5 : tone[0])
  return finish(a)
}

function pillbox(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const bw = w - 4
  const bx = x + 2
  const tiers = tall ? 3 : 1
  const th = Math.round(h / tiers)
  for (let k = 0; k < tiers; k++) {
    const inset = k * 4
    const tw = bw - inset * 2
    const ty = g - th * (k + 1)
    wall(a, bx + inset, ty, tw, th, CONC, false)
    a.hline(bx + inset, ty, tw, C.grey9)
      .set(bx + inset, ty, 0)
      .set(bx + inset + tw - 1, ty, 0)
    for (let i = bx + inset + 2; i < bx + inset + tw - 4; i += 5)
      a.hline(i, ty + 2, 3, lit ? C.gold4 : C.grey2)
    const vx = flip ? bx + inset + 2 : bx + inset + tw - 4
    a.vline(vx + 1, ty - 2, 2, C.grey5).hline(vx, ty - 3, 3, C.grey6)
  }
  wedge(a, bx, g, Math.max(3, Math.round(th * 0.6)), 1)
  wedge(a, bx + bw - 1, g, Math.max(3, Math.round(th * 0.6)), -1)
  const dw = w >= 20 ? 4 : 2
  const dh = Math.min(6, th - 2)
  const dx = x + (w >> 1) - (dw >> 1)
  a.rect(dx, g - dh, dw, dh, C.grey3).vline(dx + dw - 1, g - dh, dh, C.grey2)
  for (let i = -1; i <= dw; i++) a.set(dx + i, g - dh - 1, (i & 1) === 0 ? C.gold4 : C.grey1)
  a.set(dx + (dw >> 1), g - (dh >> 1) - 1, lit ? C.gold5 : tone[0])
  return finish(a)
}

function tractUnit(a: Art, ux: number, base: number, uw: number, lit: boolean, door: number, roof: Ramp) {
  const wh = 5
  wall(a, ux, base - wh, uw, wh, KHAKI, false)
  const half = uw >> 1
  gable(a, ux + half - 1, base - wh - Math.ceil(half / 2) - 1, half, roof, KHAKI, 2, true, 1)
  a.rect(ux + 2, base - 4, 2, 2, lit ? C.gold5 : C.blue2)
  a.rect(ux + uw - 4, base - 4, 2, 4, door)
}

function tractRow(look: Look): Art {
  const { a, w, x, g, h, lit } = ground(look)
  const [door] = accent(look)
  const k = Math.max(1, Math.floor((w + 2) / 12))
  const uw = 10
  const gap = Math.floor((w - k * uw) / (k + 1))
  const floors = Math.max(1, Math.floor(h / 9))
  for (let f = 0; f < floors; f++) {
    const base = g - 2 - f * 10
    if (f > 0) a.hline(x, base, w, C.grey7).hline(x, base + 1, w, C.grey5)
    for (let u = 0; u < k; u++)
      tractUnit(a, x + gap + u * (uw + gap), base, uw, lit, door, roofOf(look, DRAB))
  }
  a.hline(x - 1, g - 2, w + 2, C.green3).hline(x - 1, g - 1, w + 2, C.green2)
  for (let u = 0; u < k; u++) a.stamp(HATCH, x + gap + u * (uw + gap) + 1, g - 2, { y: C.gold4, o: C.grey2 })
  return finish(a)
}

function ranchShelter(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const bw = Math.max(10, Math.round(w * 0.64))
  const bx = flip ? x + w - bw : x
  const bh = tall ? h : Math.max(5, h - 3)
  wall(a, bx, g - 1 - bh, bw, bh, KHAKI, false)
  slabRoof(a, bx - 1, g - 3 - bh, bw + 2, 3, roofOf(look, DRAB), 1, false)
  for (let y = g - bh + 1; y < g - 3; y += 5)
    for (let i = bx + 2; i < bx + bw - 3; i += 4) a.rect(i, y, 2, 2, lit ? C.gold5 : C.blue2)
  a.rect(bx + (bw >> 1) - 1, g - 5, 2, 4, accent(look)[0])
  a.hline(x - 1, g - 1, w + 2, C.green2)
  const lx = flip ? x : bx + bw + 1
  const lw = w - bw - 1
  a.hline(lx, g - 2, lw, C.green3)
  const hx = lx + 1
  a.hline(hx, g - 2, 4, C.grey2)
    .set(hx, g - 2, C.gold4)
    .set(hx + 3, g - 2, C.gold4)
  for (let j = 0; j < 3; j++) a.set(hx + 3 + j, g - 3 - j, C.gold3)
  const px = flip ? x + 1 : x + w - 3
  const ph = Math.min(bh + 2, 9)
  a.vline(px + 2, g - 1 - ph, ph, C.grey5)
  a.stamp(SIGN, px, g - 4 - ph, { y: C.gold4, k: C.grey1 })
  return finish(a)
}

function lens(a: Art, cx: number, cy: number, hw: number, hh: number, lit: boolean) {
  for (let j = -hh; j <= hh; j++) {
    const t = j / (hh + 0.6)
    const half = Math.max(2, Math.round(hw * Math.sqrt(1 - t * t)))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      const r = j < 0 ? TURQ : PINK
      let c = u < 0.3 ? r[0] : u < 0.7 ? r[1] : r[2]
      if (j === 0) c = i % 3 === 0 ? C.grey9 : lit ? C.gold5 : C.blue2
      a.set(cx + i, cy + j, c)
    }
  }
}

function burst(a: Art, x: number, y: number, lit: boolean) {
  a.stamp(BURST, x - 2, y - 2, { y: lit ? C.gold5 : C.gold4, Y: C.red4 })
}

function saucerHouse(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const hw = Math.min(w >> 1, 14)
  const hh = tall ? 4 : w >= 20 ? 3 : 2
  const cy = g - h - 1
  a.rect(cx, cy, 2, g - cy, C.grey8).vline(cx + 1, cy, g - cy, C.grey6)
  a.hline(cx - 2, g - 1, 6, C.grey7).hline(cx - 1, g - 2, 4, tone[0])
  if (tall) {
    lens(a, cx, g - (h >> 1), Math.max(6, hw - 4), 3, lit)
    lens(a, cx, g - (h >> 2) * 3 - 2, Math.max(5, hw - 6), 2, lit)
  }
  lens(a, cx, cy, hw, hh, lit)
  a.vline(cx, cy - hh - 4, 4, C.grey6)
  burst(a, cx, cy - hh - 6, lit)
  return finish(a)
}

function foldedPlate(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const bh = tall ? h : Math.max(6, h - 2)
  wall(a, x, g - bh, w, bh, WALL.white, false)
  for (let y = g - bh + 1; y < g - 2; y += 6) {
    a.rect(x + 1, y, w - 2, 3, lit ? C.gold4 : C.blue4).hline(x + 1, y, w - 2, lit ? C.gold5 : C.blue5)
    for (let i = x + 4; i < x + w - 2; i += 5) a.vline(i, y, 3, C.grey9)
    a.hline(x - 1, y + 3, w + 2, C.plum4)
  }
  for (let i = -1; i <= w; i++) {
    const p = (i + 1) % 6
    const rise = p < 3 ? p : 6 - p
    const face = p < 3 ? TURQ : PINK
    for (let j = 0; j <= rise; j++) a.set(x + i, g - bh - 1 - j, j === rise ? face[0] : face[1])
    a.set(x + i, g - bh, C.grey7)
  }
  const fx = flip ? x - 1 : x + w - 2
  const fh = Math.min(8, 4 + (bh >> 2))
  for (let j = 0; j < fh; j++)
    a.hline(fx - (flip ? 0 : 0), g - bh - 2 - j, j < fh - 2 ? 3 : 2, j % 2 ? C.red3 : C.red4)
  burst(a, fx + 1, g - bh - fh - 4, lit)
  const dx = flip ? x + w - 5 : x + 2
  a.rect(dx, g - 4, 3, 4, tone[1]).set(dx + 2, g - 2, C.gold5)
  return finish(a)
}

function frameStuds(a: Art, x: number, base: number, w: number, fh: number, seed: number) {
  for (let i = 0; i < w; i += 3) {
    if ((i * 7 + seed * 3) % 11 === 0) continue
    const broken = (i * 5 + seed) % 7 === 0 ? fh >> 1 : 0
    a.vline(x + i, base - fh + broken, fh - broken, (i + seed) % 2 ? C.grey2 : C.tan0)
  }
  a.hline(x, base, w, C.grey3)
  for (let i = 0; i < w; i++) if ((i + seed) % 9 < 6) a.set(x + i, base - fh, C.grey2)
}

function mannequins(a: Art, x: number, g: number, n: number, burnt: boolean) {
  for (let k = 0; k < n; k++)
    a.stamp(MANNEQUIN, x + k * 4, g - 4, { h: burnt && k === n - 1 ? C.grey4 : k % 2 ? C.tan4 : C.grey9 })
}

function scorchedFrame(look: Look): Art {
  const { a, w, x, g, h, tall, flip, tone } = ground(look)
  const floors = tall ? Math.max(2, Math.floor(h / 7)) : 1
  const fh = tall ? 7 : Math.max(5, h - 2)
  a.hline(x - 1, g - 1, w + 2, C.grey4)
  for (let f = 0; f < floors; f++) frameStuds(a, x, g - 2 - f * fh, w, fh, f + look.variant)
  const top = g - 2 - floors * fh
  const half = w >> 1
  for (let d = 0; d < half; d++) {
    const y = top - Math.round(((half - d) * 5) / half)
    if ((d * 3) % 7 !== 2) a.set(x + d, y, C.tan0).set(x + d, y + 1, C.grey2)
    if ((d * 5) % 7 !== 3) a.set(x + w - 1 - d, y, C.grey2).set(x + w - 1 - d, y + 1, C.grey1)
  }
  const pw = Math.max(4, w >> 2)
  const px = flip ? x : x + w - pw
  for (let i = 0; i < pw; i++) {
    const ph = 3 + ((i * 3 + look.variant) % 3)
    a.vline(px + i, g - 1 - ph, ph, C.grey8)
      .set(px + i, g - 2, tone[1])
      .set(px + i, g - 1 - ph, C.grey3)
  }
  mannequins(a, flip ? x + pw + 2 : x + 2, g - 1, w >= 20 ? 2 : 1, true)
  return finish(a)
}

function mannequinHouse(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const bw = w - 6
  const bx = flip ? x + 6 : x
  const bh = tall ? h : Math.max(6, h - 2)
  wall(a, bx, g - bh, bw, bh, WALL.plaster, false)
  const half = bw >> 1
  gable(
    a,
    bx + half - 1,
    g - bh - Math.ceil(half / 2) - 1,
    half,
    roofOf(look, ROOF.tile),
    WALL.plaster,
    2,
    true,
    1,
  )
  for (let y = g - bh + 2; y < g - 4; y += 5)
    for (let i = bx + 2; i < bx + bw - 2; i += 5) a.rect(i, y, 2, 2, C.grey1)
  a.rect(bx + (bw >> 1), g - 4, 2, 4, C.grey1)
  const burnFrom = flip ? bx + bw : bx
  for (let y = 0; y < g; y++)
    for (let i = 0; i < bw + 2; i++) {
      const px = bx - 1 + i
      const c = a.get(px, y)
      if (!c) continue
      const d = Math.abs(px - burnFrom) + ((y * 7 + i * 3) % 5)
      if (d < bw * 0.35) a.set(px, y, C.grey2)
      else if (d < bw * 0.55) a.set(px, y, C.grey4)
    }
  const tx = flip ? x + 1 : x + w - 3
  const th = Math.min(bh + 10, g - 4)
  a.vline(tx, g - th, th, C.grey5).vline(tx + 1, g - th, th, C.grey3)
  a.rect(tx - 1, g - th - 2, 4, 2, C.grey6).set(tx, g - th - 3, lit ? C.red4 : C.red3)
  mannequins(a, flip ? bx + 2 : bx + bw - 10, g, 3, false)
  return finish(a)
}

function crewCabin(
  a: Art,
  x: number,
  g: number,
  cw: number,
  ch: number,
  lit: boolean,
  mastRight: boolean,
  band: number,
) {
  wall(a, x, g - ch, cw, ch, OLIVE, false)
  a.hline(x, g - ch + 1, cw, band)
  a.hline(x - 1, g - ch - 1, cw + 2, C.grey6).hline(x - 1, g - ch, cw + 2, C.grey4)
  for (let y = g - ch + 2; y < g - 3; y += 4)
    for (let i = x + 2; i < x + cw - 2; i += 4) a.hline(i, y, 2, lit ? C.gold5 : C.grey2)
  a.rect(x + (cw >> 1) - 1, g - 4, 2, 4, C.grey2)
  const mx = mastRight ? x + cw - 2 : x + 1
  a.vline(mx, g - ch - 6, 5, C.grey5)
    .hline(mx - 1, g - ch - 5, 3, C.grey6)
    .set(mx, g - ch - 7, lit ? C.red4 : C.red3)
}

function siloCap(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  a.hline(x - 1, g - 1, w + 2, C.grey5).hline(x - 1, g - 2, w + 2, C.grey7)
  const sr = Math.max(4, Math.round(w * 0.22))
  const scx = flip ? x + w - sr - 1 : x + sr
  const sh = tall ? 5 : 3
  shell(a, scx, g - 2, sr, sh, CONC)
  for (let i = -sr + 1; i <= sr; i++) a.set(scx + i, g - 3, (i & 1) === 0 ? C.gold4 : C.grey1)
  a.set(scx, g - 2 - sh + 1, C.red4).set(scx + 1, g - 2 - sh + 1, C.red3)
  const cw = w - sr * 2 - 3
  crewCabin(a, flip ? x : x + sr * 2 + 3, g - 2, cw, tall ? h : Math.max(5, h - 3), lit, !flip, tone[0])
  return finish(a)
}

function openSilo(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  a.hline(x - 1, g - 1, w + 2, C.grey5).hline(x - 1, g - 2, w + 2, C.grey7)
  const mw = tall ? 6 : 4
  const solo = w < 20
  const mcx = solo ? x + (w >> 1) - 1 : flip ? x + w - 6 : x + 5
  const mh = h + 4
  const mx = mcx - (mw >> 1) + 1
  a.rect(mx, g - 2 - mh, mw, mh, C.grey9).vline(mx + mw - 1, g - 2 - mh, mh, C.grey7)
  for (let y = g - mh + 4; y < g - 3; y += 6) a.hline(mx, y, mw, tone[1])
  for (let j = 0; j < (mw >> 1) + 1; j++)
    a.hline(mx + j, g - 3 - mh - j * 2, mw - j * 2, j % 2 ? C.red3 : C.red4).hline(
      mx + j,
      g - 4 - mh - j * 2,
      mw - j * 2,
      C.red4,
    )
  for (let j = 0; j < 4; j++) {
    a.hline(mx - 2 - j, g - 3 - j, 2, C.grey5)
    a.hline(mx + mw + j, g - 3 - j, 2, C.grey4)
  }
  const cw = w - 12
  if (!solo) crewCabin(a, flip ? x : x + 11, g - 2, cw, tall ? h - 4 : Math.max(5, h - 4), lit, flip, tone[0])
  return finish(a)
}

function lancets(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  const glow = lit ? C.blue5 : C.blue4
  const core = lit ? C.grey9 : C.blue5
  for (let i = x + 1; i < x + w - 2; i += 4) {
    a.rect(i, y + 1, 2, h - 1, glow)
      .set(i, y, core)
      .vline(i + 1, y + 2, Math.max(1, h - 3), C.blue3)
  }
}

function glowChapel(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const nw = Math.max(8, Math.round(w * 0.66) & ~1)
  const nx = flip ? x + w - nw : x
  const nh = tall ? h - 4 : Math.max(6, h - 2)
  wall(a, nx, g - nh, nw, nh, LEAD, false)
  const half = nw >> 1
  const steep = half <= 8
  gable(
    a,
    nx + half - 1,
    g - nh - (steep ? half : Math.ceil(half / 2)) - 1,
    half,
    roofOf(look, LEAD_ROOF),
    LEAD,
    2,
    !steep,
    1,
  )
  lancets(a, nx + 1, g - nh + 2, nw - 2, nh - 4, lit)
  a.rect(nx + half - 1, g - 4, 2, 4, lit ? C.blue5 : C.blue3)
  const tw = nw >= 20 ? 6 : 4
  const tx = flip ? x : x + w - tw
  const th = nh + 6 + (tall ? 4 : 0)
  wall(a, tx, g - th, tw, th, LEAD, false)
  lancets(a, tx, g - th + 3, tw + 1, 4, lit)
  for (let j = 0; j < tw + 2; j++) {
    const sw = Math.max(1, tw - Math.floor(j / 2) * 2)
    a.hline(tx + ((tw - sw) >> 1), g - th - 1 - j, sw, j % 3 === 0 ? LEAD_ROOF[0] : LEAD_ROOF[1])
  }
  a.stamp(ATOM, tx + (tw >> 1) - 2, g - th - tw - 5, { l: C.blue4, i: lit ? C.grey9 : C.blue5 })
  return finish(a)
}

function coolingChapel(look: Look): Art {
  const { a, w, g, h, cx, lit, tone } = ground(look)
  const H = h + 6
  const base = w >> 1
  const waist = Math.max(3, Math.round(w * 0.3))
  const lip = Math.max(4, Math.round(w * 0.36))
  for (let j = 0; j < H; j++) {
    const t = j / (H - 1)
    const half =
      t < 0.35
        ? Math.round(waist + (lip - waist) * ((0.35 - t) / 0.35) ** 2)
        : Math.round(waist + (base - waist) * ((t - 0.35) / 0.65) ** 2)
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      a.set(
        cx + i,
        g - H + j,
        j === 0 ? C.grey7 : u < 0.25 ? TOWER[0] : u < 0.62 ? TOWER[1] : u < 0.85 ? TOWER[2] : TOWER[3],
      )
    }
  }
  a.hline(cx - lip + 2, g - H + 2, lip * 2 - 2, lit ? C.blue5 : C.blue4)
  const rr = H >= 20 ? 3 : 2
  const ry = g - Math.round(H * 0.55)
  disc(a, cx, ry, rr, lit ? C.blue5 : C.blue4)
  a.set(cx, ry, lit ? C.grey9 : C.blue5)
    .hline(cx - rr, ry, rr * 2 + 1, C.blue3)
    .vline(cx, ry - rr, rr * 2 + 1, C.blue3)
  a.rect(cx - 1, g - 5, 3, 5, lit ? C.blue5 : C.blue3).set(cx, g - 6, lit ? C.blue5 : C.blue3)
  a.vline(cx, g - H - 5, 5, C.grey6).hline(cx - 1, g - H - 4, 3, tone[0])
  a.set(cx - 2, g - H - 7, C.grey9)
    .set(cx + 2, g - H - 9, C.grey9)
    .set(cx + 3, g - H - 8, C.grey8)
  return finish(a)
}

const JAG = [0, 2, 1, 3, 5, 4, 2, 1, 3, 0, 2, 4]

function snowRuin(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const rh = h + 4
  for (let i = 0; i < w; i++) {
    const off = JAG[((i >> 1) + look.variant) % JAG.length] + (tall && i > w * 0.6 ? 6 : 0)
    a.vline(x + i, g - rh + off, rh - off, i >= w - 2 ? C.grey3 : C.grey4)
    if (off >= 2) a.set(x + i, g - rh + off, C.grey9)
  }
  let k = 0
  for (let y = g - rh + 6; y < g - 4; y += 6)
    for (let i = x + 2; i < x + w - 3; i += 5, k++) {
      if (!a.get(i, y - 1)) continue
      a.rect(i, y, 2, 3, k === 1 && lit ? C.gold5 : k === 1 ? C.gold2 : C.grey1).hline(i, y + 3, 2, C.grey9)
      if (k === 1) a.hline(i, y, 2, tone[1])
    }
  const dmax = Math.max(4, Math.round(rh * 0.45))
  for (let i = -2; i < w + 2; i++) {
    const t = flip ? i / w : 1 - i / w
    const d = Math.max(1, Math.round(dmax * t))
    a.rect(x + i, g - d, 1, d, i % 4 === 0 ? C.grey8 : C.grey9)
  }
  const px = flip ? x + w - 4 : x + 3
  const py = topOf(a, px, 0, g)
  a.vline(px, py - 4, 4, C.grey3).hline(px - 1, py - 5, 3, C.grey2)
  puff(a, px, py - 7, 3)
  if (tall) {
    const sy = g - rh + 12
    const ex = flip ? x - 2 : x + w
    a.hline(ex, sy, 2, C.grey3).vline(flip ? ex : ex + 1, sy - 3, 3, C.grey3)
    puff(a, flip ? ex - 1 : ex + 1, sy - 5, 2)
  }
  return finish(a)
}

function snowMound(look: Look): Art {
  const { a, w, g, h, cx, tall, flip } = ground(look)
  const mh = Math.round(h * 0.7) + 4
  const hw = w >> 1
  if (tall) {
    const tx = cx + (flip ? -hw + 3 : hw - 9)
    for (let i = 0; i < 6; i++) {
      const top = g - h - 2 + JAG[(i + look.variant) % JAG.length]
      a.vline(tx + i, top, g - top, i > 3 ? C.grey3 : C.grey4).set(tx + i, top, C.grey9)
    }
    a.rect(tx + 2, g - h + 4, 2, 2, C.grey1)
  }
  shell(a, cx, g, hw, mh, SNOW)
  const pk = g - mh - 2
  const peak = roofOf(look, LEAD_ROOF)
  for (let j = 0; j < 4; j++)
    a.hline(cx - j, pk + j, j * 2 + 2, j === 0 ? peak[0] : j === 3 ? peak[3] : peak[1])
  for (const dx of [-Math.round(hw * 0.5), Math.round(hw * 0.55)]) {
    const px = cx + dx
    const py = topOf(a, px, 0, g)
    a.vline(px, py - 3, 3, C.grey3).set(px, py - 4, C.grey2)
    puff(a, px, py - 6, 2)
  }
  const ex = cx + (flip ? 2 : -3)
  a.rect(ex, g - 4, 3, 4, C.grey2).hline(ex - 1, g - 5, 5, C.grey8)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  bunker_age: (look) => pick(look, [buriedDome, pillbox])(look),
  duck_and_cover: (look) => pick(look, [tractRow, ranchShelter])(look),
  atomic_optimists: (look) => pick(look, [saucerHouse, foldedPlate])(look),
  test_site: (look) => pick(look, [scorchedFrame, mannequinHouse])(look),
  missile_towns: (look) => pick(look, [siloCap, openSilo])(look),
  glow_church: (look) => pick(look, [glowChapel, coolingChapel])(look),
  long_winter: (look) => pick(look, [snowRuin, snowMound])(look),
}
