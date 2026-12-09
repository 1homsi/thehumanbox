import { Art, C, ROOF, WALL, finish, flatRoof, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]
const STOREYS: Record<string, number> = { Manor: 2, TownHouse: 3, Apartment: 4 }

const SIDING: Ramp = [C.gold5, C.tan5, C.tan4, C.tan3]
const WATCH: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const CREAM: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const AQUA: Ramp = [C.blue5, C.blue4, C.blue3, C.blue2]
const SHADOW: Ramp = [C.plum2, C.plum1, C.plum0, C.grey0]
const RACK: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const SEALED: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const GLOWS = [C.blue5, C.plum5, C.gold5, C.green5, C.red4] as const
const DIMS = [C.blue4, C.plum4, C.gold4, C.green4, C.red3] as const

const DISH = rows('dish', '.hhh.', 'hhvhh', '.hhh.', '..u..')
const CAM_R = rows('cam', 'zhhv', '.R.u')
const CAM_L = rows('cam', 'vhhz', 'u.R.')
const HEART = rows('heart', 'r.r', 'rrr', '.r.')
const MARKS = {
  h: C.grey9,
  v: C.grey5,
  u: C.grey4,
  z: C.grey2,
  R: C.red4,
  r: C.red4,
}

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, look.fh * 8 + 40)
  const x = 8
  const s = Math.min(STOREYS[look.kind] ?? 1, Math.max(1, look.fh - 1))
  return {
    a,
    n,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    s,
    lit: isLit(look),
    flip: side(look) === 0,
    room: look.fh * 8 + 20,
  }
}

function garage(a: Art, x: number, g: number, w: number, h: number, lit: boolean) {
  a.rect(x, g - h, w, h, C.gold0)
  a.hline(x, g - h, w, C.grey9).hline(x, g - h + 1, w, C.grey7)
  a.hline(x + 1, g - 3, w - 2, C.tan1).vline(x + 1, g - 2, 2, C.tan1)
  a.hline(x + 2, g - 5, 2, lit ? C.blue5 : C.blue4).set(x + 2, g - 4, C.grey4)
  if (w >= 6) a.rect(x + w - 3, g - 4, 2, 4, C.red3).set(x + w - 3, g - 4, C.red4)
}

function ranch(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.wood)
  const gw = Math.max(6, Math.round(w * 0.38))
  const wh = Math.min(room - 12, 6 + (n > 2 ? 1 : 0))
  const gx = flip ? x + w - gw : x
  const hx = flip ? x : x + gw
  const hw = w - gw
  wall(a, x, g - wh, w, wh, SIDING, false)
  for (let j = g - wh + 2; j < g - 1; j += 2) a.hline(hx, j, hw - 1, SIDING[2])
  a.hline(hx, g - 2, hw, C.red3).hline(hx, g - 1, hw, C.red2)
  if (s > 1) {
    const uh = Math.min(room - wh - 10, (s - 1) * 5)
    const ux = hx + (flip ? 0 : 1)
    const uw = hw - 1
    wall(a, ux, g - wh - uh, uw, uh, SIDING, false)
    for (let k = 0; k < s - 1; k++)
      for (let i = 2; i + 3 < uw; i += 5)
        a.rect(ux + i, g - wh - uh + 1 + k * 5, 3, 2, lit ? C.gold5 : C.blue3)
    slabRoof(a, ux - 1, g - wh - uh - 3, uw + 2, 3, roof, 1, false)
    a.stamp(DISH, ux + (flip ? 1 : uw - 6), g - wh - uh - 7, MARKS)
  }
  slabRoof(a, x - 2, g - wh - 3, w + 4, 3, roof, 1, false)
  garage(a, gx + 1, g, gw - 2, wh - 1, lit)
  if (hw >= 12) {
    const pw = Math.min(8, hw - 8)
    const px = flip ? hx + 2 : hx + hw - pw - 2
    a.rect(px, g - wh + 2, pw, 3, lit ? C.gold5 : C.blue3).hline(px, g - wh + 2, pw, lit ? C.gold4 : C.blue4)
  } else a.rect(flip ? hx + 1 : hx + hw - 3, g - wh + 2, 2, 2, lit ? C.gold5 : C.blue3)
  const dx = flip ? hx + hw - 4 : hx + 2
  a.rect(dx, g - 5, 2, 5, C.tan1)
  if (s === 1) a.stamp(DISH, flip ? x + 1 : x + w - 6, g - wh - 7, MARKS)
  return finish(a)
}

