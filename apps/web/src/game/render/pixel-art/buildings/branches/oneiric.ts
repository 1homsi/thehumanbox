import { C, ROOF, finish } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { roofOf } from '../homes.ts'
import { spread } from '../house-forms.ts'
import { ground, pick } from './atomic.ts'
import { line } from './lunar.ts'
import { ball, clamp, mod, room, slab } from './entropic.ts'
import type { EraHome } from '../home-by-era.ts'

const NIGHT: Ramp = [C.plum2, C.plum1, C.plum0, C.red0]
const BONE: Ramp = [C.grey9, C.grey8, C.grey7, C.tan4]
const LUCID: Ramp = [C.grey9, C.grey8, C.plum5, C.plum4]
const BLUSH: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const ISLE: Ramp = [C.green3, C.tan3, C.tan2, C.tan1]
const SICK: Ramp = [C.tan5, C.green5, C.green4, C.tan2]
const THATCH: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const GOLDMOON: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const GLASS: Ramp = [C.green5, C.green3, C.green2, C.green1]
const VIAL: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]
const PALE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const PALE_ROOF: Ramp = [C.blue4, C.blue3, C.blue2, C.blue1]
const PUFF: Ramp = [C.grey9, C.grey9, C.blue5, C.blue4]
const WAKE: Ramp = [C.grey8, C.tan4, C.tan3, C.grey5]

function gableRoof(a: Art, bx: number, bw: number, base: number, rows: number, r: Ramp) {
  const cx = bx + (bw >> 1) - 1
  const half = (bw >> 1) + 1
  for (let j = 0; j < rows; j++) {
    const d = Math.round(((half - 1) * j) / Math.max(1, rows - 1))
    const y = base - rows + j
    a.hline(cx - d, y, d + 1, j === 0 ? r[0] : r[1]).hline(cx + 1, y, d + 1, j === 0 ? r[0] : r[2])
    if (j === rows - 1) a.hline(cx - d, y, d * 2 + 2, r[3])
  }
}

function longShadow(a: Art, from: number, to: number, g: number) {
  const lo = Math.min(from, to)
  const hi = Math.max(from, to)
  a.hline(lo, g - 1, hi - lo + 1, C.grey1)
  for (let i = lo; i <= hi; i++) if (mod(i - from, 4) === 1) a.set(i, g - 2, C.grey1)
}

function teeth(a: Art, x: number, y: number, w: number, phase: number) {
  for (let i = 0; i < w; i++) if (mod(i + phase, 2) === 0) a.set(x + i, y, C.grey9)
}

function antlers(a: Art, mid: number, top: number) {
  line(a, mid, top - 1, mid - 2, top - 3, C.tan4)
  line(a, mid + 1, top - 1, mid + 3, top - 3, C.tan4)
  a.set(mid - 3, top - 2, C.tan4).set(mid + 4, top - 2, C.tan4)
}

function fangHouse(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hw = clamp(Math.round(w * 0.5), 7, tall ? 16 : 12) & ~1
  const hx = w >= 16 ? (flip ? x + 1 : x + w - hw - 1) : cx - (hw >> 1) + 1
  const rh = clamp(hw >> 1, 3, 6)
  const wh = Math.max(4, Math.min(tall ? h : h - 1, R - rh - 5))
  longShadow(a, flip ? hx + hw : hx - 1, flip ? x + w + 1 : x - 2, g)
  slab(a, hx, g - wh, hw, wh, NIGHT)
  gableRoof(a, hx, hw, g - wh, rh, [C.plum1, C.plum0, C.grey0, tone[0]])
  teeth(a, hx, g - wh, hw, 0)
  const mid = hx + (hw >> 1) - 1
  antlers(a, mid, g - wh - rh)
  const dw = clamp(hw - 4, 3, 6)
  const dh = clamp(wh - 3, 3, 5)
  const dx = mid - (dw >> 1) + 1
  a.rect(dx, g - dh, dw, dh, C.red0)
  teeth(a, dx, g - dh, dw, 0)
  teeth(a, dx, g - 1, dw, 1)
  const eye = lit ? C.red5 : C.red4
  for (let ey = g - wh + 2; ey + 2 <= g - dh - 1; ey += 5) {
    a.set(hx + 1, ey, eye).set(hx + 2, ey + 1, eye)
    a.set(hx + hw - 2, ey, eye).set(hx + hw - 3, ey + 1, eye)
  }
  return finish(a)
}

