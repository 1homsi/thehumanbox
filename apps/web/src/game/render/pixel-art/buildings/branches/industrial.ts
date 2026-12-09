import { Art, C, WALL, finish, gable, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
import { cone, dome } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

interface Site {
  a: Art
  w: number
  x: number
  g: number
  cx: number
  st: number
  lit: boolean
  flip: boolean
  big: boolean
  huge: boolean
}

function site(look: Look): Site {
  const w = Math.max(10, look.fw * 8 - 2)
  const a = new Art(w + 22, look.fh * 8 + 44)
  const x = 11
  const st = look.kind === 'Apartment' ? 4 : look.fh >= 4 ? 3 : look.fh >= 3 ? 2 : 1
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st,
    lit: isLit(look),
    flip: side(look) === 0,
    big: look.fw >= 3,
    huge: look.fw >= 5,
  }
}

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

const ADOBE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const TANK: Ramp = [C.tan3, C.tan2, C.tan1, C.tan0]
const TAR: Ramp = [C.grey3, C.grey2, C.grey2, C.grey1]
const TAR_ROOF: Ramp = [C.grey9, C.grey3, C.grey2, C.grey1]
const SAW_ROOF: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const SLATE: Ramp = [C.blue3, C.blue2, C.blue1, C.blue0]
const SOOT: Ramp = [C.grey3, C.grey2, C.grey2, C.grey1]
const SOOT_ROOF: Ramp = [C.grey2, C.grey1, C.grey0, C.grey0]
const SMOKE: Ramp = [C.grey6, C.grey5, C.grey4, C.grey4]
const WARD: Ramp = [C.grey7, C.grey6, C.grey5, C.grey4]
const SPOIL: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const TURF: Ramp = [C.green3, C.green2, C.tan1, C.tan0]

function rails(a: Art, x: number, g: number, w: number) {
  for (let i = 0; i < w; i++) a.set(x + i, g - 1, i % 3 === 0 ? C.tan0 : C.grey6)
}

function waterTower(a: Art, x: number, g: number, h: number) {
  const ty = g - h
  a.vline(x, ty + 5, h - 5, C.tan1).vline(x + 5, ty + 5, h - 5, C.tan0)
  for (let j = ty + 9; j < g - 2; j += 6) a.hline(x + 1, j, 4, C.tan1)
  a.rect(x, ty, 6, 5, TANK[1])
    .vline(x, ty, 5, TANK[0])
    .vline(x + 5, ty, 5, TANK[3])
  a.hline(x, ty + 1, 6, C.grey4).hline(x, ty + 3, 6, C.grey4)
  cone(a, x + 2, ty - 2, 7, 2, ADOBE, 2, false)
  a.hline(x + 6, ty + 4, 2, C.grey4).vline(x + 7, ty + 5, 2, C.grey4)
}

function depot(a: Art, x: number, g: number, w: number, st: number, lit: boolean, front: boolean) {
  const h = st * 6 + 2
  wall(a, x, g - h, w, h, ADOBE, false)
  a.hline(x - 1, g - h - 1, w + 2, ADOBE[0])
  if (front) {
    const fw = Math.max(6, w >> 1)
    const fx = x + ((w - fw) >> 1)
    a.rect(fx, g - h - 4, fw, 4, ADOBE[0])
      .hline(fx + 2, g - h - 5, fw - 4, ADOBE[0])
      .vline(fx + fw - 1, g - h - 4, 4, ADOBE[2])
    a.rect(fx + 1, g - h - 3, fw - 2, 2, C.grey9).dots(fx + 2, g - h - 3, fw - 4, 2, C.grey3)
  }
  for (let i = 1; i < w; i += 3) a.set(x + i, g - h + 1, C.tan0)
  for (let f = 1; f < st; f++) for (let i = 2; i < w - 3; i += 5) pane(a, x + i, g - 7 - f * 6 + 2, 2, 3, lit)
  for (let i = 2; i < w - 3; i += 5) pane(a, x + i, g - 5, 2, 3, lit)
  a.hline(x - 1, g - 8, w + 2, C.grey7).hline(x - 1, g - 7, w + 2, C.grey5)
  for (let i = 0; i <= w; i += 6) a.vline(x + Math.min(i, w - 1), g - 6, 5, C.tan1)
}

