import { Art, C, finish } from '../kit.ts'
import type { Look, Ramp } from '../kit.ts'
import { ground, pick, shell } from './atomic.ts'
import { cone, lights } from './lunar.ts'
import type { EraHome } from '../home-by-era.ts'

const OCHRE: Ramp = [C.gold3, C.gold2, C.tan2, C.tan1]
const ICE: Ramp = [C.grey9, C.blue5, C.blue4, C.blue3]
const MUD: Ramp = [C.tan2, C.tan1, C.red1, C.tan0]
const SAND: Ramp = [C.tan5, C.tan4, C.tan3, C.tan2]
const ADOBE: Ramp = [C.red4, C.red3, C.red2, C.red1]
const SHELL: Ramp = [C.grey9, C.grey8, C.grey7, C.grey6]
const FADED: Ramp = [C.red2, C.red1, C.grey2, C.grey1]
const CLIFF: Ramp = [C.red3, C.red2, C.red1, C.red0]

type Tone = readonly [number, number]

function flagMast(a: Art, x: number, top: number, mh: number, dir: number, tone: Tone) {
  a.vline(x, top, mh, C.grey7).set(x, top - 1, C.gold5)
  for (let i = 1; i <= 5; i++)
    for (let j = 0; j < 3; j++)
      a.set(x + dir * i, top + j + ((i >> 1) % 2), j === 0 ? tone[0] : i > 3 ? tone[1] : tone[0])
  a.set(x + dir * 2, top + 1, C.gold4)
}

function battlements(a: Art, x: number, y: number, w: number, c: number) {
  for (let i = x; i < x + w; i += 3) a.rect(i, y - 2, 2, 2, c)
}

function ochreFort(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  const tw = 4
  const wh = tall ? h - 4 : Math.max(5, h - 3)
  a.rect(x + 2, g - wh, w - 4, wh, OCHRE[1]).rect(x + (w >> 1), g - wh, (w >> 1) - 2, wh, OCHRE[2])
  a.hline(x + 2, g - wh, w - 4, OCHRE[0])
  battlements(a, x + 3, g - wh, w - 6, OCHRE[0])
  for (const tx of [x, x + w - tw]) {
    const th = wh + 4
    a.rect(tx, g - th, tw, th, OCHRE[2])
      .vline(tx, g - th, th, OCHRE[0])
      .hline(tx, g - th, tw, OCHRE[0])
    battlements(a, tx, g - th, tw, OCHRE[1])
    a.set(tx + 1, g - th + 3, lit ? C.gold5 : C.grey1)
  }
  if (tall) lights(a, x + 6, g - wh + 3, w - 12, wh - 8, lit, C.tan0, 4, 5)
  a.rect(cx, g - 5, 2, 5, C.tan0).hline(cx - 1, g - 6, 4, OCHRE[3])
  const mx = flip ? x + w - 2 : x + 1
  flagMast(
    a,
    mx,
    g - wh - 4 - Math.min(9, 4 + look.fh * 2),
    Math.min(9, 4 + look.fh * 2),
    flip ? -1 : 1,
    tone,
  )
  return finish(a)
}

function bastion(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  const bh = tall ? h - 6 : Math.max(4, h - 5)
  for (let j = 0; j < bh; j++) {
    const inset = Math.round(((bh - j) * 3) / bh)
    a.hline(x + inset, g - bh + j, w - inset * 2, j === 0 ? OCHRE[0] : j % 3 === 2 ? OCHRE[3] : OCHRE[1])
  }
  const kw = Math.max(6, (w >> 1) - 2)
  const kh = tall ? h : bh + 4
  a.rect(cx - (kw >> 1) + 1, g - kh, kw, kh - bh, OCHRE[2]).hline(cx - (kw >> 1) + 1, g - kh, kw, OCHRE[0])
  battlements(a, cx - (kw >> 1) + 1, g - kh, kw, OCHRE[0])
  if (tall) lights(a, cx - (kw >> 1) + 2, g - kh + 3, kw - 2, kh - bh - 4, lit, C.tan0, 3, 5)
  else a.rect(cx, g - kh + 2, 2, 2, lit ? C.gold5 : C.tan0)
  a.rect(cx, g - 4, 2, 4, C.tan0)
  const mh = Math.min(8, 3 + look.fh * 2)
  flagMast(a, x + 2, g - bh - mh, mh, 1, tone)
  flagMast(a, x + w - 3, g - bh - mh, mh, -1, tone)
  return finish(a)
}

