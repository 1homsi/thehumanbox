import { Art, C, finish, gable, isLit, slabRoof, wall } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { accent, roofOf, side } from '../homes.ts'
import { dome } from '../shapes.ts'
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
  tall: boolean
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
  return {
    a,
    w,
    x,
    g: a.h - 2,
    cx: x + (w >> 1) - 1,
    st,
    H,
    lit: isLit(look),
    flip: side(look) === 0,
    tall: look.kind === 'Apartment' || look.kind === 'Skyscraper',
  }
}

const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(v, Math.max(lo, hi)))

const RADII = [2, 3, 4, 5, 6, 7, 8, 9, 10, 12, 14, 16, 20]
const radius = (n: number) => RADII.filter((r) => r <= Math.max(2, n)).pop() ?? 2

const DATA: Ramp = [C.grey9, C.green5, C.green4, C.green3]

function sleeper(a: Art, x: number, y: number, n: number, lit: boolean) {
  a.hline(x, y, n, C.green0)
    .hline(x, y + 1, n, C.green0)
    .set(x, y, C.tan4)
    .hline(x + 1, y + 1, Math.max(1, n - 1), C.grey8)
  if (n >= 3) a.set(x + n - 1, y, lit ? C.gold5 : C.green4)
}

function latticeRack(look: Look): Art {
  const { a, w, x, g, st, H, lit } = site(look)
  const [band, bandShade] = accent(look)
  const h = clamp(st * 6 + 5, 9, H - 6)
  const top = g - h
  a.rect(x, top, w, h - 2, C.green1)
  for (let y = top; y < g - 2; y += 5) a.hline(x, y, w, y === top ? band : DATA[1])
  a.hline(x, g - 3, w, bandShade)
  const cols: number[] = []
  for (let i = 0; i < w; i += 6) cols.push(x + i)
  if (cols[cols.length - 1] !== x + w - 1) cols.push(x + w - 1)
  for (const c of cols) a.vline(c, top, h - 2, c === x ? DATA[0] : DATA[2])
  for (let k = 0; k + 1 < cols.length; k++)
    for (let y = top + 1; y + 3 < g - 2; y += 5) {
      const n = cols[k + 1] - cols[k] - 2
      if (n >= 2) sleeper(a, cols[k] + 1 + ((k + (y >> 2)) & 1), y + 1, Math.min(n, 4), lit)
    }
  for (const c of [cols[0], cols[cols.length - 1]]) a.vline(c, g - 2, 2, C.grey5)
  for (let k = 0; k < cols.length; k++) {
    const c = cols[k]
    const up = k % 2 ? 2 : 3
    for (let j = 1; j <= up; j++) a.set(c, top - j, j === up ? C.grey9 : DATA[1])
  }
  return finish(a)
}

function prism(a: Art, cx: number, top: number, pw: number, h: number, ramp: Ramp) {
  const hw = pw >> 1
  for (let j = 0; j < h; j++) {
    const half = Math.min(hw, j + 1)
    for (let i = -half + 1; i <= half; i++) {
      const t = (i + half - 0.5) / (half * 2)
      a.set(cx + i, top + j, t < 0.3 ? ramp[0] : t < 0.62 ? ramp[1] : t < 0.9 ? ramp[2] : ramp[3])
    }
  }
}

function crystalSpire(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const [band] = accent(look)
  const pw = clamp(Math.round(w * 0.5), 6, 14)
  const h = clamp(st * 6 + 12, 14, H - 2)
  prism(a, cx, g - h, pw, h, DATA)
  for (let y = g - h + (pw >> 1) + 1; y + 2 < g - 1; y += 4) sleeper(a, cx - (pw >> 1) + 2, y, pw - 3, lit)
  const s = flip ? -1 : 1
  const sw = clamp(pw - 4, 4, 8)
  const sh = clamp(Math.round(h * 0.55), 8, h - 4)
  const sx = cx + s * ((pw >> 1) + (sw >> 1))
  if (sx - (sw >> 1) >= x - 6 && sx + (sw >> 1) <= x + w + 6) {
    prism(a, sx, g - sh, sw, sh, DATA)
    sleeper(a, sx - (sw >> 1) + 2, g - sh + (sw >> 1) + 1, sw - 3, lit)
  }
  const ox = cx - s * ((pw >> 1) + 2)
  prism(a, ox, g - 6, 4, 6, DATA)
  a.hline(cx - (pw >> 1) + 1, g - 1, pw, band)
  return finish(a)
}

