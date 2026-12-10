export interface TreePoint {
  x: number
  y: number
}

export interface TreeView {
  x: number
  y: number
  k: number
}

export const TREE_MIN_K = 0.015
export const TREE_OPEN_MIN_K = 0.75
const PAD = 80

function bounds(points: readonly TreePoint[]) {
  let minX = Infinity,
    maxX = -Infinity,
    minY = Infinity,
    maxY = -Infinity
  for (const p of points) {
    if (p.x < minX) minX = p.x
    if (p.x > maxX) maxX = p.x
    if (p.y < minY) minY = p.y
    if (p.y > maxY) maxY = p.y
  }
  return { minX, maxX, minY, maxY }
}

function centreOn(points: readonly TreePoint[], vw: number, vh: number, k: number): TreeView {
  const b = bounds(points)
  const cx = (b.minX + b.maxX) / 2
  const cy = (b.minY + b.maxY) / 2
  return { x: vw / 2 - cx * k, y: vh / 2 - cy * k, k }
}

export function fitView(points: readonly TreePoint[], vw: number, vh: number, nodeR: number): TreeView {
  const b = bounds(points)
  const treeW = b.maxX - b.minX + nodeR * 2 + PAD * 2
  const treeH = b.maxY - b.minY + nodeR * 2 + PAD * 2
  const k = Math.max(Math.min(vw / treeW, vh / treeH, 1), TREE_MIN_K)
  return centreOn(points, vw, vh, k)
}

export function openView(
  all: readonly TreePoint[],
  alive: readonly TreePoint[],
  vw: number,
  vh: number,
  nodeR: number,
): TreeView {
  const whole = fitView(all, vw, vh, nodeR)
  if (whole.k >= TREE_OPEN_MIN_K) return whole
  const target = alive.length ? alive : all
  const living = fitView(target, vw, vh, nodeR)
  if (living.k >= TREE_OPEN_MIN_K) return living
  return centreOn(target, vw, vh, TREE_OPEN_MIN_K)
}
