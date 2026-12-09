import { Art, C, finish, flatRoof, gable, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome, drum, steps } from '../shapes.ts'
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

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

function pane(a: Art, x: number, y: number, w: number, h: number, lit: boolean): Art {
  return a.rect(x, y, w, h, lit ? C.gold4 : C.blue2).hline(x, y, w, lit ? C.gold5 : C.blue4)
}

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

function ring(a: Art, cx: number, cy: number, r: number, t: number, lit: number, shade: number) {
  for (let j = -r; j < r; j++)
    for (let i = -r; i < r; i++) {
      const d = Math.hypot(i + 0.5, j + 0.5)
      if (d >= r + 0.05 || d < r - t) continue
      a.set(cx + 1 + i, cy + 1 + j, i + j < 0 ? lit : shade)
    }
}

const PALE: Ramp = [C.blue5, C.blue5, C.blue4, C.blue3]
const SPHERE: Ramp = [C.grey9, C.grey7, C.grey6, C.grey5]

function core(a: Art, cx: number, cy: number, r: number, lit: boolean) {
  ball(a, cx, cy, r, SPHERE)
  for (let i = -r + 1; i <= r; i++) if (a.get(cx + i, cy)) a.set(cx + i, cy, C.grey5)
  const k = Math.max(1, r >> 1)
  ball(a, cx, cy, k, [C.gold5, lit ? C.gold5 : C.red5, C.red4, C.red3])
}

function paleBlock(
  a: Art,
  x: number,
  g: number,
  w: number,
  h: number,
  lit: boolean,
  roof: Ramp,
  door: boolean,
) {
  wall(a, x, g - h, w, h, PALE, false)
  for (let y = g - h + 2; y < g - 5; y += 5) for (let i = 1; i + 2 < w; i += 4) pane(a, x + i, y, 2, 2, lit)
  if (door) a.rect(x + (w >> 1) - 1, g - 4, 2, 4, C.blue1).set(x + (w >> 1), g - 4, C.red5)
  flatRoof(a, x - 1, g - h - 2, w + 2, 2, roof)
}

function ringHomes(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, PALE)
  const r = Math.max(3, Math.min(10, (w >> 2) + 1 + (st >> 1)))
  const stalk = st >= 3 ? Math.min(st * 4, H - r * 2 - 4) : 0
  const cy = g - 2 - stalk - r
  if (stalk) drum(a, cx - 1, g - stalk - 2, 4, stalk, SPHERE)
  a.rect(cx - r + 2, g - 2, r * 2 - 2, 2, C.grey5).hline(cx - r + 2, g - 2, r * 2 - 2, C.grey7)
  core(a, cx, cy, r, lit)
  const bw = Math.max(4, Math.min(9, (w >> 1) - r + 1))
  const bh = Math.max(5, Math.min(st * 6, H - 6, stalk + r + 2))
  paleBlock(a, x, g, bw, bh, lit, roof, true)
  paleBlock(a, x + w - bw, g, bw, Math.max(5, bh - 3), lit, roof, false)
  return finish(a)
}

