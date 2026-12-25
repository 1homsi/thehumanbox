import { useEffect, useLayoutEffect, useState } from 'react'
import { useDynamicCanvas } from 'xipjs'
import { getPeopleAtlas, loadAtlas } from '../../../shared/sprites'
import { onPeopleAtlasChange } from '../pixel-art/people/atlas'
import {
  BOAT_SIZE,
  EMOTE_SIZE,
  DECAL_SIZE,
  FAUNA_CELL,
  FAUNA_KINDS,
  FAUNA_SIZE,
  GLYPH_SIZE,
  PIXEL_FAUNA_SIZE,
  bakeBoats,
  bakeDecals,
  bakeEmotes,
  bakeGlyphs,
  bakePixelFauna,
} from './atlas-bake'
import { HUMAN_ATLAS_HEIGHT, HUMAN_ATLAS_WIDTH } from '../character-visuals'
import { FAUNA_RECTS, paintFaunaGrid } from '../fauna-layout'
import { spriteUrl } from '../../../shared/sprite-url'

/** A dynamic canvas drawn once by `bake`; returns its id for a layer atlas's `dynamicSrc`. */
function useBaked(width: number, height: number, bake: (ctx: CanvasRenderingContext2D) => void): string {
  const dyn = useDynamicCanvas(width, height)
  useLayoutEffect(() => {
    bake(dyn.ctx)
    dyn.markDirty()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dyn.canvas])
  return dyn.id
}

export const useDecalAtlas = () => useBaked(DECAL_SIZE.width, DECAL_SIZE.height, bakeDecals)
export const useGlyphAtlas = () => useBaked(GLYPH_SIZE.width, GLYPH_SIZE.height, bakeGlyphs)
export const useEmoteAtlas = () => useBaked(EMOTE_SIZE.width, EMOTE_SIZE.height, bakeEmotes)
export const useBoatAtlas = () => useBaked(BOAT_SIZE.width, BOAT_SIZE.height, bakeBoats)
export const usePixelFaunaAtlas = () =>
  useBaked(PIXEL_FAUNA_SIZE.width, PIXEL_FAUNA_SIZE.height, bakePixelFauna)

/** Re-renders once when an image finishes loading. */
function useImageReady(image: HTMLImageElement): boolean {
  const [ready, setReady] = useState(image.complete && image.naturalWidth > 0)
  useEffect(() => {
    if (ready) return
    const done = () => setReady(true)
    if (image.complete && image.naturalWidth > 0) done()
    else image.addEventListener('load', done, { once: true })
    return () => image.removeEventListener('load', done)
  }, [image, ready])
  return ready
}

let peopleVersion = 0
export const peopleAtlasVersion = () => peopleVersion

export function usePeopleAtlas(): string {
  const dyn = useDynamicCanvas(HUMAN_ATLAS_WIDTH, HUMAN_ATLAS_HEIGHT)
  useLayoutEffect(() => {
    const copy = () => {
      const raster = getPeopleAtlas()
      if (!raster) return
      dyn.ctx.clearRect(0, 0, dyn.canvas.width, dyn.canvas.height)
      dyn.ctx.drawImage(raster, 0, 0)
      peopleVersion++
      dyn.markDirty()
    }
    copy()
    return onPeopleAtlasChange(copy)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dyn.canvas])
  return dyn.id
}

const FAUNA_URL = spriteUrl('sprites/fauna.png')

/** The fauna sheet cut into one 32x32 cell per animal at 1:1 native pixel size. */
export function useFaunaAtlas(): string {
  const sheet = loadAtlas(FAUNA_URL)
  const ready = useImageReady(sheet)
  const dyn = useDynamicCanvas(FAUNA_SIZE.width, FAUNA_SIZE.height)
  useLayoutEffect(() => {
    const ctx = dyn.ctx
    ctx.clearRect(0, 0, FAUNA_SIZE.width, FAUNA_SIZE.height)
    ctx.imageSmoothingEnabled = false
    for (let i = 0; i < FAUNA_KINDS.length; i++) {
      const kind = FAUNA_KINDS[i]
      const [sx, sy, sw, sh] = FAUNA_RECTS[kind]
      const tx = i * FAUNA_CELL + FAUNA_CELL / 2 - Math.round(sw / 2)
      const ty = FAUNA_CELL / 2 - Math.round(sh / 2)
      if (ready) {
        ctx.drawImage(sheet, sx, sy, sw, sh, tx, ty, sw, sh)
      } else {
        paintFaunaGrid(ctx, kind, tx, ty)
      }
    }
    dyn.markDirty()
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [dyn.canvas, ready])
  return dyn.id
}
