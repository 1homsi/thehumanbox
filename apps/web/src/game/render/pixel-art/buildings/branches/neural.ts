import { Art, C, finish, gable, isLit, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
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

const clamp = (n: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, n))
const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

function ball(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const dx = i + 0.5
      const dy = j + 0.5
      if (Math.hypot(dx, dy) >= r + 0.05) continue
      const e = Math.hypot(dx + r * 0.35, dy + r * 0.35) / r
      a.set(
        cx + 1 + i,
        cy + 1 + j,
        e < 0.35 && r >= 3 ? ramp[0] : e < 0.95 ? ramp[1] : e < 1.22 ? ramp[2] : ramp[3],
      )
    }
}

const HIVE: Ramp = [C.grey9, C.grey8, C.plum5, C.plum4]
const CORD: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]

function pulse(lit: boolean) {
  return lit ? C.blue5 : C.blue4
}

function hivePods(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, CORD)
  const r = w >= 20 ? 4 : 3
  const pitch = r * 2 + 2
  const n = Math.max(1, Math.floor((w + 2) / pitch))
  const m = clamp(st, 1, Math.floor((H - 4) / (r * 2 + 3)))
  const x0 = x + ((w - (n * pitch - 2)) >> 1)
  for (let row = 0; row < m; row++) {
    const cy = g - r - 1 - row * (r * 2 + 3)
    for (let k = 0; k < n; k++) {
      const cxk = x0 + k * pitch + r - 1
      if (k + 1 < n) {
        a.hline(cxk + r, cy, 3, roof[1]).hline(cxk + r, cy + 1, 3, roof[2])
        a.set(cxk + r + 1, cy, (k + row) % 2 ? pulse(lit) : roof[0])
      }
      if (row + 1 < m) {
        a.vline(cxk, cy - r - 3, 3, roof[1]).vline(cxk + 1, cy - r - 3, 3, roof[2])
        a.set(cxk, cy - r - 2, pulse(lit))
      }
      ball(a, cxk, cy, r, HIVE)
      a.rect(cxk, cy, 2, 2, C.plum1).set(cxk, cy, lit ? C.gold5 : C.plum2)
      a.set(cxk, cy - r, roof[1]).set(cxk + 1, cy - r, roof[2])
    }
  }
  return finish(a)
}

const HEX = [2, 3, 3, 3, 3, 2]

function hexCell(a: Art, cx: number, top: number, roof: Ramp, lit: boolean) {
  for (let j = 0; j < 6; j++) {
    const half = HEX[j]
    for (let i = -half + 1; i <= half; i++) {
      const edge = j === 0 || j === 5 || i === -half + 1 || i === half
      a.set(cx + i, top + j, edge ? (j === 0 ? roof[1] : C.plum3) : j < 3 ? C.grey9 : C.grey8)
    }
  }
  a.rect(cx, top + 2, 2, 2, lit ? C.gold5 : C.plum2)
}

function hiveComb(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, CORD)
  const rows = clamp(st + 1, 2, Math.floor((H - 4) / 5))
  const cols = Math.max(1, Math.floor((w - 1) / 7))
  const x0 = x + ((w - cols * 7) >> 1) + 3
  for (let r = 0; r < rows; r++) {
    const shift = r % 2 ? (flip ? -3 : 3) : 0
    const n = r % 2 ? cols - 1 : cols
    for (let k = 0; k < n; k++) hexCell(a, x0 + k * 7 + shift, g - 6 - r * 5, roof, lit)
  }
  for (let k = 0; k < cols; k++) {
    const lx = x0 + k * 7 + 3
    for (let y = g - rows * 5 - 2; y < g; y++)
      if (a.get(lx, y) === C.plum3) a.set(lx, y, (y & 3) === 0 ? pulse(lit) : CORD[1])
  }
  return finish(a)
}

const LOG: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const SHINGLE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]