function depotTower(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const dw = w - 6
  const dx = flip ? x + 6 : x
  depot(a, dx, g, dw, st, lit, false)
  waterTower(a, flip ? x - 2 : x + w - 4, g, st * 6 + 12)
  rails(a, x - 2, g, w + 4)
  return finish(a)
}

function roofTank(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  depot(a, x, g, w, st, lit, true)
  const h = st * 6 + 2
  const tx = flip ? x + 1 : x + w - 7
  waterTower(a, tx, g - h - 1, 9)
  const px = flip ? x + w + 1 : x - 2
  a.vline(px, g - h - 6, h + 6, C.grey4)
    .hline(flip ? px - 3 : px, g - h - 6, 4, C.red4)
    .set(px, g - h - 7, C.grey6)
  rails(a, x - 2, g, w + 4)
  return finish(a)
}

function jawbone(a: Art, cx: number, g: number, h: number, half: number) {
  for (let j = 0; j < h; j++) {
    const t = j / Math.max(1, h - 1)
    const off = Math.round(half * (1 - t * t))
    a.set(cx - off, g - 1 - j, C.grey9).set(cx - off - 1, g - 1 - j, C.grey8)
    a.set(cx + 1 + off, g - 1 - j, C.tan5).set(cx + 2 + off, g - 1 - j, C.tan4)
  }
}

function tryWorks(a: Art, x: number, g: number, w: number, lit: boolean) {
  a.rect(x, g - 5, w, 5, C.red2)
    .hline(x, g - 5, w, C.red3)
    .vline(x + w - 1, g - 5, 5, C.red1)
  for (let i = 1; i < w - 2; i += 4) {
    a.rect(i + x, g - 3, 2, 2, C.gold0)
      .set(i + x, g - 2, lit ? C.gold5 : C.red4)
      .set(i + x + 1, g - 2, C.gold4)
    a.hline(x + i - 1, g - 7, 4, C.grey5).hline(x + i, g - 6, 2, C.grey3)
  }
  a.rect(x + w - 2, g - 11, 2, 6, C.red3).hline(x + w - 2, g - 11, 2, C.grey4)
  a.set(x + w - 2, g - 13, C.grey6)
    .set(x + w - 1, g - 14, C.grey7)
    .set(x + w - 3, g - 15, C.grey7)
}

function boards(a: Art, x: number, y: number, w: number, h: number) {
  for (let i = x + 1; i < x + w - 1; i += 2) a.vline(i, y + 1, h - 2, C.grey1)
}

function tarShed(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const sw = Math.max(10, w - 8) & ~1
  const sx = flip ? x + w - sw : x
  const scx = sx + (sw >> 1) - 1
  const wh = st * 6 + 1
  const half = (sw >> 1) + 1
  const top = g - wh - half - 2
  const wy = gable(a, scx, top, half, roofOf(look, TAR_ROOF), TAR, 3, false, 1)
  wall(a, sx, wy, sw, g - wy, TAR, false)
  boards(a, sx, wy, sw, g - wy)
  a.rect(scx - 1, g - 6, 4, 6, C.gold0).vline(scx + 1, g - 6, 6, C.grey3)
  for (let f = 1; f < st; f++) pane(a, scx, g - 6 - f * 6 + 1, 2, 2, lit)
  a.set(scx, wy - 3, lit ? C.gold4 : C.grey5)
  const jh = Math.min(wh + 6, 18)
  jawbone(a, flip ? x + 1 : x + w - 3, g, jh, 3)
  return finish(a)
}

function tryStation(look: Look): Art {
  const { a, w, x, g, st, lit, flip, huge } = site(look)
  const tw = 9
  const sw = w - tw
  const sx = flip ? x + tw : x
  const wh = st * 6 + 1
  wall(a, sx, g - wh, sw, wh, TAR, false)
  boards(a, sx, g - wh, sw, wh)
  for (let i = 3; i < sw - 3; i += 6) a.rect(sx + i, g - 5, 3, 5, C.gold0)
  for (let f = 1; f < st; f++) for (let i = 3; i < sw - 3; i += 6) pane(a, sx + i, g - 5 - f * 6, 2, 2, lit)
  slabRoof(a, sx - 1, g - wh - 4, sw + 2, 4, roofOf(look, TAR_ROOF), 1)
  a.hline(sx, g - wh - 5, sw, C.grey9)
  tryWorks(a, flip ? x : x + w - tw + 1, g, tw - 1, lit)
  if (huge) jawbone(a, sx + (sw >> 1) - 1, g - wh - 4, 7, 2)
  return finish(a)
}

