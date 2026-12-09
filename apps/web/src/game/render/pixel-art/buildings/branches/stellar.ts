import { Art, C, finish } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { spread } from '../house-forms.ts'
import { ground, pick, shell } from './atomic.ts'
import { line } from './lunar.ts'
import { orb } from './kardashev-3.ts'
import type { EraHome } from '../home-by-era.ts'

const NEWSUN: Ramp = [C.grey9, C.gold5, C.gold4, C.red5]
const STEEL: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const CRATE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const COOLED: Ramp = [C.red2, C.red1, C.red0, C.grey1]
const DIM: Ramp = [C.red4, C.red3, C.red2, C.red1]
const ASH: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const CINDER: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const LAMP: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const CASE: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const WHITE: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const QUILT: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const FAINT: Ramp = [C.plum3, C.plum2, C.red2, C.red1]
const ARMOUR: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const CORE: Ramp = [C.grey9, C.gold5, C.red5, C.red4]

const room = (look: Look) => look.fh * 8 + 22
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v))

function trapezoid(a: Art, cx: number, base: number, hb: number, ht: number, h: number, r: Ramp) {
  for (let j = 0; j < h; j++) {
    const half = Math.round(ht + ((hb - ht) * j) / Math.max(1, h - 1))
    const y = base - h + j
    a.hline(cx - half, y, half * 2 + 1, r[1])
      .set(cx - half, y, r[0])
      .hline(cx + half - 1, y, 2, r[2])
  }
  a.hline(cx - hb, base - 1, hb * 2 + 1, r[3])
}

function sparks(a: Art, cx: number, cy: number, r: number, c: number) {
  for (const [i, j] of [
    [-r - 2, -1],
    [r + 2, 1],
    [-1, -r - 2],
    [r + 1, -r - 1],
    [-r - 1, r],
  ])
    a.set(cx + i, cy + j, c)
}

function crates(a: Art, x: number, g: number, n: number) {
  for (let k = 0; k < n; k++) {
    const cx = x + (k % 2) * 4
    const cy = g - 3 - Math.floor(k / 2) * 3
    a.rect(cx, cy, 3, 3, CRATE[1])
      .hline(cx, cy, 3, CRATE[0])
      .set(cx + 1, cy + 1, CRATE[3])
      .vline(cx + 2, cy, 3, CRATE[2])
  }
}

function anvilForge(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const bw = clamp(Math.round(w * 0.7), 9, tall ? 26 : 22)
  const hb = bw >> 1
  const waist = tall ? Math.min(h - 6, R - 20) : Math.max(2, h - 7)
  const ww = Math.max(2, Math.round(hb * 0.45))
  a.rect(cx - hb, g - 3, hb * 2 + 1, 3, STEEL[2])
    .hline(cx - hb, g - 3, hb * 2 + 1, STEEL[1])
    .hline(cx - hb, g - 1, hb * 2 + 1, STEEL[3])
  const wTop = g - 3 - waist
  a.rect(cx - ww, wTop, ww * 2 + 1, waist, STEEL[2])
    .vline(cx - ww, wTop, waist, STEEL[1])
    .vline(cx + ww, wTop, waist, STEEL[3])
  if (tall) for (let y = wTop + 3; y < g - 6; y += 5) a.rect(cx - 1, y, 3, 2, lit ? C.gold5 : C.red3)
  const sTop = wTop - 3
  const dir = flip ? 1 : -1
  a.rect(cx - hb, sTop, hb * 2 + 1, 3, STEEL[1])
    .hline(cx - hb, sTop, hb * 2 + 1, STEEL[0])
    .hline(cx - hb, sTop + 2, hb * 2 + 1, tone[0])
  const hx = dir > 0 ? cx + hb + 1 : cx - hb - 1
  a.hline(dir > 0 ? hx : hx - 2, sTop, 3, STEEL[0])
    .hline(dir > 0 ? hx : hx - 1, sTop + 1, 2, STEEL[1])
    .set(hx, sTop + 2, STEEL[2])
  a.rect(cx - 1, g - 3, 3, 3, lit ? C.gold5 : C.gold3)
  const r = clamp(Math.floor((R - (g - sTop) - 4) / 2), 2, tall ? 5 : hb >= 9 ? 4 : 3)
  const cy = sTop - r - 1
  orb(a, cx, cy, r, NEWSUN)
  sparks(a, cx, cy, r, lit ? C.grey9 : C.gold5)
  if (w >= 18) crates(a, dir > 0 ? x - 1 : x + w - 7, g, tall ? 5 : 3)
  return finish(a)
}