function logCabin(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SHINGLE)
  const half = (w >> 1) + 2
  const low = half > H - 18
  const rise = low ? Math.ceil(half / 2) : half
  const wh = clamp(st * 6 + 2, 7, H - rise - 6)
  for (let j = 0; j < wh; j++) a.hline(x, g - wh + j, w, j % 2 ? LOG[2] : LOG[1])
  for (let j = 0; j < wh; j += 2) a.set(x - 1, g - wh + j, LOG[0]).set(x + w, g - wh + j, LOG[0])
  const chx = flip ? x + 2 : x + w - 5
  const gy = g - wh - rise - 1
  a.rect(chx, gy, 3, rise, C.grey6)
    .vline(chx + 2, gy, rise, C.grey5)
    .hline(chx, gy, 3, C.grey7)
  a.set(chx + 1, gy - 2, C.grey8).set(chx + 2, gy - 4, C.grey9)
  gable(a, cx, gy, half, roof, LOG, 2, low)
  for (let f = 0; f * 6 + 6 <= wh; f++) {
    const y = g - wh + 2 + f * 6
    const wx = flip ? x + w - 5 : x + 2
    a.rect(wx, y, 3, 3, lit ? C.gold4 : C.blue2)
      .set(wx - 1, y, C.tan0)
      .set(wx + 3, y, C.tan0)
  }
  const dx = flip ? x + 2 : x + w - 5
  a.rect(dx, g - 5, 3, 5, C.tan0).set(dx + 2, g - 3, C.gold4)
  const px = flip ? x + w + 1 : x - 4
  for (let k = 0; k < 3; k++) a.hline(px, g - 1 - k, 3 - (k >> 1), k % 2 ? LOG[0] : LOG[2])
  return finish(a)
}

function aFrame(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SHINGLE)
  const ah = clamp(st * 7 + 13, 14, H - 2)
  const hw = (w >> 1) + 2
  for (let j = 0; j < ah; j++) {
    const half = Math.max(1, Math.round(((j + 1) * hw) / ah))
    const y = g - ah + j
    for (let i = -half + 1; i <= half; i++) {
      const rim = i <= -half + 2 || i >= half - 1
      a.set(cx + i, y, rim ? (i < 0 ? roof[1] : roof[2]) : j % 2 ? LOG[1] : LOG[2])
    }
    if (half > 2) a.set(cx - half + 1, y, roof[0])
  }
  const gy = g - ah + Math.round(ah * 0.35)
  for (let j = 0; j < 4; j++) {
    const hh = Math.max(0, j - 1)
    a.hline(cx - hh, gy + j, hh * 2 + 2, lit ? C.gold4 : C.blue3)
  }
  a.rect(cx, g - 5, 2, 5, C.tan0)
  a.hline(x - 1, g - 1, w + 2, C.tan1)
  const bx = flip ? x - 3 : x + w + 1
  a.rect(bx, g - 4, 3, 4, C.tan1)
    .hline(bx, g - 4, 3, C.tan2)
    .hline(bx, g - 2, 3, C.grey4)
  return finish(a)
}

const MAUVE: Ramp = [C.plum2, C.plum1, C.plum1, C.plum0]
const DRIP_ROOF: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]

function dripBag(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 2, 2, lit ? C.green5 : C.green4).set(x + 1, y + 1, C.green3)
}

function couchHall(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const roof = roofOf(look, DRIP_ROOF)
  const fl = clamp(st, 1, Math.floor((H - 12) / 6))
  const h = fl * 6 + 2
  wall(a, x, g - h, w, h, MAUVE, false)
  for (let f = 0; f < fl; f++) {
    const y = g - 6 - f * 6
    for (let i = x + 1; i + 6 <= x + w; i += 7) {
      a.rect(i, y, 6, 4, lit ? C.plum5 : C.plum4)
      a.hline(i, y + 3, 6, C.red2)
        .set(i, y + 2, C.tan4)
        .set(i + 1, y + 2, C.grey1)
      a.set(i + 4, y + 1, C.green4).vline(i + 4, y + 2, 1, C.green3)
    }
  }
  a.hline(x - 1, g - h - 1, w + 2, roof[1]).hline(x - 1, g - h, w + 2, roof[2])
  for (let i = x + 2; i < x + w - 2; i += 5) {
    a.vline(i, g - h - 6, 5, C.grey7)
    dripBag(a, i + 1, g - h - 6, lit)
    a.vline(i + 2, g - h - 4, 3, C.green3)
  }
  return finish(a)
}

