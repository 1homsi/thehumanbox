import { anchor, unanchor } from '../../voxel/anchors'
import { motionTime } from '../../../../shared/motion'
import { DAY_TICKS } from '../../../model/calendar'
import { TILE } from '../../../model/palette'
import { TILE_ID } from '../../../model/terrain-ids'
import type { CfFrame } from './frame'
import { ROAD_BRIDGE } from '../roads/road-art'

type Ctx = CanvasRenderingContext2D
type Step = { x: number; y: number; tick: number; color: string }
export function printColor(tile: number, wet: boolean) {
  if (tile === TILE_ID.SNOW) return '#91b1c9'
  if (tile === TILE_ID.SAND) return '#ad8052'
  return wet && tile === TILE_ID.GRASS ? '#634332' : ''
}

// Keep a bounded trail per renderer, in world coordinates so it survives camera movement.
export class VillageScenes {
  private positions = new Map<string, { x: number; y: number }>()
  private steps: Step[] = []
  private tick = -1
  private storm = false
  private celebrateUntil = -1

  paint(ctx: Ctx, f: CfFrame, homes?: ReadonlySet<number>) {
    const { world: w, zoom, ox, oy, bounds: b } = f
    const tick = w.tick
    if (tick < this.tick) {
      this.steps = []
      this.positions.clear()
      this.celebrateUntil = -1
      this.storm = false
    }
    const storm = w.weather?.kind === 'storm' || w.drought
    if (this.storm && !storm) this.celebrateUntil = tick + 45
    this.storm = storm
    const advance = this.tick !== tick
    this.tick = tick
    if (zoom < 1.2) {
      this.positions.clear()
      this.steps = []
      return
    }
    const time = motionTime(f.t)
    const phase = Math.floor(time / 180)
    const visible = (x: number, y: number) =>
      x - ox >= b.c0 - 2 && x - ox <= b.c1 + 2 && y - oy >= b.r0 - 2 && y - oy <= b.r1 + 2
    const X = (x: number) => Math.round((x - ox + 0.5) * TILE)
    const Y = (y: number) => Math.round((y - oy + 0.5) * TILE)
    const dot = (x: number, y: number, c: string, width = 2, height = 2) => {
      ctx.fillStyle = c
      ctx.fillRect(Math.round(x), Math.round(y), width, height)
    }
    ctx.save()
    const evening = tick % DAY_TICKS >= DAY_TICKS * 0.7 && tick % DAY_TICKS < DAY_TICKS * 0.85
    const match = evening && (Math.floor(tick / DAY_TICKS) + 1) % 5 === 0
    const flag =
      w.season === 'scarcity'
        ? '#a5dfea'
        : w.season === 'decline'
          ? '#df8043'
          : w.season === 'recovery'
            ? '#91c560'
            : '#f9cf69'
    for (const festival of w.festivals ?? []) {
      if (festival.x == null || festival.y == null || !visible(festival.x, festival.y)) continue
      const x = X(festival.x),
        y = Y(festival.y)
      anchor(ctx, x, y)
      for (const dx of [-13, 13]) dot(x + dx, y - 17, '#674429', 1, 17)
      for (let dx = -12; dx <= 12; dx++) {
        const top = y - 17 + Math.round(3 * (1 - (dx / 12) ** 2))
        dot(x + dx, top, '#59342c', 1, 1)
        if (dx % 5 === 0) {
          dot(x + dx - 1, top + 1, flag, 3, 2)
          dot(x + dx + (phase % 2), top + 3, flag, 1, 1)
        }
      }
    }
    for (const house of w.buildings ?? []) {
      if (!visible(house.x, house.y)) continue
      const x = X(house.x + ((house.fw ?? 2) - 1) / 2),
        y = Y(house.y + (house.fh ?? 2) - 1)
      anchor(ctx, x, y + TILE / 2)
      if (house.ruined) {
        const age = Math.max(0, tick - (house.ruined_at_tick ?? tick))
        for (let i = 0; i < 6; i++) {
          const dx = ((house.id + i * 7) % 17) - 8
          const dy = (i * 3) % 5
          const overgrown = age > 600 * (i + 1)
          dot(x + dx, y + dy, overgrown ? '#66863a' : '#736457', 3, 2)
          if (overgrown) dot(x + dx + 1, y + dy - 1, '#9ba955')
        }
      } else if (w.is_day === false && homes?.has(house.id) && (house.construction_progress ?? 1) >= 1) {
        for (const dx of [-4, 3]) {
          dot(x + dx - 1, y - 5, '#613d2b', 4, 5)
          dot(x + dx, y - 4, '#ffcd65', 2, 3)
        }
        dot(x + 6, y - 2, '#673921', 3, 4)
        dot(x + 7, y - 1, (phase + house.id) % 4 ? '#ffa93b' : '#ffe195', 1, 2)
      }
      if (
        !house.ruined &&
        !house.decorative &&
        (house.damage ?? 0) < 0.5 &&
        (house.construction_progress ?? house.condition ?? 1) >= 1
      ) {
        if (evening && !house.supper_closed && (house.kind === 'restaurant' || house.kind === 'cafe')) {
          dot(x - 6, y - 3, '#553029', 12, 4)
          dot(x - 6, y - 3, '#c08249', 12, 1)
          for (const dx of [-3, 3]) {
            dot(x + dx - 1, y - 4, '#ffe2b4', 3, 1)
            dot(x + dx, y - 5, '#d57939', 2, 1)
            dot(x + dx + (phase % 2), y - 7 - (phase % 3), '#f7eace', 1, 2)
          }
        }
        if (match && house.kind === 'stadium') {
          const crowd = f.organisms.filter(
            (o) =>
              o.alive &&
              o.lineage_id === (house.lineage_id ?? house.owner_lineage) &&
              Math.max(Math.abs(o.x - house.x), Math.abs(o.y - house.y)) <= 6,
          )
          for (let i = 0; i < Math.min(9, crowd.length); i++) {
            const row = y - 9 - ((phase + i) % 4 === 0 ? 2 : 0)
            dot(x - 13 + i * 3, row, i % 2 ? flag : '#f8e5bf', 2, 2)
            dot(x - 13 + i * 3, row + 2, i % 2 ? '#a0473e' : '#366187', 2, 2)
          }
        }
      }
      const since = tick - (house.last_damage_tick ?? -100)
      if (since >= 0 && since < 18 && time > 0) {
        const p = since / 18
        for (let i = 0; i < 8; i++) {
          const dx = (i - 3.5) * 5 * p
          dot(
            x + dx,
            y - 4 - (10 + (i % 3) * 3) * 4 * p * (1 - p) + 5 * p,
            i % 2 ? '#b27a4a' : '#726359',
            2 + (i % 2),
            2,
          )
        }
      }
    }
    const people = f.organisms.filter((o) => o.alive && visible(o.x, o.y))
    const byId = new Map(people.map((o) => [o.id, o]))
    const wet = w.weather?.kind === 'rain' || w.weather?.kind === 'wet' || w.weather?.kind === 'storm'
    const riders = new Set(w.vehicles?.flatMap((v) => [v.rider_id, ...(v.passenger_ids ?? [])]))
    if (advance) {
      for (const id of this.positions.keys()) if (!byId.has(id)) this.positions.delete(id)
      this.steps = this.steps.filter((s) => tick - s.tick < 70)
    }
    for (const o of people) {
      const x = X(o.x),
        y = Y(o.y)
      anchor(ctx, x, y)
      const col = Math.floor(o.x - ox),
        row = Math.floor(o.y - oy)
      const tile = w.grid.tiles?.[row]?.[col]
      const last = this.positions.get(o.id)
      if (advance && (!last || Math.hypot(o.x - last.x, o.y - last.y) > 0.55)) {
        this.positions.set(o.id, { x: o.x, y: o.y })
        if (last && Math.hypot(o.x - last.x, o.y - last.y) < 4) {
          const color = printColor(w.grid.tiles?.[Math.floor(last.y - oy)]?.[Math.floor(last.x - ox)], wet)
          if (color) this.steps.push({ ...last, color, tick })
        }
      }
      if (
        (tile === TILE_ID.WATER || tile === TILE_ID.FLOODED) &&
        !riders.has(o.id) &&
        w.grid.roads?.[row]?.[col] !== ROAD_BRIDGE
      ) {
        const r = 4 + ((phase + o.id.length) % 4)
        for (const d of [-1, 1]) dot(x + d * r - 1, y, '#a8e6e8', 3, 1)
        dot(x - 3, y + Math.floor(r / 2), '#dcf5ed', 6, 1)
        continue
      }
      const thought = o.thought ?? ''
      if (
        thought === 'carrying water to a fire' ||
        thought === 'putting out a fire' ||
        thought === 'filling a fire bucket'
      ) {
        dot(x - 3, y - 10, '#733527', 7, 2)
        dot(x - 2, y - 12, '#da542b', 5, 2)
        dot(x, y - 11, '#ffe181', 1, 2)
        dot(x + 3, y - 3, '#48424c', 4, 4)
        dot(x + 3, y - 3, '#77c8e3', 4, 1)
      } else if (thought.startsWith('now I know:')) {
        // It has just dawned on them: a small light over the head, with rays that blink.
        const h = y - 17
        dot(x - 1, h, '#ffe27a', 3, 3)
        dot(x, h, '#fff8d2', 1, 2)
        dot(x - 1, h + 3, '#8a7350', 3, 1)
        if (phase % 2) {
          dot(x - 4, h + 1, '#ffd44f', 2, 1)
          dot(x + 3, h + 1, '#ffd44f', 2, 1)
          dot(x, h - 3, '#ffd44f', 1, 2)
        }
      } else if (thought.startsWith('showing ') && thought.endsWith(' what I know')) {
        dot(x + 4, y - 9, '#f8ebcc', 7, 4)
        dot(x + 4, y - 5, '#f8ebcc', 2, 1)
        for (let i = 0; i <= phase % 3; i++) dot(x + 5 + i * 2, y - 7, '#8a6a3a', 1, 1)
      } else if (thought === 'answering a call for help' || thought === 'helping a frightened neighbor') {
        dot(x - 3, y - 10, '#203451', 7, 2)
        dot(x - 2, y - 12, '#42699b', 5, 2)
        dot(x, y - 11, '#ffd67b', 1, 2)
      } else if (thought === 'treating a neighbor' || thought === 'visiting a sick neighbor') {
        dot(x + 3, y - 4, '#f8ebcc', 5, 5)
        dot(x + 5, y - 3, '#bf3729', 1, 3)
        dot(x + 4, y - 2, '#bf3729', 3, 1)
      } else if (thought === 'walking with the mourners') {
        dot(x + 3, y - 3, '#f7dfac', 1, 4)
        dot(x + 3, y - 5 - (phase % 2), '#ffa741', 1, 2)
      }
      const encounter = w.faith?.encounters?.[o.lineage_id]?.[0]
      const recent = encounter && encounter[0] <= tick && tick - encounter[0] < 32 ? encounter[1] : null
      const mate = o.partner_id && byId.get(o.partner_id)
      if (
        mate &&
        o.id < mate.id &&
        mate.partner_id === o.id &&
        Math.hypot(mate.x - o.x, mate.y - o.y) <= 2.3 &&
        Math.hypot(mate.x - o.x, mate.y - o.y) > 0.65 &&
        (thought === 'walking hand in hand' || mate.thought === 'walking hand in hand')
      ) {
        const dx = X(mate.x) - x,
          dy = Y(mate.y) - y
        // On a north-south walk join hands at the side, clear of both faces.
        const side = Math.abs(dx) < 5 ? 5 : 0
        for (let i = 0; i <= 8; i++) {
          const p = i / 8
          dot(x + dx * p + side * Math.sin(p * Math.PI), y - 3 + dy * p + Math.sin(p * Math.PI), '#edb080')
        }
        dot(x + dx / 2 + side - 1, y + dy / 2 - 3, '#ffdb99', 3, 2)
      }
      if (/harvesting|reaping|carrying grain|threshing|gathering crops/.test(thought)) {
        const h = y - 3 + (phase % 2)
        dot(x + 2, h, '#70401f', 7, 5)
        dot(x + 3, h + 1, '#cb8842', 5, 3)
        dot(x + 2, h, '#ffe09b', 7, 1)
        for (let i = 0; i < 3; i++) dot(x + 3 + i * 2, h - 2 - (i % 2), i === 1 ? '#a0c04e' : '#f3b642', 1, 3)
      } else if (o.mood === 'grieving' || thought.startsWith('mourning')) {
        dot(x + 3, y - 8 + (phase % 4), '#9fddfc', 1, 2)
        dot(x - 4, y - 3, '#352843', 3, 2)
      } else if (
        recent === 'gift' ||
        recent === 'revived' ||
        recent === 'answered' ||
        thought.includes('our prayer') ||
        (!storm && tick < this.celebrateUntil && (o.fear_level ?? 0) < 0.4)
      ) {
        const h = y - 13 - ((phase + x) % 4)
        dot(x - 2, h, '#ffce59', 5, 1)
        dot(x, h - 2, '#fff1b6', 1, 5)
        dot(x + 4, h + 2, '#ee8351')
      } else if (recent === 'harm' || thought === 'fearing the wrath of the gods') {
        dot(x, y - 16, '#ff9766', 2, 4)
        dot(x, y - 11, '#ffdfaa')
      } else if (thought === 'playing tag' || thought === 'running away in tag') {
        dot(x - 5, y + 2 - (phase % 3), '#e8d2a0')
        dot(x - 7, y + 1, '#b68b52', 1, 1)
      }
    }
    if (this.steps.length > 384) this.steps.splice(0, this.steps.length - 384)
    unanchor(ctx)
    for (const s of this.steps) {
      if (!visible(s.x, s.y)) continue
      ctx.globalAlpha = 0.7 * (1 - (tick - s.tick) / 70)
      dot(X(s.x) - 1, Y(s.y), s.color, 1, 2)
      dot(X(s.x) + 1, Y(s.y) - 2, s.color, 1, 2)
    }
    ctx.globalAlpha = 1
    for (const a of w.viewport_animals ?? w.animals ?? []) {
      if (a.away || !visible(a.x, a.y)) continue
      const x = X(a.x),
        y = Y(a.y) - 10
      anchor(ctx, x, y + 10)
      if (a.sleeping) {
        const h = y - ((phase + a.id) % 4)
        dot(x, h, '#eee7cd', 3, 1)
        dot(x + 1, h + 1, '#eee7cd', 1, 1)
        dot(x, h + 2, '#eee7cd', 3, 1)
      } else if (a.hunting) {
        dot(x - 2, y, '#ff9c54', 2, 1)
        dot(x + 1, y, '#ff9c54', 2, 1)
      }
    }
    unanchor(ctx)
    ctx.restore()
  }
}