function jawHall(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hw = clamp(Math.round(w * 0.72), 8, tall ? 24 : 20)
  const hx = flip ? x : x + w - hw
  const fh = clamp(Math.round(h * 0.35), 3, 5)
  const wh = Math.max(4, Math.min(tall ? h - fh : h - 3, R - fh - 2))
  longShadow(a, flip ? hx + hw : hx - 1, flip ? x + w + 1 : x - 2, g)
  for (let k = 0; k * 4 + 3 <= hw; k++) {
    const fx = hx + k * 4 + 1
    const th = k % 2 ? fh - 1 : fh
    for (let j = 0; j < th; j++) {
      const half = Math.floor((j * 1.5) / Math.max(1, th - 1))
      a.hline(fx + 1 - half, g - wh - th + j, half * 2 + 1, j === 0 ? BONE[0] : BONE[1])
      a.set(fx + 1 + half, g - wh - th + j, BONE[2])
    }
  }
  slab(a, hx, g - wh, hw, wh, NIGHT)
  a.hline(hx, g - wh, hw, tone[0])
  for (let y = g - wh + 1; y < g - 4; y += 5) {
    teeth(a, hx + 1, y, hw - 2, y)
    for (const sx of spread(hx, hw, Math.max(1, Math.floor(hw / 6)), 2))
      if (y + 3 < g - 4) a.hline(sx, y + 2, 2, lit ? C.red5 : C.red3)
  }
  const dx = hx + (hw >> 1) - 1
  a.rect(dx - 1, g - 4, 4, 4, C.red0).hline(dx, g - 5, 2, C.red0)
  teeth(a, dx - 1, g - 4, 4, 0)
  return finish(a)
}

function star(a: Art, sx: number, sy: number) {
  a.set(sx, sy, C.gold5)
    .set(sx - 1, sy, C.gold4)
    .set(sx + 1, sy, C.gold4)
    .set(sx, sy - 1, C.gold4)
    .set(sx, sy + 1, C.gold4)
}

function openWindow(a: Art, wx: number, wy: number, lit: boolean, shutter: number) {
  a.rect(wx, wy, 2, 2, lit ? C.gold5 : C.blue2)
  a.vline(wx - 1, wy, 2, shutter).vline(wx + 2, wy, 2, shutter)
  a.set(wx + 1, wy + 1, lit ? C.gold4 : C.plum5)
}

function isle(a: Art, x: number, w: number, top: number, ih: number) {
  const mid = x + (w >> 1)
  for (let j = 0; j < ih; j++) {
    const half = Math.max(1, Math.round((((w >> 1) + 1) * (ih - j)) / ih))
    a.hline(mid - half, top + j, half * 2, j === 0 ? ISLE[0] : ISLE[1]).set(mid + half - 1, top + j, ISLE[3])
  }
}

function floatHouse(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const lift = tall ? 4 : clamp(Math.round(h * 0.4), 3, 5)
  const hw = clamp(Math.round(w * 0.55), 7, tall ? 16 : 12) & ~1
  const hx = cx - (hw >> 1) + 1
  const ih = clamp(Math.round(hw / 3), 2, 4)
  const rh = clamp(hw >> 1, 3, 6)
  const wh = Math.max(4, Math.min(tall ? h - lift - ih : h - 2, R - lift - ih - rh - 1))
  const base = g - lift - ih
  a.vline(cx + 1, base + ih - 1, lift + 1, C.tan2)
  for (let y = base + ih + 1; y < g; y += 2) a.set(cx, y, C.tan1).set(cx + 2, y, C.tan1)
  isle(a, hx - 1, hw + 2, base, ih)
  slab(a, hx, base - wh, hw, wh, LUCID)
  gableRoof(a, hx, hw, base - wh, rh, roofOf(look, BLUSH))
  const n = Math.max(1, Math.floor((hw - 2) / 5))
  for (let wy = base - wh + 2; wy + 2 <= base - 1; wy += 5)
    for (const wx of spread(hx, hw, n, 2)) openWindow(a, wx, wy, lit, tone[0])
  if (w >= 16) star(a, hx - 2, base - wh - rh + 1)
  return finish(a)
}

