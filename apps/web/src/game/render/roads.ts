// Traffic on the trade roads. The roads themselves are tile roads (cf/roads), planned over the land in
// trade-paths.ts; this draws what moves on them: cars on the asphalt of the modern ages, and caravans as ox
// carts or trucks.

import { emitMapCue } from '../audio/map-events'
import { travel, unanchor } from './voxel/anchors'
import { pointAlong, type PathPoint, type PlannedPath } from './trade-paths'

type Ctx = CanvasRenderingContext2D

function hash(n: number): number {
  let h = Math.imul(n ^ 0x2c1b3c6d, 0x297a2d39)
  h ^= h >>> 15
  return (Math.imul(h, 0x85ebca6b) >>> 0) / 4294967296
}

const CAR_COLORS = ['#df5341', '#5289bd', '#f2e4c6', '#67a875', '#e9ad3b']
// Compile the pixel art once into horizontal runs. C takes the vehicle paint.
const inks: Record<string, string> = {
  K: '#241e29',
  G: '#36546b',
  W: '#a4d9ed',
  H: '#fff5b7',
  R: '#ff4536',
  S: '#b5bbc1',
  C: '',
  D: '#543642',
}
function car(rows: string[], ground: number) {
  const runs: [number, number, number, string][] = []
  rows.forEach((line, y) => {
    for (const m of line.matchAll(/([^.])\1*/g)) {
      runs.push([m.index! - (line.length >> 1), y - ground, m[0].length, inks[m[1]!]!])
    }
  })
  return runs
}

const busProfile = car(
  [
    '.KKKKKKKKKKKKK.',
    'KCCCCCCCCCCCCCK',
    'KWWKWWKWWKWWKGK',
    'KGGKGGKGGKGGKGK',
    'KCCCCCCCCCCCKCK',
    'KHHHHHHHHHHHKHK',
    'KRKKCCCCCCKKKHK',
    'DKSSKDDDDKSSKKD',
    '..KK......KK...',
  ],
  7,
)
const busEnd = car(
  ['.KKKKK.', 'KCCCCCK', 'KKHHHKK', 'KWWWWWK', 'KGGGGGK', 'KCCCCCK', 'KHCCCHK', 'KSSSSSK', '.K...K.'],
  6,
)

const profile = car(
  ['...KKKKK...', '..KCCCCCK..', '.KGWWKGWWK.', 'KCCCCCCCCCK', 'KRKKCCCKKHK', 'DKSSKCKSSKD', '..KK...KK..'],
  5,
)
const approaching = car(
  [
    '..KKKK...',
    '.KCCCCK..',
    'KGKCCCCK.',
    'KGKWWWWK.',
    'KCKGGGGK.',
    '.KCCCCCCK',
    '.KKHKKKHK',
    '..KSSSSSK',
    '...K...K.',
  ],
  6,
)
const departing = car(
  [
    '...KKKKK.',
    '..KCCCCHK',
    '.KCCCCCKK',
    'KCCCCCKGK',
    'KWWWWKGK.',
    'KGGGGKCK.',
    'KRCCRKK..',
    'KSSSSK...',
    '.K..K....',
  ],
  5,
)
const front = car(['.KKK.', 'KCCCK', 'KCCCK', 'KWWWK', 'KGGGK', 'KCCCK', 'KHKHK', 'KSSSK', '.K.K.'], 5)
const back = car(['.KKK.', 'KCCCK', 'KWWWK', 'KCCCK', 'KCCCK', 'KGGGK', 'KRCRK', 'KSSSK', '.K.K.'], 5)

export function drawShuttle(ctx: Ctx, x: number, y: number, heading: readonly [number, number] | null) {
  const side = heading && Math.abs(heading[0]) >= Math.abs(heading[1])
  const mirror = side && heading[0] < 0
  for (const [left, row, width, ink] of side ? busProfile : busEnd) {
    ctx.fillStyle = ink || '#edaa38'
    ctx.fillRect(Math.floor(x) + (mirror ? 1 - left - width : left), Math.floor(y) + row, width, 1)
  }
}

