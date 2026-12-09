import { afterAll, beforeAll, expect, it, vi } from 'vitest'
let drawPeopleTile: typeof import('./sprites').drawPeopleTile
let getPeopleAtlas: typeof import('./sprites').getPeopleAtlas
let pickHumanSprite: typeof import('./sprites').pickHumanSprite
const canvases: { width: number; height: number; getContext: ReturnType<typeof vi.fn> }[] = []
beforeAll(async () => {
  vi.stubGlobal(
    'Image',
    class {
      src = ''
      complete = true
      naturalWidth = 128
      naturalHeight = 1920
      addEventListener() {}
    },
  )
  vi.stubGlobal('document', {
    createElement: () => {
      const pixels = (w: number, h: number) => ({
        data: new Uint8ClampedArray(w * h * 4),
        width: w,
        height: h,
      })
      const ctx = {
        drawImage: vi.fn(),
        translate: vi.fn(),
        scale: vi.fn(),
        getImageData: (_x: number, _y: number, w: number, h: number) => pixels(w, h),
        createImageData: (w: number, h: number) => pixels(w, h),
        putImageData: vi.fn(),
      }
      const canvas = { width: 0, height: 0, getContext: vi.fn(() => ctx) }
      canvases.push(canvas)
      return canvas
    },
  })
  ;({ drawPeopleTile, getPeopleAtlas, pickHumanSprite } = await import('./sprites'))
})

it('paints the people atlas once and hands the same canvas to every caller', () => {
  const atlas = getPeopleAtlas()
  expect(atlas).not.toBeNull()
  expect(atlas?.width).toBe(2048)
  expect(atlas?.height).toBe(1920)
  expect(getPeopleAtlas()).toBe(atlas)
  const ctx = { drawImage: vi.fn(), imageSmoothingEnabled: false }
  expect(drawPeopleTile(ctx as unknown as CanvasRenderingContext2D, [0, 0], 1, 2, 24, false, atlas)).toBe(
    true,
  )
  expect(ctx.drawImage.mock.calls[0][0]).toBe(atlas)
  expect(drawPeopleTile(ctx as unknown as CanvasRenderingContext2D, [0, 0], 1, 2, 24, false, null)).toBe(
    false,
  )
})
it('picks a bank of columns by era and a frame inside it', () => {
  const [hides] = pickHumanSprite('male', 'adult', 0)
  expect(pickHumanSprite('male', 'adult', 5)[0]).toBe(hides + 1)
  const [suits] = pickHumanSprite('male', 'adult', 0, 0, 'space')
  expect(suits).not.toBe(hides)
  expect(suits % 8).toBe(0)
  expect(pickHumanSprite('female', 'adult', 2, 0, 'space')[0]).toBe(suits + 2)
})
afterAll(() => vi.unstubAllGlobals())
it('draws mirrored atlas cells at unchanged world bounds and reuses the mirrored atlas', () => {
  const ctx = { drawImage: vi.fn(), imageSmoothingEnabled: true }
  drawPeopleTile(ctx as unknown as CanvasRenderingContext2D, [1, 2], 10, 20, 24, true)
  expect(ctx.drawImage.mock.calls[0].slice(1)).toEqual([1984, 64, 32, 32, 10, 20, 24, 24])
  expect(ctx.imageSmoothingEnabled).toBe(true)
  const count = canvases.length
  drawPeopleTile(ctx as unknown as CanvasRenderingContext2D, [2, 2], 12, 20, 24, true)
  expect(canvases).toHaveLength(count)
  expect(ctx.drawImage.mock.calls[1].slice(1)).toEqual([1952, 64, 32, 32, 12, 20, 24, 24])
  drawPeopleTile(ctx as unknown as CanvasRenderingContext2D, [1, 2], 10, 20, 24)
  expect(ctx.drawImage.mock.calls[2].slice(1)).toEqual([32, 64, 32, 32, 10, 20, 24, 24])
})