function splitLevel(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.wood)
  const gw = Math.max(8, Math.round(w * 0.45) & ~1)
  const gx = flip ? x + w - gw : x
  const lx = flip ? x : x + gw
  const lw = w - gw
  const lh = Math.min(room - 14, 9 + (s - 1) * 5 + (n > 2 ? 1 : 0))
  wall(a, lx, g - lh, lw, lh, SIDING, false)
  for (let j = g - lh + 2; j < g - 1; j += 2) a.hline(lx, j, lw - 1, SIDING[2])
  for (let k = 0; k * 5 + 4 < lh - 4; k++)
    a.rect(lx + 2, g - lh + 2 + k * 5, Math.max(3, lw - 5), 2, lit ? C.gold5 : C.blue3)
  slabRoof(a, lx - 1, g - lh - 3, lw + 2, 3, roof, 1, false)
  const half = (gw >> 1) + 1
  const gcx = gx + (gw >> 1) - 1
  const top = g - 6 - Math.ceil(half / 2) - 2
  const wy = gable(a, gcx, top, half, roof, WALL.white, 3, true)
  wall(a, gx, wy, gw, g - wy, WALL.white, false)
  garage(a, gx + 1, g, gw - 2, Math.min(g - wy - 1, 5), lit)
  a.rect(lx + (flip ? lw - 4 : 1), g - 5, 2, 5, C.tan1)
  const px = flip ? x + w + 2 : x - 3
  const ph = Math.min(room - 6, lh + 4)
  a.vline(px + 2, g - ph, ph, C.grey5)
  a.stamp(DISH, px, g - ph - 3, MARKS)
  return finish(a)
}

function bigScreen(a: Art, x: number, y: number, w: number, h: number, lit: boolean) {
  a.rect(x, y, w, h, C.grey1)
  a.rect(x + 1, y + 1, w - 2, h - 2, lit ? C.blue4 : C.blue3)
  const ey = y + (h >> 1)
  const ecx = x + (w >> 1)
  a.hline(ecx - 2, ey, 5, C.grey9)
    .hline(ecx - 1, ey - 1, 3, C.grey9)
    .hline(ecx - 1, ey + 1, 3, C.grey9)
  a.set(ecx, ey, C.blue1)
}

function camBlock(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wh = Math.min(room - 6, 9 + (s - 1) * 7 + n)
  wall(a, x, g - wh, w, wh, WATCH, false)
  for (let y = g - wh + 2; y < g - 6; y += 4)
    for (let i = x + 1; i < x + w - 2; i += 3) a.vline(i, y, 2, lit && (i + y) % 5 === 0 ? C.gold4 : C.grey2)
  const sw = Math.max(7, Math.min(15, Math.round(w * 0.5)))
  const sh = Math.max(5, Math.min(wh - 7, Math.round(sw * 0.6)))
  bigScreen(a, cx - (sw >> 1) + 1, g - wh + 2, sw, sh, lit)
  a.rect(cx - 1, g - 4, 4, 4, C.gold0).hline(cx - 2, g - 5, 6, C.grey7)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, ROOF.dark))
  for (let y = g - wh + 1; y < g - 4; y += 6) {
    a.stamp(CAM_L, x - 3, y, MARKS)
    a.stamp(CAM_R, x + w - 1, y, MARKS)
  }
  a.stamp(CAM_R, cx + 2, g - wh - 4, MARKS)
  return finish(a)
}

