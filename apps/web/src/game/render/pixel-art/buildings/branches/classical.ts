import { Art, C, ROOF, WALL, finish, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { battlements, cone, dome, steps } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16] as const
const fitR = (max: number) => RADII.reduce((best, r) => (r <= max ? r : best), 2)

const CLAY: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const SNOWCAP: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const LEAVES: Ramp = [C.green4, C.green3, C.green2, C.green1]
const SEA_BLUE: Ramp = [C.blue4, C.blue3, C.blue2, C.blue1]
const TERRACE: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const DRAB: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const TRAVERTINE: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const PAVILION: Ramp = [C.red5, C.red4, C.red3, C.red2]
const PALLOR: Ramp = [C.grey7, C.grey6, C.tan2, C.tan1]

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, n * 8 + 36)
  const x = 8
  return { a, n, w, x, g: a.h - 2, cx: x + (w >> 1) - 1 }
}

function pediment(a: Art, x: number, y: number, w: number, r: Ramp) {
  const mid = x + (w >> 1)
  const hh = Math.max(2, Math.ceil(w / 4))
  for (let j = 0; j < hh; j++) {
    const half = Math.min(w >> 1, 1 + j * 2)
    a.hline(mid - half, y - hh + 1 + j, half * 2, j === hh - 1 ? r[3] : j === 0 ? r[0] : r[1])
    if (j > 0 && j < hh - 1) a.set(mid + half - 1, y - hh + 1 + j, r[2])
  }
  return y - hh
}

function columns(a: Art, x: number, g: number, w: number, h: number) {
  for (let i = 0; i < w; i += 2) a.vline(x + i, g - h, h, i % 4 ? C.grey8 : C.grey9)
  a.hline(x - 1, g - 1, w + 2, C.grey7)
}

function windTower(a: Art, x: number, g: number, tw: number, h: number) {
  wall(a, x, g - h, tw, h, WALL.sand, false)
  a.hline(x - 1, g - h - 1, tw + 2, C.tan2).hline(x, g - h - 2, tw, C.tan3)
  for (let i = tw > 2 ? 1 : 0; i < tw; i += 2) a.vline(x + i, g - h + 1, 3, C.gold0)
}

function niches(a: Art, x: number, y: number, w: number, lit: boolean) {
  for (let i = 1; i < w - 1; i += 3) a.set(x + i, y, lit ? C.gold5 : C.gold0).set(x + i, y + 1, C.tan2)
}

function archDoor(a: Art, cx: number, g: number, lit: boolean) {
  a.rect(cx, g - 3, 2, 3, lit ? C.gold3 : C.gold0).hline(cx, g - 4, 2, C.tan2)
}

function domedHall(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const h = 4 + n
  const r = fitR(Math.min(w >> 1, 2 + n * 2))
  const tw = n >= 3 ? 3 : 2
  wall(a, x, g - h, w, h, WALL.sand, false)
  a.hline(x, g - h, w, C.tan5)
  dome(a, cx, g - h - r, r, CLAY)
  a.hline(cx - r + 1, g - h - 1, r * 2, C.tan3)
  a.set(cx, g - h - r - 1, C.gold4).set(cx + 1, g - h - r - 1, C.gold3)
  niches(a, x, g - h + 2, w, lit)
  archDoor(a, cx, g, lit)
  windTower(a, flip ? x + w - tw : x, g, tw, h + 4 + n * 2)
  return finish(a)
}

function libraryRow(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const h = 5 + n
  const k = Math.max(1, n - 1)
  const r = n >= 4 ? 3 : 2
  const tw = 2
  wall(a, x, g - h, w, h, WALL.sand, false)
  for (let i = 0; i < k; i++) {
    const dx = x + Math.round(((i + 0.5) * w) / k) - 1
    dome(a, dx, g - h - r, r, CLAY)
  }
  a.hline(x, g - h, w, C.tan3)
  niches(a, x, g - h + 2, w, lit)
  niches(a, x + 1, g - h + 5, w - 1, lit)
  archDoor(a, cx, g, lit)
  windTower(a, flip ? x : x + w - tw, g, tw, h + 5 + n)
  if (n > 1) windTower(a, flip ? x + w - tw : x, g, tw, h + 3 + n)
  return finish(a)
}

