import { Art, C, finish, isLit, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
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

const clamp = (n: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, n))

const CORP: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const LOGO: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]

function logo(a: Art, cx: number, cy: number, r: number, roof: Ramp) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      const d = Math.hypot(i, j)
      if (d > r + 0.3) continue
      a.set(cx + i, cy + j, d > r - 1.2 ? roof[1] : d > r - 2.2 ? C.grey9 : roof[0])
    }
  for (let k = -r + 1; k < r; k++) if (Math.abs(k) > 0) a.set(cx + k, cy + k, roof[2])
}

function unit(a: Art, x: number, yb: number, roof: Ramp, lit: boolean, door: boolean) {
  a.rect(x, yb - 5, 5, 5, C.grey8)
    .vline(x + 4, yb - 5, 5, C.grey7)
    .hline(x, yb - 6, 5, roof[1])
    .set(x + 2, yb - 6, roof[0])
  if (door) a.vline(x + 1, yb - 3, 3, C.grey3)
  else a.set(x + 1, yb - 3, lit ? C.gold5 : C.blue3)
  a.set(x + 3, yb - 4, lit ? C.gold5 : C.blue3).set(x + 2, yb - 2, roof[2])
}

function logoTower(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, LOGO)
  const tw = clamp(Math.round(w * 0.4), 6, 14)
  const r = tw >= 10 ? 4 : 3
  const th = Math.max(10, Math.min(12 + st * 6, H - r * 2 - 5))
  const tx = flip ? x : x + w - tw
  const tc = tx + (tw >> 1)
  wall(a, tx, g - th, tw, th, CORP, false)
  for (let i = tx + 2; i < tx + tw - 2; i += 3) a.vline(i, g - th + 3, th - 8, lit ? C.gold4 : C.blue3)
  a.hline(tx, g - th, tw, roof[1]).hline(tx, g - th + 1, tw, roof[2])
  a.rect(tc - 1, g - 4, 3, 4, C.grey2).hline(tc - 2, g - 5, 5, roof[1])
  a.vline(tc, g - th - 2, 2, C.grey6)
  logo(a, tc, g - th - 2 - r, r, roof)
  const hx0 = flip ? tx + tw + 1 : x
  const hx1 = flip ? x + w : tx - 1
  const lv = clamp(st - 1, 1, 3)
  for (let l = 0; l < lv; l++)
    for (let ux = hx0; ux + 5 <= hx1; ux += 6) unit(a, ux, g - l * 6, roof, lit, l === 0)
  return finish(a)
}

function brandRow(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, LOGO)
  const fl = Math.max(1, Math.min(st, Math.floor((H - 16) / 6)))
  const h = fl * 6 + 1
  wall(a, x, g - h, w, h, CORP, false)
  a.hline(x, g - h, w, roof[1])
  for (let f = 0; f < fl; f++) {
    const yb = g - f * 6
    if (f > 0) a.hline(x, yb, w, C.grey7)
    for (let i = x + 1; i + 4 <= x + w; i += 5) {
      if (f === 0) a.rect(i + 1, g - 4, 2, 4, C.grey3)
      else a.rect(i + 1, yb - 4, 2, 2, lit ? C.gold5 : C.blue3)
      a.set(i + 3, yb - 5, roof[1]).set(i + 3, yb - 4, roof[2])
    }
  }
  const bw = Math.min(w, 20)
  const bx = flip ? x + w - bw : x
  a.vline(bx + 2, g - h - 3, 3, C.grey5).vline(bx + bw - 3, g - h - 3, 3, C.grey5)
  a.rect(bx, g - h - 9, bw, 6, C.grey9).hline(bx, g - h - 4, bw, C.grey7)
  logo(a, bx + 3, g - h - 7, 2, roof)
  if (bw >= 12) a.hline(bx + 7, g - h - 8, bw - 9, roof[1]).hline(bx + 7, g - h - 6, bw - 11, C.grey5)
  return finish(a)
}

const DECK: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const TARP = [C.red2, C.tan1, C.blue1, C.green1, C.gold2, C.plum1]
const SCRAP_TOP: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]

function scrap(a: Art, x: number, yb: number, sw: number, k: number, roof: Ramp, lit: boolean) {
  const c = TARP[k % TARP.length]
  a.rect(x, yb - 4, sw, 4, c).vline(x + sw - 1, yb - 4, 4, C.grey2)
  a.hline(x, yb - 4, sw, roof[(k % 2) + 1])
  if (sw >= 4 && (lit || k % 3 === 0)) a.set(x + 1 + (k % (sw - 2)), yb - 2, C.gold5)
  else a.set(x + 1, yb - 2, C.grey0)
}