function logWall(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++) {
    a.hline(x, y + j, w, j % 2 ? C.tan2 : C.tan3)
    if (j % 2 === 0) a.set(x - 1, y + j, C.tan4).set(x + w, y + j, C.tan4)
  }
  a.vline(x + w - 1, y, h, C.tan1)
}

function sawtooth(
  a: Art,
  x: number,
  y: number,
  w: number,
  teeth: number,
  th: number,
  lit: boolean,
  roof: Ramp,
) {
  const tw = Math.floor(w / teeth)
  for (let i = 0; i < teeth; i++) {
    const tx = x + i * tw + ((w - tw * teeth) >> 1)
    for (let c = 0; c < tw; c++) {
      const h = Math.max(1, Math.round(((c + 1) * th) / tw))
      const last = c === tw - 1
      for (let j = 0; j < h; j++) {
        let col: number = j === h - 1 ? roof[0] : c < tw * 0.5 ? roof[1] : roof[2]
        if (last) col = j === h - 1 ? roof[0] : lit ? C.gold4 : C.blue3
        a.set(tx + c, y - 1 - j, col)
      }
    }
  }
}

function bunkSaw(look: Look): Art {
  const { a, w, x, g, st, lit } = site(look)
  const roof = roofOf(look, SAW_ROOF)
  const wh = st * 6 + 1
  logWall(a, x, g - wh, w, wh)
  a.hline(x - 1, g - wh - 1, w + 2, roof[3])
  sawtooth(a, x - 1, g - wh - 1, w + 2, Math.max(2, Math.round(w / 7)), 4, lit, roof)
  const dx = x + (w >> 1) - 1
  a.rect(dx, g - 6, 3, 6, C.tan0).set(dx + 2, g - 3, C.gold3)
  for (let f = 0; f < st; f++)
    for (let i = 2; i < w - 2; i += 6)
      if (f > 0 || Math.abs(x + i - dx) > 3) pane(a, x + i, g - 5 - f * 6, 2, 2, lit)
  a.vline(x + 2, g - wh - 9, 5, C.grey3).set(x + 2, g - wh - 10, C.grey5)
  return finish(a)
}

function logStack(a: Art, x: number, g: number, rows: number) {
  for (let r = 0; r < rows; r++)
    for (let i = 0; i < rows - r; i++) {
      const lx = x + i * 3 + r + (r >> 1)
      const ly = g - 3 - r * 3
      a.rect(lx, ly, 3, 3, C.tan4)
        .set(lx + 1, ly + 1, C.tan2)
        .set(lx + 2, ly + 2, C.tan3)
    }
}

function logCamp(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const roof = roofOf(look, SAW_ROOF)
  const bw = Math.max(10, w - 9)
  const bx = flip ? x + w - bw : x
  const wh = st * 6 + 2
  a.hline(bx - 2, g - 1, bw + 4, C.tan1)
  logWall(a, bx, g - wh - 1, bw, wh)
  sawtooth(a, bx - 1, g - wh - 1, bw + 2, 2, 7, lit, roof)
  a.rect(bx + 2, g - 7, 3, 6, C.tan0)
  for (let f = 0; f < st; f++) pane(a, bx + bw - 5, g - 6 - f * 6, 2, 2, lit)
  logStack(a, flip ? x - 1 : x + w - 9, g, 3)
  return finish(a)
}

function archWin(a: Art, x: number, y: number, lit: boolean) {
  pane(a, x, y + 1, 2, 3, lit)
  a.hline(x - 1, y, 4, C.red4)
}

function warehouse(
  a: Art,
  x: number,
  g: number,
  w: number,
  storeys: number,
  r: Ramp,
  doorCols: number[],
  lit: boolean,
  roof: Ramp,
) {
  const h = storeys * 6
  wall(a, x, g - h, w, h, r, false)
  for (let f = 0; f < storeys; f++) {
    const fy = g - h + f * 6
    for (const dc of doorCols)
      a.rect(dc - 1, fy + 1, 4, 5, C.grey5).rect(dc, fy + 2, 2, 4, f === storeys - 1 ? C.tan0 : C.tan1)
    for (let i = 2; i < w - 2; i += 4) {
      if (doorCols.some((dc) => x + i + 2 >= dc - 1 && x + i <= dc + 2)) continue
      archWin(a, x + i, fy + 1, lit)
    }
  }
  slabRoof(a, x - 1, g - h - 3, w + 2, 3, roof, 1)
  return g - h - 3
}