function crucible(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const rb = clamp(Math.round(w * 0.3), 4, tall ? 11 : 8)
  const legs = tall ? Math.min(h - 4, R - rb - 14) : Math.max(3, h - rb - 1)
  const rim = g - legs - rb
  for (const lx of [cx - rb + 2, cx, cx + rb - 2])
    line(a, lx, rim + 2, lx + Math.sign(lx - cx) * 2, g - 1, C.grey3)
  for (let j = 0; j <= rb; j++)
    for (let i = -rb; i <= rb; i++) {
      if (i * i + j * j > rb * rb + rb) continue
      a.set(cx + i, rim + j, i + j > rb * 0.6 ? STEEL[3] : i < -rb * 0.4 ? STEEL[1] : STEEL[2])
    }
  a.hline(cx - rb, rim, rb * 2 + 1, tone[0]).hline(cx - rb + 2, rim + 1, rb * 2 - 3, lit ? C.grey9 : C.gold5)
  const r = clamp(Math.floor((R - (g - rim) - 4) / 2), 2, tall ? 4 : 3)
  const cy = rim - r - 2
  orb(a, cx, cy, r, NEWSUN)
  sparks(a, cx, cy, r, C.gold5)
  const sw = Math.min(9, w >> 2) + 2
  const sx = flip ? x + w - sw : x
  if (!tall || legs >= 6) {
    const sh = Math.min(5, legs + 1)
    a.rect(sx, g - sh, sw, sh, CRATE[1]).vline(sx + sw - 1, g - sh, sh, CRATE[3])
    for (let i = 0; i < sw + 2; i++) a.set(sx - 1 + i, g - sh - 1, i % 2 ? C.grey9 : tone[0])
    a.rect(sx + (sw >> 1) - 1, g - 3, 2, 3, CRATE[3])
  }
  return finish(a)
}

function embers(a: Art, x: number, w: number, g: number, lit: boolean) {
  for (let i = x; i < x + w; i += 3) {
    if (a.get(i, g - 1)) continue
    a.set(i, g - 1, (i * 7) % 5 < 2 ? (lit ? C.red5 : C.red4) : C.grey3)
  }
}

function coolingPedestal(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hb = clamp((w >> 1) - 2, 5, tall ? 13 : 9)
  const ph = tall ? Math.min(h, R - 14) : Math.max(7, h)
  const r = clamp(Math.floor((R - ph) / 2) - 1, 2, tall ? 6 : hb >= 8 ? 4 : 3)
  const ox = cx + (flip ? -1 : 1)
  const oy = Math.max(g - R + r + 2, g - ph - r - 4)
  orb(a, ox, oy, r, DIM)
  for (const [dx, dy] of [
    [-r - 2, 0],
    [r + 2, 0],
    [0, -r - 2],
  ])
    a.set(ox + dx, oy + dy, lit ? C.red4 : C.red3)
  trapezoid(a, cx, g, hb, Math.max(2, hb - 5), ph, COOLED)
  for (let k = 0; k < Math.max(2, hb >> 1); k++) a.set(cx - hb + 1 + k * 3 + (k % 2), g - ph + (k % 2), 0)
  let px = cx + (flip ? 2 : -2)
  for (let y = g - ph + 2; y < g - 2; y++) {
    a.set(px, y, C.grey1)
    px += y % 3 === 0 ? (flip ? -1 : 1) : 0
  }
  a.hline(cx - hb + 1, g - 3, hb * 2 - 1, tone[1])
  a.rect(cx - 1, g - 5, 2, 4, C.red0).set(cx, g - 5, lit ? C.red4 : C.red2)
  for (let y = g - ph + 6; y < g - 6; y += 5) a.set(cx + (flip ? -3 : 3), y, lit ? C.red4 : C.red2)
  embers(a, x - 1, w + 2, g, lit)
  return finish(a)
}