function podBunks(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DRIP_ROOF)
  const tiers = clamp(st + 1, 2, Math.floor((H - 10) / 5))
  const pw = Math.min(w - 2, 14)
  const cols = Math.max(1, Math.floor((w + 1) / (pw + 1)))
  const x0 = x + ((w - (cols * (pw + 1) - 1)) >> 1)
  for (let k = 0; k < cols; k++) {
    const px = x0 + k * (pw + 1)
    for (let t = 0; t < tiers; t++) {
      const y = g - 5 - t * 5
      for (let j = 0; j < 4; j++) {
        const inset = j === 0 || j === 3 ? 1 : 0
        a.hline(px + inset, y + j, pw - inset * 2, j === 3 ? C.grey6 : C.grey8)
      }
      a.hline(px + 2, y + 1, pw - 4, lit ? C.plum5 : C.plum4).hline(px + 2, y + 2, pw - 4, C.plum3)
      a.set(flip ? px + pw - 3 : px + 2, y + 1, C.tan4)
    }
    a.vline(px, g - tiers * 5, tiers * 5, C.grey5).vline(px + pw - 1, g - tiers * 5, tiers * 5, C.grey5)
  }
  const ry = g - tiers * 5 - 4
  a.hline(x - 1, ry, w + 2, roof[1]).hline(x - 1, ry + 1, w + 2, roof[2])
  for (let i = x + 1; i < x + w - 1; i += 4) {
    dripBag(a, i, ry - 2, lit)
    a.vline(i + 1, ry + 2, 2, C.green3)
  }
  return finish(a)
}

const CREAM: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const IDEAS = [C.gold5, C.blue5, C.plum5, C.green5, C.red5]

function sparks(a: Art, cx: number, y: number, n: number, seed: number, lit: boolean) {
  for (let k = 0; k < n; k++) {
    const dx = Math.round(Math.sin((k + seed) * 1.7) * 2) + (k >> 1)
    const c = IDEAS[(k + seed) % IDEAS.length]
    a.set(cx + dx, y - k * 2, c)
    if (lit && k % 2 === 0) a.set(cx + dx + 1, y - k * 2, c)
  }
}

function ideaDome(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, CREAM)
  const r = radius(Math.min((w >> 1) - 1, 12))
  const bh = clamp(st * 5 - 1, 3, H - r - 12)
  wall(a, cx + 1 - r, g - bh, r * 2, bh, CREAM, false)
  for (let i = cx + 3 - r; i < cx + r - 1; i += 4) a.rect(i, g - 3, 2, 3, C.tan1).set(i, g - 3, C.gold4)
  for (let f = 1; f * 5 + 2 < bh; f++)
    for (let i = cx + 3 - r; i < cx + r - 1; i += 4) a.set(i, g - f * 5 - 2, lit ? C.gold5 : C.blue3)
  a.hline(cx + 1 - r, g - bh, r * 2, roof[1])
  dome(a, cx, g - bh - r, r, CREAM)
  a.rect(cx, g - bh - r, 2, 1, C.tan1)
  for (let i = -r + 2; i < r - 1; i += 3) a.set(cx + i, g - bh - (r >> 1), roof[1])
  sparks(a, cx, g - bh - r - 2, Math.min(5, (H - bh - r - 2) >> 1), look.variant, lit)
  return finish(a)
}

