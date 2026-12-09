import { C, ROOF, WALL, finish, gable, wall } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { cone } from '../shapes.ts'
import { disc, ground, pick, shell, topOf } from './atomic.ts'
import { line, room } from './dyson.ts'
import { ball, fleck } from './pre-stone.ts'

const UNDYED: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const EARTH: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const TURF: Ramp = [C.green3, C.green2, C.green1, C.green0]
const LEAVES: Ramp = [C.green4, C.green3, C.green2, C.green1]
const POD: Ramp = [C.green5, C.green4, C.green3, C.green2]
const WRAP: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const RELIC: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const RUIN: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const LOG: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const FRESH: Ramp = [C.gold5, C.tan5, C.tan4, C.tan3]
const CHAR: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const DAIS: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const DAUB: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v))
const mod = (v: number, n: number) => ((v % n) + n) % n

function frame(look: Look) {
  return { ...ground(look), R: room(look) }
}

function sunrise(a: Art, sx: number, g: number, r: number, lit: boolean) {
  for (let j = 0; j < r; j++) {
    const half = Math.max(1, Math.round(Math.sqrt(r * r - j * j)))
    for (let i = -half; i < half; i++) {
      const d = Math.hypot(i + 0.5, j + 0.5)
      const c =
        d > r - 1.2
          ? lit
            ? C.red2
            : C.red3
          : d > r * 0.55
            ? lit
              ? C.red4
              : C.gold5
            : lit
              ? C.gold3
              : C.grey9
      a.set(sx + i, g - 1 - j, c)
    }
  }
  for (const k of [-2, -1, 0, 1, 2]) {
    const t = (k * Math.PI) / 6
    for (const d of [r + 1, r + 2])
      a.set(
        sx + Math.round(Math.sin(t) * d) - (k < 0 ? 1 : 0),
        g - 1 - Math.round(Math.cos(t) * d),
        d === r + 1 ? (lit ? C.gold4 : C.gold5) : C.red4,
      )
  }
}

function roundHut(
  a: Art,
  cx: number,
  g: number,
  hw: number,
  wh: number,
  dh: number,
  roof: Ramp,
  lit: boolean,
  face: number,
) {
  wall(a, cx - hw + 1, g - wh, hw * 2, wh, UNDYED, false)
  shell(a, cx, g - wh + 1, hw + 1, dh, roof)
  a.hline(cx - hw, g - wh, hw * 2 + 2, roof[3])
  const dx = face < 0 ? cx - hw + 2 : face > 0 ? cx + hw - 3 : cx
  const ddh = Math.max(2, Math.min(wh - 1, 4))
  a.rect(dx, g - ddh, 2, ddh, lit ? C.gold5 : C.tan0)
  a.set(cx, g - wh - dh, C.red4).set(cx + 1, g - wh - dh, C.grey9)
}

function dawnHuts(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.straw)
  const face = flip ? -1 : 1
  if (tall) {
    const H = clamp(h, 8, R - 16)
    const levels = H >= 20 ? 3 : 2
    const th = Math.floor(H / levels)
    const step = Math.max(2, Math.floor(w / (levels * 2 + 2)))
    for (let k = 0; k < levels; k++) {
      const tx = x + k * step
      const tw = w - k * step * 2
      const ty = g - (k + 1) * th
      a.rect(tx, ty, tw, th, EARTH[1]).rect(tx + tw - 2, ty, 2, th, EARTH[2])
      a.hline(tx, ty, tw, TURF[0]).hline(tx, ty + 1, tw, TURF[2])
      const dd = Math.max(2, Math.min(th - 3, 4))
      const dx = flip ? tx + 2 : tx + tw - 5
      if (k < levels - 1 && th >= 5) a.rect(dx, ty + th - dd, 2, dd, lit ? C.gold5 : C.tan0)
    }
    const topY = g - levels * th
    const tw = w - (levels - 1) * step * 2
    const hw = clamp((tw >> 1) - 1, 3, 7)
    sunrise(a, cx + face * hw + (face > 0 ? 1 : 0), topY, clamp(hw, 3, 6), lit)
    roundHut(a, cx, topY, hw, clamp(Math.round(hw * 0.8), 3, 5), clamp(hw, 3, 6), roof, lit, face)
    return finish(a)
  }
  const n = w >= 34 ? 3 : w >= 24 ? 2 : 1
  const r = clamp(Math.round(w * 0.22), 4, 8)
  sunrise(a, flip ? x + r - 1 : x + w - r + 1, g, r, lit)
  const slot = Math.floor((w - r * 2 + 2) / n)
  const x0 = flip ? x + r * 2 - 2 : x
  for (let k = 0; k < n; k++) {
    const hw = clamp((slot >> 1) - 1 - (k % 2), 3, 8)
    const hcx = x0 + k * slot + (slot >> 1) - 1
    const wh = clamp(Math.round(h * 0.55) - (k % 2), 4, 7)
    roundHut(a, hcx, g, hw, wh, clamp(hw + 2, 4, 8), roof, lit, face)
  }
  return finish(a)
}

