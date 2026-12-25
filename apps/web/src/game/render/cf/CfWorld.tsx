import { RACING_FRAME_MS, isRacing } from '../world-pace'
import { voxelOn, voxelRegion, voxelTerrain, Z_LOAD } from '../voxel/bridge'
import { useCallback, useEffect, useMemo, useRef } from 'react'
import { useGame } from 'xipjs'
import type { WorldState } from '../../../shared/types'
import type { InterpRefs } from '../../../simulation/useSimulation'
import { logger } from '../../../shared/logger'
import { vegetationSeason } from '../landscape-style'
import { isSettled } from '../render-timing'
import { terrainSeason } from '../terrain-season'
import { TerrainTileLayer, type TerrainSyncFn } from '../terrain-tiles/TerrainTileLayer'
import { makeFrame } from './frame'
import { CfRegistry } from './registry'
import { wakeEngine } from './frame-clock'
import { registerContextRestoreWake, SleepyLoop, wakeRenderLoops } from './render-loop'
import { CfBuildings } from './buildings/CfBuildings'
import { CfGround } from './ground/CfGround'
import { CfLanduse } from './landuse/CfLanduse'
import { CfRoads } from './roads/CfRoads'
import { CfVegetation } from './vegetation/CfVegetation'
import { TerrainWatch } from './vegetation/terrain-watch'
import { t } from '../../../i18n'

/**
 * Least time between two rebuilds of the ground layers for a terrain change (ms). At normal speed the ground
 * changes less often than this; a fast-forwarded world changes it on nearly every frame (see TerrainWatch).
 */
const TERRAIN_REBUILD_MS = 1500
const RACING_TERRAIN_REBUILD_MS = 10_000

interface Props {
  world: WorldState
  interp?: InterpRefs
  cameraStateRef: React.MutableRefObject<{ x: number; y: number; zoom: number }>
  viewportDims: { w: number; h: number }
  rendererPaused: boolean
  /** The trade-route lens is on: the roads between settlements show (default on). */
  showTrade?: boolean
  /** The first frame of the world has been handed to the engine. */
  onFirstDraw: () => void
  onDrawError: (message: string) => void
}

/**
 * The static world on xipjs: the terrain TileLayer and the SpriteLayers for ground detail,
 * vegetation, land use, huts and buildings. One loop (30 Hz, like the simulation's frames)
 * feeds them the current world; they rewrite only what changed. Renders nothing itself.
 */