function slumpedShelter(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const sh = tall ? Math.min(h, R - 8) : Math.max(7, h)
  const half = clamp(Math.round(sh * 0.7), 5, (w >> 1) - 1)
  const lean = flip ? 2 : -2
  for (let t = 0; t < 3; t++) {
    line(a, cx - half + t, g - 1, cx + lean, g - sh + t, t === 0 ? ASH[0] : ASH[1])
    line(a, cx + half - t, g - 1, cx + lean + 1, g - sh + t, t === 0 ? ASH[3] : ASH[2])
  }
  for (let y = g - sh + 3; y < g - 1; y++) {
    let l = cx + lean
    let rr = cx + lean
    while (a.get(l - 1, y) === 0 && l > x - 2) l--
    while (a.get(rr + 1, y) === 0 && rr < x + w + 1) rr++
    for (let i = l; i <= rr; i++) if (!a.get(i, y)) a.set(i, y, C.grey1)
  }
  if (tall)
    for (let y = g - sh + 6; y < g - 5; y += 6)
      a.hline(cx - 2, y, 6, C.red2).hline(cx - 1, y + 1, 4, CINDER[1])
  a.rect(cx - 1, g - 3, 3, 3, C.grey0)
    .set(cx, g - 2, lit ? C.red5 : C.red4)
    .set(cx - 1, g - 1, C.red3)
  a.hline(cx - half + 2, g - sh + 4 + (sh >> 1), 2, tone[0])
  const sx = flip ? x + 1 : x + w - 5
  if (w >= 16) {
    trapezoid(a, sx + 2, g, 2, 1, 4, COOLED)
    orb(a, sx + 2, g - 6, 1, CINDER)
  }
  embers(a, x - 1, w + 2, g, lit)
  return finish(a)
}

function stripes(a: Art, x: number, top: number, w: number, h: number) {
  for (let j = 0; j < h; j++) {
    const band = Math.floor(j / 2) % 2 === 0
    a.hline(x, top + j, w, band ? C.grey8 : C.grey2)
    a.set(x + w - 1, top + j, band ? C.grey6 : C.grey1)
  }
}

function beams(a: Art, cx: number, cy: number, len: number, flat: boolean, lit: boolean) {
  const near = lit ? C.grey9 : C.blue5
  const far = lit ? C.blue5 : C.blue4
  for (const dir of [-1, 1])
    for (let k = 2; k <= len; k++) {
      const px = cx + dir * k
      const py = flat ? cy : cy - Math.round(k * 0.6) * (dir < 0 ? 1 : -1)
      a.set(px, py, k < len >> 1 ? near : far)
      if (k < len - 1) a.set(px, py + 1, far)
    }
}

