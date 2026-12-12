import { hashId } from '../render/building-painters/tribe-palette'

// A mirrored five-by-five device, shared by map banners and the nation's ledger.
export function emblem(identity: string) {
  const seed = hashId(identity)
  const pixels: [number, number][] = []
  for (let y = 0; y < 5; y++)
    for (let x = 0; x < 5; x++) {
      const bit = y * 3 + Math.min(x, 4 - x)
      if ((x === 2 && y === 2) || (seed >>> bit) & 1) pixels.push([x, y])
    }
  return pixels
}