function sphereCourt(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, PALE)
  const r = radius(Math.max(3, Math.min(9, (w >> 1) - 2)))
  const tiers = Math.max(1, Math.min(st, Math.floor((H - r * 2 - 4) / 5)))
  const cy = g - tiers * 5 - r + 3
  core(a, cx, cy, r, lit)
  for (let i = -r - 2; i <= r + 3; i++) {
    const t = Math.abs(i - 0.5) / (r + 2.5)
    if (Math.abs(i - 0.5) > r - 0.5 || t > 0.95) a.set(cx + i, cy + 1, C.grey4)
    else a.set(cx + i, cy + 2, C.grey4)
  }
  for (let t = tiers - 1; t >= 0; t--) {
    const y = g - t * 5
    const inset = t * 2
    const n = Math.max(2, Math.floor((w - inset * 2) / 6))
    const hw = Math.floor((w - inset * 2) / n)
    for (let k = 0; k < n; k++) {
      const hx = x + inset + k * hw
      const mid = Math.abs(k - (n - 1) / 2) < 1
      const hh = mid && t === 0 ? 3 : 4
      a.rect(hx, y - hh, hw - 1, hh, (k + t) % 2 ? C.blue4 : C.blue5).vline(hx + hw - 2, y - hh, hh, C.blue3)
      a.hline(hx, y - hh - 1, hw - 1, roof[1]).set(hx + ((hw - 1) >> 1), y - hh - 2, roof[0])
      a.set(hx + (flip ? 1 : hw - 3), y - 2, lit ? C.gold5 : C.blue1).set(
        hx + (flip ? 1 : hw - 3),
        y - 1,
        C.blue1,
      )
    }
  }
  return finish(a)
}

const VIOLET: Ramp = [C.plum3, C.plum2, C.plum1, C.plum0]

function ringGate(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, VIOLET)
  const pw = w
  steps(a, x, g - 4, pw, 2, 2, 2, roof)
  const cw = Math.max(6, Math.min(w - 6, 10 + st))
  const ch = Math.max(4, Math.min(st * 5, H - 16))
  const cl = cx + 1 - (cw >> 1)
  wall(a, cl, g - 4 - ch, cw, ch, VIOLET, false)
  for (let y = g - 4 - ch + 2; y < g - 9; y += 5) a.hline(cl + 1, y, cw - 2, lit ? C.plum5 : C.plum4)
  a.rect(cx, g - 7, 2, 3, C.grey0).hline(cx, g - 8, 2, C.plum5)
  const R = Math.max(4, Math.min((w >> 1) + 1, 9, (H - ch - 6) >> 1))
  const cy = g - 4 - ch - R + 1
  ring(a, cx, cy, R, 2, lit ? C.grey9 : C.plum5, lit ? C.plum5 : C.plum4)
  ball(a, cx, cy, 1, [C.grey9, lit ? C.grey9 : C.plum5, C.plum4, C.plum3])
  return finish(a)
}

function halo(a: Art, cx: number, y: number, rx: number, back: boolean, lit: boolean) {
  for (let i = -rx; i <= rx + 1; i++) {
    const t = Math.abs(i - 0.5) / (rx + 0.5)
    const dy = Math.round(Math.sqrt(Math.max(0, 1 - t * t)) * 1.5)
    const yy = back ? y - dy : y + dy
    a.set(cx + i, yy, back ? C.plum3 : lit ? C.grey9 : C.plum5)
    if (!back) a.set(cx + i, yy + 1, C.plum4)
  }
}

function haloSpire(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, VIOLET)
  const bh = 5
  const sh = Math.max(10, Math.min(st * 6 + 8, H - 6))
  const sb = Math.max(3, Math.min(5, w >> 2))
  const rings: number[] = []
  for (let y = g - bh - 4; y > g - bh - sh + 4; y -= 6) rings.push(y)
  const rx = Math.max(4, Math.min((w >> 1) + 1, sb + 5))
  for (const y of rings) halo(a, cx, y, rx - Math.floor((g - y) / 14), true, lit)
  for (let j = 0; j < sh; j++) {
    const half = Math.max(1, Math.round(sb * (1 - j / sh) + 0.4))
    const y = g - bh - j - 1
    a.hline(cx - half + 1, y, half * 2, VIOLET[1])
      .set(cx - half + 1, y, VIOLET[0])
      .set(cx + half, y, VIOLET[2])
  }
  a.vline(cx, g - bh - sh - 2, 2, lit ? C.grey9 : C.plum5)
  wall(a, x + 1, g - bh, w - 2, bh, VIOLET, false)
  a.hline(x, g - bh - 1, w, roof[1]).hline(x + 1, g - bh - 2, w - 2, roof[0])
  for (let i = x + 3; i < x + w - 3; i += 4) a.vline(i, g - bh + 1, 3, lit ? C.plum5 : C.plum4)
  a.rect(cx, g - 4, 2, 4, C.grey0)
  for (const y of rings) halo(a, cx, y, rx - Math.floor((g - y) / 14), false, lit)
  return finish(a)
}

