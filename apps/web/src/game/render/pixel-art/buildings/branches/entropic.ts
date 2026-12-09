import { C, finish } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { spread } from '../house-forms.ts'
import { ground, pick, shell } from './atomic.ts'
import { line } from './lunar.ts'
import type { EraHome } from '../home-by-era.ts'

export const room = (look: Look) => look.fh * 8 + 22
export const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v))
export const mod = (v: number, n: number) => ((v % n) + n) % n

export function slab(a: Art, x: number, y: number, w: number, h: number, r: Ramp) {
  if (w < 1 || h < 1) return
  a.rect(x, y, w, h, r[1]).vline(x, y, h, r[0])
  if (w > 2) a.vline(x + w - 1, y, h, r[2])
  if (h > 2) a.hline(x, y + h - 1, w, r[3])
}

export function oval(a: Art, cx: number, cy: number, rx: number, ry: number, c: number) {
  for (let j = -ry; j <= ry; j++)
    for (let i = -rx; i <= rx; i++)
      if ((i * i) / (rx * rx + 0.6) + (j * j) / (ry * ry + 0.6) <= 1) a.set(cx + i, cy + j, c)
}

export function ball(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      if (i * i + j * j > r * r + r * 0.6) continue
      a.set(cx + i, cy + j, i + j < -r * 0.5 ? ramp[0] : i + j > r * 0.7 ? ramp[2] : ramp[1])
    }
}

const RUST: Ramp = [C.red5, C.gold3, C.gold2, C.gold1]
const RUBBLE: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const LEAF: Ramp = [C.green4, C.green3, C.green2, C.green1]
const MOSSY: Ramp = [C.grey7, C.grey6, C.green1, C.grey4]
const SHELL: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const DRIFT: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const CONC: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const GIRDER: Ramp = [C.blue3, C.blue2, C.blue1, C.blue0]
const PLANK: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const DEAD: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const FROST: Ramp = [C.grey8, C.grey6, C.blue2, C.blue1]
const DIMSTONE: Ramp = [C.grey5, C.grey4, C.blue1, C.blue0]

function jagged(a: Art, x: number, w: number, top: number, depth: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const d = mod(i * 5 + seed * 3, 7) % (depth + 1)
    for (let y = top; y < top + d; y++) a.set(x + i, y, 0)
  }
}

function crown(a: Art, cx: number, y: number, n: number, tone: readonly [number, number], flip: boolean) {
  const xs = Array.from({ length: n }, (_, k) => cx - (n - 1) + k * 2)
  a.hline(xs[0], y, xs[n - 1] - xs[0] + 1, C.gold4)
  xs.forEach((sx, k) => {
    const tall = k === n >> 1 ? 3 : 2
    const bent = k === (flip ? n - 1 : 0)
    for (let t = 1; t <= tall; t++) a.set(sx + (bent && t > 1 ? (flip ? t - 1 : 1 - t) : 0), y - t, C.gold4)
    a.set(sx, y, k % 2 ? tone[0] : C.gold5)
  })
}

function scrapThrone(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const steps = w >= 22 ? 3 : w >= 14 ? 2 : 1
  for (let k = 0; k < steps; k++) slab(a, x + k * 2, g - 2 * (k + 1), w - k * 4, 2, RUBBLE)
  jagged(a, x, w, g - 2 * steps, 1, look.variant)
  const base = g - steps * 2
  const tw = clamp(w - steps * 4 + 2, 6, tall ? 18 : 14)
  const tx = cx - (tw >> 1) + 1
  const H = Math.min(tall ? h + 4 : h + 6, R - 4)
  const back = Math.max(6, H - steps * 2)
  const seat = clamp(Math.round(back * 0.35), 3, 7)
  slab(a, tx + 2, base - back, tw - 4, back, RUST)
  for (let y = base - back + 3; y < base - seat - 1; y += 4) a.hline(tx + 3, y, Math.max(1, tw - 6), RUST[2])
  slab(a, tx, base - seat - 2, 2, seat + 2, RUST)
  slab(a, tx + tw - 2, base - seat - 2, 2, seat + 2, RUST)
  slab(a, tx + 1, base - seat, tw - 2, seat, RUST)
  a.hline(tx + 1, base - seat, tw - 2, C.red4)
  a.rect(cx, base - seat + 1, 2, seat - 1, lit ? C.gold5 : C.grey0)
  if (tall)
    for (let y = base - back + 4; y < base - seat - 3; y += 5) a.rect(cx, y, 2, 2, lit ? C.red5 : C.grey1)
  else a.set(cx, base - back + 3, lit ? C.red5 : C.grey1)
  crown(a, cx, base - back, clamp((tw - 4) >> 1, 2, 4), tone, flip)
  return finish(a)
}