function floatStack(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const cs = clamp(Math.round(w * 0.4), 5, tall ? 10 : 8)
  const gap = 2
  const n = tall
    ? clamp(Math.floor((Math.min(h + 6, R - 2) - 2) / (cs + gap)), 2, 5)
    : h >= 10 && R - 3 >= 2 * (cs + gap) + 2
      ? 2
      : 1
  let y = g - 2
  let prev = -1
  for (let k = 0; k < n; k++) {
    const left = (k % 2 === 0) !== flip
    const bx = n === 1 ? x + (w >> 1) - (cs >> 1) : left ? x : x + w - cs
    const mid = bx + (cs >> 1)
    if (prev >= 0) line(a, prev, y + 1, mid, y - 1, C.tan2)
    else a.vline(mid, y, 2, C.tan2)
    a.hline(bx + 1, y - 1, cs - 2, ISLE[2])
    slab(a, bx, y - cs - 1, cs, cs, LUCID)
    a.hline(bx, y - cs - 1, cs, tone[0])
    openWindow(a, mid - 1, y - cs + 2, lit, k % 2 ? C.blue4 : C.plum4)
    prev = mid
    y -= cs + gap + 1
  }
  if (y - 1 > g - R) star(a, prev, y + 1)
  return finish(a)
}

function bed(a: Art, bx: number, g: number, len: number, tone: readonly [number, number]) {
  a.vline(bx, g - 4, 4, C.tan1)
  a.hline(bx + 1, g - 2, len - 1, C.grey8)
  a.hline(bx + 1, g - 3, 2, C.grey9)
  a.hline(bx + 3, g - 3, len - 3, tone[0]).set(bx + len - 1, g - 2, tone[1])
  a.set(bx + 1, g - 1, C.tan0).set(bx + len - 1, g - 1, C.tan0)
  a.vline(bx + len, g - 3, 3, C.tan1)
}

function sag(a: Art, x0: number, n: number, top: number, rows: number, r: Ramp, droop: boolean) {
  for (let i = 0; i < n; i++) {
    const t = i / Math.max(1, n - 1)
    let d = Math.round(2 * Math.sin(Math.PI * t))
    if (droop && (i < 2 || i > n - 3)) d += i === 0 || i === n - 1 ? 3 : 2
    for (let j = 0; j < rows; j++) a.set(x0 + i, top + d + j, j === 0 ? r[0] : j === rows - 1 ? r[3] : r[1])
  }
}

function yawnHouse(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hw = clamp(Math.round(w * 0.6), 8, tall ? 18 : 14)
  const hx = w >= 18 ? (flip ? x + w - hw - 1 : x + 1) : cx - (hw >> 1) + 1
  const wh = Math.max(tall ? 5 : 8, Math.min(tall ? h : h + 1, R - 6))
  slab(a, hx, g - wh, hw, wh, SICK)
  sag(a, hx - 2, hw + 4, g - wh - 3, 3, roofOf(look, THATCH), true)
  const mid = hx + (hw >> 1) - 1
  const mw = clamp(hw - 6, 3, 7)
  const mh = clamp(wh - 4, 3, 6)
  const mx = mid - (mw >> 1) + 1
  for (let j = 0; j < mh; j++) {
    const inset = j === 0 ? 1 : 0
    a.hline(mx + inset, g - mh + j, mw - inset * 2, C.red0)
  }
  a.hline(mx + 1, g - 1, mw - 2, C.plum4)
  for (let ey = g - wh + (tall ? 3 : 2); ey + 1 < g - mh - 1; ey += 5) {
    a.hline(hx + 1, ey, 3, C.green2).hline(hx + hw - 4, ey, 3, C.green2)
    a.hline(hx + 2, ey + 1, 2, lit ? C.gold4 : C.blue2).hline(hx + hw - 4, ey + 1, 2, lit ? C.gold4 : C.blue2)
  }
  if (w >= 18) {
    const len = clamp(w - hw - 4, 5, 8)
    bed(a, flip ? x + 1 : x + w - len - 2, g, len, tone)
  }
  const zx = flip ? hx - 3 : hx + hw + 1
  const zy = g - wh - 4
  a.hline(zx, zy, 3, C.grey9)
    .set(zx + 1, zy + 1, C.grey9)
    .hline(zx, zy + 2, 3, C.grey9)
  return finish(a)
}

