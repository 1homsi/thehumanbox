import { emitMapCue } from '../../audio/map-events'
import { useRef, useState } from 'react'
import type { PrayerInfo, WorldState } from '../../../shared/types'
import { useUIStore, type ViewFlags } from '../../../state/store'
import { useSceneStore } from '../../../state/scene'
import type { TerritoryIndex } from '../../model/territory'
import { voxelLive, voxelState } from '../voxel/bridge'
import { TILE } from '../../model/palette'
import { prayerTimeLeft } from '../../model/prayers'
import { prayerAtPoint } from '../prayer-bubbles'
import { isMapControl } from '../camera-controls'
import { resolveMapClick, type MapClickOutcome } from '../cf/input/map-click'
import { pickBuildingAt, pickPersonAt, setHoveredPerson } from '../cf/picking'
import { wakeRenderLoops } from '../cf/render-loop'

/** Taps, drags and hovers on the map: selection, sandbox tools, prayer bubbles, territory focus. */
export function useMapPointer({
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
}: {
  containerRef: React.RefObject<HTMLDivElement | null>
  cameraStateRef: React.MutableRefObject<{ x: number; y: number; zoom: number }>
  dims: { w: number; h: number }
  world: WorldState
  ox: number
  oy: number
  sandboxArmed?: boolean
  onSandboxApply?: (worldX: number, worldY: number) => void
  onPrayerClick?: (prayer: PrayerInfo) => void
  viewFlags: ViewFlags
  focus: string
  territoryIndex: TerritoryIndex
  setFocus: (focus: string) => void
  onOrgSelect: (id: string | null) => void
}) {
  const [overPrayer, setOverPrayer] = useState(false)
  // Track pointer-down position so we can distinguish a tap (select)
  // from a drag-then-release (pan). Without this every pan ends with
  // an accidental org-select on the tile under the release point -
  // especially painful on touch where finger jitter is large.
  const pointerDownPos = useRef<{ x: number; y: number; moved: boolean; id: number } | null>(null)
  const handlePointerDown = (e: React.PointerEvent<HTMLDivElement>) => {
    if (isMapControl(e.target)) return
    if (!e.isPrimary) {
      if (pointerDownPos.current) pointerDownPos.current.moved = true
      return
    }
    pointerDownPos.current = { x: e.clientX, y: e.clientY, moved: false, id: e.pointerId }
  }
  /** Carry out what a click on the map means. */
  const act = (outcome: MapClickOutcome) => {
    if (outcome.kind !== 'ignore' && outcome.kind !== 'sandbox') {
      emitMapCue({ click: outcome.kind === 'select' && !outcome.orgId ? 'clear' : outcome.kind })
    }
    switch (outcome.kind) {
      case 'ignore':
        return
      case 'sandbox': {
        // The effect plays where the command lands (see action-fx/with-action-fx.ts).
        emitMapCue({ gesture: 'target' })
        onSandboxApply?.(outcome.worldX, outcome.worldY)
        return
      }
      case 'prayer':
        onPrayerClick?.(outcome.prayer)
        return
      case 'territory':
        onOrgSelect(null)
        useUIStore.setState({ panelOpen: false })
        setFocus(outcome.lineageId ? `lineage:${outcome.lineageId}` : 'all')
        return
      case 'enter-home':
        useSceneStore.getState().enter({ kind: 'home', orgId: outcome.orgId })
        return
      case 'select':
        onOrgSelect(outcome.orgId)
    }
  }
  const resolve = (mapX: number, mapY: number, zoom: number, voxelPerson?: string | null) =>
    resolveMapClick({
      mapX,
      mapY,
      zoom,
      world,
      ox,
      oy,
      sandboxArmed: !!sandboxArmed && !!onSandboxApply,
      prayerClicksEnabled: !!onPrayerClick,
      viewFlags,
      focus,
      territoryIndex,
      coarsePointer: typeof window !== 'undefined' && !!window.matchMedia?.('(pointer: coarse)').matches,
      pickPerson: voxelPerson === undefined ? pickPersonAt : () => voxelPerson,
      exact: voxelPerson !== undefined,
      pickBuilding: pickBuildingAt,
    })
  const handleClick = (e: React.MouseEvent<HTMLDivElement>) => {
    if (isMapControl(e.target)) return
    const down = pointerDownPos.current
    pointerDownPos.current = null
    if (down) {
      const dx = e.clientX - down.x
      const dy = e.clientY - down.y
      if (down.moved || dx * dx + dy * dy > 36) return
    }
    const rect = containerRef.current!.getBoundingClientRect()
    const sx = e.clientX - rect.left
    const sy = e.clientY - rect.top
    const { x: camX, y: camY, zoom } = cameraStateRef.current
    act(resolve(camX + (sx - dims.w / 2) / zoom, camY + (sy - dims.h / 2) / zoom, zoom))
  }
  /**
   * A tap reported by the xipjs camera (`useCameraPanZoom` onTap): the map
   * point and the container point it landed on. Same rules as a click.
   */
  const handleTap = (tap: { worldX: number; worldY: number; screenX: number; screenY: number }) => {
    const zoom = cameraStateRef.current.zoom
    if (!voxelLive()) return act(resolve(tap.worldX, tap.worldY, zoom))
    // Up close: what the 3D view shows under the pointer, walls included.
    const armed = !!sandboxArmed && !!onSandboxApply
    if (!armed && onPrayerClick && !viewFlags.hideUI) {
      const prayer = voxelPrayerAt(tap.screenX, tap.screenY, zoom)
      if (prayer) return act({ kind: 'prayer', prayer })
    }
    const fingers = !!window.matchMedia?.('(pointer: coarse)').matches
    const hit = voxelState.probe?.(tap.screenX, tap.screenY, fingers ? 15 : 5)
    if (!hit) return
    if (armed) act(resolve(hit.groundX, hit.groundY, zoom, null))
    else act(resolve(hit.x, hit.y, zoom, hit.person))
  }

  /** A prayer bubble under a point of the 3D view: it floats over its tile, facing the player. */
  const voxelPrayerAt = (sx: number, sy: number, zoom: number): PrayerInfo | null => {
    for (const p of world.prayers ?? []) {
      const x = (p.x - ox) * TILE + TILE / 2
      const y = (p.y - oy) * TILE
      const at = voxelState.project!(x, y, 0)
      const hit = prayerAtPoint(
        [p],
        x + (sx - at.x) / zoom,
        y + (sy - at.y) / zoom,
        { x: ox, y: oy },
        TILE,
        zoom,
        (q) => prayerTimeLeft(q, world.tick),
      )
      if (hit) return hit
    }
    return null
  }

  const lastProbe = useRef(0)
  const overPerson = useRef<string | null>(null)
  const handlePointerMove = (e: React.PointerEvent<HTMLDivElement>) => {
    const down = pointerDownPos.current
    if (down && ((e.clientX - down.x) ** 2 + (e.clientY - down.y) ** 2 > 36 || e.pointerId !== down.id))
      down.moved = true
    // Show a hand over prayer bubbles so they read as buttons.
    let hovering = false
    let person: string | null = null
    if (!down && e.pointerType !== 'touch' && containerRef.current && !isMapControl(e.target)) {
      const rect = containerRef.current.getBoundingClientRect()
      const { x: camX, y: camY, zoom } = cameraStateRef.current
      const mx = camX + (e.clientX - rect.left - dims.w / 2) / zoom
      const my = camY + (e.clientY - rect.top - dims.h / 2) / zoom
      if (voxelLive()) {
        const sx = e.clientX - rect.left
        const sy = e.clientY - rect.top
        if (!sandboxArmed) {
          hovering = !!voxelPrayerAt(sx, sy, zoom)
          // Reading the picture back costs the graphics card a stop: a few times a second is plenty.
          const now = performance.now()
          if (now - lastProbe.current > 90) {
            lastProbe.current = now
            overPerson.current = voxelState.probe?.(sx, sy, 3)?.person ?? null
          }
          person = overPerson.current
        }
      } else if (!sandboxArmed && world.prayers?.length)
        hovering = !!prayerAtPoint(world.prayers, mx, my, { x: ox, y: oy }, TILE, zoom, (p) =>
          prayerTimeLeft(p, world.tick),
        )
      if (!sandboxArmed && !voxelLive()) person = pickPersonAt(mx, my) ?? null
    }
    if (hovering !== overPrayer) setOverPrayer(hovering)
    if (setHoveredPerson(person)) {
      if (person) emitMapCue({ gesture: 'hover' })
      wakeRenderLoops()
    }
  }
  const handlePointerLeave = () => {
    if (setHoveredPerson(null)) wakeRenderLoops()
  }
  const handlePointerCancel = () => {
    if (pointerDownPos.current) pointerDownPos.current.moved = true
    handlePointerLeave()
  }

  return {
    overPrayer,
    handlePointerDown,
    handlePointerMove,
    handlePointerLeave,
    handlePointerCancel,
    handleClick,
    handleTap,
  }
}