const SCORCH: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]
const FUSED: Ramp = [C.grey9, C.green5, C.green4, C.blue4]

function glassPool(a: Art, x: number, g: number, w: number) {
  for (let i = 0; i < w; i++) {
    a.set(x + i, g - 1, i % 5 === 1 ? FUSED[0] : FUSED[2])
    if (i > 0 && i < w - 1) a.set(x + i, g - 2, i % 4 === 2 ? FUSED[0] : FUSED[1])
  }
}

function sign(a: Art, x: number, g: number) {
  a.vline(x + 1, g - 5, 5, C.grey5)
  a.rect(x, g - 8, 3, 3, C.gold4).set(x + 1, g - 7, C.grey1)
}

function slumpHouse(look: Look): Art {
  const { a, w, x, g, st, H, flip } = site(look)
  const roof = roofOf(look, SCORCH)
  const h0 = Math.max(8, Math.min(st * 6 + 4, H - 5))
  const lean = st >= 3 ? 1 : 0
  for (let i = 0; i < w; i++) {
    const t = (flip ? i : w - 1 - i) / Math.max(1, w - 1)
    const h = Math.max(4, Math.round(h0 * (1 - 0.5 * t * t)))
    for (let j = 0; j < h; j++) {
      const sx = x + i + (lean ? Math.floor((j * (flip ? -1 : 1)) / 8) : 0)
      a.set(
        sx,
        g - 1 - j,
        j === h - 1 || j === h - 2 ? roof[j === h - 1 ? 0 : 2] : i >= w - 2 ? SCORCH[2] : SCORCH[1],
      )
    }
    const k = (i * 7 + look.variant * 3) % 11
    if (k < 3 && h > 6) a.vline(x + i, g - h + 2, k + 1, k === 0 ? FUSED[1] : FUSED[2])
  }
  for (let f = 0; f * 6 + 8 < h0; f++)
    for (let i = 2 + f; i < w - 3; i += 5) {
      const t = (flip ? i : w - 1 - i) / Math.max(1, w - 1)
      if (Math.round(h0 * (1 - 0.5 * t * t)) > f * 6 + 8)
        a.rect(x + i, g - 6 - f * 6, 2, 2 + ((i + f) % 2), C.grey0)
    }
  glassPool(a, flip ? x + (w >> 1) : x - 3, g, (w >> 1) + 3)
  sign(a, flip ? x - 3 : x + w, g)
  return finish(a)
}

function glassMound(look: Look): Art {
  const { a, w, g, cx, st, H } = site(look)
  const roof = roofOf(look, SCORCH)
  const wh = Math.max(4, Math.min(st * 6, H - (w >> 1) - 6))
  const half = Math.min((w >> 1) - 1, 8)
  const top = g - wh - half - 2
  const wy = gable(a, cx, top, half, roof, null, 2, false, 1)
  for (let d = 2; d < half; d += 3) a.set(cx - d, top + d + 1, C.grey0).set(cx + 1 + d, top + d + 1, C.grey0)
  for (let y = wy; y < g; y++)
    a.hline(cx - half + 2, y, half * 2 - 2, SCORCH[1]).set(cx + half - 1, y, SCORCH[2])
  for (let y = wy + 1; y < g - 3; y += 5)
    a.rect(cx - half + 4, y, 2, 2, C.grey0).rect(cx + half - 4, y, 2, 2, C.grey0)
  const r = radius(Math.min(10, (w >> 1) + 1))
  const gh = Math.max(4, Math.round((g - wy) * 0.55))
  for (let i = -r + 1; i <= r; i++) {
    const t = (i - 0.5) / r
    const h = Math.max(2, Math.round(gh * Math.sqrt(Math.max(0, 1 - t * t))))
    for (let j = 0; j < h; j++) {
      const c = j === h - 1 ? FUSED[0] : t < -0.3 ? FUSED[1] : t > 0.5 ? FUSED[3] : FUSED[2]
      a.set(cx + i, g - 1 - j, c)
    }
    if ((i + r) % 4 === 1) a.vline(cx + i, g - h - 2, 2, FUSED[1])
  }
  a.set(cx - (r >> 1), g - gh + 2, C.grey9).set(cx - (r >> 1) + 1, g - gh + 3, C.grey9)
  return finish(a)
}