function dawnFan(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.straw)
  const mh = tall ? clamp(h - 8, 3, R - 22) : 0
  const base = g - mh
  if (mh) {
    a.rect(x + 1, base, w - 2, mh, EARTH[1]).rect(x + w - 3, base, 2, mh, EARTH[2])
    a.hline(x + 1, base, w - 2, TURF[0])
    for (let y = base + 3; y < g - 1; y += 3) a.hline(x + 2, y, 2, EARTH[3])
    const dd = Math.min(mh - 1, 4)
    if (dd >= 2) a.rect(cx, g - dd, 2, dd, lit ? C.gold5 : C.tan0)
  }
  const hw = clamp(Math.round(w * 0.3), 3, 9)
  const wh = clamp(Math.round(h * 0.35), 3, 5)
  const dh = clamp(hw - 1, 3, 6)
  const L = clamp(tall ? R - mh - wh - 6 : wh + dh + Math.round(w * 0.15) + 2, wh + dh + 2, R - mh - wh - 4)
  const n = w >= 30 ? 9 : 7
  const oy = base - wh
  for (let k = 0; k < n; k++) {
    const t = -1.25 + (2.5 * k) / (n - 1)
    const len = k % 2 ? L - 2 : L
    const ex = cx + Math.round(Math.sin(t) * Math.min(len, (w >> 1) + 1))
    const ey = oy - Math.round(Math.cos(t) * len)
    line(a, cx, oy, ex, ey, k % 2 ? C.grey8 : C.gold4)
    a.set(ex, ey, k % 2 ? C.grey9 : C.gold5)
  }
  roundHut(a, cx, base, hw, wh, dh, roof, lit, 0)
  return finish(a)
}

function tent(a: Art, cx: number, g: number, hw: number, ht: number, roof: Ramp) {
  for (let j = 0; j < ht; j++) {
    const half = Math.max(1, Math.round((hw * (j + 1)) / ht))
    for (let i = -half + 1; i <= half; i++)
      a.set(
        cx + i,
        g - ht + j,
        j < 2 ? roof[i > 0 ? 2 : 1] : i <= 0 ? WRAP[0] : i === half ? WRAP[2] : WRAP[1],
      )
  }
  for (let j = 3; j < ht - 1; j += 2) a.set(cx - Math.round((hw * (j + 1)) / ht) + 1, g - ht + j, WRAP[3])
  const dd = Math.max(1, Math.min(3, ht - 2))
  a.vline(cx, g - dd, dd, C.grey2)
}

function wrapDome(a: Art, cx: number, g: number, hw: number, ht: number, roof: Ramp) {
  shell(a, cx, g, hw, ht, WRAP)
  for (let y = g - ht + 2; y < g - 1; y += 2)
    for (let i = -hw; i <= hw; i++)
      if (a.get(cx + i, y) === WRAP[1] && mod(i + y, 3) === 0) a.set(cx + i, y, WRAP[2])
  a.hline(cx - 1, g - ht - 1, 4, roof[1]).set(cx, g - ht - 2, roof[0])
  a.rect(cx, g - Math.min(3, ht - 1), 2, Math.min(3, ht - 1), C.grey2)
}

function candles(a: Art, x0: number, x1: number, g: number, lit: boolean) {
  for (let i = x0; i <= x1; i += 3) a.set(i, g - 1, C.grey9).set(i, g - 2, lit ? C.gold5 : C.gold4)
}

function dish(a: Art, cx: number, cy: number, r: number) {
  const ry = Math.max(2, Math.round(r * 0.45))
  for (let j = -ry; j <= ry; j++) {
    const half = Math.max(1, Math.round(r * Math.sqrt(1 - (j * j) / ((ry + 0.5) * (ry + 0.5)))))
    for (let i = -half; i <= half; i++) {
      const edge = Math.abs(i) >= half - 1 || j === -ry
      const c = j <= 0 ? (edge ? C.grey8 : RELIC[3]) : i < 0 ? RELIC[1] : RELIC[2]
      a.set(cx + i, cy + j, c)
    }
  }
  a.set(cx + (r >> 1), cy + 1, C.red2)
    .set(cx - (r >> 1), cy + 1, C.tan1)
    .set(cx - 1, cy + ry - 1, C.red1)
  line(a, cx, cy, cx + (r >> 1), cy - r + 1, C.grey5)
  a.set(cx + (r >> 1), cy - r, C.red4)
}

