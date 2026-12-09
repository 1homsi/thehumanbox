import { Art, C, finish, isLit } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { cone } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

export const sizeOf = (look: Look) => (look.fw <= 1 ? 0 : look.fw === 2 ? 1 : 2)
export const by = <T>(look: Look, sizes: readonly [T, T, T]): T => sizes[sizeOf(look)]
export const pick = (look: Look, forms: readonly EraHome[]): Art => forms[look.variant % forms.length](look)
export const CX = 23
export const G = 50
export const board = () => new Art(48, 56)

export function mound(a: Art, cx: number, g: number, w: number, h: number, r: Ramp) {
  for (let j = 0; j < h; j++) {
    const t = (h - j - 0.5) / h
    const half = Math.max(1, Math.round((w / 2) * Math.sqrt(1 - t * t)))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      let c = r[1]
      if (u > 0.86 || (u > 0.72 && j > h * 0.5)) c = r[3]
      else if (u > 0.62) c = r[2]
      else if (j >= 1 && j <= Math.max(1, h >> 2) + 1 && u > 0.2 && u < 0.42) c = r[0]
      a.set(cx + i, g - h + j, c)
    }
  }
}

export function ball(a: Art, cx: number, cy: number, rx: number, ry: number, r: Ramp) {
  for (let j = -ry; j <= ry; j++) {
    const half = Math.max(1, Math.round(rx * Math.sqrt(1 - (j * j) / ((ry + 0.5) * (ry + 0.5)))))
    for (let i = -half + 1; i <= half; i++) {
      const u = (i + half - 0.5) / (half * 2)
      const v = (j + ry) / (ry * 2)
      let c = r[1]
      if (u > 0.82 || v > 0.85) c = r[3]
      else if (u > 0.6 || v > 0.65) c = r[2]
      else if (u < 0.42 && v < 0.4 && v > 0.1) c = r[0]
      a.set(cx + i, cy + j, c)
    }
  }
}

export function line(a: Art, x0: number, y0: number, x1: number, y1: number, c: number) {
  const n = Math.max(Math.abs(x1 - x0), Math.abs(y1 - y0), 1)
  for (let k = 0; k <= n; k++)
    a.set(Math.round(x0 + ((x1 - x0) * k) / n), Math.round(y0 + ((y1 - y0) * k) / n), c)
}

export function fleck(a: Art, from: number, to: number, every: number, phase = 0) {
  for (let y = 0; y < a.h; y++)
    for (let x = 0; x < a.w; x++)
      if (a.get(x, y) === from && (x * 3 + y * 5 + phase) % every === 0) a.set(x, y, to)
}

export function topOf(a: Art, x: number): number {
  for (let y = 0; y < a.h; y++) if (a.get(x, y)) return y
  return -1
}

export function stonework(a: Art, x: number, y: number, w: number, h: number, r: Ramp) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      let c = j === 0 ? r[0] : r[1]
      if ((i + (j % 2) * 2) % 4 === 3) c = r[2]
      if (i === w - 1) c = r[3]
      a.set(x + i, y + j, c)
    }
}

export function hearth(a: Art, x: number, g: number, lit: boolean) {
  a.set(x - 1, g - 1, C.grey5).set(x + 1, g - 1, C.grey5)
  a.set(x, g - 1, C.red4).set(x, g - 2, lit ? C.gold5 : C.gold4)
}

export function coldHearth(a: Art, x: number, g: number) {
  a.set(x - 1, g - 1, C.grey6)
    .set(x, g - 1, C.grey3)
    .set(x + 1, g - 1, C.grey5)
}

const DUNE_STONE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const SNOW: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const HIDE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const WEAVE: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const LEAVES: Ramp = [C.green4, C.green3, C.green2, C.green1]
const SHELL: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const REED: Ramp = [C.green4, C.green3, C.green2, C.green1]
const ROCK: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const PILED: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const HORSE: Ramp = [C.gold3, C.gold2, C.gold1, C.tan0]
const BRUSH: Ramp = [C.green2, C.green1, C.green0, C.blue0]
const DIRT: Ramp = [C.tan2, C.tan1, C.tan0, C.tan0]
const DARK: Ramp = [C.gold0, C.gold0, C.gold0, C.gold0]

