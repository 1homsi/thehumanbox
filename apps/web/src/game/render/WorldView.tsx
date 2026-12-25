import { VoxelGate } from './voxel/VoxelGate'
import { setVoxelBackend, useVoxelOn } from './voxel/bridge'
import { useGameAudio } from '../audio/useGameAudio'
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react'
import { Game, World, Camera2D } from 'xipjs'
import type { PrayerInfo, WorldState } from '../../shared/types'
import type { InterpRefs } from '../../simulation/useSimulation'
import { useUIStore } from '../../state/store'
import { useCameraFocus } from '../../state/camera-focus'
import { t } from '../../i18n'
import { buildTerritoryIndex } from '../model/territory'
import { TILE } from '../model/palette'
import { CanvasCameraController } from './CanvasCameraController'
import { World2DErrorBoundary } from './World2DErrorBoundary'
import { WorldMapHud } from './WorldMapHud'
import { FamineTints } from './FamineTints'
import { FallenMarkers } from './FallenMarkers'
import { MapControls } from './MapControls'
import { TerritoryHoverCard } from './hover/TerritoryHoverCard'
import { ThingHoverCard } from './hover/ThingHoverCard'
import { installBenchHooks } from './bench-hooks'
import { SkyOverlay } from './SkyOverlay'
import { ActionFxLayer } from './action-fx/ActionFxLayer'
import { MAX_MAP_ZOOM, maxMapZoom, minMapZoom, type MapCommand } from './camera-controls'
import { CanvasWorldFallback } from './world-view/CanvasWorldFallback'
import { useRendererBackend } from './world-view/useRendererBackend'
import { useMapPointer } from './world-view/useMapPointer'
import { CfWorld } from './cf/CfWorld'
import { CfMapCameraController } from './cf/input/CfMapCameraController'
import { placementSpacing } from './cf/input/placement-stroke'
import { CfOverlays } from './cf/overlays/CfOverlays'
import { AnimalSpriteLayers } from './cf/animals/AnimalSpriteLayers'
import { PeopleSpriteLayers } from './cf/people/PeopleSpriteLayers'
import { WORLD_MAX_DPR } from './world-dpr'
import { OCEAN, hex } from './art-palette'

/** Past the map the sea stays in its deepest band, so the world has no visible edge. */
const WORLD_EDGE = hex(OCEAN.abyss)

interface Props {
  world: WorldState
  interp?: InterpRefs
  rendererPaused?: boolean
  sandboxArmed?: boolean
  sandboxLabel?: string | null
  sandboxIcon?: string
  sandboxId?: string
  sandboxRadius?: number
  /** The armed tool places one thing per point: a mouse drag lays a line of them. */
  sandboxDragPlaces?: boolean
  /** The brush setting, which spaces the placements of a drag. */
  sandboxBrush?: number
  onSandboxApply?: (worldX: number, worldY: number) => void
  /** A prayer bubble on the map was clicked. */
  onPrayerClick?: (prayer: PrayerInfo) => void
}