function shrineHomes(a: Art, x: number, w: number, g: number, h: number, roof: Ramp, round: boolean) {
  const th = clamp(Math.round(h * 0.7), 5, 9)
  const thw = clamp(Math.round(w * 0.16), 3, 5)
  const at = [x + thw - 1, x + w - thw - 1]
  if (w >= 30) at.push(x + thw * 3 + 1, x + w - thw * 3 - 3)
  for (const hx of at) {
    if (round) wrapDome(a, hx, g, thw + 1, th - 1, roof)
    else tent(a, hx, g, thw, th, roof)
  }
}

function dishShrine(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.hide)
  const r = clamp(Math.round(w * 0.28), 4, 9)
  const ry = Math.max(2, Math.round(r * 0.45))
  const mast = tall ? clamp(h, 4, R - ry * 2 - r - 4) : clamp(Math.round(h * 0.5), 3, 6)
  a.rect(cx, g - mast, 2, mast, C.red1).vline(cx, g - mast, mast, C.red2)
  if (tall) for (let y = g - mast + 2; y < g - 3; y += 4) a.set(cx - 1, y, C.red2).set(cx + 2, y + 2, C.red1)
  a.rect(cx - 2, g - 2, 6, 2, RELIC[2]).hline(cx - 2, g - 2, 6, RELIC[0])
  dish(a, cx, g - mast - ry, r)
  a.hline(cx, g - mast + 1, 2, C.grey9).set(cx + 2, g - mast + 2, C.grey9)
  shrineHomes(a, x, w, g, h, roof, false)
  candles(a, cx - 2, cx + 4, g - 2, lit)
  return finish(a)
}

function pillarShrine(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.hide)
  const cw = clamp(Math.round(w * 0.2), 3, 6)
  const H = clamp(tall ? h + 4 : h + 3, 8, R - 6)
  const px = cx - (cw >> 1) + 1
  for (let i = 0; i < cw; i++) {
    const top = g - H + mod(i * 5 + 2, 3)
    a.vline(px + i, top, g - top, i === 0 ? RELIC[0] : i === cw - 1 ? RELIC[3] : RELIC[1])
  }
  line(a, px + 1, g - H, px - 1, g - H - 3, C.red1)
  line(a, px + cw - 2, g - H + 1, px + cw, g - H - 2, C.tan1)
  a.set(px + 1, g - H + 4, RELIC[3]).set(px + 2, g - H + 5, RELIC[3])
  const sign = g - Math.round(H * 0.55)
  a.hline(px, sign, cw, C.red3).hline(px, sign + 1, cw, C.grey9)
  for (let y = g - H + 5; y < g - 3; y += 4) {
    if (y === sign || y === sign + 1) continue
    a.hline(px, y, cw, C.grey9)
    a.set(px + cw, y + 1, roof[1])
  }
  a.rect(cx, g - 3, 2, 3, lit ? C.gold5 : C.grey2)
  shrineHomes(a, x, w, g, h, roof, true)
  candles(a, cx - 3, cx + 4, g, lit)
  return finish(a)
}

function egg(a: Art, cx: number, g: number, r: number, h: number, ramp: Ramp) {
  for (let j = 0; j < h; j++) {
    const t = (j + 0.5) / h
    const q = (t - 0.6) / 0.6
    const half = Math.max(1, Math.round(r * Math.sqrt(Math.max(0, 1 - q * q))))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      a.set(cx + i, g - h + j, u < 0.3 ? ramp[0] : u < 0.65 ? ramp[1] : u < 0.88 ? ramp[2] : ramp[3])
    }
  }
}

function eggPod(a: Art, cx: number, g: number, r: number, h: number, roof: Ramp, lit: boolean) {
  egg(a, cx, g, r, h, POD)
  const band = g - Math.round(h * 0.62)
  for (let i = -r; i <= r + 1; i++)
    if (a.get(cx + i, band)) a.set(cx + i, band, i > r >> 1 ? roof[2] : roof[1])
  const dd = Math.max(2, Math.min(3, h - 4))
  a.rect(cx, g - dd, Math.min(2, r), dd, lit ? C.gold5 : C.green0)
}