const rear: PathPoint = { x: 0, y: 0, angle: 0 }
const nose: PathPoint = { x: 0, y: 0, angle: 0 }

/** Sample the axles separately. The body follows the bend rather than
 * snapping between horizontal and vertical at the centre of a junction. */
export function drawTraffic(
  ctx: Ctx,
  path: PlannedPath,
  tier: number,
  tile: number,
  time: number,
  seed: number,
  demand = 0,
) {
  const length = path.total * tile
  if (tier < 6 || length < tile * 4) return
  const transit = demand > 0 && length >= tile * 8
  const cars = Math.min(
    5,
    Math.max(1, Math.floor(length / 24)),
    Math.max(1, Math.floor(length / (tile * 8))) + (transit ? demand : 0),
  )
  // One speed per road keeps following distances constant. At either end
  // the car slows, swaps lanes and returns along the same road.
  const speed = 0.01 + hash(seed) * 0.006
  const lap = 2 * length
  for (let i = 0; i < cars; i++) {
    const raw = (time * speed + lap * (hash(seed * 7) + i / cars)) % lap
    // Queue behind a shuttle near both stops. A periodic easing keeps
    // arrival positions continuous without resetting the clock at rush hour.
    const phase = transit
      ? raw - (Math.sin((raw * 2 * Math.PI) / length) * length * 0.65) / (2 * Math.PI)
      : raw
    const reverse = phase >= length
    const d = reverse ? lap - phase : phase
    const margin = Math.min(d, length - d)
    const inset = margin < tile ? (tile - margin) ** 2 / (2 * tile) : 0
    const centre = d + (d < length / 2 ? inset : -inset)
    const sign = reverse ? -1 : 1
    pointAlong(path, (centre - sign * 2) / length, false, rear)
    pointAlong(path, (centre + sign * 2) / length, false, nose)
    const dx = nose.x - rear.x,
      dy = nose.y - rear.y
    const span = Math.hypot(dx, dy)
    if (!span) continue
    const ux = dx / span,
      uy = dy / span
    const lane = 1.5 * Math.min(1, margin / 4)
    const x = ((rear.x + nose.x + 1) * tile) / 2 - uy * lane
    const y = ((rear.y + nose.y + 1) * tile) / 2 + ux * lane
    emitMapCue({ traffic: 'car', x: x / tile, y: y / tile, direction: Math.sign(dx) })
    const color = CAR_COLORS[Math.floor(hash(seed + i * 13) * CAR_COLORS.length)]!
    // A solid car is wider than the drawing, so it keeps further to its side of the road.
    const wide = 1 + 1.1 * Math.min(1, margin / 4)
    travel(ctx, {
      kind: 'car',
      x: x - uy * (wide - 1) * 1.5,
      y: y + ux * (wide - 1) * 1.5,
      dir: Math.atan2(uy, ux),
      paint: color,
      moving: true,
    })
    const cx = Math.floor(x),
      cy = Math.floor(y)
    const diagonal = Math.min(Math.abs(ux), Math.abs(uy)) > 0.38
    const side = !diagonal && Math.abs(ux) > Math.abs(uy)
    const sprite = side ? profile : diagonal ? (uy > 0 ? approaching : departing) : uy > 0 ? front : back
    // The shadow sits in the lane. The cabin rises above it like the other map sprites.
    ctx.fillStyle = 'rgba(21,18,25,0.42)'
    ctx.fillRect(cx - (side ? 4 : 1), cy - 1, side ? 9 : 3, 3)
    const mirror = ux < 0 && (side || diagonal)
    for (const [left, row, width, ink] of sprite) {
      ctx.fillStyle = ink || color
      ctx.fillRect(cx + (mirror ? 1 - left - width : left), cy + row, width, 1)
    }
  }
  unanchor(ctx)
}

/** A caravan in pixels: an ox cart in early ages, a truck from industry on. */
const PENNANTS: Record<'relief' | 'tribute' | 'supply', [string, string]> = {
  relief: ['#f4f1e8', '#c8352b'],
  tribute: ['#9c6ad0', '#f2d36b'],
  supply: ['#e9b949', '#6b4a1e'],
}