export function WorldView({
  world,
  interp,
  rendererPaused = false,
  sandboxArmed,
  sandboxLabel,
  sandboxIcon,
  sandboxId,
  sandboxRadius,
  sandboxDragPlaces = false,
  sandboxBrush = 2,
  onSandboxApply,
  onPrayerClick,
}: Props) {
  const selectedOrgId = useUIStore((s) => s.selectedOrgId)
  const followOrgId = useUIStore((s) => s.followOrgId)
  const overlay = useUIStore((s) => s.overlay)
  const closeUp3d = useVoxelOn()
  const focus = useUIStore((s) => s.focus)
  const setFocus = useUIStore((s) => s.setFocus)
  const viewFlags = useUIStore((s) => s.viewFlags)
  const onOrgSelect = useUIStore((s) => s.selectOrg)
  // Dev builds only: the console and the browser checks read and steer the UI through this.
  const latestWorld = useRef(world)
  latestWorld.current = world
  useEffect(() => {
    if (import.meta.env.DEV)
      (window as unknown as { __thbDev?: unknown }).__thbDev = {
        ui: useUIStore,
        focus: useCameraFocus,
        world: () => latestWorld.current,
      }
  }, [])
  const territoryIndex = useMemo(() => buildTerritoryIndex(world.territory), [world.territory])
  const W = world.grid.width * TILE
  const H = world.grid.height * TILE
  const cx = W / 2
  const cy = H / 2

  const ox = world.grid.origin_x ?? 0
  const oy = world.grid.origin_y ?? 0

  const containerRef = useRef<HTMLDivElement>(null)
  const commandRef = useRef<MapCommand | null>(null)
  const cameraStateRef = useRef({ x: cx, y: cy, zoom: 1.5 })
  useGameAudio(latestWorld, cameraStateRef)
  // Dev builds only: lets cf-compare.html drive and read the camera.
  if (import.meta.env.DEV) (window as unknown as { __thbCamera?: unknown }).__thbCamera = cameraStateRef
  // `?bench`: the benchmark harness drives the camera through window.__thbBench.
  useEffect(
    () =>
      installBenchHooks({
        focusTribe: (id) => useUIStore.getState().setFocus('lineage:' + id),
        camera: cameraStateRef,
        command: commandRef,
        world: () => latestWorld.current,
      }),
    [],
  )
  // Other panels (the prayer list) ask the camera to look at a tile.
  const focusRequest = useCameraFocus((s) => s.request)
  // The request is one-shot: consume it so remounting the map (back from a
  // home interior) or a new world origin does not replay it.
  const originRef = useRef({ ox, oy })
  originRef.current = { ox, oy }
  // A layout effect, so the command is waiting before the camera controller's own (passive) effects run:
  // a request made as the map mounts (a new world's first look) is then the view the map opens on, rather
  // than the whole world for a frame followed by a jump.
  useLayoutEffect(() => {
    if (!focusRequest) return
    const { ox, oy } = originRef.current
    commandRef.current =
      focusRequest.kind === 'fit'
        ? { kind: 'fit' }
        : {
            kind: 'focus',
            x: (focusRequest.x - ox + 0.5) * TILE,
            y: (focusRequest.y - oy + 0.5) * TILE,
            zoom: focusRequest.zoom,
          }
    useCameraFocus.setState((s) => (s.request === focusRequest ? { request: null } : s))
  }, [focusRequest])
  const [dims, setDims] = useState({ w: 0, h: 0 })
  const {
    mapReady,
    renderBackend,
    drawError,
    reportDrawError,
    retryRenderer,
    rendererKey,
    handleFirstDraw,
    handleGPUFailure,
    handleGameReady,
  } = useRendererBackend({ rendererPaused, containerRef, dims })

  const followTarget = followOrgId
    ? (() => {
        const org = world.organisms.find((o) => o.id === followOrgId && o.alive)
        // People are drawn at the middle of their tile, half a tile past (x, y).
        return org ? { x: (org.x - ox + 0.5) * TILE, y: (org.y - oy + 0.5) * TILE } : null
      })()
    : null

  // The map controls' "centre on the selected person" button; absent when nobody is selected.
  const selectedOrg = selectedOrgId
    ? world.organisms.find((o) => o.id === selectedOrgId && o.alive)
    : undefined
  const zoomRange = useMemo(
    () => ({ min: minMapZoom({ w: W, h: H }, { w: dims.w, h: dims.h }), max: maxMapZoom() }),
    // eslint-disable-next-line react-hooks/exhaustive-deps -- `maxMapZoom` follows `closeUp3d`
    [closeUp3d, W, H, dims.w, dims.h],
  )
  // Before the camera controllers' own (passive) effects, which read the zoom limit.
  useLayoutEffect(() => setVoxelBackend(renderBackend === 'gpu'), [renderBackend])
  // Turned off, or given up on by a slow device, while looking closer than the flat map goes: step back to its limit.
  useEffect(() => {
    const { zoom } = cameraStateRef.current
    if (!closeUp3d && zoom > MAX_MAP_ZOOM) commandRef.current = { kind: 'zoom', factor: MAX_MAP_ZOOM / zoom }
  }, [closeUp3d])
  const locateSelected = selectedOrg
    ? () => {
        commandRef.current = {
          kind: 'focus',
          x: (selectedOrg.x - ox + 0.5) * TILE,
          y: (selectedOrg.y - oy + 0.5) * TILE,
        }
      }
    : undefined

  const {
    overPrayer,
    handlePointerDown,
    handlePointerMove,
    handlePointerLeave,
    handlePointerCancel,
    handleClick,
    handleTap,
  } = useMapPointer({
    containerRef,
    cameraStateRef,
    dims,
    world,
    ox,
    oy,
    sandboxArmed,
    onSandboxApply,
    onPrayerClick,
    viewFlags,
    focus,
    territoryIndex,
    setFocus,
    onOrgSelect,
  })

  useLayoutEffect(() => {
    const el = containerRef.current
    if (!el) return
    const measure = () => {
      const { clientWidth, clientHeight } = el
      if (clientWidth > 0 && clientHeight > 0) {
        setDims({ w: clientWidth, h: clientHeight })
      }
    }
    measure()
    const obs = new ResizeObserver(measure)
    obs.observe(el)
    return () => obs.disconnect()
  }, [])

  return (
    <div
      ref={containerRef}
      className={sandboxArmed ? 'map2d-world ph-no-rageclick' : 'map2d-world'}
      tabIndex={0}
      aria-label={t('common.worldMapLabel')}
      style={{
        flex: 1,
        minWidth: 0,
        overflow: 'hidden',
        cursor: sandboxArmed ? 'crosshair' : overPrayer ? 'pointer' : 'grab',
        position: 'relative',
        // touch-action: none stops the browser from claiming
        // two-finger pinch as page-zoom; the gesture handler
        // gets the events instead.
        touchAction: 'none',
      }}
      // On the GPU path xipjs's camera reports taps; the 2D fallback reads clicks itself.
      onPointerDown={renderBackend === 'gpu' ? undefined : handlePointerDown}
      onPointerMove={handlePointerMove}
      onPointerLeave={handlePointerLeave}
      onPointerCancel={handlePointerCancel}
      onClick={renderBackend === 'gpu' ? undefined : handleClick}
    >
      <div
        style={{
          position: 'absolute',
          inset: 0,
          background: WORLD_EDGE,
          zIndex: 10,
          pointerEvents: 'none',
          opacity: mapReady ? 0 : 1,
          transition: 'opacity 280ms ease-out',
        }}
      />
      {dims.w > 0 &&
        dims.h > 0 &&
        (renderBackend === 'gpu' ? (
          <World2DErrorBoundary key={rendererKey} onCrash={handleGPUFailure}>
            <Game
              mode="onDemand"
              gravity={0}
              width={dims.w}
              height={dims.h}
              // A DPR-3 phone draws 9 backing pixels per CSS pixel. Cap the canvas at 2, the same
              // bound the 2D fallback uses; `scale="pixel"` keeps the sprites crisp under the
              // browser's upscale instead of blurring them.
              maxDpr={WORLD_MAX_DPR}
              scale="pixel"
              onReady={handleGameReady}
              style={{ display: 'block' }}
            >
              <World background={WORLD_EDGE}>
                <Camera2D />

                <CfWorld
                  world={world}
                  interp={interp}
                  cameraStateRef={cameraStateRef}
                  viewportDims={dims}
                  rendererPaused={rendererPaused}
                  showTrade={viewFlags.tradeRoutes}
                  onFirstDraw={handleFirstDraw}
                  onDrawError={reportDrawError}
                />
                <AnimalSpriteLayers
                  world={world}
                  interp={interp}
                  viewFlags={viewFlags}
                  rendererPaused={rendererPaused}
                />
                <PeopleSpriteLayers
                  world={world}
                  interp={interp}
                  selectedOrgId={selectedOrgId}
                  focus={focus}
                  viewFlags={viewFlags}
                  rendererPaused={rendererPaused}
                  cameraStateRef={cameraStateRef}
                />
                <CfOverlays
                  world={world}
                  interp={interp}
                  selectedOrgId={selectedOrgId}
                  overlay={overlay}
                  focus={focus}
                  viewFlags={viewFlags}
                  rendererPaused={rendererPaused}
                  cameraStateRef={cameraStateRef}
                  viewportDims={dims}
                />

                <CfMapCameraController
                  commandRef={commandRef}
                  worldW={W}
                  worldH={H}
                  containerW={dims.w}
                  containerH={dims.h}
                  containerEl={containerRef.current}
                  cameraStateRef={cameraStateRef}
                  followOrgId={followOrgId}
                  followTarget={followTarget}
                  onTap={handleTap}
                  toolArmed={sandboxArmed}
                  placeAlongDrag={sandboxDragPlaces}
                  placeSpacing={placementSpacing(sandboxBrush)}
                  onPlace={handleTap}
                />
              </World>
            </Game>
          </World2DErrorBoundary>
        ) : (
          <>
            <CanvasWorldFallback
              key={rendererKey}
              world={world}
              interp={interp}
              selectedOrgId={selectedOrgId}
              overlay={overlay}
              focus={focus}
              viewFlags={viewFlags}
              rendererPaused={rendererPaused}
              onFirstDraw={handleFirstDraw}
              onDrawError={reportDrawError}
              cameraStateRef={cameraStateRef}
              viewportDims={dims}
            />
            <CanvasCameraController
              commandRef={commandRef}
              worldW={W}
              worldH={H}
              containerW={dims.w}
              containerH={dims.h}
              containerEl={containerRef.current}
              cameraStateRef={cameraStateRef}
              followTarget={followTarget}
              toolArmed={sandboxArmed}
            />
          </>
        ))}
      {closeUp3d && renderBackend === 'gpu' && mapReady && (
        <VoxelGate
          world={world}
          interp={interp}
          cameraStateRef={cameraStateRef}
          dims={dims}
          container={containerRef.current}
          paused={rendererPaused}
        />
      )}
      {drawError && (
        <div
          role="alert"
          data-map-ui
          style={{
            position: 'absolute',
            inset: '35% 15%',
            padding: 24,
            background: '#241f19',
            color: '#fff',
            zIndex: 20,
          }}
        >
          <p>{drawError}</p>
          <button onClick={retryRenderer}>{t('common.renderer.retry')}</button>
        </div>
      )}
      <ActionFxLayer cameraRef={cameraStateRef} viewport={dims} ox={ox} oy={oy} shakeTarget={containerRef} />
      <SkyOverlay />
      {mapReady && !viewFlags.hideUI && (
        <FamineTints world={world} cameraRef={cameraStateRef} viewport={dims} />
      )}
      {mapReady && !viewFlags.hideUI && (
        <WorldMapHud
          world={world}
          cameraRef={cameraStateRef}
          viewport={dims}
          container={containerRef.current}
          toolLabel={sandboxArmed ? sandboxLabel : null}
          toolIcon={sandboxIcon}
          toolId={sandboxId}
          toolRadius={sandboxRadius}
        />
      )}
      {mapReady && !viewFlags.hideUI && (
        <FallenMarkers world={world} cameraRef={cameraStateRef} viewport={dims} />
      )}
      {mapReady && !viewFlags.hideUI && (
        <TerritoryHoverCard
          world={world}
          cameraRef={cameraStateRef}
          viewport={dims}
          container={containerRef.current}
          enabled={!sandboxArmed}
          territoryIndex={territoryIndex}
        />
      )}
      {mapReady && !viewFlags.hideUI && (
        <ThingHoverCard
          world={world}
          cameraRef={cameraStateRef}
          viewport={dims}
          container={containerRef.current}
          enabled={!sandboxArmed}
          territoryIndex={territoryIndex}
        />
      )}
      {mapReady && !viewFlags.hideUI && (
        <MapControls
          commandRef={commandRef}
          cameraRef={cameraStateRef}
          zoomRange={zoomRange}
          onLocate={locateSelected}
        />
      )}
    </div>
  )
}
