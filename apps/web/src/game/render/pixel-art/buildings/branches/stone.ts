import { Art, C, ROOF, WALL, finish, gable, isLit, legend, rows, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { cone } from '../shapes.ts'
import { earlyRoof } from '../homes-early.ts'
import type { EraHome } from '../home-by-era.ts'
import { CX, G, ball, board, by, coldHearth, fleck, line, mound, pick, sizeOf, topOf } from './pre-stone.ts'

const L = legend(ROOF.hide, WALL.daub)
const SANDSTONE: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const HIDE: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const DARK_HIDE: Ramp = [C.tan2, C.tan1, C.tan0, C.tan0]
const LEAVES: Ramp = [C.green4, C.green3, C.green2, C.green1]
const REED_WALL: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const FELT: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const DEAD: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const COLD: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const DARK_WOOD: Ramp = [C.tan2, C.tan1, C.tan0, C.tan0]
const SKULL = rows('skull', 'hhh', 'khk', '.h.')

function cliff(a: Art, x: number, top: number, w: number, h: number, crag = 0) {
  for (let i = 0; i < w; i++) {
    const edge = Math.min(i, w - 1 - i)
    const step = i > w * 0.8 ? crag * 2 : i > w * 0.45 ? crag : 0
    const drop = step + (edge < 2 ? 2 - edge : (i * 7) % 5 === 0 ? 1 : 0)
    for (let y = top + drop; y < top + h; y++) {
      const j = y - top
      let c = SANDSTONE[1]
      if (y === top + drop) c = SANDSTONE[0]
      else if (j % 4 === 3) c = j % 8 === 7 ? C.tan4 : i % 5 === 0 ? SANDSTONE[1] : SANDSTONE[2]
      if (i >= w - 2 && y > top + drop) c = j % 4 === 3 ? SANDSTONE[3] : SANDSTONE[2]
      a.set(x + i, y, c)
    }
  }
}

function room(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  a.rect(x, y, w, h, C.gold0)
  a.hline(x, y - 1, w, C.gold2)
  if (lit) a.rect(x, y + h - 2, w, 2, C.red5).hline(x, y + h - 2, w, C.grey9)
}

function ladder(a: Art, x: number, y: number, h: number) {
  a.vline(x, y, h, C.gold1).vline(x + 2, y, h, C.gold1)
  for (let j = 1; j < h; j += 2) a.set(x + 1, y + j, C.tan2)
}

function mesaRooms(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 28])
  const h = by(look, [14, 20, 26])
  const x = CX - (w >> 1) - 1
  const lit = isLit(look)
  cliff(a, x, G - h, w, h, by(look, [1, 2, 3]))
  mound(a, x + w, G, by(look, [4, 6, 8]), by(look, [2, 3, 4]), SANDSTONE)
  const dw = by(look, [2, 3, 3])
  const dh = by(look, [3, 5, 6])
  room(a, x + 2, G - dh, dw, dh, false)
  const up = G - by(look, [9, 12, 14])
  const ww = by(look, [2, 2, 3])
  const wn = by(look, [2, 3, 4])
  for (let k = 0; k < wn; k++)
    room(a, x + 2 + k * (ww + by(look, [2, 3, 3])), up, ww, by(look, [2, 3, 3]), lit)
  a.hline(x + 1, up + by(look, [2, 3, 3]), w - 2, C.gold2)
  if (sizeOf(look) === 2) {
    room(a, x + 3, up - 7, 3, 3, lit)
    room(a, x + 9, up - 7, 3, 3, false)
    a.hline(x + 2, up - 4, 12, C.gold2)
  }
  ladder(a, x + w - by(look, [5, 6, 7]), up + by(look, [2, 3, 3]), G - up - by(look, [2, 3, 3]))
  return finish(a)
}

