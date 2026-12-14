import { districtLook, storefrontLook } from '../building-draw/district'
import { lineageLife } from '../../../shared/lineageEras'
import { visibleScenery } from '../building-draw/scenery'
import { lineageEraIndexes } from '.././draw-helpers'
import { lookTier } from '../../model/era-branches'

import { drawBuilding, RUIN_CRUMBLE_TICKS, sortBuildingsByDepth } from '.././buildings2d'

import { passingState } from '.././building-draw/passing-state'

import { zoomDetailLevel } from '.././character-visuals'
import { TILE } from '../../model/palette'

import type { DrawFrame } from './frame'

/** The buildings in view, back to front (the 2D fallback). */
export function draw_buildings(f: DrawFrame) {
  const { ctx, world, cameraZoom, ox, oy, r0, r1, c0, c1 } = f
  if (!world.buildings || world.buildings.length === 0) return
  // Viewport-clip the building loop. A generous 6-tile margin covers the tallest building
  // footprints without false-negative culling.
  const BLDG_MARGIN = 6
  const cxLo = c0 - BLDG_MARGIN
  const cxHi = c1 + BLDG_MARGIN
  const ryLo = r0 - BLDG_MARGIN
  const ryHi = r1 + BLDG_MARGIN
  const bdp = world.day_progress ?? 0.5
  const bNight = world.is_day ? 0 : Math.max(0, Math.min(1, 1 - Math.abs(bdp - 0.5) * 2))
  const buildingDetail = zoomDetailLevel(cameraZoom)
  const scenery = visibleScenery(world.buildings, buildingDetail)
  const sorted = sortBuildingsByDepth(
    world.buildings.filter(
      (b) => b.x - ox >= cxLo && b.x - ox <= cxHi && b.y - oy >= ryLo && b.y - oy <= ryHi,
    ),
  )
  const districtAt = districtLook(world.organisms)
  const localEras = lineageLife(world)
  const eras = lineageEraIndexes(localEras, world.lineage_branches)
  for (const b of sorted) {
    if (b.decorative && !scenery.has(b.id)) continue
    if (typeof b.x !== 'number' || typeof b.y !== 'number') continue
    drawBuilding(
      ctx,
      {
        district:
          b.function === 'Housing'
            ? districtAt(b.owner_lineage ?? b.lineage_id ?? '', b.x, b.y)
            : storefrontLook(b, districtAt),
        id: b.id,
        kind: b.kind,
        x: b.x,
        y: b.y,
        condition: b.condition,
        damage: b.damage,
        integrity: b.integrity,
        ruined: b.ruined,
        repairing: b.repairing,
        supper_closed: b.supper_closed,
        footprint: b.footprint,
        fw: b.fw,
        fh: b.fh,
        // The sim sends the owner as `lineage_id`; reading only `owner_lineage` left every building
        // in the Stone Age style.
        tier: lookTier(eras.get(b.owner_lineage ?? b.lineage_id ?? '') ?? 0),
        era: eras.get(b.owner_lineage ?? b.lineage_id ?? '') ?? 0,
        ruinAge:
          b.ruined && b.ruined_at_tick != null ? (world.tick - b.ruined_at_tick) / RUIN_CRUMBLE_TICKS : 0,
        state: passingState(b, world.tick),
      },
      ox,
      oy,
      TILE,
      bNight,
      buildingDetail,
    )
  }
}