function skinScreen(look: Look): Art {
  const a = board()
  const w = by(look, [12, 20, 28])
  const wh = by(look, [3, 4, 5])
  const ph = by(look, [9, 13, 16])
  const sag = by(look, [1, 2, 2])
  const seam = by(look, [4, 5, 6])
  const x = CX - (w >> 1) + 1
  stonework(a, x, G - wh, w, wh, DUNE_STONE)
  a.set(x, G - wh, 0).set(x + w - 1, G - wh, 0)
  const l = x + 1
  const r = x + w - 2
  for (let i = l + 1; i < r; i++) {
    const t = (i - l) / (r - l)
    const top = G - ph + 1 + Math.round(Math.sin(t * Math.PI) * sag)
    const end = G - wh - 1 - ((i - l) % 3 === 0 ? 1 : 0)
    for (let y = top; y <= end; y++) {
      let c: number = t > 0.66 ? C.tan4 : C.tan5
      if (y === top) c = C.gold5
      else if ((i - l) % seam === 0) c = C.tan3
      else if (sizeOf(look) > 0 && y === top + 3) c = C.red3
      a.set(i, y, c)
    }
  }
  a.vline(l, G - ph, ph - wh, C.gold1).vline(r, G - ph, ph - wh, C.gold1)
  return finish(a)
}

function stoneCrescent(look: Look): Art {
  const a = board()
  const w = by(look, [12, 20, 26])
  const h = by(look, [4, 6, 8])
  const ph = by(look, [9, 13, 16])
  const lx = CX - (w >> 1) + 2
  a.vline(lx, G - ph - 1, ph + 1, C.gold1)
  mound(a, CX, G, w, h, DUNE_STONE)
  for (let y = G - h; y < G; y++)
    for (let i = -w; i <= w; i++)
      if (a.get(CX + i, y) === DUNE_STONE[1] && (i + ((y - G) % 2) * 2 + 40) % 4 === 3)
        a.set(CX + i, y, DUNE_STONE[2])
  mound(a, CX + 1, G, w - by(look, [6, 8, 10]), h - by(look, [1, 2, 3]), DARK)
  if (sizeOf(look) > 0) hearth(a, CX + 1, G, isLit(look))
  const ex = CX + (w >> 2) + 1
  const ey = G - h - 1
  const n = ex - lx
  for (let k = 0; k <= n; k++) {
    const y = Math.round(G - ph + ((ey - (G - ph)) * k) / n)
    a.set(lx + k, y, C.gold5).set(lx + k, y + 1, k % 4 === 3 ? C.tan3 : C.tan5)
    if (k > 1 && k < n - 1) a.set(lx + k, y + 2, C.tan4)
  }
  a.vline(ex, ey, 2, C.gold1)
  return finish(a)
}

function snowHollow(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 30])
  const h = by(look, [5, 7, 9])
  const hh = by(look, [2, 3, 4])
  mound(a, CX, G, w, h, SNOW)
  for (let y = G - h; y < G - h + hh; y++)
    for (let i = -w; i <= w; i++) {
      const x = CX + i
      if (!a.get(x, y)) continue
      if (y === G - h + hh - 1 && (i & 1) === 0) continue
      a.set(x, y, i > 2 ? C.tan2 : y === G - h ? C.tan4 : C.tan3)
    }
  const span = by(look, [3, 6, 9])
  for (let i = -span; i <= span; i += 3) {
    const x = CX + i + 1
    const top = topOf(a, x)
    a.set(x, top - 1, C.grey9)
    for (let y = top; y < G - h + hh; y++) a.set(x, y, i > 2 ? C.grey8 : C.grey9)
  }
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [2, 3, 4])
  const dx = CX - (dw >> 1) + 1
  a.rect(dx, G - dh, dw, dh, C.blue0)
  a.hline(dx - 1, G - dh - 1, dw + 2, C.grey7)
  if (sizeOf(look) > 0) {
    const tx = dx + dw + 2
    a.vline(tx, G - dh - 1, dh + 1, C.tan5).set(tx - 1, G - dh - 2, C.tan5)
    a.set(tx - 2, G - dh - 2, C.tan4)
  }
  return finish(a)
}

