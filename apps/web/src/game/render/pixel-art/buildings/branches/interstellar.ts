import { Art, C, finish, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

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
  const st = Math.max(1, Math.min(FLOORS[look.kind] ?? 1, Math.floor((H - 16) / 6)))
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st,
    H,
    lit: isLit(look),
    flip: side(look) === 0,
  }
}

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(v, Math.max(lo, hi)))

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

const SHIP: Ramp = [C.grey8, C.grey6, C.grey5, C.grey3]

function door(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 2, 3, lit ? C.gold5 : C.gold4).set(x + 1, y + 2, lit ? C.gold4 : C.gold3)
}

function deckStripe(a: Art, x: number, y: number, w: number, look: Look) {
  const [band, bandShade] = accent(look)
  for (let i = 0; i < w; i++) a.set(x + i, y, i % 4 < 2 ? band : i % 4 === 2 ? bandShade : C.grey2)
}

function hullCorridor(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const lv = clamp(st, 1, Math.floor((H - 10) / 6))
  const h = lv * 6 + 3
  const bottom = g - 2
  const top = bottom - h
  const cap = Math.min(3, w >> 2)
  for (let i = 0; i < w; i++) {
    const e = Math.min(i, w - 1 - i)
    const cut = e < cap ? cap - e : 0
    a.vline(x + i, top + cut, h - cut * 2, SHIP[1])
      .set(x + i, top + cut, SHIP[0])
      .set(x + i, top + h - cut - 1, SHIP[3])
  }
  for (let l = 0; l < lv; l++) {
    const y = top + 2 + l * 6
    a.hline(x + cap, y, w - cap * 2, C.grey1)
      .hline(x + cap, y + 1, w - cap * 2, C.grey1)
      .hline(x + cap, y + 2, w - cap * 2, C.grey2)
    for (let i = x + cap + 1 + ((l + look.variant) % 2); i + 2 <= x + w - cap; i += 4) door(a, i, y, lit)
    deckStripe(a, x + cap - 1, y + 4, w - cap * 2 + 2, look)
  }
  for (let i = x + 4; i < x + w - 4; i += 6) a.vline(i, top + 1, 1, SHIP[2])
  for (const px of [x + 2, x + w - 3]) a.vline(px, bottom, 2, C.grey4)
  const mx = flip ? x + w - 4 : x + 3
  a.vline(mx, top - 4, 4, C.grey5).set(mx, top - 5, lit ? C.red5 : C.red3)
  return finish(a)
}

function hullDrum(look: Look): Art {
  const { a, w, cx, g, st, H, lit } = site(look)
  const [band] = accent(look)
  const r = radius(clamp((w >> 1) - 3, 3, 9))
  const dw = r * 2
  const dx = cx + 1 - r
  const bell = 3
  const h = clamp(st * 6 + 4, 7, H - r - bell - 4)
  const top = g - bell - h
  wall(a, dx, top, dw, h, SHIP, false)
  dome(a, cx, top - r, r, SHIP)
  for (let y = top + 1; y + 3 < g - bell; y += 5) {
    a.hline(dx + 1, y, dw - 2, C.grey1)
      .hline(dx + 1, y + 1, dw - 2, C.grey1)
      .hline(dx + 1, y + 2, dw - 2, C.grey2)
    for (let i = dx + 2 + ((y >> 1) % 3); i + 2 <= dx + dw - 1; i += 5) door(a, i, y, lit)
    a.hline(dx, y + 3, dw, band)
  }
  for (const bx of [dx + 1, dx + dw - 5])
    for (let j = 0; j < bell; j++)
      a.hline(bx + 1 - j, g - bell + j, 2 + 2 * j, j === bell - 1 ? C.grey3 : C.grey4)
  a.vline(cx, top - r - 4, 4, C.grey5).set(cx, top - r - 5, lit ? C.gold5 : band)
  return finish(a)
}