function pulsarTower(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const tw = tall ? 6 : 4
  const bh = tall ? 6 : 4
  const th = clamp(tall ? h + 6 : h + 8, 8, R - 5)
  a.rect(x + 1, g - bh, w - 2, bh, CASE[1])
    .hline(x + 1, g - bh, w - 2, tone[0])
    .vline(x + w - 2, g - bh, bh, CASE[3])
  for (const wx of spread(x + 1, w - 2, Math.max(2, Math.floor((w - 2) / 5)), 2))
    if (Math.abs(wx - cx) > tw) a.rect(wx, g - bh + 2, 2, 2, lit ? C.blue5 : C.grey2)
  const tx = cx - (tw >> 1) + 1
  stripes(a, tx, g - th, tw, th - bh)
  a.rect(cx, g - 3, 2, 3, C.grey1)
  const ly = g - th - 2
  a.hline(tx - 1, g - th, tw + 2, tone[1])
  orb(a, cx, ly, tall ? 2 : 1, LAMP)
  beams(a, cx, ly, clamp((w >> 1) - 2, 4, tall ? 13 : 7), (look.variant & 2) !== 0, lit)
  return finish(a)
}

function clockFace(a: Art, cx: number, cy: number, r: number, rim: number, beat: boolean) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      const d = i * i + j * j
      if (d > r * r + r * 0.6) continue
      a.set(cx + i, cy + j, d > (r - 1) * (r - 1) + (r - 1) * 0.6 ? rim : C.grey9)
    }
  a.vline(cx, cy - r + 2, r - 1, C.grey1)
  line(a, cx, cy, cx + (beat ? r - 2 : -(r - 2)), cy + (beat ? 0 : -1), C.grey1)
}

function clockHouse(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bw = tall ? Math.min(w - 4, 18) : Math.min(w - 2, Math.max(16, w - 6))
  const bx = cx - (bw >> 1) + 1
  const bh = tall ? Math.min(h + 2, R - 12) : Math.min(Math.max(9, h + 2), R - 6)
  const top = g - bh
  a.rect(bx, top, bw, bh, CASE[1])
    .vline(bx, top, bh, CASE[0])
    .vline(bx + bw - 1, top, bh, CASE[3])
  stripes(a, bx, g - 4, bw, 2)
  a.hline(bx - 1, top, bw + 2, CASE[0])
  const r = clamp(Math.min((bw >> 1) - 2, (bh - 6) >> 1), 2, tall ? 6 : 4)
  const cy = top + r + 1
  clockFace(a, cx, cy, r, tone[0], (look.variant & 2) !== 0)
  if (!tall && bw >= 20)
    for (const wx of [bx + 2, bx + 5, bx + bw - 4, bx + bw - 7])
      a.rect(wx, cy - 1, 2, 3, lit ? C.blue5 : C.blue3)
  if (tall)
    for (let y = cy + r + 3; y < g - 6; y += 5)
      for (const wx of spread(bx, bw, Math.max(2, Math.floor(bw / 5)), 2))
        a.rect(wx, y, 2, 3, lit ? C.blue5 : C.grey2)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const mh = clamp(R - bh - 3, 3, tall ? 9 : 6)
  for (let j = 0; j < mh; j++) {
    const half = Math.round((j * 3) / mh)
    a.hline(cx - half, top - mh + j, half * 2 + 2, j === 0 ? C.tan4 : C.tan3).set(
      cx + half + 1,
      top - mh + j,
      C.tan1,
    )
  }
  const sway = (look.variant & 2) !== 0 ? 2 : -2
  line(a, cx, top - 2, cx + sway, top - mh - 2, C.grey1)
  a.rect(cx + sway - (sway > 0 ? 1 : 0), top - mh + 1, 2, 2, lit ? C.blue5 : C.gold5)
  return finish(a)
}

function burst(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  const rays = [
    [0, -1],
    [1, -1],
    [1, 0],
    [1, 1],
    [0, 1],
    [-1, 1],
    [-1, 0],
    [-1, -1],
  ]
  rays.forEach(([dx, dy], k) => {
    const len = k % 2 ? Math.max(1, r - 1) : r
    for (let t = 1; t <= len; t++)
      a.set(cx + dx * t, cy + dy * t, t <= len >> 1 ? C.gold5 : k % 2 ? C.red4 : C.red5)
  })
  a.set(cx, cy, lit ? C.gold5 : C.grey9)
}