const BRICK: Ramp = [C.red4, C.red3, C.red3, C.red2]
const OLD_ROOF: Ramp = [C.tan2, C.tan1, C.tan0, C.gold0]
const CLAP: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]

function sash(a: Art, x: number, y: number, lit: boolean) {
  a.rect(x, y, 3, 3, C.grey9)
    .set(x + 1, y + 1, lit ? C.gold4 : C.blue2)
    .set(x + 1, y, lit ? C.gold5 : C.blue3)
}

function fence(a: Art, x: number, g: number, n: number) {
  if (n < 2) return
  a.hline(x, g - 2, n, C.grey8)
  for (let i = 0; i < n; i += 2) a.vline(x + i, g - 3, 3, C.grey9)
}

function oldCottage(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const roof = roofOf(look, OLD_ROOF)
  const rh = clamp(Math.round(w / 5), 4, 7)
  const h = clamp(st * 6 + 3, 7, H - rh - 6)
  wall(a, x, g - h, w, h, BRICK)
  const d = flip ? x + 2 : x + w - 5
  for (let f = 0; f * 6 + 3 < h - 1; f++)
    for (let i = 2; i + 3 <= w - 1; i += 5) {
      const wx = x + i
      const wy = g - h + 2 + f * 6
      if (wy + 3 > g - 5 && wx + 3 > d - 1 && wx < d + 4) continue
      if (wy + 3 < g) sash(a, wx, wy, lit)
    }
  a.rect(d, g - 5, 3, 5, C.tan1)
    .hline(d, g - 5, 3, C.tan2)
    .set(d + 2, g - 3, C.gold4)
  slabRoof(a, x - 1, g - h - rh, w + 2, rh, roof, 2)
  const ch = flip ? x + w - 4 : x + 2
  a.rect(ch, g - h - rh - 3, 2, 4, C.red2).hline(ch, g - h - rh - 3, 2, C.red3)
  fence(a, x - 5, g, 4)
  fence(a, x + w + 1, g, 4)
  return finish(a)
}

function oldGable(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const roof = roofOf(look, OLD_ROOF)
  const half = clamp((w >> 1) + 1, 4, 10)
  const gh = Math.ceil(half / 2) + 2
  const h = clamp(st * 6 + 2, 6, H - gh - 4)
  const top = g - h
  const bw = Math.min(w, half * 2 - 2)
  const bx = cx + 1 - (bw >> 1)
  wall(a, bx, top, bw, h, CLAP, false)
  for (let y = top + 2; y < g - 1; y += 2) a.hline(bx, y, bw, CLAP[1])
  gable(a, cx, top - gh, half, roof, CLAP, 2, true, 1)
  for (let f = 0; f * 6 + 4 < h; f++)
    for (const wx of [bx + 1, bx + bw - 4]) {
      const wy = top + 1 + f * 6
      if (wy + 3 < g - 5 || (f === 0 && h < 10)) sash(a, wx, wy, lit)
    }
  const px = flip ? bx + bw : bx - 5
  a.hline(px, g - 5, 5, roof[1]).vline(flip ? px + 4 : px, g - 4, 4, C.grey9)
  a.rect(cx, g - 5, 2, 5, C.red2).set(cx + 1, g - 3, C.gold4)
  fence(a, flip ? bx - 4 : bx + bw + 1, g, 3)
  return finish(a)
}

const CHROME: Ramp = [C.grey9, C.grey8, C.grey6, C.grey4]
const FLESH: Ramp = [C.plum5, C.red4, C.red3, C.plum2]

function glint(a: Art, x: number, y: number, w: number, h: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++)
      if ((i + j) % 6 === 0 && a.get(x + i, y + j) === CHROME[1]) a.set(x + i, y + j, C.blue5)
}