const FROST: Ramp = [C.grey9, C.blue5, C.grey8, C.blue4]
const HUT_WALL: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const HUT_ROOF: Ramp = [C.red4, C.red3, C.red2, C.red1]

function pod(a: Art, x: number, y: number, pw: number, ph: number) {
  for (let i = 0; i < pw; i++) {
    const end = i === 0 || i === pw - 1
    a.vline(x + i, y + (end ? 1 : 0), ph - (end ? 2 : 0), FROST[1])
      .set(x + i, y + (end ? 1 : 0), FROST[0])
      .set(x + i, y + ph - 1 - (end ? 1 : 0), FROST[2])
  }
  a.hline(x + 2, y + (ph >> 1), Math.max(1, pw - 4), FROST[3])
  for (let i = 1; i < pw - 1; i += 2) a.set(x + i, y - 1, FROST[0])
}

function wakerHut(a: Art, x: number, g: number, look: Look, lit: boolean) {
  const roof = roofOf(look, HUT_ROOF)
  a.rect(x, g - 5, 6, 5, HUT_WALL[1])
    .vline(x + 5, g - 5, 5, HUT_WALL[2])
    .hline(x, g - 1, 6, HUT_WALL[3])
  a.rect(x + 1, g - 4, 2, 2, lit ? C.gold5 : C.gold4)
  a.rect(x + 4, g - 3, 1, 3, C.tan0)
  slabRoof(a, x - 1, g - 8, 8, 3, roof, 1, false)
  a.vline(x + 4, g - 11, 3, C.grey3)
}

function podRows(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const lv = clamp(st, 1, Math.floor((H - 10) / 6))
  const hw = 7
  const hx = flip ? x + w - 6 : x
  const px0 = flip ? x : x + hw
  const pspan = Math.max(7, w - hw)
  for (let l = 0; l < lv; l++) {
    const y = g - 5 - l * 6
    if (l > 0) a.hline(px0 - 1, y + 5, pspan + 1, C.grey4)
    for (let i = 0; i + 7 <= pspan; i += 8) pod(a, px0 + i, y, 7, 5)
  }
  if (lv > 1) for (const px of [px0 - 1, px0 + pspan - 1]) a.vline(px, g - lv * 6 + 1, lv * 6 - 1, C.grey4)
  wakerHut(a, hx, g, look, lit)
  return finish(a)
}

function podRack(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const lv = clamp(Math.ceil(st / 2), 1, Math.floor((H - 14) / 9))
  const top = g - lv * 9
  for (let l = 0; l < lv; l++) {
    const y = g - (l + 1) * 9
    a.hline(x, y, w, C.grey4)
    for (let i = 1; i + 4 <= w - 1; i += 5) pod(a, x + i, y + 1, 4, 8)
  }
  a.vline(x, top, lv * 9, C.grey4).vline(x + w - 1, top, lv * 9, C.grey3)
  wakerHut(a, flip ? x + w - 7 : x + 1, top, look, lit)
  return finish(a)
}

const IMP: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]
const GILT: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]

function eagleHead(a: Art, x: number, y: number, dir: number) {
  for (let j = 0; j < 4; j++)
    for (let i = 0; i < 4; i++) a.set(x + dir * i, y + j, j === 0 ? GILT[0] : GILT[1])
  a.set(x + dir * 2, y + 1, C.gold0)
  for (let k = 0; k < 4; k++) a.set(x + dir * (4 + k), y + 1 + (k >> 1), k < 2 ? GILT[2] : GILT[3])
  a.set(x + dir * 4, y + 2, GILT[2])
}

function wing(a: Art, cx: number, y: number, span: number, dir: number) {
  for (let k = 0; k < span; k++) {
    const yy = y - Math.round(k * 0.6)
    const px = cx + dir * k
    a.set(px, yy, GILT[k % 3 === 0 ? 0 : 1])
    const f = Math.max(1, 3 - (k >> 2))
    if (k % 2 === 0) a.vline(px, yy + 1, f, GILT[2])
  }
}

