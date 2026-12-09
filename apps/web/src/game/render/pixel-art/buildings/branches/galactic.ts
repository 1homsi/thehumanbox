import { Art, C, finish, gable, isLit, rows, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { roofOf, side } from '../homes.ts'
import { cone, dome, drum, steps } from '../shapes.ts'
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
  return { a, w, x, g: a.h - 2, cx: x + (w >> 1) - 1, st, H, lit: isLit(look), flip: side(look) === 0 }
}

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

function disc(a: Art, cx: number, cy: number, r: number, ramp: Ramp) {
  for (let j = -r; j <= r; j++)
    for (let i = -r; i <= r; i++) {
      if (i * i + j * j > r * r + r * 0.6) continue
      a.set(cx + i, cy + j, i + j < -r * 0.6 ? ramp[0] : i + j > r * 0.6 ? ramp[2] : ramp[1])
    }
}

const SPIRAL = rows('crest', 'yyyy.', '....y', '.yy.y', 'y...y', '.yyy.')
const CREST: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]

function crest(a: Art, cx: number, top: number) {
  a.vline(cx, top + 7, 2, C.gold3)
  disc(a, cx, top + 3, 3, CREST)
  a.stamp(SPIRAL, cx - 2, top + 1, { y: C.gold5 })
}

const MARBLE: Ramp = [C.grey9, C.grey9, C.grey8, C.grey7]
const PEDIMENT: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]

function colonnade(a: Art, x: number, base: number, w: number, h: number, lit: boolean) {
  a.rect(x, base - h, w, h, C.plum1)
  for (let i = 1; i + 2 <= w; i += 4) {
    a.rect(x + i, base - h, 2, h, C.grey9).vline(x + i + 1, base - h, h, C.grey7)
    a.hline(x + i, base - h, 2, C.gold4)
    if (i + 4 < w) a.vline(x + i + 3, base - h + 2, h - 3, lit ? C.gold4 : C.plum2)
  }
  a.hline(x - 1, base - h - 1, w + 2, C.gold4).hline(x - 1, base - h - 2, w + 2, C.grey9)
}

function marblePalace(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, PEDIMENT)
  steps(a, x - 2, g - 2, w + 4, 2, 1, 1, MARBLE)
  const ch = 6
  const tiers = Math.max(1, Math.min(st, Math.floor((H - 22) / (ch + 2))))
  let base = g - 2
  let tw = w
  let tx = x
  for (let t = 0; t < tiers; t++) {
    tw = Math.max(6, w - t * 6)
    tx = x + ((w - tw) >> 1)
    colonnade(a, tx, base, tw, ch, lit)
    base -= ch + 2
  }
  const half = Math.min((tw >> 1) + 1, 12)
  const rise = Math.ceil(half / 2) + 1
  gable(a, tx + (tw >> 1) - 1, base - rise, half, roof, PEDIMENT, 2, true, 1)
  crest(a, cx, base - rise - 9)
  a.rect(cx, g - 2 - ch + 2, 2, ch - 2, C.plum0).hline(cx, g - 2 - ch + 1, 2, C.gold4)
  return finish(a)
}

function spiralSpire(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, PEDIMENT)
  const tw = Math.max(6, Math.min(12, (w >> 1) - 1)) & ~1
  const th = Math.max(10, Math.min(st * 6 + 10, H - 12))
  const tx = cx + 1 - (tw >> 1)
  const ww = (w - tw) >> 1
  const wh = Math.max(5, Math.min(8, th - 6))
  if (ww >= 4) {
    colonnade(a, x - 1, g, ww + 1, wh - 2, lit)
    colonnade(a, tx + tw, g, ww + 1, wh - 2, lit)
  }
  wall(a, tx, g - th, tw, th, MARBLE, false)
  for (let y = g - th + 4; y < g - 2; y += 6) a.hline(tx, y, tw, C.gold4)
  for (let y = g - th + 6; y < g - 6; y += 6) pane(a, cx, y, 2, 3, lit)
  const bx = flip ? tx + 1 : tx + tw - 3
  a.rect(bx, g - th + 2, 2, Math.min(th - 6, 12), C.plum2).set(bx + 1, g - th + 2, C.plum3)
  a.rect(cx, g - 4, 2, 4, C.plum0)
  a.hline(tx - 1, g - th - 1, tw + 2, roof[0]).hline(tx, g - th - 2, tw, roof[1])
  crest(a, cx, g - th - 11)
  return finish(a)
}