function pit(a: Art, x: number, g: number, pw: number) {
  a.hline(x, g - 3, pw, C.grey5)
    .hline(x, g - 2, pw, FLESH[1])
    .hline(x, g - 1, pw, FLESH[2])
  a.set(x, g - 2, C.grey4).set(x + pw - 1, g - 2, C.grey4)
  for (let i = 2; i < pw - 2; i += 3) a.set(x + i, g - 2, FLESH[0]).set(x + i + 1, g - 3, FLESH[1])
}

function crest(a: Art, cx: number, y: number, n: number, look: Look) {
  const [band, bandShade] = accent(look)
  for (let k = -n; k <= n; k++) {
    const len = n + 1 - Math.abs(k)
    a.vline(cx + k + (k > 0 ? 1 : 0), y - len, len, k <= 0 ? band : bandShade)
  }
  a.vline(cx, y - n - 2, 2, C.grey9).vline(cx + 1, y - n - 2, 2, C.grey9)
}

function chromeCitadel(look: Look): Art {
  const { a, w, x, g, cx, st, H, lit, flip } = site(look)
  const run = clamp(Math.floor((w - 6) / (clamp(st + 1, 2, 5) * 2)), 1, 4)
  const n = clamp(Math.min(st + 1, Math.floor((w - 2) / (2 * run)) + 1), 2, 5)
  const rise = clamp(Math.floor((H - 10) / n), 3, 7)
  for (let s = 0; s < n; s++) {
    const inset = s * run
    const tw = w - inset * 2
    const y = g - (s + 1) * rise
    a.rect(x + inset, y, tw, rise, CHROME[1]).hline(x + inset, y, tw, CHROME[0])
    a.vline(x + inset + tw - 1, y + 1, rise - 1, CHROME[3]).vline(
      x + inset + tw - 2,
      y + 1,
      rise - 1,
      CHROME[2],
    )
    for (let i = x + inset + 2; i < x + inset + tw - 3; i += 4) a.set(i, y + 2, lit ? C.red5 : C.grey2)
  }
  glint(a, x, g - n * rise, w, n * rise)
  const pw = clamp(Math.round(w * 0.45), 5, 14)
  pit(a, flip ? x + w - pw - 1 : x + 1, g, pw)
  a.rect(cx, g - 6, 2, 3, C.grey1)
  crest(a, cx, g - n * rise, clamp(n, 2, 4), look)
  return finish(a)
}

function vat(a: Art, x: number, g: number, vw: number, vh: number) {
  a.rect(x, g - vh, vw, vh, C.blue5)
  a.rect(x + 1, g - vh + 2, vw - 2, vh - 3, FLESH[1]).hline(x + 1, g - vh + 2, vw - 2, FLESH[0])
  a.vline(x + vw - 2, g - vh + 3, vh - 4, FLESH[2])
  a.hline(x - 1, g - vh - 1, vw + 2, CHROME[2]).hline(x - 1, g - 1, vw + 2, CHROME[3])
}

function chromeSpike(look: Look): Art {
  const { a, w, g, cx, st, H, lit, flip } = site(look)
  const tw = clamp(Math.round(w * 0.4), 5, 12)
  const h = clamp(st * 7 + 12, 15, H - 4)
  const tx = cx + 1 - (tw >> 1)
  for (let j = 0; j < h; j++) {
    const half = Math.min(tw >> 1, 1 + (j >> 1))
    const y = g - h + j
    a.hline(cx + 1 - half, y, half * 2, CHROME[1])
      .set(cx + 1 - half, y, CHROME[0])
      .set(cx + half, y, CHROME[3])
    if (half >= 3) a.set(cx + half - 1, y, CHROME[2])
  }
  glint(a, tx, g - h, tw, h)
  for (let y = g - h + 8; y < g - 5; y += 5) a.hline(cx, y, 2, lit ? C.red5 : C.plum2)
  a.rect(cx, g - 4, 2, 4, C.grey1)
  const s = flip ? -1 : 1
  const vw = clamp(Math.round(w * 0.28), 4, 8)
  const vx = s > 0 ? tx + tw + 1 : tx - vw - 1
  vat(a, vx, g, vw, clamp(Math.round(h * 0.35), 6, 12))
  const pw = clamp(w - tw - vw - 4, 3, 10)
  pit(a, s > 0 ? tx - pw - 1 : tx + tw + 1, g, pw)
  crest(a, cx, g - h + 2, 2, look)
  return finish(a)
}