function eaglePalace(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GILT)
  const span = clamp((w >> 1) - 1, 3, 10)
  const h = clamp(st * 6 + 4, 8, H - 12 - Math.round(span * 0.6))
  wall(a, x, g - h, w, h, IMP, false)
  for (let i = x + 1; i < x + w - 1; i += 4) a.vline(i, g - h + 2, h - 3, GILT[2])
  for (let f = 0; f * 6 + 5 < h; f++)
    for (let i = x + 3; i + 1 < x + w - 1; i += 4) a.rect(i, g - h + 3 + f * 6, 1, 3, lit ? C.gold5 : C.plum4)
  a.rect(cx, g - 5, 2, 5, C.gold1).hline(cx - 1, g - 6, 4, GILT[0])
  slabRoof(a, x - 1, g - h - 3, w + 2, 3, roof, 1, false)
  const dir = flip ? -1 : 1
  const ex = dir > 0 ? x + w - 3 : x + 2
  wing(a, cx - 1, g - h - 4, span, -1)
  wing(a, cx + 2, g - h - 4, span, 1)
  eagleHead(a, ex, g - h - 6, dir)
  a.rect(cx, g - h - 5, 2, 2, GILT[1])
  return finish(a)
}

function eagleSpire(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GILT)
  const sw = clamp(Math.round(w * 0.35), 4, 10)
  const h = clamp(st * 6 + 14, 16, H - 6)
  for (let j = 0; j < h; j++) {
    const half = Math.max(1, Math.min(sw >> 1, 1 + (j >> 2)))
    const y = g - h + j
    a.hline(cx + 1 - half, y, half * 2, IMP[1])
      .set(cx + 1 - half, y, IMP[0])
      .set(cx + half, y, IMP[3])
    if (j > 6 && j % 6 === 0) a.hline(cx + 1 - half, y, half * 2, GILT[2])
  }
  for (let y = g - h + 9; y < g - 7; y += 6) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.plum4)
  const span = clamp((w >> 1) + 2, 4, 12)
  const wy = g - Math.round(h * 0.55)
  wing(a, cx - 1, wy, span, -1)
  wing(a, cx + 2, wy, span, 1)
  const dir = flip ? -1 : 1
  eagleHead(a, cx + (dir > 0 ? -1 : 2), g - h - 2, dir)
  const bw = Math.min(w, sw + 8)
  slabRoof(a, cx + 1 - (bw >> 1), g - 6, bw, 2, roof, 0, false)
  a.rect(cx + 1 - (bw >> 1) + 1, g - 4, bw - 2, 4, IMP[2])
  for (let i = cx + 1 - (bw >> 1) + 1; i < cx + (bw >> 1); i += 2) a.vline(i, g - 4, 4, GILT[2])
  a.rect(cx, g - 4, 2, 4, C.gold1)
  return finish(a)
}

const CARGO: readonly Ramp[] = [
  [C.gold4, C.gold3, C.gold2, C.gold1],
  [C.blue4, C.blue3, C.blue2, C.blue1],
  [C.red4, C.red3, C.red2, C.red1],
  [C.green4, C.green3, C.green2, C.green1],
]

function cargoPod(a: Art, x: number, y: number, pw: number, ph: number, k: number, lit: boolean) {
  const r = CARGO[k % CARGO.length]
  for (let i = 0; i < pw; i++) {
    const end = i === 0 || i === pw - 1
    a.vline(x + i, y + (end ? 1 : 0), ph - (end ? 2 : 0), r[1]).set(x + i, y + (end ? 1 : 0), r[0])
    a.set(x + i, y + ph - 1 - (end ? 1 : 0), r[2])
  }
  for (let j = 1; j < ph - 1; j++) a.set(x + (k % 2 ? pw - 2 : 1), y + j, j % 2 ? C.gold5 : C.grey1)
  a.rect(x + (pw >> 1) - 1, y + 1, 2, 2, lit ? C.gold5 : C.blue2)
}