function bedRow(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone } = ground(look)
  const R = room(look)
  if (!tall) {
    const ah = clamp(h, 6, R - 4)
    a.vline(x, g - ah, ah, C.tan1).vline(x + w - 1, g - ah, ah, C.tan1)
    for (let i = 0; i < w; i++) {
      const d = Math.round(2 * Math.sin((Math.PI * i) / Math.max(1, w - 1)))
      const c = mod(i >> 1, 2) ? tone[0] : C.grey8
      a.set(x + i, g - ah - 1 + d, c).set(x + i, g - ah + d, c)
    }
    if (lit) a.set(x + 1, g - ah + 2, C.gold5)
    const n = Math.max(1, Math.floor((w - 2) / 7))
    for (const bx of spread(x + 1, w - 3, n, 6)) bed(a, bx, g, 5, tone)
    return finish(a)
  }
  const H = Math.min(h + 2, R - 4)
  const fl = x + 2
  const fr = x + w - 3
  a.vline(fl, g - H, H, C.tan1).vline(fr, g - H, H, C.tan1)
  for (let y = g - 2, k = 0; y > g - H + 2; y -= 5, k++) {
    a.hline(fl + 1, y, fr - fl - 1, C.grey8)
    a.hline(fl + 1, y - 1, 2, C.grey9)
    a.hline(fl + 3, y - 1, fr - fl - 3, k % 2 ? tone[0] : C.green4)
    const tail = k % 2 ? fr + 1 : fl - 1
    a.vline(tail, y - 1, 3 + (k % 2), k % 2 ? tone[1] : C.green3)
    a.hline(fl, y + 1, fr - fl + 1, C.tan0)
    if (lit && k % 2 === 0) a.set(fr - 2, y - 2, C.gold5)
  }
  sag(a, fl - 1, fr - fl + 3, g - H - 2, 2, [C.grey8, C.grey8, C.grey7, C.grey6], false)
  return finish(a)
}

function moonShop(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h + 2 : h + 4, R - 2)
  const ry = Math.max(4, (H - 1) >> 1)
  const rx = clamp(Math.round(tall ? ry * 0.6 : ry), 4, Math.min(tall ? 11 : 10, (w >> 1) + 1))
  const ox = (flip ? 1 : -1) * Math.round(rx * 0.55)
  const cy = g - 1 - ry
  const BOTTLES = [C.green4, C.blue4, C.plum4, C.red5]
  const irx = rx - 2
  const iry = ry - 1
  for (let j = -ry; j <= ry; j++)
    for (let i = -rx; i <= rx; i++) {
      if ((i * i) / (rx * rx + 0.6) + (j * j) / (ry * ry + 0.6) > 1) continue
      const ii = i - ox
      const inner = (ii * ii) / (irx * irx + 0.6) + (j * j) / (iry * iry + 0.6) <= 1
      let c: number
      if (!inner) c = (flip ? i < 0 : i > 0) ? GOLDMOON[0] : j > ry * 0.4 ? GOLDMOON[2] : GOLDMOON[1]
      else if (j >= ry - 2) c = mod(i, 2) ? tone[0] : tone[1]
      else if (mod(j + ry, 4) === 3) c = C.tan1
      else if (mod(j + ry, 4) >= 1 && mod(i, 3) === 0)
        c = lit ? C.gold5 : BOTTLES[mod(Math.floor((j + ry) / 4), 4)]
      else c = lit ? C.plum1 : C.plum0
      a.set(cx + i, cy + j, c)
    }
  return finish(a)
}