export function drawCaravanPennant(
  ctx: Ctx,
  x: number,
  y: number,
  kind: 'relief' | 'tribute' | 'supply',
  tile: number,
) {
  const colors = PENNANTS[kind]
  if (!colors) return
  const u = Math.max(1, tile / 5)
  const px = Math.round(x - u * 3)
  const py = Math.round(y - u * 9)
  ctx.fillStyle = '#3b2a1a'
  ctx.fillRect(px, py, u, u * 6)
  ctx.fillStyle = colors[0]
  ctx.fillRect(px + u, py, u * 4, u * 3)
  ctx.fillStyle = colors[1]
  ctx.fillRect(px + u * 2, py + u, u * 2, u)
}

export function drawCaravanSprite(
  ctx: Ctx,
  x: number,
  y: number,
  angle: number,
  tier: number,
  color: string,
  tile: number,
  load = '#8a6a48',
) {
  // Sized to read beside a person at close zoom: the cart is about one and a half tiles long.
  const u = Math.max(1, tile / 5)
  ctx.save()
  ctx.translate(Math.round(x), Math.round(y))
  // Face the way it travels, but never upside down.
  const flip = Math.cos(angle) < 0
  if (flip) ctx.scale(-1, 1)
  ctx.fillStyle = 'rgba(0,0,0,0.25)'
  ctx.fillRect(-u * 9, u * 2, u * 21, u)
  if (tier >= 5) {
    // Truck: a box in the sender's colour behind a cab.
    ctx.fillStyle = color
    ctx.fillRect(-u * 5, -u * 4, u * 7, u * 5)
    ctx.fillStyle = 'rgba(0,0,0,0.2)'
    ctx.fillRect(-u * 5, -u * 1, u * 7, u)
    ctx.fillStyle = '#d8dde2'
    ctx.fillRect(u * 2, -u * 3, u * 3, u * 4)
    ctx.fillStyle = '#8fc4e8'
    ctx.fillRect(u * 3, -u * 3, u * 2, u * 2)
    ctx.fillStyle = '#222'
    ctx.fillRect(-u * 4, u, u * 2, u * 2)
    ctx.fillRect(u * 2, u, u * 2, u * 2)
  } else {
    // The ox, from the front: a brown body on four legs, a head with horns, a yoke to the cart.
    ctx.fillStyle = '#5a3a22'
    ctx.fillRect(u * 4, u, u, u * 2)
    ctx.fillRect(u * 7, u, u, u * 2)
    ctx.fillStyle = '#8a5a34'
    ctx.fillRect(u * 3, -u * 2, u * 6, u * 3)
    ctx.fillStyle = '#6e4424'
    ctx.fillRect(u * 3, 0, u * 6, u)
    ctx.fillStyle = '#8a5a34'
    ctx.fillRect(u * 9, -u * 3, u * 2, u * 3)
    ctx.fillStyle = '#e8dcc0'
    ctx.fillRect(u * 9, -u * 4, u, u)
    ctx.fillStyle = '#5a3a22'
    ctx.fillRect(u, -u, u * 2, u)
    // The cart: the bed, the load in the goods' colour under the sender's cloth, the wheel.
    ctx.fillStyle = '#7a5636'
    ctx.fillRect(-u * 6, -u, u * 7, u * 2)
    ctx.fillStyle = load
    ctx.fillRect(-u * 6, -u * 4, u * 6, u * 3)
    ctx.fillStyle = color
    ctx.fillRect(-u * 6, -u * 4, u * 6, u)
    ctx.fillStyle = '#3a2a1c'
    ctx.fillRect(-u * 4, 0, u * 2, u * 2)
    // The driver walks at the rear: a head, a tunic in the sender's colour, two legs.
    ctx.fillStyle = '#e0b48a'
    ctx.fillRect(-u * 9, -u * 3, u * 2, u * 2)
    ctx.fillStyle = color
    ctx.fillRect(-u * 9, -u, u * 2, u * 2)
    ctx.fillStyle = '#3a2a1c'
    ctx.fillRect(-u * 9, u, u, u)
    ctx.fillRect(-u * 8, u, u, u)
  }
  ctx.restore()
}