function awning(a: Art, x: number, y: number, n: number, look: Look) {
  const [band, bandShade] = accent(look)
  for (let i = 0; i < n; i++)
    a.set(x + i, y, i % 2 ? C.grey9 : band).set(x + i, y + 1, i % 2 ? C.grey8 : bandShade)
}

function cargoStack(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const lv = clamp(st, 1, Math.floor((H - 10) / 5))
  const pw = Math.min(9, w)
  for (let l = 0; l < lv; l++) {
    const off = (l * 3 + look.variant) % 4
    const y = g - (l + 1) * 5
    for (let i = l % 2 ? off : 0; i + pw <= w; i += pw + 1) cargoPod(a, x + i, y, pw, 5, l + (i >> 2), lit)
  }
  const lx = flip ? x + w - 1 : x - 1
  for (let y = g - lv * 5; y < g; y += 2) a.set(lx, y, C.tan2)
  a.vline(lx + (flip ? 1 : -1), g - lv * 5, lv * 5, C.tan1)
  const dx = flip ? x + 2 : x + w - 5
  a.rect(dx, g - 3, 2, 3, C.grey1)
  awning(a, dx - 2, g - 5, 6, look)
  return finish(a)
}

function podLander(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const k = look.variant >> 1
  const r = CARGO[k % CARGO.length]
  const ph = clamp(st * 5 + 5, 7, H - 8)
  const pw = Math.max(8, w - 4)
  const px = flip ? x + 4 : x
  const top = g - 3 - ph
  for (let i = 0; i < pw; i++) {
    const e = Math.min(i, pw - 1 - i)
    const cut = e < 2 ? 2 - e : 0
    a.vline(px + i, top + cut, ph - cut * 2, i % 5 === 4 ? r[2] : r[1]).set(px + i, top + cut, r[0])
    a.set(px + i, top + ph - cut - 1, r[3])
  }
  for (let f = 0; f * 5 + 4 < ph; f++)
    for (let i = px + 3; i + 2 < px + pw - 2; i += 5)
      a.rect(i, top + 2 + f * 5, 2, 2, lit ? C.gold5 : C.blue2)
  a.hline(px + 2, top + ph - 3, pw - 4, C.grey9)
  for (let i = px + 3; i < px + pw - 3; i += 4) a.set(i, top + ph - 3, C.grey2)
  for (const lx of [px + 1, px + pw - 2])
    a.vline(lx, g - 3, 3, C.grey4)
      .set(lx - 1, g - 1, C.grey4)
      .set(lx + 1, g - 1, C.grey4)
  const hx = flip ? px + pw - 4 : px + 1
  a.rect(hx, top + ph - 5, 3, 4, C.grey1)
  for (let j = 0; j < 3; j++) a.hline(flip ? hx + 1 - j : hx + j, g - 3 + j, 2, C.grey5)
  awning(a, flip ? px - 4 : px + pw - 2, top + 3, 6, look)
  const cx = flip ? x : x + w - 3
  a.rect(cx, g - 3, 3, 3, C.tan2)
    .hline(cx, g - 3, 3, C.tan3)
    .set(cx + 1, g - 2, C.tan1)
  return finish(a)
}

const LIFE: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]

function lifeboat(a: Art, x: number, y: number, bw: number, bh: number, dir: number, seed: number) {
  for (let i = 0; i < bw; i++) {
    const n = dir > 0 ? bw - 1 - i : i
    const cut = n < 2 ? 2 - n : 0
    a.vline(x + i, y + cut, bh - cut, LIFE[1])
      .set(x + i, y + cut, LIFE[0])
      .set(x + i, y + bh - 1, LIFE[3])
  }
  a.hline(x + 1, y + (bh >> 1), bw - 3, C.grey5)
  for (let i = 0; i < bw; i++)
    if ((i * 5 + seed * 3) % 7 === 0) a.set(x + i, y + 1 + ((i + seed) % (bh - 1)), C.grey1)
  a.set(x + (dir > 0 ? 1 : bw - 2), y + 1, C.blue3)
}