function eggRows(look: Look): Art {
  const { a, w, x, g, h, tall, lit, R } = frame(look)
  const roof = roofOf(look, ROOF.moss)
  const r = w <= 14 ? 2 : w <= 24 ? 3 : 4
  const eh = r * 2 + 2
  const n = Math.max(1, Math.floor((w + 1) / (r * 2 + 1)))
  const x0 = x + ((w - (n * (r * 2 + 1) - 1)) >> 1)
  const sh = eh + 3
  const levels = tall ? clamp(Math.floor(Math.min(h + 6, R - 5) / sh), 1, 4) : 1
  if (tall) {
    a.vline(x - 1, g - levels * sh - 1, levels * sh + 1, LOG[1]).vline(
      x + w,
      g - levels * sh - 1,
      levels * sh + 1,
      LOG[3],
    )
    a.hline(x - 2, g - levels * sh - 2, w + 4, roof[1]).hline(x - 1, g - levels * sh - 3, w + 2, roof[0])
  }
  for (let k = 0; k < levels; k++) {
    const base = g - k * sh
    a.hline(x - 1, base - 2, w + 2, LOG[0]).hline(x - 1, base - 1, w + 2, LOG[2])
    for (let i = 0; i < n; i++) {
      const ecx = x0 + i * (r * 2 + 1) + r - 1
      eggPod(a, ecx, base - 2, r, eh, roof, lit && mod(i + k, 2) === 0)
      if (i > 0) a.vline(ecx - r - 1, base - 4, 2, LOG[1]).set(ecx - r - 1, base - 5, C.grey9)
    }
  }
  return finish(a)
}

function vaultMound(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.moss)
  if (tall) {
    const H = clamp(h + 4, 12, R - 4)
    const r = clamp((w >> 1) - 1, 5, 10)
    egg(a, cx, g, r, H, POD)
    for (let y = g - H + 4; y < g - 2; y += 5)
      for (let i = -r; i <= r + 1; i++) if (a.get(cx + i, y)) a.set(cx + i, y, i > r >> 1 ? roof[2] : roof[1])
    for (let y = g - H + 6; y < g - 6; y += 5)
      for (let i = -r + 3; i < r - 2; i += 4)
        if (a.get(cx + i, y) && a.get(cx + i + 1, y + 1)) a.rect(cx + i, y, 2, 2, lit ? C.gold5 : C.green0)
    a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.grey2)
    a.hline(x, g - 1, w, EARTH[1])
    return finish(a)
  }
  const mh = clamp(Math.round(w * 0.35), 5, Math.min(h + 2, R - 8))
  shell(a, cx, g, (w >> 1) + 1, mh, TURF)
  fleck(a, TURF[1], TURF[0], 9)
  const dr = clamp(Math.round(mh * 0.35), 2, 4)
  disc(a, cx, g - dr - 1, dr + 1, RELIC[2])
  disc(a, cx, g - dr - 1, dr, RELIC[0])
  a.hline(cx - dr + 1, g - dr - 1, dr * 2 - 1, RELIC[2]).vline(cx, g - dr * 2, dr * 2 - 1, RELIC[2])
  a.set(cx, g - dr - 1, lit ? C.gold5 : C.gold3)
  const n = Math.max(2, Math.floor(w / 6))
  for (let k = 0; k < n; k++) {
    const px = x + 2 + Math.round((k * (w - 5)) / (n - 1))
    const y = topOf(a, px, 0, g)
    if (y < g) egg(a, px, y + 2, 2, 4, roof)
  }
  for (let i = x - 2; i < x + w + 2; i += 3) if (!a.get(i, g - 1)) a.set(i, g - 1, C.green4)
  return finish(a)
}

function smoke(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) a.set(x + ((k >> 1) & 1), y - k, k % 2 ? C.grey5 : C.grey4)
}