export function CfWorld({
  world,
  interp,
  cameraStateRef,
  viewportDims,
  rendererPaused,
  showTrade = true,
  onFirstDraw,
  onDrawError,
}: Props) {
  const engine = useGame()
  const registry = useMemo(() => new CfRegistry(), [])
  const watch = useMemo(() => new TerrainWatch(TERRAIN_REBUILD_MS), [])
  const terrainSyncRef = useRef<TerrainSyncFn | null>(null)
  const worldRef = useRef(world)
  worldRef.current = world
  const showTradeRef = useRef(showTrade)
  showTradeRef.current = showTrade
  const cachedBiomes = useRef<ArrayLike<number>[] | undefined>(undefined)
  const cachedDepth = useRef<ArrayLike<number>[] | undefined>(undefined)
  const hasDrawn = useRef(false)
  const painted = useRef(false)
  const onFirstDrawRef = useRef(onFirstDraw)
  onFirstDrawRef.current = onFirstDraw
  const onDrawErrorRef = useRef(onDrawError)
  onDrawErrorRef.current = onDrawError

  const gw = world.grid.width
  const gh = world.grid.height

  const step = useCallback(
    (w: WorldState) => {
      // Wire grids are delta-merged: biomes and depth only arrive with full frames.
      if (w.grid.biomes) cachedBiomes.current = w.grid.biomes as ArrayLike<number>[]
      if (w.grid.depth_map) cachedDepth.current = w.grid.depth_map as ArrayLike<number>[]
      const grid = w.grid
      const camera = cameraStateRef.current
      // The cover over the map comes off after the first pass, even before the terrain has arrived:
      // an empty map is ocean blue, as the cover is.
      const signalFirstDraw = () => {
        if (hasDrawn.current) return
        hasDrawn.current = true
        wakeEngine(engine, 30)
        requestAnimationFrame(() => requestAnimationFrame(() => onFirstDrawRef.current()))
      }
      if (!grid.tiles || grid.tiles.length < grid.height) {
        signalFirstDraw()
        return
      }
      terrainSyncRef.current?.({
        width: grid.width,
        height: grid.height,
        tiles: grid.tiles,
        biomes: cachedBiomes.current,
        depth_map: cachedDepth.current,
        season: terrainSeason(w),
        zoom: camera.zoom,
      })
      watch.minIntervalMs = isRacing(w.tick ?? 0, performance.now())
        ? RACING_TERRAIN_REBUILD_MS
        : TERRAIN_REBUILD_MS
      watch.update(
        grid.tiles,
        cachedBiomes.current,
        grid.width,
        grid.height,
        grid.origin_x ?? 0,
        grid.origin_y ?? 0,
        vegetationSeason(terrainSeason(w)),
      )
      const frame = makeFrame(
        w,
        cachedBiomes.current,
        camera,
        viewportDims,
        Date.now(),
        2,
        watch.revision,
        showTradeRef.current,
      )
      // The close-up looks further than the flat map: feed the layers all the land it shows.
      if (voxelOn() && camera.zoom >= Z_LOAD) {
        const more = voxelRegion(camera, grid.width, grid.height, viewportDims)
        const { win } = frame
        frame.win = {
          c0: Math.min(win.c0, more.c0),
          c1: Math.max(win.c1, more.c1),
          r0: Math.min(win.r0, more.r0),
          r1: Math.max(win.r1, more.r1),
        }
      }
      // The first paint of the ground is drawn whole, so the cover comes off a finished map; after it, the
      // drivers keep to the frame budget.
      if (registry.update(frame, painted.current)) wakeEngine(engine, 30)
      if (frame.terrainRevision > 0) painted.current = true
      signalFirstDraw()
    },
    [engine, cameraStateRef, viewportDims, registry, watch],
  )

  // Paint the current world right away (before the first rAF) so the map is not empty when it appears.
  useEffect(() => {
    const w = interp?.current.current ?? worldRef.current
    if (!w) return
    try {
      step(w)
    } catch (error) {
      logger.error('2d-world', 'GPU world drawing failed', error)
      onDrawErrorRef.current(t('common.renderer.drawFailed'))
    }
  }, [interp, step])

  useEffect(() => {
    if (rendererPaused) return
    let last = -Infinity
    let lastKey = ''
    let lastView = ''
    const loop = new SleepyLoop((now) => {
      if (document.hidden || now - last < 1000 / 30) return true
      const w = interp?.current.current ?? worldRef.current
      if (!w) return true
      const at = cameraStateRef.current
      const view = `${at.x}|${at.y}|${at.zoom}|${viewportDims.w}x${viewportDims.h}|${showTradeRef.current ? 1 : 0}`
      if (view === lastView && now - last < RACING_FRAME_MS && isRacing(w.tick ?? 0, now)) return true
      lastView = view
      last = now
      // A paused map with a still camera stays as it is (fires stop flickering, trees stop swaying):
      // the loop sleeps, and a new frame, a pan or a zoom wakes it.
      const cam = cameraStateRef.current
      const key = `${interp?.currentServerAt.current ?? 0}|${cam.x}|${cam.y}|${cam.zoom}|${viewportDims.w}x${viewportDims.h}|${showTradeRef.current ? 1 : 0}`
      // Work held for later (a terrain change waiting out its interval, drivers past the frame's budget)
      // keeps it awake.
      const owed = registry.pending || watch.pending
      if (interp && key === lastKey && isSettled(interp, now) && !owed) return false
      lastKey = key
      try {
        step(w)
      } catch (error) {
        logger.error('2d-world', 'GPU world drawing failed', error)
        onDrawErrorRef.current(t('common.renderer.drawFailed'))
        return false
      }
      return true
    })
    loop.wake()
    return () => loop.stop()
  }, [interp, rendererPaused, step, cameraStateRef, viewportDims, registry, watch])

  // The loop sleeps while nothing changes; the lens is read from a ref, so wake it.
  useEffect(() => wakeRenderLoops(), [showTrade])

  useEffect(() => registerContextRestoreWake(() => engine.loop.markDirty()), [engine])

  useEffect(() => {
    const handle = { registry, engine }
    ;(window as unknown as { __thbCf?: unknown }).__thbCf = handle
    return () => {
      delete (window as unknown as { __thbCf?: unknown }).__thbCf
    }
  }, [registry, engine])

  return (
    <>
      <TerrainTileLayer width={gw} height={gh} syncRef={terrainSyncRef} layerRef={voxelTerrain} />
      <CfVegetation registry={registry} />
      <CfRoads registry={registry} />
      <CfGround registry={registry} />
      <CfLanduse registry={registry} />
      <CfBuildings registry={registry} />
    </>
  )
}
