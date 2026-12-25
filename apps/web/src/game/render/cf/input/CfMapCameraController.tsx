import { voxelDelta, voxelState } from '../../voxel/bridge'
import { emitMapCue } from '../../../audio/map-events'
import { useEffect, useRef, type MutableRefObject } from 'react'
import { Entity, Script, useCamera, useCameraPanZoom, useGame } from 'xipjs'
import { useUIStore } from '../../../../state/store'
import {
  clampMapCamera,
  doubleClickZoomTarget,
  DOUBLE_CLICK_ZOOM_MS,
  buttonZoomTarget,
  initialMapCamera,
  isMapControl,
  maxMapZoom,
  minMapZoom,
  openingMapCamera,
  zoomMapAt,
  zoomTweenAt,
  type MapCamera,
  type MapCommand,
} from '../../camera-controls'
import { prefersReducedMotion } from '../../../../shared/motion'
import { wakeRenderLoops } from '../render-loop'
import { drawnPersonAt } from '../picking'
import { KEY_ZOOM_STEP, WHEEL_SPEED, commandCamera, keyboardPanDelta, panKey } from './camera-rig'
import { keyName, releasedKeyName } from '../../../model/shortcuts'
import { usePlacementDrag, type PlacementTap } from './placement-drag'
import { flushSavedCamera, readSavedCamera, saveCamera } from '../../../model/saved-camera'
import { useWorldReplaced } from '../../../../state/world-replaced'

interface Props {
  worldW: number
  worldH: number
  containerW: number
  containerH: number
  containerEl: HTMLDivElement | null
  /** The camera the rest of the map reads (HUD, sprite window, hit tests). Kept in step with Camera2D. */
  cameraStateRef: MutableRefObject<MapCamera>
  commandRef: MutableRefObject<MapCommand | null>
  /** The person the camera follows, if any. */
  followOrgId: string | null
  /** Where the simulation has them (tile middle, world pixels): the fallback until the people layer draws them. */
  followTarget: { x: number; y: number } | null
  /** A press released without dragging: map point and container point. Primary button only. */
  onTap?: (tap: { worldX: number; worldY: number; screenX: number; screenY: number }) => void
  /** A god tool is armed: a double-click paints twice rather than zooming. */
  toolArmed?: boolean
  /** The armed tool places one thing per point, so a mouse drag lays a line of them rather than panning. */
  placeAlongDrag?: boolean
  /** Tiles between two placements in a drag: the brush's reach. */
  placeSpacing?: number
  /** A placement from a drag (the press and each step along it). */
  onPlace?: (tap: PlacementTap) => void
}

interface CameraLike {
  x: number
  y: number
  zoom: number
}

/**
 * The map camera on xipjs: `useCameraPanZoom` does the pointer work (mouse
 * and touch pan, wheel and pinch zoom around the cursor or fingers, tap
 * detection) and the Camera2D entity is the one camera. This component adds
 * what the engine does not have: keeping the camera inside the world, the
 * "fit", "focus" and "follow" requests, keyboard panning, and stopping a
 * follow when the player takes the camera.
 *
 * Every frame a script (which runs before the renderer) takes the camera as
 * the engine left it, clamps it with the same `clampMapCamera` the 2D
 * fallback uses, writes it back, and copies it to `cameraStateRef`.
 */
