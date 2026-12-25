import { LOOK_COUNT, lookOfName, lookStep } from '../../../model/era-branches.ts'
import {
  HUMAN_APPEARANCES,
  HUMAN_ATLAS_CELL as CELL,
  HUMAN_ATLAS_FRAMES as FRAMES,
  HUMAN_ATLAS_HEIGHT,
  HUMAN_ATLAS_SLOTS as SLOTS,
  HUMAN_ATLAS_WIDTH,
  HUMAN_SEX_ORDER,
  HUMAN_SLOT_COLS as SLOT_COLS,
  HUMAN_STAGE_ORDER,
} from '../../character-visuals.ts'
import { figureCell } from './figure.ts'

const BANK_WIDTH = SLOT_COLS * CELL
const slotEra = new Int16Array(SLOTS).fill(-1)
const slotPass = new Int32Array(SLOTS)
const eraSlot = new Int8Array(LOOK_COUNT).fill(-1)
const listeners = new Set<() => void>()
const shades = new Map<string, [number, number, number]>()
let pass = 1
let canvas: HTMLCanvasElement | null = null

function rgb(color: string): [number, number, number] {
  let c = shades.get(color)
  if (!c) {
    c = [parseInt(color.slice(1, 3), 16), parseInt(color.slice(3, 5), 16), parseInt(color.slice(5, 7), 16)]
    shades.set(color, c)
  }
  return c
}

export function eraBankPixels(era: number): Uint8ClampedArray {
  const data = new Uint8ClampedArray(BANK_WIDTH * HUMAN_ATLAS_HEIGHT * 4)
  let row = 0
  for (const sex of HUMAN_SEX_ORDER)
    for (const stage of HUMAN_STAGE_ORDER)
      for (let appearance = 0; appearance < HUMAN_APPEARANCES; appearance++) {
        for (let facing = 0; facing < 2; facing++)
          for (let frame = 0; frame < FRAMES; frame++) {
            const left = (facing * FRAMES + frame) * CELL
            for (const [key, color] of figureCell(sex, stage, appearance, era, facing, frame)) {
              const x = left + (key % CELL)
              const y = row * CELL + Math.floor(key / CELL)
              const o = (y * BANK_WIDTH + x) * 4
              const c = rgb(color)
              data[o] = c[0]
              data[o + 1] = c[1]
              data[o + 2] = c[2]
              data[o + 3] = 255
            }
          }
        row++
      }
  return data
}

function paintSlot(target: HTMLCanvasElement, slot: number) {
  const ctx = target.getContext('2d')
  if (!ctx) return
  const image = ctx.createImageData?.(BANK_WIDTH, HUMAN_ATLAS_HEIGHT)
  if (!image?.data) return
  image.data.set(eraBankPixels(slotEra[slot]))
  ctx.putImageData(image, slot * BANK_WIDTH, 0)
}

export function beginPeoplePass() {
  pass++
}

export function peopleEraSlot(era: number): number {
  const known = eraSlot[era]
  if (known >= 0) {
    slotPass[known] = pass
    return known
  }
  let slot = slotEra.indexOf(-1)
  if (slot < 0)
    for (let s = 0; s < SLOTS; s++)
      if (slotPass[s] < pass - 1 && (slot < 0 || slotPass[s] < slotPass[slot])) slot = s
  if (slot < 0) {
    let nearest = 0
    for (let s = 1; s < SLOTS; s++)
      if (
        Math.abs(lookStep(slotEra[s]) - lookStep(era)) < Math.abs(lookStep(slotEra[nearest]) - lookStep(era))
      )
        nearest = s
    return nearest
  }
  if (slotEra[slot] >= 0) eraSlot[slotEra[slot]] = -1
  slotEra[slot] = era
  eraSlot[era] = slot
  slotPass[slot] = pass
  if (canvas) paintSlot(canvas, slot)
  for (const fn of listeners) fn()
  return slot
}

/** The look (era) painted in an atlas column. */
export const eraOfColumn = (column: number): number => slotEra[Math.floor(column / SLOT_COLS)]

export function humanAtlasColumn(era: string | number | undefined, flipped = false): number {
  const index = typeof era === 'number' ? era : lookOfName(era)
  return peopleEraSlot(index) * SLOT_COLS + (flipped ? FRAMES : 0)
}

export function onPeopleAtlasChange(fn: () => void): () => void {
  listeners.add(fn)
  return () => listeners.delete(fn)
}

export function peopleAtlasCanvas(): HTMLCanvasElement | null {
  if (canvas) return canvas
  if (typeof document === 'undefined') return null
  const made = document.createElement('canvas')
  made.width = HUMAN_ATLAS_WIDTH
  made.height = HUMAN_ATLAS_HEIGHT
  if (!made.getContext('2d')) return null
  canvas = made
  for (let s = 0; s < SLOTS; s++) if (slotEra[s] >= 0) paintSlot(made, s)
  return canvas
}

export function resetPeopleAtlas() {
  slotEra.fill(-1)
  slotPass.fill(0)
  eraSlot.fill(-1)
  pass = 1
  canvas = null
}
