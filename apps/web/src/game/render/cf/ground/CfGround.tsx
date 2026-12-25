import { exposeLayer } from '../../voxel/bridge'
import { useLayoutEffect, useMemo } from 'react'
import { useSpriteLayer } from 'xipjs'
import { useCellAtlas } from '../atlas/useCellAtlas'
import type { CfRegistry } from '../registry'
import { FoamDriver, GROUND_CLASSES, PatchDriver, ShoreDriver, StructureDriver } from './ground-drivers'
import { AccentDriver } from './terrain-accents'
import { FringeDriver } from './biome-fringe'
import { CattailDriver } from './cattails'
import { WaterPlantDriver } from './water-plants'
import { SeaChartDriver } from './sea-chart-driver'

/**
 * Where the ground detail sits: the shore banks and reeds were part of the terrain (under the
 * day/night tint, which is at 5), the rest was drawn after it.
 */
const SHORE_Z = 2.5
/** The sea chart's contours: on the ground's water, under the shore and everything on it. */
const SEA_CHART_Z = 1
const FOAM_Z = 5.2
const PATCH_Z = 5.5
const STRUCTURE_Z = 5.6
/** The ragged edges between kinds of ground: on the terrain, under the sea chart and everything else. */
const FRINGE_Z = 0.8
/** Dune marks and lava veins: over the tint (so the lava glows at night), under the buildings. */
const ACCENT_Z = 5.25
/** Lily pads: on the open water, over the shore marks, under the foam and the ice's wash. */
const WATER_PLANT_Z = 2.6
/** Cattails stand on the wetland shore: over the ground, under the trees and the people. */
const CATTAIL_Z = 4.4

/** Shoreline, foam, food and mineral patches and the settlement marks, as SpriteLayers. */
export function CfGround({ registry }: { registry: CfRegistry }) {
  const chartAtlas = useCellAtlas([256], GROUND_CLASSES)
  const chart = useSpriteLayer({ atlases: chartAtlas.atlases, zIndex: SEA_CHART_Z, sampling: 'nearest' })
  const shoreAtlas = useCellAtlas([512, 512], GROUND_CLASSES)
  const shore = useSpriteLayer({ atlases: shoreAtlas.atlases, zIndex: SHORE_Z, sampling: 'nearest' })
  const patchAtlas = useCellAtlas([256], GROUND_CLASSES)
  const patches = useSpriteLayer({ atlases: patchAtlas.atlases, zIndex: PATCH_Z, sampling: 'nearest' })
  // The foam is untextured rectangles; it borrows the patch atlas only to have one.
  const foam = useSpriteLayer({ atlases: patchAtlas.atlases, zIndex: FOAM_Z, sampling: 'nearest' })
  // Dune marks and lava veins are untextured rectangles too.
  const accents = useSpriteLayer({ atlases: patchAtlas.atlases, zIndex: ACCENT_Z, sampling: 'nearest' })
  // So are the edges between kinds of ground.
  const fringe = useSpriteLayer({ atlases: patchAtlas.atlases, zIndex: FRINGE_Z, sampling: 'nearest' })
  // Lily pads are untextured rectangles too.
  const waterPlants = useSpriteLayer({
    atlases: patchAtlas.atlases,
    zIndex: WATER_PLANT_Z,
    sampling: 'nearest',
  })
  const cattails = useSpriteLayer({ atlases: patchAtlas.atlases, zIndex: CATTAIL_Z, sampling: 'nearest' })
  const structureAtlas = useCellAtlas([256], GROUND_CLASSES)
  const structure = useSpriteLayer({
    atlases: structureAtlas.atlases,
    zIndex: STRUCTURE_Z,
    sampling: 'nearest',
  })

  exposeLayer('chart', chart)
  exposeLayer('shore', shore)
  exposeLayer('patches', patches, () => patchAtlas.atlas.epoch)
  exposeLayer('accents', accents)
  exposeLayer('fringe', fringe)
  exposeLayer('waterPlants', waterPlants)
  exposeLayer('cattails', cattails)
  exposeLayer('structure', structure, () => structureAtlas.atlas.epoch)
  const drivers = useMemo(
    () => ({
      chart: new SeaChartDriver(chart, chartAtlas.atlas),
      shore: new ShoreDriver(shore, shoreAtlas.atlas),
      patches: new PatchDriver(patches, patchAtlas.atlas),
      foam: new FoamDriver(foam),
      accents: new AccentDriver(accents),
      fringe: new FringeDriver(fringe),
      waterPlants: new WaterPlantDriver(waterPlants),
      cattails: new CattailDriver(cattails),
      structure: new StructureDriver(structure, structureAtlas.atlas),
    }),
    [
      chart,
      chartAtlas.atlas,
      shore,
      shoreAtlas.atlas,
      patches,
      patchAtlas.atlas,
      foam,
      accents,
      fringe,
      waterPlants,
      cattails,
      structure,
      structureAtlas.atlas,
    ],
  )
  useLayoutEffect(() => {
    const removers = [
      registry.add('seaChart', drivers.chart),
      registry.add('shore', drivers.shore),
      registry.add('patches', drivers.patches),
      registry.add('foam', drivers.foam),
      registry.add('accents', drivers.accents),
      registry.add('fringe', drivers.fringe),
      registry.add('waterPlants', drivers.waterPlants),
      registry.add('cattails', drivers.cattails),
      registry.add('structure', drivers.structure),
    ]
    return () => removers.forEach((remove) => remove())
  }, [registry, drivers])
  return null
}