function lucam(a: Art, cx: number, top: number, drop: number) {
  a.rect(cx - 2, top - 5, 6, 6, C.tan1).vline(cx + 3, top - 5, 6, C.tan0)
  a.rect(cx - 1, top - 3, 4, 4, C.gold0)
  for (let d = 0; d < 4; d++)
    a.set(cx - d + 1, top - 6 - (3 - d), C.tan2).set(cx + d, top - 6 - (3 - d), C.tan0)
  a.hline(cx - 1, top - 6, 4, C.tan2).hline(cx, top - 7, 2, C.tan2)
  a.vline(cx + 1, top + 1, drop, C.grey5)
  a.rect(cx, top + 1 + drop, 3, 2, C.tan3).set(cx, top + 1 + drop, C.tan4)
}

function lucamWarehouse(look: Look): Art {
  const { a, w, x, g, st, lit, cx, huge } = site(look)
  const roof = roofOf(look, SLATE)
  const cols = huge ? [x + 8, x + w - 10] : [cx]
  const top = warehouse(a, x, g, w, st + 1, WALL.darkBrick, cols, lit, roof)
  for (const c of cols) lucam(a, c, top, 4)
  a.hline(x - 1, g - 1, w + 2, C.grey5)
  return finish(a)
}

function wallCrane(a: Art, px: number, y: number, dir: number) {
  a.vline(px, y, 8, C.grey3)
  a.hline(dir > 0 ? px : px - 5, y, 6, C.grey3)
  for (let d = 1; d < 5; d++) a.set(px + dir * d, y + 5 - d, C.grey4)
  a.vline(px + dir * 5, y + 1, 5, C.grey5).set(px + dir * 5, y + 6, C.grey7)
  a.rect(px + dir * 5 - 1, y + 7, 3, 2, C.tan4).set(px + dir * 5, y + 7, C.tan3)
}

function craneWarehouses(look: Look): Art {
  const { a, w, x, g, st, lit, flip, huge } = site(look)
  const roof = roofOf(look, SLATE)
  const n = huge ? 3 : 2
  const bw = Math.floor((w - (n - 1)) / n)
  for (let i = 0; i < n; i++) {
    const bx = x + i * (bw + 1)
    const tall = (i % 2 === 0) !== flip
    const storeys = st + (tall ? 2 : 1)
    const dc = bx + (bw >> 1) - 1
    warehouse(a, bx, g, bw, storeys, tall ? WALL.darkBrick : WALL.brick, [dc], lit, roof)
    wallCrane(a, dc + 3, g - storeys * 6 + 1, -1)
  }
  a.hline(x - 1, g - 1, w + 2, C.grey5)
  for (let i = x; i < x + w; i += 4) a.vline(i, g - 2, 1, C.tan1)
  return finish(a)
}

function headframe(a: Art, cx: number, g: number, h: number) {
  for (let j = 0; j < h; j++) {
    const off = Math.round((4 * (h - j)) / h)
    a.set(cx - off - 1, g - 1 - j, C.grey3).set(cx + 2 + off, g - 1 - j, C.grey2)
    if (j % 4 === 2) a.hline(cx - off, g - 1 - j, off * 2 + 2, C.grey4)
  }
  const wy = g - h - 2
  for (const [dx, dy] of [
    [-1, -3],
    [0, -3],
    [1, -3],
    [2, -3],
    [-2, -2],
    [3, -2],
    [-3, -1],
    [4, -1],
    [-3, 0],
    [4, 0],
    [-3, 1],
    [4, 1],
    [-2, 2],
    [3, 2],
    [-1, 3],
    [0, 3],
    [1, 3],
    [2, 3],
  ])
    a.set(cx + dx, wy + dy, C.grey5)
  a.hline(cx - 2, wy, 6, C.grey4)
    .vline(cx, wy - 2, 5, C.grey4)
    .vline(cx + 1, wy - 2, 5, C.grey4)
  a.set(cx, wy, C.grey7).set(cx + 1, wy, C.grey7)
}