function scrapKeep(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h : h + 2, R - 6)
  if (w >= 16) {
    const sw = Math.min(8, w >> 2) + 2
    const sx = flip ? x + w - sw : x
    const sh = Math.max(4, Math.round(H * 0.5))
    slab(a, sx, g - sh, sw, sh, RUBBLE)
    jagged(a, sx, sw, g - sh, 3, look.variant + 1)
  }
  let y = g
  let bw = clamp(Math.round(w * 0.6), 7, tall ? 20 : 16)
  let k = 0
  let top = g
  let bx = cx
  while (y > g - H) {
    const lh = Math.min(tall ? 6 : 5, y - (g - H))
    if (lh < 2) break
    const off = k % 2 ? (flip ? 1 : -1) : 0
    bx = cx - (bw >> 1) + 1 + off
    slab(a, bx, y - lh, bw, lh, RUST)
    a.hline(bx, y - lh, bw, RUST[0])
    for (let i = bx + 2; i < bx + bw - 2; i += 3) a.set(i, y - lh + 1, RUST[3])
    if (lh >= 4 && k > 0) a.rect(bx + 2, y - lh + 2, 1, 2, lit ? C.gold5 : C.grey1)
    top = y - lh
    y -= lh
    bw = Math.max(6, bw - 2)
    k++
  }
  a.rect(cx, g - 4, 2, 4, lit ? C.gold4 : C.grey0)
  a.hline(bx, top, bw + 2, tone[0])
  crown(a, cx, top - 1, clamp((bw - 2) >> 1, 2, 3), tone, !flip)
  return finish(a)
}

function tree(a: Art, tx: number, g: number, trunk: number, r: number, fruit: number) {
  a.vline(tx, g - trunk, trunk, C.tan1).vline(tx + 1, g - trunk, trunk, C.tan0)
  const cy = g - trunk - r + 1
  ball(a, tx, cy, r, LEAF)
  for (let j = -r + 1; j < r; j += 2)
    for (let i = -r + 1 + mod(j, 2); i < r; i += 3) if (a.get(tx + i, cy + j)) a.set(tx + i, cy + j, fruit)
}

function orchardRuin(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h : h + 1, R - 8)
  const r = clamp(Math.round(w / 7), 2, tall ? 6 : 4)
  const fruits = [C.red4, tone[0]]
  tree(a, x + r - 1, g, Math.min(H + 2, R - 2 * r - 1), r, fruits[0])
  if (w >= 16) tree(a, x + w - r - 1, g, Math.min(H, R - 2 * r - 1), r, fruits[1])
  const wx = x + 2
  const ww = w - 4
  slab(a, wx, g - H, ww, H, MOSSY)
  jagged(a, wx, ww, g - H, tall ? 4 : 2, look.variant)
  const ow = ww >= 10 ? 4 : 2
  const oh = Math.min(H - 3, tall ? 8 : 5)
  const ox = cx - (ow >> 1) + 1
  a.rect(ox, g - oh, ow, oh, C.green0).hline(ox + 1, g - oh - 1, ow - 2, C.green0)
  a.set(ox + (flip ? 0 : ow - 1), g - 1, lit ? C.gold5 : C.green2)
  if (tall)
    for (let y = g - H + 5; y < g - oh - 3; y += 6)
      for (const hx of spread(wx, ww, Math.max(2, Math.floor(ww / 6)), 2))
        a.rect(hx, y, 2, 3, mod(hx + y, 3) ? C.green1 : lit ? C.gold5 : C.green0)
  for (let i = wx; i < wx + ww; i++) {
    let t = g - H
    while (t < g && !a.get(i, t)) t++
    const n = mod(i * 3 + look.variant, 4)
    for (let j = 0; j < n; j++) if (a.get(i, t + j)) a.set(i, t + j, j ? C.green2 : C.green3)
  }
  for (let i = x; i < x + w; i += 2) if (!a.get(i, g - 1)) a.set(i, g - 1, C.green3)
  return finish(a)
}

