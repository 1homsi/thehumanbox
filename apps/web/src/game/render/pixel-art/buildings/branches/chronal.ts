import { C, ROOF, finish, wall } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, shell } from './atomic.ts'
import { disk, line, rays, room } from './dyson.ts'

const UNIFORM: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const IRON: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const SICK: Ramp = [C.grey9, C.green4, C.green3, C.green2]
const FADED: Ramp = [C.grey6, C.grey5, C.green1, C.grey3]
const WARM: Ramp = [C.tan5, C.gold5, C.gold4, C.gold3]
const PLUM: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]
const NEW: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const RUIN: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]
const NIGHT: Ramp = [C.grey2, C.grey1, C.grey0, C.plum0]

const wrap = (n: number, m: number) => ((n % m) + m) % m

function fixedDial(a: Art, x: number, y: number, face: number) {
  a.hline(x + 1, y, 3, face)
    .rect(x, y + 1, 5, 3, face)
    .hline(x + 1, y + 4, 3, face)
  a.vline(x + 2, y + 1, 2, C.grey1).set(x + 3, y + 2, C.grey1)
}

function dialBlock(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const trim = roofOf(look, ROOF.dark)
  const H = Math.min(tall ? h + 4 : Math.max(9, h + 1), room(look) - 4)
  wall(a, x, g - H, w, H, UNIFORM, false)
  a.hline(x - 1, g - H - 2, w + 2, trim[1]).hline(x - 1, g - H - 1, w + 2, trim[2])
  const n = Math.max(1, Math.floor((w - 1) / 6))
  const gap = Math.floor((w - n * 5) / (n + 1))
  const face = lit ? C.gold5 : C.grey9
  for (let k = 0; k < n; k++) fixedDial(a, x + gap + k * (5 + gap), g - H + 1, face)
  const win = lit ? C.gold4 : C.blue2
  for (let y = g - H + 8; y + 2 < g - 1; y += 4)
    for (let i = x + 2; i + 1 < x + w - 1; i += 3)
      if (Math.abs(i - cx) > 2 || y + 2 < g - 5) a.vline(i, y, 2, win)
  if (H < 13) a.vline(x + 2, g - 4, 2, win).vline(x + w - 3, g - 4, 2, win)
  a.rect(cx, g - 4, 2, 4, C.grey1).hline(cx - 1, g - 5, 4, C.gold3)
  a.hline(x, g - 1, w, UNIFORM[3])
  return finish(a)
}

function cogTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const trim = roofOf(look, ROOF.dark)
  const tw = Math.max(6, Math.round(w * 0.4) & ~1)
  const r = Math.max(3, Math.min(6, (tw >> 1) + 1))
  const H = Math.min(tall ? h + 2 : Math.max(8, h), room(look) - 2 * r - 3)
  const tx = cx - (tw >> 1) + 1
  const wh = Math.max(4, Math.round(H * 0.45))
  wall(a, x, g - wh, w, wh, UNIFORM, false)
  a.hline(x, g - wh - 1, w, trim[2]).hline(x, g - wh, w, trim[1])
  for (let i = x + 1; i + 1 < tx - 1; i += 3) a.vline(i, g - wh + 2, 2, lit ? C.gold4 : C.blue2)
  for (let i = x + w - 2; i - 1 > tx + tw; i -= 3) a.vline(i, g - wh + 2, 2, lit ? C.gold4 : C.blue2)
  wall(a, tx, g - H, tw, H, IRON, false)
  a.hline(tx - 1, g - H, tw + 2, trim[1])
  for (let y = g - H + 3; y < g - 6; y += 4) a.hline(tx + 1, y, tw - 2, lit ? C.gold4 : C.grey1)
  a.rect(cx, g - 4, 2, 4, C.grey0).hline(cx - 1, g - 5, 4, trim[0])
  const cy = g - H - r - 1
  disk(a, cx, cy, r + 1, (d, dx, dy) => {
    if (d >= r) return Math.cos(Math.atan2(dy, dx) * 8) > 0.2 ? C.grey5 : 0
    return d >= r - 1 ? C.grey4 : lit ? C.gold5 : C.grey9
  })
  a.vline(cx, cy - r + 2, r - 1, C.grey1).hline(cx + 1, cy, r - 2, C.grey1)
  return finish(a)
}