const STEEL: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]
const RUST: Ramp = [C.gold4, C.red4, C.red3, C.red2]
const DISH = rows('dish', 'u.....', 'tu....', 'ttu...', '.ttuu.', '..tttu', '...vv.')

function dish(a: Art, x: number, y: number, mast: number) {
  a.stamp(DISH, x, y, { t: C.grey8, u: C.grey6, v: C.grey4 })
  a.set(x + 1, y + 2, C.red4)
  a.vline(x + 3, y + 6, mast, C.grey4)
}

function patches(a: Art, x: number, y: number, w: number, h: number, roof: Ramp, seed: number) {
  for (let k = 0; k < 4; k++) {
    const px = x + ((seed * 5 + k * 7) % Math.max(1, w - 2))
    const py = y + ((seed * 3 + k * 5) % Math.max(1, h - 2))
    if (a.get(px, py) && a.get(px + 1, py + 1)) a.rect(px, py, 2, k % 2 ? 2 : 1, roof[1 + (k % 2)])
  }
}

function prefabDome(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, RUST)
  const r = radius(Math.min(9, (w >> 1) - 1))
  const dh = st >= 2 ? Math.max(0, Math.min(st * 5 - 4, H - r - 12)) : 0
  if (dh) {
    drum(a, cx - r + 2, g - dh, r * 2 - 2, dh, STEEL)
    for (let y = g - dh + 2; y < g - 4; y += 5)
      for (let i = cx - r + 4; i < cx + r - 2; i += 4) pane(a, i, y, 2, 2, lit)
  }
  dome(a, cx, g - dh - r, r, STEEL)
  for (let i = cx - r + 3; i < cx + r; i += 3) a.vline(i, g - dh - r + 2, r - 2, C.grey5)
  patches(a, cx - r + 2, g - dh - r + 1, r * 2 - 2, r + dh - 1, roof, look.variant + r)
  a.rect(cx, g - 4, 2, 4, C.grey2)
    .hline(cx, g - 5, 2, C.grey4)
    .set(cx, g - 3, lit ? C.gold5 : C.blue4)
  const mast = Math.max(2, Math.min(g - dh - r - (g - H) - 10, r + dh - 2))
  dish(a, flip ? x - 4 : cx + r - 2, g - mast - 6, mast)
  return finish(a)
}

function capsule(a: Art, x: number, y: number, w: number, roof: Ramp, lit: boolean, seed: number) {
  a.rect(x, y, w, 5, STEEL[1])
    .hline(x, y, w, STEEL[0])
    .hline(x, y + 4, w, STEEL[3])
  a.set(x, y, 0)
    .set(x + w - 1, y, 0)
    .set(x, y + 4, 0)
    .set(x + w - 1, y + 4, 0)
  for (let i = 3; i + 2 < w; i += 5) a.rect(x + i, y + 1, 2, 2, lit ? C.gold4 : C.blue3)
  patches(a, x + 1, y + 1, w - 2, 3, roof, seed)
}

function stiltModules(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, RUST)
  const levels = Math.max(1, Math.min(st, Math.floor((H - 16) / 6)))
  const mw = Math.max(8, Math.min(w, 18))
  let top = g - 3
  for (let k = 0; k < levels; k++) {
    const off = k % 2 ? (flip ? -3 : 3) : 0
    const n = k === 0 && w >= 24 ? 2 : 1
    const cw = n === 2 ? (w >> 1) - 1 : Math.min(mw, w - 2)
    for (let m = 0; m < n; m++) {
      const mx = x + off + m * (cw + 2) + (n === 1 ? (w - cw) >> 1 : 0)
      capsule(a, mx, top - 5, cw, roof, lit, k * 3 + m + look.variant)
      if (k === 0) {
        a.vline(mx + 1, g - 3, 3, C.grey4).vline(mx + cw - 2, g - 3, 3, C.grey4)
        a.set(mx + 1, g - 1, C.grey3).set(mx + cw - 2, g - 1, C.grey3)
      }
    }
    top -= 6
  }
  const lx = flip ? x + w - 4 : x + 2
  a.vline(lx, g - 3, 3, C.grey5)
    .vline(lx + 2, g - 3, 3, C.grey5)
    .set(lx + 1, g - 2, C.grey5)
  dish(a, flip ? x + 1 : x + w - 7, top - 4, 3)
  return finish(a)
}