function terraceRooms(look: Look): Art {
  const a = board()
  const w = by(look, [16, 24, 32])
  const h1 = by(look, [6, 9, 12])
  const h2 = by(look, [6, 9, 11])
  const w2 = Math.round(w * 0.55)
  const x = CX - (w >> 1) + 1
  const lit = isLit(look)
  cliff(a, x + w - w2, G - h1 - h2, w2, h2 + 2)
  cliff(a, x, G - h1, w, h1)
  const dw = by(look, [2, 3, 3])
  const dh = by(look, [3, 5, 6])
  room(a, x + w - dw - 3, G - dh, dw, dh, false)
  room(a, x + 3, G - dh + 1, dw, dh - 2, lit)
  const ux = x + w - w2 + 2
  room(a, ux, G - h1 - dh + 1, dw, dh - 1, false)
  if (sizeOf(look) > 0) room(a, ux + dw + 3, G - h1 - dh + 1, 2, 2, lit)
  for (let k = 0; k < Math.min(h1 - 1, w - w2 - 1); k++) a.hline(x + w - w2 - 1 - k, G - h1 + k, 1, C.tan5)
  a.hline(ux - 1, G - h1 - dh - 1, dw + 2, C.red3).hline(ux - 1, G - h1 - dh, dw + 2, C.tan5)
  if (sizeOf(look) > 0) a.set(ux + dw + 2, G - h1 - 1, C.red3).set(ux + dw + 3, G - h1 - 1, C.red2)
  return finish(a)
}

function tuskDoor(a: Art, look: Look, cx: number) {
  const dw = by(look, [2, 4, 4])
  const dh = by(look, [3, 5, 6])
  const dx = cx - (dw >> 1) + 1
  a.rect(dx, G - dh, dw, dh, C.gold0)
  a.vline(dx - 1, G - dh, dh, C.grey9).vline(dx + dw, G - dh, dh, C.tan5)
  a.set(dx, G - dh - 1, C.grey9).set(dx + dw - 1, G - dh - 1, C.tan5)
  if (sizeOf(look) > 0) a.set(dx + 1, G - dh - 2, C.grey9).set(dx + dw - 2, G - dh - 2, C.tan5)
}

function ribDome(look: Look): Art {
  const a = board()
  const w = by(look, [14, 22, 30])
  const h = by(look, [8, 12, 15])
  mound(a, CX, G, w, h, HIDE)
  const ribs = by(look, [
    [-0.6, 0.6],
    [-0.75, -0.4, 0.4, 0.75],
    [-0.8, -0.55, -0.3, 0.3, 0.55, 0.8],
  ])
  for (const f of ribs)
    for (let j = 0; j < h; j++) {
      const t = (h - j - 0.5) / h
      const x = Math.round(CX + 0.5 + f * (w / 2) * Math.sqrt(1 - t * t))
      a.set(x, G - h + j, f > 0.45 ? C.grey8 : C.grey9)
    }
  a.hline(CX - 1, G - h - 1, 4, C.grey9)
  tuskDoor(a, look, CX)
  if (sizeOf(look) > 0) a.stamp(SKULL, CX - 1, G - h - 4, L)
  return finish(a)
}

function tusk(a: Art, x0: number, x1: number, y0: number, y1: number, c: number) {
  const n = Math.abs(y1 - y0) * 2
  for (let k = 0; k <= n; k++) {
    const t = k / n
    const x = Math.round(x0 + (x1 - x0) * t * t)
    const y = Math.round(y0 + (y1 - y0) * t)
    a.set(x, y, c)
    if (t < 0.6) a.set(x + (x1 > x0 ? 1 : -1), y, c)
  }
}