const IVORY: Ramp = [C.grey9, C.grey9, C.grey8, C.tan5]
const TENEMENT: Ramp = [C.grey4, C.grey3, C.grey3, C.grey2]
const GILT: Ramp = [C.gold5, C.gold4, C.gold3, C.gold2]

function tenement(
  a: Art,
  x: number,
  g: number,
  w: number,
  h: number,
  lit: boolean,
  roof: Ramp,
  seed: number,
) {
  wall(a, x, g - h, w, h, TENEMENT, false)
  for (let y = g - h + 2; y < g - 2; y += 4)
    for (let i = 1; i + 1 < w; i += 3)
      a.set(x + i, y, lit && (i * 3 + y + seed) % 7 === 0 ? C.gold2 : C.grey1)
  slabRoof(a, x - 1, g - h - 2, w + 2, 2, roof, 0, false)
}

function spireOver(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, TENEMENT)
  const sw = w >= 22 ? 8 : 6
  const sh = Math.max(14, Math.min(st * 6 + 14, H - 2))
  const th = Math.max(5, Math.min(st * 5 + 2, sh - 10))
  const tw = (w - sw) >> 1
  if (tw >= 3) {
    tenement(a, x, g, tw, th, lit, roof, 1)
    tenement(a, x + w - tw, g, tw, Math.max(4, th - 2), lit, roof, 4)
  }
  const bx = cx + 1 - (sw >> 1)
  const bh = sh - 8
  drum(a, bx, g - bh, sw, bh, IVORY)
  for (let y = g - bh + 3; y < g - 4; y += 5) a.hline(bx, y, sw, C.gold4)
  a.rect(cx, g - 4, 2, 4, C.gold2)
  for (let j = 0; j < 8; j++) {
    const half = Math.max(1, Math.round((sw / 2) * (1 - j / 8)))
    a.hline(cx - half + 1, g - bh - 1 - j, half * 2, j % 3 === 2 ? GILT[2] : GILT[1]).set(
      cx - half + 1,
      g - bh - 1 - j,
      GILT[0],
    )
  }
  a.set(cx, g - bh - 9, lit ? C.blue5 : C.gold5).set(cx + 1, g - bh - 9, lit ? C.blue5 : C.gold5)
  return finish(a)
}

function palaceOn(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, TENEMENT)
  const pw = Math.max(6, Math.min(w - 4, Math.round(w * 0.55)) & ~1)
  const r = pw >= 12 ? 3 : 2
  const ph = 5
  const th = Math.max(6, Math.min(st * 5 + 3, H - ph - r - 6))
  tenement(a, x, g, w, th, lit, roof, 2)
  a.rect(flip ? x + 2 : x + w - 5, g - 4, 3, 4, C.grey1)
  const px = cx + 1 - (pw >> 1)
  const py = g - th - 2 - ph
  wall(a, px, py, pw, ph, IVORY, false)
  for (let i = px + 1; i < px + pw - 1; i += 2) a.vline(i, py + 1, ph - 2, C.grey7)
  a.hline(px - 1, py - 1, pw + 2, C.gold4).hline(px - 1, py, pw + 2, C.gold3)
  dome(a, cx, py - r - 1, r, GILT)
  for (const rx of [px, px + pw - 1]) a.vline(rx, py - 4, 3, C.gold3).set(rx, py - 5, lit ? C.blue5 : C.blue4)
  return finish(a)
}