function shackRow(a: Art, x0: number, x1: number, yb: number, k0: number, roof: Ramp, lit: boolean) {
  let sx = x0
  let k = k0
  while (sx + 3 <= x1) {
    const sw = Math.min(3 + ((k * 5) % 3), x1 - sx)
    if (sw >= 3) scrap(a, sx, yb, sw, k, roof, lit)
    sx += sw
    k++
  }
}

function underDeck(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SCRAP_TOP)
  const dh = clamp(st * 5 + 9, 12, H - 6)
  const y0 = g - dh
  const rows = Math.max(1, Math.floor((dh - 3) / 5))
  a.rect(x, y0 + 3, w, dh - 3, C.grey1)
  for (let l = 0; l < rows; l++) shackRow(a, x, x + w, g - l * 5, l * 2 + look.variant, roof, lit)
  for (let l = 1; l < rows; l++) a.vline(x + 2 + ((l * 7) % Math.max(1, w - 4)), g - l * 5 - 4, 5, C.tan1)
  const pillars = w >= 20 ? [x, x + (w >> 1) - 1, x + w - 2] : [x, x + w - 2]
  for (const px of pillars) a.rect(px, y0 + 3, 2, dh - 3, DECK[2]).vline(px, y0 + 3, dh - 3, DECK[1])
  a.rect(x - 3, y0, w + 6, 3, DECK[2])
    .hline(x - 3, y0, w + 6, DECK[0])
    .hline(x - 3, y0 + 2, w + 6, DECK[3])
  for (let i = x - 2; i < x + w + 3; i += 3) a.set(i, y0 - 1, C.grey5)
  const lx = flip ? x + w - 1 : x + 1
  a.vline(lx, y0 - 5, 4, C.grey5).set(flip ? lx - 1 : lx + 1, y0 - 5, C.gold5)
  for (let i = x + 3; i < x + w - 3; i += 4) a.set(i, y0 + 3, (i & 4) === 0 ? C.blue4 : C.red4)
  return finish(a)
}

function rampShacks(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SCRAP_TOP)
  const hi = clamp(st * 5 + 11, 13, H - 4)
  const lo = Math.max(7, hi >> 1)
  const at = (i: number) => {
    const t = clamp(i, 0, w - 1) / Math.max(1, w - 1)
    return Math.round(lo + (hi - lo) * (flip ? 1 - t : t))
  }
  for (let i = 0; i < w; i++) a.vline(x + i, g - at(i) + 3, at(i) - 3, C.grey1)
  for (let i = 0; i + 3 <= w; i += 4) {
    const room = Math.min(at(i), at(i + 3)) - 3
    const n = Math.floor(room / 5)
    for (let l = 0; l < n; l++) scrap(a, x + i, g - l * 5, 4, i + l * 3 + look.variant, roof, lit)
  }
  for (let i = -2; i < w + 2; i++) {
    const y = g - at(i)
    a.set(x + i, y, DECK[0])
      .set(x + i, y + 1, DECK[2])
      .set(x + i, y + 2, DECK[3])
    if (i % 3 === 0) a.set(x + i, y - 1, C.grey5)
  }
  for (const i of [0, w - 2]) a.rect(x + i, g - at(i) + 3, 2, at(i) - 3, DECK[1])
  a.set(flip ? x + w - 4 : x + 3, g - at(flip ? w - 4 : 3) - 1, C.gold5)
  return finish(a)
}

const PLATE: Ramp = [C.grey8, C.grey6, C.grey5, C.grey4]
const GANG: Ramp = [C.red4, C.red3, C.red2, C.red1]
const GUNMETAL: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]

function skull(a: Art, x: number, y: number, c: number, dark: number) {
  a.hline(x + 1, y, 3, c)
    .hline(x, y + 1, 5, c)
    .hline(x, y + 2, 5, c)
    .hline(x + 1, y + 3, 3, c)
    .set(x + 1, y + 4, c)
    .set(x + 3, y + 4, c)
  a.set(x + 1, y + 1, dark)
    .set(x + 3, y + 1, dark)
    .set(x + 1, y + 2, dark)
    .set(x + 3, y + 2, dark)
}