function camTower(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const tw = Math.max(8, Math.round(w * 0.6) & ~1)
  const tx = cx - (tw >> 1) + 1
  const mast = 6 + n
  const th = Math.min(room - mast - 4, 11 + (s - 1) * 8 + n * 2)
  wall(a, tx, g - th, tw, th, WATCH, false)
  for (let y = g - th + 2; y < g - 5; y += 3) a.hline(tx + 1, y, tw - 3, lit && y % 2 ? C.gold4 : C.grey3)
  const by = g - th + Math.round(th * 0.35)
  a.rect(tx - 1, by, tw + 2, 4, C.grey1)
    .hline(tx, by + 1, tw, lit ? C.blue5 : C.blue4)
    .hline(tx, by + 2, tw, C.blue3)
  for (let i = tx + 1; i < tx + tw - 1; i += 4) a.set(i, by + 1, C.grey9)
  a.rect(cx, g - 4, 2, 4, C.gold0)
  flatRoof(a, tx - 1, g - th - 2, tw + 2, 2, roofOf(look, ROOF.dark))
  a.vline(cx, g - th - mast - 1, mast, C.grey4).vline(cx + 1, g - th - mast - 1, mast, C.grey5)
  a.stamp(CAM_L, cx - 4, g - th - mast, MARKS).stamp(CAM_R, cx + 2, g - th - mast + 2, MARKS)
  a.stamp(CAM_L, cx - 4, g - th - mast + 4, MARKS)
  if (n > 1)
    for (const px of [x, x + w - 1]) {
      a.vline(px, g - 8, 8, C.grey4)
      a.stamp(px < cx ? CAM_L : CAM_R, px < cx ? px - 3 : px, g - 9, MARKS)
    }
  return finish(a)
}

function palm(a: Art, x: number, g: number, h: number) {
  for (let j = 0; j < h; j++) a.set(x + (j > h * 0.6 ? 1 : 0), g - 1 - j, j % 2 ? C.tan2 : C.tan1)
  const ty = g - h - 1
  const tx = x + 1
  a.hline(tx - 3, ty, 7, C.green3).hline(tx - 2, ty - 1, 5, C.green4)
  a.set(tx - 4, ty + 1, C.green2)
    .set(tx + 4, ty + 1, C.green2)
    .set(tx - 3, ty + 1, C.green3)
    .set(tx + 3, ty + 1, C.green3)
}

function compoundWall(
  a: Art,
  x: number,
  g: number,
  w: number,
  h: number,
  cx: number,
  lit: boolean,
  look: Look,
) {
  const [stripe] = accent(look)
  wall(a, x - 1, g - h, w + 2, h, CREAM, false)
  a.hline(x - 2, g - h - 1, w + 4, C.grey9).hline(x - 2, g - h, w + 4, C.tan4)
  a.hline(x, g - h + 2, w, stripe)
  const gw = 4
  a.rect(cx - 1, g - h + 2, gw, h - 2, C.gold0)
  for (let i = 0; i < gw; i += 2) a.vline(cx - 1 + i, g - h + 2, h - 2, C.grey6)
  a.rect(cx - 2, g - h - 2, 6, 2, C.grey8).hline(cx - 2, g - h - 3, 6, C.grey9)
  if (w >= 10) {
    const bx = cx + gw
    a.rect(bx, g - 6, 4, 6, C.grey9).rect(bx + 1, g - 5, 2, 2, lit ? C.gold5 : C.blue4)
    a.hline(bx - 1, g - 7, 6, C.grey6)
  }
  for (let i = 0; i < 6; i++) a.set(cx - 2 - i, g - 4, i % 2 ? C.red4 : C.grey9)
  a.vline(cx - 1, g - 4, 4, C.grey4)
}

function gatedTowers(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wl = Math.min(8, 5 + n)
  const k = n >= 3 ? 2 : 1
  const tw = n >= 3 ? 8 : 6
  const heights = [Math.min(room - 2, wl + 6 + s * 6 + n), Math.min(room - 6, wl + 3 + s * 4 + n)]
  for (let i = 0; i < k; i++) {
    const tx = k === 1 ? cx - (tw >> 1) + 1 : i === 0 ? x + 2 : x + w - tw - 2
    const th = heights[i]
    wall(a, tx, g - th, tw, th, AQUA, false)
    for (let y = g - th + 2; y < g - wl; y += 3) {
      a.hline(tx - 1, y, tw + 2, C.grey9)
      a.hline(tx + 1, y - 1, tw - 2, lit && (y + i) % 2 ? C.gold5 : C.blue2)
    }
    flatRoof(a, tx - 1, g - th - 2, tw + 2, 2, roofOf(look, [C.grey9, C.grey8, C.grey7, C.grey6]))
  }
  if (n > 1) {
    palm(a, x + (k === 1 ? 3 : (w >> 1) - 4), g - wl + 1, 5 + n)
    palm(a, x + w - (k === 1 ? 4 : (w >> 1) - 4) - 1, g - wl + 1, 4 + n)
  }
  compoundWall(a, x, g, w, wl, cx, lit, look)
  return finish(a)
}

