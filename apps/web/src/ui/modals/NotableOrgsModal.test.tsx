// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale, t } from '../../i18n'
import type { OrganismState } from '../../shared/types'
import { NotableOrgsModal } from './NotableOrgsModal'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

const people = [
  { id: 'a', name: 'Ada', alive: true, lineage_id: 'L', age: 9000, joy_ticks: 1200, grief_ticks: 0 },
  { id: 'b', name: 'Bo', alive: true, lineage_id: 'L', age: 9000, joy_ticks: 0, grief_ticks: 250 },
] as unknown as OrganismState[]

function openLens(label: string): string {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<NotableOrgsModal organisms={people} onClose={() => {}} />))
  const lens = [...document.querySelectorAll<HTMLButtonElement>('.notable-lens')].find(
    (button) => button.textContent === label,
  )
  expect(lens).toBeDefined()
  act(() => lens?.click())
  return document.querySelector('.notable-list')?.textContent ?? ''
}

describe('NotableOrgsModal joy and grief', () => {
  it('ranks joy by how long it lasts, in days', () => {
    const list = openLens(t('dialogs.notable.joy'))
    expect(list).toContain('2 days of joy left')
    expect(list).not.toContain('tick')
  })

  it('says grief that ends within the day is less than a day', () => {
    const list = openLens(t('dialogs.notable.grief'))
    expect(list).toContain('less than a day of grief left')
    expect(list).not.toContain('tick')
  })

  it('writes the time left in the player language', async () => {
    await loadLocale('es')
    expect(openLens(t('dialogs.notable.joy'))).toContain('alegría para 2 días')
  })
})