function tuskHut(look: Look): Art {
  const a = board()
  const w = by(look, [14, 20, 26])
  const h = by(look, [6, 9, 11])
  const bh = by(look, [2, 3, 4])
  mound(a, CX, G, w, h, DARK_HIDE)
  fleck(a, DARK_HIDE[1], C.tan3, 9)
  for (let y = G - bh; y < G; y++)
    for (let i = -w; i <= w; i++) {
      if (!a.get(CX + i, y)) continue
      a.set(CX + i, y, (i + y * 2 + 60) % 3 === 0 ? C.grey7 : i > w * 0.3 ? C.grey8 : C.grey9)
    }
  const up = by(look, [2, 3, 4])
  const out = by(look, [3, 4, 5])
  tusk(a, CX - by(look, [2, 3, 4]), CX - (w >> 1) + 1, G - 1, G - h - up, C.grey9)
  tusk(a, CX + by(look, [3, 4, 5]), CX + (w >> 1), G - 1, G - h - up, C.tan5)
  a.set(CX - (w >> 1) + 1 - 1, G - h - up - 1, C.grey9).set(CX + (w >> 1) + 1, G - h - up - 1, C.tan5)
  if (out > 3)
    a.set(CX - (w >> 1) - 1, G - h - up - 2, C.grey9).set(CX + (w >> 1) + 2, G - h - up - 2, C.tan5)
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [3, 4, 5])
  a.rect(CX - (dw >> 1) + 1, G - dh, dw, dh, C.gold0)
  a.hline(CX - (dw >> 1), G - dh - 1, dw + 2, C.grey9)
  return finish(a)
}

function crown(a: Art, cx: number, cy: number, rx: number, ry: number) {
  ball(a, cx, cy, rx, ry, LEAVES)
  fleck(a, LEAVES[1], LEAVES[0], 7)
  fleck(a, LEAVES[2], LEAVES[3], 6, 2)
}

function trunkHouse(look: Look): Art {
  const a = board()
  const w = by(look, [10, 16, 22])
  const wh = by(look, [3, 5, 6])
  const ch = by(look, [4, 6, 8])
  const rise = by(look, [2, 4, 5])
  const rx = by(look, [5, 7, 10])
  const ry = by(look, [3, 5, 6])
  const top = G - wh - ch
  const x = CX - (w >> 1) + 2
  a.rect(CX, top - rise - 1, 2, rise + 3, C.tan1).vline(CX + 1, top - rise - 1, rise + 3, C.tan0)
  if (sizeOf(look) > 0) a.set(CX - 1, top - 2, C.tan1).set(CX + 2, top - 3, C.tan0)
  crown(a, CX, top - rise - ry, rx, ry)
  wall(a, x, G - wh, w - 2, wh, WALL.wood)
  if (sizeOf(look) > 0) for (let i = 2; i < w - 3; i += 3) a.vline(x + i, G - wh + 1, wh - 1, C.tan2)
  cone(a, CX, top, w + 2, ch, earlyRoof(look))
  a.vline(CX, top, 2, C.tan1).vline(CX + 1, top, 2, C.tan0)
  const dw = by(look, [2, 2, 4])
  const dh = Math.min(wh, 5)
  a.rect(CX - (dw >> 1) + 1, G - dh, dw, dh, C.gold0)
  a.hline(CX - (dw >> 1), G - dh - 1, dw + 2, C.green3)
  a.set(x - 1, G - 1, C.tan1).set(x + w - 2, G - 1, C.tan0)
  if (sizeOf(look) > 0)
    a.set(x - 2, G - 1, C.tan1)
      .set(x, G - 2, C.tan1)
      .set(x + w - 3, G - 2, C.tan0)
  return finish(a)
}

function canopyHouse(look: Look): Art {
  const a = board()
  const wh = by(look, [4, 6, 8])
  const cw = by(look, [20, 28, 36])
  const chh = by(look, [7, 10, 12])
  const tw = by(look, [2, 3, 4])
  const tx = CX - by(look, [6, 9, 12])
  const hw = by(look, [9, 13, 18])
  const yb = G - wh + 1
  const lit = isLit(look)
  a.rect(tx, yb - 2, tw, G - yb + 2, C.tan1)
  a.vline(tx, yb - 2, G - yb + 2, C.tan2).vline(tx + tw - 1, yb - 2, G - yb + 2, C.tan0)
  a.set(tx - 1, G - 1, C.tan1)
    .set(tx - 2, G - 1, C.tan1)
    .set(tx - 1, G - 2, C.tan2)
  wall(a, tx + tw, G - wh, hw, wh, WALL.daub)
  a.rect(tx + tw + 2, G - Math.min(wh - 1, 5), 2, Math.min(wh - 1, 5), C.gold0)
  if (sizeOf(look) > 0) {
    const wx = tx + tw + hw - 4
    a.rect(wx, G - wh + 2, 2, 2, lit ? C.gold5 : C.gold0).hline(wx, G - wh + 1, 2, C.tan2)
  }
  mound(a, CX, yb, cw, chh, LEAVES)
  fleck(a, LEAVES[1], LEAVES[0], 7)
  fleck(a, LEAVES[2], LEAVES[3], 6, 2)
  fleck(a, LEAVES[1], C.red4, 23, 5)
  const edge = CX + (cw >> 1)
  a.vline(edge - 1, yb, by(look, [2, 3, 4]), C.green2).vline(edge - 4, yb, by(look, [1, 2, 2]), C.green1)
  a.vline(CX - (cw >> 1) + 2, yb, by(look, [1, 2, 3]), C.green2)
  return finish(a)
}

