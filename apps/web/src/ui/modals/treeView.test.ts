import { describe, expect, it } from 'vitest'
import { fitView, openView, TREE_OPEN_MIN_K } from './treeView'

const row = (count: number, y = 0) => Array.from({ length: count }, (_, i) => ({ x: i * 70, y }))

describe('family tree opening view', () => {
  it('fits a small tree whole at no more than full size, centred in the view', () => {
    const pts = [
      { x: 0, y: 0 },
      { x: 70, y: 130 },
    ]
    const v = openView(pts, pts, 800, 600, 22)
    expect(v.k).toBe(1)
    expect(v.x + 35 * v.k).toBeCloseTo(400)
    expect(v.y + 65 * v.k).toBeCloseTo(300)
  })

  it('opens a wide founding row on a phone at a readable scale, centred on it, instead of shrinking it to dots', () => {
    const pts = row(120)
    expect(fitView(pts, 360, 500, 22).k).toBeLessThan(0.05)
    const v = openView(pts, pts, 360, 500, 22)
    expect(v.k).toBe(TREE_OPEN_MIN_K)
    const midX = (119 * 70) / 2
    expect(v.x + midX * v.k).toBeCloseTo(180)
    expect(v.y).toBeCloseTo(250)
  })

  it('fits the living people when the whole tree is too big but they fit', () => {
    const dead = row(120)
    const alive = row(3, 520).map((p) => ({ ...p, x: p.x + 4000 }))
    const v = openView([...dead, ...alive], alive, 360, 500, 22)
    expect(v.k).toBeGreaterThanOrEqual(TREE_OPEN_MIN_K)
    expect(v.x + 4070 * v.k).toBeCloseTo(180)
    expect(v.y + 520 * v.k).toBeCloseTo(250)
  })

  it('centres on the whole tree when nobody is alive', () => {
    const pts = row(120)
    const v = openView(pts, [], 360, 500, 22)
    expect(v.k).toBe(TREE_OPEN_MIN_K)
    expect(v.x + ((119 * 70) / 2) * v.k).toBeCloseTo(180)
  })

  it('keeps every person on screen at the opening view whenever the tree fits at a readable scale', () => {
    const pts = row(6)
    const v = openView(pts, pts, 390, 600, 22)
    for (const p of pts) {
      const sx = v.x + p.x * v.k
      expect(sx).toBeGreaterThanOrEqual(0)
      expect(sx).toBeLessThanOrEqual(390)
    }
  })
})