const BONE: Ramp = [C.grey9, C.tan5, C.tan4, C.tan3]
const SINEW: Ramp = [C.red3, C.red2, C.red1, C.plum1]

function ribChapel(look: Look): Art {
  const { a, w, x, g, cx, st, H, flip } = site(look)
  const [band, bandShade] = accent(look)
  const hw = w >> 1
  const tip = clamp(hw + 2, 5, 14)
  const body = clamp(st * 6 - 2, 2, H - tip - 8)
  const h = tip + body
  const top = g - h
  for (let j = 0; j < h; j++) {
    const t = Math.min(1, (j + 1) / tip)
    const half = Math.max(1, Math.round(hw * Math.sqrt(1 - (1 - t) * (1 - t))))
    const y = top + j
    a.hline(cx + 1 - half, y, half * 2, j % 3 === 0 ? SINEW[0] : SINEW[1])
    a.set(cx + 1 - half, y, BONE[1]).set(cx + half, y, BONE[2])
  }
  for (let i = x + 3; i < x + w - 3; i += 3) {
    for (let y = g - 1; y > top; y--) {
      const left = a.get(i - 1, y - 1) === 0 || a.get(i + 1, y - 1) === 0
      a.set(i, y, i < cx ? BONE[1] : BONE[2])
      if (left) break
    }
  }
  a.rect(cx, g - 6, 2, 6, C.grey0)
    .set(cx, g - 7, BONE[0])
    .set(cx + 1, g - 7, BONE[0])
  for (let k = 0; k < 4; k++)
    a.hline(cx - (k & 1 ? 0 : 1), top - 2 - k * 2, k & 1 ? 2 : 4, BONE[k & 1 ? 2 : 0])
  a.vline(cx, top - 9, 9, BONE[1])
  const cx2 = flip ? x - 3 : x + w + 2
  for (let j = 0; j < 4; j++)
    a.set(cx2 + (flip ? j : -j), g - 1 - j * 2, band).set(cx2 + (flip ? j : -j), g - 2 - j * 2, bandShade)
  return finish(a)
}

function horn(a: Art, x: number, g: number, h: number, dir: number) {
  for (let j = 0; j < h; j++) {
    const t = j / Math.max(1, h - 1)
    const off = Math.round(dir * 3 * t * t)
    const thick = j > h - 3 ? 1 : 2
    a.hline(x + off - (dir < 0 ? thick - 1 : 0), g - 1 - j, thick, j % 4 === 3 ? BONE[2] : BONE[0])
  }
}

function boneApse(look: Look): Art {
  const { a, w, g, cx, st, H } = site(look)
  const [band, bandShade] = accent(look)
  const r = radius(clamp((w >> 1) - 2, 3, 10))
  const bh = clamp(st * 6 - 6, 0, H - r - 12)
  const bw = r * 2
  if (bh) {
    a.rect(cx + 1 - r, g - bh, bw, bh, SINEW[1]).vline(cx + r, g - bh, bh, SINEW[2])
    for (let y = g - bh + 2; y < g - 1; y += 4) a.hline(cx + 1 - r, y, bw, BONE[2])
  }
  dome(a, cx, g - bh - r, r, SINEW)
  for (let i = -r + 2; i < r; i += 3) a.vline(cx + i, g - bh - r + 2, r - 2, BONE[1])
  const hh = clamp(r * 2 + bh + 4, 8, H - 2)
  horn(a, cx - r - 1, g, hh, 1)
  horn(a, cx + r + 2, g, hh, -1)
  a.rect(cx - 1, g - bh - r + 2, 4, 3, BONE[0])
    .set(cx, g - bh - r + 3, C.grey0)
    .set(cx + 1, g - bh - r + 3, C.grey0)
  a.rect(cx, g - 4, 2, 4, C.grey0)
  a.hline(cx - r - 1, g - hh + 3, 3, band).hline(cx + r, g - hh + 3, 3, bandShade)
  return finish(a)
}