function water(a: Art, look: Look) {
  const w = by(look, [18, 26, 34])
  const h = by(look, [2, 2, 3])
  const x = CX - (w >> 1) + 1
  a.rect(x, G - h, w, h, C.blue3).hline(x, G - 1, w, C.blue2)
  for (let i = 0; i < w; i++) if (i % 5 < 2) a.set(x + i, G - h, C.blue4)
  a.set(x, G - h, 0).set(x + w - 1, G - h, 0)
  return h
}

function deck(a: Art, look: Look, xl: number, xr: number, py: number) {
  a.hline(xl, py, xr - xl + 1, C.gold3).hline(xl, py + 1, xr - xl + 1, C.gold1)
  for (let x = xl + 1; x <= xr; x += by(look, [3, 4, 4])) a.vline(x, py + 2, G - py - 3, C.tan1)
  a.vline(xr - 1, py + 2, G - py - 3, C.tan1)
}

function gableStilt(look: Look): Art {
  const a = board()
  const wr = water(a, look)
  const half = by(look, [4, 6, 8])
  const wh = by(look, [2, 3, 4])
  const legs = by(look, [4, 5, 6])
  const thick = sizeOf(look) === 0 ? 2 : 3
  const inset = sizeOf(look) === 0 ? 1 : 2
  const hx = CX - by(look, [2, 3, 4])
  const py = G - wr - legs
  const top = py - wh - (half + thick - 1)
  const xl = hx - half + inset
  const xr = hx + half + by(look, [4, 6, 8])
  deck(a, look, xl, xr, py)
  const wy = gable(a, hx, top, half, earlyRoof(look), REED_WALL, thick, false, inset)
  wall(a, hx - half + 1 + inset, wy, (half - inset) * 2, wh, REED_WALL, false)
  for (let i = hx - half + 2 + inset; i < hx + half - inset; i += 2) a.vline(i, wy, wh, C.tan3)
  a.rect(hx, py - Math.min(wh + 1, 5), 2, Math.min(wh + 1, 5), isLit(look) ? C.gold3 : C.gold0)
  a.vline(xr, py - by(look, [2, 3, 4]), by(look, [2, 3, 4]), C.gold1)
  if (sizeOf(look) > 0) {
    a.hline(hx + half, py - 3, xr - hx - half, C.tan2)
    a.set(hx + half + 2, py - 2, C.blue5).set(hx + half + 4, py - 2, C.blue5)
    const cx = xr - 4
    a.hline(cx, G - wr - 1, 5, C.tan1).set(cx - 1, G - wr - 2, C.tan1)
    a.set(cx + 5, G - wr - 2, C.tan1).hline(cx, G - wr - 2, 5, C.tan2)
  }
  return finish(a)
}

