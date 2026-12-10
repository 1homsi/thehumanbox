// @vitest-environment happy-dom
import { describe, expect, it } from 'vitest'
import { CLOUD_CELL, CLOUD_DOT, cloudRuns, cloudShape, drawCloudShape, drawClouds } from './decorations'

/** The cells a list of runs covers. */
const covered = (runs: readonly (readonly [number, number, number])[]) =>
  runs.flatMap(([r, c, n]) => Array.from({ length: n }, (_, i) => `${r},${c + i}`))

function recorder() {
  const fills: { style: string; rect: [number, number, number, number] }[] = []
  const ctx = {
    fillStyle: '',
    save() {},
    restore() {},
    fillRect(x: number, y: number, w: number, h: number) {
      fills.push({ style: this.fillStyle, rect: [x, y, w, h] })
    },
  }
  return { ctx: ctx as unknown as CanvasRenderingContext2D, fills }
}

describe('cloud shadows in flat pixel art (#883)', () => {
  it('covers an ellipse on both sides of its centre, cells left of the anchor included', () => {
    const cells = covered(cloudRuns([{ x: 0, y: 0, rx: 100, ry: 40 }], 1))
    const cols = cells.map((k) => Number(k.split(',')[1]))
    expect(Math.min(...cols)).toBeLessThan(-8)
    expect(Math.max(...cols)).toBeGreaterThan(8)
    // Runs on a row never overlap, so one translucent tone stays flat.
    expect(new Set(cells).size).toBe(cells.length)
  })

  it('a body and a rim of dots in one tone, the dots outside the body and on the dot grid', () => {
    const { ctx, fills } = recorder()
    drawCloudShape(ctx, 1003, 517, 900, 250, 1, '1,2,3', 10)
    expect(new Set(fills.map((f) => f.style)).size).toBe(1)
    for (const { rect } of fills) for (const v of rect) expect(v % CLOUD_DOT).toBe(0)
    const dots = fills.filter((f) => f.rect[2] === CLOUD_DOT && f.rect[3] === CLOUD_DOT)
    const body = fills.filter((f) => f.rect[2] >= CLOUD_CELL && f.rect[3] >= CLOUD_CELL)
    expect(dots.length).toBeGreaterThan(0)
    expect(body.length).toBeGreaterThan(0)
    const overlaps = (a: number[], b: number[]) =>
      a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
    for (const d of dots) for (const b of body) expect(overlaps(d.rect, b.rect)).toBe(false)
    for (let i = 0; i < body.length; i++)
      for (let k = i + 1; k < body.length; k++) expect(overlaps(body[i].rect, body[k].rect)).toBe(false)
  })

  it('every edge cell carries one dot of the rim, so the edge thins out instead of stopping', () => {
    const puffs = [{ x: 0, y: 0, rx: 120, ry: 50 }]
    const { body, rim } = cloudShape(puffs)
    const cells = new Set(covered(cloudRuns(puffs, 1)))
    const bodyCells = new Set(
      body.flatMap(([x, y, w, h]) =>
        Array.from({ length: (w / CLOUD_CELL) * (h / CLOUD_CELL) }, (_, i) => {
          const c = x / CLOUD_CELL + (i % (w / CLOUD_CELL))
          const r = y / CLOUD_CELL + Math.floor(i / (w / CLOUD_CELL))
          return `${r},${c}`
        }),
      ),
    )
    const rimCells = rim.map(([x, y]) => `${Math.floor(y / CLOUD_CELL)},${Math.floor(x / CLOUD_CELL)}`)
    expect(new Set(rimCells).size).toBe(rimCells.length)
    expect(rimCells.length + bodyCells.size).toBe(cells.size)
    for (const k of [...rimCells, ...bodyCells]) expect(cells.has(k)).toBe(true)
  })

  it('far out it is the plain silhouette on the cell grid', () => {
    const { ctx, fills } = recorder()
    drawCloudShape(ctx, 1003, 517, 900, 250, 1, '1,2,3', 10, null, false)
    expect(fills.length).toBeGreaterThan(0)
    for (const { rect } of fills) for (const v of rect) expect(v % CLOUD_CELL).toBe(0)
  })

  it('draws only what reaches the view', () => {
    const all = recorder()
    drawCloudShape(all.ctx, 1003, 517, 900, 250, 1, '1,2,3', 10)
    const part = recorder()
    const view = { x0: 1003, y0: 400, x1: 1400, y1: 700 }
    drawCloudShape(part.ctx, 1003, 517, 900, 250, 1, '1,2,3', 10, view)
    expect(part.fills.length).toBeGreaterThan(0)
    expect(part.fills.length).toBeLessThan(all.fills.length)
    for (const {
      rect: [x, y, w, h],
    } of part.fills) {
      expect(x + w).toBeGreaterThan(view.x0)
      expect(x).toBeLessThan(view.x1)
      expect(y + h).toBeGreaterThan(view.y0)
      expect(y).toBeLessThan(view.y1)
    }
    const none = recorder()
    drawCloudShape(none.ctx, 1003, 517, 900, 250, 1, '1,2,3', 10, { x0: 5000, y0: 5000, x1: 6000, y1: 6000 })
    expect(none.fills).toHaveLength(0)
  })

  it('no clouds in clear weather', () => {
    const { ctx, fills } = recorder()
    drawClouds(ctx, 4000, 2000, { kind: 'clear', intensity: 0 } as never, 0)
    expect(fills).toHaveLength(0)
  })
})