function dryHuts(a: Art, x: number, g: number, w: number, seed: number) {
  for (let i = x; i + 4 <= x + w; i += 6) {
    const hh = 3 + ((i + seed) % 2)
    a.rect(i, g - hh, 5, hh, MUD[0])
      .vline(i + 4, g - hh, hh, MUD[1])
      .hline(i, g - hh, 5, MUD[3])
    a.set(i + 1, g - 2, MUD[2]).set(i + 1, g - 1, MUD[2])
  }
}

function crystal(a: Art, cx: number, base: number, hw: number, ch: number) {
  for (let j = 0; j < ch; j++) {
    const half = j < hw ? j + 1 : hw
    for (let i = -half + 1; i <= half; i++)
      a.set(cx + i, base - ch + j, i <= 0 ? (i === 0 ? ICE[0] : ICE[1]) : ICE[2 + ((j >> 1) % 2)])
  }
}

function icePalace(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  dryHuts(a, x, g, w, look.variant)
  const py = g - 6
  for (const px of [x + 1, cx, x + w - 3]) a.vline(px, py, 6, C.grey7).vline(px + 1, py, 6, C.grey5)
  a.rect(x, py - 2, w, 2, ICE[0]).hline(x, py - 1, w, tone[0])
  const ph = tall ? h - 6 : Math.max(5, h - 4)
  const hw = Math.max(3, (w >> 1) - 4)
  crystal(a, cx, py - 2, hw, ph)
  crystal(a, x + 4, py - 2, 3, Math.max(4, ph - 4))
  crystal(a, x + w - 4, py - 2, 3, Math.max(4, ph - 4))
  if (tall) lights(a, cx - hw + 3, py - ph + hw + 2, hw * 2 - 4, ph - hw - 4, lit, C.blue3, 4, 5)
  else a.rect(cx, py - 4, 2, 2, lit ? C.gold5 : C.blue2)
  a.set(cx, py - 2 - ph - 1, tone[0]).set(cx + 1, py - 2 - ph - 1, tone[1])
  return finish(a)
}

function iceVault(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const vw = Math.max(8, Math.round(w * 0.55))
  const vx = flip ? x : x + w - vw
  const vh = tall ? h : Math.max(6, h - 1)
  a.rect(vx, g - vh, vw, vh, ICE[1]).rect(vx + (vw >> 1), g - vh, vw - (vw >> 1), vh, ICE[2])
  for (let y = g - vh + 3; y < g; y += 3) a.hline(vx, y, vw, ICE[3])
  shell(a, vx + (vw >> 1) - 1, g - vh, vw >> 1, 3, ICE)
  a.hline(vx, g - vh, vw, tone[0])
  if (tall) lights(a, vx + 2, g - vh + 4, vw - 4, vh - 8, lit, C.blue2, 4, 6)
  const hx = flip ? vx + vw + 1 : x
  dryHuts(a, hx, g, w - vw - 1, look.variant)
  const py = g - 6
  const px0 = flip ? vx + vw : vx - 1
  const dir = flip ? 1 : -1
  for (let i = 0; i < w - vw - 1; i++) a.set(px0 + dir * i, py, C.grey6)
  const tap = px0 + dir * (w - vw - 3)
  a.vline(tap, py, 2, C.grey6)
    .set(tap, py - 1, tone[1])
    .set(tap - 1, py - 1, tone[0])
    .set(tap + 1, py - 1, tone[0])
  a.set(vx + (vw >> 1), g - 3, C.grey2).set(vx + (vw >> 1) - 1, g - 3, C.grey2)
  return finish(a)
}

function snorkel(a: Art, x: number, top: number, base: number, dir: number, tone: Tone) {
  a.vline(x, top, base - top, C.grey6).vline(x + 1, top, base - top, C.grey4)
  a.hline(dir > 0 ? x : x - 1, top - 1, 3, C.grey6).set(dir > 0 ? x + 2 : x - 1, top, C.grey3)
  a.set(x, top + 2, tone[0]).set(x + 1, top + 2, tone[1])
}