function lyingGlass(
  a: Art,
  x0: number,
  base: number,
  L: number,
  H: number,
  k: number,
  lit: boolean,
  cap: Ramp,
) {
  a.rect(x0, base - 2, L, 2, C.tan1).hline(x0, base - 2, L, C.tan2)
  for (let i = x0 + 1; i < x0 + L - 1; i++) if (wrap(i - x0, 5) !== 4) a.set(i, base - 1, C.grey9)
  const top = base - H
  const inner = H - 4
  const c = top + 1 + (inner - 1) / 2
  const half = (inner - 1) / 2
  for (let i = 1; i < L - 1; i++) {
    const u = Math.abs((2 * (i - 1)) / Math.max(1, L - 3) - 1)
    const reach = half * Math.pow(u, 0.7) + 0.5
    const sandy = k % 2 ? i > L / 2 : i < L / 2
    for (let row = top + 1; row < base - 3 + 1; row++) {
      const dy = Math.abs(row - c)
      if (dy > reach) continue
      let col = row < c ? SICK[1] : SICK[2]
      if (dy > reach - 1 && row < c) col = SICK[0]
      if (sandy && row > c) col = lit ? C.gold5 : C.gold4
      a.set(x0 + i, row, col)
    }
  }
  a.vline(x0, top, H - 2, cap[1]).vline(x0 + L - 1, top, H - 2, cap[2])
  a.hline(x0, top, L, cap[0])
  const dx = k % 2 ? x0 + L - 4 : x0 + 2
  a.rect(dx, base - 5, 2, 3, C.grey1)
}

function turningGlass(look: Look): Art {
  const { a, w, x, g, h, tall, lit } = ground(look)
  const cap = roofOf(look, ROOF.wood)
  const total = Math.min(tall ? h + 4 : Math.max(10, h + 1), room(look) - 2)
  const n = tall ? Math.max(1, Math.min(4, Math.floor(total / 10))) : 1
  const each = Math.floor(total / n)
  for (let k = 0; k < n; k++) {
    const shift = k === 0 ? 0 : wrap(k + look.variant, 3) - 1
    const L = k === 0 ? w : w - 2
    lyingGlass(a, x + (w - L) / 2 + shift, g - k * each, L, each, k + look.variant, lit, cap)
  }
  return finish(a)
}

function cottage(a: Art, cx: number, base: number, hw: number, wh: number, roof: Ramp, lit: boolean) {
  const x = cx - hw + 1
  wall(a, x, base - wh, hw * 2, wh, FADED, false)
  const ridge = base - wh - hw - 1
  for (let d = 0; d <= hw; d++) {
    const y = ridge + d
    a.set(cx - d, y, roof[0]).set(cx + 1 + d, y, roof[2])
    if (d < hw) a.set(cx - d, y + 1, roof[1]).set(cx + 1 + d, y + 1, roof[3])
    for (let j = y + 2; j < base - wh; j++) a.set(cx - d, j, FADED[0]).set(cx + 1 + d, j, FADED[0])
  }
  a.rect(cx, base - 3, 2, 3, C.grey1)
  if (hw >= 4) {
    a.rect(x + 1, base - wh + 1, 2, 2, lit ? C.gold4 : C.grey3)
    const tx = cx + 3
    for (let t = 0; t < 4 && tx + t < x + hw * 2 - 1; t++) a.vline(tx + t, base - wh + 1, 2, C.grey9)
    if (tx + 4 < x + hw * 2) line(a, tx, base - wh + 2, tx + 3, base - wh + 1, C.grey8)
  }
}

function echoHouses(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const roof = roofOf(look, ROOF.dark)
  const R = room(look) - 2
  if (tall) {
    let base = g
    let hw = Math.max(4, Math.min(8, w >> 2))
    let wh = Math.max(5, Math.min(h >> 1, 10))
    let k = 0
    const cx0 = x + (w >> 1) - 1
    while (g - base + wh + hw + 2 <= R && hw >= 2 && wh >= 3) {
      cottage(a, cx0 + (k % 2 ? 1 : -1) * (k ? 1 : 0), base, hw, wh, roof, lit)
      base -= wh + hw + 1
      hw = Math.max(2, hw - 1)
      wh = Math.max(3, wh - 1)
      k++
    }
    return finish(a)
  }
  const hw = Math.max(3, Math.min(7, Math.round(w * 0.22)))
  const wh = Math.min(Math.max(5, h - 2), R - hw - 2)
  const dir = flip ? -1 : 1
  let cx = flip ? x + w - hw - 1 : x + hw - 1
  let s = hw
  let t = wh
  while (s >= 2 && Math.abs(cx - (flip ? x + w : x)) + s <= w + 2) {
    cottage(a, cx, g, s, t, roof, lit)
    cx += dir * (s + Math.max(2, s - 1))
    s -= 1
    t = Math.max(3, t - 1)
  }
  return finish(a)
}

