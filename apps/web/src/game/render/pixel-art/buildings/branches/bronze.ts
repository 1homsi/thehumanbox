import { Art, C, WALL, finish, gable, isLit, rows, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { MUD, earlyRoof } from '../homes-early.ts'
import { accent, side } from '../homes.ts'
import { spread } from '../house-forms.ts'
import { cone, dome, drum } from '../shapes.ts'
import type { EraHome } from '../home-by-era.ts'

const span = (look: Look) => Math.min(5, Math.max(1, look.fw))
const pick = <T>(look: Look, forms: readonly T[]): T => forms[look.variant % forms.length]

const PALE: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const FELT: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const CHAR: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]

function ground(look: Look) {
  const n = span(look)
  const w = n * 8 - 2
  const a = new Art(w + 16, n * 8 + 36)
  const x = 8
  return { a, n, w, x, g: a.h - 2, cx: x + (w >> 1) - 1 }
}

function mudBlock(a: Art, x: number, y: number, w: number, h: number) {
  a.rect(x, y, w, h, MUD[0])
  a.vline(x + w - 1, y, h, MUD[1])
  a.hline(x, y, w, C.tan5)
  if (h >= 5) a.hline(x, y + 1, w, C.blue3).set(x + w - 1, y + 1, C.blue2)
  a.hline(x, y + h - 1, w, MUD[2])
}

const PALM = rows('palm', '.NN.NN.', 'N.nNn.n', 'n..n..m')

function palm(a: Art, x: number, y: number, h: number) {
  for (let j = 1; j <= h; j++) a.set(x, y - j, j % 2 ? C.tan2 : C.tan1)
  a.stamp(PALM, x - 3, y - h - 3, { n: C.green2, N: C.green3, m: C.green1 })
}

function pool(a: Art, x: number, g: number, w: number) {
  if (w < 3) return
  a.hline(x, g - 3, w, C.tan5)
  a.hline(x, g - 2, w, C.blue4).hline(x, g - 1, w, C.blue3)
  a.set(x + 1, g - 2, C.blue5).set(x + w - 2, g - 1, C.blue2)
  a.vline(x, g - 2, 2, C.tan4).vline(x + w - 1, g - 2, 2, C.tan3)
}

function poolCourt(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const ww = Math.max(3, Math.round(w * 0.32))
  const tallH = 5 + n * 2
  const lowH = 3 + n
  const backH = 2 + n
  const flip = side(look) === 0
  const tx = flip ? x + w - ww : x
  const lx = flip ? x : x + w - ww
  a.rect(x, g - backH, w, backH, MUD[1]).hline(x, g - backH, w, MUD[0])
  if (n > 1) palm(a, x + (w >> 1) + (flip ? -2 : 1), g - backH, 3 + n)
  mudBlock(a, tx, g - tallH, ww, tallH)
  mudBlock(a, lx, g - lowH, ww, lowH)
  const dw = ww >= 6 ? 2 : 1
  a.rect(tx + ((ww - dw) >> 1), g - Math.min(4, tallH - 3), dw, Math.min(4, tallH - 3), C.gold0)
  if (tallH >= 9) a.set(tx + (ww >> 1), g - tallH + 3, lit ? C.gold5 : C.gold0)
  a.set(lx + (ww >> 1), g - lowH + 2, lit ? C.gold4 : C.gold0)
  pool(a, x + ww, g, w - ww * 2)
  return finish(a)
}

