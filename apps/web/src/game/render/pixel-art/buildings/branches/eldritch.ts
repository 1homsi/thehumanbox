import { C, ROOF, finish, wall } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, shell } from './atomic.ts'
import { disk, line, room } from './dyson.ts'

const WET: Ramp = [C.green2, C.green1, C.green0, C.green0]
const REEF: Ramp = [C.blue4, C.blue3, C.blue2, C.blue1]
const OCHRE: Ramp = [C.tan4, C.tan3, C.tan2, C.tan1]
const CROWN: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]
const FIELD: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const LUNG: Ramp = [C.plum5, C.plum4, C.plum3, C.red2]
const SKIN: Ramp = [C.red4, C.red3, C.red2, C.red1]
const TEMPLE: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]
const CAP: Ramp = [C.plum5, C.plum4, C.plum3, C.plum2]
const ROT: Ramp = [C.tan1, C.tan0, C.gold0, C.gold0]
const CHALK = C.grey9

export function peak(a: Art, x: number, w: number, base: number, rise: number, r: Ramp) {
  const c = (w - 1) / 2
  for (let i = 0; i < w; i++) {
    const t = base - rise + Math.round((rise * Math.abs(i - c)) / Math.max(1, c))
    for (let y = t; y < base; y++)
      a.set(x + i, y, y === t ? (i > c ? r[1] : r[0]) : y === base - 1 ? r[3] : i > c ? r[2] : r[1])
  }
}

function water(a: Art, x: number, w: number, g: number, depth: number) {
  for (let y = g - depth; y < g; y++)
    for (let i = x - 2; i < x + w + 2; i++) {
      const solid = a.get(i, y) !== 0
      if (y === g - depth) a.set(i, y, i % 3 === 0 ? C.grey9 : C.blue5)
      else a.set(i, y, solid ? C.blue2 : (i + y) % 4 === 0 ? C.blue4 : C.blue3)
    }
}

function gillDoor(a: Art, dx: number, g: number, dh: number) {
  for (let j = 0; j < dh; j++) a.hline(dx, g - dh + j, 3, j % 2 ? C.grey0 : C.red3)
  a.set(dx + 1, g - dh - 1, C.red2)
}

function drowned(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const R = room(look)
  const rise = Math.max(3, Math.min(Math.round(w * 0.3), 8))
  const wh = Math.max(7, Math.min(tall ? h : h - 1, R - rise - 1))
  const top = g - wh
  const roof = roofOf(look, ROOF.slate)
  wall(a, x + 1, top, w - 2, wh, WET, false)
  peak(a, x - 1, w + 2, top, rise, roof)
  a.hline(x - 1, top - 1, w + 2, roof[3])
  for (let i = x + 1; i < x + w - 1; i += 3) a.vline(i, top, 1 + ((i + look.variant) % 3), C.green4)
  const depth = Math.max(3, Math.round(wh * 0.35))
  for (let y = top + 4; y + 2 < g - depth; y += 5)
    for (let i = x + 3; i + 1 < x + w - 2; i += 5)
      a.rect(i, y, 2, 2, lit ? C.gold5 : C.blue1).set(i, y, C.blue4)
  water(a, x, w, g, depth)
  const dx = flip ? x + w - 6 : x + 3
  gillDoor(a, dx, g, Math.min(5, wh - 2))
  for (let k = 0; k < 2; k++) a.hline(flip ? dx - 3 : dx + 4, g - depth - 2 - 2 * k, 2, C.red2)
  return finish(a)
}

function gillMound(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const hw = Math.max(5, (w >> 1) - (tall ? 2 : 0))
  const H = Math.min(tall ? h + 4 : Math.max(7, Math.round(w * 0.5)), R - 3)
  const crest = roofOf(look, ROOF.moss)
  shell(a, cx, g, hw, H, REEF)
  for (let k = 0; k < 3; k++) a.vline(cx - 1 + k, g - H - 2 + (k === 1 ? 0 : 1), k === 1 ? 2 : 1, crest[k])
  a.hline(cx - 2, g - H, 6, crest[1])
  for (let y = g - H + 3; y < g - 3; y += 3)
    for (let i = cx - hw + 2 + ((g - y) % 2); i < cx + hw; i += 4)
      if (a.get(i, y) && a.get(i + 1, y)) a.set(i, y, C.grey8)
  for (let y = g - 4; y > g - Math.round(H * 0.75); y -= 2)
    for (const s of [-1, 1]) {
      const i = cx + s * Math.max(2, Math.round(hw * 0.55))
      if (a.get(i, y) && a.get(i + 1, y)) a.hline(i, y, 2, C.red1)
    }
  if (tall) for (let y = g - H + 5; y < g - 8; y += 5) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.blue1)
  water(a, x + 2, w - 4, g, 2)
  gillDoor(a, cx - 1, g, Math.min(5, H - 3))
  return finish(a)
}

