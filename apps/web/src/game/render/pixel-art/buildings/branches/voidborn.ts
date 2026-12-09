import { C, ROOF, finish } from '../kit.ts'
import type { Art, Look, Ramp } from '../kit.ts'
import { accent, roofOf } from '../homes.ts'
import type { EraHome } from '../home-by-era.ts'
import { ground, pick, shell } from './atomic.ts'
import { disk, line, room } from './dyson.ts'
import { peak } from './eldritch.ts'

const DARK: Ramp = [C.grey3, C.grey2, C.grey1, C.grey0]
const INK: Ramp = [C.blue2, C.blue1, C.blue0, C.grey0]
const PALE: Ramp = [C.grey8, C.grey7, C.grey6, C.grey5]

function turn(a: Art, cx: number, top: number, halves: readonly number[], r: Ramp) {
  halves.forEach((half, j) => {
    for (let i = -half + 1; i <= half; i++) {
      const t = (i + half - 0.5) / (half * 2)
      a.set(cx + i, top + j, t < 0.2 ? r[0] : t < 0.62 ? r[1] : t < 0.86 ? r[2] : r[3])
    }
  })
}

function deadWedge(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const [, shade] = accent(look)
  const H = Math.max(6, Math.min(tall ? h + 2 : h, R - 5))
  const base = g - 3
  const tops: number[] = []
  for (let i = 0; i < w; i++) {
    const u = i / (w - 1)
    const px = flip ? x + w - 1 - i : x + i
    const t = base - H + Math.round(H * 0.65 * u * u)
    tops.push(t)
    for (let y = t; y < base; y++)
      a.set(
        px,
        y,
        y === t
          ? C.grey3
          : y === base - 1
            ? C.grey0
            : y === base - 2
              ? shade
              : i % 5 === 4
                ? C.grey0
                : C.grey1,
      )
  }
  for (let y = base - H + 3; y < base - 3; y += 4)
    for (let i = 1; i + 1 < w; i += 4)
      if (tops[i] < y - 1 && tops[i + 1] < y - 1) {
        const px = flip ? x + w - 2 - i : x + i
        a.hline(px, y, 2, C.grey0).hline(px, y - 1, 2, C.grey2)
      }
  for (const f of [0.2, 0.7]) {
    const px = x + Math.round((w - 1) * f)
    a.vline(px, base, 3, C.grey2)
  }
  const lx = x + Math.round((w - 1) * 0.45)
  for (let y = base; y < g; y++) if ((y & 1) === 0) a.hline(lx, y, 2, C.grey3)
  a.vline(lx, base, 3, C.grey2).vline(lx + 1, base, 3, C.grey2)
  const mx = flip ? x + w - 2 : x + 1
  a.vline(mx, base - H - 3, 3, C.grey3).set(mx, base - H - 4, C.grey4)
  return finish(a)
}

function deadStack(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const [, shade] = accent(look)
  const H = Math.max(9, Math.min(tall ? h + 2 : h, R - 5))
  const sh = 5
  const n = Math.max(2, Math.floor(H / sh))
  let sx = x
  let sw = w
  let sy = g
  for (let k = 0; k < n; k++) {
    sw = Math.max(8, w - 2 * k)
    sx = x + (k % 2 === 1 ? (flip ? 0 : w - sw) : flip ? w - sw : 0)
    sy = g - (k + 1) * sh
    a.rect(sx, sy, sw, sh, C.grey1)
      .hline(sx, sy, sw, C.grey2)
      .hline(sx, sy + sh - 1, sw, C.grey0)
      .vline(sx + sw - 1, sy, sh, C.grey0)
      .hline(sx + 1, sy + 1, 2, shade)
    for (let i = sx + 4; i + 1 < sx + sw - 1; i += 4) a.hline(i, sy + 2, 2, C.grey0)
  }
  a.rect(flip ? x + w - 4 : x + 2, g - 4, 2, 3, C.grey0)
  const ax = flip ? sx + 2 : sx + sw - 3
  a.vline(ax, sy - 3, 3, C.grey3)
  line(a, ax, sy - 3, ax + (flip ? 2 : -2), sy - 5, C.grey3)
  return finish(a)
}