function bottle(a: Art, bx: number, bw: number, g: number, H: number, r: Ramp, lit: boolean) {
  const nh = clamp(Math.round(H * 0.22), 2, 6)
  const nw = Math.max(2, Math.round(bw / 3))
  const bh = Math.max(3, H - nh - 2)
  const top = g - H
  const nx = bx + (bw >> 1) - (nw >> 1)
  a.rect(nx, top, nw, 2, C.tan3).hline(nx, top, nw, C.tan4)
  a.rect(nx, top + 2, nw, nh, r[1]).vline(nx, top + 2, nh, r[0])
  for (let j = 0; j < bh; j++) {
    const inset = j === 0 ? 2 : j === 1 ? 1 : 0
    const y = g - bh + j
    a.hline(bx + inset, y, bw - inset * 2, r[1])
      .set(bx + inset, y, r[0])
      .hline(bx + bw - inset - 2, y, 2, r[2])
  }
  a.hline(bx + 1, g - 1, bw - 2, r[3])
  for (let y = g - bh + 2; y < g - 3; y += 3) a.set(bx + 2, y, lit ? C.gold5 : C.grey9)
  return g - bh
}

function bottleShop(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h + 4 : h + 5, R - 2)
  const bw = clamp(Math.round(w * 0.55), 6, tall ? 16 : 12)
  const bx = w >= 18 ? (flip ? x + w - bw : x) : cx - (bw >> 1) + 1
  if (w >= 18) bottle(a, flip ? x + 1 : x + w - 6, 5, g, Math.max(6, Math.round(H * 0.5)), VIAL, lit)
  const body = bottle(a, bx, bw, g, H, GLASS, lit)
  const ly = body + Math.max(2, (g - body) >> 2)
  a.rect(bx + 1, ly, bw - 2, 3, tone[0]).hline(bx + 1, ly + 2, bw - 2, tone[1])
  const mx = bx + (bw >> 1)
  a.set(mx, ly, C.gold5)
    .set(mx - 1, ly + 1, C.gold5)
    .set(mx, ly + 2, C.gold5)
  a.rect(mx - 1, g - 4, 2, 4, C.plum0)
  if (tall) for (let y = ly + 5; y < g - 6; y += 5) a.rect(mx - 1, y, 2, 2, lit ? C.gold5 : C.green1)
  return finish(a)
}

function cloud(a: Art, x: number, w: number, g: number, ch: number) {
  a.rect(x, g - ch, w, ch, PUFF[2])
    .hline(x, g - ch, w, PUFF[0])
    .hline(x + 1, g - 1, w - 2, PUFF[3])
  for (let i = x + 2; i < x + w - 1; i += 4) {
    a.set(i - 1, g - ch - 1, PUFF[0])
      .set(i, g - ch - 1, PUFF[0])
      .set(i + 1, g - ch - 1, PUFF[0])
    a.set(i, g - ch - 2, PUFF[0])
  }
}

function crescent(a: Art, cx: number, top: number) {
  a.set(cx + 1, top, C.gold5)
    .set(cx, top + 1, C.gold5)
    .set(cx, top + 2, C.gold4)
    .set(cx + 1, top + 3, C.gold4)
}

function cloudChapel(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const ch = clamp(Math.round(h * 0.3), 3, 5)
  const pw = clamp(Math.round(w * 0.45), 6, tall ? 12 : 10) & ~1
  const px = cx - (pw >> 1) + 1
  const rh = (pw >> 1) + 1
  const ph = Math.max(4, Math.min(tall ? h - ch : h - ch, R - ch - rh - 6))
  const base = g - ch + 1
  slab(a, px, base - ph, pw, ph, PALE)
  for (let y = base - ph + 2; y + 3 <= base - 1; y += 5)
    a.rect(cx, y + 1, 2, 2, lit ? C.gold5 : C.blue3).hline(cx, y, 2, PALE[2])
  a.set(px, base - ph + 1, tone[0]).set(px + pw - 1, base - ph + 1, tone[0])
  gableRoof(a, px, pw, base - ph, rh, roofOf(look, PALE_ROOF))
  const top = base - ph - rh
  a.vline(cx, top - 2, 2, C.grey8).vline(cx + 1, top - 2, 2, C.grey7)
  crescent(a, cx, top - 6)
  cloud(a, x, w, g, ch)
  return finish(a)
}

function cloudDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h : h + 2, R - 6)
  const r = tall || w >= 20 ? 3 : 2
  let lw = w - 2
  let top = g
  for (let k = 0, cyy = g - 1 - r; cyy - r >= g - H || k === 0; k++, cyy -= r + 1) {
    const n = Math.max(1, Math.floor(lw / (r * 2)))
    const xs = spread(cx + 1 - (lw >> 1), lw, n, 1)
    for (const bx of xs) ball(a, bx, cyy, r, PUFF)
    if (k > 0 && k % 2 === 0 && n >= 2) a.rect(xs[n >> 1], cyy, 2, 2, lit ? C.gold5 : C.blue4)
    top = cyy - r
    lw = Math.max(r * 2 + 1, lw - (tall ? 2 : 4))
  }
  a.rect(cx, g - 4, 2, 4, C.blue2)
    .vline(cx - 1, g - 4, 4, tone[0])
    .vline(cx + 2, g - 4, 4, tone[0])
    .hline(cx, g - 5, 2, tone[0])
  const mx = cx + (flip ? -1 : 0)
  a.set(mx + 1, top - 1, C.gold5)
    .set(mx, top - 2, C.gold5)
    .set(mx, top - 3, C.gold4)
    .set(mx + 1, top - 4, C.gold4)
  a.set(x, g - 1, PUFF[3])
  return finish(a)
}

function plainBox(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bw = clamp(Math.round(w * 0.8), 8, tall ? 24 : 16) & ~1
  const bx = cx - (bw >> 1) + 1
  const H = tall ? Math.min(h, R - 3) : Math.min(Math.max(h, bw - 2), R - 3)
  slab(a, bx, g - H, bw, H, WAKE)
  a.hline(bx - 1, g - H - 1, bw + 2, tone[0]).hline(bx - 1, g - H, bw + 2, C.grey5)
  const n = Math.max(2, Math.floor((bw - 2) / 5))
  for (let y = g - H + 3; y + 2 <= g - 6; y += 5)
    for (const wx of spread(bx, bw, n, 2))
      a.rect(wx, y, 2, 2, lit ? C.gold5 : C.blue2).hline(wx, y + 2, 2, C.grey6)
  a.rect(cx, g - 4, 2, 4, C.tan1)
  return finish(a)
}

function plainGable(look: Look): Art {
  const { a, w, g, h, cx, tall, lit } = ground(look)
  const R = room(look)
  const bw = clamp(Math.round(w * 0.7), 8, tall ? 20 : 14) & ~1
  const bx = cx - (bw >> 1) + 1
  const rh = Math.min((bw >> 1) + 1, tall ? 8 : 6)
  const wh = Math.max(5, Math.min(tall ? h : Math.max(h - 2, bw - 4), R - rh - 4))
  slab(a, bx, g - wh, bw, wh, WAKE)
  for (let y = g - wh + 6; y < g - 3; y += 6) a.hline(bx, y, bw, C.grey5)
  for (let y = g - wh + 2; y + 2 <= g - 5; y += 6)
    for (const wx of [bx + 2, bx + bw - 4]) a.rect(wx, y, 2, 2, lit ? C.gold5 : C.blue2)
  const rr = roofOf(look, ROOF.slate)
  a.rect(bx + bw - 4, g - wh - rh - 1, 2, rh, C.grey5).hline(bx + bw - 4, g - wh - rh - 1, 2, C.grey6)
  gableRoof(a, bx, bw, g - wh, rh, rr)
  a.rect(cx, g - 4, 2, 4, C.tan1)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  nightmare_court: (look) => pick(look, [fangHouse, jawHall])(look),
  lucid_ones: (look) => pick(look, [floatHouse, floatStack])(look),
  sleep_sickness: (look) => pick(look, [yawnHouse, bedRow])(look),
  dream_merchants: (look) => pick(look, [moonShop, bottleShop])(look),
  moon_church: (look) => pick(look, [cloudChapel, cloudDome])(look),
  the_waking: (look) => pick(look, [plainBox, plainGable])(look),
}