function garage(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GANG)
  const h = clamp(st * 6 + 4, 9, H - 10)
  a.rect(x, g - h, w, h, PLATE[1]).rect(x + w - 2, g - h, 2, h, PLATE[2])
  for (let i = x + 4; i < x + w - 2; i += 5)
    a.vline(i, g - h + 1, h - 1, PLATE[2]).set(i + 1, g - h + 2, PLATE[0])
  a.hline(x, g - h + 1, w, lit ? C.plum5 : C.plum4)
  for (let f = 1; f < Math.min(st, Math.floor((h - 8) / 6) + 1); f++)
    for (let i = x + 2; i < x + w - 3; i += 5) a.hline(i, g - 8 - (f - 1) * 6 - 2, 2, lit ? C.red5 : C.red3)
  const dw = Math.max(4, Math.round(w * 0.5))
  const dx = flip ? x + w - dw - 2 : x + 2
  const dh = Math.min(h - 3, 7)
  for (let j = 0; j < dh; j++) a.hline(dx, g - dh + j, dw, j % 2 ? C.grey4 : C.grey5)
  a.hline(dx - 1, g - dh - 1, dw + 2, C.grey3)
  a.hline(x - 1, g - h - 1, w + 2, roof[1]).hline(x - 1, g - h, w + 2, roof[2])
  for (let i = 0; i < w + 2; i += 2) a.set(x - 1 + i, g - h - 2, C.grey9)
  const sx = flip ? x + 1 : x + w - 7
  a.vline(sx + 1, g - h - 3, 2, C.grey4).vline(sx + 4, g - h - 3, 2, C.grey4)
  a.rect(sx - 1, g - h - 9, 7, 7, C.grey1)
  skull(a, sx, g - h - 8, lit ? C.green5 : C.green4, C.grey1)
  const bx = flip ? x - 3 : x + w
  a.rect(bx, g - 2, 3, 2, C.grey6).hline(bx, g - 2, 3, C.gold4)
  return finish(a)
}

function bunker(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GANG)
  const h = clamp(st * 6 + 3, 8, H - 6)
  const cham = Math.min(4, w >> 2)
  for (let j = 0; j < h; j++) {
    const inset = Math.max(0, cham - j)
    a.hline(x + inset, g - h + j, w - inset * 2, j % 4 === 3 ? GUNMETAL[2] : GUNMETAL[1])
      .set(x + inset, g - h + j, GUNMETAL[0])
      .set(x + w - 1 - inset, g - h + j, GUNMETAL[3])
    if (inset > 0 && j % 2 === 0)
      a.set(x + inset - 1, g - h + j - 1, C.grey9).set(x + w - inset, g - h + j - 1, C.grey9)
  }
  a.hline(x + cham, g - h, w - cham * 2, roof[1])
  for (let i = x + cham; i < x + w - cham; i += 3) a.set(i, g - h - 1, C.grey9)
  for (let f = 0; f * 6 + 5 < h - 6; f++)
    for (let i = x + 2; i < x + w - 3; i += 6) a.hline(i, g - h + 4 + f * 6, 3, lit ? C.red5 : C.red3)
  if (w >= 12) skull(a, cx - 2, g - 7, C.grey9, C.grey1)
  const dx = flip ? x + 1 : x + w - 4
  a.rect(dx, g - 5, 3, 5, C.grey5).hline(dx, g - 5, 3, roof[0])
  for (let i = 0; i < 3; i++) a.set(flip ? x - 1 - i : x + w + i, g - 1 - i, C.grey6)
  return finish(a)
}

const AWN: readonly (readonly [number, number])[] = [
  [C.plum4, C.grey9],
  [C.blue4, C.grey9],
  [C.gold4, C.red3],
  [C.green4, C.grey9],
  [C.red4, C.gold5],
]

function stall(a: Art, x: number, yb: number, sw: number, k: number, roof: Ramp, lit: boolean) {
  const [s0, s1] = AWN[k % AWN.length]
  a.rect(x, yb - 4, sw, 4, C.grey2).hline(x, yb - 1, sw, C.tan1)
  for (let i = 1; i < sw - 1; i += 2) a.set(x + i, yb - 2, AWN[(k + i) % AWN.length][0])
  for (let i = -1; i <= sw; i++) {
    const c = ((i + 1) >> 1) % 2 ? s1 : s0
    a.set(x + i, yb - 5, c).set(x + i, yb - 4, (i & 1) === 0 ? c : C.grey2)
  }
  a.hline(x, yb - 6, sw, roof[1])
  if (lit) a.set(x + (sw >> 1), yb - 3, C.gold5)
}