const OBSIDIAN: Ramp = [C.grey2, C.grey1, C.grey0, C.blue0]
const SLATE_BLACK: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]

function lancet(a: Art, x: number, y: number, h: number, lit: boolean) {
  a.vline(x, y + 1, h - 1, lit ? C.red5 : C.red2).vline(x + 1, y + 1, h - 1, lit ? C.red4 : C.red1)
  a.set(x, y, lit ? C.red5 : C.red2)
}

function beam(a: Art, x: number, y: number, dir: number, n: number) {
  for (let k = 0; k < n; k++) {
    a.set(x + dir * (k >> 1), y - k, k < 2 ? C.gold5 : C.grey9)
    if (k > 2) a.set(x + dir * (k >> 1) + dir, y - k, C.gold5)
  }
}

function spire(a: Art, x: number, base: number, tw: number, th: number, roof: Ramp, lit: boolean) {
  wall(a, x, base - th, tw, th, OBSIDIAN, false)
  if (th > 8) lancet(a, x + (tw >> 1) - 1, base - th + 3, 3, lit)
  cone(a, x + (tw >> 1) - 1, base - th - 6, tw + 1, 6, roof, 1, false)
}

function blackCathedral(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, SLATE_BLACK)
  const nw = Math.max(8, w - 4) & ~1
  const nx = cx + 1 - (nw >> 1)
  const half = Math.min(nw >> 1, 10)
  const nh = Math.max(6, Math.min(st * 5 + 4, H - half - 12))
  const sh = Math.min(nh + half + 2, H - 9)
  const tw = w >= 20 ? 5 : 3
  spire(a, x - 2, g, tw, sh, roof, lit)
  spire(a, x + w - tw + 2, g, tw, sh, roof, lit)
  gable(a, nx + (nw >> 1) - 1, g - nh - half - 1, half, roof, OBSIDIAN, 2, false, 1)
  wall(a, nx, g - nh, nw, nh, OBSIDIAN, false)
  for (let f = 0; f * 6 + 6 < nh; f++)
    for (let i = 2; i + 2 < nw; i += 4)
      if (Math.abs(nx + i - cx) > 2 || f > 0) lancet(a, nx + i, g - nh + 2 + f * 6, 4, lit)
  a.rect(cx, g - 5, 2, 5, C.red1).set(cx, g - 6, C.grey2)
  const by = g - sh + 1
  const bn = Math.max(0, Math.min(7, by - (g - H) - 1))
  beam(a, x - 3, by, -1, bn)
  beam(a, x + w + 2, by, 1, bn)
  return finish(a)
}

function rose(a: Art, cx: number, cy: number, lit: boolean) {
  disc(a, cx, cy, 2, lit ? [C.red5, C.red4, C.red3, C.red2] : [C.red3, C.red2, C.red1, C.red0])
  a.set(cx, cy, C.gold4)
}

function inquisitorSpire(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, SLATE_BLACK)
  const tw = w >= 20 ? 8 : 6
  const th = Math.max(12, Math.min(st * 6 + 10, H - 12))
  const tx = cx + 1 - (tw >> 1)
  const ww = (w - tw) >> 1
  const wh = Math.max(4, Math.min(th - 6, st * 3 + 4))
  for (const s of [-1, 1]) {
    const wx = s < 0 ? x - 1 : tx + tw
    if (ww + 1 < 3) continue
    wall(a, wx, g - wh, ww + 1, wh, OBSIDIAN, false)
    for (let j = 0; j < Math.min(ww, wh); j++)
      a.set(s < 0 ? wx + j : wx + ww - j, g - wh - 1 - j, roof[1 + (j % 2)])
    for (let i = 2; i + 1 < ww; i += 3) lancet(a, wx + i, g - wh + 2, Math.max(2, wh - 4), lit)
  }
  wall(a, tx, g - th, tw, th, OBSIDIAN, false)
  rose(a, cx, g - th + 4, lit)
  for (let y = g - th + 9; y < g - 7; y += 6) lancet(a, cx, y, 4, lit)
  a.rect(cx, g - 5, 2, 5, C.red1)
  cone(a, cx, g - th - 10, tw + 2, 10, roof, 1, false)
  a.set(cx, g - th - 11, C.grey6)
  const s = flip ? -1 : 1
  a.rect(s > 0 ? tx + tw : tx - 2, g - th + 1, 2, 2, C.gold5)
  beam(a, s > 0 ? tx + tw + 2 : tx - 3, g - th, s, Math.min(7, th - (g - H) > 0 ? 7 : 0))
  return finish(a)
}