function novaDome(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bh = tall ? Math.min(h - 4, R - 22) : Math.max(4, h - 5)
  const hw = clamp(w >> 1, 6, tall ? 12 : 11)
  const bx = cx - hw + 1
  a.rect(bx, g - bh, hw * 2, bh, WHITE[1])
    .vline(bx, g - bh, bh, WHITE[0])
    .rect(bx + hw * 2 - 2, g - bh, 2, bh, WHITE[2])
  a.hline(bx, g - bh, hw * 2, tone[0]).hline(bx, g - 1, hw * 2, WHITE[3])
  if (tall)
    for (let y = g - bh + 3; y < g - 6; y += 5)
      for (const wx of spread(bx, hw * 2, Math.max(2, Math.floor(hw / 3)), 2))
        a.rect(wx, y, 2, 3, lit ? C.gold5 : C.grey6)
  a.rect(cx, g - 4, 2, 4, lit ? C.gold5 : C.gold3)
  const dh = clamp(Math.round(hw * 0.7), 4, R - bh - 10)
  shell(a, cx, g - bh, hw - 1, dh, WHITE)
  const spike = g - bh - dh
  a.vline(cx, spike - 2, 2, C.gold4)
  const r = clamp(Math.floor((R - (g - spike) - 3) / 2), 2, tall ? 5 : 4)
  burst(a, cx, spike - 2 - r, r, lit)
  return finish(a)
}

function novaAltar(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const steps = tall ? clamp(Math.floor(h / 6), 3, 5) : 3
  const sh = tall ? clamp(Math.floor(Math.min(h, R - 14) / steps), 3, 7) : Math.max(2, Math.floor(h / 3))
  const run = clamp(Math.floor((w - 6) / (steps * 2)), 1, 4)
  for (let k = 0; k < steps; k++) {
    const sw = w - k * run * 2
    const sx = x + k * run
    const y = g - (k + 1) * sh
    a.rect(sx, y, sw, sh, WHITE[1])
      .hline(sx, y, sw, WHITE[0])
      .vline(sx + sw - 1, y, sh, WHITE[2])
    if (k === 0) a.hline(sx, g - 1, sw, tone[0])
  }
  const top = g - steps * sh
  const L = clamp(R - (g - top) - 2, 4, Math.min(tall ? 12 : 9, (w >> 1) + 3))
  for (let k = 0; k <= 8; k++) {
    const ang = Math.PI + (k * Math.PI) / 8
    const len = k % 2 ? Math.round(L * 0.6) : L
    for (let t = 2; t <= len; t++) {
      const px = Math.round(cx + 0.5 + Math.cos(ang) * t)
      const py = Math.round(top - 1 + Math.sin(ang) * t * 0.9)
      if (py >= top) continue
      a.set(px, py, t < len * 0.5 ? C.gold5 : k % 2 ? C.red4 : C.red5)
    }
  }
  a.rect(cx - 1, top - 3, 4, 3, C.grey9)
    .set(cx, top - 2, lit ? C.gold5 : C.gold4)
    .set(cx + 1, top - 2, lit ? C.gold5 : C.gold4)
  a.rect(cx, g - 3, 2, 3, C.gold3)
  return finish(a)
}

function windowRow(a: Art, from: number, to: number, y: number, lit: boolean) {
  for (let i = from; i <= to; i += 4)
    if (a.get(i, y) && a.get(i + 1, y))
      a.set(i, y, lit ? C.red4 : C.plum2).set(i + 1, y, lit ? C.red3 : C.plum1)
}