function holo(a: Art, cx: number, top: number, r: number, lit: boolean) {
  for (let j = 0; j <= r * 2; j++) {
    const half = r - Math.abs(j - r)
    for (let i = -half; i <= half; i++)
      a.set(cx + i, top + j, j % 2 ? C.blue3 : Math.abs(i) === half ? C.plum5 : lit ? C.grey9 : C.blue5)
  }
}

function stallStack(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, DECK)
  const r = w >= 20 ? 3 : 2
  const L = clamp(st + 1, 2, Math.floor((H - r * 2 - 6) / 6))
  let top = g
  for (let l = 0; l < L; l++) {
    const inset = Math.min(l * 3, (w - 5) >> 1)
    const x0 = x + inset
    const x1 = x + w - inset
    let sx = x0
    let k = l * 2 + look.variant
    while (sx + 4 <= x1) {
      const sw = Math.min(5 + (k % 3), x1 - sx)
      if (sw >= 4) stall(a, sx, g - l * 6, sw, k, roof, lit)
      sx += sw + 1
      k++
    }
    top = g - l * 6 - 6
  }
  a.vline(cx, top - 2, 2, C.blue4)
  holo(a, cx, top - 3 - r * 2, r, lit)
  return finish(a)
}

function signTower(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DECK)
  const tw = clamp(Math.round(w * 0.5), 5, 12)
  const tx = cx + 1 - (tw >> 1)
  const L = clamp(st + 1, 2, Math.floor((H - 8) / 6))
  for (let l = 0; l < L; l++) stall(a, tx, g - l * 6, tw, l + look.variant, roof, lit)
  const top = g - L * 6
  for (let l = 0; l < L - 1; l++) {
    const left = (l + (flip ? 1 : 0)) % 2 === 0
    const sx = left ? tx - 3 : tx + tw + 1
    const c = AWN[(l + 3) % AWN.length][0]
    a.rect(sx, g - l * 6 - 9, 2, 6, c).vline(sx + 1, g - l * 6 - 9, 6, C.grey2)
    a.set(sx, g - l * 6 - 7, lit ? C.grey9 : C.grey7).set(sx, g - l * 6 - 5, lit ? C.grey9 : C.grey7)
  }
  if (w >= 14) {
    shackRowStalls(a, x, tx - 4, g, roof, lit, 1)
    shackRowStalls(a, tx + tw + 4, x + w, g, roof, lit, 3)
  }
  const rx = Math.max(3, (tw >> 1) + 1)
  for (let i = -rx; i <= rx; i++) {
    const dy = Math.round(2 * Math.sqrt(Math.max(0, 1 - (i / rx) ** 2)))
    a.set(cx + i, top - 4 - dy, C.blue5).set(cx + i, top - 4 + dy, C.plum5)
  }
  a.rect(cx, top - 5, 1, 2, lit ? C.grey9 : C.gold5).set(cx, top - 1, C.blue4)
  return finish(a)
}

function shackRowStalls(a: Art, x0: number, x1: number, g: number, roof: Ramp, lit: boolean, k: number) {
  if (x1 - x0 >= 4) stall(a, x0, g, Math.min(6, x1 - x0), k, roof, lit)
}

const LACQUER: Ramp = [C.red4, C.red3, C.red2, C.red1]

function rack(a: Art, x: number, y: number, w: number, h: number, seed: number, lit: boolean) {
  a.rect(x, y, w, h, C.grey1)
    .vline(x + w - 1, y, h, C.grey0)
    .hline(x, y, w, C.grey3)
  for (let j = y + 1; j < y + h - 1; j++)
    for (let i = x + 1; i < x + w - 1; i += 2) {
      const k = (i * 3 + j * 5 + seed) % 7
      a.set(i, j, k === 0 ? C.green4 : k === 3 ? (lit ? C.blue5 : C.blue4) : k === 5 ? C.red4 : C.grey2)
    }
}

function smoke(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) a.set(x + ((k >> 1) % 2), y - k, k % 3 === 2 ? C.grey9 : C.grey8)
}

function censer(a: Art, x: number, g: number) {
  a.hline(x, g - 2, 3, C.gold3).set(x + 1, g - 1, C.gold2)
  smoke(a, x + 1, g - 3, 7)
}