function smoke(a: Art, x: number, y: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x + ((j >> 1) & 1), y - j, j % 2 ? C.grey7 : C.grey8)
}

function hypocaust(a: Art, x: number, g: number, w: number, lit: boolean) {
  a.hline(x, g - 1, w, C.grey4)
  for (let i = 1; i < w - 2; i += 3)
    a.set(x + i, g - 2, lit ? C.gold4 : C.red3).set(x + i + 1, g - 2, lit ? C.gold3 : C.red2)
}

function marchKeep(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const kw = Math.max(6, Math.round(w * 0.55) & ~1)
  const kh = 8 + n * 3
  const kx = flip ? x + w - kw : x
  const aw = w - kw
  if (aw >= 4) {
    const ah = 4 + n
    const rh = 2 + n
    const ax = flip ? x : x + kw
    wall(a, ax, g - ah, aw, ah, WALL.stone, false)
    slabRoof(a, ax - 1, g - ah - rh, aw + 2, rh, roofOf(look, ROOF.slate), 1)
    a.hline(ax, g - ah - rh, aw, C.grey9)
    hypocaust(a, ax, g, aw, lit)
    smoke(a, ax + (aw >> 1), g - ah - rh - 1, 3 + n)
  }
  wall(a, kx, g - kh, kw, kh, WALL.stone, false)
  battlements(a, kx, g - kh - 2, kw, SNOWCAP)
  a.hline(kx, g - kh, kw, C.grey9)
  for (let y = g - kh + 3; y < g - 5; y += 4) a.vline(kx + (kw >> 1) - 1, y, 2, lit ? C.gold5 : C.gold0)
  a.rect(kx + (kw >> 1) - 1, g - 4, 2, 4, C.gold0)
  hypocaust(a, kx, g, kw, lit)
  return finish(a)
}

function marchCamp(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const wh = 3 + n
  const rh = 2 + n
  const rw = Math.max(4, w - 6)
  const rx = x + ((w - rw) >> 1)
  slabRoof(a, rx, g - wh - rh, rw, rh, roofOf(look, ROOF.slate), 1)
  a.hline(rx + 1, g - wh - rh, rw - 2, C.grey9)
  smoke(a, rx + (rw >> 1), g - wh - rh - 1, 3 + n)
  wall(a, x, g - wh, w, wh, WALL.darkStone, false)
  battlements(a, x, g - wh - 2, w, SNOWCAP)
  if (n > 1)
    for (const tx of [x - 1, x + w - 3]) {
      wall(a, tx, g - wh - 3, 4, wh + 3, WALL.stone, false)
      battlements(a, tx, g - wh - 5, 4, SNOWCAP, 1)
      a.set(tx + 1, g - wh, lit ? C.gold5 : C.gold0)
    }
  a.rect(cx, g - 4, 2, 4, C.gold0).hline(cx - 1, g - 5, 4, C.grey8)
  hypocaust(a, x, g, w, lit)
  return finish(a)
}

function oak(a: Art, cx: number, y: number, r: number) {
  dome(a, cx, y, r, LEAVES)
  for (let j = 2; j < r; j += 2)
    for (let i = -r + 2; i < r - 1; i += 3) if (a.get(cx + i, y + j)) a.set(cx + i, y + j, C.green2)
  if (r >= 4) a.set(cx - 1, y + 2, C.tan2).set(cx + 2, y + 3, C.tan2)
}

function treeCourt(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const [band] = accent(look)
  const ch = 4 + n
  const r = fitR(Math.min(w >> 1, 2 + n * 2))
  a.rect(cx, g - ch - 4, 2, ch + 4, C.tan1)
  oak(a, cx, g - ch - 2 - r, r)
  columns(a, x, g, w, ch)
  a.hline(x - 1, g - ch - 1, w + 2, C.grey9).hline(x - 1, g - ch - 2, w + 2, C.green3)
  a.hline(x - 1, g - ch - 3, w + 2, band)
  if (n > 1)
    for (const ex of [x - 1, x + w - 5]) {
      wall(a, ex, g - ch - 3, 6, ch + 3, WALL.white, false)
      a.rect(ex + 2, g - 4, 2, 4, C.gold0)
      pediment(a, ex - 1, g - ch - 4, 8, roofOf(look, ROOF.tile))
    }
  return finish(a)
}