function hideDrift(look: Look): Art {
  const a = board()
  const w = by(look, [16, 24, 32])
  const h = by(look, [3, 4, 5])
  const cw = by(look, [8, 14, 18])
  const ch = by(look, [7, 10, 13])
  const top = G - ch
  cone(a, CX, top, cw, ch, HIDE, 2, false)
  line(a, CX, top + 1, CX - (cw >> 1) + 2, G - 2, C.grey9)
  line(a, CX + 1, top + 1, CX + (cw >> 1) - 1, G - 2, C.grey8)
  a.set(CX - 1, top - 2, C.grey9).set(CX, top - 1, C.grey9)
  a.set(CX + 2, top - 2, C.grey8).set(CX + 1, top - 1, C.grey8)
  mound(a, CX, G, w, h, SNOW)
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [3, 5, 7])
  const dx = CX - (dw >> 1) + 1
  a.rect(dx, G - dh, dw, dh, C.blue0)
  a.hline(dx - 1, G - dh - 1, dw + 2, C.grey9)
  if (sizeOf(look) > 0) {
    a.set(CX - 2, top + 3, C.grey9)
      .set(CX - 3, top + 4, C.grey9)
      .set(CX - 2, top + 4, C.grey9)
  }
  return finish(a)
}

function weave(a: Art, cx: number, cy: number, rx: number, ry: number) {
  ball(a, cx, cy, rx, ry, WEAVE)
  for (let j = -ry; j <= ry; j++)
    for (let i = -rx; i <= rx; i++) {
      const c = a.get(cx + i, cy + j)
      if (c === WEAVE[1] && (i + j) % 2 === 0) a.set(cx + i, cy + j, WEAVE[2])
      else if (c === WEAVE[2] && (i + j) % 2 === 0) a.set(cx + i, cy + j, WEAVE[3])
    }
}

function branchNest(look: Look): Art {
  const a = board()
  const th = by(look, [7, 12, 16])
  const rx = by(look, [4, 6, 8])
  const ry = by(look, [3, 4, 6])
  const tw = by(look, [2, 3, 3])
  const cy = G - th - ry + 1
  line(a, CX, G - th, CX - rx - 1, G - th - ry, C.tan1)
  line(a, CX + tw - 1, G - th, CX + tw + rx, G - th - ry, C.tan0)
  mound(a, CX + 1, cy - ry + 3, rx * 2 + 6, by(look, [3, 4, 5]), LEAVES)
  mound(a, CX - rx - 1, G - th - ry + 2, by(look, [4, 6, 8]), by(look, [2, 3, 4]), LEAVES)
  mound(a, CX + tw + rx, G - th - ry + 2, by(look, [4, 6, 8]), by(look, [2, 3, 4]), LEAVES)
  a.rect(CX, G - th, tw, th, C.tan1).vline(CX + tw - 1, G - th, th, C.tan0)
  a.set(CX - 1, G - 1, C.tan1).set(CX + tw, G - 1, C.tan0)
  weave(a, CX + 1, cy, rx, ry)
  const dw = by(look, [2, 3, 3])
  a.rect(CX + 1 - (dw >> 1), cy - (dw >> 1), dw, dw, C.gold0)
  a.vline(CX - rx - 2, G - th - ry + 2, by(look, [2, 3, 4]), C.green1)
  a.vline(CX + tw + rx + 2, G - th - ry + 2, by(look, [1, 2, 3]), C.green1)
  if (sizeOf(look) > 0) for (let y = cy + ry + 1; y < G; y += 2) a.set(CX - 3, y, C.gold3)
  return finish(a)
}