function lantern(a: Art, cx: number, y: number, r: Ramp) {
  a.set(cx, y - 1, r[0]).set(cx + 1, y - 1, r[0])
  a.hline(cx - 1, y, 4, r[1]).hline(cx - 2, y + 1, 6, r[2])
  a.rect(cx - 2, y + 2, 6, 4, C.gold4)
    .rect(cx - 1, y + 2, 4, 4, C.gold5)
    .rect(cx, y + 3, 2, 2, C.grey9)
  a.vline(cx - 2, y + 2, 4, C.grey2).vline(cx + 3, y + 2, 4, C.grey2)
  a.hline(cx - 2, y + 6, 6, C.grey2).hline(cx - 1, y + 7, 4, r[3])
}

function lanternPole(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const cap = roofOf(look, ROOF.dark)
  const hw = Math.max(4, Math.round(w * (tall ? 0.3 : 0.33)))
  const hh = Math.max(5, Math.min(tall ? h - 4 : Math.round(w * 0.45), R - 14))
  const hx = flip ? x + w - 1 - hw : x + hw - 1
  shell(a, hx, g, hw, hh, DARK)
  a.rect(hx, g - 3, 2, 3, C.grey0)
  for (let y = g - hh + 3; y < g - 5; y += 5) a.hline(hx - 1, y, 4, C.grey0)
  const px = flip ? x + 2 : x + w - 3
  const P = Math.max(6, Math.min(hh + 6, R - 9))
  a.vline(px, g - P, P, C.grey3).vline(px + 1, g - P + 2, P - 2, C.grey2)
  a.hline(px - 1, g - 1, 4, C.grey2)
  lantern(a, px, g - P - 8, cap)
  return finish(a)
}

function lanternHouse(look: Look): Art {
  const { a, w, x, g, h, tall, cx } = ground(look)
  const R = room(look)
  const cap = roofOf(look, ROOF.dark)
  const lw = Math.max(8, Math.round(w * (tall ? 0.42 : 0.5)) & ~1)
  const lx = cx + 1 - (lw >> 1)
  const rise = Math.max(3, Math.min(lw >> 1, 5))
  const lh = Math.max(7, Math.min(tall ? h + 2 : h - 1, R - rise - 3))
  const sw = Math.max(3, Math.min(6, (w - lw) >> 1))
  if (w - lw >= 4) {
    shell(a, x + sw - 1, g, sw, Math.min(lh - 2, sw + 3), DARK)
    shell(a, x + w - sw, g, sw, Math.min(lh - 3, sw + 2), DARK)
  }
  const gh = tall ? 7 : lh - 2
  a.rect(lx, g - lh, lw, lh, C.grey2).vline(lx + lw - 1, g - lh, lh, C.grey1)
  for (let y = g - gh; y < g - 1; y++)
    for (let i = lx + 1; i < lx + lw - 1; i++) {
      const frame = (i - lx) % 3 === 0 || y === g - gh + (gh >> 1)
      a.set(i, y, frame ? C.grey2 : i - lx < lw >> 1 ? C.gold5 : C.gold4)
    }
  if (tall) {
    a.rect(lx + 1, g - lh, lw - 2, lh - gh - 1, C.grey1).vline(lx + 1, g - lh, lh - gh - 1, C.grey2)
    a.hline(lx - 1, g - gh - 1, lw + 2, cap[2])
    const ty = g - lh + 2
    a.rect(lx + 2, ty, lw - 4, 4, C.gold4).rect(lx + 3, ty + 1, lw - 6, 2, C.gold5)
    a.vline(lx + 2, ty, 4, C.grey2).vline(lx + lw - 3, ty, 4, C.grey2)
    a.rect(cx, g - gh + 1, 2, gh - 2, C.grey9)
  }
  a.rect(cx, g - 3, 2, 3, C.grey1)
  peak(a, lx - 1, lw + 2, g - lh, rise, cap)
  a.set(cx, g - lh - rise - 1, C.gold5).set(cx + 1, g - lh - rise - 1, C.gold4)
  return finish(a)
}