function grovePortico(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const hw = n > 1 ? Math.max(8, Math.round(w * 0.62) & ~1) : w
  const hx = flip ? x + w - hw : x
  const h = 5 + n
  if (n > 1) {
    const tx = flip ? x + 2 : x + w - 4
    const r = fitR(Math.min(2 + n, (w - hw) >> 1) + 1)
    a.rect(tx, g - h - 3, 2, h + 3, C.tan1)
    oak(a, tx, g - h - 2 - r, r)
  }
  wall(a, hx, g - h, hw, h, [C.tan1, C.tan0, C.tan0, C.gold0], false)
  a.rect(hx + (hw >> 1) - 1, g - h + 2, 2, h - 2, lit ? C.gold4 : C.gold0)
  columns(a, hx, g, hw, h)
  a.hline(hx - 1, g - h - 1, hw + 2, C.green3).hline(hx - 1, g - h - 2, hw + 2, C.grey9)
  const top = pediment(a, hx - 1, g - h - 3, hw + 2, roofOf(look, ROOF.tile))
  a.set(hx + (hw >> 1) - 1, top, C.green4).set(hx + (hw >> 1), top, C.green3)
  return finish(a)
}

function blueDoor(a: Art, x: number, g: number, lit: boolean) {
  a.rect(x, g - 3, 2, 3, C.blue2)
    .set(x, g - 3, C.blue3)
    .set(x + 1, g - 2, lit ? C.gold4 : C.blue1)
}

function cubeStack(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const k = n >= 3 ? 3 : n === 2 ? 2 : 1
  const cw = Math.floor(w / k)
  for (let i = 0; i < k; i++) {
    const step = flip ? k - 1 - i : i
    const h = 4 + n + step * (2 + (n >> 1))
    const px = x + i * cw
    const ww = i === k - 1 ? w - i * cw : cw + 1
    wall(a, px, g - h, ww, h, WALL.white, false)
    a.hline(px, g - h, ww, C.grey9).hline(px, g - h + 1, ww, C.grey8)
    a.hline(px, g - h - 1, ww, C.blue3)
    blueDoor(a, px + (ww >> 1) - 1, g, lit)
    if (h > 7) a.rect(px + 1, g - h + 3, 2, 2, lit ? C.gold5 : C.blue2).set(px + 1, g - h + 3, C.blue4)
    if (n >= 3 && step === k - 1) dome(a, px + (ww >> 1) - 1, g - h - 3, 2, SEA_BLUE)
  }
  return finish(a)
}

function blueVault(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const vw = n > 1 ? Math.round(w * 0.6) : w
  const vx = flip ? x + w - vw : x
  const h = 4 + n
  const r = fitR(Math.min(vw >> 1, 2 + n * 2))
  const vcx = vx + (vw >> 1) - 1
  dome(a, vcx, g - h - r, r, SEA_BLUE)
  a.set(vcx, g - h - r - 1, C.grey9).set(vcx + 1, g - h - r - 1, C.grey9)
  wall(a, vx, g - h, vw, h, WALL.white, false)
  a.hline(vx - 1, g - h, vw + 2, C.grey9)
  blueDoor(a, vcx, g, lit)
  if (vw > 8) {
    a.rect(vx + 1, g - h + 2, 2, 2, C.blue3)
    a.rect(vx + vw - 3, g - h + 2, 2, 2, C.blue3)
  }
  const sw = w - vw - 1
  for (let i = 0; i < sw; i++) {
    const col = flip ? vx - 2 - i : vx + vw + 1 + i
    const ht = Math.max(1, Math.round(((sw - i) * h) / sw))
    a.vline(col, g - ht, ht, C.grey8).set(col, g - ht, C.grey9)
    if (i % 2 === 0) a.set(col, g - ht + 1, C.blue3)
  }
  return finish(a)
}