function dwarfHolds(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const post = tall ? Math.min(h - 6, R - 16) : 3
  const dw = clamp(Math.round(w * 0.26), 3, tall ? 9 : 7)
  const gr = clamp(Math.floor((R - post - 2) / 2), 2, Math.min(tall ? 5 : 3, 11 - 2 * dw + ((w - 12) >> 1)))
  a.rect(cx, g - post, 2, post, C.grey3).vline(cx + 1, g - post, post, C.grey2)
  orb(a, cx, g - post - gr, gr, FAINT)
  a.set(cx - 1, g - post - gr - 1, lit ? C.plum4 : C.plum3)
  const dh = tall ? clamp(Math.round(post * 0.6), 6, h) : clamp(dw + 1, 5, Math.max(5, h - 1))
  for (const side of [-1, 1]) {
    const dc = cx + side * (dw + gr - 1) + (side > 0 ? 1 : 0)
    shell(a, dc, g, dw, dh, QUILT)
    for (let y = g - dh + 2; y < g; y += 3)
      for (let i = dc - dw; i <= dc + dw; i++) if (a.get(i, y) === QUILT[1]) a.set(i, y, QUILT[2])
    a.hline(dc - dw + 2, g - 1, dw * 2 - 2, tone[0])
    windowRow(a, dc - (side > 0 ? dw - 1 : -1), dc + (side > 0 ? -1 : dw - 2), g - (dh >> 1) - 1, lit)
    a.rect(dc - side * 1, g - 3, 2, 3, C.tan0)
  }
  return finish(a)
}

function dwarfDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const tiers = tall ? clamp(Math.floor(h / 9), 2, 4) : 1
  let base = g
  let hw = clamp((w >> 1) - 2, 5, tall ? 14 : 10)
  for (let k = 0; k < tiers; k++) {
    const dh = tall
      ? clamp(Math.floor(Math.min(h, R - 6) / tiers), 5, 12)
      : clamp(hw + 2, 7, Math.max(7, h + 1))
    shell(a, cx, base, hw, dh, QUILT)
    for (let y = base - dh + 2; y < base; y += 3)
      for (let i = cx - hw; i <= cx + hw; i++) if (a.get(i, y) === QUILT[1]) a.set(i, y, QUILT[2])
    a.hline(cx - hw + 2, base - 1, hw * 2 - 2, tone[k % 2])
    if (k < tiers - 1) {
      base -= dh - 2
      hw = Math.max(4, hw - 3)
    } else {
      const wr = clamp(Math.floor(dh / 4), 1, 3)
      const wy = base - (dh >> 1)
      orb(a, cx, wy, wr + 1, CINDER)
      orb(a, cx, wy, wr, FAINT)
      if (lit) a.set(cx, wy, C.plum4)
    }
  }
  const sx = flip ? x + w - 6 : x + 1
  if (!tall && w >= 16) {
    shell(a, sx + 2, g, 3, 4, QUILT)
    a.set(sx + 2, g - 2, lit ? C.red4 : C.plum2)
  }
  a.rect(cx + (flip ? -4 : 3), g - 3, 2, 3, C.tan0)
  return finish(a)
}

function barrel(a: Art, bx: number, by: number, dir: number, len: number, wide: number) {
  for (let t = 0; t < len; t++) {
    const px = bx + dir * Math.round(t * 0.75)
    const py = by - t
    for (let k = 0; k < wide; k++)
      a.set(px + k, py, k === 0 ? ARMOUR[0] : k === wide - 1 ? ARMOUR[3] : ARMOUR[1])
    if (t === len - 1) a.hline(px, py, wide, C.grey1).hline(px - 1, py + 1, wide + 2, ARMOUR[2])
  }
}

function cradle(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  for (let j = -r - 1; j <= r + 1; j++)
    for (let i = -r - 1; i <= r + 1; i++) {
      const d = i * i + j * j
      if (d <= (r + 1) * (r + 1) + r && d > r * r + r * 0.6 && j >= -1) a.set(cx + i, cy + j, ARMOUR[2])
    }
  orb(a, cx, cy, r, lit ? [C.grey9, C.grey9, C.gold5, C.red5] : CORE)
}