function burntHut(
  a: Art,
  cx: number,
  g: number,
  hw: number,
  wh: number,
  ch: number,
  roof: Ramp,
  lit: boolean,
) {
  for (let i = -hw + 1; i <= hw; i++) {
    a.vline(cx + i, g - wh, wh, i === hw ? FRESH[3] : i & 1 ? FRESH[1] : FRESH[0])
    a.vline(cx + i, g - wh, 1 + mod(i * 7, 3), CHAR[1])
  }
  const top = g - wh - ch
  const n = Math.max(3, Math.round(hw / 2) * 2 + 1)
  a.hline(cx - hw, g - wh - 1, hw * 2 + 2, CHAR[3])
  for (let k = 0; k < n; k++) {
    const ex = cx - hw + Math.round((k * (2 * hw + 1)) / (n - 1))
    line(a, cx, top, ex, g - wh - 1, k % 2 ? CHAR[2] : CHAR[0])
  }
  const pw = Math.max(2, hw >> 1)
  for (let j = 0; j < 3; j++)
    for (let i = 0; i < pw - j; i++)
      a.set(cx - hw + 1 + j + i, g - wh - 2 - j, mod(i + j, 3) === 2 ? CHAR[1] : roof[j === 0 ? 2 : 1])
  const dd = Math.max(2, Math.min(wh - 1, 4))
  a.rect(cx, g - dd, 2, dd, lit ? C.red3 : CHAR[3])
  a.set(cx - hw + 2, g - wh, lit ? C.red4 : C.red3).set(cx + hw - 1, g - wh + 1, lit ? C.gold5 : C.red2)
  smoke(a, cx + 1, top - 2, 4)
}

function burntCone(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.straw)
  if (tall) {
    const hw = clamp(Math.round(w * 0.32), 3, 7)
    const legs = clamp(h - 10, 4, R - 22)
    const py = g - legs
    for (const sx of [x + 1, cx, x + w - 2]) a.vline(sx, py, legs, sx === cx ? CHAR[1] : FRESH[2])
    line(a, x + 1, g - 2, cx, py + 1, CHAR[0])
    a.hline(x, py - 2, w, FRESH[0]).hline(x, py - 1, w, FRESH[3])
    for (let i = x; i < x + w; i += 3) a.set(i, py - 1, CHAR[1])
    burntHut(a, cx, py - 2, hw, clamp(Math.round(hw * 0.7), 3, 5), clamp(hw + 1, 4, 8), roof, lit)
    line(a, x + w - 4, g - 1, x + w + 1, py + 1, CHAR[2])
    return finish(a)
  }
  const n = w >= 30 ? 2 : 1
  const slot = Math.floor(w / n)
  for (let k = 0; k < n; k++) {
    const hw = clamp(Math.round(slot * 0.38) - k, 3, 9)
    const wh = clamp(Math.round(h * 0.45), 3, 5)
    burntHut(a, x + k * slot + (slot >> 1) - 1, g, hw, wh, clamp(hw + 1, 4, 9), roof, lit)
  }
  return finish(a)
}

function fallenGable(look: Look): Art {
  const { a, w, x, g, h, tall, lit, R, flip } = frame(look)
  const roof = roofOf(look, ROOF.straw)
  const half = clamp(Math.round(w * (w >= 30 ? 0.3 : 0.38)), 4, tall ? 11 : 9)
  const wh = clamp(tall ? h - half : Math.round(h * 0.35), 2, Math.min(tall ? 16 : 5, R - half - 6))
  const hx = flip ? x + half - 1 : x + w - half - 1
  const top = g - wh - half
  for (let d = 0; d < half; d++)
    for (let y = top + d + 1; y < g; y++) {
      a.set(hx - d, y, d & 1 ? FRESH[1] : FRESH[0])
      a.set(
        hx + 1 + d,
        y,
        y < top + half + 2 ? (mod(d + y, 3) ? CHAR[1] : CHAR[2]) : d & 1 ? FRESH[2] : FRESH[1],
      )
    }
  for (let d = 0; d < half + 1; d++) {
    a.set(hx - d, top + d, roof[0]).set(hx - d, top + d + 1, roof[1])
    if (d > 0 && d < half) a.set(hx - d + 1, top + d + 1, d % 3 === 1 ? CHAR[1] : roof[1])
  }
  line(a, hx + 1, top, hx + half, top + half - 1, CHAR[0])
  const dd = Math.max(2, Math.min(wh + 1, 5))
  a.rect(hx, g - dd, 2, dd, lit ? C.red4 : CHAR[3])
  a.hline(hx - 1, g - dd - 1, 4, CHAR[1])
  if (tall)
    for (let y = g - dd - 5; y > top + half + 1; y -= 5) {
      a.rect(hx - (half >> 1), y, 2, 2, CHAR[3]).vline(hx - (half >> 1), y - 2, 2, CHAR[1])
      a.rect(hx + (half >> 1), y, 2, 2, lit ? C.red3 : CHAR[3])
    }
  const fx = flip ? hx + half + 1 : hx - half - 1
  const dir = flip ? 1 : -1
  line(a, fx, g - 1, fx + dir * 3, g - 4, CHAR[0])
  const free = w - half * 2 - 1
  const logs = clamp(free >> 1, 1, 4)
  for (let k = 0; k < logs; k++) {
    const lx = flip ? x + w - 1 - k * 2 : x + k * 2
    a.rect(lx, g - 2, 2, 2, FRESH[1]).set(lx + (flip ? 0 : 1), g - 1, FRESH[3])
    if (k < logs - 1) a.rect(lx + dir, g - 4, 2, 2, FRESH[0]).set(lx + dir + (flip ? 0 : 1), g - 3, FRESH[3])
  }
  return finish(a)
}

