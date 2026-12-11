import { TILE } from '../model/palette'
export type Camera = { x: number; y: number; zoom: number }

// Local sources use grid coordinates. Pull the stereo field inward at overview zoom.
export function position(camera: Camera, x: number, y: number) {
  const dx = x - camera.x / TILE,
    dy = y - camera.y / TILE
  const detail = Math.min(1, camera.zoom / 1.5)
  return {
    pan: Math.max(-0.85, Math.min(0.85, dx / 10)) * detail,
    volume: detail * Math.max(0, 1 - Math.hypot(dx, dy) / 16),
  }
}