function poolPalace(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const bh = 5 + n
  const bx = x + 2
  const bw = w - 4
  const uw = Math.max(2, (bw >> 1) & ~1)
  const uh = 2 + n
  if (n > 1) {
    palm(a, x, g - 2, bh + 1)
    palm(a, x + w - 1, g - 2, bh - 1)
  }
  mudBlock(a, cx - (uw >> 1) + 1, g - bh - uh, uw, uh + 1)
  mudBlock(a, bx, g - bh, bw, bh)
  a.set(cx, g - bh - uh + 2, lit ? C.gold5 : C.gold0).set(cx + 1, g - bh - uh + 2, lit ? C.gold4 : C.gold0)
  const dw = n >= 3 ? 4 : 2
  a.rect(cx - (dw >> 1) + 1, g - bh + 3, dw, bh - 3, C.gold0)
  a.hline(cx - (dw >> 1), g - bh + 2, dw + 2, C.gold3)
  const pw = Math.max(0, Math.round(w * 0.4))
  const px = cx - (pw >> 1) + 1
  if (n > 1) {
    a.rect(x, g - 3, px - x - 1, 3, MUD[1]).hline(x, g - 3, px - x - 1, C.tan5)
    a.rect(px + pw + 1, g - 3, x + w - px - pw - 1, 3, MUD[2]).hline(
      px + pw + 1,
      g - 3,
      x + w - px - pw - 1,
      C.tan5,
    )
    pool(a, px, g, pw)
  }
  return finish(a)
}

function ringDoor(a: Art, x: number, g: number, w: number, h: number) {
  a.rect(x, g - h, w, h, C.gold1)
  a.vline(x - 1, g - h, h, C.tan1).vline(x + w, g - h, h, C.tan1)
  a.hline(x - 1, g - h - 1, w + 2, C.tan2)
  const rx = x + ((w - 1) >> 1)
  const ry = g - Math.max(2, h >> 1) - 1
  a.set(rx, ry, C.gold5)
  if (w >= 3)
    a.set(rx + 1, ry, C.gold4)
      .set(rx, ry + 1, C.gold4)
      .set(rx + 1, ry + 1, C.gold3)
}

function turfLonghouse(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const rh = 4 + n
  const wh = n >= 3 ? 3 : 2
  wall(a, x + 1, g - wh, w - 2, wh, WALL.darkStone, false)
  for (let i = -1; i <= w; i++) {
    const t = (i + 1) / (w + 1)
    const bow = Math.round(Math.sin(t * Math.PI) * n)
    const end = i < 1 || i > w - 2 ? 1 : 0
    const top = g - wh - rh + n - bow + end
    for (let y = top; y < g - wh; y++) {
      let c: number = y === top ? C.green4 : y < top + 3 ? C.green3 : C.green2
      if (i >= w - 2) c = y === top ? C.green3 : C.green2
      if (y === g - wh - 1) c = C.green1
      a.set(x + i, y, c)
    }
    if (i > 2 && i < w - 3 && i % 4 === 1) a.set(x + i, top - 1, C.green3)
  }
  const dw = n >= 3 ? 4 : n === 2 ? 3 : 2
  ringDoor(a, cx - (dw >> 1) + 1, g, dw, wh + 2)
  if (n > 1) {
    const bx = side(look) ? x + 3 : x + w - 9
    a.set(bx, g - wh, C.red5)
      .set(bx + 2, g - wh, C.gold4)
      .set(bx + 4, g - wh, C.red5)
      .set(bx + 2, g - wh + 1, C.red5)
  }
  return finish(a)
}

function turfGable(look: Look): Art {
  const { a, n, w, g, cx } = ground(look)
  const half = (w >> 1) + 1
  const top = g - half - 2
  gable(a, cx, top, half, WALL.turf, WALL.wood, 3, false, 1)
  for (let d = 2; d < half - 2; d += 2) {
    for (let y = top + d + 4; y < g; y++) a.set(cx - d, y, C.tan2).set(cx + 1 + d, y, C.tan1)
  }
  for (let d = 3; d < half; d += 4) a.set(cx - d, top + d - 1, C.green3)
  a.set(cx - 1, top - 1, C.tan1)
    .set(cx - 2, top - 2, C.tan1)
    .set(cx + 2, top - 1, C.tan1)
    .set(cx + 3, top - 2, C.tan1)
  a.set(cx - half + 1, g - 1, C.grey6).set(cx + half, g - 1, C.grey5)
  const dw = n >= 3 ? 4 : n === 2 ? 3 : 2
  ringDoor(a, cx - (dw >> 1) + 1, g, dw, Math.min(6, 2 + n))
  if (n > 2) a.set(cx, top + 6, C.red5).set(cx + 1, top + 6, C.gold4)
  return finish(a)
}