function dune(a: Art, x: number, g: number, w: number, dh: number, flip: boolean) {
  for (let i = 0; i < w; i++) {
    const t = flip ? 1 - i / (w - 1) : i / (w - 1)
    const top = Math.max(
      1,
      Math.round(dh * (t < 0.65 ? Math.sin((t / 0.65) * Math.PI * 0.5) : 1 - ((t - 0.65) / 0.35) ** 1.5)),
    )
    for (let j = 0; j < top; j++)
      a.set(
        x + i,
        g - 1 - j,
        j === top - 1 ? SAND[0] : (i + j * 3) % 7 === 0 ? SAND[3] : j > top * 0.5 ? SAND[1] : SAND[2],
      )
  }
}

function buriedHome(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const dh = tall ? h - 4 : Math.max(5, h - 2)
  dune(a, x - 1, g, w + 2, dh, flip)
  const hx = flip ? x + w - 7 : x + 3
  a.rect(hx, g - 4, 4, 4, C.grey2)
    .hline(hx - 1, g - 5, 6, C.grey5)
    .set(hx + 1, g - 3, lit ? C.gold5 : C.grey1)
  const n = tall ? 3 : 2
  for (let k = 0; k < n; k++) {
    const sx = x + 6 + Math.floor((k * (w - 10)) / n) + (flip ? 0 : 2)
    let surf = g - 1
    while (surf > 0 && a.get(sx, surf - 1)) surf--
    snorkel(a, sx, surf - 4 - ((k + look.variant) % 3) * 2, surf, flip ? -1 : 1, tone)
  }
  if (tall) lights(a, x + 4, g - dh + 6, w - 8, dh - 10, lit, C.tan2, 6, 6)
  return finish(a)
}

function buriedTube(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const s = flip ? -1 : 1
  const th = tall ? h - 2 : Math.max(5, h - 3)
  const tw = Math.max(8, Math.round(w * 0.6))
  const tx = flip ? x + w - tw : x
  a.rect(tx, g - th, tw, th, ADOBE[2])
    .hline(tx, g - th, tw, ADOBE[0])
    .hline(tx, g - th + 1, tw, ADOBE[1])
  for (let i = tx + 3; i < tx + tw; i += 5) a.vline(i, g - th + 2, th - 2, ADOBE[3])
  if (tall) lights(a, tx + 2, g - th + 4, tw - 6, th - 6, lit, C.red1, 5, 6)
  const ex = flip ? tx + tw - 4 : tx
  a.rect(ex + 1, g - 5, 3, 5, C.grey1).set(ex + 2, g - 5, lit ? C.gold5 : C.grey4)
  const sx = flip ? x : tx + Math.round(tw * 0.4)
  const dw = w - Math.round(tw * 0.4)
  dune(a, sx, g, dw, Math.max(4, th - 1), flip)
  for (let k = 0; k < 2; k++) {
    const px = flip ? x + 4 + k * 5 : x + w - 5 - k * 5
    let surf = g - 1
    while (surf > 0 && a.get(px, surf - 1)) surf--
    snorkel(a, px, surf - 4 - k * 2, surf, s, tone)
  }
  return finish(a)
}

const IDOL = ['.gg.', 'gYYg', '.gg.', 'gggg', '.gg.', 'gggg']

function idol(a: Art, x: number, base: number, lit: boolean) {
  for (let j = 0; j < IDOL.length; j++)
    for (let i = 0; i < 4; i++) {
      const ch = IDOL[j][i]
      if (ch !== '.')
        a.set(
          x + i,
          base - IDOL.length - 2 + j,
          ch === 'Y' ? (lit ? C.gold5 : C.red4) : i < 2 ? C.gold3 : C.gold2,
        )
    }
  a.rect(x, base - 2, 4, 2, C.grey5).hline(x, base - 2, 4, C.grey7)
}

function water(a: Art, x: number, g: number, w: number) {
  a.hline(x, g - 2, w, C.blue4).hline(x, g - 1, w, C.blue3)
  for (let i = x + 1; i < x + w; i += 4) a.set(i, g - 2, C.blue5)
}