function tripod(a: Art, x: number, y: number, lit: boolean) {
  a.set(x, y - 1, C.gold2)
    .set(x - 1, y, C.gold1)
    .set(x + 1, y, C.gold1)
  a.set(x, y - 2, lit ? C.gold5 : C.red4)
  smoke(a, x, y - 3, 3)
}

function terraceTemple(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const ns = n >= 3 ? 3 : 2
  const rise = 2 + (n >> 1)
  const run = Math.max(1, Math.floor(w / (ns * 2 + 2)))
  const base = g - ns * rise
  steps(a, x, base, w, ns, rise, run, TERRACE)
  a.rect(cx, base, 2, ns * rise, C.grey9)
  for (let j = 1; j < ns * rise; j += 2) a.hline(cx, base + j, 2, C.grey6)
  const topW = w - 2 * (ns - 1) * run
  const tw = Math.max(4, (topW - 2) & ~1)
  const tx = x + ((w - tw) >> 1)
  const th = 3 + n
  a.rect(tx, base - th, tw, th, C.gold0)
  a.rect(tx + (tw >> 1) - 1, base - th + 1, 2, th - 1, lit ? C.gold5 : C.gold4)
  columns(a, tx, base, tw, th)
  a.hline(tx - 1, base - th - 1, tw + 2, C.grey9)
  pediment(a, tx - 1, base - th - 2, tw + 2, roofOf(look, ROOF.tile))
  if (n > 1) tripod(a, x + 1, base + rise, lit)
  return finish(a)
}

function oracleCliff(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const t1 = 3 + n
  const t2 = 3 + n
  wall(a, x, g - t1, w, t1, TERRACE, false)
  a.hline(x, g - t1, w, C.grey9)
  for (let i = 2; i < w - 2; i += 4) a.rect(x + i, g - 3, 2, 3, i % 8 === 2 ? C.gold4 : C.gold0)
  const uw = Math.max(6, Math.round(w * 0.6) & ~1)
  const ux = flip ? x : x + w - uw
  wall(a, ux, g - t1 - t2, uw, t2, TERRACE, false)
  a.hline(ux, g - t1 - t2, uw, C.grey9)
  const th = 2 + n
  const tw = Math.max(4, uw - 2)
  const tx = ux + 1
  const base = g - t1 - t2
  a.rect(tx, base - th, tw, th, C.gold0)
  a.rect(tx + (tw >> 1) - 1, base - th + 1, 2, th - 1, C.gold4)
  columns(a, tx, base, tw, th)
  pediment(a, tx - 1, base - th - 1, tw + 2, roofOf(look, ROOF.tile))
  const bx = flip ? x + w - 3 : x + 1
  a.rect(bx, g - t1 - 3, 3, 3, C.green3).set(bx + 2, g - t1 - 1, C.green2)
  if (n > 1) tripod(a, flip ? ux + uw + 2 : ux - 3, g - t1 - 1, lit)
  return finish(a)
}

function paintedPole(a: Art, x: number, y: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x, y - j, (j >> 1) % 2 ? C.gold4 : C.blue3)
  a.set(x, y - h, C.gold5)
    .hline(x + 1, y - h + 1, 2, C.red4)
    .set(x + 1, y - h + 2, C.red3)
}

function stripes(a: Art, x: number, y: number, w: number, h: number) {
  for (let i = 0; i < w; i++) a.vline(x + i, y, h, i % 3 === 0 ? C.red4 : i >= w - 2 ? C.tan4 : C.tan5)
  for (let i = 0; i < w; i += 2) a.set(x + i, y, C.red3)
}

