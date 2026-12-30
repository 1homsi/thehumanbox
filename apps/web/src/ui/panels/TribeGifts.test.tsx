// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, expect, it, vi } from 'vitest'
import type { WorldState } from '../../shared/types'
import { t } from '../../i18n'
import { TribeGifts } from './TribeGifts'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  act(() => root?.unmount())
  document.body.replaceChildren()
})

it('offers the three gifts, sends the chosen one and shows what the tribe holds', async () => {
  const world = {
    gifts: {
      offers: [
        { lineage_id: 'a', age: 'stone', options: ['hardy', 'farmers', 'feared'], made: 0, expires: 12_000 },
      ],
      held: { a: ['healers'], b: ['devout'] },
    },
  } as unknown as WorldState
  const onGift = vi.fn(() => Promise.resolve(false))
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<TribeGifts world={world} lineage="a" onGift={onGift} />))
  const gifts = host.querySelectorAll<HTMLButtonElement>('.tribe-gift')
  expect(gifts).toHaveLength(3)
  expect(host.textContent).toContain(t('panels.gift.healers.name'))
  expect(host.textContent).not.toContain(t('panels.gift.devout.name'))
  await act(async () => gifts[1]!.click())
  expect(onGift).toHaveBeenCalledWith('a', 'farmers')
  expect(host.querySelector('[role="alert"]')?.textContent).toBe(t('panels.gift.refused'))
})
