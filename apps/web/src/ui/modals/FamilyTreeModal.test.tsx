// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { loadLocale, t } from '../../i18n'
import { FamilyTreeModal } from './FamilyTreeModal'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(async () => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  await loadLocale('en')
})

describe('FamilyTreeModal zoom buttons', () => {
  it('name the zoom buttons in the active language', async () => {
    await loadLocale('de')
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<FamilyTreeModal organisms={[]} currentTick={0} onClose={() => {}} />))
    const names = [...document.querySelectorAll('.tree-zoom-btn')].map((b) => b.getAttribute('aria-label'))
    expect(names).toContain(t('common.zoomIn'))
    expect(names).toContain(t('common.zoomOut'))
    expect(t('common.zoomIn')).toBe('Vergrößern')
  })
})
