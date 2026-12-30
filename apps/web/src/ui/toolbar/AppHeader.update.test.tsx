// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import { t } from '../../i18n'
import { AppHeader } from './AppHeader'

const checkForUpdates = vi.fn()

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))
vi.mock('../../shared/desktop', async (importOriginal) => ({
  ...(await importOriginal<typeof import('../../shared/desktop')>()),
  getDesktop: () => ({ platform: 'darwin', app: { checkForUpdates } }),
}))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
afterEach(() => {
  vi.useRealTimers()
  checkForUpdates.mockReset()
  document.body.replaceChildren()
})

function mount() {
  vi.stubGlobal('fetch', vi.fn().mockResolvedValue({ ok: true, json: async () => ({ stargazers_count: 1 }) }))
  const container = document.createElement('div')
  document.body.append(container)
  const root = createRoot(container)
  act(() =>
    root.render(
      <AppHeader world={null} connected={false} sickOrgs={0} onAnswerPrayer={() => {}} onOmen={() => {}} />,
    ),
  )
  return () => act(() => root.unmount())
}

const button = () => document.querySelector<HTMLButtonElement>('.mac-update-btn')!
const tip = () => document.querySelector('.ui-tooltip')?.textContent ?? ''

async function check(status: string, version?: string) {
  checkForUpdates.mockResolvedValueOnce({ status, version })
  await act(async () => button().click())
  act(() => void button().dispatchEvent(new MouseEvent('mouseover', { bubbles: true })))
}

describe('Mac update check button', () => {
  it('keeps a second check’s result up for its full time', async () => {
    vi.useFakeTimers()
    const unmount = mount()
    await check('up-to-date')
    expect(tip()).toBe(t('updates.upToDate'))
    act(() => void vi.advanceTimersByTime(2000))
    await check('available', '9.9.9')
    expect(tip()).toBe(t('updates.availableVersion', { version: '9.9.9' }))
    act(() => void vi.advanceTimersByTime(2000))
    expect(tip()).toBe(t('updates.availableVersion', { version: '9.9.9' }))
    act(() => void vi.advanceTimersByTime(1500))
    expect(tip()).toBe(t('updates.checkTitle'))
    unmount()
  })

  it('leaves no reset pending after the header goes away', async () => {
    vi.useFakeTimers()
    const unmount = mount()
    await check('up-to-date')
    unmount()
    expect(vi.getTimerCount()).toBe(0)
  })
})