function bloom(a: Art, x0: number, x1: number, y0: number, y1: number, tone: number, every: number) {
  for (let y = y0; y < y1; y++)
    for (let i = x0; i <= x1; i++) {
      const c = a.get(i, y)
      if ((c === LEAVES[0] || c === LEAVES[1]) && mod(i * 7 + y * 3, every) === 0) a.set(i, y, tone)
    }
}

function vineDome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const [tone] = accent(look)
  if (tall) {
    const pw = clamp(Math.round(w * 0.5), 6, 14)
    const H = clamp(h + 4, 12, R - 6)
    const px = cx - (pw >> 1) + 1
    wall(a, px, g - H, pw, H, RUIN, false)
    for (let i = 0; i < pw; i++)
      a.vline(px + i, g - H - 1 - mod(i * 3, 2), 1 + mod(i * 3, 2), RUIN[i === pw - 1 ? 3 : 1])
    for (let y = g - H + 3; y < g - 6; y += 6) {
      a.rect(px + 2, y, 2, 3, lit ? C.gold5 : C.grey1)
      if (pw >= 10) a.rect(px + pw - 4, y + 3, 2, 3, lit ? C.gold4 : C.grey1)
    }
    for (let y = g - H - 2; y < g; y++)
      for (let i = -1; i <= pw; i++) {
        const lean = mod(i * 5 + y * 3, 11)
        const edge = i < 0 || i === pw
        const cover = y < g - H + 3 || lean < 5 || (i < pw >> 1 && mod(y + (i >> 1), 7) < 3)
        if (!cover || (edge && lean > 2)) continue
        if (a.get(px + i, y) === C.gold5 || a.get(px + i, y) === C.gold4 || a.get(px + i, y) === C.grey1)
          continue
        a.set(px + i, y, lean < 2 ? LEAVES[0] : lean < 4 ? LEAVES[1] : i > pw >> 1 ? LEAVES[2] : LEAVES[1])
      }
    shell(a, cx, g - H + 1, (pw >> 1) + 2, 4, LEAVES)
    for (let i = px - 1; i <= px + pw; i += 3) a.vline(i, g - H + 2, 3 + mod(i, 4), C.green1)
    shell(a, x + 2, g, 3, 3, LEAVES)
    shell(a, x + w - 3, g, 3, 4, LEAVES)
    a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.green0).hline(cx - 1, g - 5, 4, C.tan3)
    bloom(a, x - 2, x + w + 2, g - H - 6, g, tone, 9)
    return finish(a)
  }
  const hw = clamp(Math.round(w * 0.45), 5, 17)
  const dh = clamp(Math.round(hw * 0.9), 5, Math.min(h + 3, R - 6))
  shell(a, cx, g, hw, dh, LEAVES)
  fleck(a, LEAVES[1], LEAVES[0], 7)
  fleck(a, LEAVES[2], LEAVES[3], 5, 2)
  a.vline(cx + 2, g - dh - 2, 2, C.green2)
    .set(cx + 3, g - dh - 2, C.green3)
    .set(cx + 1, g - dh - 3, C.green3)
  const dd = Math.min(4, dh - 2)
  a.rect(cx, g - dd, 2, dd, lit ? C.gold4 : C.green0).hline(cx - 1, g - dd - 1, 4, C.tan3)
  if (hw >= 7) a.rect(cx - (hw >> 1) - 1, g - dd, 2, 2, lit ? C.gold5 : C.grey3)
  for (let i = cx - hw + 2; i < cx + hw; i += 4) {
    const y = topOf(a, i, 0, g)
    if (y < g - 4) a.vline(i, y + 2, 2 + mod(i, 3), C.green1)
  }
  bloom(a, x - 2, x + w + 2, g - dh, g, tone, 8)
  return finish(a)
}

