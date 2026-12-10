// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { sendSandboxCommand } from '../../simulation/commandBus'
import { useUIStore } from '../../state/store'
import { t } from '../../i18n'
import { trackEvent } from '../../shared/observability'
import { RenameForm } from './RenameForm'

vi.mock('../../simulation/commandBus', () => ({ sendSandboxCommand: vi.fn() }))
vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

beforeEach(() => {
  vi.mocked(sendSandboxCommand).mockReset()
  vi.mocked(trackEvent).mockReset()
  useUIStore.setState({ renamingOrgId: 'p1' })
})

const flush = () => act(() => new Promise((resolve) => setTimeout(resolve, 0)))

function mount(): HTMLElement {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(<RenameForm org={{ id: 'p1', name: 'Ari' }} />))
  return host
}

function submitName(host: HTMLElement, name: string) {
  const input = host.querySelector<HTMLInputElement>('input')!
  act(() => {
    const setValue = Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, 'value')!.set!
    setValue.call(input, name)
    input.dispatchEvent(new Event('input', { bubbles: true }))
  })
  act(() => {
    host.querySelector('form')!.dispatchEvent(new Event('submit', { bubbles: true, cancelable: true }))
  })
}

describe('RenameForm', () => {
  it('focuses its field and brings it into view as it opens', () => {
    const reveal = vi.spyOn(HTMLElement.prototype, 'scrollIntoView').mockImplementation(() => undefined)
    const host = mount()
    expect(document.activeElement).toBe(host.querySelector('input'))
    expect(reveal).toHaveBeenCalled()
    reveal.mockRestore()
  })

  it('closes once the world saves the name', async () => {
    vi.mocked(sendSandboxCommand).mockResolvedValue(true)
    const host = mount()
    submitName(host, 'Bea')
    await flush()
    expect(sendSandboxCommand).toHaveBeenCalledWith({ cmd: 'rename_person', id: 'p1', name: 'Bea' })
    expect(useUIStore.getState().renamingOrgId).toBeNull()
    expect(trackEvent).toHaveBeenCalledWith('person_rename', { saved: true, first: true })
    expect(JSON.stringify(vi.mocked(trackEvent).mock.calls)).not.toContain('Bea')
  })

  it('stays open and says so when the world refuses the name', async () => {
    vi.mocked(sendSandboxCommand).mockResolvedValue(false)
    const host = mount()
    submitName(host, 'Bea')
    await flush()
    expect(host.querySelector('input')).not.toBeNull()
    expect(useUIStore.getState().renamingOrgId).toBe('p1')
    expect(host.querySelector('[role="alert"]')?.textContent).toBe(t('panels.rename.refused'))
    expect(trackEvent).toHaveBeenCalledWith('person_rename', { saved: false, first: true })
  })

  it('reports a person who already had a name as renamed again', async () => {
    vi.mocked(sendSandboxCommand).mockResolvedValue(true)
    const host = document.createElement('div')
    document.body.append(host)
    root = createRoot(host)
    act(() => root?.render(<RenameForm org={{ id: 'p1', name: 'Ari', custom_name: 'Ada' }} />))
    submitName(host, 'Bea')
    await flush()
    expect(trackEvent).toHaveBeenCalledWith('person_rename', { saved: true, first: false })
  })

  it('sends no event when the name is left unchanged', async () => {
    const host = mount()
    submitName(host, 'Ari')
    await flush()
    expect(trackEvent).not.toHaveBeenCalled()
  })

  it('sends one name at a time and locks the form while the world answers', async () => {
    const answer = deferred<boolean>()
    vi.mocked(sendSandboxCommand).mockReturnValue(answer.promise)
    const host = mount()
    submitName(host, 'Bea')
    submitName(host, 'Cy')
    await flush()
    expect(sendSandboxCommand).toHaveBeenCalledTimes(1)
    expect(host.querySelector('input')?.disabled).toBe(true)
    expect(host.querySelector<HTMLButtonElement>('button[type="submit"]')?.disabled).toBe(true)
    expect(host.querySelector<HTMLButtonElement>('button[type="button"]')?.disabled).toBe(false)

    await act(async () => answer.resolve(false))
    await flush()
    expect(host.querySelector('input')?.disabled).toBe(false)
    expect(host.querySelector('[role="alert"]')).not.toBeNull()
  })
})

describe('RenameForm while an IME composes', () => {
  it('an Escape that cancels a composed character does not cancel the rename', () => {
    const host = mount()
    const input = host.querySelector('input')!
    act(() => {
      input.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', isComposing: true, bubbles: true }))
    })
    expect(useUIStore.getState().renamingOrgId).toBe('p1')
    expect(host.querySelector('input')).not.toBeNull()
  })
})

function deferred<T>() {
  let resolve!: (value: T) => void
  const promise = new Promise<T>((res) => {
    resolve = res
  })
  return { promise, resolve }
}