function gatedVillas(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wl = Math.min(8, 5 + n)
  const vw = n >= 3 ? 12 : 8
  const k = n >= 3 ? 2 : 1
  for (let i = 0; i < k; i++) {
    const vx = k === 1 ? cx - (vw >> 1) + 1 : i === 0 ? x + 1 : x + w - vw - 1
    const vh = Math.min(room - 8, wl + 3 + s * 4 - i * 2)
    wall(a, vx, g - vh, vw, vh, WALL.white, false)
    for (let y = g - vh + 2; y < g - wl - 1; y += 4)
      for (let j = vx + 2; j + 2 < vx + vw; j += 4) a.rect(j, y, 2, 2, lit ? C.gold5 : C.blue4)
    slabRoof(a, vx - 2, g - vh - 4, vw + 4, 4, roofOf(look, ROOF.tile), 2)
  }
  palm(a, k === 1 ? x + 1 : cx, g - wl + 1, 6 + n)
  if (n > 2) palm(a, x + w - 3, g - wl + 1, 7 + n)
  compoundWall(a, x, g, w, wl, cx + (k === 1 ? 4 : 0), lit, look)
  return finish(a)
}

function screens(
  a: Art,
  x: number,
  y: number,
  w: number,
  h: number,
  lit: boolean,
  seed: number,
  door: number,
) {
  for (let j = 0; j + 2 <= h; j += 3)
    for (let i = 0; i + 3 <= w; i += 4) {
      if (y + j + 1 >= y + h - 5 && x + i + 2 >= door - 1 && x + i <= door + 2) continue
      const k = (i * 7 + j * 3 + seed) % GLOWS.length
      a.rect(x + i, y + j, 3, 2, lit ? GLOWS[k] : DIMS[k])
      a.set(x + i, y + j, lit ? C.grey9 : GLOWS[k])
    }
}

function screenHouse(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const roof = roofOf(look, ROOF.dark)
  const half = (w >> 1) + 1
  const shallow = n >= 4
  const gh = (shallow ? Math.ceil(half / 2) : half) + 2
  const wh = Math.min(room - gh - 6, 7 + (s - 1) * 6)
  const wy = gable(a, cx, g - wh - gh, half, roof, SHADOW, 3, shallow)
  wall(a, x, wy, w, g - wy, SHADOW, false)
  screens(a, x + 1, wy + 1, w - 2, g - wy - 2, lit, look.variant, cx)
  a.rect(cx, g - 5, 2, 5, C.gold0)
  a.vline(cx, g - wh - gh - 5, 5, C.grey5)
    .hline(cx - 1, g - wh - gh - 4, 3, C.grey5)
    .set(cx, g - wh - gh - 6, lit ? C.red4 : C.red3)
  return finish(a)
}

function feedBillboard(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, room } = ground(look)
  const wh = Math.min(room - 16, 6 + (s - 1) * 6)
  wall(a, x, g - wh, w, wh, SHADOW, false)
  screens(a, x + 1, g - wh + 1, w - 2, wh - 2, lit, look.variant + 3, cx)
  a.rect(cx, g - 4, 2, 4, C.gold0)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, ROOF.dark))
  const bw = Math.max(8, Math.min(w, 9 + n * 3))
  const bh = Math.max(6, Math.min(room - wh - 6, Math.round(bw * 0.6)))
  const bx = cx - (bw >> 1) + 1
  const by = g - wh - 4 - bh
  a.vline(bx + 2, by + bh, 2, C.grey3).vline(bx + bw - 3, by + bh, 2, C.grey3)
  a.rect(bx, by, bw, bh, C.grey1).rect(bx + 1, by + 1, bw - 2, bh - 2, lit ? C.plum5 : C.plum4)
  a.stamp(HEART, cx, by + (bh >> 1) - 1, { r: C.red4 })
  a.hline(bx + 2, by + bh - 2, bw - 4, lit ? C.grey9 : C.plum3)
  return finish(a)
}