function ellipse(a: Art, cx: number, cy: number, rx: number, ry: number, front: boolean) {
  const n = Math.max(24, rx * 10)
  for (const drop of [1, 0])
    for (let k = 0; k < n; k++) {
      const t = (k / n) * Math.PI * 2
      const s = Math.sin(t)
      if (s >= 0 !== front) continue
      const px = Math.round(cx + 0.5 + Math.cos(t) * rx)
      const py = Math.round(cy + s * ry) + drop
      a.set(px, py, drop ? C.blue3 : Math.cos(t) < -0.3 ? C.grey9 : C.blue5)
    }
}

function ringSpindle(look: Look): Art {
  const { a, w, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const [band, shade] = accent(look)
  const r = Math.max(3, Math.min((w >> 1) - 3, tall ? 5 : 4))
  const H = Math.max(10, Math.min(h + 7, R - 4))
  const top = g - H
  const halves = Array.from({ length: H - 1 }, (_, j) =>
    Math.max(1, Math.round(r * Math.pow(Math.sin(Math.PI * (0.05 + (0.75 * (j + 0.5)) / (H - 1))), 0.8))),
  )
  const n = tall ? 3 : 2
  const rings = Array.from({ length: n }, (_, k) => {
    const j = Math.round(H * (0.32 + (0.38 * k) / Math.max(1, n - 1)))
    return { y: top + j, rx: Math.min(halves[Math.min(j, H - 2)] + 4, (w >> 1) + 2), ry: tall ? 2 : 1 }
  })
  for (const q of rings) ellipse(a, cx, q.y, q.rx, q.ry, false)
  turn(a, cx, top, halves, INK)
  for (let y = top + 4; y < g - 4; y += 4) a.set(cx, y, lit ? C.blue5 : C.blue3)
  for (const q of rings) ellipse(a, cx, q.y, q.rx, q.ry, true)
  const hb = halves[H - 2]
  a.hline(cx - hb - 1, g - 1, hb * 2 + 2, band).hline(cx + hb - 1, g - 1, 3, shade)
  a.rect(cx, g - 4, 2, 3, lit ? C.blue4 : C.grey0)
  a.hline(cx, top - 3, 2, C.blue5)
    .set(cx - 1, top - 2, C.blue5)
    .set(cx + 2, top - 2, C.blue5)
  a.hline(cx, top - 1, 2, C.blue4)
  return finish(a)
}

function haloKeep(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const [band, shade] = accent(look)
  const kh = Math.max(6, Math.min(tall ? h - 2 : h - 2, R - 14))
  const rr = Math.max(4, Math.min((w >> 1) - 1, (R - kh + 1) >> 1, 10))
  const cy = g - kh - rr + 3
  disk(a, cx, cy, rr, (d, dx, dy) => (d >= rr - 2 ? (dx + dy < 0 ? C.grey9 : C.blue5) : 0))
  for (let j = 0; j < kh; j++) {
    const inset = kh > 1 ? Math.round(2 * (1 - j / (kh - 1))) : 0
    const y = g - kh + j
    a.hline(x + inset, y, w - 2 * inset, INK[1])
      .set(x + inset, y, INK[0])
      .hline(x + w - 2 - inset, y, 2, INK[2])
  }
  for (let i = x + 2; i + 1 < x + w - 2; i += 3) a.rect(i, g - kh - 2, 2, 2, INK[1]).set(i, g - kh - 2, band)
  a.hline(x + 2, g - kh, w - 4, shade)
  for (let y = g - kh + 3; y < g - 5; y += 4)
    for (let i = x + 3; i < x + w - 3; i += 4)
      if (Math.abs(i - cx) > 2) a.vline(i, y, 2, lit ? C.blue5 : C.blue2)
  a.rect(cx, g - 4, 2, 4, C.grey0).hline(cx - 1, g - 5, 4, band)
  return finish(a)
}

function voidArch(a: Art, x: number, y: number, w: number, h: number, key: number) {
  a.rect(x, y, w, h, PALE[1])
    .vline(x, y, h, PALE[0])
    .vline(x + w - 1, y, h, PALE[2])
  a.rect(x + 1, y + 2, w - 2, h - 2, C.grey0)
  if (w >= 6) a.set(x + 1, y + 2, PALE[1]).set(x + w - 2, y + 2, PALE[1])
  a.hline(x + (w >> 1) - 1, y, 2, key)
}

function stairArch(look: Look): Art {
  const { a, w, x, g, h, tall, flip } = ground(look)
  const R = room(look)
  const [band] = accent(look)
  const ph = tall ? Math.max(4, Math.min(Math.round(h * 0.45), R - 14)) : 5
  const sw = tall ? Math.min(ph * 2, w - 8) : w - (w >= 20 ? 10 : 8)
  const px = flip ? x : x + sw
  const pw = w - sw
  a.rect(px, g - ph, pw, ph, PALE[2]).hline(px, g - ph, pw, PALE[0])
  const n = Math.min(ph, sw)
  const step = Math.max(1, Math.floor(sw / n))
  for (let s = 0; s < n; s++) {
    const sx = flip ? x + pw + s * step : x + sw - (s + 1) * step
    const ty = g - ph + Math.round((s * ph) / n)
    a.rect(sx, ty, step, g - ty, PALE[1]).hline(sx, ty, step, C.grey9)
    if (step > 1) a.vline(flip ? sx + step - 1 : sx, ty + 1, g - ty - 1, PALE[3])
  }
  if (tall)
    for (let y = g - ph + 2; y + 3 < g; y += 5)
      for (let i = px + 2; i + 2 < px + pw - 1; i += 5) a.rect(i, y, 2, 3, C.grey0).set(i, y, PALE[2])
  const aw = tall ? Math.max(6, Math.min(10, Math.round(pw * 0.6))) : pw - 2
  const ah = Math.max(7, Math.min(tall ? h - ph + 6 : h + 3, R - ph - 1))
  const ax = flip || !tall ? px + 1 : px + pw - aw - 1
  voidArch(a, ax, g - ph - ah, aw, ah, band)
  return finish(a)
}

function doorWall(look: Look): Art {
  const { a, w, x, g, h, tall } = ground(look)
  const R = room(look)
  const [band, shade] = accent(look)
  const fh = Math.max(8, Math.min(tall ? h + 2 : h + 1, R - 3))
  a.rect(x, g - fh, w, fh, PALE[1])
    .vline(x, g - fh, fh, PALE[0])
    .vline(x + w - 1, g - fh, fh, PALE[2])
  a.hline(x - 1, g - fh - 1, w + 2, band).hline(x - 1, g - fh, w + 2, shade)
  const dh = tall ? 6 : fh - 3
  let k = 0
  for (let y = g - dh; y > g - fh + 1; y -= dh + 2)
    for (let i = x + 2; i + 3 < x + w - 1; i += 5, k++) {
      a.rect(i, y + 1, 3, dh - 1, C.grey0).set(i + 1, y, C.grey0)
      if ((k + look.variant) % 3 === 0 && i + 4 < x + w - 1) a.vline(i + 3, y + 1, dh - 1, C.tan2)
    }
  a.hline(x, g - 1, w, PALE[3])
  return finish(a)
}

function pod(
  a: Art,
  cx: number,
  cy: number,
  rx: number,
  ry: number,
  ring: boolean,
  tone: number,
  shade: number,
) {
  for (let i = -rx + 1; i <= rx; i++) {
    const u = Math.abs(i - 0.5) / rx
    const half = Math.round(ry * Math.pow(Math.max(0, 1 - Math.pow(u, 1.8)), 0.6))
    for (let y = cy - half; y <= cy + half; y++) {
      const v = (y - cy + half) / Math.max(1, half * 2)
      a.set(cx + i, y, v < 0.2 ? C.grey3 : v < 0.6 ? C.grey2 : v < 0.85 ? C.grey1 : C.grey0)
    }
    if (ring && i >= -1 && i <= 1)
      a.vline(cx + i, cy - half - 1, half * 2 + 3, i < 0 ? C.grey8 : i === 0 ? tone : shade)
  }
}

function podV(
  a: Art,
  cx: number,
  top: number,
  hw: number,
  hh: number,
  ring: boolean,
  tone: number,
  shade: number,
) {
  for (let j = 0; j < hh; j++) {
    const u = Math.abs(j + 0.5 - hh / 2) / (hh / 2)
    const half = Math.max(1, Math.round(hw * Math.pow(Math.max(0, 1 - Math.pow(u, 1.8)), 0.6)))
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, top + j, i <= -half + 1 ? C.grey3 : i >= half ? C.grey0 : C.grey2)
  }
  if (ring) {
    const m = top + (hh >> 1)
    a.hline(cx - hw, m - 1, hw * 2 + 2, C.grey8)
      .hline(cx - hw, m, hw * 2 + 2, tone)
      .hline(cx - hw, m + 1, hw * 2 + 2, shade)
  }
}