function tentPalace(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const wh = 3 + n
  const rh = 3 + n
  const k = n >= 3 ? 3 : n === 2 ? 2 : 1
  const pw = Math.floor(w / k) + 2
  for (let i = 0; i < k; i++) {
    const px = x + Math.round(((i + 0.5) * w) / k) - 1
    cone(a, px, g - wh - rh, pw, rh, PAVILION, 2, false)
    paintedPole(a, px, g - wh - rh - 1, 3 + n)
  }
  stripes(a, x, g - wh, w, wh)
  a.rect(cx, g - wh + 1, 2, wh - 1, lit ? C.gold4 : C.gold0)
  a.set(cx - 1, g - wh + 1, C.gold3).set(cx + 2, g - wh + 1, C.gold3)
  return finish(a)
}

function canopyHall(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const tw = n > 1 ? Math.max(6, Math.round(w * 0.55) & ~1) : w
  const tx = flip ? x + w - tw : x
  const tcx = tx + (tw >> 1) - 1
  const wh = 4 + n
  const rh = 4 + n
  cone(a, tcx, g - wh - rh, tw + 2, rh, PAVILION, 2, false)
  for (let j = 0; j < rh; j++)
    for (let i = -tw; i <= tw; i += 3)
      if (a.get(tcx + i, g - wh - rh + j)) a.set(tcx + i, g - wh - rh + j, C.gold4)
  paintedPole(a, tcx, g - wh - rh - 1, 3 + n)
  stripes(a, tx, g - wh, tw, wh)
  a.rect(tcx, g - 3, 2, 3, lit ? C.gold4 : C.gold0)
  if (n > 1) {
    const ax = flip ? x : tx + tw + 1
    const aw = w - tw - 1
    const ah = wh + 1
    a.hline(ax - 1, g - 1, aw + 2, C.red2).hline(ax, g - 1, aw, C.red3)
    for (let i = 0; i < aw; i++)
      a.set(ax + i, g - ah, i % 2 ? C.red4 : C.tan5).set(ax + i, g - ah + 1, i % 2 ? C.red3 : 0)
    paintedPole(a, ax, g - 1, ah - 1)
    paintedPole(a, ax + aw - 1, g - 1, ah - 1)
  }
  return finish(a)
}

function arena(a: Art, x: number, g: number, w: number, h: number) {
  wall(a, x, g - h, w, h, TRAVERTINE, false)
  a.hline(x, g - h, w, C.tan5)
  const tier = h >> 1
  for (const ty of [g - h + 2, g - h + tier + 1])
    for (let i = 1; i < w - 2; i += 3) a.rect(x + i, ty + 1, 2, tier - 2, C.gold0).set(x + i, ty, C.tan3)
  a.hline(x, g - h + tier, w, C.tan3)
}

function tenement(a: Art, x: number, g: number, w: number, h: number, lit: boolean, cracks: boolean) {
  wall(a, x, g - h, w, h, DRAB, false)
  a.hline(x - 1, g - h, w + 2, C.grey7)
  for (let y = g - h + 2; y < g - 3; y += 3)
    for (let i = 1; i < w - 1; i += 2) a.set(x + i, y, lit && (i + y) % 5 === 0 ? C.gold4 : C.gold0)
  a.rect(x + (w >> 1), g - 2, 1, 2, C.gold0)
  if (cracks)
    a.set(x + 1, g - h + 4, C.grey3)
      .set(x + 2, g - h + 5, C.grey3)
      .set(x + 2, g - h + 6, C.grey3)
}

function arenaBlocks(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const ah = 7 + n * 2
  arena(a, x, g, w, ah)
  const k = Math.max(1, n - 1)
  const bw = Math.max(4, Math.floor((w - 2) / k) - 1)
  for (let i = 0; i < k; i++) {
    const bx = x + 1 + i * (bw + 1)
    const bh = ah - 3 - ((i + look.variant) % 2) * 2
    tenement(a, bx, g, bw, bh, lit, i % 2 === 0)
    if (i > 0) a.hline(bx - 1, g - bh + 3, 1, C.red4)
  }
  return finish(a)
}