function slungNest(look: Look): Art {
  const a = board()
  const d = by(look, [6, 9, 12])
  const th = by(look, [12, 17, 22])
  const tw = by(look, [1, 2, 2])
  const rx = by(look, [4, 6, 8])
  const ry = by(look, [2, 3, 4])
  const cy = G - th + by(look, [6, 8, 10])
  const xl = CX - d
  const xr = CX + 1 + d
  a.rect(xl, G - th, tw, th, C.tan1)
  a.rect(xr - tw + 1, G - th, tw, th, C.tan0)
  line(a, xl + tw, cy - ry - 2, CX - rx + 1, cy, C.gold2)
  line(a, xr - tw, cy - ry - 2, CX + rx, cy, C.gold2)
  mound(a, CX, G - th + 2, d * 2 + 8, by(look, [4, 5, 6]), LEAVES)
  fleck(a, LEAVES[1], LEAVES[0], 7)
  weave(a, CX, cy, rx, ry)
  const dw = by(look, [2, 2, 3])
  a.rect(CX - (dw >> 1) + 1, cy - 1, dw, by(look, [2, 2, 3]), C.gold0)
  a.vline(xl - 1, G - th + 2, by(look, [2, 3, 4]), C.green1)
  a.vline(xr + 1, G - th + 2, by(look, [3, 4, 5]), C.green1)
  for (let y = cy + ry + 1; y < G; y += 2) a.set(CX, y, C.gold3)
  return finish(a)
}

function shellMound(a: Art, look: Look) {
  mound(a, CX, G, by(look, [16, 24, 32]), by(look, [4, 6, 8]), SHELL)
  fleck(a, SHELL[1], C.plum5, 7)
  fleck(a, SHELL[1], C.tan4, 7, 3)
  fleck(a, SHELL[2], C.tan3, 5, 1)
}

function reedArch(look: Look): Art {
  const a = board()
  const base = G - by(look, [4, 6, 8]) + 2
  const w = by(look, [8, 12, 16])
  const h = by(look, [6, 8, 10])
  mound(a, CX, base, w, h, REED)
  for (let y = base - h; y < base; y++)
    for (let i = -w; i <= w; i++) {
      const c = a.get(CX + i, y)
      if (!c || (i & 1) === 0) continue
      a.set(CX + i, y, c === REED[3] || c === REED[2] ? C.gold3 : C.gold4)
    }
  const band = base - Math.round(h * 0.55)
  for (let i = -w; i <= w; i++) if (a.get(CX + i, band)) a.set(CX + i, band, C.tan1)
  const dw = by(look, [2, 2, 4])
  a.rect(CX - (dw >> 1) + 1, base - by(look, [3, 4, 5]), dw, by(look, [3, 4, 5]), C.gold0)
  shellMound(a, look)
  return finish(a)
}

function reedLean(look: Look): Art {
  const a = board()
  const base = G - by(look, [4, 6, 8]) + 2
  const w = by(look, [8, 11, 14])
  const h = by(look, [6, 9, 11])
  const x = CX - by(look, [5, 9, 12])
  for (let i = 0; i < w; i++) {
    const top = base - h + Math.floor((i * (h - 2)) / (w - 1))
    for (let y = top; y < base; y++) {
      const shade = i > w * 0.6
      let c: number = i % 2 ? (shade ? C.gold3 : C.gold4) : shade ? C.green2 : C.green3
      if (y === top) c = C.green4
      a.set(x + i, y, c)
    }
  }
  a.vline(x, base - h - 2, h + 2, C.gold1)
  if (sizeOf(look) > 0) {
    const rx = x + w + 2
    const rw = by(look, [0, 6, 9])
    const ry = base - by(look, [0, 6, 7])
    a.vline(rx, ry, base - ry, C.gold1).vline(rx + rw, ry, base - ry, C.gold1)
    a.hline(rx, ry, rw + 1, C.gold2)
    for (let i = 3; i < rw; i += 3) a.set(rx + i, ry + 1, C.blue4).set(rx + i, ry + 2, C.blue3)
  }
  shellMound(a, look)
  return finish(a)
}

