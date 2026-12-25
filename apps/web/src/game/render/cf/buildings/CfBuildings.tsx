import { exposeLayer } from '../../voxel/bridge'
import { useLayoutEffect, useMemo } from 'react'
import { useSpriteLayer } from 'xipjs'
import { useCellAtlas } from '../atlas/useCellAtlas'
import type { CfRegistry } from '../registry'
import { registerBuildingLayer } from '../picking'
import { buildingGroundLine, OCCLUDER_SLOTS, registerOccluders } from '../depth/occluders'
import { BUILDING_CLASSES, BuildingsDriver } from './buildings-driver'
import { GLOW_CLASSES, PROP_CLASSES, SpecialTilesDriver } from './special-tiles-driver'
import { YardDriver } from './yard-driver'

/** z-order agreed with the other layers: buildings and props. */
const BUILDINGS_Z = 20
/** Huts, fires and their light sit under the buildings, as they did in the canvas. */
const PROPS_Z = 19
const GLOW_Z = 18
/** Home yards (plots and fences) on the ground, under the glow of the fires. */
const YARD_Z = 17.5

// 2048 wide: a page only takes the rows it fills, and a town on screen never needs a clear.
const BUILDING_PAGES = [2048, 2048, 2048, 2048, 2048, 2048, 2048, 2048]
const PROP_PAGES = [512, 512, 1024]
const GLOW_PAGES = [128, 128]
const HUT_CELL = PROP_CLASSES[1]

/**
 * Buildings, huts, fires and campfires as SpriteLayers; no React node per sprite.
 * The painters are the canvas ones: each distinct look is drawn once into an atlas.
 */
export function CfBuildings({ registry }: { registry: CfRegistry }) {
  const b = useCellAtlas(BUILDING_PAGES, BUILDING_CLASSES)
  const buildings = useSpriteLayer({
    atlases: b.atlases,
    sortByKey: true,
    zIndex: BUILDINGS_Z,
    sampling: 'nearest',
  })
  const p = useCellAtlas(PROP_PAGES, PROP_CLASSES)
  const props = useSpriteLayer({ atlases: p.atlases, sortByKey: true, zIndex: PROPS_Z, sampling: 'nearest' })
  const hits = useSpriteLayer({
    visible: false,
    sortByKey: true,
    anchorX: 0,
    anchorY: 0,
    zIndex: BUILDINGS_Z,
  })
  // Yards are untextured rectangles; like the foam, they borrow an atlas to have one.
  const yards = useSpriteLayer({ atlases: p.atlases, zIndex: YARD_Z, sampling: 'nearest' })
  const g = useCellAtlas(GLOW_PAGES, GLOW_CLASSES)
  const glow = useSpriteLayer({ atlases: g.atlases, sortByKey: true, zIndex: GLOW_Z, sampling: 'nearest' })

  exposeLayer('buildings', buildings, () => b.atlas.epoch)
  exposeLayer('props', props, () => p.atlas.epoch)
  exposeLayer('hits', hits)
  exposeLayer('yards', yards)
  const buildingsDriver = useMemo(
    () => new BuildingsDriver(buildings, b.atlas, hits),
    [buildings, b.atlas, hits],
  )
  const yardDriver = useMemo(() => new YardDriver(yards), [yards])
  const specialDriver = useMemo(
    () => new SpecialTilesDriver(props, p.atlas, glow, g.atlas),
    [props, p.atlas, glow, g.atlas],
  )
  useLayoutEffect(() => registry.add('buildings', buildingsDriver), [registry, buildingsDriver])
  useLayoutEffect(() => registerBuildingLayer((x, y) => buildingsDriver.pick(x, y)), [buildingsDriver])
  useLayoutEffect(() => registry.add('special', specialDriver), [registry, specialDriver])
  useLayoutEffect(() => registry.add('yards', yardDriver), [registry, yardDriver])
  useLayoutEffect(
    () =>
      registerOccluders('buildings', {
        layer: buildings,
        atlases: b.atlases,
        ...OCCLUDER_SLOTS.buildings,
        groundLine: buildingGroundLine,
      }),
    [buildings, b.atlases],
  )
  useLayoutEffect(
    () =>
      registerOccluders('huts', {
        layer: props,
        atlases: p.atlases,
        ...OCCLUDER_SLOTS.props,
        groundLine: (layer, i) =>
          layer.w[i] === HUT_CELL[0] && layer.h[i] === HUT_CELL[1] ? buildingGroundLine(layer, i) : NaN,
      }),
    [props, p.atlases],
  )
  return null
}