const SWARM: Ramp = [C.grey6, C.grey4, C.grey3, C.grey2]

function speck(a: Art, cx: number, cy: number, rx: number, ry: number, seed: number, look: Look) {
  const [band] = accent(look)
  const lit = isLit(look)
  for (let j = -ry; j <= ry; j++)
    for (let i = -rx; i <= rx; i++) {
      const d = (i * i) / (rx * rx) + (j * j) / (ry * ry)
      const n = (((i * 7 + j * 13 + seed * 5 + 100) % 11) + 11) % 11
      if (d > 1.15) continue
      if (d > 0.8 && n > 4) continue
      const c =
        n === 0
          ? lit
            ? C.gold5
            : C.blue5
          : n === 3
            ? band
            : (i + j) & 1
              ? SWARM[1]
              : i < 0
                ? SWARM[0]
                : SWARM[2]
      a.set(cx + i, cy + j, c)
    }
}

function swarmCloud(look: Look): Art {
  const { a, w, cx, g, st, H, flip } = site(look)
  const rx = clamp((w >> 1) - 1, 4, 16)
  const n = clamp(Math.ceil(st / 2), 1, 3)
  const ry = clamp(Math.floor((H - 8) / (n * 2)) - 1, 3, Math.max(4, rx - 1))
  a.rect(cx - 1, g - 3, 4, 3, SWARM[3])
    .hline(cx - 1, g - 3, 4, SWARM[1])
    .set(cx + 1, g - 2, C.grey0)
  for (let k = 0; k < n; k++) {
    const r = Math.max(3, rx - k * 2)
    speck(a, cx + (flip ? -k : k), g - 4 - ry - k * (ry * 2 - 1), r, ry, k + look.variant, look)
  }
  for (let j = 0; j < 4; j++) a.set(cx + (j % 2 ? 1 : 0), g - 4 - j, SWARM[2])
  return finish(a)
}

function swarmFunnel(look: Look): Art {
  const { a, w, cx, g, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const h = clamp(st * 6 + 12, 14, H - 2)
  const top = (w >> 1) + 1
  for (let j = 0; j < h; j++) {
    const t = j / Math.max(1, h - 1)
    const half = Math.max(1, Math.round(1 + (top - 1) * (1 - t) * (1 - t * 0.3)))
    const sway = Math.round(Math.sin(t * 5 + look.variant) * 2) * (flip ? -1 : 1)
    const y = g - 1 - h + 1 + j
    for (let i = -half + 1; i <= half; i++) {
      const n = (((i * 5 + j * 3 + look.variant) % 9) + 9) % 9
      if (Math.abs(i) >= half - 1 && n > 5) continue
      const c =
        (j + (i >> 1)) % 6 === 0 ? band : n === 0 ? (lit ? C.gold5 : C.blue5) : i < 0 ? SWARM[1] : SWARM[2]
      a.set(cx + i + sway * (1 - t > 0.2 ? 1 : 0), y, c)
    }
  }
  a.hline(cx - 2, g - 1, 6, bandShade)
  return finish(a)
}

const GLASS: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const PLINTH: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]

function room(a: Art, x: number, y: number, w: number, h: number, k: number, lit: boolean) {
  const paper = k % 2 ? C.green3 : C.tan4
  a.rect(x, y, w, h, paper).hline(x, y + h - 1, w, C.tan1)
  if (w >= 5 && h >= 4) {
    a.hline(x + 1, y + h - 3, 3, C.red3)
      .hline(x + 1, y + h - 2, 3, C.red2)
      .set(x + 1, y + h - 4, C.red3)
    a.rect(x + w - 3, y + 1, 2, 2, k % 3 ? C.gold3 : C.blue3)
  }
  if (w >= 8) a.vline(x + w - 2, y + h - 4, 3, C.grey3).set(x + w - 2, y + h - 5, lit ? C.gold5 : C.gold4)
}