function roundStilt(look: Look): Art {
  const a = board()
  const wr = water(a, look)
  const w = by(look, [8, 12, 16])
  const wh = by(look, [2, 3, 4])
  const ch = by(look, [5, 7, 9])
  const legs = by(look, [5, 7, 8])
  const hx = CX + by(look, [2, 3, 4])
  const py = G - wr - legs
  const xl = hx - (w >> 1) - by(look, [4, 6, 8])
  const xr = hx + (w >> 1) + 1
  deck(a, look, xl, xr, py)
  wall(a, hx - (w >> 1) + 2, py - wh, w - 2, wh, REED_WALL)
  for (let i = hx - (w >> 1) + 3; i < hx + (w >> 1) - 1; i += 2) a.vline(i, py - wh + 1, wh - 1, C.tan3)
  cone(a, hx, py - wh - ch, w + 2, ch, earlyRoof(look))
  a.rect(hx, py - Math.min(wh, 4), 2, Math.min(wh, 4), isLit(look) ? C.gold3 : C.gold0)
  const lx = xl + 1
  a.vline(lx, py + 2, G - py - 3, C.gold3).vline(lx + 2, py + 2, G - py - 3, C.gold3)
  for (let y = py + 3; y < G - wr; y += 2) a.set(lx + 1, y, C.gold4)
  a.vline(xl, py - by(look, [3, 4, 5]), by(look, [3, 4, 5]), C.gold1)
  if (sizeOf(look) > 0) {
    line(a, xl, py - by(look, [3, 4, 5]), hx - (w >> 1), py - wh - 1, C.tan2)
    a.set(xl + 2, py - by(look, [2, 3, 4]), C.blue5).set(xl + 2, py - by(look, [1, 2, 3]), C.blue4)
  }
  return finish(a)
}

function beehive(a: Art, look: Look, cx: number) {
  const w = by(look, [10, 14, 18])
  const h = by(look, [5, 7, 10])
  mound(a, cx, G, w, h, WALL.darkStone)
  for (let y = G - h + 1; y < G; y++)
    for (let i = -w; i <= w; i++) {
      const c = a.get(cx + i, y)
      if (c === WALL.darkStone[1] && (y - G) % 2 === 0 && (i + 40) % 3 !== 0)
        a.set(cx + i, y, WALL.darkStone[0])
    }
  const cap = earlyRoof(look)
  for (let y = G - h; y < G - h + by(look, [1, 2, 2]); y++)
    for (let i = -w; i <= w; i++) if (a.get(cx + i, y)) a.set(cx + i, y, i > 1 ? cap[2] : cap[1])
  const dw = by(look, [2, 2, 4])
  const dh = by(look, [2, 4, 5])
  a.rect(cx - (dw >> 1) + 1, G - dh, dw, dh, C.gold0)
  a.hline(cx - (dw >> 1), G - dh - 1, dw + 2, C.grey9)
}

function standing(a: Art, x: number, w: number, h: number) {
  a.rect(x, G - h, w, h, C.grey7)
  a.vline(x, G - h + 1, h - 1, C.grey8).vline(x + w - 1, G - h, h, C.grey5)
  a.set(x, G - h, 0)
  if (w > 3) a.set(x + w - 1, G - h, 0).set(x + w - 1, G - h + 1, 0)
  a.set(x + 1, G - Math.round(h * 0.4), C.gold4).set(x + 1, G - Math.round(h * 0.4) + 1, C.green3)
  a.set(x - 1, G - 1, C.grey6).set(x + w, G - 1, C.grey5)
}

function hutAndMenhir(look: Look): Art {
  const a = board()
  beehive(a, look, CX - by(look, [3, 5, 6]))
  const w = by(look, [3, 4, 5])
  const h = by(look, [13, 19, 24])
  const x = CX + by(look, [5, 8, 10])
  standing(a, x, w, h)
  if (sizeOf(look) > 0) {
    const y = G - Math.round(h * 0.7)
    a.hline(x + 1, y, 2, C.grey5)
      .set(x + 1, y + 1, C.grey5)
      .hline(x + 1, y + 2, 2, C.grey5)
  }
  return finish(a)
}