const POST: readonly (readonly [number, number])[] = [
  [C.tan2, C.tan1],
  [C.tan2, C.tan1],
  [C.red3, C.red2],
  [C.tan2, C.tan1],
  [C.green3, C.green2],
  [C.tan5, C.tan4],
]

function carvedPost(a: Art, x: number, g: number, h: number) {
  for (let j = 0; j < h; j++) {
    const [lit, shade] = POST[j % POST.length]
    a.set(x, g - 1 - j, lit).set(x + 1, g - 1 - j, shade)
  }
  a.hline(x - 1, g - h - 1, 4, C.tan1)
  a.set(x, g - h - 2, C.tan3).set(x + 1, g - h - 2, C.gold0)
  a.set(x, g - h - 3, C.red3).set(x + 1, g - h - 3, C.red2)
}

function carvedHall(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const roof = earlyRoof(look)
  const bw = Math.max(4, w - 6)
  const bx = cx - (bw >> 1) + 1
  const half = (bw >> 1) + 1
  const wh = 3 + n
  const top = g - wh - half - 2
  const wy = gable(a, cx, top, half, roof, WALL.wood, 3, false, 2)
  wall(a, bx, wy, bw, wh, WALL.wood, false)
  for (let y = wy + 1; y < g - 1; y += 2) a.hline(bx, y, bw - 1, WALL.wood[1])
  const dw = n >= 3 ? 4 : 2
  a.rect(cx - (dw >> 1) + 1, g - wh + 1, dw, wh - 1, C.gold0)
  a.hline(cx - (dw >> 1), g - wh, dw + 2, C.red3)
  if (n > 1) a.set(cx, wy - 3, C.red3).set(cx + 1, wy - 3, C.gold4)
  a.set(cx - 1, top - 1, C.tan1)
    .set(cx - 2, top - 2, C.red3)
    .set(cx + 2, top - 1, C.tan1)
    .set(cx + 3, top - 2, C.red2)
  if (n > 1) {
    carvedPost(a, x - 1, g, wh + 3 + n)
    carvedPost(a, x + w - 1, g, wh + 3 + n)
  }
  return finish(a)
}

function porchHall(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const roof = earlyRoof(look)
  const rh = 3 + n
  const wh = 4 + n
  const flip = side(look) === 0
  const bw = n > 1 ? w - 3 : w
  const bx = flip || n === 1 ? x : x + 3
  wall(a, bx, g - wh, bw, wh, WALL.wood)
  for (let y = g - wh + 2; y < g - 1; y += 2) a.hline(bx, y, bw - 1, WALL.wood[1])
  slabRoof(a, bx - 1, g - wh - rh, bw + 2, rh, roof, 1)
  const posts = spread(bx, bw, n + 1, 1)
  const door = posts[flip ? 0 : posts.length - 2]
  if (posts.length > 1) a.rect(door + 2, g - wh + 2, Math.max(1, posts[1] - posts[0] - 3), wh - 2, C.gold0)
  for (const px of posts)
    for (let j = 0; j < wh; j++) a.set(px, g - 1 - j, POST[(j + 2) % POST.length][j % 2 ? 1 : 0])
  if (n > 1) carvedPost(a, flip ? x + w - 2 : x, g, wh + rh + 1)
  return finish(a)
}

