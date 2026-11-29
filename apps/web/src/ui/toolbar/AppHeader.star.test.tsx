// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { trackEvent } from '../../shared/observability'
import { starHudHref } from '../../shared/hooks/useGithubStars'
import { AppHeader } from './AppHeader'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
beforeEach(() => {
  vi.mocked(trackEvent).mockClear()
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue({ ok: true, json: async () => ({ stargazers_count: 150 }) }),
  )
})

async function mount() {
  const container = document.createElement('div')
  document.body.append(container)
  const root = createRoot(container)
  act(() => root.render(<AppHeader world={null} connected={false} sickOrgs={0} onAnswerPrayer={() => {}} />))
  // Let the star count fetch settle so the click event can carry it.
  await act(async () => {})
  return () => {
    act(() => root.unmount())
    container.remove()
  }
}

const starLink = () => document.querySelector<HTMLAnchorElement>('.star-link')!

describe('AppHeader star button', () => {
  it('is a compact link with a short label and no star count', async () => {
    const unmount = await mount()
    const link = starLink()
    expect(link.getAttribute('href')).toBe(starHudHref())
    expect(link.getAttribute('aria-label')).toBe('Star The Human Box on GitHub')
    expect(link.querySelector('.github-icon')).toBeTruthy()
    expect(link.querySelector('.btn-label')!.textContent).toBe('star')
    expect(link.querySelector('.star-count')).toBeNull()
    expect(link.textContent).not.toContain('150')
    unmount()
  })

  it('still sends the star events with the fetched count on click', async () => {
    const unmount = await mount()
    starLink().addEventListener('click', (e) => e.preventDefault())
    act(() => starLink().click())
    expect(trackEvent).toHaveBeenCalledWith('star_hud_clicked', { stars: 150 })
    expect(trackEvent).toHaveBeenCalledWith('star_link_clicked', { source: 'header' })
    unmount()
  })
})