function hutAndTrilithon(look: Look): Art {
  const a = board()
  beehive(a, look, CX + by(look, [4, 6, 8]))
  const w = by(look, [2, 2, 3])
  const gap = by(look, [3, 4, 5])
  const h = by(look, [9, 13, 17])
  const x = CX - by(look, [9, 13, 17])
  standing(a, x, w, h)
  standing(a, x + w + gap, w, h - 1)
  const lw = w * 2 + gap + 2
  a.rect(x - 1, G - h - 2, lw, 2, C.grey8).hline(x - 1, G - h - 1, lw, C.grey6)
  a.vline(x + lw - 2, G - h - 2, 2, C.grey5)
  return finish(a)
}

function smokeRing(a: Art, x: number, y: number) {
  a.hline(x + 1, y, 2, C.grey8)
    .set(x, y + 1, C.grey8)
    .set(x + 3, y + 1, C.grey7)
    .hline(x + 1, y + 2, 2, C.grey7)
}

function yurt(look: Look): Art {
  const a = board()
  const w = by(look, [12, 20, 28])
  const wh = by(look, [3, 5, 6])
  const rh = by(look, [3, 5, 6])
  const x = CX - (w >> 1) + 1
  const top = G - wh - rh
  a.rect(x, G - wh, w, wh, C.tan5)
  a.vline(x, G - wh, wh, C.grey9).rect(x + w - 2, G - wh, 2, wh, C.tan4)
  a.hline(x, G - 1, w, C.tan3)
  cone(a, CX, top, w + 2, rh, FELT, 4, false)
  for (let i = -1; i <= w; i++) a.set(x + i, G - wh - 1, C.tan3)
  for (let i = 0; i < w; i++) a.set(x + i, G - wh + 1, i % 2 ? C.red3 : C.gold4)
  if (sizeOf(look) > 0) for (let i = 0; i < w; i++) a.set(x + i, G - 3, i % 3 ? C.tan4 : C.tan2)
  a.hline(CX - 1, top - 1, 4, C.tan1).hline(CX, top - 1, 2, isLit(look) ? C.red5 : C.gold0)
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [3, 4, 5])
  const dx = CX - (dw >> 1) + 1
  a.rect(dx, G - dh, dw, dh, C.red3).vline(dx + dw - 1, G - dh, dh, C.red2)
  a.hline(dx - 1, G - dh - 1, dw + 2, C.gold4)
  smokeRing(a, CX + 1, top - 6)
  if (sizeOf(look) > 0) smokeRing(a, CX - 2, top - 10)
  return finish(a)
}

function feltCone(look: Look): Art {
  const a = board()
  const w = by(look, [10, 16, 22])
  const h = by(look, [9, 13, 17])
  const cx = CX - by(look, [1, 2, 2])
  const top = G - h
  cone(a, cx, top, w, h, FELT, 4, false)
  const band = top + Math.round(h * 0.4)
  for (let i = -w; i <= w; i++) {
    if (a.get(cx + i, band)) a.set(cx + i, band, (i + 40) % 2 ? C.red3 : C.gold4)
    if (a.get(cx + i, G - 2)) a.set(cx + i, G - 2, C.tan3)
  }
  a.hline(cx - 1, top - 1, 4, C.tan1).hline(cx, top - 1, 2, isLit(look) ? C.red5 : C.gold0)
  const dh = by(look, [3, 5, 6])
  a.rect(cx, G - dh, 2, dh, C.gold0).vline(cx, G - dh, dh, C.red3)
  if (sizeOf(look) === 2) a.vline(cx - 1, G - dh + 1, dh - 1, C.red2)
  a.hline(cx - 1, G - dh - 1, 4, C.gold4)
  const px = cx + (w >> 1) + by(look, [2, 3, 4])
  const ph = by(look, [10, 14, 18])
  a.vline(px, G - ph, ph, C.gold1)
  a.set(px, G - ph - 1, C.gold4)
  a.vline(px + 1, G - ph, by(look, [3, 4, 5]), C.grey2).vline(
    px + 2,
    G - ph + 1,
    by(look, [3, 4, 5]),
    C.grey3,
  )
  a.set(px - 1, G - ph + 1, C.red3)
  smokeRing(a, cx - 3, top - 6)
  return finish(a)
}