function hullHouse(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const [stripe, stripeShade] = accent(look)
  const H = 3 + n * 2
  const base = n >= 2 ? 3 : 1
  wall(a, x + 2, g - base, w - 4, base, WALL.darkStone, false)
  for (let i = -1; i <= w; i++) {
    const u = Math.abs(((i + 0.5) / w) * 2 - 1)
    const hgt = Math.max(1, Math.round(H * (1 - Math.min(1, u) ** 4)))
    const dark = i > w * 0.75
    for (let j = 0; j < hgt; j++) {
      const k = hgt - 1 - j
      let c: number = k % 2 ? (dark ? C.tan2 : C.tan3) : dark ? C.tan1 : C.tan2
      if (k === 0) c = C.tan1
      else if (k === 1 && !dark) c = C.tan4
      if (j === 0) c = dark ? stripeShade : stripe
      a.set(x + i, g - base - 1 - j, c)
    }
    if (i < 1 || i > w - 2) a.vline(x + i, g - base, base, i < 1 ? C.tan2 : C.tan1)
  }
  a.set(x - 2, g - base, C.tan1).set(x + w + 1, g - base, C.tan0)
  const dw = n >= 3 ? 3 : 2
  const dh = Math.min(H + base - 3, base + 3)
  a.rect(cx - (dw >> 1) + 1, g - dh, dw, dh, C.gold0).hline(cx - (dw >> 1), g - dh - 1, dw + 2, C.tan1)
  if (n > 1) {
    const ex = side(look) ? x + 3 : x + w - 5
    a.set(ex, g - base - 3, C.grey9).set(ex + 1, g - base - 3, C.blue1)
    const wx = side(look) ? x + w - 7 : x + 5
    a.set(wx, g - 2, lit ? C.gold5 : C.gold0).set(wx + 1, g - 2, lit ? C.gold4 : C.gold0)
  }
  return finish(a)
}

function bowHouse(look: Look): Art {
  const { a, n, w, g, cx } = ground(look)
  const lit = isLit(look)
  const [stripe, stripeShade] = accent(look)
  const bw = Math.max(6, w - (n >= 3 ? 6 : 2))
  const base = n >= 2 ? 3 : 1
  const H = Math.min(bw, 6 + n * 3)
  const top = g - base - H
  wall(a, cx - (bw >> 1) + 2, g - base, bw - 2, base, WALL.darkStone, false)
  for (let j = 0; j < H; j++) {
    const t = (j + 1) / H
    const hw = Math.max(1, Math.round((bw / 2) * Math.sqrt(1 - (1 - t) * (1 - t))))
    for (let i = -hw + 1; i <= hw; i++) {
      const k = hw - Math.abs(i - 0.5)
      let c: number = i <= 0 ? C.tan3 : C.tan2
      if (k % 3 < 1) c = i <= 0 ? C.tan2 : C.tan1
      if (i >= hw) c = C.tan1
      if (j === H - 1) c = i <= 0 ? stripe : stripeShade
      a.set(cx + i, top + j, c)
    }
  }
  a.vline(cx, top - 2, H + 2, C.tan1).vline(cx + 1, top - 2, H + 2, C.gold1)
  a.set(cx, top - 3, C.red3)
    .set(cx + 1, top - 3, C.red2)
    .set(cx - 1, top - 2, C.tan1)
  const dw = n >= 3 ? 3 : 2
  a.rect(cx - dw - 1, g - base - 2, dw, base + 2, C.gold0)
  if (n > 1) a.rect(cx + 3, g - base - 4, 2, 2, lit ? C.gold5 : C.gold0)
  return finish(a)
}