function tag(a: Art, x: number, y: number) {
  a.rect(x, y, 4, 2, C.grey9)
    .set(x + 1, y + 1, C.grey2)
    .set(x + 2, y, C.grey2)
}

function glassCase(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const lv = clamp(st, 1, Math.floor((H - 6) / 8))
  const fh = clamp(Math.floor((H - 6) / lv), 7, 9)
  a.rect(x - 1, g - 3, w + 2, 3, PLINTH[1])
    .hline(x - 1, g - 3, w + 2, PLINTH[0])
    .hline(x - 1, g - 1, w + 2, PLINTH[3])
  tag(a, flip ? x + w - 6 : x + 1, g - 3)
  for (let l = 0; l < lv; l++) {
    const y = g - 3 - (l + 1) * fh
    a.rect(x, y, w, fh, GLASS[1])
    room(a, x + 1, y + 1, w - 2, fh - 2, l + look.variant, lit)
    a.vline(x, y, fh, GLASS[0])
      .vline(x + w - 1, y, fh, GLASS[3])
      .hline(x, y, w, l === lv - 1 ? band : GLASS[2])
    for (let j = 1; j < Math.min(fh - 1, 5); j++) a.set(x + 1 + j, y + fh - 1 - j, GLASS[0])
  }
  a.hline(x - 1, g - 3 - lv * fh - 1, w + 2, bandShade)
  return finish(a)
}

function bellJar(look: Look): Art {
  const { a, w, g, cx, st, H, lit } = site(look)
  const [band, bandShade] = accent(look)
  const r = radius(clamp((w >> 1) - 1, 3, 12))
  const bh = clamp(st * 6 - 4, 2, H - r - 8)
  const jx = cx + 1 - r
  const jw = r * 2
  a.rect(jx - 2, g - 3, jw + 4, 3, PLINTH[1])
    .hline(jx - 2, g - 3, jw + 4, PLINTH[0])
    .hline(jx - 2, g - 1, jw + 4, PLINTH[3])
  tag(a, cx - 1, g - 2)
  a.rect(jx, g - 3 - bh, jw, bh, GLASS[1])
  dome(a, cx, g - 3 - bh - r, r, GLASS)
  a.rect(cx, g - 3 - bh - r - 2, 2, 2, GLASS[0])
  const hw = clamp(jw - 4, 4, 12)
  const hh = clamp(bh + r - 4, 4, 9 + st * 3)
  const hx = cx + 1 - (hw >> 1)
  room(a, hx, g - 3 - hh, hw, hh, look.variant + 1, lit)
  const half = (hw >> 1) + 1
  gable(
    a,
    cx,
    g - 3 - hh - Math.ceil(half / 2) - 1,
    half,
    roofOf(look, [C.red4, C.red3, C.red2, C.red1]),
    null,
    2,
    true,
  )
  for (let j = 0; j < Math.min(bh + r - 2, 8); j += 2) a.set(jx + 1, g - 5 - j, GLASS[0])
  a.hline(jx, g - 4, jw, band).set(jx + jw - 1, g - 4, bandShade)
  return finish(a)
}

const RUST: Ramp = [C.gold3, C.gold2, C.gold1, C.red1]

function corrode(a: Art, x: number, y: number, w: number, h: number, seed: number) {
  for (let j = 0; j < h; j++)
    for (let i = 0; i < w; i++) {
      const c = a.get(x + i, y + j)
      if (!c) continue
      const n = (i * 11 + j * 7 + seed * 3) % 29
      if (n === 0) a.set(x + i, y + j, C.grey0)
      else if (n === 5) a.set(x + i, y + j, C.tan2)
    }
}

function eye(a: Art, x: number, y: number, on: boolean) {
  a.rect(x - 1, y - 1, 5, 4, C.grey0)
  a.rect(x, y, 3, 2, on ? C.green5 : C.green1).set(x + 1, y, on ? C.grey9 : C.green2)
}