function boneCross(a: Art, x: number, y: number, n: number) {
  line(a, x, y, x + n, y + n, C.grey9)
  line(a, x + n, y, x, y + n, C.grey8)
}

function slumpedHut(look: Look): Art {
  const a = board()
  const w = by(look, [10, 16, 22])
  const wh = by(look, [2, 3, 4])
  const ch = by(look, [6, 9, 12])
  const top = G - wh - ch
  const x = CX - (w >> 1) + 2
  wall(a, x, G - wh, w - 2, wh, HIDE, false)
  cone(a, CX - 1, top, w + 2, ch, DEAD)
  for (let y = top; y < top + by(look, [2, 3, 4]); y++)
    for (let i = -w; i <= w; i++)
      if (a.get(CX + i, y) && (i < 1 || y === top)) a.set(CX + i, y, i < -1 ? C.grey9 : C.grey8)
  const hx = CX + by(look, [1, 2, 3])
  const hy = top + Math.round(ch * 0.5)
  const n = by(look, [1, 3, 4])
  boneCross(a, hx, hy, n)
  if (sizeOf(look) > 0) {
    const kx = CX - by(look, [0, 5, 8])
    a.rect(kx, hy + 2, 2, 2, C.gold0)
    line(a, kx - 1, hy + 1, kx + 2, hy + 4, C.grey9)
  }
  for (let i = 1; i < w - 2; i += 3) a.set(x + i, G - wh, C.blue5)
  const dw = by(look, [2, 2, 4])
  const dx = CX - (dw >> 1)
  a.rect(dx, G - wh, dw, wh, C.blue0)
  a.vline(dx - 1, G - wh - 1, wh + 1, C.grey9).vline(dx + dw, G - wh - 1, wh + 1, C.grey8)
  coldHearth(a, x + w, G)
  return finish(a)
}

function boneDome(look: Look): Art {
  const a = board()
  const w = by(look, [14, 20, 26])
  const h = by(look, [6, 9, 11])
  const cx = CX - by(look, [1, 2, 3])
  mound(a, cx, G, w, h, COLD)
  for (let y = G - h; y < G - h + by(look, [2, 3, 4]); y++)
    for (let i = -w; i <= w; i++) {
      if (!a.get(cx + i, y)) continue
      if (y === G - h + by(look, [2, 3, 4]) - 1 && (i + 40) % 3 === 0) continue
      a.set(cx + i, y, i > 2 ? C.grey8 : C.grey9)
    }
  const n = by(look, [1, 2, 2])
  boneCross(a, cx - (w >> 2) - 1, G - Math.round(h * 0.5), n)
  boneCross(a, cx + (w >> 2) - 1, G - Math.round(h * 0.45) - 1, n)
  const dw = by(look, [2, 3, 4])
  const dh = by(look, [2, 3, 4])
  a.rect(cx - (dw >> 1) + 1, G - dh, dw, dh, C.blue0)
  a.hline(cx - (dw >> 1), G - dh - 1, dw + 2, C.grey9)
  const bx = cx + (w >> 1) + 1
  const bw = by(look, [3, 5, 7])
  a.hline(bx, G - 1, bw, C.grey8).hline(bx + 1, G - 2, bw - 2, C.grey9)
  a.set(bx + 1, G - 1, C.grey9).set(bx + bw - 2, G - 1, C.grey6)
  if (sizeOf(look) > 0) {
    line(a, bx, G - 4, bx + bw - 1, G - 2, C.grey9)
    a.set(bx + bw - 1, G - 4, C.grey8).set(bx + bw - 2, G - 3, C.grey8)
  }
  return finish(a)
}

function skullPole(a: Art, look: Look, x: number, h: number) {
  a.vline(x, G - h, h, C.gold1)
  if (sizeOf(look) > 0) a.stamp(SKULL, x - 1, G - h - 3, L)
  else a.hline(x, G - h - 2, 2, C.grey9).set(x, G - h - 1, C.grey9)
}