const HALL: Ramp = [C.tan2, C.tan1, C.tan0, C.grey2]
const DUSK_ROOF: Ramp = [C.grey4, C.grey3, C.grey2, C.grey1]

function bulb(a: Art, x: number, y: number, wire: number, lit: boolean) {
  a.vline(x, y, wire, C.grey2)
  a.set(x, y + wire, C.gold5).set(x, y + wire + 1, C.gold3)
  if (lit)
    a.set(x - 1, y + wire, C.gold3)
      .set(x + 1, y + wire, C.gold3)
      .set(x, y + wire + 2, C.gold2)
}

function dimHall(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DUSK_ROOF)
  const wh = Math.max(7, Math.min(st * 6 + 3, H - 7))
  const rh = w >= 22 ? 5 : 4
  wall(a, x, g - wh, w, wh, HALL, false)
  for (let i = 2; i < w - 2; i += 4) {
    if (Math.abs(x + i - cx) < 3) continue
    a.rect(x + i, g - wh + 2, 2, wh - 4, C.grey1).set(x + i, g - wh + 2, C.grey2)
  }
  a.rect(cx - 1, g - 6, 4, 6, C.grey1).vline(cx + 1, g - 6, 6, C.grey2)
  slabRoof(a, x - 1, g - wh - rh, w + 2, rh, roof, 2)
  bulb(a, cx, g - wh, 2, lit)
  a.rect(flip ? x + 1 : x + w - 3, g - wh - rh - 3, 2, 3, C.grey3)
  return finish(a)
}

function vaultHall(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, DUSK_ROOF)
  const r = radius(Math.min(10, w >> 1))
  const bh = Math.max(3, Math.min(st * 6 - 2, H - r - 4))
  wall(a, cx + 1 - r, g - bh, r * 2, bh, HALL, false)
  dome(a, cx, g - bh - r, r, roof)
  const ar = Math.max(2, r - 2)
  for (let j = 0; j < ar + bh - 1; j++) {
    const y = g - bh - ar + j
    const t = j < ar ? (j + 1) / ar : 1
    const half = Math.max(1, Math.round(ar * Math.sqrt(Math.min(1, t * (2 - t)))))
    a.hline(cx - half + 1, y, half * 2, C.grey1)
  }
  for (let i = -ar + 2; i < ar; i += 3) a.vline(cx + i, g - bh - ar + 2, ar + bh - 3, C.grey2)
  for (let y = g - bh - 1; y > g - bh - ar; y -= 4) a.hline(cx - ar + 2, y, ar * 2 - 2, C.grey2)
  bulb(a, cx, g - bh - ar + 1, Math.max(2, ar >> 1), lit)
  a.rect(cx, g - 4, 2, 4, C.tan0)
  return finish(a)
}

const GUN: Ramp = [C.grey6, C.grey5, C.grey4, C.grey3]
const GUN_ROOF: Ramp = [C.grey5, C.grey4, C.grey3, C.grey2]

function emberOf(lit: boolean) {
  return lit ? C.gold5 : C.red5
}

function turret(a: Art, cx: number, y: number, r: number, roof: Ramp, dir: number, lit: boolean) {
  dome(a, cx, y, r, roof)
  const by = y + (r >> 1)
  for (let k = 1; k <= r + 2; k++) a.set(cx + (dir > 0 ? r + k - 1 : -r - k + 2), by - (k >> 1), C.grey2)
  a.set(cx + (dir > 0 ? r * 2 + 2 : -r * 2), by - ((r + 3) >> 1), emberOf(lit))
}