function podCradle(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const [tone, shade] = accent(look)
  a.hline(x, g - 1, w, C.grey2)
  if (!tall) {
    const rx = (w >> 1) - 1
    const ry = Math.max(3, Math.min(5, Math.round(w * 0.2)))
    const cy = g - 4 - ry
    for (const f of [-0.5, 0.5]) a.vline(cx + Math.round(rx * f), g - 4, 3, C.grey3)
    pod(a, cx, cy, rx, ry, true, tone, shade)
    a.rect(cx + Math.round(rx * 0.5), cy - 1, 2, 2, lit ? C.blue4 : C.grey0)
    return finish(a)
  }
  const H = Math.min(h + 4, R - 4)
  a.vline(cx, g - H, H, C.grey3).vline(cx + 1, g - H, H, C.grey1)
  const ry = 3
  const n = Math.max(2, Math.floor((H - 2) / (2 * ry + 3)))
  const which = 1 + ((look.variant >> 1) % Math.max(1, n - 1))
  for (let k = 0; k < n; k++) {
    const rx = Math.max(4, (w >> 1) - 1 - k)
    const cy = g - 2 - ry - k * (2 * ry + 3)
    pod(a, cx, cy, rx, ry, k === which, tone, shade)
    a.set(cx - (rx >> 1), cy, lit ? C.blue4 : C.grey0)
  }
  a.set(cx, g - H - 1, C.grey4)
  return finish(a)
}