function stakeFence(a: Art, look: Look, from: number, to: number, gapFrom: number, gapTo: number) {
  const sh = by(look, [2, 3, 4])
  for (let x = from; x <= to; x += 2) {
    if (x >= gapFrom && x <= gapTo) continue
    const h = sh + (((x - from) >> 1) % 2)
    a.vline(x, G - h, h, C.tan1).set(x, G - h, C.tan3)
  }
}

function stakedHut(look: Look): Art {
  const a = board()
  const w = by(look, [8, 14, 20])
  const wh = by(look, [3, 4, 5])
  const ch = by(look, [6, 9, 12])
  const top = G - wh - ch
  const roof = earlyRoof(look)
  wall(a, CX - (w >> 1) + 2, G - wh, w - 2, wh, DARK_WOOD)
  cone(a, CX, top, w + 2, ch, roof)
  const band = top + Math.round(ch * 0.55)
  for (let i = -w; i <= w; i++) if (a.get(CX + i, band)) a.set(CX + i, band, i > 1 ? C.red2 : C.red3)
  const dw = by(look, [2, 2, 4])
  const dx = CX - (dw >> 1) + 1
  a.rect(dx, G - Math.min(wh, 5), dw, Math.min(wh, 5), C.gold0)
  const from = CX - (w >> 1) - by(look, [2, 3, 4])
  const to = CX + (w >> 1) + by(look, [3, 4, 5])
  stakeFence(a, look, from, to, dx - 1, dx + dw)
  skullPole(a, look, from, by(look, [7, 10, 13]))
  skullPole(a, look, to, by(look, [6, 9, 11]))
  return finish(a)
}

function trophyHall(look: Look): Art {
  const a = board()
  const half = by(look, [5, 7, 10])
  const wh = by(look, [2, 4, 5])
  const thick = sizeOf(look) === 0 ? 2 : 3
  const inset = sizeOf(look) === 0 ? 1 : 2
  const top = G - wh - (half + thick - 1)
  const wy = gable(a, CX, top, half, earlyRoof(look), DARK_WOOD, thick, false, inset)
  wall(a, CX - half + 1 + inset, wy, (half - inset) * 2, wh, DARK_WOOD, false)
  const dh = Math.min(wh + 1, 5)
  a.rect(CX, G - dh, 2, dh, C.gold0)
  if (sizeOf(look) > 0) a.stamp(rows('horned', 'h...h', '.hhh.', '.khk.', '..h..'), CX - 2, G - dh - 5, L)
  else a.stamp(rows('horned', 'h..h', '.hh.'), CX - 1, G - dh - 3, L)
  a.hline(CX - half + 1 + inset, wy, (half - inset) * 2, C.red3)
  const sh = by(look, [3, 4, 6])
  for (const side of [-1, 1]) {
    const x0 = CX + (side < 0 ? -half - by(look, [2, 2, 3]) : half + by(look, [0, 0, 1]))
    line(a, x0, G - 1, x0 + 3, G - sh, C.tan2)
    line(a, x0 + 3, G - 1, x0, G - sh, C.tan1)
  }
  const px = CX + half + by(look, [4, 5, 6])
  const ph = by(look, [10, 14, 18])
  a.vline(px, G - ph, ph, C.gold1)
  a.rect(px - 3, G - ph, 3, 2, C.red3).set(px - 3, G - ph + 1, 0)
  a.set(px - 2, G - ph + 2, C.red2)
  if (topOf(a, px) > G - ph) a.set(px, G - ph, C.gold1)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  sandstone_carvers: (look) => pick(look, [mesaRooms, terraceRooms]),
  mammoth_bone_camp: (look) => pick(look, [ribDome, tuskHut]),
  grove_keepers: (look) => pick(look, [trunkHouse, canopyHouse]),
  lake_stilt_folk: (look) => pick(look, [gableStilt, roundStilt]),
  menhir_raisers: (look) => pick(look, [hutAndMenhir, hutAndTrilithon]),
  first_riders: (look) => pick(look, [yurt, feltCone]),
  bone_winter: (look) => pick(look, [slumpedHut, boneDome]),
  skull_takers: (look) => pick(look, [stakedHut, trophyHall]),
}