function eye(a: Art, x: number, y: number, lit: boolean) {
  a.hline(x + 1, y, 2, C.grey1)
    .set(x, y + 1, C.grey9)
    .set(x + 1, y + 1, lit ? C.red4 : C.gold5)
    .set(x + 2, y + 1, C.grey0)
    .set(x + 3, y + 1, C.grey9)
    .hline(x + 1, y + 2, 2, C.grey8)
}

function crownTop(a: Art, x: number, w: number, y: number, r: Ramp, tip: number) {
  a.hline(x, y, w, r[2]).hline(x, y - 1, w, r[1])
  for (let i = 0; i < w; i += 3) a.vline(x + i, y - 3, 2, r[0]).set(x + i, y - 4, tip)
  a.vline(x + w - 1, y - 3, 2, r[0]).set(x + w - 1, y - 4, tip)
}

function eyeTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const crown = roofOf(look, CROWN)
  const tw = Math.max(7, Math.round(w * (tall ? 0.6 : 0.45)))
  const tx = cx + 1 - (tw >> 1)
  const H = Math.min(tall ? h + 4 : h + 6, R - 5)
  if (w >= 16) {
    const hh = Math.max(5, Math.round(H * 0.35))
    wall(a, x, g - hh, w, hh, OCHRE, false)
    a.hline(x, g - hh, w, crown[2])
    eye(a, x + 1, g - hh + 2, lit)
    eye(a, x + w - 5, g - hh + 2, lit)
  }
  wall(a, tx, g - H, tw, H, OCHRE, false)
  crownTop(a, tx - 1, tw + 2, g - H - 1, crown, C.red4)
  for (let y = g - H + 2, k = 0; y + 2 < g - 6; y += 4, k++)
    for (let ox = tx + 1 + ((k * 2 + look.variant) % 3); ox + 3 < tx + tw; ox += 5) eye(a, ox, y, lit)
  a.rect(cx, g - 4, 2, 4, C.grey1).hline(cx - 1, g - 5, 4, crown[2])
  return finish(a)
}

function eyePalace(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const crown = roofOf(look, CROWN)
  const H = Math.min(tall ? h : Math.max(8, h - 1), R - 9)
  wall(a, x + 1, g - H, w - 2, H, OCHRE, false)
  for (const tx of [x - 1, x + w - 3]) {
    a.rect(tx, g - H - 4, 4, H + 4, OCHRE[1]).vline(tx + 3, g - H - 4, H + 4, OCHRE[2])
    crownTop(a, tx, 4, g - H - 5, crown, C.grey9)
    eye(a, tx, g - H - 2, lit)
  }
  crownTop(a, x + 3, w - 6, g - H - 1, crown, C.red4)
  a.vline(cx, g - H - 6, 2, crown[0])
    .vline(cx + 1, g - H - 6, 2, crown[1])
    .set(cx, g - H - 7, C.red4)
  const r = Math.max(2, Math.min((H - 4) >> 1, Math.floor(w / 5), 6))
  const cy = g - 4 - r
  disk(a, cx, cy, r, (d, dx) =>
    d < r * 0.35 && Math.abs(dx) < 1
      ? C.grey0
      : d < r * 0.7
        ? lit
          ? C.red4
          : C.gold4
        : d >= r - 0.6
          ? C.red3
          : C.grey9,
  )
  if (tall)
    for (let y = g - H + 2, k = 0; y + 1 < cy - r - 1; y += 4, k++)
      for (let ox = x + 2 + ((k + look.variant) % 2) * 2; ox + 3 < x + w - 2; ox += 6) eye(a, ox, y, lit)
  a.rect(cx, g - 3, 2, 3, C.grey1)
  return finish(a)
}