function chimney(a: Art, x: number, g: number, w: number, h: number, lit: boolean) {
  a.rect(x, g - h, w, h, C.grey6).vline(x + w - 1, g - h, h, C.grey5)
  a.vline(x, g - h, h, C.grey7)
  a.rect(x - 1, g - 3, w + 2, 3, C.grey6).hline(x - 1, g - 3, w + 2, C.grey7)
  a.hline(x, g - h, w, C.grey2).hline(x, g - h + 1, w, C.grey4)
  a.set(x + (w >> 1), g - h, lit ? C.gold5 : C.red3)
  a.set(x + (w >> 1), g - h - 1, C.grey4).set(x + (w >> 1) + 1, g - h - 2, C.grey5)
  a.set(x + (w >> 1), g - 2, lit ? C.gold5 : C.red4).set(x + (w >> 1), g - 1, C.red3)
}

function terraces(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const flip = side(look) === 0
  const tiers = n >= 2 ? 3 : 2
  const th = 2 + n
  for (let k = 0; k < tiers; k++) {
    const tw = Math.max(3, Math.round(w * [0.78, 0.55, 0.32][k]))
    const tx = flip ? x + w - tw : x
    const y = g - (k + 1) * th
    wall(a, tx, y, tw, th, WALL.stone, false)
    a.hline(tx, y, tw, C.grey9)
    const dx = flip ? tx + 1 : tx + tw - 3
    a.rect(dx, y + 2, 2, th - 2, C.gold0)
    if (tw >= 9) a.set(flip ? tx + tw - 3 : tx + 2, y + 2, lit ? C.gold5 : C.grey4)
  }
  const cw = n >= 3 ? 3 : 2
  chimney(a, flip ? x + 1 : x + w - cw - 1, g, cw, tiers * th + 3, lit)
  return finish(a)
}

function smelterMound(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const th = 3 + n
  const tw = Math.max(4, Math.round(w * 0.6) & ~1)
  const cw = n >= 3 ? 4 : 2
  chimney(a, cx - (cw >> 1) + 1, g - th * 2 + 1, cw, th + 4, lit)
  wall(a, cx - (tw >> 1) + 1, g - th * 2 + 1, tw, th, WALL.stone, false)
  a.hline(cx - (tw >> 1) + 1, g - th * 2 + 1, tw, C.grey9)
  wall(a, x, g - th, w, th, WALL.darkStone, false)
  a.hline(x, g - th, w, C.grey8)
  const mw = n >= 3 ? 4 : 2
  a.rect(cx - (mw >> 1) + 1, g - th + 2, mw, th - 2, C.gold0)
  a.hline(cx - (mw >> 1) + 1, g - 1, mw, lit ? C.gold4 : C.red3)
  a.hline(cx - (mw >> 1) + 1, g - 2, mw, lit ? C.red4 : C.red2)
  a.hline(cx - (mw >> 1), g - th + 1, mw + 2, C.grey9)
  if (n > 1) {
    const sx = side(look) ? x + 1 : x + w - 4
    a.hline(sx, g - 1, 3, C.grey3)
      .set(sx + 1, g - 2, C.grey3)
      .set(sx, g - 1, C.grey4)
    a.set(cx + (side(look) ? 3 : -2), g - th * 2 + 3, lit ? C.gold5 : C.grey4)
  }
  return finish(a)
}

function wheel(a: Art, cx: number, cy: number, r: number, spoked: boolean) {
  for (let dy = -r; dy <= r; dy++)
    for (let dx = -r; dx <= r; dx++) {
      const d = dx * dx + dy * dy
      if (d > r * r + 1) continue
      const rim = d > (r - 1) * (r - 1)
      let c: number = dx + dy <= 0 ? C.tan2 : C.tan1
      if (!rim) c = dx === 0 && dy === 0 ? C.gold3 : !spoked || dx === 0 || dy === 0 ? C.tan3 : C.gold0
      a.set(cx + dx, cy + dy, c)
    }
}

function wagonBed(a: Art, look: Look, x: number, g: number, w: number, r: number, spoked: boolean) {
  const bed = g - r - 2
  a.hline(x, bed, w, C.tan2).hline(x, bed + 1, w, C.tan1)
  const out = side(look) === 0
  for (let i = 1; i <= 5; i++) a.set(out ? x + w - 1 + i : x - i, bed + 1 + (i >> 1), C.tan1)
  wheel(a, x + r + 1, g - 1 - r, r, spoked)
  wheel(a, x + w - r - 2, g - 1 - r, r, spoked)
  return bed
}

