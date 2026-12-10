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

describe('FamilyTreeModal hint', () => {
  const render = (hoverNone: boolean) => {
    const spy = vi
      .spyOn(window, 'matchMedia')
      .mockImplementation(
        (q: string) => ({ matches: q === '(hover: none)' && hoverNone, media: q }) as MediaQueryList,
      )
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<FamilyTreeModal organisms={[]} currentTick={0} onClose={() => {}} />))
    spy.mockRestore()
    return document.querySelector('.tree-hint')?.textContent ?? ''
  }

  it('tells touch screens to tap a person', () => {
    const text = render(true)
    expect(text).toContain(t('dialogs.tree.hintTouch'))
    expect(text).not.toContain('hover')
  })

  it('keeps the hover wording where there is a mouse', () => {
    expect(render(false)).toContain(t('dialogs.tree.hint'))
  })
})

describe('FamilyTreeModal summary', () => {
  it('counts one generation in the singular', () => {
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<FamilyTreeModal organisms={[]} currentTick={0} onClose={() => {}} />))
    expect(document.body.textContent).toContain('0 alive · 0 ancestors · 1 generation')
    expect(document.body.textContent).not.toContain('1 generations')
  })
})