function treeTower(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const tw = clamp(Math.round(w * 0.45), 5, 12)
  const th = tall ? Math.min(h - 4, R - 12) : Math.max(5, h - 3)
  const tx = cx - (tw >> 1) + 1
  slab(a, tx, g - th, tw, th, MOSSY)
  const cr = clamp(Math.min(Math.round(w * 0.3), (R - th) >> 1), 3, tall ? 9 : 6)
  const cy = g - th - cr + 2
  ball(a, cx, cy, cr, LEAF)
  for (let j = -cr + 2; j < cr; j += 3)
    for (let i = -cr + 2 + mod(j, 2); i < cr - 1; i += 4)
      if (a.get(cx + i, cy + j)) a.set(cx + i, cy + j, tone[0])
  for (let y = g - th; y < g - 2; y++) {
    if (mod(y, 3)) a.set(tx, y, C.green2)
    if (mod(y + 1, 4)) a.set(tx + tw - 1, y, C.green1)
  }
  a.rect(cx, g - 4, 2, 4, C.green0).set(cx, g - 5, C.grey6)
  for (let y = g - th + 3; y < g - 7; y += 6) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.grey2)
  if (w >= 16) {
    ball(a, x + 2, g - 3, 2, LEAF)
    ball(a, x + w - 3, g - 3, 2, LEAF)
    a.set(x + 2, g - 4, C.red4).set(x + w - 3, g - 3, C.red4)
  }
  return finish(a)
}

function drift(a: Art, x: number, w: number, g: number, lo: number, hi: number, flip: boolean) {
  for (let i = -2; i < w + 2; i++) {
    const t = (flip ? w - 1 - i : i) / Math.max(1, w - 1)
    const d = Math.max(1, Math.round(hi + (lo - hi) * clamp(t, 0, 1) + (mod(i, 5) === 0 ? 1 : 0)))
    for (let j = 0; j < d; j++)
      a.set(x + i, g - 1 - j, j === d - 1 ? DRIFT[0] : j === d - 2 ? DRIFT[1] : DRIFT[2])
    if (d > 3) a.set(x + i, g - 1, DRIFT[3])
  }
}

function flag(a: Art, px: number, g: number, ph: number, tone: readonly [number, number], dir: number) {
  a.vline(px, g - ph, ph, C.grey3)
  a.hline(dir > 0 ? px + 1 : px - 3, g - ph, 3, tone[0]).hline(
    dir > 0 ? px + 1 : px - 2,
    g - ph + 1,
    2,
    tone[1],
  )
}

function buriedDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hw = clamp((w >> 1) - 1, 5, tall ? 13 : 11)
  const H = Math.min(tall ? h : h + 3, R - 4)
  if (tall) {
    shell(a, cx, g - H + hw, hw, hw, SHELL)
    slab(a, cx - hw + 1, g - H + hw, hw * 2, H - hw, SHELL)
    for (let y = g - H + hw + 2; y < g - 8; y += 5)
      a.hline(cx - hw + 3, y, hw * 2 - 4, lit ? C.red3 : C.grey1)
  } else shell(a, cx, g, hw, H, SHELL)
  a.hline(cx - (hw >> 1), g - H + 2, hw, C.grey5)
  const lo = Math.max(2, Math.round(H * 0.25))
  const hi = Math.max(lo + 1, Math.round(H * 0.6))
  const dx = cx + (flip ? -(hw >> 1) : (hw >> 1) - 1)
  a.rect(dx, g - lo - 3, 2, 3, lit ? C.red4 : C.grey0)
  drift(a, x, w, g, lo, hi, flip)
  flag(a, flip ? x + w - 2 : x + 1, g - hi + 1, Math.min(6, R - hi - 2), tone, flip ? -1 : 1)
  return finish(a)
}

function sunkBlock(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const bw = clamp(Math.round(w * 0.6), 7, tall ? 18 : 14)
  const H = Math.min(tall ? h + 2 : h + 3, R - 3)
  const dir = flip ? 1 : -1
  for (let j = 0; j < H; j++) {
    const sh = dir * Math.round((clamp(w >> 2, 2, 6) * (H - 1 - j)) / Math.max(1, H - 1))
    const bx = cx - (bw >> 1) + 1 + sh
    a.hline(bx, g - H + j, bw, SHELL[1])
      .set(bx, g - H + j, SHELL[0])
      .set(bx + bw - 1, g - H + j, SHELL[2])
    if (j === 0) a.hline(bx, g - H, bw, tone[0])
    if (j > 1 && mod(j - 2, 4) < 2)
      for (let i = bx + 2; i < bx + bw - 2; i += 3)
        a.set(i, g - H + j, j === 6 && i === bx + 2 && lit ? C.red4 : C.grey0)
  }
  const lo = Math.max(1, Math.round(H * 0.15))
  drift(a, x, w, g, lo, Math.max(lo + 2, Math.round(H * 0.55)), flip)
  return finish(a)
}