function podGantry(look: Look): Art {
  const { a, w, x, g, h, tall, cx } = ground(look)
  const R = room(look)
  const [tone, shade] = accent(look)
  const G = Math.max(10, Math.min(tall ? h + 4 : h + 5, R - 3))
  a.vline(x, g - G, G, C.grey3).vline(x + 1, g - G, G, C.grey1)
  a.vline(x + w - 2, g - G, G, C.grey3).vline(x + w - 1, g - G, G, C.grey1)
  const tiers = tall ? 2 : 1
  const th = Math.floor(G / tiers)
  const m = Math.max(2, Math.floor((w - 4) / 6))
  const pick1 = (look.variant >> 1) % m
  const gap = (w - 4) / m
  for (let t = 0; t < tiers; t++) {
    const by = g - G + t * th
    a.hline(x, by, w, C.grey3).hline(x, by + 1, w, C.grey1)
    const ph = Math.max(5, th - 5)
    for (let k = 0; k < m; k++) {
      const pcx = x + 2 + Math.round(gap * (k + 0.5)) - 1
      a.vline(pcx, by + 2, 2, C.grey4)
      podV(a, pcx, by + 4, 2, ph, t === 0 && k === pick1, tone, shade)
    }
  }
  a.rect(cx - 2, g - 2, 5, 2, C.grey2).hline(cx - 2, g - 2, 5, C.grey3)
  return finish(a)
}

function bite(a: Art, bx: number, by: number, br: number, inner: (x: number, y: number) => boolean) {
  for (let y = by - br - 2; y <= by + br + 2; y++)
    for (let px = bx - br - 2; px <= bx + br + 2; px++) {
      const c = a.get(px, y)
      if (!c) continue
      const d = Math.hypot(px - bx, y - by)
      if (d < br) a.set(px, y, inner(px, y) && (((y - by) % 3) + 3) % 3 === 0 ? C.grey6 : 0)
      else if (d < br + 1.2) a.set(px, y, (px + y) % 2 === 0 ? C.grey8 : C.grey6)
    }
}