function handprint(a: Art, x: number, y: number, c: number) {
  a.set(x, y, c)
    .set(x + 2, y, c)
    .hline(x, y + 1, 3, c)
    .set(x + 1, y + 2, c)
}

function cragMouth(look: Look): Art {
  const a = board()
  const w = by(look, [16, 24, 32])
  const h = by(look, [11, 16, 20])
  mound(a, CX, G, w, Math.round(h * 0.7), ROCK)
  mound(a, CX - by(look, [2, 3, 4]), G, Math.round(w * 0.3) * 2, h, ROCK)
  line(a, CX - by(look, [5, 8, 10]), G - 3, CX - by(look, [3, 5, 7]), G - h + 3, C.grey3)
  for (let i = -w; i <= w; i += 3) {
    const top = topOf(a, CX + i)
    if (top >= 0 && (i + 60) % 2 === 0) a.set(CX + i, top, C.green2)
  }
  const mw = by(look, [6, 10, 12])
  const mh = by(look, [5, 8, 10])
  const mx = CX + by(look, [2, 3, 4])
  mound(a, mx, G, mw, mh, DARK)
  const ww = by(look, [3, 5, 6])
  const wallH = by(look, [3, 5, 6])
  stonework(a, mx - (mw >> 1) + 1, G - wallH, ww, wallH, PILED)
  if (isLit(look)) a.set(mx + 2, G - 1, C.red4).set(mx + 2, G - 2, C.gold4)
  if (sizeOf(look) > 0) {
    handprint(a, mx + (mw >> 1) + 1, G - mh, C.red4)
    handprint(a, mx - 2, G - mh - 4, C.gold4)
  } else a.set(mx + 2, G - mh - 2, C.red4)
  return finish(a)
}

function twinBoulders(look: Look): Art {
  const a = board()
  const w = by(look, [20, 28, 34])
  const h = by(look, [9, 13, 17])
  const off = by(look, [4, 6, 8])
  mound(a, CX + off, G, Math.round(w * 0.3) * 2, Math.round(h * 0.75), ROCK)
  mound(a, CX - off + 1, G, Math.round(w * 0.33) * 2, h, ROCK)
  line(a, CX - off - 2, G - h + 2, CX - off - by(look, [3, 5, 6]), G - 2, C.grey3)
  for (let i = -w; i <= w; i += 4) {
    const top = topOf(a, CX + i)
    if (top >= 0) a.set(CX + i, top, C.green2)
  }
  const mw = by(look, [10, 14, 18])
  const mh = by(look, [5, 7, 9])
  mound(a, CX + 1, G, mw, mh, DARK)
  const wallH = by(look, [2, 3, 4])
  const gap = by(look, [2, 3, 3])
  for (let y = G - wallH; y < G; y++)
    for (let i = -mw; i <= mw; i++) {
      if (a.get(CX + 1 + i, y) !== C.gold0 || (i >= 1 && i <= gap)) continue
      const j = y - (G - wallH)
      a.set(CX + 1 + i, y, j === 0 ? PILED[0] : (i + j * 2 + 40) % 4 === 3 ? PILED[2] : PILED[1])
    }
  if (isLit(look)) a.set(CX + 3, G - 1, C.red4).set(CX + 3, G - 2, C.gold4)
  handprint(a, CX - (mw >> 1) - 3, G - mh, C.red4)
  if (sizeOf(look) > 0) handprint(a, CX + (mw >> 1) + 2, G - mh + 1, C.gold4)
  return finish(a)
}

function patch(a: Art, cx: number, cy: number, rx: number, ry: number, c: number, only: Ramp) {
  for (let j = -ry; j <= ry; j++)
    for (let i = -rx; i <= rx; i++) {
      if ((i * i) / (rx * rx + 0.5) + (j * j) / (ry * ry + 0.5) > 1) continue
      if (only.includes(a.get(cx + i, cy + j))) a.set(cx + i, cy + j, c)
    }
}