function rope(a: Art, x0: number, y0: number, x1: number, y1: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0))
  for (let k = 0; k <= n; k++) {
    const t = k / Math.max(1, n)
    a.set(Math.round(x0 + (x1 - x0) * t), Math.round(y0 + (y1 - y0) * t), C.tan5)
  }
}

function lashedBoats(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const [band, bandShade] = accent(look)
  const lv = clamp(st, 1, Math.floor((H - 8) / 6))
  const n = Math.max(1, Math.floor((w + 1) / 9))
  const bw = Math.floor((w + 1) / n) - 1
  for (let l = 0; l < lv; l++) {
    const y = g - (l + 1) * 6 + 1
    for (let k = 0; k < n; k++) {
      const bx = x + k * (bw + 1) + (l % 2 ? 1 : 0)
      if (bx + bw > x + w + 1) continue
      lifeboat(a, bx, y, bw, 5, (k + l + (flip ? 1 : 0)) % 2 ? 1 : -1, k + l * 3 + look.variant)
      if (k > 0) {
        rope(a, bx - 2, y, bx + 1, y + 4)
        rope(a, bx + 1, y, bx - 2, y + 4)
      }
    }
    a.hline(x + 1, y + 2, w - 2, l % 2 ? bandShade : band)
  }
  const top = g - lv * 6 + 1
  rope(a, x, top - 1, x + w - 1, top - 1)
  const mx = flip ? x + 1 : x + w - 2
  a.vline(mx, top - 5, 4, C.grey4).hline(flip ? mx + 1 : mx - 2, top - 5, 2, band)
  return finish(a)
}

function beachedBoat(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const [band, bandShade] = accent(look)
  const bw = clamp(Math.round(w * 0.65), 8, 26)
  const bh = clamp(st * 4 + 4, 6, H - 14)
  const tilt = clamp(Math.round(bw / 3), 2, 8)
  const dir = flip ? -1 : 1
  const bx = flip ? x + w - bw : x
  for (let i = 0; i < bw; i++) {
    const t = dir > 0 ? i : bw - 1 - i
    const lift = Math.round(((bw - 1 - t) * tilt) / Math.max(1, bw - 1))
    const cut = t > bw - 3 ? t - (bw - 3) : 0
    const y = g - bh - lift
    a.vline(bx + i, y + cut, bh - cut, LIFE[1])
      .set(bx + i, y + cut, LIFE[0])
      .set(bx + i, g - lift - 1, LIFE[3])
    if ((i * 5 + look.variant) % 6 === 0) a.set(bx + i, y + 2, C.grey1)
    if (lift > 0) a.vline(bx + i, g - lift, lift, LIFE[3])
    a.set(bx + i, y + (bh >> 1), C.grey5)
  }
  const hx = dir > 0 ? bx + 3 : bx + bw - 5
  a.rect(hx, g - bh + 1, 2, 3, C.grey1)
  const px = flip ? x - 2 : x + w + 1
  const topY = g - bh - 2
  const ex = dir > 0 ? bx + bw - 2 : bx + 1
  a.vline(px, g - 6, 6, C.tan2)
  for (let k = 0; ; k++) {
    const t = k / Math.max(1, Math.abs(px - ex))
    if (t > 1) break
    const xx = ex + Math.sign(px - ex) * k
    const y = Math.round(topY + (g - 7 - topY) * t)
    a.set(xx, y, band).set(xx, y + 1, bandShade)
  }
  a.hline(Math.min(px, ex) + 1, g - 1, Math.abs(px - ex) - 1, C.grey3)
  return finish(a)
}

const CHAPEL: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const SAIL = [C.grey9, C.grey8, C.blue5] as const

