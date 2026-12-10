import type { SpriteLayer } from 'xipjs'
import { TILE } from '../../../model/palette'
import { BIOME_ID } from '../../../model/terrain-ids'
import { MASS_CELL, drawMassTile, massTileKey, mountainHeights } from '../../mountains'
import { CELL_GUTTER, type CellAtlas, type CellRef } from '../atlas/cell-atlas'
import { WHITE, writeSprite, type CfFrame } from '../frame'

/** A mountain tile is 8x8 with the strip of cast shadow it throws right of it and below it. */
export const MOUNTAIN_CLASSES: ReadonlyArray<readonly [number, number]> = [[MASS_CELL + 2, MASS_CELL + 2]]

const KEY_REACH = 2

/** The sculpted mountain mass: one sprite per rock or snow tile of a range. */
export class MountainsDriver {
  stats = { sprites: 0, rebuilds: 0, rebuildMs: 0, skips: 0, rekeyed: 0 }
  private readonly layer: SpriteLayer
  private readonly atlas: CellAtlas
  private cells: CellRef[] = []
  private pos: number[] = []
  private heights: Uint8Array | null = null
  private volcanic = new Uint8Array(0)
  private spareVolcanic = new Uint8Array(0)
  private stale = new Uint8Array(0)
  private high: number[] = []
  private cellAt: (CellRef | undefined)[] = []
  private builtWidth = 0
  private builtEpoch = -1
  private complete = false

  constructor(layer: SpriteLayer, atlas: CellAtlas) {
    this.layer = layer
    this.atlas = atlas
  }

  rebuild(f: CfFrame): void {
    const t0 = performance.now()
    const { tiles, width, height } = f.world.grid
    const biomes = f.biomes
    const size = width * height
    const h = mountainHeights(tiles, width, height)
    const before = this.heights
    const reuse =
      before !== null &&
      before.length === size &&
      this.builtWidth === width &&
      this.builtEpoch === this.atlas.epoch &&
      this.complete
    if (this.spareVolcanic.length !== size) this.spareVolcanic = new Uint8Array(size)
    const volcanic = this.spareVolcanic
    const was = this.volcanic
    if (this.stale.length !== size) this.stale = new Uint8Array(size)
    const stale = this.stale
    stale.fill(0)
    const high = this.high
    high.length = 0
    let changed = false
    for (let y = 0; y < height; y++) {
      const row = biomes?.[y]
      for (let x = 0; x < width; x++) {
        const i = y * width + x
        const here = h[i]
        const v = here !== 0 && row?.[x] === BIOME_ID.VOLCANIC ? 1 : 0
        volcanic[i] = v
        if (here !== 0) high.push(i)
        if (!reuse || (here === before[i] && v === was[i])) continue
        changed = true
        const y0 = Math.max(0, y - KEY_REACH)
        const y1 = Math.min(height - 1, y + KEY_REACH)
        const x0 = Math.max(0, x - KEY_REACH)
        const x1 = Math.min(width - 1, x + KEY_REACH)
        for (let sy = y0; sy <= y1; sy++) stale.fill(1, sy * width + x0, sy * width + x1 + 1)
      }
    }
    this.heights = h
    this.spareVolcanic = was
    this.volcanic = volcanic
    this.builtWidth = width
    if (reuse && !changed) {
      this.stats.skips++
      this.stats.rebuildMs += performance.now() - t0
      return
    }
    if (this.cellAt.length !== size) this.cellAt = new Array<CellRef | undefined>(size)
    const cellAt = this.cellAt
    let fresh = !reuse
    let complete = true
    let rekeyed = 0
    for (let pass = 0; pass < 2; pass++) {
      const epoch = this.atlas.epoch
      complete = true
      rekeyed = 0
      this.cells.length = 0
      this.pos.length = 0
      for (let k = 0; k < high.length; k++) {
        const i = high[k]
        const x = i % width
        const y = (i - x) / width
        let cell = fresh || stale[i] === 1 ? undefined : cellAt[i]
        if (!cell) {
          rekeyed++
          const isVolcanic = volcanic[i] === 1
          const key = massTileKey(h, width, height, x, y, isVolcanic)
          cell =
            this.atlas.get(key) ??
            this.atlas.bake(key, MASS_CELL, MASS_CELL, (ctx) =>
              drawMassTile(ctx, h, width, height, x, y, isVolcanic, 0, 0),
            ) ??
            undefined
        }
        cellAt[i] = cell
        if (!cell) {
          complete = false
          continue
        }
        this.cells.push(cell)
        this.pos.push(x, y)
      }
      if (epoch === this.atlas.epoch) break
      fresh = true
    }
    const n = this.cells.length
    const layer = this.layer
    layer.resize(n)
    for (let i = 0; i < n; i++) {
      const cell = this.cells[i]
      writeSprite(
        layer,
        i,
        this.pos[i * 2] * TILE - CELL_GUTTER + cell.cw / 2,
        this.pos[i * 2 + 1] * TILE - CELL_GUTTER + cell.ch / 2,
        cell.cw,
        cell.ch,
        cell.atlas,
        cell.frame,
        WHITE,
        0,
        0,
        i,
      )
    }
    layer.touch()
    this.complete = complete
    this.builtEpoch = this.atlas.epoch
    this.stats.sprites = n
    this.stats.rekeyed = rekeyed
    this.stats.rebuilds++
    this.stats.rebuildMs += performance.now() - t0
  }
}