const GLASSED: Ramp = [C.blue4, C.blue1, C.green1, C.grey0]
const ASH: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]

function jag(i: number, seed: number) {
  return ((i * 7 + seed * 3) % 5) - ((i * 3 + seed) % 3)
}

function glassStubs(a: Art, x: number, g: number, w: number, h: number, seed: number) {
  for (let i = 0; i < w; i++) {
    const hh = Math.max(2, h + jag(i, seed) - (Math.floor(i / 4 + seed) % 3 === 1 ? Math.floor(h / 2) : 0))
    for (let j = 0; j < hh; j++) {
      const c =
        j === hh - 1 ? GLASSED[0] : (i + j) % 7 === 0 ? GLASSED[0] : i % 4 === 3 ? GLASSED[2] : GLASSED[1]
      a.set(x + i, g - 1 - j, c)
    }
  }
  for (let y = g - h + 2; y < g - 2; y += 4)
    for (let i = 2; i + 1 < w; i += 5) if (a.get(x + i, y - 1)) a.rect(x + i, y, 2, 2, GLASSED[3])
}

function tent(a: Art, cx: number, g: number, tw: number, th: number, roof: Ramp, lit: boolean) {
  cone(a, cx, g - th, tw, th, roof, 1, true)
  a.vline(cx, g - th - 1, 1, C.tan1)
  a.rect(cx, g - 3, 2, 3, C.grey0).set(cx, g - 1, lit ? C.gold5 : C.red3)
}

function glassRuin(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ASH)
  const rh = Math.max(5, Math.min(st * 4 + 2, H - 8))
  glassStubs(a, x, g, w, rh, look.variant)
  const tw = Math.max(9, Math.min(13, (w >> 1) + 3)) | 1
  const th = Math.max(6, (tw >> 1) + 3)
  const tc = flip ? x + w - (tw >> 1) : x + (tw >> 1)
  tent(a, tc, g, tw, th, roof, lit)
  const fx = flip ? tc - (tw >> 1) - 3 : tc + (tw >> 1) + 2
  a.set(fx, g - 1, C.red4)
    .set(fx + 1, g - 1, C.gold4)
    .set(fx, g - 2, lit ? C.gold5 : C.red5)
  return finish(a)
}

function shardCamp(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, ASH)
  for (let i = -2; i < w + 2; i++) a.set(x + i, g - 1, i % 3 === 0 ? GLASSED[0] : GLASSED[1])
  const sw = Math.max(4, Math.min(8, w >> 2))
  const sh = Math.max(10, Math.min(st * 6 + 10, H - 2))
  const sx = flip ? x + w - sw : x
  for (let j = 0; j < sh; j++) {
    const tilt = Math.round((j * j) / (sh * 10))
    const n = Math.max(2, Math.round(sw * (1 - (j / sh) * 0.5)) - (j % 5 === 2 ? 1 : 0))
    for (let i = 0; i < n; i++)
      a.set(
        sx + i + (flip ? -tilt : tilt),
        g - 2 - j,
        i === 0 ? GLASSED[0] : (i + j) % 5 === 0 ? GLASSED[2] : GLASSED[1],
      )
  }
  const n = w >= 20 ? 2 : 1
  const lw = Math.max(6, Math.min(10, (w - sw - 2) >> (n - 1)))
  for (let k = 0; k < n; k++) {
    const lx = flip ? x + k * (lw + 1) : x + w - (k + 1) * (lw + 1) + 1
    const lh = Math.max(4, lw >> 1) + 1
    for (let j = 0; j < lh; j++) {
      const n2 = Math.round(((j + 1) / lh) * lw)
      for (let i = 0; i < n2; i++) {
        const px = flip ? lx + i : lx + lw - 1 - i
        a.set(px, g - 1 - lh + j, j === lh - 1 ? roof[3] : (i + k) % 4 === 1 ? roof[0] : roof[1])
      }
    }
    a.vline(flip ? lx + lw : lx - 1, g - 1 - lh, lh, C.tan1)
    a.rect(flip ? lx + lw - 3 : lx + 1, g - 3, 2, 2, lit ? C.gold4 : C.grey1)
  }
  return finish(a)
}