function domeCluster(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, CREAM)
  const big = radius(Math.min(Math.floor((w - 2) / 3), 6 + st))
  const radii = [big, radius(Math.max(2, big - 2)), radius(Math.max(2, big - 3))]
  a.hline(x - 1, g - 1, w + 2, roof[2]).hline(x - 1, g - 2, w + 2, roof[1])
  let px = flip ? x + w : x
  radii.forEach((r, k) => {
    if (flip ? px - r * 2 < x - 1 : px + r * 2 > x + w + 1) return
    const dcx = flip ? px - r - 1 : px + r - 1
    dome(a, dcx, g - 2 - r, r, CREAM)
    a.set(dcx, g - 2 - r, C.tan1)
    a.rect(dcx, g - 4, 2, 2, C.tan1)
    sparks(a, dcx, g - 4 - r, Math.min(3 + (k === 0 ? st : 0), (H - r - 6) >> 1), k + look.variant, lit)
    px += flip ? -(r * 2 + 1) : r * 2 + 1
  })
  return finish(a)
}

const SHELL: Ramp = [C.grey9, C.grey9, C.tan5, C.tan4]
const GILT: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]

function ear(a: Art, x: number, g: number, ew: number, eh: number, roof: Ramp, s: number, lit: boolean) {
  const rx = ew / 2
  const top = eh * 0.68
  const ry = top / 2
  const cx = x + rx
  const cy = g - eh + ry
  for (let j = 0; j < eh; j++)
    for (let i = 0; i < ew; i++) {
      const px = i + 0.5 - rx
      const py = g - eh + j + 0.5
      const inTop = (px / rx) ** 2 + ((py - cy) / ry) ** 2 <= 1
      const lobeRx = rx * 0.55
      const lcx = -s * rx * 0.3
      const lobeRy = eh - ry
      const inLobe = py > cy && ((px - lcx) / lobeRx) ** 2 + ((py - cy) / lobeRy) ** 2 <= 1
      if (!inTop && !inLobe) continue
      const rim = (px / rx) ** 2 + ((py - cy) / ry) ** 2 > 0.72 && py < cy
      a.set(x + i, g - eh + j, rim ? roof[1] : i > ew * 0.75 ? SHELL[2] : SHELL[0])
    }
  const ccx = cx + s * rx * 0.15
  const cry = ry * 0.55
  for (let j = -Math.ceil(cry); j <= Math.ceil(cry); j++)
    for (let i = -Math.ceil(rx * 0.5); i <= Math.ceil(rx * 0.5); i++)
      if ((i / (rx * 0.5)) ** 2 + (j / cry) ** 2 <= 1)
        a.set(Math.floor(ccx + i), Math.floor(cy + j + 1), C.tan3)
  for (let j = -Math.floor(cry * 0.6); j <= 0; j++)
    a.set(Math.floor(ccx - s * rx * 0.2), Math.floor(cy + j + 1), SHELL[3])
  a.set(Math.floor(ccx + s * rx * 0.15), Math.floor(cy + 1), lit ? C.gold5 : C.grey1)
}

function earHall(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GILT)
  const eh = clamp(st * 6 + 16, 16, H - 2)
  const ew = Math.max(8, Math.min(w, Math.round(eh * 0.8)))
  const s = flip ? -1 : 1
  ear(a, cx + 1 - (ew >> 1), g, ew, eh, roof, s, lit)
  a.hline(cx - (ew >> 2), g - 1, (ew >> 1) + 2, C.tan3).hline(cx - (ew >> 2) + 1, g - 2, ew >> 1, C.tan4)
  return finish(a)
}

function chorusHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, GILT)
  const ew = clamp(Math.round(w * 0.28), 5, 12)
  const hw = Math.max(4, w - ew * 2 + 4)
  const hx = cx + 1 - (hw >> 1)
  const h = clamp(st * 6 + 4, 9, H - 8)
  wall(a, hx, g - h, hw, h, SHELL, false)
  for (let f = 0; f * 6 + 7 < h; f++)
    for (let i = hx + 2; i + 3 <= hx + hw - 1; i += 4) {
      const y = g - h + 3 + f * 6
      a.hline(i, y, 2, C.tan3)
        .set(i - 1 + 0, y + 1, C.tan3)
        .set(i + 2, y + 1, C.tan3)
        .hline(i, y + 2, 2, C.tan3)
      a.hline(i, y + 1, 2, lit ? C.gold5 : C.tan1)
    }
  const half = (hw >> 1) + 1
  gable(a, cx, g - h - Math.ceil(half / 2) - 2, half, roof, null, 3, true)
  a.rect(cx, g - 5, 2, 5, C.tan1)
  ear(a, x - 2, g, ew, Math.min(h + 3, H - 4), roof, -1, lit)
  ear(a, x + w + 2 - ew, g, ew, Math.min(h + 3, H - 4), roof, 1, lit)
  return finish(a)
}