function canalHouse(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  water(a, x - 2, g, w + 4)
  const base = g - 2
  const hw = w - 6
  const hx = flip ? x + 6 : x
  const hh = tall ? h - 2 : Math.max(5, h - 3)
  a.rect(hx, base - hh, hw, hh, ADOBE[1]).rect(hx + (hw >> 1), base - hh, hw - (hw >> 1), hh, ADOBE[2])
  shell(a, hx + (hw >> 1) - 1, base - hh, (hw >> 1) - 1, Math.min(5, (hw >> 2) + 1), [
    C.red5,
    C.red4,
    C.red3,
    C.red2,
  ])
  a.hline(hx, base - hh, hw, tone[0])
  if (tall) lights(a, hx + 2, base - hh + 3, hw - 4, hh - 7, lit, C.red1, 4, 5)
  else a.rect(hx + 2, base - hh + 2, 2, 2, lit ? C.gold5 : C.red1)
  a.rect(hx + hw - 4, base - 4, 2, 4, C.tan0)
  idol(a, flip ? x : x + w - 4, base, lit)
  return finish(a)
}

function bridgeHouse(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, tone } = ground(look)
  water(a, x - 2, g, w + 4)
  const bh = tall ? h - 2 : Math.max(6, h - 1)
  a.rect(x, g - bh, w, bh - 2, ADOBE[1]).rect(x + (w >> 1), g - bh, w >> 1, bh - 2, ADOBE[2])
  a.hline(x, g - bh, w, ADOBE[0])
  const ar = Math.max(2, Math.min(4, (w >> 2) - 1))
  for (let j = 0; j < ar + 1; j++) {
    const half = Math.round(Math.sqrt(Math.max(0, ar * ar - (ar - j) * (ar - j)))) + 1
    a.hline(cx - half + 1, g - 3 - ar + j, half * 2, 0)
  }
  a.rect(cx - ar, g - 2, ar * 2 + 2, 2, 0)
  water(a, cx - ar, g, ar * 2 + 2)
  if (tall) lights(a, x + 2, g - bh + 3, w - 4, bh - ar - 8, lit, C.red1, 4, 5)
  else {
    a.rect(x + 2, g - bh + 2, 2, 2, lit ? C.gold5 : C.red1)
    a.rect(x + w - 4, g - bh + 2, 2, 2, lit ? C.gold5 : C.red1)
  }
  a.hline(x, g - bh + 1, w, tone[0])
  for (const ix of [x - 1, x + w - 3]) idol(a, ix, g - bh, lit)
  return finish(a)
}

function sprout(a: Art, x: number, y: number, n: number) {
  for (let k = 0; k < n; k++) {
    const tx = x + ((k * 5) % 9) - 4
    const ty = y - ((k * 3) % 4)
    a.rect(tx - 1, ty - 1, 3, 3, k % 2 ? C.green4 : C.green3)
      .set(tx, ty - 2, C.green5)
      .set(tx - 1, ty + 1, C.green2)
  }
}

function crackedDome(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, tone } = ground(look)
  const hw = (w >> 1) - 1
  const dh = tall ? h : Math.max(7, h + 1)
  shell(a, cx, g, hw, dh, SHELL)
  const cut = Math.round(dh * 0.45)
  for (let j = 0; j < cut; j++) {
    for (let i = -hw; i <= hw; i++) {
      const edge = cut - 1 - ((Math.abs(i) * 7) % 4)
      if (j <= edge) a.set(cx + i, g - dh + j, 0)
    }
  }
  const top = g - dh + cut
  a.rect(cx - hw + 3, top, hw * 2 - 4, g - top - 1, C.green2)
  for (let y = top + 2; y < g - 2; y += 3) a.hline(cx - hw + 4, y, hw * 2 - 6, C.green1)
  sprout(a, cx, top - 1, tall ? 5 : 3)
  if (tall) {
    a.vline(cx, top - 6, 6, C.tan1)
    sprout(a, cx, top - 6, 3)
  }
  a.rect(cx, g - 4, 2, 3, lit ? C.gold5 : C.tan1)
  a.hline(cx - hw + 1, g - 1, hw * 2, tone[0])
  return finish(a)
}

