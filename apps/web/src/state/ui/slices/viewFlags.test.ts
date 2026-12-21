// @vitest-environment happy-dom
import { beforeEach, expect, it, vi } from 'vitest'

beforeEach(() => {
  const data = new Map<string, string>()
  Object.defineProperty(window, 'localStorage', {
    configurable: true,
    value: {
      getItem: (k: string) => data.get(k) ?? null,
      setItem: (k: string, v: string) => void data.set(k, v),
      removeItem: (k: string) => void data.delete(k),
    },
  })
})

/** A fresh copy of the store, as after a reload. */
async function reload() {
  vi.resetModules()
  return (await import('../index')).useUIStore
}

it('keeps the colour-blind palette and the headline ticker across a reload, on and off', async () => {
  let store = await reload()
  expect(store.getState().viewFlags).toMatchObject({ colorBlind: false, headlineTicker: false })
  store.getState().setViewFlag('colorBlind', true)
  store.getState().setViewFlag('headlineTicker', true)
  store = await reload()
  expect(store.getState().viewFlags).toMatchObject({ colorBlind: true, headlineTicker: true })
  store.getState().setViewFlag('colorBlind', false)
  store = await reload()
  expect(store.getState().viewFlags).toMatchObject({ colorBlind: false, headlineTicker: true })
})

it('does not bring back a mode that hides the interface', async () => {
  const store = await reload()
  store.getState().setViewFlag('photoMode', true)
  store.getState().setViewFlag('randomTour', true)
  store.getState().setViewFlag('colorBlind', true)
  expect((await reload()).getState().viewFlags).toMatchObject({ photoMode: false, randomTour: false })
})