function chalkRing(a: Art, x: number, w: number, g: number) {
  a.hline(x - 2, g - 1, w + 4, CHALK)
  a.set(x - 3, g - 2, CHALK).set(x + w + 2, g - 2, CHALK)
  a.hline(x - 2, g - 3, 2, CHALK).hline(x + w, g - 3, 2, CHALK)
  a.vline(x - 3, g - 5, 3, C.grey7).vline(x + w + 2, g - 5, 3, C.grey7)
}

function ward(a: Art, x: number, y: number) {
  a.set(x + 1, y, CHALK)
    .set(x, y + 1, CHALK)
    .set(x + 2, y + 1, CHALK)
    .set(x + 1, y + 2, CHALK)
}

function chalkCottage(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const R = room(look)
  const roof = roofOf(look, ROOF.dark)
  const rise = Math.max(3, Math.min((w >> 1) - 1, 7))
  const wh = Math.max(6, Math.min(tall ? h : h - 3, R - rise - 2))
  wall(a, x + 1, g - wh, w - 2, wh, FIELD, false)
  peak(a, x, w, g - wh, rise, roof)
  a.hline(x - 1, g - wh - 1, w + 2, roof[3])
  const dx = flip ? x + w - 5 : x + 2
  for (let y = g - wh + 2; y + 1 < g - 1; y += 5)
    for (let i = x + 3; i + 1 < x + w - 3; i += 5)
      if (i + 1 < dx || i > dx + 2 || y + 1 < g - 6)
        a.rect(i, y, 2, 2, lit ? C.gold4 : C.grey2).set(i + 2, y + 1, CHALK)
  a.rect(dx, g - 4, 2, 4, C.tan1)
  if (wh >= 8) ward(a, dx - 1 + (flip ? 0 : 1), g - 8)
  chalkRing(a, x + 1, w - 2, g)
  return finish(a)
}

function chalkBroch(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const roof = roofOf(look, ROOF.wood)
  const bw = Math.max(8, tall ? Math.round(w * 0.6) : w - 4)
  const bx = cx + 1 - (bw >> 1)
  const rise = Math.max(4, Math.min(bw - 2, 9))
  const bh = Math.max(6, Math.min(tall ? h + 2 : h - 1, R - rise - 2))
  for (let i = 0; i < bw; i++) {
    const u = i / (bw - 1)
    const c = u < 0.25 ? FIELD[0] : u < 0.7 ? FIELD[1] : FIELD[2]
    const lean = i === 0 || i === bw - 1 ? 1 : 0
    a.vline(bx + i, g - bh + lean, bh - lean, c)
  }
  for (let y = g - bh + 3; y < g - 1; y += 3)
    for (let i = bx + 1 + (y % 2); i < bx + bw - 1; i += 4) a.set(i, y, FIELD[3])
  peak(a, bx - 1, bw + 2, g - bh, rise, roof)
  a.set(cx, g - bh - rise - 1, roof[0]).set(cx + 1, g - bh - rise - 1, roof[1])
  for (let y = g - bh + 2; y + 2 < g - 7; y += 6) a.vline(cx, y, 3, lit ? C.gold5 : C.grey1)
  a.rect(cx, g - 4, 2, 4, C.tan1)
    .set(cx, g - 5, C.tan1)
    .set(cx + 1, g - 5, C.tan0)
  ward(a, bx + 1, g - bh + 2)
  ward(a, bx + bw - 4, g - bh + 2)
  chalkRing(a, bx, bw, g)
  return finish(a)
}

function veins(a: Art, x0: number, y0: number, len: number, dir: number, c: number) {
  let px = x0
  for (let k = 0; k < len; k++) {
    const y = y0 - k
    if (k % 3 === 2) px += dir
    if (a.get(px, y)) a.set(px, y, c)
    if (k === len >> 1 && a.get(px - dir, y - 1)) a.set(px - dir, y - 1, c)
  }
}

function sphincter(a: Art, cx: number, g: number) {
  a.rect(cx, g - 3, 2, 3, C.red0)
    .hline(cx, g - 4, 2, C.plum1)
    .set(cx - 1, g - 2, C.plum1)
    .set(cx + 2, g - 2, C.plum1)
}