function openPetals(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  const ph = tall ? h - 2 : Math.max(6, h)
  const pw = Math.max(4, (w >> 1) - 3)
  for (let j = 0; j < ph; j++) {
    const lean = Math.round(((ph - j) * 4) / ph)
    const span = Math.max(2, Math.round(pw * Math.sin(((j + 1) / ph) * Math.PI * 0.5)))
    a.hline(x + lean, g - ph + j, Math.min(span, cx - x - lean - 1), j % 3 === 0 ? SHELL[0] : SHELL[1])
    const rx = x + w - lean - Math.min(span, x + w - lean - cx - 3)
    a.hline(rx, g - ph + j, x + w - lean - rx, j % 3 === 0 ? SHELL[1] : SHELL[3])
  }
  a.rect(cx - 2, g - 4, 6, 3, C.green2)
  a.vline(cx, g - ph - 2, ph, C.tan1).vline(cx + 1, g - ph + 2, ph - 4, C.tan0)
  sprout(a, cx + 1, g - ph - 2, tall ? 6 : 4)
  if (tall) sprout(a, cx + (flip ? -2 : 3), g - (ph >> 1), 3)
  a.hline(x + 2, g - 1, w - 4, tone[0]).set(cx + 3, g - 3, lit ? C.gold5 : C.green4)
  return finish(a)
}

function tiltHab(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const s = flip ? -1 : 1
  const hh = tall ? h - 2 : Math.max(6, h)
  const hw = tall ? Math.max(8, w - 8) : w - 2
  const hx = x + ((w - hw) >> 1)
  for (let i = 0; i < hw; i++) {
    const sink = Math.round(((s > 0 ? i : hw - 1 - i) * 4) / hw)
    const top = g - hh + sink
    for (let y = top; y < g; y++)
      a.set(
        hx + i,
        y,
        y === top ? FADED[0] : (i + y) % 9 === 0 ? FADED[3] : y - top < 3 ? FADED[1] : FADED[2],
      )
  }
  for (let i = hx + 4; i < hx + hw - 2; i += 5) {
    let top = 0
    while (top < g && !a.get(i, top)) top++
    a.rect(i, top + 2, 2, 2, C.grey0)
  }
  const ly = tall ? g - hh + 6 : g - hh + 3
  const lx = s > 0 ? hx + 2 : hx + hw - 4
  a.rect(lx, ly, 2, 2, lit ? C.gold5 : C.gold3)
  dune(a, s > 0 ? hx + (hw >> 1) : hx - 1, g, (hw >> 1) + 2, Math.max(3, hh >> 1), !flip)
  a.set(lx, ly + 2, tone[1]).set(lx + 1, ly + 2, tone[0])
  return finish(a)
}

function ribDome(look: Look): Art {
  const { a, w, x, g, h, cx, tall, lit, flip, tone } = ground(look)
  const hw = (w >> 1) - 1
  const dh = tall ? h : Math.max(7, h + 1)
  const t = new Art(a.w, a.h)
  shell(t, cx, g, hw, dh, FADED)
  for (let y = g - dh; y < g; y++)
    for (let i = -hw - 1; i <= hw + 1; i++) {
      const px = cx + i
      const c = t.get(px, y)
      if (!c) continue
      const rim =
        !t.get(px - 1, y) || !t.get(px + 1, y) || !t.get(px, y - 1) || !t.get(px - 2, y) || !t.get(px + 2, y)
      const rib = (i + hw) % 6 === 0 || (g - y) % 6 === 0
      if (rim || rib) a.set(px, y, rim ? c : C.grey3)
    }
  for (let i = -hw + 1; i < (flip ? 0 : hw); i += 7) a.set(cx + i + 3, g - dh + 2, 0)
  a.rect(x, g - 2, w, 2, FADED[2]).hline(x, g - 2, w, FADED[1])
  const mx = flip ? cx - 3 : cx + 3
  a.vline(mx, g - dh - 4, dh + 2, C.grey3)
  a.rect(mx - 1, g - dh - 6, 3, 2, lit ? C.gold5 : C.gold3).set(mx, g - dh - 7, tone[0])
  a.hline(mx - 2, g - dh - 4, 5, tone[1])
  return finish(a)
}