const NACRE: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const PEARL: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]

function shellHostel(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, PEARL)
  const R = Math.max(5, Math.min((w >> 1) + 2, (H - 4) >> 1, 6 + st * 2))
  const cy = g - R - 1
  const s = flip ? -1 : 1
  disc(a, cx, cy, R, NACRE)
  for (let t = 0; t < Math.PI * 4; t += 0.05) {
    const rr = 1 + (t * (R - 1)) / (Math.PI * 4)
    a.set(cx + Math.round(Math.cos(t) * rr * s), cy + Math.round(Math.sin(t) * rr), roof[1])
  }
  for (let k = 0; k < 8; k++) {
    const t = (k / 8) * Math.PI * 2
    a.set(cx + Math.round(Math.cos(t) * (R - 1)), cy + Math.round(Math.sin(t) * (R - 1)), roof[2])
  }
  const lip = cx + s * (R - 2)
  for (let j = 0; j < Math.min(R, 6); j++) a.set(lip + s * (j >> 1), g - 1 - j, roof[0])
  a.rect(cx - s * (R >> 1), g - 4, 2, 3, C.gold1).set(cx - s * (R >> 1), g - 4, C.gold2)
  for (let k = 0; k < st; k++) pane(a, cx - 1 + ((k % 2) * 3 - 1) * s, cy - (R >> 1) + k * 3, 2, 1, lit)
  return finish(a)
}

function conchTower(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, PEARL)
  const bw = Math.max(8, Math.min(w, 20)) & ~1
  const th = Math.max(12, Math.min(st * 6 + 12, H - 2))
  const s = flip ? -1 : 1
  for (let j = 0; j < th; j++) {
    const t = j / th
    const half = Math.max(1, Math.round((bw / 2) * (1 - t) ** 0.8))
    const y = g - 1 - j
    for (let i = -half + 1; i <= half; i++) {
      const band = (i * s + j * 2 + 400) % 8 < 2
      a.set(cx + i, y, band ? roof[1] : i <= -half + 2 ? NACRE[0] : i >= half - 1 ? NACRE[3] : NACRE[1])
    }
  }
  const lip = cx + s * (bw >> 1)
  for (let j = 0; j < 5; j++)
    a.set(lip + s * (j < 3 ? 1 : 0), g - 1 - j, roof[0]).set(lip, g - 1 - j, NACRE[2])
  a.rect(cx + s * 2 - 1, g - 4, 2, 4, C.gold1)
  for (let y = g - 9; y > g - th + 6; y -= 6) pane(a, cx - s, y, 2, 2, lit)
  return finish(a)
}

const FADED: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const DUSK_PLUM: Ramp = [C.plum4, C.plum3, C.plum2, C.plum1]
const WILD: Ramp = [C.green4, C.green3, C.green2, C.green1]

function vines(a: Art, x: number, y: number, w: number, maxLen: number, seed: number) {
  for (let i = 0; i < w; i += 3) {
    const len = 1 + ((i * 5 + seed) % Math.max(2, maxLen))
    for (let j = 0; j < len; j++) if (a.get(x + i, y + j)) a.set(x + i, y + j, j % 2 ? WILD[2] : WILD[1])
  }
}

function bush(a: Art, cx: number, g: number, r: number, bloom: number) {
  dome(a, cx, g - r, r, WILD)
  a.set(cx - 1, g - r + 1, bloom).set(cx + r - 1, g - 2, bloom)
}