function stain(a: Art, x: number, y: number, n: number, g: number) {
  const k = Math.min(n, g - 2 - y)
  if (k < 1) return
  a.vline(x, y, k, C.grey1).set(x, y + k, C.grey0)
}

function rustDome(look: Look): Art {
  const { a, w, cx, g, st, H, lit, flip } = site(look)
  const [band] = accent(look)
  const r = radius(clamp((w >> 1) - 1, 3, 12))
  const bh = clamp(st * 6 - 6, 0, H - r - 6)
  const bw = r * 2
  if (bh) wall(a, cx + 1 - r, g - bh, bw, bh, RUST, false)
  dome(a, cx, g - bh - r, r, RUST)
  corrode(a, cx + 1 - r, g - bh - r, bw, bh + r, look.variant)
  const ey = g - bh - Math.max(2, r >> 1) - 1
  eye(a, cx - 3, ey, lit || look.variant % 4 < 2)
  eye(a, cx + 2, ey, lit && look.variant % 3 !== 0)
  for (let y = g - bh + 3; y < g - 4; y += 6) {
    eye(a, cx - r + 2, y, (y + look.variant) % 3 === 0)
    eye(a, cx + r - 4, y, lit)
  }
  stain(a, cx - 2, ey + 2, 3, g)
  stain(a, cx + 3, ey + 2, 2, g)
  a.rect(flip ? cx - r + 2 : cx + r - 4, g - 4, 3, 4, C.grey0)
  a.hline(cx - r + 2, g - bh - r + 2, 3, band)
  return finish(a)
}

function rustHulk(look: Look): Art {
  const { a, w, x, g, st, H, lit, flip } = site(look)
  const [band, bandShade] = accent(look)
  const h = clamp(st * 6 + 4, 8, H - 8)
  const lean = clamp(Math.round(w / 4), 2, 8)
  for (let i = 0; i < w; i++) {
    const t = flip ? i : w - 1 - i
    const ch = h - Math.round((t * lean) / Math.max(1, w - 1))
    a.vline(x + i, g - ch, ch, i % 5 === 4 ? RUST[2] : i < 2 ? RUST[0] : RUST[1])
    a.set(x + i, g - ch, RUST[0])
  }
  for (let y = g - h + lean + 3; y < g - 1; y += 5) a.hline(x, y, w, RUST[2])
  corrode(a, x, g - h, w, h, look.variant + 2)
  const big = h >= 12 && w >= 12
  const ex = flip ? x + w - 7 : x + 3
  const ey = g - h + lean + 2
  if (big) {
    a.rect(ex, ey, 4, 4, C.grey0)
    a.rect(ex + 1, ey + 1, 2, 2, lit || look.variant % 2 ? C.green5 : C.green2)
  } else eye(a, ex, ey, lit || look.variant % 2 === 1)
  stain(a, ex + 1, ey + (big ? 4 : 2), 3, g)
  for (let f = 1; f * 6 + ey + 2 < g - 4; f++)
    eye(a, flip ? x + 2 : x + w - 5, ey + f * 6, (f + look.variant) % 2 === 0)
  const mx = flip ? x + 1 : x + w - 2
  const top = g - h - 1
  a.vline(mx, top - 5, 5, C.grey3).hline(flip ? mx : mx - 2, top - 5, 3, C.grey4)
  a.set(flip ? mx + 2 : mx - 2, top - 4, band)
  a.rect(flip ? x + w - 4 : x + 1, g - 4, 3, 4, C.grey0).hline(flip ? x + w - 4 : x + 1, g - 5, 3, bandShade)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  uploaded: (look) => pick(look, [latticeRack, crystalSpire])(look),
  the_obsolete: (look) => pick(look, [oldCottage, oldGable])(look),
  body_tyrants: (look) => pick(look, [chromeCitadel, chromeSpike])(look),
  flesh_heretics: (look) => pick(look, [ribChapel, boneApse])(look),
  swarm_bodies: (look) => pick(look, [swarmCloud, swarmFunnel])(look),
  museum_of_man: (look) => pick(look, [glassCase, bellJar])(look),
  rust_souls: (look) => pick(look, [rustDome, rustHulk])(look),
}