function terrace(
  a: Art,
  x: number,
  g: number,
  w: number,
  k: number,
  storeys: number,
  roof: Ramp,
  lit: boolean,
  step: number,
  flip: boolean,
) {
  const cw = Math.floor(w / k)
  const left = x + ((w - cw * k) >> 1)
  for (let i = 0; i < k; i++) {
    const cx = left + i * cw
    const drop = step * (flip ? k - 1 - i : i)
    const h = storeys * 6 + 1 - drop
    wall(a, cx, g - h, cw, h, WALL.darkBrick, false)
    a.hline(cx, g - h + 1, cw, C.red1)
    a.rect(cx + 1, g - 5, 2, 5, C.tan0)
    pane(a, cx + cw - 4, g - 5, 2, 2, lit)
    if (storeys > 1) pane(a, cx + 2, g - h + 3, 2, 2, lit)
    slabRoof(a, cx - 1, g - h - 3, cw + 2, 3, roof, 0)
    a.rect(cx + cw - 2, g - h - 5, 2, 2, C.red2).set(cx + cw - 2, g - h - 6, C.grey2)
  }
}

function pitRow(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const roof = roofOf(look, SLATE)
  const hh = st * 6 + 14
  headframe(a, flip ? x + 4 : x + w - 6, g - 3, hh)
  terrace(a, x, g, w, Math.max(2, Math.round(w / 7)), st, roof, lit, 0, flip)
  return finish(a)
}

function pitSlope(look: Look): Art {
  const { a, w, x, g, st, lit, flip, big } = site(look)
  const roof = roofOf(look, SLATE)
  const sw = big ? 8 : 6
  const sx = flip ? x + w - sw : x
  cone(a, sx + (sw >> 1) - 1, g - (big ? 7 : 5), sw + 4, big ? 7 : 5, SPOIL, 2, false)
  const tw = w - sw
  const tx = flip ? x : x + sw
  headframe(a, flip ? tx + 5 : tx + tw - 7, g - 4, st * 6 + 8)
  terrace(a, tx, g, tw, Math.max(2, Math.round(tw / 6)), st + 1, roof, lit, 2, !flip)
  return finish(a)
}

function sodWall(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      let c: number = j % 2 ? C.tan1 : C.tan2
      if (j % 2 === 0 && (i + (j % 4 === 0 ? 0 : 3)) % 6 === 0) c = C.tan0
      if (j % 2 === 1 && i % 4 === 1) c = C.green2
      a.set(x + i, y + j, c)
    }
  a.vline(x + w - 1, y, h, C.tan0)
}

function windmill(a: Art, x: number, g: number, h: number) {
  for (let j = 0; j < h; j++) {
    const off = Math.round((2 * (h - j)) / h)
    a.set(x + 2 - off, g - 1 - j, C.tan1).set(x + 3 + off, g - 1 - j, C.tan0)
    if (j % 4 === 1) a.hline(x + 3 - off, g - 1 - j, off * 2, C.tan2)
  }
  const hx = x + 2
  const hy = g - h - 3
  for (let d = 1; d <= 3; d++) {
    for (const [dx, dy] of [
      [0, -1],
      [1, 0],
      [0, 1],
      [-1, 0],
      [1, -1],
      [1, 1],
      [-1, 1],
      [-1, -1],
    ])
      if (d < 3 || dx === 0 || dy === 0)
        a.set(hx + dx * d, hy + dy * d, (dx + dy + d) % 2 ? C.grey9 : C.grey7)
  }
  a.set(hx, hy, C.tan0)
  a.hline(hx + 1, hy, 5, C.tan1).rect(hx + 5, hy - 2, 2, 3, C.tan2)
}

function soddy(look: Look): Art {
  const { a, w, x, g, st, lit, flip } = site(look)
  const hw = w - 6
  const hx = flip ? x + 6 : x
  const wh = 4 + st * 2
  sodWall(a, hx, g - wh, hw, wh)
  a.hline(hx - 1, g - wh - 1, hw + 2, C.green2).hline(hx - 1, g - wh - 2, hw + 2, C.green3)
  for (let i = 0; i < hw + 2; i += 3) a.set(hx - 1 + i, g - wh - 3, C.green4)
  a.rect(hx + 2, g - 5, 3, 5, C.tan3).vline(hx + 4, g - 5, 5, C.tan2)
  for (let i = 7; i < hw - 3; i += 6)
    pane(a, hx + i, g - wh + 2, 2, 2, lit).hline(hx + i, g - wh + 1, 2, C.grey9)
  a.vline(hx + hw - 3, g - wh - 6, 4, C.grey4).hline(hx + hw - 4, g - wh - 7, 3, C.grey5)
  windmill(a, flip ? x - 1 : x + w - 5, g, wh + 10 + st * 2)
  return finish(a)
}