function bitten(look: Look): Art {
  const { a, w, g, h, tall, lit, flip, cx } = ground(look)
  const R = room(look)
  const [band, shade] = accent(look)
  const dir = flip ? -1 : 1
  const r = Math.max(4, Math.min((w >> 1) - 1, tall ? 7 : 6))
  const H = Math.max(9, Math.min(tall ? h + 4 : Math.round(w * 0.75), R - 3))
  const top = g - H
  const halves = Array.from({ length: H }, (_, j) => {
    const t = (j + 0.5) / H
    return Math.max(1, Math.round(r * (t < 0.5 ? Math.pow(t / 0.5, 0.6) : 1 - 0.35 * ((t - 0.5) / 0.5) ** 2)))
  })
  turn(a, cx, top, halves, DARK)
  const inside = (px: number, y: number) => {
    const j = y - top
    return j >= 0 && j < H && px > cx - halves[j] + 1 && px < cx + halves[j]
  }
  bite(
    a,
    cx + dir * Math.round(r * 0.7),
    top + Math.round(H * 0.22),
    Math.max(3, Math.round(r * 0.75)),
    inside,
  )
  if (tall)
    bite(
      a,
      cx - dir * Math.round(r * 0.85),
      top + Math.round(H * 0.6),
      Math.max(3, Math.round(r * 0.6)),
      inside,
    )
  const hb = halves[H - 1]
  a.hline(cx - hb + 1, g - 1, hb * 2, band).hline(cx + hb - 2, g - 1, 2, shade)
  a.rect(cx, g - 5, 2, 4, lit ? C.red4 : C.grey0)
  return finish(a)
}

function brokenHull(look: Look): Art {
  const { a, w, x, g, h, tall, lit, cx } = ground(look)
  const R = room(look)
  const [band, shade] = accent(look)
  if (tall) {
    const bw = Math.max(8, Math.round(w * 0.5))
    const bx = cx + 1 - (bw >> 1)
    const H = Math.max(14, Math.min(h + 4, R - 3))
    const lo = g - Math.round(H * 0.35)
    const hi = g - Math.round(H * 0.68)
    for (let y = g - H; y < g; y++)
      for (let i = 0; i < bw; i++) {
        const edge = i === 0 || i === bw - 1
        if (y > hi && y < lo && !edge) {
          if ((y - hi) % 3 === 0) a.set(bx + i, y, C.grey6)
          continue
        }
        const jag = (y === hi || y === lo) && (i + (y & 1)) % 2 === 0
        const c = jag ? C.grey8 : i === 0 ? C.grey3 : i < bw * 0.6 ? C.grey2 : C.grey1
        if (y === g - H && (i === 0 || i === bw - 1)) continue
        a.set(bx + i, y, c)
      }
    for (let y = g - H + 3; y < hi - 1; y += 4) a.hline(bx + 2, y, 2, lit ? C.red4 : C.grey0)
    a.hline(bx, g - 1, bw, band).set(bx + bw - 1, g - 1, shade)
    a.rect(cx, g - 4, 2, 3, C.grey0)
    return finish(a)
  }
  const hh = Math.max(5, Math.min(h, Math.round(w * 0.45), R - 4))
  const mid = cx + ((look.variant >> 1) % 3) - 1
  for (let i = 0; i < w; i++) {
    const px = x + i
    const u = Math.abs((i - (w - 1) / 2) / ((w - 1) / 2))
    const sink = px > mid ? 1 : 0
    const t = g - hh + Math.round(2 * u * u) + sink
    for (let y = t; y < g; y++) {
      const gapHalf = 1 + ((y >> 1) & 1)
      if (Math.abs(px - mid) < gapHalf) continue
      const atEdge = Math.abs(px - mid) === gapHalf
      a.set(
        px,
        y,
        atEdge
          ? (y & 1) === 0
            ? C.grey8
            : C.grey6
          : y === t
            ? C.grey3
            : y === g - 2
              ? band
              : i % 6 === 5
                ? C.grey0
                : C.grey1,
      )
    }
  }
  a.set(x + 1, g - 2, shade)
  for (let i = x + 2; i + 1 < x + w - 2; i += 5)
    if (Math.abs(i - mid) > 3) a.hline(i, g - hh + 3, 2, lit ? C.red4 : C.grey0)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  starless: (look) => pick(look, [deadWedge, deadStack])(look),
  lantern_keepers: (look) => pick(look, [lanternPole, lanternHouse])(look),
  void_tyrants: (look) => pick(look, [ringSpindle, haloKeep])(look),
  hollow_pilgrims: (look) => pick(look, [stairArch, doorWall])(look),
  null_traders: (look) => pick(look, [podCradle, podGantry])(look),
  devoured: (look) => pick(look, [bitten, brokenHull])(look),
}