function lungs(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const [band] = accent(look)
  let top: number
  if (tall) {
    const H = Math.min(h + 2, R - 6)
    const per = 7
    for (let j = 0; j < H; j++) {
      const half = Math.max(
        2,
        Math.round(w * 0.22) + Math.round(2.5 * Math.abs(Math.sin((j * Math.PI) / per))),
      )
      for (let i = -half + 1; i <= half; i++) {
        const t = (i + half - 0.5) / (half * 2)
        a.set(cx + i, g - 1 - j, t < 0.25 ? LUNG[0] : t < 0.65 ? LUNG[1] : t < 0.88 ? LUNG[2] : LUNG[3])
      }
    }
    for (let y = g - H + 4; y < g - 6; y += 7)
      a.set(cx - 1, y, lit ? C.gold5 : C.red1).set(cx + 2, y + 2, lit ? C.gold4 : C.red1)
    veins(a, cx - 2, g - 2, H - 3, -1, C.red2)
    veins(a, cx + 3, g - 2, H - 5, 1, C.red2)
    top = g - H
  } else {
    const hw = Math.max(3, Math.round(w * 0.27))
    const H = Math.min(Math.max(6, Math.round(w * 0.5)), R - 8)
    shell(a, cx - hw + 1, g, hw, H, LUNG)
    shell(a, cx + hw, g, hw, H - 1, LUNG)
    veins(a, cx - hw + 1, g - 2, H - 3, -1, C.red2)
    veins(a, cx + hw, g - 2, H - 4, 1, C.red2)
    if (lit) a.set(cx - hw - 1, g - 5, C.gold5).set(cx + hw + 2, g - 5, C.gold5)
    top = g - H + 2
  }
  const T = Math.min(5, Math.max(3, top - (g - R) - 3))
  for (let k = 0; k < T; k++) a.hline(cx, top - 1 - k, 2, k % 2 ? band : C.tan5)
  a.hline(cx - 1, top - T - 1, 4, C.tan4)
    .set(cx - 1, top - T - 2, C.grey8)
    .set(cx + 2, top - T - 2, C.grey8)
  sphincter(a, cx, g)
  return finish(a)
}

function ribDome(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const spine = roofOf(look, ROOF.stone)
  const hw = Math.max(5, tall ? Math.round(w * 0.36) : (w >> 1) - 1)
  const H = Math.min(tall ? h + 2 : Math.max(7, Math.round(w * 0.55)), R - 3)
  shell(a, cx, g, hw, H, SKIN)
  for (let i = -hw + 2; i <= hw; i += 3)
    for (let y = g - H; y < g - 1; y++) if (a.get(cx + i, y) && a.get(cx + i, y - 1)) a.set(cx + i, y, C.tan5)
  if (tall)
    for (let y = g - H + 6; y < g - 4; y += 6)
      for (let i = -hw + 1; i <= hw; i++)
        if (a.get(cx + i, y) === SKIN[1] || a.get(cx + i, y) === SKIN[2]) a.set(cx + i, y, C.tan4)
  a.hline(cx - 1, g - H - 1, 4, spine[1]).hline(cx, g - H - 2, 2, spine[0])
  for (let y = g - H + 3; y < g - 5; y += 4) a.set(cx + 1 + (y % 2), y, lit ? C.gold5 : C.red0)
  sphincter(a, cx, g)
  return finish(a)
}

function tentacle(a: Art, x: number, y: number, len: number, dir: number) {
  let px = x
  for (let k = 0; k < len; k++) {
    px = x + Math.round(Math.sin((k / Math.max(1, len)) * Math.PI * 1.3) * 2 * dir)
    a.set(px, y - k, C.green2)
    if (k < len * 0.6) a.set(px + 1, y - k, C.green1)
    else if (k % 2 === 0) a.set(px - dir, y - k, C.green4)
  }
  a.set(px + dir, y - len, C.green2).set(px + dir, y - len + 1, C.green2)
}

function maw(a: Art, cx: number, g: number, mw: number, mh: number) {
  const x0 = cx + 1 - (mw >> 1)
  for (let j = 0; j < mh; j++) {
    const inset = j === 0 ? 1 : 0
    a.hline(x0 + inset, g - mh + j, mw - 2 * inset, C.red0)
  }
  a.hline(x0, g - mh - 1, mw, C.red2)
  for (let i = 0; i < mw; i += 2)
    a.set(x0 + i, g - mh, C.grey9).set(x0 + i, g - mh + 1, i % 4 === 0 ? C.grey9 : C.red0)
  for (let i = 1; i < mw; i += 2) a.set(x0 + i, g - 1, C.grey9)
  a.vline(x0 - 1, g - mh, mh, C.red2).vline(x0 + mw, g - mh, mh, C.red2)
}