function dugout(look: Look): Art {
  const { a, w, x, g, st, lit, flip, big } = site(look)
  const r = big ? (w >= 30 ? 12 : 9) : 6
  const mx = flip ? x + w - r - 1 : x + r
  dome(a, mx, g - r, r, TURF)
  for (let i = -r + 2; i < r; i += 3) a.set(mx + i, g - r + (Math.abs(i) > r - 3 ? 3 : 1), C.green4)
  const fw = Math.max(6, r)
  const fx = mx - (fw >> 1) + 1
  const fh = Math.max(4, r - 3)
  sodWall(a, fx, g - fh, fw, fh)
  a.rect(fx + (fw >> 1) - 1, g - 5, 3, 5, C.tan3).vline(fx + (fw >> 1) + 1, g - 5, 5, C.tan2)
  if (fw >= 8) pane(a, fx + 1, g - fh + 1, 2, 2, lit)
  a.vline(mx + 3, g - r - 3, 4, C.grey4).hline(mx + 2, g - r - 4, 3, C.grey5)
  const wx = flip ? x : x + w - 5
  windmill(a, wx, g, 8 + st * 3)
  a.rect(flip ? wx + 5 : wx - 5, g - 2, 4, 2, C.tan1).hline(flip ? wx + 6 : wx - 4, g - 2, 2, C.blue4)
  return finish(a)
}

function pall(a: Art, x: number, y: number, w: number) {
  for (let i = 0; i < w; i++) {
    let end = y + 1
    while (end < a.h - 2 && !a.get(x + i, end)) end++
    if (end >= a.h - 2) continue
    for (let j = y + 1; j < end; j++) a.set(x + i, j, (i + j) % 4 === 0 ? SMOKE[1] : SMOKE[2])
  }
  for (let i = 1; i < w - 1; i += 4) dome(a, x + i, y - (i % 8 === 1 ? 4 : 3), i % 8 === 1 ? 3 : 2, SMOKE)
  a.rect(x, y - 1, w, 2, SMOKE[1]).hline(x, y, w, SMOKE[2])
}

function smogRow(look: Look): Art {
  const { a, w, x, g, st, lit } = site(look)
  const k = Math.max(2, Math.round(w / 8))
  const hw = Math.floor(w / k) & ~1
  const left = x + ((w - hw * k) >> 1)
  let high = g
  for (let i = 0; i < k; i++) {
    const hx = left + i * hw
    const storeys = st + 1 + ((i * 5 + look.variant) % 3 === 0 ? 1 : 0)
    const half = hw >> 1
    const top = g - storeys * 6 - half - 1
    const wy = gable(a, hx + half - 1, top, half, SOOT_ROOF, SOOT, 2, false, 0)
    wall(a, hx, wy, hw, g - wy, SOOT, false)
    a.vline(hx + hw - 1, wy, g - wy, C.grey1)
    for (let f = 0; f < storeys; f++) {
      const fy = wy + f * 6 + 2
      if (f === storeys - 1) a.rect(hx + 1, g - 5, 2, 5, C.gold0)
      else a.rect(hx + 2, fy, 2, 2, lit && (f + i) % 2 ? C.gold2 : C.grey4)
      a.rect(hx + hw - 3, fy, 1, 2, lit && f % 2 === 0 ? C.gold2 : C.grey4)
    }
    a.rect(hx + hw - 2, top - 1, 2, 4, C.grey2).set(hx + hw - 2, top - 1, C.grey4)
    high = Math.min(high, top)
  }
  pall(a, x, high - 1, w)
  return finish(a)
}

function smogBlock(look: Look): Art {
  const { a, w, x, g, st, lit, cx } = site(look)
  const h = (st + 1) * 6 + 1
  wall(a, x, g - h, w, h, SOOT, false)
  for (let f = 0; f < st + 1; f++) {
    const fy = g - h + 2 + f * 6
    for (let i = 2; i < w - 2; i += 4) {
      if (f === st && Math.abs(x + i - cx) < 4) continue
      a.rect(x + i, fy, 2, 3, lit && (i + f) % 3 === 0 ? C.gold2 : C.grey4).hline(x + i, fy + 3, 2, C.grey1)
    }
  }
  a.rect(cx - 2, g - 6, 6, 6, C.gold0).hline(cx - 1, g - 7, 4, C.gold0)
  a.hline(x - 1, g - h - 1, w + 2, C.grey1)
  for (let i = 1; i < w - 2; i += 5)
    a.rect(x + i, g - h - 4, 3, 3, C.grey2).dots(x + i, g - h - 5, 3, 2, C.grey3)
  pall(a, x, g - h - 6, w)
  return finish(a)
}