function hideDome(a: Art, look: Look, cx: number, w: number, h: number) {
  mound(a, cx, G, w, h, HORSE)
  patch(a, cx - (w >> 2), G - Math.round(h * 0.55), by(look, [1, 2, 3]), by(look, [1, 2, 2]), C.tan5, HORSE)
  patch(a, cx + (w >> 3) + 1, G - Math.round(h * 0.8), by(look, [1, 2, 2]), 1, C.tan5, HORSE)
  patch(a, cx + (w >> 2) + 1, G - Math.round(h * 0.3), by(look, [1, 1, 2]), 1, C.tan4, HORSE)
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [2, 3, 4])
  a.rect(cx - (dw >> 1) + 1, G - dh, dw, dh, C.gold0)
  a.hline(cx - (dw >> 1), G - dh - 1, dw + 2, C.tan4)
}

function domeAndDrag(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 28])
  const h = by(look, [5, 8, 10])
  hideDome(a, look, CX, w, h)
  const up = by(look, [4, 5, 6])
  const fx = CX + (w >> 1)
  const spread = by(look, [3, 5, 6])
  line(a, fx + 1, G - 1, CX + 2, G - h - up, C.tan2)
  line(a, fx - spread, G - 1, CX + 1, G - h - up, C.tan3)
  for (let k = 1; k <= by(look, [1, 2, 3]); k++) {
    const y = G - 1 - k * by(look, [2, 3, 3])
    const t = (G - 1 - y) / (h + up - 1)
    const xa = Math.round(fx - spread + (CX + 1 - fx + spread) * t)
    const xb = Math.round(fx + 1 + (CX + 2 - fx - 1) * t)
    a.hline(xa + 1, y, xb - xa - 1, C.tan4)
  }
  return finish(a)
}

function domeDragPacked(look: Look): Art {
  const a = board()
  const w = by(look, [10, 18, 22])
  const h = by(look, [4, 6, 8])
  const len = by(look, [8, 10, 14])
  const cx = CX - (len >> 1)
  hideDome(a, look, cx, w, h)
  const x0 = cx + (w >> 1) + 1
  const rise = by(look, [2, 3, 4])
  line(a, x0, G - 1 - rise, x0 + len, G - 1, C.tan3)
  const bw = by(look, [4, 5, 8])
  const bh = by(look, [2, 3, 4])
  const bx = x0 + 1
  const top = G - rise - bh
  a.rect(bx, top, bw, bh, C.tan4).hline(bx, top, bw, C.tan5)
  a.hline(bx, top + bh - 1, bw, C.tan2)
  a.vline(bx + 1, top, bh, C.red3)
  if (bw > 4) a.vline(bx + bw - 2, top, bh, C.red3)
  a.set(x0 - 1, G - 2 - rise, C.tan3)
  return finish(a)
}

function bareLean(look: Look): Art {
  const a = board()
  const w = by(look, [12, 20, 26])
  const h = by(look, [9, 13, 16])
  const x = CX - (w >> 1) + 1
  const slope = (i: number) => G - h + Math.round((i * (h - 3)) / (w - 1))
  const lath = G - Math.round(h * 0.35)
  for (let i = 0; i < w; i++) {
    if (i % by(look, [3, 4, 4]) === 0) a.vline(x + i, slope(i), G - slope(i), i === 0 ? C.tan2 : C.tan1)
    if (slope(i) < lath && i % 2 === 0) a.set(x + i, lath, C.tan1)
    a.set(x + i, slope(i), C.tan2)
  }
  a.set(x, G - h - 1, C.tan2)
    .set(x - 1, G - h - 2, C.tan2)
    .set(x + 1, G - h - 2, C.tan1)
  const from = Math.round(w * 0.3)
  const to = Math.round(w * 0.6)
  for (let i = from; i < to; i++)
    for (let y = slope(i) + 1; y <= slope(i) + by(look, [2, 3, 4]) + (i % 2); y++)
      a.set(x + i, y, (i + y) % 3 === 0 ? C.grey5 : C.tan3)
  if (sizeOf(look) > 0) {
    coldHearth(a, x + w - 3, G)
    a.hline(x + 2, G - 1, 2, C.grey9)
  }
  return finish(a)
}