function wheel(a: Art, cx: number, cy: number, r: number) {
  for (let dy = -r; dy <= r; dy++)
    for (let dx = -r; dx <= r; dx++) {
      const d = Math.hypot(dx, dy)
      if (Math.abs(d - r) < 0.6) a.set(cx + dx, cy + dy, C.tan0)
      else if (d < r && (dx === 0 || dy === 0)) a.set(cx + dx, cy + dy, C.tan3)
    }
  a.set(cx, cy, C.grey6)
}

function cart(
  a: Art,
  x: number,
  w: number,
  g: number,
  load: number,
  tone: readonly [number, number],
  flip: boolean,
) {
  const TARP = [C.blue3, C.gold4, tone[0], C.tan3]
  const r = w >= 12 ? 3 : 2
  const cy = g - 1 - r
  const bed = cy - 1
  a.hline(x, bed, w, PLANK[1]).hline(x, bed - 1, w, PLANK[0])
  for (let j = 0; j < load; j++) {
    const inset = j === load - 1 ? 2 : j === load - 2 ? 1 : 0
    for (let i = x + 1 + inset; i < x + w - 1 - inset; i++)
      a.set(i, bed - 2 - j, TARP[mod((i >> 1) + (j >> 1), 4)])
  }
  for (let i = x + 3; i < x + w - 2; i += 4) a.vline(i, bed - 1 - load, load, C.tan1)
  wheel(a, flip ? x + w - 1 - (w >> 1) : x + (w >> 1), cy, r)
  const fx = flip ? x + w : x - 1
  const dir = flip ? 1 : -1
  line(a, fx, bed - 1, fx + dir * (r + 2), g - 1, PLANK[2])
  line(a, fx, bed, fx + dir * (r + 1), g - 1, PLANK[2])
}

function cartCamp(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const tw = clamp(Math.round(w * (tall ? 0.6 : 0.4)), 5, tall ? 18 : 10)
  const th = Math.min(tall ? h : h + 4, R - 4)
  const tx = flip ? x : x + w - tw
  slab(a, tx, g - th, tw, th, CONC)
  for (let i = 0; i < tw; i++) {
    const d = Math.round(((flip ? tw - 1 - i : i) * Math.min(5, th >> 2)) / Math.max(1, tw - 1))
    for (let j = 0; j < d; j++) a.set(tx + i, g - th + j, 0)
  }
  for (let y = g - th + 6; y < g - 6; y += 5)
    for (let i = tx + 1; i < tx + tw - 2; i += 3)
      a.rect(i, y, 2, 2, mod(i + y, 4) ? C.grey1 : lit ? C.gold5 : C.grey2)
  a.rect(tx + (tw >> 1) - 1, g - 5, 3, 5, C.grey1)
  a.hline(tx + 1, g - 6, tw - 2, C.blue3).hline(tx + 1, g - 5, tw - 2, tone[0])
  const cw = clamp(w - tw + 3, 7, 18)
  const cx0 = flip ? x + w - cw : x
  cart(a, cx0, cw, g, clamp(Math.round(h * 0.4), 2, 5), tone, flip)
  return finish(a)
}

function tarpTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h + 2 : h + 3, R - 6)
  const floor = tall ? 6 : Math.max(4, Math.min(6, H >> 1))
  const fx = x + 1
  const fw = w - 2
  const cols = spread(fx, fw, Math.max(2, Math.round(fw / 7) + 1), 1)
  cols[0] = fx
  cols[cols.length - 1] = fx + fw - 1
  const TARP = [C.blue3, C.gold4, tone[0], C.red3]
  const tops = cols.map((_, k) => g - H + mod(k * 3 + look.variant, 4))
  for (let b = 0; b < cols.length - 1; b++) {
    const top = Math.max(tops[b], tops[b + 1])
    for (let y = g - floor, lv = 0; y > top; y -= floor, lv++) {
      const kind = mod(b * 2 + lv + look.variant, 3)
      const bx = cols[b] + 1
      const bwid = cols[b + 1] - cols[b] - 1
      if (kind === 0)
        for (let j = 1; j < floor; j++)
          a.hline(bx, y - floor + j, bwid - (j === floor - 1 ? 1 : 0), TARP[mod(b + lv + (j >> 1), 4)])
      else if (kind === 1)
        a.rect(bx, y - 3, Math.min(3, bwid), 3, PLANK[1]).hline(bx, y - 3, Math.min(3, bwid), PLANK[0])
      a.hline(cols[b], y, cols[b + 1] - cols[b] + 1, GIRDER[2])
    }
    if (lit && b === 0) a.rect(cols[0] + 2, g - 3, 2, 2, C.gold5)
  }
  cols.forEach((cxp, k) => a.vline(cxp, tops[k], g - tops[k], k % 2 ? GIRDER[1] : GIRDER[0]))
  const ci = flip ? 0 : cols.length - 1
  const top = tops[ci]
  const arm = Math.min(6, (fw >> 1) - 1)
  const dir = flip ? 1 : -1
  line(a, cols[ci], top, cols[ci] + dir * arm, top - 2, GIRDER[0])
  a.vline(cols[ci] + dir * arm, top - 1, 3, C.tan1)
  a.rect(cols[ci] + dir * arm - 1, top + 2, 3, 2, PLANK[1])
  a.rect(x + (w >> 1) - 1, g - 3, 2, 3, C.grey0)
  return finish(a)
}

function smoke(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) a.set(x + (k % 2), y - k, k % 3 === 2 ? C.grey3 : C.grey4)
}

function fire(a: Art, cx: number, base: number, hgt: number, lit: boolean) {
  for (let j = 0; j < hgt; j++) {
    const half = Math.max(0, Math.round(((hgt - j) * 2) / hgt))
    const y = base - 1 - j
    a.hline(cx - half, y, half * 2 + 1, j < 1 ? C.red3 : C.red4)
    if (j < hgt - 1) a.set(cx, y, lit || j < 2 ? C.gold5 : C.red5)
    if (half > 0 && j < hgt - 2) a.set(cx + 1, y, C.red5)
  }
}

function hearthTower(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const tw = clamp(Math.round(w * 0.55), 7, 14)
  const th = Math.min(tall ? h + 2 : h + 7, R - 5)
  const tx = cx - (tw >> 1) + 1
  slab(a, tx, g - th, tw, th, DEAD)
  jagged(a, tx, tw, g - th, 3, look.variant + 2)
  for (let y = g - th + 4, k = 0; y < g - 4; y += 3, k++) a.set(tx + 2 + mod(k, 3), y, C.grey0)
  const ow = Math.max(3, tw - 4)
  const oh = clamp(Math.round(th * 0.4), 4, 9)
  const ox = cx - (ow >> 1) + 1
  a.rect(ox, g - oh, ow, oh, C.red1).hline(ox + 1, g - oh - 1, ow - 2, C.red1)
  a.hline(ox, g - oh, ow, C.red2)
  fire(a, ox + (ow >> 1), g, Math.min(oh - 1, 5), lit)
  for (const s of [-1, 1]) {
    const ex = s < 0 ? ox - 1 : ox + ow
    a.set(ex, g - 1, lit ? C.red4 : C.red2)
    if (lit) a.set(ex + s, g - 1, C.red3)
  }
  a.hline(tx, g - th + Math.round(th * 0.45), tw, tone[0])
  if (tall) for (let y = g - th + 5; y < g - oh - 4; y += 5) a.rect(tx + tw - 4, y, 1, 2, C.grey0)
  smoke(a, flip ? tx + 1 : tx + tw - 2, g - th - 1, Math.min(5, R - th - 2))
  return finish(a)
}

function fireBowl(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const rh = clamp(Math.round(h * 0.4), 3, 5)
  slab(a, x, g - rh, w, rh, DEAD)
  for (let i = x + 2; i < x + w - 2; i += 4) a.vline(i, g - rh + 1, rh - 2, C.grey0)
  const ph = tall ? Math.min(h - 2, R - 10) : Math.max(rh + 2, h - 3)
  const pw = tall ? clamp(Math.round(w * 0.4), 6, 12) : 4
  slab(a, cx - (pw >> 1) + 1, g - ph, pw, ph, DEAD)
  a.hline(cx - (pw >> 1) + 1, g - ph + 2, pw, tone[0])
  if (tall) for (let y = g - ph + 5; y < g - rh - 2; y += 4) a.rect(cx, y, 2, 2, mod(y, 3) ? C.grey0 : C.red3)
  const bw = pw + 4
  const by = g - ph - 2
  a.hline(cx - (bw >> 1) + 1, by, bw, C.gold1).hline(cx - (bw >> 1) + 2, by + 1, bw - 2, C.grey1)
  fire(a, cx, by, clamp(R - ph - 4, 3, tall ? 7 : 5), lit)
  if (w >= 16)
    for (const px of [x + 1, x + w - 2]) {
      a.vline(px, g - rh - 5, 5, C.grey3)
      a.vline(px + (px < cx ? 1 : -1), g - rh - 5, 3, C.red3)
    }
  return finish(a)
}

