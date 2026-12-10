export interface BadgeCandidates {
  x: number[]
  y: number[]
  rank: number[]
  pinned: boolean[]
}

export function badgeCandidates(): BadgeCandidates {
  return { x: [], y: [], rank: [], pinned: [] }
}

export function addBadge(b: BadgeCandidates, x: number, y: number, rank: number, pinned: boolean): number {
  b.x.push(x)
  b.y.push(y)
  b.rank.push(rank)
  b.pinned.push(pinned)
  return b.x.length - 1
}

export function thinBadges(b: BadgeCandidates, radius: number): boolean[] {
  const n = b.x.length
  const keep = new Array<boolean>(n).fill(false)
  if (n === 0) return keep
  const order = Array.from({ length: n }, (_, i) => i)
  order.sort((i, k) => Number(b.pinned[k]) - Number(b.pinned[i]) || b.rank[i] - b.rank[k] || i - k)
  const grid = new Map<number, number[]>()
  const key = (cx: number, cy: number) => (cx + 32768) * 65536 + (cy + 32768)
  for (const i of order) {
    const cx = Math.floor(b.x[i] / radius)
    const cy = Math.floor(b.y[i] / radius)
    let near = false
    if (!b.pinned[i]) {
      for (let dy = -1; dy <= 1 && !near; dy++)
        for (let dx = -1; dx <= 1 && !near; dx++) {
          const cell = grid.get(key(cx + dx, cy + dy))
          if (!cell) continue
          for (const k of cell)
            if (Math.abs(b.x[k] - b.x[i]) < radius && Math.abs(b.y[k] - b.y[i]) < radius) {
              near = true
              break
            }
        }
    }
    if (near) continue
    keep[i] = true
    const k = key(cx, cy)
    const cell = grid.get(k)
    if (cell) cell.push(i)
    else grid.set(k, [i])
  }
  return keep
}