function scorch(a: Art, x: number, w: number, top: number, g: number) {
  for (let i = x + 1, k = 0; i < x + w - 1; i += 4, k++) {
    const y = top + 1 + ((k * 5) % Math.max(1, g - top - 2))
    if (a.get(i, y) && a.get(i + 1, y)) a.set(i, y, C.grey2).set(i + 1, y, C.grey2)
  }
}

function starCannon(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone, flip } = ground(look)
  const R = room(look)
  const hb = clamp((w >> 1) - 3, 5, tall ? 12 : 9)
  const ph = tall ? Math.min(h, R - 14) : Math.max(5, h - 3)
  trapezoid(a, cx, g, hb, Math.max(3, hb - 3), ph, ARMOUR)
  a.hline(cx - hb + 1, g - ph + 2, hb * 2 - 1, C.red3).hline(cx - hb + 2, g - ph + 3, hb * 2 - 3, tone[0])
  scorch(a, cx - hb, hb * 2, g - ph + 4, g)
  if (tall)
    for (let y = g - ph + 7; y < g - 5; y += 5)
      a.rect(cx - 3, y, 2, 2, lit ? C.red4 : C.grey2).rect(cx + 3, y, 2, 2, lit ? C.red4 : C.grey2)
  a.rect(cx - 1, g - 4, 3, 4, C.grey1)
  const dir = flip ? 1 : -1
  const top = g - ph
  const len = clamp(Math.min(R - ph - 2, Math.round(((w >> 1) + 2) / 0.75)), 4, tall ? 14 : 10)
  barrel(a, cx + (dir > 0 ? 0 : -1), top - 1, dir, len, tall ? 4 : 3)
  cradle(a, cx, top - 2, tall ? 3 : 2, lit)
  return finish(a)
}

function mortarNest(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const R = room(look)
  const bh = tall ? Math.min(h - 4, R - 14) : Math.max(5, h - 4)
  const inset = tall ? 3 : 0
  const bx = x + inset
  const bw = w - inset * 2
  a.rect(bx, g - bh, bw, bh, ARMOUR[1])
    .vline(bx, g - bh, bh, ARMOUR[0])
    .rect(bx + bw - 2, g - bh, 2, bh, ARMOUR[2])
  for (let i = bx; i < bx + bw; i += 2) a.set(i, g - bh, i % 4 ? C.red3 : ARMOUR[0])
  a.hline(bx, g - bh + 1, bw, tone[0]).hline(bx, g - 1, bw, ARMOUR[3])
  scorch(a, bx, bw, g - bh + 2, g)
  if (tall)
    for (let y = g - bh + 5; y < g - 6; y += 6)
      for (const wx of spread(bx, bw, Math.max(2, Math.floor(bw / 6)), 3))
        a.rect(wx, y, 3, 1, lit ? C.red4 : C.grey1)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const top = g - bh
  const bl = clamp(R - bh - 2, 3, tall ? 8 : 5)
  const gap = clamp(Math.round(bw * 0.28), 4, 9)
  for (const side of [-1, 1]) {
    const px = cx + side * gap - (side < 0 ? 2 : 0)
    a.rect(px, top - bl, 3, bl, ARMOUR[1])
      .vline(px, top - bl, bl, ARMOUR[0])
      .vline(px + 2, top - bl, bl, ARMOUR[3])
    a.hline(px - 1, top - bl, 5, ARMOUR[2]).set(px + 1, top - bl, C.grey1)
  }
  cradle(a, cx, top - 3, 2, lit)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  star_forgers: (look) => pick(look, [anvilForge, crucible])(look),
  dying_light: (look) => pick(look, [coolingPedestal, slumpedShelter])(look),
  pulsar_clock: (look) => pick(look, [pulsarTower, clockHouse])(look),
  supernova_cult: (look) => pick(look, [novaDome, novaAltar])(look),
  brown_dwarf_holds: (look) => pick(look, [dwarfHolds, dwarfDome])(look),
  stellar_war: (look) => pick(look, [starCannon, mortarNest])(look),
}