const TAPE: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]

function foil(x: number, y: number) {
  const k = (x * 7 + y * 13) % 5
  return k === 0 ? C.grey9 : k === 1 ? C.grey7 : k === 2 ? C.blue5 : C.grey8
}

function sandbag(a: Art, x: number, g: number, w: number) {
  for (let i = 0; i < w; i++)
    a.set(x + i, g - 1, i % 3 === 2 ? C.tan2 : C.tan3).set(x + i, g - 2, i % 3 === 0 ? C.tan2 : C.tan4)
}

function foilDome(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, TAPE)
  const r = radius(Math.min((w >> 1) - 1, 10))
  const bh = st >= 2 ? clamp(st * 5 - 4, 0, H - r - 10) : 0
  if (bh) {
    const bx = cx + 1 - r
    for (let j = 0; j < bh; j++) for (let i = 0; i < r * 2; i++) a.set(bx + i, g - bh + j, foil(bx + i, j))
    for (let j = g - bh + 3; j < g; j += 5) a.hline(bx, j, r * 2, roof[1])
  }
  dome(a, cx, g - bh - r, r, [C.grey9, C.grey8, C.grey7, C.grey6])
  for (let j = 0; j < r; j++)
    for (let i = -r; i <= r; i++) {
      const c = a.get(cx + i, g - bh - r + j)
      if (c === C.grey8 || c === C.grey9) a.set(cx + i, g - bh - r + j, foil(cx + i, j))
    }
  a.hline(cx - r + 1, g - bh - (r >> 1), r * 2, roof[1])
  a.rect(cx, g - 4, 2, 4, C.grey2)
  sandbag(a, x - 1, g, w + 2)
  const ax = flip ? cx - (r >> 1) : cx + (r >> 1) + 1
  for (let k = 0; k < 6; k++) a.set(ax + (k % 2), g - bh - r - k, C.grey5)
  a.set(ax, g - bh - r - 6, lit ? C.red5 : C.red4)
  return finish(a)
}

function foilBox(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, TAPE)
  const half = clamp((w >> 1) - 1, 3, Math.max(3, H - 18))
  const h = clamp(st * 6 + 2, 7, H - half - 4)
  for (let j = 0; j < h; j++) for (let i = 0; i < w; i++) a.set(x + i, g - h + j, foil(x + i, j))
  for (let i = x + 3; i < x + w - 1; i += 5) a.vline(i, g - h, h, roof[1])
  for (let j = 0; j < half; j++) {
    const hh = Math.max(1, Math.round(((j + 1) * (w >> 1)) / half))
    for (let i = -hh + 1; i <= hh; i++) a.set(cx + i, g - h - half + j, foil(cx + i, j + 3))
  }
  a.hline(x - 1, g - h, w + 2, roof[2])
  const dx = flip ? x + w - 4 : x + 1
  a.rect(dx, g - 5, 3, 5, C.tan2)
    .set(dx + 1, g - 4, C.tan1)
    .set(dx + 1, g - 2, C.tan1)
  a.rect(flip ? x + 1 : x + w - 4, g - h + 2, 2, 2, lit ? C.gold4 : C.grey3)
  sandbag(a, flip ? x + w + 1 : x - 4, g, 3)
  return finish(a)
}

const FADED: Ramp = [C.tan5, C.tan4, C.tan4, C.tan3]
const OLD_ROOF: Ramp = [C.red4, C.red3, C.red2, C.red1]