function sundialDome(look: Look): Art {
  const { a, w, g, h, tall, lit, cx, flip } = ground(look)
  const rim = roofOf(look, ROOF.straw)
  const hw = Math.max(5, Math.min(Math.round(w * 0.45), 14))
  const hh = Math.max(5, Math.min(Math.round(hw * 0.75), 10))
  const G = Math.max(3, Math.min(hh, 6))
  const base = tall ? g - Math.max(0, Math.min(h - hh, room(look) - hh - G - 3)) : g
  if (base < g) {
    const bw = hw * 2 - 4
    const bx = cx - (bw >> 1) + 1
    wall(a, bx, base, bw, g - base, WARM, false)
    for (let y = base + 3; y < g - 5; y += 5) a.hline(bx + 1, y, bw - 2, rim[2])
    for (let y = base + 5; y < g - 6; y += 5)
      for (let i = bx + 2; i + 1 < bx + bw - 1; i += 4) a.rect(i, y, 2, 2, lit ? C.gold5 : C.red4)
  }
  shell(a, cx, base, hw, hh, WARM)
  a.hline(cx - hw + 1, base - 1, hw * 2, rim[1]).hline(cx - hw + 2, base - hh, hw * 2 - 2, rim[0])
  for (let i = -hw + 3; i < hw - 2; i += 3) a.set(cx + i, base - 3, lit ? C.gold5 : C.gold3)
  a.rect(cx, base - 4, 2, 4, C.tan1).hline(cx, base - 5, 2, C.gold2)
  if (hw >= 7)
    a.rect(cx - 4, base - 4, 2, 2, lit ? C.gold5 : C.red4).rect(
      cx + 4,
      base - 4,
      2,
      2,
      lit ? C.gold5 : C.red4,
    )
  const top = base - hh - 1
  const d = flip ? -1 : 1
  const foot = cx + (flip ? 1 : 0)
  for (let s = 1; s <= Math.max(2, hw >> 1); s++) a.set(foot - d * s, base - hh + 1, C.tan0)
  for (let k = 0; k < G; k++) {
    const len = G - k
    for (let s = 0; s < len; s++) a.set(foot + d * s, top - k, s === len - 1 ? C.gold5 : C.tan1)
  }
  return finish(a)
}

function dialFan(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const rim = roofOf(look, ROOF.straw)
  const R = Math.max(6, Math.min(w >> 1, 14))
  const base = tall ? g - Math.max(0, Math.min(h - R + 2, room(look) - R - 1)) : g
  if (base < g) {
    const bw = Math.max(8, w - 6)
    const bx = cx - (bw >> 1) + 1
    wall(a, bx, base, bw, g - base, WARM, false)
    for (let y = base + 2; y < g - 6; y += 4)
      for (let i = bx + 1; i + 1 < bx + bw - 1; i += 3) a.vline(i, y, 2, lit ? C.gold5 : C.gold3)
    a.rect(cx, g - 4, 2, 4, C.tan1)
  }
  disk(a, cx, base - 1, R, (d, dx, dy) => {
    if (dy > 0) return 0
    if (d >= R - 1) return dx < 0 ? rim[1] : rim[2]
    const ang = Math.atan2(-dy, dx)
    const hour = Math.abs((ang * 8) / Math.PI - Math.round((ang * 8) / Math.PI))
    if (d > 2 && hour < 0.14 * (R / d)) return C.gold2
    return Math.floor(d / 3) % 2 ? C.gold5 : C.tan5
  })
  a.hline(x, base - 1, w, C.gold3)
  if (base === g) {
    a.rect(cx, g - 4, 2, 3, C.tan1).hline(cx, g - 5, 2, C.gold2)
    if (R >= 8)
      a.rect(cx - 5, g - 4, 2, 2, lit ? C.gold5 : C.red4).rect(cx + 5, g - 4, 2, 2, lit ? C.gold5 : C.red4)
  }
  a.vline(cx, base - R - 2, R - 2, C.gold1).vline(cx + 1, base - R - 1, R - 3, C.gold2)
  return finish(a)
}