function crumblingPalace(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DUSK_PLUM)
  const wh = Math.max(7, Math.min(st * 6 + 3, H - 16))
  wall(a, x, g - wh, w, wh, FADED, false)
  a.hline(x - 1, g - wh, w + 2, C.gold3)
  for (let i = 0; i < w; i += 5) if ((i + look.variant) % 3 === 1) a.rect(x + i, g - wh, 2, 2, 0)
  for (let y = g - wh + 3; y < g - 4; y += 6)
    for (let i = 2; i + 2 < w; i += 4) {
      if ((i + y) % 3 === 0) a.rect(x + i, y, 2, 3, C.grey1)
      else pane(a, x + i, y, 2, 3, lit)
    }
  const r = radius(Math.max(3, Math.min(8, (w >> 2) + 2)))
  const top = g - wh - r
  dome(a, cx, top, r, roof)
  const bite = flip ? -1 : 1
  for (let j = 0; j < r; j++)
    for (let i = 0; i < r - j; i++) a.set(cx + bite * (r - i) + (bite > 0 ? 0 : 1), top + j, 0)
  for (let j = 1; j < r; j += 2)
    a.set(cx + bite * Math.max(1, r - j - 1) + (bite > 0 ? 0 : 1), top + j + 1, C.tan2)
  vines(a, x, g - wh, w, Math.max(3, wh - 2), look.variant)
  a.rect(cx, g - 5, 2, 5, C.gold1)
  bush(a, x - 1, g, 3, C.red5)
  bush(a, x + w - 1, g, w >= 20 ? 4 : 3, C.plum5)
  return finish(a)
}

function overgrownFacade(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DUSK_PLUM)
  const fw = Math.max(8, Math.min(w - 2, 20)) & ~1
  const fx = cx + 1 - (fw >> 1)
  const tr = radius(Math.max(3, Math.min(7, (fw >> 1) + 1)))
  const fh = Math.max(9, Math.min(st * 6 + 6, H - tr * 2 - 2))
  const tcx = flip ? fx + 3 : fx + fw - 4
  dome(a, tcx, g - fh - tr * 2 + 1, tr, WILD)
  for (let i = -tr + 2; i < tr; i += 3) a.set(tcx + i, g - fh - tr - 1, WILD[3])
  a.rect(tcx, g - fh - tr, 2, tr + 2, C.tan1).vline(tcx, g - fh - tr, tr + 2, C.tan2)
  wall(a, fx, g - fh, fw, fh, FADED, false)
  for (let i = 0; i < fw; i++) {
    const drop = (i * 5 + look.variant) % 4
    for (let j = 0; j < drop; j++) a.set(fx + i, g - fh + j, 0)
    a.set(fx + i, g - fh + drop, i % 3 === 0 ? roof[0] : roof[1])
  }
  for (let y = g - fh + 5; y < g - 6; y += 6)
    for (let i = 2; i + 2 < fw; i += 5) {
      a.rect(fx + i, y, 2, 3, (i + y) % 2 ? C.grey1 : lit ? C.gold4 : C.blue2).set(fx + i, y - 1, C.gold3)
    }
  a.rect(cx, g - 5, 2, 5, C.grey1).hline(cx - 1, g - 6, 4, C.gold3)
  vines(a, fx, g - fh + 3, fw, fh - 4, look.variant + 2)
  const cxl = flip ? fx + fw - 1 : fx - 4
  a.rect(cxl, g - 2, 5, 2, FADED[1])
    .hline(cxl, g - 2, 5, FADED[0])
    .set(cxl + 4, g - 1, FADED[2])
  bush(a, flip ? fx : fx + fw - 2, g, 2, C.gold5)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  core_worlds: (look) => pick(look, [marblePalace, spiralSpire])(look),
  rim_frontier: (look) => pick(look, [prefabDome, stiltModules])(look),
  galactic_inquisition: (look) => pick(look, [blackCathedral, inquisitorSpire])(look),
  burned_arm: (look) => pick(look, [glassRuin, shardCamp])(look),
  spiral_pilgrims: (look) => pick(look, [shellHostel, conchTower])(look),
  decadence: (look) => pick(look, [crumblingPalace, overgrownFacade])(look),
}