function laundry(a: Art, x: number, y: number, w: number) {
  a.hline(x, y, w, C.grey7)
  const cols = [C.red3, C.blue4, C.gold4, C.grey9, C.green3]
  for (let i = 1; i < w - 1; i += 3) a.vline(x + i, y + 1, 2, cols[(i + x) % cols.length])
}

function boardedFactory(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const roof = roofOf(look, ROOF.dark)
  const doorX = flip ? x + w - 5 : x + 2
  const teeth = Math.max(1, Math.floor(w / 7))
  const tw = Math.floor(w / teeth)
  const th = 3
  const wh = Math.min(room - th - 12, 7 + (s - 1) * 6)
  wall(a, x, g - wh, w, wh, WALL.darkBrick, false)
  for (let t = 0; t < teeth; t++) {
    const tx = x + t * tw
    for (let i = 0; i < tw; i++) {
      const hgt = Math.round(((tw - i) * th) / tw) + 1
      for (let j = 0; j < hgt; j++) a.set(tx + i, g - wh - 1 - j, j === hgt - 1 ? roof[0] : roof[2])
    }
    a.vline(tx, g - wh - th - 1, th + 1, t % 2 ? C.gold0 : C.blue2)
    a.vline(tx + 1, g - wh - th, th, t % 2 ? C.tan2 : C.blue3)
  }
  for (let k = 0; k < s; k++) {
    const wy = g - wh + 2 + k * 6
    for (let i = 2, m = 0; i + 4 < w; i += 6, m++) {
      const lid = (m + k + look.variant) % 4 === 1
      if (wy + 3 > g - 1) continue
      if (wy + 2 >= g - 5 && x + i + 2 >= doorX - 1 && x + i <= doorX + 3) continue
      if (lid) a.rect(x + i, wy, 3, 3, lit ? C.gold5 : C.gold3).hline(x + i, wy, 3, C.red3)
      else {
        a.rect(x + i, wy, 3, 3, C.gold0)
        a.hline(x + i, wy + 1, 3, C.tan2).set(x + i, wy, C.tan1)
      }
    }
  }
  const chx = flip ? x + 2 : x + w - 5
  const chh = Math.min(room - 2, wh + th + 5 + s * 2)
  a.rect(chx, g - chh, 3, chh - wh, C.red3)
    .vline(chx + 2, g - chh, chh - wh, C.red2)
    .hline(chx, g - chh, 3, C.red4)
  a.rect(doorX, g - 5, 3, 5, C.gold0)
  if (n > 1) {
    const lx = flip ? x - 6 : x + w + 5
    a.vline(lx, g - 6, 6, C.tan1)
    laundry(a, flip ? lx : lx - 8, g - 6, 9)
  }
  return finish(a)
}