function mawZiggurat(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const cap = roofOf(look, CAP)
  const steps = tall ? 4 : look.kind === 'Manor' ? 3 : 2
  const H = Math.min(tall ? h : Math.max(7, h - 1), R - 9)
  const sh = Math.max(3, Math.floor(H / steps))
  const inset = Math.max(2, Math.round(w * 0.1))
  let top = g
  let sx = x
  let sw = w
  for (let s = 0; s < steps; s++) {
    const nw = w - 2 * inset * s
    if (nw < 6) break
    sx = x + inset * s
    sw = nw
    const sy = g - (s + 1) * sh
    a.rect(sx, sy, sw, sh, TEMPLE[1])
      .vline(sx + sw - 1, sy, sh, TEMPLE[2])
      .hline(sx, sy, sw, cap[1])
    for (let i = sx + 2; i < sx + sw - 2; i += 4) a.set(i, sy + sh - 1, lit ? C.green4 : TEMPLE[3])
    top = sy
  }
  const tl = Math.max(2, Math.min(6, top - (g - R) - 1))
  tentacle(a, sx, top - 1, tl, -1)
  tentacle(a, sx + sw - 2, top - 1, tl, 1)
  a.rect(cx, top - 2, 2, 2, cap[0]).set(cx, top - 3, C.green4)
  maw(a, cx, g, Math.max(4, Math.min(8, (w >> 1) - 2)), Math.max(3, Math.min(5, sh + 1)))
  return finish(a)
}

function tentacleDome(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const cap = roofOf(look, CAP)
  const bw = tall ? Math.max(8, Math.round(w * 0.55)) : w - 2
  const bx = cx + 1 - (bw >> 1)
  const dr = Math.max(3, Math.min((bw >> 1) - 1, 7))
  const bh = Math.max(5, Math.min(tall ? h - 2 : h - 4, R - dr - 6))
  wall(a, bx, g - bh, bw, bh, TEMPLE, false)
  a.hline(bx - 1, g - bh, bw + 2, cap[1]).hline(bx - 1, g - bh + 1, bw + 2, cap[3])
  if (tall)
    for (let y = g - bh + 4; y < g - 8; y += 5) {
      a.hline(bx + 1, y, bw - 2, C.green1)
      a.set(bx + 2 + ((y >> 1) % 3), y - 1, C.green2)
    }
  shell(a, cx, g - bh, dr + 1, dr + 1, [C.green2, C.green1, C.green0, C.grey0])
  a.vline(cx, g - bh - dr - 3, 2, cap[0]).vline(cx + 1, g - bh - dr - 3, 2, cap[2])
  for (const s of [-1, 1]) {
    const tx = s < 0 ? bx - 1 : bx + bw - 1
    tentacle(a, tx, g - bh - 1, Math.max(2, Math.min(dr + 3, g - bh - 1 - (g - R))), s)
  }
  for (let i = bx + 2; i < bx + bw - 2; i += 4) a.set(i, g - bh + 3, lit ? C.green4 : C.plum0)
  const mr = Math.max(2, Math.min(3, (bh - 1) >> 1))
  disk(a, cx, g - mr, mr, (d) => (d >= mr - 0.9 ? C.grey9 : C.red0))
  a.hline(cx - mr + 1, g - 1, mr * 2, C.red0)
  return finish(a)
}

function slimeOver(a: Art, ox: number, g: number, hw: number, H: number) {
  for (let j = 0; j < H; j++) {
    const dy = (H - j - 0.5) / H
    const half = Math.max(1, Math.round(hw * Math.sqrt(1 - dy * dy)))
    const y = g - H + j
    for (let i = -half + 1; i <= half; i++) {
      const under = a.get(ox + i, y) !== 0
      a.set(ox + i, y, j === 0 ? C.green3 : under ? C.green0 : j < 2 ? C.green2 : C.green1)
    }
  }
  for (let j = 3; j < H - 1; j += 3) a.set(ox + (j % 2 ? 1 : -2), g - H + j, C.green4)
}

