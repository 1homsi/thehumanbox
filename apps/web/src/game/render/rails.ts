import { anchor, hover } from './voxel/anchors'
import { emitMapCue } from '../audio/map-events'
import { lineageEraTiers } from './draw-helpers'

import type { WorldState } from '../../shared/types'

import { drawLaunch, drawPlane, drawPlaneShadow, flightPosition, launchProgress } from './era-traffic'

import { TILE } from '../model/palette'

import { normKind } from './building-draw/footprints'

/** Rockets lifting off from spaceports and aircraft over modern tribes. */
export function drawEraTraffic(
  ctx: CanvasRenderingContext2D,
  world: WorldState,
  ox: number,
  oy: number,
  W: number,
  H: number,
  cameraZoom: number,
  t: number,
) {
  const airports = new Map<string, { x: number; y: number }>()
  for (const b of world.buildings ?? []) {
    if (b.decorative || b.ruined || (b.construction_progress ?? b.condition ?? 0) < 1) continue
    const kind = normKind(b.kind)
    if (kind === 'Airport' && b.lineage_id && !airports.has(b.lineage_id)) {
      airports.set(b.lineage_id, { x: b.x + (b.fw ?? 3) / 2, y: b.y + (b.fh ?? 3) / 2 })
    }
    if (kind !== 'Spaceport') continue
    const p = launchProgress(b.id, world.tick)
    if (p === null) continue
    const fw = b.fw ?? 3
    const fh = b.fh ?? 3
    const x = (b.x - ox + fw * 0.6) * TILE
    const y = (b.y - oy + fh) * TILE - 3
    if (x < -40 || x > W + 40 || y < -320 || y > H + 40) continue
    anchor(ctx, x, y)
    drawLaunch(ctx, x, y, p, t)
  }
  if (!airports.size) return
  const tiers = lineageEraTiers(world.lineage_eras)
  const scale = Math.max(1, 1.2 / Math.max(0.05, cameraZoom))
  for (const [lineage, centre] of airports) {
    if ((tiers.get(lineage) ?? 0) < 6) continue
    const f = flightPosition(lineage, centre, world.tick)
    if (!f) continue
    const x = (f.x - ox) * TILE
    const y = (f.y - oy) * TILE - 18
    if (x < -80 || x > W + 80 || y < -80 || y > H + 80) continue
    emitMapCue({ traffic: 'plane', x: x / TILE, y: y / TILE, direction: Math.sign(Math.cos(f.angle)) })
    hover(ctx, 0)
    drawPlaneShadow(ctx, x, y, scale)
    hover(ctx, 60)
    drawPlane(ctx, x, y, f.angle, scale)
  }
}