function millHouse(look: Look): Art {
  const { a, w, x, g, cx, s, lit, flip, room } = ground(look)
  const floors = s + 1
  const tank = 8
  const wh = Math.min(room - tank - 4, floors * 6 + 1)
  wall(a, x, g - wh, w, wh, WALL.brick, false)
  for (let k = 0; k < floors; k++) {
    const wy = g - wh + 2 + k * 6
    if (wy + 4 > g - 1) break
    for (let i = 2, m = 0; i + 3 < w; i += 5, m++) {
      if (wy + 3 >= g - 5 && x + i + 2 >= cx - 1 && x + i <= cx + 3) continue
      const kind = (m * 3 + k + look.variant) % 5
      a.rect(x + i, wy, 3, 4, kind === 0 ? (lit ? C.gold5 : C.gold3) : C.gold0).hline(
        x + i,
        wy - 1,
        3,
        C.red2,
      )
      if (kind === 1 || kind === 3) a.hline(x + i, wy + 1, 3, C.tan2).hline(x + i, wy + 3, 3, C.tan1)
      if (kind === 2) a.set(x + i + 1, wy + 2, C.blue2)
    }
    if (k % 2 === 0 && k < floors - 1) laundry(a, x + 1, wy + 4, w - 2)
  }
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, ROOF.dark))
  const tx = flip ? x + 2 : x + w - 8
  a.vline(tx, g - wh - 4, 2, C.tan0).vline(tx + 5, g - wh - 4, 2, C.tan0)
  a.rect(tx - 1, g - wh - tank, 7, 4, C.tan2).vline(tx + 5, g - wh - tank, 4, C.tan1)
  for (let i = 0; i < 7; i += 2) a.vline(tx - 1 + i, g - wh - tank, 4, C.tan3)
  a.hline(tx, g - wh - tank - 1, 5, C.grey4).set(tx + 2, g - wh - tank - 2, C.grey4)
  a.rect(cx, g - 5, 3, 5, C.gold0).hline(cx, g - 3, 3, C.tan2)
  return finish(a)
}

function fan(a: Art, x: number, y: number) {
  a.rect(x, y, 5, 2, C.grey5).hline(x, y, 5, C.grey6)
  a.hline(x + 1, y - 1, 3, C.grey2).set(x + 2, y - 1, C.grey5)
}

function finHall(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const wh = Math.min(room - 8, 7 + (s - 1) * 6)
  wall(a, x, g - wh, w, wh, RACK, false)
  for (let i = 1; i < w - 1; i += 2) a.vline(x + i, g - wh + 1, wh - 4, C.grey5)
  a.hline(x, g - 3, w, C.grey2)
  for (let i = 2; i < w - 2; i += 3) a.set(x + i, g - 2, (i + look.variant) % 4 ? C.green5 : C.green3)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, [C.grey5, C.grey4, C.grey3, C.grey2]))
  for (let i = 1; i + 5 <= w; i += 7) fan(a, x + i, g - wh - 4)
  const dx = flip ? x + w - 5 : x + 2
  a.rect(dx, g - 6, 3, 6, C.grey1).set(dx + 3, g - 4, lit ? C.red4 : C.green5)
  if (n > 2) a.rect(flip ? x - 3 : x + w, g - 6, 3, 6, C.grey3).hline(flip ? x - 3 : x + w, g - 6, 3, C.grey5)
  return finish(a)
}

function chillerCube(look: Look): Art {
  const { a, n, w, g, cx, s, lit, room } = ground(look)
  const bw = Math.max(10, n > 1 ? w - 4 : w)
  const bx = cx - (bw >> 1) + 1
  const mast = 5 + n
  const wh = Math.min(room - mast - 6, 10 + (s - 1) * 7 + n)
  wall(a, bx, g - wh, bw, wh, [C.grey3, C.grey2, C.grey1, C.grey0], false)
  for (let y = g - wh + 2; y < g - 4; y += 2) a.hline(bx + 1, y, bw - 3, C.grey3)
  for (let y = g - wh + 3; y < g - 5; y += 4) a.set(bx + 2 + ((y + look.variant) % 5), y, C.green5)
  flatRoof(a, bx - 1, g - wh - 1, bw + 2, 1, roofOf(look, RACK))
  const uw = Math.max(5, Math.round(bw * 0.35))
  for (const ux of [bx + 1, bx + bw - uw - 1]) {
    a.rect(ux, g - wh - 4, uw, 4, C.grey6).hline(ux, g - wh - 4, uw, C.grey7)
    for (let i = ux + 1; i < ux + uw - 1; i += 2) a.vline(i, g - wh - 3, 3, C.grey4)
  }
  a.vline(cx + 1, g - wh - mast - 4, mast + 4, C.grey5).set(cx + 1, g - wh - mast - 5, lit ? C.red4 : C.red3)
  a.hline(cx, g - wh - mast - 1, 3, C.grey5)
  a.rect(cx, g - 5, 3, 5, C.grey0).set(cx + 3, g - 3, C.blue5)
  return finish(a)
}