function rootRuin(look: Look): Art {
  const { a, w, g, h, tall, lit, cx, R, flip } = frame(look)
  const roof = roofOf(look, ROOF.hide)
  const ww = clamp(Math.round(w * 0.7), 8, w)
  const wh = tall ? clamp(h, 8, R - 16) : clamp(Math.round(h * 0.6), 4, 8)
  const wx = cx - (ww >> 1) + 1
  const ry = clamp(Math.round(w * 0.18), 3, Math.min(7, (R - wh - 6) >> 1))
  const rx = clamp(Math.round(w * 0.3), 4, 10)
  const tx = cx + (flip ? -2 : 1)
  const cy = g - wh - ry - (tall ? 3 : 2)
  a.rect(tx, cy, 2, g - cy - 2, C.tan1).vline(tx + 1, cy, g - cy - 2, C.tan0)
  const gap0 = wx + (ww >> 2)
  const gap1 = wx + ww - (ww >> 2)
  for (let i = 0; i < ww; i++) {
    const col = wx + i
    const dip = col > gap0 && col < gap1 ? Math.round(wh * 0.4) : 0
    const top = g - wh + dip + mod(i * 5 + 1, 3)
    for (let y = top; y < g; y++) {
      const c =
        i === ww - 1
          ? RUIN[3]
          : mod(y - g, 3) === 0 && mod(i + y, 4) !== 0
            ? RUIN[2]
            : i < 2
              ? RUIN[0]
              : RUIN[1]
      a.set(col, y, c)
    }
  }
  const sx = flip ? wx + ww - 1 : wx
  const sd = flip ? -1 : 1
  for (let t = 0; t < 3; t++)
    line(a, sx - sd * 2, g - wh + 1 + t, sx + sd * Math.round(ww * 0.35), g - wh - 3 + t, roof[t])
  const dd = Math.min(4, wh - 1)
  a.rect(wx + 2, g - dd, 2, dd, lit ? C.gold4 : C.green0)
  if (tall) for (let y = g - wh + 4; y < g - 6; y += 5) a.rect(wx + ww - 4, y, 2, 2, lit ? C.gold5 : C.green0)
  ball(a, tx + 1, cy, rx, ry, LEAVES)
  fleck(a, LEAVES[1], LEAVES[0], 7)
  for (let i = tx - rx + 2; i < tx + rx; i += 3) a.vline(i, cy + ry - 1, 2 + mod(i, 4), C.green1)
  for (let i = wx; i < wx + ww; i += 3) {
    const y = topOf(a, i, cy + ry + 1, g)
    if (y < g - 2) a.vline(i, y, 2, C.green2)
  }
  return finish(a)
}

function stakes(a: Art, x0: number, x1: number, g: number, sh: number, gap0: number, gap1: number) {
  for (let i = x0; i <= x1; i++) {
    if (i >= gap0 && i <= gap1) continue
    const k = (i - x0) >> 1
    const first = (i - x0) % 2 === 0
    const hh = sh + (k % 2) - (first ? 0 : 1)
    a.vline(i, g - hh, hh, first ? LOG[2] : LOG[3])
    if (first) a.set(i, g - hh, LOG[0])
  }
  a.vline(gap0 - 1, g - sh - 2, sh + 2, LOG[3]).vline(gap1 + 1, g - sh - 2, sh + 2, LOG[3])
  a.set(gap0 - 1, g - sh - 3, LOG[0]).set(gap1 + 1, g - sh - 3, LOG[0])
}

function palisade(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx, R } = frame(look)
  const roof = roofOf(look, ROOF.hide)
  if (tall) {
    const tw = clamp(Math.round(w * 0.35), 4, 8)
    const tx = cx - (tw >> 1) + 1
    const ch = clamp(tw, 4, 7)
    const H = clamp(h + 2, 10, R - ch - 4)
    for (let i = 0; i < tw; i++) a.vline(tx + i, g - H, H, i === tw - 1 ? LOG[3] : i % 2 ? LOG[2] : LOG[1])
    for (let y = g - H + 4; y < g - 2; y += 5) a.hline(tx, y, tw, LOG[3])
    a.hline(tx - 2, g - H - 1, tw + 4, LOG[0]).hline(tx - 2, g - H, tw + 4, LOG[3])
    cone(a, cx, g - H - 1 - ch, tw + 6, ch, roof)
    a.rect(cx, g - H + 2, 2, 2, lit ? C.gold5 : C.tan0)
    a.vline(cx + 1, g - H - ch - 3, 2, LOG[3]).rect(cx + 2, g - H - ch - 3, 2, 1, C.red3)
    a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.tan0)
    stakes(a, x - 1, x + w, g, clamp(Math.round(h * 0.25), 4, 7), cx - 1, cx + 2)
    return finish(a)
  }
  const hw = clamp(Math.round(w * 0.3), 3, 8)
  const wh = clamp(Math.round(h * 0.6), 4, 7)
  const ch = clamp(hw + 2, 4, 9)
  wall(a, cx - hw + 1, g - wh, hw * 2, wh, DAUB)
  cone(a, cx, g - wh - ch, hw * 2 + 4, ch, roof)
  a.rect(cx, g - 3, 2, 3, lit ? C.gold4 : C.tan0)
  if (w >= 30) {
    for (const ox of [x + 3, x + w - 5]) {
      cone(a, ox, g - wh - 2, 6, 5, roof)
      a.rect(ox - 1, g - wh + 3, 4, wh - 3, DAUB[1])
    }
  }
  stakes(a, x - 1, x + w, g, clamp(wh - 1, 3, 6), cx - 1, cx + 2)
  return finish(a)
}