function feltWagon(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const [band] = accent(look)
  const r = n >= 3 ? 3 : n === 2 ? 2 : 1
  const bed = g - r - 2
  const ch = 4 + n
  const cw = w - 2
  for (let j = 0; j < ch; j++) {
    const inset = j === 0 ? 2 : j === 1 ? 1 : 0
    for (let i = inset; i < cw - inset; i++) {
      let c: number = j === 0 ? FELT[0] : FELT[1]
      if (i >= cw - 2 - inset) c = FELT[2]
      else if (i % 4 === 3 && j > 0) c = FELT[2]
      if (j === ch - 1) c = FELT[3]
      if (j === (ch >> 1) + 1) c = band
      a.set(x + 1 + i, bed - ch + j, c)
    }
  }
  const dx = side(look) === 0 ? x + cw - 3 : x + 3
  a.rect(dx, bed - ch + 3, 2, ch - 3, C.gold0)
  wagonBed(a, look, x, g, w, r, true)
  return finish(a)
}

function tentWagon(look: Look): Art {
  const { a, n, w, x, g, cx } = ground(look)
  const lit = isLit(look)
  const [band, bandShade] = accent(look)
  const r = n >= 3 ? 3 : n === 2 ? 2 : 1
  const bed = g - r - 2
  const ch = 5 + n
  const wh = n >= 3 ? 3 : 2
  const cw = w - 4
  a.rect(x + 2, bed - wh, cw, wh, FELT[1]).rect(x + cw, bed - wh, 2, wh, FELT[2])
  a.hline(x + 2, bed - wh, cw, band)
  for (let i = 1; i < cw - 1; i += 2) a.set(x + 2 + i, bed - 1, C.tan3)
  cone(a, cx, bed - wh - ch, cw + 2, ch, FELT, 2, false)
  a.rect(cx, bed - wh + 1, 2, wh - 1, lit ? C.gold4 : C.gold0)
  a.vline(cx, bed - wh - ch - 4, 4, C.tan1)
  a.hline(cx + 1, bed - wh - ch - 4, 3, band).hline(cx + 1, bed - wh - ch - 3, 2, bandShade)
  wagonBed(a, look, x, g, w, r, false)
  return finish(a)
}

function crack(a: Art, x: number, y: number, n: number, c: number) {
  let cx = x
  for (let j = 0; j < n; j++) {
    cx += [0, 1, 0, -1, -1, 0, 1, 1][j % 8]
    a.set(cx, y + j, c)
    if (j % 4 === 2) a.set(cx + 1, y + j, c)
  }
}

function paleBlock(a: Art, x: number, y: number, w: number, h: number, notchRight: boolean) {
  a.rect(x, y, w, h, PALE[0])
  a.vline(x + w - 1, y, h, PALE[1])
  a.hline(x, y, w, C.grey8)
  a.hline(x, y + h - 1, w, PALE[2])
  for (let k = 0; k < Math.min(3, h - 2, w - 2); k++) {
    const len = 3 - k
    a.rect(notchRight ? x + w - len : x, y + k, len, 1, 0)
  }
}