function tinyClock(a: Art, x: number, y: number, k: number) {
  a.rect(x, y, 3, 3, C.grey9)
  a.set(x, y, C.gold3)
    .set(x + 2, y, C.gold3)
    .set(x, y + 2, C.gold2)
    .set(x + 2, y + 2, C.gold2)
  a.set(x + 1, y + 1, C.grey1)
  const dirs = [
    [1, 0],
    [1, 2],
    [0, 1],
    [2, 1],
  ]
  const [dx, dy] = dirs[wrap(k, 4)]
  a.set(x + dx, y + dy, C.grey2)
}

function pawnShop(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const roof = roofOf(look, ROOF.plum)
  const H = Math.min(tall ? h + 3 : Math.max(12, h + 2), room(look) - 3)
  wall(a, x, g - H, w, H, PLUM, false)
  a.hline(x - 1, g - H - 1, w + 2, C.gold3).hline(x - 1, g - H, w + 2, C.gold2)
  for (let i = -1; i <= w; i++) {
    const c = wrap(i + 1, 4) < 2 ? C.grey9 : roof[1]
    a.set(x + i, g - 9, c).set(x + i, g - 8, c)
    if (wrap(i, 2) === 0) a.set(x + i, g - 7, c)
  }
  const dx = flip ? x + 1 : x + w - 3
  a.rect(dx, g - 6, 2, 6, C.grey1).set(dx, g - 3, C.gold4)
  const sx = flip ? x + 4 : x + 1
  const sw = w - 6
  a.rect(sx, g - 6, sw, 4, lit ? C.gold5 : C.blue3).hline(sx, g - 2, sw, C.plum1)
  for (let i = sx + 2; i + 2 < sx + sw - 1; i += 6) tinyClock(a, i, g - 6, i + look.variant)
  let k = look.variant
  for (let y = g - H + 2; y + 3 < g - 9; y += 4) {
    const off = wrap(k, 3)
    for (let i = x + 1 + off; i + 3 <= x + w - 1; i += 4 + wrap(k + i, 2)) tinyClock(a, i, y, k++ + i)
  }
  const by = g - H + 2
  const px0 = flip ? x - 6 : x + w + 1
  a.hline(flip ? px0 + 2 : x + w, by, 4, C.grey3).set(px0 + 2, by + 1, C.grey3)
  for (const [bx, bb] of [
    [px0 + 1, by + 2],
    [px0, by + 4],
    [px0 + 3, by + 4],
  ])
    a.rect(bx, bb, 2, 2, C.gold5).set(bx + 1, bb + 1, C.gold3)
  return finish(a)
}

function handTower(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const roof = roofOf(look, ROOF.plum)
  const tw = Math.max(6, Math.round(w * 0.45) & ~1)
  const r = Math.max(4, Math.min(7, (tw >> 1) + 2))
  const H = Math.min(tall ? h + 2 : Math.max(7, h - 1), room(look) - 2 * r - 4)
  const tx = cx - (tw >> 1) + 1
  wall(a, x + 1, g - 4, w - 2, 4, PLUM, false)
  a.hline(x, g - 5, w, roof[1])
  wall(a, tx, g - H, tw, H, PLUM, false)
  for (let y = g - H + 2; y + 3 < g - 6; y += 5) tinyClock(a, cx, y, y)
  for (let i = x + 2; i + 3 < tx - 1; i += 4) tinyClock(a, i, g - 4, i)
  for (let i = tx + tw + 1; i + 3 < x + w - 1; i += 4) tinyClock(a, i, g - 4, i + 1)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const cy = g - H - r - 1
  rays(a, cx, cy, r, 3, 16, [C.gold4, C.gold3, C.grey3])
  disk(a, cx, cy, r, (d) => (d >= r - 1 ? roof[0] : lit ? C.gold5 : C.grey9))
  rays(a, cx, cy, 0, r - 1, 9, [C.grey1, C.plum1, C.red3])
  return finish(a)
}