function pagodaRack(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, LACQUER)
  const n = clamp(st, 1, Math.floor((H - 8) / 8))
  let y = g
  for (let f = 0; f < n; f++) {
    const bw = Math.max(6, w - 6 - f * 2)
    const bx = cx + 1 - (bw >> 1)
    rack(a, bx, y - 6, bw, 6, f + look.variant, lit)
    const ry = y - 8
    a.hline(bx - 1, ry, bw + 2, roof[1]).hline(bx - 3, ry + 1, bw + 6, roof[2])
    a.set(bx - 3, ry, roof[0]).set(bx + bw + 2, ry, roof[0])
    y -= 8
  }
  a.vline(cx, y - 3, 3, C.gold4).set(cx, y - 4, C.gold5)
  censer(a, flip ? x - 4 : x + w + 1, g)
  return finish(a)
}

function toriiAltar(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, LACQUER)
  const mh = clamp(st * 6 + 6, 10, H - 8)
  const th = Math.min(H - 4, mh + 4)
  const mw = Math.max(2, Math.min(w - 6, clamp(Math.round(w * 0.4), 4, 10)))
  const mx = cx + 1 - (mw >> 1)
  rack(a, mx, g - mh, mw, mh, look.variant, lit)
  a.rect(mx + 1, g - mh + 2, Math.max(1, mw - 2), 2, lit ? C.gold5 : C.blue5)
  for (const px of [x + 1, x + w - 3])
    a.rect(px, g - th + 2, 2, th - 2, C.red3).vline(px + 1, g - th + 2, th - 2, C.red2)
  a.hline(x, g - th + 5, w, C.red3)
  a.hline(x - 2, g - th + 1, w + 4, roof[1]).hline(x - 1, g - th + 2, w + 2, roof[2])
  a.set(x - 2, g - th, roof[0]).set(x + w + 1, g - th, roof[0])
  for (let k = 0; k < 3; k++) {
    const sx = flip ? x + w + 1 + k : x - 2 - k
    a.vline(sx, g - 3, 3, C.gold3)
    smoke(a, sx, g - 4, 4 + k * 2)
  }
  return finish(a)
}

const ICE_EDGE: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]

function iceSlab(
  a: Art,
  x: number,
  g: number,
  sw: number,
  sh: number,
  cut: number,
  flip: boolean,
  roof: Ramp,
  lit: boolean,
) {
  for (let i = 0; i < sw; i++) {
    const drop = Math.round(((flip ? sw - 1 - i : i) * cut) / Math.max(1, sw - 1))
    const top = g - sh + drop
    a.vline(x + i, top, g - top, i >= sw - Math.max(1, sw >> 2) ? C.grey0 : C.grey1)
    a.set(x + i, top, roof[1])
    if (i === 0) a.vline(x, top, g - top, C.blue1)
  }
  for (let y = g - 4; y > g - sh + cut + 2; y -= 5) a.hline(x + 1, y, sw - 2, lit ? C.blue2 : C.blue0)
  for (let i = 0; i < sw; i += 2) a.set(x + i, g - 1, (i & 2) === 0 ? C.grey9 : C.blue5)
}

function blackSlab(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ICE_EDGE)
  const sw = clamp(Math.round(w * 0.6), 6, 18)
  const sh = clamp(st * 6 + 12, 14, H - 2)
  const sx = flip ? x + w - sw : x
  iceSlab(a, sx, g, sw, sh, Math.min(6, sw >> 1), flip, roof, lit)
  const pw = w - sw - 1
  if (pw >= 4) {
    const px = flip ? x : x + sw + 1
    a.rect(px, g - 3, pw, 3, C.grey1).hline(px, g - 3, pw, roof[2])
  }
  return finish(a)
}

function slabCluster(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ICE_EDGE)
  const sh = clamp(st * 6 + 10, 12, H - 2)
  const n = w >= 14 ? 3 : 2
  const sw = Math.max(3, Math.floor((w - (n - 1)) / n))
  for (let k = 0; k < n; k++) {
    const h = Math.max(6, Math.round(sh * [1, 0.68, 0.45][k]))
    const pos = flip ? n - 1 - k : k
    iceSlab(a, x + pos * (sw + 1), g, sw, h, 0, flip, roof, lit)
  }
  return finish(a)
}

const QUAR_ROOF: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]