function droughtHouse(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const hw = Math.max(4, Math.round(w * 0.58))
  const hx = flip ? x + w - hw : x
  const hh = 6 + n
  paleBlock(a, hx, g - hh, hw, hh, flip)
  crack(a, hx + Math.round(hw * 0.4), g - hh + 1, hh - 2, C.tan1)
  for (let i = 2; i < hw - 3; i += 3) a.set(hx + i + (flip ? 0 : 2), g - hh + 1, C.tan2)
  if (hw >= 8) crack(a, hx + hw - 3, g - 4, 3, C.tan2)
  a.rect(flip ? hx + 1 : hx + hw - 3, g - 5, 2, 5, C.gold0)
  a.set(flip ? hx + hw - 3 : hx + 2, g - hh + 3, C.gold0)
  if (n > 1) {
    const r = n >= 3 ? 4 : 3
    const gcx = flip ? x + r - 1 : x + w - r - 1
    const gh = n
    a.rect(gcx - r + 1, g - gh, r * 2, gh, PALE[1]).rect(gcx + r - 2, g - gh, 2, gh, PALE[2])
    dome(a, gcx, g - gh - r, r, PALE)
    a.hline(gcx, g - gh - r, 2, C.gold0)
    a.rect(gcx, g - gh - 1, 2, 2, C.gold0)
    crack(a, gcx - 2, g - gh - r + 2, r, C.tan1)
    const mid = flip ? gcx + r + 2 : gcx - r - 2
    a.set(mid, g - 1, C.tan1)
      .set(mid, g - 2, C.tan1)
      .set(mid - 1, g - 3, C.tan1)
      .set(mid + 1, g - 3, C.tan0)
  }
  return finish(a)
}

function emptyGranary(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const flip = side(look) === 0
  const tw = 4 + n
  const th = 6 + n * 2
  const tx = flip ? x + 1 : x + w - tw - 1
  const hw = Math.max(3, w - tw - 3)
  const hx = flip ? x + w - hw : x
  const hh = 3 + n
  if (n > 1) {
    paleBlock(a, hx, g - hh, hw, hh, !flip)
    crack(a, hx + (hw >> 1), g - hh + 1, hh - 2, C.tan1)
    a.rect(flip ? hx + hw - 3 : hx + 1, g - 3, 2, 3, C.gold0)
  }
  drum(a, tx, g - th, tw, th, PALE)
  a.hline(tx, g - th, tw, C.gold0)
  const peak = (tw >> 1) + 1
  for (let d = 0; d < peak; d++) {
    a.set(tx + d, g - th - 1 - d, C.tan1).set(tx + tw - 1 - d, g - th - 1 - d, C.tan0)
  }
  a.set(tx + (tw >> 1), g - th - peak - 1, C.tan1)
  a.rect(tx + (tw >> 1) - 1, g - th + 3, 2, 2, C.gold0)
  crack(a, tx + 1, g - th + 5, Math.max(2, th - 7), C.tan1)
  const lx = flip ? tx + tw : tx - 3
  if (n > 1)
    for (let j = 0; j < th - 4; j++) {
      a.set(lx, g - 1 - j, C.tan2).set(lx + 2, g - 1 - j, C.tan2)
      if (j % 2 === 1) a.set(lx + 1, g - 1 - j, C.tan1)
    }
  return finish(a)
}

const JAGGED = [8, 9, 9, 7, 8, 6, 6, 4, 5, 3, 4, 2]

function charWall(a: Art, x: number, g: number, w: number, h: number, falling: boolean, lit: boolean) {
  for (let i = 0; i < w; i++) {
    const k = falling ? i : w - 1 - i
    const hgt = Math.max(2, Math.round((h * JAGGED[Math.min(JAGGED.length - 1, k)]) / 9))
    for (let j = 0; j < hgt; j++) {
      let c: number = i === 0 ? CHAR[0] : i === w - 1 ? CHAR[2] : CHAR[1]
      if (j === hgt - 1) c = C.grey5
      else if (j < 2) c = (i + j) % 3 === 0 ? C.red1 : CHAR[2]
      else if ((i * 3 + j * 5) % 11 === 0) c = CHAR[3]
      a.set(x + i, g - 1 - j, c)
    }
    if (k === 1) a.set(x + i, g - hgt, lit ? C.gold4 : C.red3)
  }
}

