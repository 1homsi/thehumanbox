// @vitest-environment happy-dom
import { afterEach, describe, expect, it, vi } from 'vitest'
import { screenBusy } from './screenBusy'

afterEach(() => {
  document.body.innerHTML = ''
  vi.restoreAllMocks()
})

function card(className: string, parent: Element = document.body): HTMLElement {
  const el = document.createElement('div')
  el.className = className
  parent.append(el)
  return el
}

describe('screenBusy', () => {
  it('turns busy the moment a dialog opens and free the moment it closes', () => {
    expect(screenBusy()).toBe(false)
    const dialog = card('thb-modal')
    expect(screenBusy()).toBe(true)
    dialog.remove()
    expect(screenBusy()).toBe(false)
  })

  it('sees a dialog inside a newly added subtree and one removed with its parent', () => {
    const host = document.createElement('section')
    card('welcome-modal', host)
    document.body.append(host)
    expect(screenBusy()).toBe(true)
    host.remove()
    expect(screenBusy()).toBe(false)
  })

  it('follows a class turning an element into the tour or the opening caption and back', () => {
    const el = card('plain')
    expect(screenBusy()).toBe(false)
    el.className = 'thb-shepherd'
    expect(screenBusy()).toBe(true)
    el.className = 'plain'
    expect(screenBusy()).toBe(false)
    el.className = 'opening-caption'
    expect(screenBusy()).toBe(true)
    el.className = 'plain'
    expect(screenBusy()).toBe(false)
  })

  it('does not count the asking card itself, only others', () => {
    card('prayer-hint desktop-toast')
    expect(screenBusy('.prayer-hint')).toBe(false)
    expect(screenBusy()).toBe(true)
    const dialog = card('thb-modal')
    expect(screenBusy('.prayer-hint')).toBe(true)
    dialog.remove()
    expect(screenBusy('.prayer-hint')).toBe(false)
  })

  it('does not search the page again while nothing that could hold the screen changed', () => {
    const dialog = card('thb-modal')
    expect(screenBusy()).toBe(true)
    const search = vi.spyOn(document, 'querySelectorAll')
    for (let i = 0; i < 10; i++) {
      card('hud-row')
      expect(screenBusy()).toBe(true)
    }
    expect(search).not.toHaveBeenCalled()
    dialog.remove()
    expect(screenBusy()).toBe(false)
    expect(search).toHaveBeenCalledTimes(1)
  })
})
