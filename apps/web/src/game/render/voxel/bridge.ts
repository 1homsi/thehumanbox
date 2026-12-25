import type { SpriteLayer } from 'xipjs'
import type { TileLayerData } from 'xipjs'
import { create } from 'zustand'
import type { AnchorTrack } from './anchors'
import { wakeEngine } from '../cf/frame-clock'
import { useUIStore } from '../../../state/store'
import { TILE } from '../../model/palette'

/** Zooms: models start loading, the crossfade begins and ends, the world has fully risen. */
export const Z_LOAD = 2.2
export const Z_FADE0 = 2.9
export const Z_FADE1 = 3.25
export const Z_FULL = 5.2

/** The square of map around the camera that exists in 3D, in tiles, moved in whole steps; more on huge screens. */
export const REGION_W = 160
export const REGION_H = 128
const STEP = 16

export interface ExposedLayer {
  layer: SpriteLayer
  /** Changes when a cell of the layer's atlas may show something else than before. */
  epoch: () => number
  anchors?: AnchorTrack
}

const layers = new Map<string, ExposedLayer>()
/** Filled by the terrain layer (a React-style ref). */
export const voxelTerrain: { current: TileLayerData | null } = { current: null }

/**
 * The 3D close-up reads the map's own layers instead of drawing the world a second way, so what stands where,
 * and what it looks like, is the same in both views by construction.
 */
export function exposeLayer(
  name: string,
  layer: SpriteLayer,
  epoch: () => number = () => 0,
  anchors?: AnchorTrack,
): () => void {
  const entry = { layer, epoch, anchors }
  layers.set(name, entry)
  // Takes back only its own entry: a newer renderer may have put another in its place.
  return () => {
    if (layers.get(name) === entry) layers.delete(name)
  }
}
export const exposedLayer = (name: string) => layers.get(name)

export interface VoxelHit {
  person: string | null
  /** The flat map's point for what is drawn there: on a roof, the same roof pixel of the sprite. */
  x: number
  y: number
  /** The land under or behind it. */
  groundX: number
  groundY: number
}

/** What rules the 3D view out whatever the setting says: kept in a store so that the page follows it. */
const runtime = create(() => ({
  /** This device cannot keep up, or lost its graphics context. */
  off: false,
  /** The map itself is drawn without the graphics card, so there are no layers to show in 3D. */
  noLayers: false,
}))
export const setVoxelBackend = (gpu: boolean) => runtime.setState({ noLayers: !gpu })

/** What the camera controller, the tap handler and the page read back from the 3D view. */
export const voxelState = {
  /** 0 flat like the map, 1 fully risen. */
  pop: 0,
  yaw: 0,
  /** Player's own turn of the camera (right-drag), in radians. */
  userYaw: 0,
  /** How much the ground is foreshortened on screen (1 on the flat map). */
  squash: 1,
  /** The 3D view hides the flat map completely, so the map need not draw. */
  covers: false,
  /** This device cannot keep up even at the lowest quality: stay on the flat map. */
  get off() {
    return runtime.getState().off
  },
  set off(off: boolean) {
    runtime.setState({ off })
  },
  /** Screen point of a map point `up` voxels above the ground, while the 3D view is in charge. */
  project: null as ((x: number, y: number, up: number) => { x: number; y: number }) | null,
  /** What the 3D picture itself shows under a point of the map container; `reach` widens it for fingers. */
  probe: null as ((sx: number, sy: number, reach?: number) => VoxelHit | null) | null,
  /** The ground under a point (things standing on it are looked through). */
  pick: null as ((sx: number, sy: number) => { x: number; y: number } | null) | null,
}

/** How many tiles the 3D view needs round the camera to fill a screen of this size, in whole steps. */
export function regionSize(view: { w: number; h: number }): { w: number; h: number } {
  const steps = (tiles: number) => Math.ceil(tiles / STEP) * STEP
  return {
    w: Math.min(512, Math.max(REGION_W, steps((view.w / 2560) * REGION_W))),
    // The camera is turned, so a wide screen also reaches further up and down the map.
    h: Math.min(384, Math.max(REGION_H, steps(Math.max(view.h / 1440, view.w / 3840) * REGION_H))),
  }
}

export function voxelRegion(
  cam: { x: number; y: number },
  width: number,
  height: number,
  view: { w: number; h: number },
) {
  const { w, h } = regionSize(view)
  const cx = Math.round(cam.x / TILE / STEP) * STEP
  const cy = Math.round((cam.y / TILE - 8) / STEP) * STEP
  const c0 = Math.max(0, Math.min(Math.max(0, width - w), cx - w / 2))
  const r0 = Math.max(0, Math.min(Math.max(0, height - h), cy - h / 2))
  return { c0, r0, c1: Math.min(width, c0 + w), r1: Math.min(height, r0 + h) }
}

/** A drag or cursor offset measured on the flat map, as the same move over the turned, tilted ground. */
export function voxelDelta(dx: number, dy: number): { x: number; y: number } {
  if (voxelState.pop <= 0) return { x: dx, y: dy }
  const c = Math.cos(voxelState.yaw)
  const s = Math.sin(voxelState.yaw)
  const d = dy / voxelState.squash
  return { x: dx * c + d * s, y: -dx * s + d * c }
}

export const smooth = (a: number, b: number, v: number) => {
  const t = Math.max(0, Math.min(1, (v - a) / (b - a)))
  return t * t * (3 - 2 * t)
}

/** Whether zooming in close leads to the 3D view: the player's setting, unless this device cannot run it. */
export const voxelOn = () => {
  const { off, noLayers } = runtime.getState()
  return useUIStore.getState().closeUp3d && !off && !noLayers
}
export function useVoxelOn(): boolean {
  const wanted = useUIStore((s) => s.closeUp3d)
  const able = runtime((s) => !s.off && !s.noLayers)
  return wanted && able
}

/** The 3D view is what the player sees and touches. */
export const voxelLive = () => voxelState.pop > 0 && voxelState.project !== null

/** Where a map point shows on screen, flat map or 3D. */
export function mapToScreen(
  x: number,
  y: number,
  camera: { x: number; y: number; zoom: number },
  viewport: { w: number; h: number },
): { x: number; y: number } {
  if (voxelLive()) return voxelState.project!(x, y, 0)
  return {
    x: (x - camera.x) * camera.zoom + viewport.w / 2,
    y: (y - camera.y) * camera.zoom + viewport.h / 2,
  }
}

let resting: { loop: { markDirty(): void } } | null = null
/** Hands the picture back to the flat map, which draws again at once: it may have missed camera moves. */
export function uncover(): void {
  if (!voxelState.covers) return
  voxelState.covers = false
  if (resting) wakeEngine(resting)
}

/** The xipjs renderer keeps its layers and camera going but draws nothing while the 3D view covers it. */
export function restWhenCovered(engine: { activeRenderSystem?: unknown; loop: { markDirty(): void } }): void {
  resting = engine
  const rs = engine.activeRenderSystem as
    { update?: (...a: unknown[]) => unknown; __rests?: boolean } | undefined
  if (!rs?.update || rs.__rests) return
  const draw = rs.update.bind(rs)
  rs.__rests = true
  rs.update = (...a) => (voxelState.covers ? undefined : draw(...a))
}