export function CfMapCameraController({
  worldW,
  worldH,
  containerW,
  containerH,
  containerEl,
  cameraStateRef,
  commandRef,
  followOrgId,
  followTarget,
  onTap,
  toolArmed = false,
  placeAlongDrag = false,
  placeSpacing = 1,
  onPlace,
}: Props) {
  const engine = useGame()
  const camera = useCamera()
  const world = { w: worldW, h: worldH }
  const viewport = { w: containerW, h: containerH }
  const minZoom = minMapZoom(world, viewport)
  // While a placing tool is armed, the primary mouse button places (see usePlacementDrag) instead of panning.
  const placing = toolArmed && placeAlongDrag

  const tapRef = useRef(onTap)
  tapRef.current = onTap
  useCameraPanZoom({
    minZoom,
    maxZoom: maxMapZoom(),
    wheelSpeed: WHEEL_SPEED,
    // The map has never glided after a drag.
    inertia: false,
    dragThreshold: 6,
    buttons: placing ? [1] : [0, 1],
    onTap: (e) => {
      if (e.button === 0) tapRef.current?.(e)
    },
  })
  usePlacementDrag({
    enabled: placing && !!onPlace,
    containerEl,
    cameraStateRef,
    containerW,
    containerH,
    spacingTiles: placeSpacing,
    onPlace: (tap) => onPlace?.(tap),
  })

  // The camera as this controller last left it. Anything else seen on the
  // Camera2D component was written by the engine's input: the player took it.
  const last = useRef<CameraLike | null>(null)
  const initialized = useRef(false)
  const previousFollow = useRef(false)
  const keys = useRef(new Set<string>())
  const lastFrameAt = useRef(0)
  const toolArmedRef = useRef(toolArmed)
  toolArmedRef.current = toolArmed
  // A double-click zoom in progress: the camera it started from, the zoom it is going to, and the container
  // point it closes in on (which stays over the same spot of the world all the way).
  const tween = useRef<{
    from: MapCamera
    to: number
    point: { x: number; y: number }
    start: number
  } | null>(null)

  const stopFollow = () => {
    const ui = useUIStore.getState()
    if (ui.followOrgId) ui.followOrg(null)
  }
  /** Put the camera there (clamped), without waking the loop: for use inside a frame. */
  const commit = (next: MapCamera) => {
    const bounded = clampMapCamera(next, world, viewport)
    camera.setZoom(bounded.zoom)
    camera.setPosition(bounded.x, bounded.y)
    last.current = { ...bounded }
    const before = cameraStateRef.current
    cameraStateRef.current = bounded
    // The render loops sleep while the world is still: a moved camera wakes them.
    if (before.x !== bounded.x || before.y !== bounded.y || before.zoom !== bounded.zoom) {
      wakeRenderLoops()
      // The next visit (or the map coming back out of a home) opens where the player left it.
      saveCamera(bounded, world)
    }
  }
  /** Same, from an event: the sleeping loop is woken to draw it. */
  const apply = (next: MapCamera) => {
    commit(next)
    engine.loop.markDirty()
  }
  const zoomBy = (factor: number, point = { x: containerW / 2, y: containerH / 2 }) => {
    // Keyboard zoom takes over from a double-click zoom still settling.
    tween.current = null
    const current = cameraStateRef.current
    const next = Math.max(minZoom, Math.min(maxMapZoom(), current.zoom * factor))
    apply(zoomMapAt(current, next, point, viewport))
  }
  const applyRef = useRef(apply)
  applyRef.current = apply
  const commitRef = useRef(commit)
  commitRef.current = commit
  const zoomRef = useRef(zoomBy)
  zoomRef.current = zoomBy
  const stopFollowRef = useRef(stopFollow)
  stopFollowRef.current = stopFollow

  // A follow starts (or moves to another person): centre on them, zoomed in unless we were already following.
  // Not on every simulation frame: `frame` keeps the camera on the person as they are drawn between those.
  const followTargetRef = useRef(followTarget)
  followTargetRef.current = followTarget
  const following = followTarget !== null
  useEffect(() => {
    const target = followTargetRef.current
    if (initialized.current && target)
      applyRef.current({ ...target, zoom: previousFollow.current ? cameraStateRef.current.zoom : 3.5 })
    previousFollow.current = following
  }, [followOrgId, following, cameraStateRef])

  // A camera still waiting to be written down is written before the page goes or the map unmounts.
  useEffect(() => {
    window.addEventListener('pagehide', flushSavedCamera)
    return () => {
      window.removeEventListener('pagehide', flushSavedCamera)
      flushSavedCamera()
    }
  }, [])

  // Re-run the opening logic against the replacement world's seed.
  useEffect(
    () =>
      useWorldReplaced.subscribe((state, previous) => {
        if (state.generation === previous.generation) return
        commandRef.current = null
        initialized.current = false
        engine.loop.markDirty()
      }),
    [commandRef, engine],
  )

  // A new viewport or world: draw once so the camera is clamped to it (the loop sleeps until woken).
  useEffect(() => {
    engine.loop.markDirty()
  }, [engine, containerW, containerH, worldW, worldH])

  // Requests ("fit", "focus") are dropped into `commandRef` by whoever asks.
  // The own camera polls it in its animation frame; the engine loop sleeps
  // between inputs, so make writing a request wake it.
  useEffect(() => {
    let pending = commandRef.current
    Object.defineProperty(commandRef, 'current', {
      configurable: true,
      get: () => pending,
      set: (value: MapCommand | null) => {
        pending = value
        if (value) engine.loop.markDirty()
      },
    })
    if (pending) engine.loop.markDirty()
    return () => {
      Object.defineProperty(commandRef, 'current', {
        configurable: true,
        writable: true,
        enumerable: true,
        value: pending,
      })
    }
  }, [commandRef, engine])

  useEffect(() => {
    if (!containerEl) return
    const pressed = keys.current
    const inMap = () => containerEl.contains(document.activeElement)
    const onKey = (e: KeyboardEvent) => {
      if (isMapControl(e.target) || e.ctrlKey || e.metaKey || e.altKey || !inMap()) return
      const key = keyName(e)
      if (key === null) return
      if (panKey(key)) {
        e.preventDefault()
        stopFollowRef.current()
        tween.current = null
        pressed.add(key)
        lastFrameAt.current = performance.now()
        engine.loop.markDirty()
      } else if (key === '+' || key === '=') {
        e.preventDefault()
        zoomRef.current(KEY_ZOOM_STEP)
      } else if (key === '-') {
        e.preventDefault()
        zoomRef.current(1 / KEY_ZOOM_STEP)
      } else if (key === '0') {
        e.preventDefault()
        commandRef.current = { kind: 'fit' }
        engine.loop.markDirty()
      }
    }
    const keyUp = (e: KeyboardEvent) => {
      const key = releasedKeyName(e)
      if (key !== null) pressed.delete(key)
    }
    // Double-click zooms in on the spot (Shift: out): the zoom a laptop trackpad can always make.
    const onDoubleClick = (e: MouseEvent) => {
      if (isMapControl(e.target) || toolArmedRef.current || e.button !== 0) return
      e.preventDefault()
      const from = cameraStateRef.current
      const to = doubleClickZoomTarget(
        from.zoom,
        e.shiftKey,
        minMapZoom({ w: worldW, h: worldH }, { w: containerW, h: containerH }),
        maxMapZoom(),
      )
      // The player took the camera even when it is already at the limit: the follow ends either way.
      stopFollowRef.current()
      if (to === from.zoom) return
      const rect = containerEl.getBoundingClientRect()
      tween.current = {
        from: { ...from },
        to,
        point: { x: e.clientX - rect.left, y: e.clientY - rect.top },
        start: performance.now(),
      }
      engine.loop.markDirty()
    }
    const reset = () => pressed.clear()
    const hidden = () => {
      if (document.hidden) pressed.clear()
    }
    window.addEventListener('keydown', onKey)
    window.addEventListener('keyup', keyUp)
    window.addEventListener('blur', reset)
    document.addEventListener('visibilitychange', hidden)
    containerEl.addEventListener('dblclick', onDoubleClick)
    return () => {
      pressed.clear()
      containerEl.removeEventListener('dblclick', onDoubleClick)
      window.removeEventListener('keydown', onKey)
      window.removeEventListener('keyup', keyUp)
      window.removeEventListener('blur', reset)
      document.removeEventListener('visibilitychange', hidden)
    }
  }, [containerEl, commandRef, engine, cameraStateRef, worldW, worldH, containerW, containerH])

  // Runs every engine frame, before the renderer draws.
  const frame = () => {
    if (!initialized.current) {
      // Where the player left the camera on this world; on a new world, the first look if one is waiting;
      // else the whole world.
      const opening = openingMapCamera(world, viewport, readSavedCamera(world), commandRef.current)
      if (!opening) return
      initialized.current = true
      if (opening.usedRequest) commandRef.current = null
      commitRef.current(opening.camera)
      if (commandRef.current) engine.loop.markDirty()
      return
    }
    if (!initialMapCamera(world, viewport)) return
    const live = camera.getPosition()
    const liveZoom = camera.getZoom()
    const seen = last.current
    // The player moved the camera (drag, wheel, keys): the follow ends, and the store says so a render later, so
    // this frame must not snap back to the person.
    const moved = !!seen && (live.x !== seen.x || live.y !== seen.y || liveZoom !== seen.zoom)
    if (moved) {
      stopFollowRef.current()
      // A drag or the wheel takes over from a double-click zoom still settling.
      tween.current = null
    }

    let next: MapCamera = { x: live.x, y: live.y, zoom: liveZoom }
    // Following: where the people layer draws the person now. The simulation moves them once per frame, the
    // layer glides them between frames; the camera follows the glide.
    if (followOrgId && followTarget && !moved && keys.current.size === 0) {
      const at = drawnPersonAt(followOrgId) ?? followTarget
      next = { ...next, x: at.x, y: at.y }
    }
    // Close up the ground is turned and tilted: a drag must still carry the spot under the cursor.
    if (moved && seen && voxelState.pop > 0) {
      const d = voxelDelta(live.x - seen.x, live.y - seen.y)
      next = { ...next, x: seen.x + d.x, y: seen.y + d.y }
    }
    const command = commandRef.current
    if (command) {
      commandRef.current = null
      stopFollowRef.current()
      if (command.kind === 'zoom' && command.smooth) {
        // A zoom button eases about the centre (see buttonZoomTarget).
        const settling = tween.current
        const to = buttonZoomTarget(
          next.zoom,
          settling ? settling.to : null,
          command.factor,
          minZoom,
          maxMapZoom(),
        )
        if (prefersReducedMotion()) {
          // No easing for players who asked for less motion: the new zoom at once.
          tween.current = null
          next = zoomMapAt(next, to, { x: containerW / 2, y: containerH / 2 }, viewport)
        } else if (to !== next.zoom && settling?.to !== to) {
          // A new ease, unless one is already heading to this zoom (as at a limit): that one carries on.
          tween.current = {
            from: { ...next },
            to,
            point: { x: containerW / 2, y: containerH / 2 },
            start: performance.now(),
          }
        }
      } else {
        // A fit or focus request takes over from a double-click zoom still settling.
        tween.current = null
        const target = commandCamera(command, next, world, viewport)
        if (target) next = target
      }
    }
    const now = performance.now()
    const zooming = tween.current
    if (zooming) {
      const elapsed = now - zooming.start
      next = zoomMapAt(
        zooming.from,
        zoomTweenAt(zooming.from.zoom, zooming.to, elapsed),
        zooming.point,
        viewport,
      )
      if (elapsed >= DOUBLE_CLICK_ZOOM_MS) tween.current = null
      else engine.loop.markDirty()
    }
    if (keys.current.size && containerEl?.contains(document.activeElement)) {
      // The loop sleeps between inputs and steps a fixed 1/60 s: use real time.
      const dt = Math.min(0.05, (now - lastFrameAt.current) / 1000)
      const flat = keyboardPanDelta(keys.current, dt, next.zoom)
      const delta = voxelDelta(flat.x, flat.y)
      next = { ...next, x: next.x + delta.x, y: next.y + delta.y }
      engine.loop.markDirty()
    }
    lastFrameAt.current = now
    if (seen && next.zoom !== seen.zoom)
      emitMapCue({ gesture: next.zoom > seen.zoom ? 'zoom-in' : 'zoom-out' })
    else if (seen && (moved || keys.current.size) && (next.x !== seen.x || next.y !== seen.y))
      emitMapCue({ gesture: 'pan' })
    commitRef.current(next)
  }
  const frameRef = useRef(frame)
  frameRef.current = frame

  return (
    <Entity>
      <Script update={() => frameRef.current()} />
    </Entity>
  )
}