function blinds(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 4, 3, C.grey6).hline(x, y + 1, 4, C.grey8)
  if (lit) a.set(x + 1, y + 2, C.blue5).set(x + 2, y + 2, C.blue4)
}

function hatch(a: Art, x: number, y: number) {
  a.rect(x, y, 2, 2, C.grey5)
    .set(x, y, C.grey7)
    .set(x + 1, y + 1, C.gold3)
}

function parcels(a: Art, x: number, g: number) {
  a.rect(x, g - 2, 3, 2, C.tan3).set(x + 1, g - 2, C.tan5)
  a.rect(x + 1, g - 4, 2, 2, C.tan4).set(x + 1, g - 4, C.tan5)
}

function sealedFlats(look: Look): Art {
  const { a, n, w, x, g, cx, s, lit, flip, room } = ground(look)
  const floors = s + (n > 2 ? 1 : 0)
  const wh = Math.min(room - 10, floors * 6 + 2)
  wall(a, x, g - wh, w, wh, SEALED, false)
  for (let k = 0; k < floors; k++) {
    const wy = g - wh + 2 + k * 6
    if (wy + 3 > g - 2) break
    for (let i = 1; i + 7 <= w; i += 8) {
      if (wy + 2 >= g - 5 && x + i + 6 >= cx - 1 && x + i <= cx + 2) continue
      blinds(a, x + i, wy, lit)
      hatch(a, x + i + 5, wy + 1)
    }
  }
  a.rect(cx, g - 5, 2, 5, C.grey3)
  parcels(a, flip ? cx - 4 : cx + 3, g)
  flatRoof(a, x - 1, g - wh - 2, w + 2, 2, roofOf(look, ROOF.stone))
  const dx = flip ? x + 2 : x + w - 6
  const dy = g - wh - 8
  a.hline(dx, dy, 5, C.grey2)
    .set(dx, dy - 1, C.grey5)
    .set(dx + 4, dy - 1, C.grey5)
  a.vline(dx + 2, dy + 1, 2, C.grey4).rect(dx + 1, dy + 3, 3, 2, C.tan3)
  return finish(a)
}

function podStack(look: Look): Art {
  const { a, n, w, x, g, s, lit, flip, room } = ground(look)
  const pw = n >= 3 ? 10 : 8
  const ph = 5
  const levels = Math.min(s + 1, Math.floor((room - 4) / ph))
  for (let L = 0; L < levels; L++) {
    const count = Math.max(1, Math.floor((w - (L % 2) * 3) / (pw + 1)))
    const off = x + (L % 2 ? (flip ? 0 : 3) : 0)
    for (let i = 0; i < count; i++) {
      const px = off + i * (pw + 1)
      const py = g - (L + 1) * ph
      wall(a, px, py, pw, ph, SEALED, false)
      a.hline(px, py, pw, roofOf(look, SEALED)[0]).hline(px, py + ph - 1, pw, roofOf(look, SEALED)[2])
      a.stamp(rows('port', '.oo.', 'owxo', '.oo.'), px + 1, py + 1, {
        o: C.grey6,
        w: lit ? C.blue5 : C.grey8,
        x: lit ? C.blue4 : C.grey7,
      })
      hatch(a, px + pw - 3, py + 2)
    }
  }
  const tx = flip ? x + w + 1 : x - 3
  const top = g - levels * ph - 2
  a.rect(tx, top, 2, g - top, C.grey7).vline(tx + 1, top, g - top, C.grey6)
  a.hline(tx - 1, top - 1, 4, C.grey5)
  parcels(a, flip ? tx - 4 : tx + 2, g)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  garage_age: (look) => pick(look, [ranch, splitLevel])(look),
  watched_cities: (look) => pick(look, [camBlock, camTower])(look),
  gated_towers: (look) => pick(look, [gatedTowers, gatedVillas])(look),
  feed_cults: (look) => pick(look, [screenHouse, feedBillboard])(look),
  rust_belt: (look) => pick(look, [boardedFactory, millHouse])(look),
  server_farms: (look) => pick(look, [finHall, chillerCube])(look),
  the_lonely: (look) => pick(look, [sealedFlats, podStack])(look),
}