function burntLeanTo(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const roof = earlyRoof(look)
  const flip = side(look) === 0
  const ww = Math.max(3, Math.round(w * 0.42))
  const wx = flip ? x + w - ww : x
  const wallH = 6 + n * 3
  const lh = 4 + n * 2
  const run = w - ww + 1
  for (let i = 0; i < run; i++) {
    const px = flip ? wx - 1 - i + 1 : wx + ww - 1 + i
    const top = g - lh + Math.floor((i * (lh - 2)) / Math.max(1, run - 1))
    a.set(px, top - 1, roof[0]).set(px, top, i > run * 0.6 ? roof[3] : roof[2])
    for (let y = top + 1; y < g; y++) a.set(px, y, y === g - 1 && i % 3 === 1 ? C.gold3 : C.grey1)
  }
  const post = flip ? wx - run + 1 : wx + ww + run - 2
  a.vline(post, g - 3, 3, C.tan1)
  if (n > 1) {
    const fx = flip ? wx - 3 : wx + ww + 2
    a.set(fx, g - 1, C.red3).set(fx, g - 2, lit ? C.gold5 : C.red4)
  }
  charWall(a, wx, g, ww, wallH, !flip, lit)
  if (ww >= 6) a.rect(wx + (ww >> 1) - 1, g - wallH + 3, 2, 2, 0)
  return finish(a)
}

function brokenColumn(a: Art, x: number, g: number, h: number) {
  a.rect(x, g - h, 3, h, C.grey7)
    .vline(x, g - h, h, C.grey8)
    .vline(x + 2, g - h, h, C.grey6)
  a.hline(x - 1, g - 1, 5, C.grey6).hline(x - 1, g - 2, 5, C.grey7)
  a.hline(x, g - h, 3, C.grey2)
    .hline(x, g - h + 1, 3, C.grey3)
    .set(x + 2, g - h, 0)
  a.set(x + 1, g - h + 3, C.grey4)
}

function columnShelter(look: Look): Art {
  const { a, n, w, x, g } = ground(look)
  const lit = isLit(look)
  const roof = earlyRoof(look)
  const flip = side(look) === 0
  const tall = 7 + n * 3
  const low = 4 + n
  const tx = flip ? x + w - 4 : x + 1
  const lx = flip ? x + 1 : x + w - 4
  if (n > 1) charWall(a, x + 4, g, w - 8, 3 + n * 2, flip, lit)
  const run = Math.abs(lx - tx) + 3
  for (let i = 0; i < run; i++) {
    const px = flip ? tx + 2 - i : tx + i
    const top = g - tall + 1 + Math.round((i * (tall - low)) / Math.max(1, run - 1))
    a.set(px, top - 1, roof[0]).set(px, top, roof[2])
    if (i % 3 === 1) a.set(px, top + 1, roof[3])
  }
  brokenColumn(a, tx, g, tall - 1)
  if (n > 1) brokenColumn(a, lx, g, low - 1)
  if (n > 1) {
    const mid = x + (w >> 1)
    a.rect(mid - 1, g - 3, 2, 3, C.gold0)
    a.set(mid + 3, g - 1, C.grey4)
      .set(mid - 4, g - 1, C.grey5)
      .set(mid - 3, g - 1, C.grey3)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  oasis_kings: (look) => pick(look, [poolCourt, poolPalace])(look),
  amber_coast: (look) => pick(look, [turfLonghouse, turfGable])(look),
  cedar_lords: (look) => pick(look, [carvedHall, porchHall])(look),
  sea_peoples: (look) => pick(look, [hullHouse, bowHouse])(look),
  tin_miners: (look) => pick(look, [terraces, smelterMound])(look),
  chariot_clans: (look) => pick(look, [feltWagon, tentWagon])(look),
  the_great_drought: (look) => pick(look, [droughtHouse, emptyGranary])(look),
  palace_burners: (look) => pick(look, [burntLeanTo, columnShelter])(look),
}