function chapel(a: Art, cx: number, g: number, cw: number, ch: number, look: Look) {
  const [band, bandShade] = accent(look)
  const x = cx + 1 - (cw >> 1)
  wall(a, x, g - ch, cw, ch, CHAPEL, false)
  a.rect(cx, g - 4, 2, 4, C.blue1)
    .set(cx, g - 5, C.grey7)
    .set(cx + 1, g - 5, C.grey7)
  for (let i = 0; i < (cw >> 1) + 1; i++)
    a.hline(cx - i, g - ch - (cw >> 1) - 1 + i, i * 2 + 2, i === 0 ? band : CHAPEL[1])
  a.hline(x, g - ch, cw, bandShade)
  return g - ch - (cw >> 1) - 1
}

function star(a: Art, cx: number, cy: number, lit: boolean) {
  const c = lit ? C.gold5 : C.gold4
  a.set(cx, cy, C.grey9)
    .set(cx - 1, cy, c)
    .set(cx + 1, cy, c)
    .set(cx, cy - 1, c)
    .set(cx, cy + 1, c)
}

function sail(a: Art, mx: number, y: number, h: number, reach: number, dir: number) {
  for (let j = 0; j < h; j++) {
    const t = (j + 1) / h
    const n = Math.max(1, Math.round(reach * (t + Math.sin(t * Math.PI) * 0.25)))
    for (let i = 1; i <= Math.min(reach, n); i++)
      a.set(mx + dir * i, y + j, i === n ? SAIL[1] : (i + j) % 5 === 0 ? SAIL[2] : SAIL[0])
  }
}

function sailChapel(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const cw = clamp(Math.round(w * 0.45), 6, 14)
  const ch = clamp(st * 3 + 3, 5, 12)
  const ctop = chapel(a, cx, g, cw, ch, look)
  const mh = clamp(st * 5 + 12, 12, ctop - (g - H) - 4)
  const mtop = ctop - mh
  const dir = flip ? -1 : 1
  const reach = clamp((w >> 1) + 3, 5, 14)
  const n = clamp(Math.floor((ctop - mtop - 2) / 9), 1, 3)
  const sh = Math.floor((ctop - mtop - 2) / n)
  for (let k = 0; k < n; k++) sail(a, cx, mtop + 2 + k * sh, sh - 1, reach - k * 2, k % 2 ? -dir : dir)
  a.vline(cx, mtop, ctop - mtop, C.tan1).vline(cx + 1, mtop + 2, ctop - mtop - 2, C.tan0)
  star(a, cx, mtop - 2, lit)
  if (w > cw + 6) a.hline(x, g - 1, w, C.grey7)
  return finish(a)
}

function discSail(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const cw = clamp(Math.round(w * 0.55), 6, 18)
  const ch = clamp(st * 3 + 3, 5, 14)
  const ctop = chapel(a, cx, g, cw, ch, look)
  const r = clamp((w >> 1) + 2, 5, 14)
  const room = ctop - (g - H) - 4
  const rr = clamp(Math.min(r, room >> 1), 4, 14)
  const cy = ctop - rr - 3
  a.vline(cx, cy, ctop - cy, C.tan1)
  for (let j = -rr; j < rr; j++)
    for (let i = -rr; i < rr; i++) {
      const d = Math.hypot(i + 0.5, j + 0.5)
      if (d >= rr) continue
      const ring = d >= rr - 1.2
      const spoke = (i === 0 || j === 0 || i === j || i === -j - 1) && d > 1.5
      a.set(
        cx + 1 + i,
        cy + 1 + j,
        ring ? (lit ? C.gold5 : C.gold4) : spoke ? C.grey8 : (i + j) % 4 === 0 ? SAIL[2] : SAIL[0],
      )
    }
  star(a, cx, cy, lit)
  return finish(a)
}

const DECK: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

function slogan(a: Art, x: number, y: number, w: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const n = (i * 7 + seed * 3) % 10
    if (n > 6 || i % 4 === 3) continue
    a.set(x + i, y, C.red4)
    if (n % 2) a.set(x + i, y + 1, C.red4)
    if (n % 3 === 0) a.set(x + i, y + 2, C.red3)
  }
}