function cliffFace(a: Art, x: number, g: number, w: number, ch: number, flip: boolean) {
  for (let i = 0; i < w; i++) {
    const t = flip ? i / (w - 1) : 1 - i / (w - 1)
    const top = Math.max(2, Math.round(ch * Math.min(1, t * 1.6)))
    for (let j = 0; j < top; j++)
      a.set(
        x + i,
        g - 1 - j,
        j === top - 1 ? CLIFF[0] : (i * 5 + j * 3) % 13 === 0 ? CLIFF[3] : (i >> 2) % 2 ? CLIFF[1] : CLIFF[2],
      )
  }
}

function pod(a: Art, x: number, y: number, lit: boolean, tone: Tone) {
  a.rect(x, y, 5, 3, C.grey9)
    .hline(x, y + 2, 5, C.grey7)
    .set(x, y, 0)
    .set(x + 4, y, 0)
  a.rect(x + 1, y + 1, 2, 1, lit ? C.gold5 : C.blue3)
  a.hline(x - 1, y + 3, 7, tone[0])
}

function cliffHold(look: Look): Art {
  const { a, w, x, g, h, tall, lit, flip, tone } = ground(look)
  const ch = tall ? h + 4 : h + 3
  cliffFace(a, x, g, w, ch, flip)
  const n = tall ? Math.max(3, Math.floor(ch / 6)) : 2
  for (let k = 0; k < n; k++) {
    const y = g - 5 - k * Math.floor((ch - 5) / n)
    const frac = Math.min(1, (g - y) / ch / 1.6 + 0.05)
    const reach = Math.round((w - 1) * (1 - frac))
    const px = flip ? x + reach - 3 + (k % 2) * 2 : x + w - reach - 3 - (k % 2) * 2
    pod(a, Math.max(x, Math.min(x + w - 5, px)), y, lit, tone)
  }
  const rx = flip ? x + w - 3 : x + 2
  for (let y = g - Math.min(ch, 10); y < g; y++) if (y % 2 === 0) a.set(rx, y, C.tan3)
  a.vline(rx + 1, g - Math.min(ch, 10), Math.min(ch, 10), C.tan2)
  return finish(a)
}

function ledgeHold(look: Look): Art {
  const { a, w, g, h, cx, tall, lit, flip, tone } = ground(look)
  const rh = tall ? h - 4 : Math.max(5, h - 2)
  cone(a, cx, g, (w >> 1) - 1, rh, CLIFF, 3)
  const s = flip ? -1 : 1
  const n = tall ? Math.max(2, Math.floor(rh / 7)) : 1
  for (let k = 0; k < n; k++) {
    const y = g - rh + 1 + k * 7
    const side = k % 2 ? -s : s
    const bx = side > 0 ? cx + 2 : cx - 7
    a.rect(bx, y - 4, 6, 4, C.grey9)
      .hline(bx, y - 1, 6, C.grey7)
      .rect(bx + 2, y - 3, 2, 1, lit ? C.gold5 : C.blue3)
    a.vline(side > 0 ? bx + 5 : bx, y, 3, C.grey5)
    a.hline(bx - 1, y - 5, 8, tone[0])
  }
  const top = g - rh
  for (let i = 0; i < 6; i++) a.set(cx + s * (4 + i), top + 1 + ((i * i) >> 3), C.tan2)
  a.vline(cx + s * 10, top + 2, 4, C.tan3)
  return finish(a)
}

export const HOMES: Record<string, EraHome> = {
  red_republic: (look) => pick(look, [ochreFort, bastion])(look),
  water_lords: (look) => pick(look, [icePalace, iceVault])(look),
  dust_storm_years: (look) => pick(look, [buriedHome, buriedTube])(look),
  canal_dreamers: (look) => pick(look, [canalHouse, bridgeHouse])(look),
  terraform_gardens: (look) => pick(look, [crackedDome, openPetals])(look),
  ghost_colonies: (look) => pick(look, [tiltHab, ribDome])(look),
  olympus_holds: (look) => pick(look, [cliffHold, ledgeHold])(look),
}