function beacon(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 3, 2, C.red4)
    .hline(x, y, 3, C.red5)
    .hline(x - 1, y + 2, 5, C.grey3)
  if (lit)
    a.set(x - 1, y, C.red3)
      .set(x + 3, y, C.red3)
      .hline(x, y - 1, 3, C.red3)
}

function hazard(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) a.set(x + i, y, ((i >> 1) & 1) === 0 ? C.gold4 : C.grey1)
}

function wrappedBlock(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, QUAR_ROOF)
  const h = clamp(st * 6 + 4, 8, H - 9)
  a.rect(x, g - h, w, h, C.blue5)
  for (let i = x + 1; i < x + w; i += 3) a.vline(i, g - h + 1, h - 1, (i & 1) === 0 ? C.grey8 : C.grey9)
  a.vline(x + w - 1, g - h, h, C.blue4)
  for (let f = 0; f * 6 + 8 <= h; f++)
    for (let i = x + 2; i + 3 <= x + w - 1; i += 6) a.rect(i, g - h + 3 + f * 6, 3, 3, C.blue3)
  for (let j = 0; j < h - 2; j++) {
    const i = Math.round((j * (w - 1)) / Math.max(1, h - 3))
    a.set(x + i, g - h + j, C.gold4).set(x + w - 1 - i, g - h + j, C.gold4)
  }
  a.rect(cx, g - 6, 3, 4, C.grey6)
    .vline(cx + 1, g - 6, 4, C.red3)
    .hline(cx, g - 5, 3, C.red3)
  hazard(a, x, g - 2, w)
  hazard(a, x + 1, g - 1, w - 1)
  a.hline(x - 1, g - h - 1, w + 2, roof[1]).hline(x - 1, g - h, w + 2, roof[2])
  beacon(a, flip ? x + 1 : x + w - 4, g - h - 3, lit)
  return finish(a)
}

const SICK: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]

function fencedBlock(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, QUAR_ROOF)
  const tent = w >= 20
  const bw = tent ? w - 9 : w
  const bx = flip ? x + w - bw : x
  const h = clamp(st * 6 + 4, 8, H - 8)
  wall(a, bx, g - h, bw, h, SICK, false)
  for (let f = 0; f * 6 + 8 <= h; f++)
    for (let i = bx + 2; i + 3 <= bx + bw - 1; i += 5) {
      const y = g - h + 3 + f * 6
      a.rect(i, y, 3, 3, C.tan1)
        .hline(i, y + 1, 3, C.tan2)
        .set(i + 1, y, C.red3)
    }
  a.hline(bx - 1, g - h - 1, bw + 2, roof[1]).hline(bx, g - h, bw, roof[2])
  const dx = bx + (bw >> 1) - 1
  a.rect(dx, g - 5, 3, 5, C.grey3).set(dx + 1, g - 4, C.red4)
  if (tent) {
    const tx = flip ? x : x + bw + 1
    for (let j = 0; j < 6; j++)
      a.hline(tx + Math.max(0, 2 - j), g - 6 + j, 8 - Math.max(0, 2 - j) * 2, j === 0 ? C.grey9 : C.grey8)
    a.vline(tx + 3, g - 5, 3, C.red4).hline(tx + 2, g - 4, 3, C.red4)
  }
  for (let i = -1; i <= w; i++) {
    if (Math.abs(x + i - (dx + 1)) <= 2) continue
    a.set(x + i, g - 3, ((i >> 1) & 1) === 0 ? C.gold4 : C.grey1)
    if ((i + 1) % 4 === 0) a.vline(x + i, g - 4, 4, C.grey5)
  }
  const px = flip ? x + w + 1 : x - 2
  a.vline(px, g - h - 2, h + 2, C.grey5)
  beacon(a, px - 1, g - h - 4, lit)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  corp_sovereign: (look) => pick(look, [logoTower, brandRow])(look),
  undercity: (look) => pick(look, [underDeck, rampShacks])(look),
  chrome_gangs: (look) => pick(look, [garage, bunker])(look),
  neon_bazaar: (look) => pick(look, [stallStack, signTower])(look),
  ghost_in_the_shrine: (look) => pick(look, [pagodaRack, toriiAltar])(look),
  black_ice: (look) => pick(look, [blackSlab, slabCluster])(look),
  plague_patch: (look) => pick(look, [wrappedBlock, fencedBlock])(look),
}