function slimeRuin(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const roof = roofOf(look, ROOF.wood)
  const rise = Math.max(3, Math.min((w >> 1) - 1, 6))
  const wh = Math.max(6, Math.min(tall ? h : h - 2, R - rise - 2))
  wall(a, x + 1, g - wh, w - 2, wh, ROT, false)
  for (let y = g - wh + 2; y + 2 < g; y += 4)
    for (let i = x + 3; i + 1 < x + w - 2; i += 4) a.rect(i, y, 2, 2, C.grey0)
  peak(a, x, w, g - wh, rise, roof)
  const c = x + (w >> 1)
  for (let y = g - wh - rise; y < g - wh; y++)
    for (let i = 0; i < 3; i++) {
      const px = flip ? c + 1 + i : c - 2 - i + ((y & 1) === 0 ? 1 : 0)
      if (a.get(px, y)) a.set(px, y, (px & 1) === 0 ? C.tan1 : 0)
    }
  const ox = flip ? x + Math.round(w * 0.3) : x + Math.round(w * 0.7)
  const hw = Math.max(4, Math.round(w * 0.42))
  const H = Math.max(5, Math.round((wh + rise) * 0.8))
  slimeOver(a, ox, g, hw, H)
  for (let k = 0; k < 3; k++) {
    const dxp = ox + (flip ? hw + 1 : -hw) + (flip ? -k * 2 : k * 2)
    for (let y = g - H + 2 + k * 2; y < g - 1; y += 1) if (a.get(dxp, y)) a.set(dxp, y, C.green2)
  }
  a.hline(x - 2, g - 1, w + 4, C.green1)
  return finish(a)
}

function slimeFrame(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const roof = roofOf(look, ROOF.wood)
  const H = Math.max(8, Math.min(tall ? h + 2 : h, R - 5))
  const fl = tall ? 6 : Math.max(4, H >> 1)
  for (let i = x; i < x + w; i += Math.max(4, (w - 1) >> 2))
    a.vline(i, g - H, H, ROT[0]).vline(i + 1, g - H, H, ROT[1])
  a.vline(x + w - 2, g - H, H, ROT[0]).vline(x + w - 1, g - H, H, ROT[1])
  for (let y = g - H; y < g - 1; y += fl) a.hline(x, y, w, ROT[1])
  for (let y = g - H; y + fl < g; y += fl)
    line(a, x + 2, y + fl - 1, x + Math.min(w - 3, fl + 1), y + 1, ROT[2])
  const rx = flip ? x + w - Math.round(w * 0.45) : x
  const rw = Math.round(w * 0.45)
  a.hline(rx, g - H - 1, rw, roof[1])
    .hline(rx + 1, g - H - 2, rw - 2, roof[0])
    .set(flip ? rx : rx + rw - 1, g - H - 1, roof[3])
  const ox = flip ? x + 3 : x + w - 4
  const sw = Math.max(5, Math.round(w * 0.5))
  for (let j = 0; j < 3; j++)
    a.hline(ox - (sw >> 1) + j, g - H - 2 + j, sw - 2 * j, j === 0 ? C.green3 : C.green1)
  for (let k = 0; k < 4; k++) {
    const px = ox - (sw >> 1) + 1 + k * Math.max(1, (sw - 2) >> 2)
    const len = Math.min(H - 2, 3 + ((k * 5 + look.variant) % (H - 3)))
    for (let y = g - H + 1; y < g - H + 1 + len; y++) a.set(px, y, k % 2 ? C.green2 : C.green1)
    a.set(px, g - H + len, C.green3)
  }
  for (let i = x - 2; i < x + w + 2; i++) {
    const d = flip ? i - x : x + w - 1 - i
    if (d < w * 0.7) a.set(i, g - 1, C.green1)
    if (d < w * 0.4) a.set(i, g - 2, (i & 3) === 0 ? C.green4 : C.green2)
  }
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  deep_ones: (look) => pick(look, [drowned, gillMound])(look),
  mad_kings: (look) => pick(look, [eyeTower, eyePalace])(look),
  sane_remnant: (look) => pick(look, [chalkCottage, chalkBroch])(look),
  flesh_towers: (look) => pick(look, [lungs, ribDome])(look),
  star_spawn_cult: (look) => pick(look, [mawZiggurat, tentacleDome])(look),
  the_consumed: (look) => pick(look, [slimeRuin, slimeFrame])(look),
}