function throne(a: Art, tcx: number, ty: number, bh: number) {
  a.rect(tcx - 1, ty - 2, 4, 2, LOG[1]).hline(tcx - 1, ty - 2, 4, LOG[0])
  a.vline(tcx - 2, ty - bh, bh, LOG[2]).vline(tcx + 3, ty - bh, bh, LOG[3])
  a.rect(tcx - 1, ty - bh, 4, bh - 2, C.red2).hline(tcx - 1, ty - bh, 4, C.red3)
  a.set(tcx - 2, ty - bh - 1, C.grey9).set(tcx - 3, ty - bh - 2, C.grey9)
  a.set(tcx + 3, ty - bh - 1, C.grey9).set(tcx + 4, ty - bh - 2, C.grey9)
  a.set(tcx, ty - bh - 1, C.gold3).set(tcx + 1, ty - bh - 1, C.gold3)
}

function throneHut(look: Look): Art {
  const { a, w, x, g, h, tall, lit, R, flip } = frame(look)
  const roof = roofOf(look, ROOF.hide)
  const half = clamp(Math.round(w * 0.22), 3, 7)
  const wh = clamp(Math.round(h * 0.4), 2, 4)
  const thick = half >= 5 ? 3 : 2
  const inset = half >= 5 ? 2 : 1
  const hx = flip ? x + half - 1 : x + w - half - 1
  const top = g - wh - (half + thick - 1)
  const wy = gable(a, hx, top, half, roof, WALL.daub, thick, false, inset)
  wall(a, hx - half + 1 + inset, wy, (half - inset) * 2, wh, WALL.daub, false)
  const dd = Math.min(wh + 1, 4)
  a.rect(hx, g - dd, 2, dd, lit ? C.gold4 : C.tan0)
  const steps = tall ? clamp(Math.floor((h - 4) / 3), 2, Math.floor((R - 14) / 3)) : 2
  const stepH = tall ? 3 : 2
  const dw0 = clamp(Math.round(w * 0.45), 6, 16)
  const tcx = flip ? x + w - (dw0 >> 1) : x + (dw0 >> 1) - 1
  for (let s = 0; s < steps; s++) {
    const sw = Math.max(6, dw0 - s * 2)
    const sx = tcx - (sw >> 1) + 1
    const sy = g - (s + 1) * stepH
    a.rect(sx, sy, sw, stepH, DAIS[1])
      .hline(sx, sy, sw, DAIS[0])
      .vline(sx + sw - 1, sy, stepH, DAIS[3])
  }
  const ty = g - steps * stepH
  throne(a, tcx, ty, tall ? 7 : clamp(h - 3, 5, 6))
  const px = flip ? tcx - 4 : tcx + 5
  const ph = Math.min(R - 4, steps * stepH + 9)
  a.vline(px, g - ph, ph, LOG[2])
  a.rect(px + (flip ? -3 : 1), g - ph + 1, 3, 3, C.red3).set(px + (flip ? -3 : 3), g - ph + 3, 0)
  if (lit) a.set(px, g - ph - 1, C.gold5)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  first_dawn: (look) => pick(look, [dawnHuts, dawnFan])(look),
  remembered_sins: (look) => pick(look, [dishShrine, pillarShrine])(look),
  seed_vaults: (look) => pick(look, [eggRows, vaultMound])(look),
  second_fall: (look) => pick(look, [burntCone, fallenGable])(look),
  wild_returned: (look) => pick(look, [vineDome, rootRuin])(look),
  the_same_mistakes: (look) => pick(look, [palisade, throneHut])(look),
}