function bareCone(look: Look): Art {
  const a = board()
  const w = by(look, [10, 16, 22])
  const h = by(look, [10, 14, 18])
  const n = by(look, [3, 4, 5])
  const top = G - h
  for (let y = top + Math.round(h * 0.55); y < G - 2; y++) {
    const t = (y - top) / (h - 1)
    const left = Math.round(CX - (w / 2) * t)
    for (let i = 1; i <= by(look, [1, 2, 3]); i++)
      if ((left + i + y) % 4 !== 0) a.set(left + i, y, i > 1 ? C.grey5 : C.tan3)
  }
  for (let k = 0; k < n; k++) {
    const bx = Math.round(CX - w / 2 + 1 + (k * (w - 1)) / (n - 1))
    const ax = Math.round(CX + 0.5 + (CX + 0.5 - bx) * 0.18)
    line(a, bx, G - 1, ax, top, k < n / 2 ? C.tan2 : C.tan1)
  }
  a.hline(CX, top + 3, 2, C.gold3)
  if (sizeOf(look) > 0) coldHearth(a, CX + 1, G)
  return finish(a)
}

function brushHeap(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 30])
  const h = by(look, [4, 6, 8])
  mound(a, CX, G, w, h, BRUSH)
  fleck(a, BRUSH[1], C.tan1, 6)
  fleck(a, BRUSH[1], BRUSH[2], 4, 1)
  fleck(a, BRUSH[2], C.gold1, 5, 2)
  for (let i = -(w >> 1) + 3; i < w >> 1; i += 4) {
    const top = topOf(a, CX + i)
    a.set(CX + i, top - 1, (i + 60) % 8 === 0 ? C.tan1 : C.green1)
    if ((i + 60) % 8 === 0) a.set(CX + i + 1, top - 2, C.tan1)
  }
  a.rect(CX - by(look, [3, 5, 7]), G - by(look, [1, 2, 2]), by(look, [2, 3, 4]), by(look, [1, 2, 2]), C.gold0)
  return finish(a)
}

function coveredPit(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 30])
  const h = by(look, [3, 4, 5])
  mound(a, CX, G, w, h, DIRT)
  const hw = w - by(look, [4, 6, 8])
  mound(a, CX, G - 1, hw, h - 1, DARK)
  for (let k = 0; k < by(look, [3, 5, 7]); k++) {
    const x0 = CX - (hw >> 1) + k * 4
    line(a, x0, G - 1, x0 + by(look, [3, 4, 5]), G - h - 1, k % 2 ? C.gold1 : C.tan1)
  }
  for (let y = G - h - 1; y < G - 1; y++)
    for (let x = CX + 1 - (hw >> 2); x <= CX + (hw >> 1) + 1; x++)
      if ((x * 3 + y * 5) % 4 < 2) a.set(x, y, (x + y) % 3 === 0 ? C.green2 : C.green1)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  dune_wanderers: (look) => pick(look, [skinScreen, stoneCrescent]),
  ice_followers: (look) => pick(look, [snowHollow, hideDrift]),
  canopy_folk: (look) => pick(look, [branchNest, slungNest]),
  shell_gatherers: (look) => pick(look, [reedArch, reedLean]),
  cave_kin: (look) => pick(look, [cragMouth, twinBoulders]),
  herd_trackers: (look) => pick(look, [domeAndDrag, domeDragPacked]),
  the_hungry: (look) => pick(look, [bareLean, bareCone]),
  the_hunted: (look) => pick(look, [brushHeap, coveredPit]),
}