function barricade(a: Art, x: number, g: number, n: number, gapAt: number, look: Look) {
  for (let i = 0; i < n; i++) {
    if (Math.abs(x + i - gapAt) <= 2) continue
    const k = (i + look.variant) % 6
    const h = k < 2 ? 4 : k < 4 ? 3 : 2
    a.vline(x + i, g - h, h, k % 3 === 0 ? C.tan2 : k % 3 === 1 ? C.grey4 : C.tan1).set(
      x + i,
      g - h,
      k % 2 ? C.grey6 : C.tan3,
    )
  }
}

function redFlag(a: Art, x: number, y: number, dir: number) {
  a.vline(x, y, 6, C.grey3)
  for (let j = 0; j < 3; j++) a.hline(dir > 0 ? x + 1 : x - 3, y + j, 3, j === 1 ? C.red3 : C.red4)
}

function barricadeDeck(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DECK)
  const h = clamp(st * 6 + 4, 8, H - 10)
  wall(a, x, g - h, w, h, DECK, false)
  for (let f = 0; f * 6 + 5 < h; f++) {
    const y = g - h + 2 + f * 6
    a.hline(x, y + 4, w, C.grey3)
    for (let i = x + 2; i + 2 < x + w; i += 5) a.rect(i, y, 2, 2, lit ? C.gold4 : C.grey2)
    slogan(a, x + 1, y + 1, w - 2, f + look.variant)
  }
  slabRoof(a, x - 1, g - h - 2, w + 2, 2, roof, 0, false)
  const d = flip ? x + 3 : x + w - 5
  a.rect(d, g - 5, 2, 5, C.grey1)
  barricade(a, x - 3, g, w + 6, d + 1, look)
  redFlag(a, flip ? x + w - 2 : x + 1, g - h - 8, flip ? -1 : 1)
  return finish(a)
}

function barricadeTower(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DECK)
  const tw = clamp(Math.round(w * 0.5), 6, 14)
  const h = clamp(st * 6 + 12, 14, H - 10)
  const tx = cx + 1 - (tw >> 1)
  wall(a, tx, g - h, tw, h, DECK, false)
  for (let y = g - h + 4; y < g - 2; y += 4) a.hline(tx, y, tw, C.grey3)
  const bx = flip ? tx + tw - 4 : tx + 1
  a.rect(bx, g - h + 2, 3, Math.max(4, h - 8), C.red4).vline(bx + 2, g - h + 2, Math.max(4, h - 8), C.red3)
  for (let y = g - h + 4; y < g - h + Math.max(4, h - 8); y += 3) a.set(bx + 1, y, C.grey9)
  const wx = flip ? tx + 1 : tx + tw - 3
  for (let y = g - h + 3; y < g - 6; y += 5) a.rect(wx, y, 2, 2, lit ? C.gold4 : C.grey2)
  a.hline(tx - 2, g - h - 1, tw + 4, roof[1]).hline(tx - 2, g - h - 2, tw + 4, roof[0])
  for (let i = tx - 2; i < tx + tw + 2; i += 2) a.set(i, g - h - 3, roof[2])
  a.rect(cx, g - 4, 2, 4, C.grey1)
  barricade(a, x - 2, g, w + 4, cx, look)
  for (const px of [x - 2, x + w + 1]) a.vline(px, g - 5, 5, C.grey4).set(px, g - 6, C.grey6)
  redFlag(a, cx, g - h - 9, flip ? -1 : 1)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  generation_ship: (look) => pick(look, [hullCorridor, hullDrum])(look),
  sleeper_fleet: (look) => pick(look, [podRows, podRack])(look),
  star_empire: (look) => pick(look, [eaglePalace, eagleSpire])(look),
  free_traders: (look) => pick(look, [cargoStack, podLander])(look),
  exile_fleets: (look) => pick(look, [lashedBoats, beachedBoat])(look),
  pilgrims_of_light: (look) => pick(look, [sailChapel, discSail])(look),
  the_mutiny: (look) => pick(look, [barricadeDeck, barricadeTower])(look),
}