function stone(a: Art, x: number, g: number, sw: number, sh: number, r: Ramp, frost: boolean) {
  slab(a, x, g - sh, sw, sh, r)
  if (!frost) return
  a.hline(x, g - sh, sw, C.grey9)
  a.set(x, g - sh + 1, C.grey9)
  if (sh > 4) a.set(x + sw - 1, g - sh + 2, C.grey8)
}

function stoneRing(look: Look): Art {
  const { a, w, x, g, h, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const H = Math.min(tall ? h : h + 2, R - 2)
  const sw = tall ? 4 : 3
  const n = clamp(Math.floor(w / (sw + 2)), 2, 7)
  const back = spread(x + 1, w - 2, Math.max(1, n - 1), sw)
  back.forEach((bx, k) =>
    stone(a, bx + 1, g - 2, sw - 1, Math.max(3, Math.round(H * 0.6) - mod(k, 2)), DIMSTONE, false),
  )
  const front = spread(x, w, n, sw)
  front.forEach((fx, k) => {
    const sh = Math.max(4, H - mod(k * 5 + look.variant, 3) * 2 - (k === 0 || k === n - 1 ? 1 : 0))
    stone(a, fx, g, sw, sh, FROST, true)
  })
  const ti = flip ? n - 1 : 0
  a.hline(front[ti], g - Math.round(H * 0.5), sw, tone[0])
  const mx = x + (w >> 1) - 1
  a.hline(mx - 1, g - 1, 4, C.grey3).set(mx, g - 2, lit ? C.blue5 : C.grey4)
  for (let i = x; i < x + w; i += 3) if (!a.get(i, g - 1)) a.set(i, g - 1, C.grey6)
  return finish(a)
}

function coldCircle(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const rx = Math.max(4, (w >> 1) - 1)
  const ry = clamp(Math.round(rx * 0.3), 2, 4)
  const wh = clamp(Math.round(h * 0.3), 2, 4)
  const dyOf = (i: number) => Math.round(ry * Math.sqrt(Math.max(0, 1 - (i * i) / (rx * rx))))
  for (let i = -rx; i <= rx; i++) {
    const dy = dyOf(i)
    const bb = g - 1 - ry - dy
    const fb = g - 1 - ry + dy
    if (mod(i, 4) !== 3) a.vline(cx + i, bb - wh + 1, wh, i < 0 ? C.grey4 : C.blue1)
    if (fb - wh - bb > 0) a.vline(cx + i, bb + 1, fb - wh - bb, C.grey2)
  }
  const nh = Math.min(tall ? h + 4 : h + 5, R - 2)
  stone(a, cx - 1, g - ry, 3, nh - ry, FROST, true)
  a.set(cx, g - nh + 3, tone[0]).set(cx, g - nh + 4, tone[1])
  if (lit) a.set(cx + 2, g - ry - 1, C.blue5)
  for (let i = -rx; i <= rx; i++) {
    if (mod(i, 5) === 4) continue
    const fb = g - 1 - ry + dyOf(i)
    a.vline(cx + i, fb - wh + 1, wh, i < 0 ? FROST[1] : FROST[2])
    a.set(cx + i, fb - wh + 1, C.grey9)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  rust_lords: (look) => pick(look, [scrapThrone, scrapKeep])(look),
  green_return: (look) => pick(look, [orchardRuin, treeTower])(look),
  ash_wind: (look) => pick(look, [buriedDome, sunkBlock])(look),
  scavenger_bands: (look) => pick(look, [cartCamp, tarpTower])(look),
  last_fire: (look) => pick(look, [hearthTower, fireBowl])(look),
  heat_death_vigil: (look) => pick(look, [stoneRing, coldCircle])(look),
}