function tag(a: Art, x: number, y: number, n: number) {
  a.hline(x, y, n, C.grey9)
  for (let i = 0; i < n; i++) a.set(x + i, y + 1, i % 2 ? C.grey9 : C.grey2)
}

function note(a: Art, x: number, y: number) {
  a.rect(x, y, 2, 2, C.gold5).set(x + 1, y + 1, C.gold4)
}

function labelHouse(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, OLD_ROOF)
  const half = (w >> 1) + 1
  const wh = clamp(st * 6 + 3, 8, H - Math.ceil(half / 2) - 8)
  wall(a, x, g - wh, w, wh, FADED, false)
  const ry = gable(a, cx, g - wh - Math.ceil(half / 2) - 2, half, roof, FADED, 3, true)
  if (half >= 5) tag(a, cx - 1, ry - 2, 4)
  for (let f = 0; f * 6 + 8 <= wh; f++) {
    const y = g - wh + 2 + f * 6
    for (let i = x + 2; i + 3 <= x + w - 1; i += 6) {
      if (f === 0 && Math.abs(i + 1 - cx) < 3) continue
      a.rect(i, y, 3, 2, lit ? C.gold4 : C.blue3)
      tag(a, i, y + 2, 3)
    }
  }
  a.rect(cx, g - 5, 2, 5, C.tan1)
  tag(a, cx - 1, g - 7, 4)
  for (let k = 0; k < Math.max(2, w >> 3); k++)
    note(a, x + 1 + ((k * 11 + look.variant * 3) % (w - 3)), g - 3 - ((k * 5) % Math.max(1, wh - 4)))
  const px = flip ? x + w + 1 : x - 3
  a.vline(px + 1, g - 5, 5, C.tan1)
  tag(a, px, g - 7, 3)
  return finish(a)
}

function labelBox(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, OLD_ROOF)
  const h = clamp(st * 6 + 5, 9, H - 6)
  wall(a, x, g - h, w, h, [C.grey8, C.grey7, C.grey6, C.grey5], false)
  a.hline(x - 1, g - h - 2, w + 2, roof[1]).hline(x - 1, g - h - 1, w + 2, roof[2])
  for (let i = x + 1; i < x + w - 1; i += 3) {
    const len = 1 + ((i * 3 + look.variant) % 3)
    a.vline(i, g - h, len, C.grey4).set(i, g - h + len, i % 2 ? C.grey9 : C.gold5)
  }
  for (let f = 0; f * 6 + 10 <= h; f++)
    for (let i = x + 2; i + 4 <= x + w - 1; i += 6) {
      const y = g - h + 5 + f * 6
      a.rect(i, y, 4, 2, lit ? C.gold5 : C.blue3)
      tag(a, i, y - 2, 4)
    }
  const dx = flip ? x + 2 : x + w - 5
  a.rect(dx, g - 5, 3, 5, C.tan1)
  tag(a, dx - 1, g - 7, 5)
  const ax = flip ? dx + 5 : dx - 5
  const dir = flip ? -1 : 1
  if (ax > x && ax + 3 < x + w) {
    a.hline(ax, g - 3, 3, C.grey9).set(ax + (dir > 0 ? 2 : 0) + dir, g - 3, C.grey9)
    a.set(ax + (dir > 0 ? 2 : 0), g - 4, C.grey9).set(ax + (dir > 0 ? 2 : 0), g - 2, C.grey9)
  }
  note(a, cx - 3, g - h + 2)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  hive_mind: (look) => pick(look, [hivePods, hiveComb])(look),
  the_unplugged: (look) => pick(look, [logCabin, aFrame])(look),
  dream_addicts: (look) => pick(look, [couchHall, podBunks])(look),
  thought_market: (look) => pick(look, [ideaDome, domeCluster])(look),
  one_voice: (look) => pick(look, [earHall, chorusHall])(look),
  mind_war: (look) => pick(look, [foilDome, foilBox])(look),
  forgetting: (look) => pick(look, [labelHouse, labelBox])(look),
}