function bastion(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, GUN_ROOF)
  const bh = Math.max(7, Math.min(st * 6 + 3, H - 9))
  const slope = Math.min(3, w >> 3) + 1
  for (let j = 0; j < bh; j++) {
    const inset = Math.floor(((bh - 1 - j) * slope) / bh)
    const y = g - bh + j
    a.hline(x + inset, y, w - inset * 2, j % 5 === 0 ? GUN[0] : GUN[1])
      .set(x + w - 1 - inset, y, GUN[2])
      .set(x + w - 2 - inset, y, GUN[2])
  }
  for (let y = g - bh + 3; y < g - 4; y += 5)
    for (let i = 4; i < w - 4; i += 5) a.hline(x + i, y, 2, emberOf(lit))
  a.rect(cx - 1, g - 5, 4, 5, C.grey2).hline(cx - 1, g - 5, 4, C.red4)
  const r = w >= 22 ? 4 : 3
  turret(a, flip ? x + slope + r : x + w - slope - r - 2, g - bh - r, r, roof, flip ? -1 : 1, lit)
  return finish(a)
}

function twinTurrets(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit } = site(look)
  const roof = roofOf(look, GUN_ROOF)
  const [band, bandShade] = accent(look)
  const tw = w >= 22 ? 6 : 4
  const th = Math.max(9, Math.min(st * 6 + 6, H - 8))
  const wh = Math.max(5, th - 5)
  wall(a, x + tw, g - wh, w - tw * 2, wh, GUN, false)
  for (let i = x + tw; i < x + w - tw; i += 3) a.rect(i, g - wh - 2, 2, 2, GUN[0])
  a.rect(cx, g - 5, 2, 5, C.grey1).set(cx, g - 5, emberOf(lit))
  a.vline(cx, g - wh - 7, 5, C.grey4)
    .rect(cx + 1, g - wh - 7, 3, 2, band)
    .hline(cx + 1, g - wh - 5, 2, bandShade)
  for (const tx of [x, x + w - tw]) {
    drum(a, tx, g - th, tw, th, GUN)
    for (let y = g - th + 3; y < g - 3; y += 5) a.set(tx + (tw >> 1) - 1, y, emberOf(lit))
    const tc = tx + (tw >> 1) - 1
    dome(a, tc, g - th - (tw >> 1), tw >> 1, roof)
    a.vline(tc, g - th - (tw >> 1) - 3, 3, C.grey2).set(tc, g - th - (tw >> 1) - 4, emberOf(lit))
  }
  return finish(a)
}

const CONCRETE: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const DECK: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]

function sea(a: Art, x: number, g: number, w: number) {
  for (let i = 0; i < w; i++) {
    a.set(x + i, g - 1, C.blue2)
    a.set(x + i, g - 2, i % 4 === 1 ? C.blue5 : C.blue3)
  }
}

function stack(a: Art, cx: number, base: number, h: number, half: number) {
  for (let j = 0; j < h; j++) {
    const t = j / Math.max(1, h - 1)
    const hw = Math.max(2, Math.round(half * (0.62 + 0.38 * Math.pow(2 * t - 1.2, 2) * 0.9)))
    const y = base - 1 - j
    for (let i = -hw + 1; i <= hw; i++) {
      const u = (i + hw - 0.5) / (hw * 2)
      a.set(cx + i, y, u > 0.8 ? CONCRETE[3] : u > 0.55 ? CONCRETE[2] : u < 0.2 ? CONCRETE[0] : CONCRETE[1])
    }
  }
  const top = base - h
  a.hline(cx - half + 2, top + 2, half * 2 - 2, C.red4)
}

function steam(a: Art, cx: number, y: number) {
  a.hline(cx - 1, y, 4, C.grey9)
    .hline(cx, y - 1, 4, C.grey9)
    .hline(cx + 1, y - 2, 3, C.grey8)
}

