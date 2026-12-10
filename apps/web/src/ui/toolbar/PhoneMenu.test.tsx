// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterAll, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { trackEvent } from '../../shared/observability'
import { useUIStore } from '../../state/store'
import { forgetStarPromptTrigger, rememberStarPromptTrigger } from '../toasts/starPromptSession'
import { PhoneMenu } from './PhoneMenu'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
beforeEach(() => {
  vi.mocked(trackEvent).mockClear()
  forgetStarPromptTrigger()
  useUIStore.setState({ showStats: false, showCiv: false, showOrgSearch: false, showDesktopSettings: false })
  vi.stubGlobal(
    'fetch',
    vi.fn().mockResolvedValue({ ok: true, json: async () => ({ stargazers_count: 145 }) }),
  )
})

function mount(props: Partial<React.ComponentProps<typeof PhoneMenu>> = {}) {
  const container = document.createElement('div')
  document.body.append(container)
  const root = createRoot(container)
  act(() =>
    root.render(
      <PhoneMenu chronicleCount={3} isFullscreen={false} onToggleFullscreen={() => {}} {...props} />,
    ),
  )
  return () => {
    act(() => root.unmount())
    container.remove()
  }
}

const button = (label: string) =>
  [...document.querySelectorAll<HTMLElement>('.phone-menu-row')].find((b) => b.textContent?.includes(label))

describe('PhoneMenu', () => {
  it('opens a sheet holding every action the header row hides', () => {
    const unmount = mount()
    expect(document.querySelector('.phone-menu-modal')).toBeNull()
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    for (const label of [
      'stats',
      'civilization',
      'find people',
      'chronicles',
      'world panel',
      'people panel',
      'settings',
      'about',
    ]) {
      expect(button(label), label).toBeTruthy()
    }
    expect(button('chronicles')!.textContent).toContain('3')
    unmount()
  })

  it('closes the sheet and runs the action', () => {
    const unmount = mount()
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    act(() => button('stats')!.click())
    expect(useUIStore.getState().showStats).toBe(true)
    expect(document.querySelector('.phone-menu-modal')).toBeNull()
    unmount()
  })

  it('toggles the drawers through the store', () => {
    const unmount = mount()
    const before = useUIStore.getState().leftOpen
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    act(() => button('world panel')!.click())
    expect(useUIStore.getState().leftOpen).toBe(!before)
    unmount()
  })

  it('offers find a tool and save the world first, with the save status', () => {
    const findTool = vi.fn()
    const onSave = vi.fn()
    const unmount = mount({
      worldActions: {
        findTool,
        save: {
          onSave,
          busy: false,
          error: false,
          retryable: false,
          status: 'saved locally · Year 1, Spring · day 2',
        },
      },
    })
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    expect(document.querySelector('.phone-menu-row')?.textContent).toContain('find a tool')
    expect(button('save world')!.textContent).toContain('saved locally · Year 1, Spring · day 2')
    act(() => button('save world')!.click())
    expect(onSave).toHaveBeenCalledTimes(1)
    // Saving keeps the sheet open so the status can be read; finding closes it for the search.
    expect(document.querySelector('.phone-menu-modal')).not.toBeNull()
    act(() => button('find a tool')!.click())
    expect(findTool).toHaveBeenCalledTimes(1)
    expect(document.querySelector('.phone-menu-modal')).toBeNull()
    unmount()
  })

  it('leaves out find and save when the world has neither', () => {
    const unmount = mount()
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    expect(button('find a tool')).toBeUndefined()
    expect(button('save world')).toBeUndefined()
    unmount()
  })

  it('sends the star link click without a prompt trigger when no prompt was shown', () => {
    vi.stubGlobal('open', vi.fn())
    const unmount = mount()
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    act(() => button('GitHub')!.click())
    expect(trackEvent).toHaveBeenCalledWith('star_link_clicked', { source: 'phone_menu' })
    unmount()
  })

  it('adds the trigger of the star prompt shown earlier this session', () => {
    vi.stubGlobal('open', vi.fn())
    rememberStarPromptTrigger('first_word')
    const unmount = mount()
    act(() => document.querySelector<HTMLElement>('.phone-menu-btn')!.click())
    act(() => button('GitHub')!.click())
    expect(trackEvent).toHaveBeenCalledWith('star_link_clicked', {
      source: 'phone_menu',
      after_prompt_trigger: 'first_word',
    })
    unmount()
  })
})
