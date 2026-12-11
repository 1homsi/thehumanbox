import type { WorldState } from '../../shared/types'
// @vitest-environment happy-dom
import { act, createElement } from 'react'
import { createRoot } from 'react-dom/client'
import { expect, it, vi } from 'vitest'
import { defaults, useAudioSettings } from './settings'
import { useGameAudio } from './useGameAudio'

vi.mock('./mixer', () => ({
  Mixer: class {
    ctx: AudioContext
    constructor(ctx: AudioContext) {
      this.ctx = ctx
    }
    apply() {}
    tone() {}
  },
}))

it('only opens after opt-in and releases the device on mute and unmount', () => {
  const open = vi.fn(),
    close = vi.fn(async () => {})
  vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true)
  vi.stubGlobal(
    'AudioContext',
    class {
      constructor() {
        open()
      }
      state = 'running'
      close = close
    },
  )
  function Game() {
    useGameAudio({ current: {} as WorldState }, { current: { x: 0, y: 0, zoom: 1 } })
    return null
  }
  const activation = { hasBeenActive: false }
  vi.stubGlobal('navigator', { userActivation: activation })
  const root = createRoot(document.createElement('div'))
  try {
    useAudioSettings.setState({ enabled: true })
    act(() => root.render(createElement(Game)))
    expect(open).not.toHaveBeenCalled()
    useAudioSettings.setState({ enabled: false })
    activation.hasBeenActive = true
    window.dispatchEvent(new Event('pointerdown'))
    expect(open).not.toHaveBeenCalled()
    useAudioSettings.setState({ enabled: true })
    window.dispatchEvent(new Event('keydown'))
    expect(open).toHaveBeenCalledTimes(1)
    useAudioSettings.setState({ enabled: false })
    expect(close).toHaveBeenCalledTimes(1)
    useAudioSettings.setState({ enabled: true })
    act(() => root.render(null))
    expect(close).toHaveBeenCalledTimes(2)
    act(() => root.render(createElement(Game)))
    expect(open).toHaveBeenCalledTimes(3)
  } finally {
    act(() => root.unmount())
    useAudioSettings.setState(defaults)
    vi.unstubAllGlobals()
  }
  expect(close).toHaveBeenCalledTimes(3)
})