function halfHouse(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip } = ground(look)
  const roof = roofOf(look, ROOF.tile)
  const half = w >> 1
  const rise = Math.max(3, Math.min(Math.ceil(half * 0.7), 10))
  const H = Math.min(tall ? h : Math.max(7, h - 2), room(look) - rise - 3)
  const px = (i: number) => (flip ? x + w - 1 - i : x + i)
  const rt = (i: number) => g - H - 1 - Math.round((i / Math.max(1, half - 1)) * rise)
  for (let i = 0; i < half; i++) {
    a.vline(px(i), g - H, H, i === 0 ? NEW[2] : NEW[0])
    a.set(px(i), g - 1, NEW[2])
    for (let y = rt(i); y < g - H; y++) {
      const j = y - rt(i)
      a.set(px(i), y, j === 0 ? roof[0] : y === g - H - 1 ? roof[3] : j % 3 === 2 ? roof[2] : roof[1])
    }
  }
  a.set(px(0) + (flip ? 1 : -1), g - H - 1, roof[3])
  const win = lit ? C.gold5 : C.blue4
  for (let y = g - H + 2; y + 2 < g - 4; y += 5)
    for (let i = 2; i + 2 < half; i += 4) a.rect(Math.min(px(i), px(i + 1)), y, 2, 2, win)
  a.rect(Math.min(px(half - 3), px(half - 2)), g - 4, 2, 4, C.tan1)
  const ridge = rt(half - 1)
  for (let i = half; i < w; i++) {
    const k = i - half
    const jag = wrap(k * 7 + 3, 5) + Math.floor(k * 0.6)
    const hh = Math.max(2, H - jag)
    a.vline(px(i), g - hh, hh, k % 3 === 2 ? RUIN[1] : RUIN[0]).set(px(i), g - hh, C.grey6)
    a.set(px(i), g - 1, RUIN[2])
    const ry = ridge + Math.round((k * rise) / half) + 1
    if (k < Math.ceil(half * 0.6) && ry < g - hh - 2) a.set(px(i), ry, C.tan3).set(px(i), ry + 1, C.tan1)
  }
  if (half >= 6) a.rect(Math.min(px(half + 2), px(half + 3)), g - Math.min(H - 2, 6), 2, 2, C.grey1)
  a.hline(Math.min(px(w - 4), px(w - 1)), g - 1, 4, C.grey3).set(px(w - 3), g - 2, C.grey3)
  for (let y = ridge; y < g; y++) a.set(px(half - (wrap(y, 2) ? 1 : 0)), y, C.gold5)
  return finish(a)
}

function floatingTop(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const roof = roofOf(look, ROOF.tile)
  const tw = Math.max(8, Math.round(w * 0.55) & ~1)
  const tx = cx - (tw >> 1) + 1
  const rr = Math.min(tw >> 1, 6)
  const total = Math.min(tall ? h + 4 : Math.max(11, h + 3), room(look) - rr - 1)
  const stump = Math.max(4, Math.round(total * 0.5))
  const gap = 2
  const piece = Math.max(3, total - stump - gap)
  for (let i = 0; i < tw; i++) {
    const jag = wrap(i * 5 + look.variant, 3)
    const hh = stump - jag
    a.vline(tx + i, g - hh, hh, i >= tw - 2 ? RUIN[1] : RUIN[0]).set(tx + i, g - hh, C.grey6)
  }
  a.hline(tx - 1, g - 1, tw + 2, RUIN[2])
    .set(tx - 2, g - 1, C.grey3)
    .set(tx + tw + 1, g - 1, C.grey3)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const pb = g - stump - gap - 1
  wall(a, tx, pb - piece + 1, tw, piece, NEW, false)
  for (let y = pb - piece + 2; y + 1 < pb; y += 4) a.rect(cx, y, 2, 2, lit ? C.gold5 : C.blue4)
  for (let d = 0; d < rr; d++) {
    const y = pb - piece - rr + d + 1
    a.hline(cx - d, y, d + 1, d === 0 ? roof[0] : roof[1]).hline(cx + 1, y, d + 1, roof[2])
  }
  a.hline(tx - 1, pb - piece, tw + 2, roof[3])
  for (let i = tx + 1; i < tx + tw - 1; i += 3) a.set(i, pb + 1 + wrap(i, 2), C.gold5)
  return finish(a)
}