function deck(a: Art, x: number, y: number, w: number) {
  a.hline(x, y, w, DECK[0]).hline(x, y + 1, w, DECK[2])
  for (let i = x + 1; i < x + w - 1; i += 4) a.vline(i, y + 2, 1, DECK[3])
}

function seaPlatform(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DECK)
  const legs = 4
  const dy = g - 2 - legs - 2
  for (let i = x + 1; i < x + w; i += Math.max(4, (w - 2) >> 1)) a.vline(i, dy + 2, g - dy - 2, C.grey4)
  a.vline(x + w - 2, dy + 2, g - dy - 2, C.grey4)
  sea(a, x - 3, g, w + 6)
  deck(a, x - 1, dy, w + 2)
  const half = w >= 22 ? 5 : 4
  const sh = Math.max(8, Math.min(st * 5 + 8, H - legs - 10))
  const scx = flip ? x + half : x + w - half - 1
  stack(a, scx, dy, sh, half)
  steam(a, scx, dy - sh - 1)
  const hw = Math.max(4, w - half * 2 - 3)
  const hx = flip ? x + half * 2 + 2 : x
  const hh = Math.max(4, Math.min(st * 5, sh - 3))
  wall(a, hx, dy - hh, hw, hh, CONCRETE, false)
  for (let y = dy - hh + 1; y < dy - 2; y += 5)
    for (let i = 1; i + 2 < hw; i += 3) pane(a, hx + i, y, 2, 2, lit)
  flatRoof(a, hx - 1, dy - hh - 2, hw + 2, 2, roof)
  a.hline(hx, dy - 1, hw, C.blue4)
  return finish(a)
}

function twinStacks(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, DECK)
  const decks = Math.max(1, Math.min(st, Math.floor((H - 16) / 6)))
  sea(a, x - 3, g, w + 6)
  for (const px of [x + 1, x + w - 3])
    a.rect(px, g - 2 - decks * 6 - 2, 2, decks * 6 + 2, C.grey4).vline(
      px + 1,
      g - 2 - decks * 6 - 2,
      decks * 6 + 2,
      C.grey3,
    )
  let y = g - 4
  for (let d = 0; d < decks; d++) {
    deck(a, x - 1, y, w + 2)
    if (d < decks - 1) {
      a.rect(x + 3, y - 4, w - 6, 4, C.grey7).hline(x + 3, y - 4, w - 6, C.grey8)
      for (let i = x + 4; i < x + w - 4; i += 3) a.set(i, y - 2, lit ? C.gold5 : C.blue4)
    }
    y -= 6
  }
  const top = g - 4 - (decks - 1) * 6
  const hw = Math.max(4, Math.min(8, w - 12))
  const hx = cx + 1 - (hw >> 1)
  wall(a, hx, top - 5, hw, 5, CONCRETE, false)
  pane(a, hx + 1, top - 3, hw - 2, 2, lit)
  flatRoof(a, hx - 1, top - 7, hw + 2, 2, roof)
  const half = 3
  const sh = Math.max(6, Math.min(10, H - (g - top) - 6))
  for (const sx of [x + half - 1, x + w - half - 1]) {
    stack(a, sx, top, sh, half)
    steam(a, sx, top - sh - 1)
  }
  const bx = flip ? x + w - 1 : x
  a.vline(flip ? bx - half * 2 - 2 : bx + half * 2 + 1, top - sh - 3, sh + 3, C.gold3)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  reactor_towns: (look) => pick(look, [ringHomes, sphereCourt])(look),
  plasma_priests: (look) => pick(look, [ringGate, haloSpire])(look),
  meltdown_zone: (look) => pick(look, [slumpHouse, glassMound])(look),
  energy_barons: (look) => pick(look, [spireOver, palaceOn])(look),
  brownout_age: (look) => pick(look, [dimHall, vaultHall])(look),
  starfire_legion: (look) => pick(look, [bastion, twinTurrets])(look),
  deuterium_coast: (look) => pick(look, [seaPlatform, twinStacks])(look),
}
