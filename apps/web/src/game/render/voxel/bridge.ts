import type { SpriteLayer } from 'xipjs'
import type { TileLayerData } from 'xipjs'
import type { AnchorTrack } from './anchors'
import { useUIStore } from '../../../state/store'
import { TILE } from '../../model/palette'

/** Zooms: models start loading, the crossfade begins and ends, the world has fully risen. */
export const Z_LOAD = 2.2
export const Z_FADE0 = 2.9
export const Z_FADE1 = 3.25
export const Z_FULL = 5.2

/** The square of map around the camera that exists in 3D, in tiles, moved in whole steps. */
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
): void {
  layers.set(name, { layer, epoch, anchors })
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
  off: false,
  /** Screen point of a map point `up` voxels above the ground, while the 3D view is in charge. */
  project: null as ((x: number, y: number, up: number) => { x: number; y: number }) | null,
  /** What the 3D picture itself shows under a point of the map container; `reach` widens it for fingers. */
  probe: null as ((sx: number, sy: number, reach?: number) => VoxelHit | null) | null,
  /** The ground under a point (things standing on it are looked through). */
  pick: null as ((sx: number, sy: number) => { x: number; y: number } | null) | null,
}

export function voxelRegion(cam: { x: number; y: number }, width: number, height: number) {
  const cx = Math.round(cam.x / TILE / STEP) * STEP
  const cy = Math.round((cam.y / TILE - 8) / STEP) * STEP
  const c0 = Math.max(0, Math.min(Math.max(0, width - REGION_W), cx - REGION_W / 2))
  const r0 = Math.max(0, Math.min(Math.max(0, height - REGION_H), cy - REGION_H / 2))
  return { c0, r0, c1: Math.min(width, c0 + REGION_W), r1: Math.min(height, r0 + REGION_H) }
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
export const voxelOn = () => useUIStore.getState().closeUp3d && !voxelState.off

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

/** The xipjs renderer keeps its layers and camera going but draws nothing while the 3D view covers it. */
export function restWhenCovered(engine: { activeRenderSystem?: unknown }): void {
  const rs = engine.activeRenderSystem as
    { update?: (...a: unknown[]) => unknown; __rests?: boolean } | undefined
  if (!rs?.update || rs.__rests) return
  const draw = rs.update.bind(rs)
  rs.__rests = true
  rs.update = (...a) => (voxelState.covers ? undefined : draw(...a))
}