function stoppedDial(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  disk(a, cx, cy, r, (d) => (d >= r - 1 ? C.grey4 : lit ? C.grey8 : C.grey7))
  a.vline(cx, cy - r + 2, r - 1, C.red3).set(cx - 1, cy - r + 2, C.red3)
  a.vline(cx + 1, cy - r + 3, r - 2, C.grey0)
}

function blackSpire(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const tw = Math.max(6, Math.round(w * 0.4) & ~1)
  const sp = Math.max(4, Math.min(tw + 2, 10))
  const H = Math.min(tall ? h + 6 : Math.max(11, h + 4), room(look) - sp)
  const tx = cx - (tw >> 1) + 1
  const bw = Math.max(2, (w - tw) >> 1)
  for (let s = 0; s < bw; s++) {
    const bh = Math.max(3, Math.round(H * 0.4) - s * 2)
    a.vline(tx - 1 - s, g - bh, bh, NIGHT[1]).set(tx - 1 - s, g - bh, cap[1])
    a.vline(tx + tw + s, g - bh, bh, NIGHT[2]).set(tx + tw + s, g - bh, cap[2])
  }
  wall(a, tx, g - H, tw, H, NIGHT, false)
  for (let y = g - H + tw + 3; y + 3 < g - 5; y += 6)
    a.vline(cx, y, 3, lit ? C.gold4 : C.plum1).vline(cx + 1, y, 3, lit ? C.gold3 : C.plum0)
  a.rect(cx, g - 4, 2, 4, C.grey0)
    .set(cx, g - 5, C.grey3)
    .set(cx + 1, g - 5, C.grey3)
  stoppedDial(a, cx, g - H + (tw >> 1), Math.max(2, (tw >> 1) - 1), lit)
  for (let j = 0; j < sp; j++) {
    const half = Math.max(1, Math.round(((j + 1) * (tw >> 1)) / sp))
    const y = g - H - sp + j
    a.hline(cx - half + 1, y, half, j % 3 === 0 ? cap[0] : NIGHT[0]).hline(cx + 1, y, half, NIGHT[2])
  }
  return finish(a)
}

function vigilHall(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const cap = roofOf(look, ROOF.dark)
  const half = (w >> 1) + 1
  const rise = Math.max(4, Math.min(half, 11))
  const H = Math.min(tall ? h : Math.max(6, h - 3), room(look) - rise - 2)
  wall(a, x, g - H, w, H, NIGHT, false)
  for (let d = 0; d < half; d++) {
    const y = g - H - rise + Math.round((d * rise) / half)
    for (let j = y; j < g - H; j++) {
      const c = j === y ? cap[1] : j === y + 1 ? cap[2] : NIGHT[0]
      a.set(cx - d, j, c).set(cx + 1 + d, j, j === y ? cap[2] : j === y + 1 ? cap[3] : NIGHT[1])
    }
  }
  const r = Math.max(2, Math.min(5, Math.round(rise * 0.45)))
  stoppedDial(a, cx, g - H - r + 1, r, lit)
  a.rect(cx, g - 5, 2, 5, C.grey0)
    .set(cx, g - 6, C.grey3)
    .set(cx + 1, g - 6, C.grey3)
  for (let y = g - H + 2; y + 3 < g - 1; y += 6)
    for (let i = x + 2; i + 1 < x + w - 1; i += 4)
      if (Math.abs(i - cx) > 3) a.vline(i, y, 3, lit ? C.gold4 : C.plum1)
  for (let i = x - 1; i <= x + w; i += 3) if (Math.abs(i - cx) > 2) a.set(i, g - 1, lit ? C.gold5 : C.gold3)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  clockwork_order: (look) => pick(look, [dialBlock, cogTower])(look),
  loop_prisoners: (look) => pick(look, [turningGlass, echoHouses])(look),
  golden_hour: (look) => pick(look, [sundialDome, dialFan])(look),
  time_thieves: (look) => pick(look, [pawnShop, handTower])(look),
  paradox_ruins: (look) => pick(look, [halfHouse, floatingTop])(look),
  last_minute: (look) => pick(look, [blackSpire, vigilHall])(look),
}