function tenementArena(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const tw = n > 1 ? Math.max(5, Math.round(w * 0.5)) : w - 2
  const th = 8 + n * 3
  const tx = flip ? x + w - tw : x
  if (n > 1) {
    const aw = w - tw
    const ax = flip ? x : x + tw
    const ah = Math.round(th * 0.6)
    arena(a, ax, g, aw, ah)
    for (let i = 0; i < aw; i += 2) a.set(ax + i, g - ah - 1, C.tan4)
  }
  tenement(a, tx, g, tw, th, lit, true)
  for (let i = 0; i < tw - 1; i += 2) a.set(tx + i, g - th - 1, i % 4 ? C.red3 : C.grey7)
  const ly = g - th + 5
  a.hline(flip ? tx - 3 : tx + tw, ly, 3, C.grey9).set(flip ? tx - 2 : tx + tw + 1, ly + 1, C.blue4)
  return finish(a)
}

function chalkCross(a: Art, x: number, y: number) {
  a.set(x, y, C.grey9)
    .set(x + 1, y + 1, C.grey9)
    .set(x + 1, y, C.red4)
    .set(x, y + 1, C.red4)
}

function shutters(a: Art, x: number, y: number) {
  a.rect(x, y, 2, 2, C.tan1)
    .set(x + 1, y, C.tan0)
    .set(x, y + 1, C.tan0)
}

function shutteredHouse(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const h = 6 + n * 2
  wall(a, x, g - h, w, h, PALLOR, false)
  slabRoof(a, x - 1, g - h - 2, w + 2, 2, ROOF.dark, 0, false)
  for (let i = 1; i < w - 2; i += 4) {
    shutters(a, x + i, g - h + 2)
    if (h > 9) shutters(a, x + i, g - h + 6)
  }
  const dx = flip ? x + w - 4 : x + 2
  a.rect(dx, g - 4, 2, 4, C.tan1)
  chalkCross(a, dx, g - 3)
  a.set(dx + 2, g - 4, C.green3).set(dx + 2, g - 3, C.green2)
  return finish(a)
}

function sealedPair(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const k = n > 1 ? 2 : 1
  const hw = Math.floor(w / k)
  for (let i = 0; i < k; i++) {
    const hx = x + i * hw
    const ww = i === k - 1 ? w - i * hw : hw
    const h = 5 + n * 2 - (i === (flip ? 0 : 1) ? 2 : 0)
    wall(a, hx, g - h, ww, h, [C.grey6, C.grey5, C.grey4, C.grey3], false)
    slabRoof(a, hx - 1, g - h - 3, ww + 2, 3, roofOf(look, ROOF.tile), 1, false)
    a.swap(C.red5, C.red3, hx - 1, g - h - 3, ww + 2, 3)
    const dx = hx + (ww >> 1) - 1
    a.rect(dx, g - 4, 2, 4, C.gold0)
    a.set(dx, g - 4, C.tan2)
      .set(dx + 1, g - 3, C.tan2)
      .set(dx, g - 2, C.tan2)
      .set(dx + 1, g - 1, C.tan2)
    a.set(dx, g - 6, C.red3)
      .set(dx + 1, g - 6, C.red3)
      .set(dx, g - 7, C.red4)
    if (ww > 6) shutters(a, hx + 1, g - h + 2)
  }
  if (n > 1) {
    const bx = flip ? x - 2 : x + w
    a.hline(bx, g - 2, 2, C.grey3)
      .set(bx, g - 1, C.grey2)
      .set(bx + 1, g - 1, C.grey2)
    a.set(bx, g - 3, lit ? C.gold4 : C.red3)
    smoke(a, bx, g - 4, 4)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  desert_library: (look) => pick(look, [domedHall, libraryRow])(look),
  northern_marches: (look) => pick(look, [marchKeep, marchCamp])(look),
  sacred_groves: (look) => pick(look, [treeCourt, grovePortico])(look),
  island_league: (look) => pick(look, [cubeStack, blueVault])(look),
  mountain_oracle: (look) => pick(look, [terraceTemple, oracleCliff])(look),
  grass_satrapy: (look) => pick(look, [tentPalace, canopyHall])(look),
  bread_and_circus: (look) => pick(look, [arenaBlocks, tenementArena])(look),
  the_plague_years: (look) => pick(look, [shutteredHouse, sealedPair])(look),
}