function barred(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 3, 3, lit ? C.gold2 : C.gold0)
    .vline(x + 1, y, 3, C.grey4)
    .hline(x, y + 3, 3, C.grey8)
}

function bellCote(a: Art, cx: number, y: number) {
  a.vline(cx - 1, y - 5, 5, C.grey6).vline(cx + 2, y - 5, 5, C.grey5)
  a.rect(cx, y - 3, 2, 2, C.gold3)
    .set(cx, y - 3, C.gold4)
    .vline(cx, y - 5, 2, C.grey3)
  a.hline(cx - 2, y - 6, 6, C.grey4)
    .hline(cx - 1, y - 7, 4, C.grey4)
    .hline(cx, y - 8, 2, C.grey5)
}

function spikeWall(a: Art, x: number, g: number, w: number, gate: number) {
  for (let i = 0; i < w; i++) {
    if (i >= gate && i < gate + 4) {
      if (i % 2 === 0) a.vline(x + i, g - 5, 5, C.grey3)
      continue
    }
    a.vline(x + i, g - 3, 3, C.grey5).set(x + i, g - 3, C.grey6)
    if (i % 2 === 0) a.set(x + i, g - 4, C.grey3)
  }
  a.hline(x + gate - 1, g - 6, 6, C.grey3)
}

function wardBlock(look: Look): Art {
  const { a, w, x, g, st, lit, cx, flip } = site(look)
  const h = (st + 1) * 6
  wall(a, x, g - h, w, h, WARD, false)
  for (let f = 0; f <= st; f++) for (let i = 2; i < w - 3; i += 5) barred(a, x + i, g - h + 1 + f * 6, lit)
  const rh = 4
  slabRoof(a, x - 1, g - h - rh, w + 2, rh, roofOf(look, SOOT_ROOF), 1)
  bellCote(a, cx, g - h - rh + 1)
  spikeWall(a, x - 2, g, w + 4, flip ? 3 : w - 4)
  return finish(a)
}

function wardTower(look: Look): Art {
  const { a, w, x, g, st, lit, cx } = site(look)
  const roof = roofOf(look, SOOT_ROOF)
  const wh = st * 6
  slabRoof(a, x - 1, g - wh - 3, w + 2, 3, roof, 0)
  wall(a, x, g - wh, w, wh, WARD, false)
  for (let f = 0; f < st; f++) for (let i = 1; i < w - 3; i += 5) barred(a, x + i, g - wh + 1 + f * 6, lit)
  const bw = Math.max(8, Math.round(w * 0.4) & ~1)
  const bx = cx - (bw >> 1) + 1
  const bh = (st + 1) * 6 + 2
  wall(a, bx, g - bh, bw, bh, WARD, false)
  a.vline(bx, g - bh, bh, C.grey8)
  for (let f = 0; f <= st; f++) barred(a, cx, g - bh + 3 + f * 6, lit)
  a.rect(cx, g - 5, 3, 5, C.grey3).vline(cx + 1, g - 5, 5, C.grey5)
  const tw = 6
  const tx = cx - 2
  wall(a, tx, g - bh - 7, tw, 7, WARD, false)
  a.rect(tx + 2, g - bh - 5, 2, 4, C.gold0)
    .set(tx + 2, g - bh - 3, C.gold3)
    .set(tx + 3, g - bh - 3, C.gold4)
  cone(a, cx, g - bh - 12, tw + 2, 5, roof, 1, false)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  rail_oasis: (look) => pick(look, [depotTower, roofTank])(look),
  whaling_stations: (look) => pick(look, [tarShed, tryStation])(look),
  timber_camps: (look) => pick(look, [bunkSaw, logCamp])(look),
  dockland: (look) => pick(look, [lucamWarehouse, craneWarehouses])(look),
  pit_villages: (look) => pick(look, [pitRow, pitSlope])(look),
  prairie_homesteads: (look) => pick(look, [soddy, dugout])(look),
  the_smog: (look) => pick(look, [smogRow, smogBlock])(look),
  workhouse_age: (look) => pick(look, [wardBlock, wardTower])(look),
}
