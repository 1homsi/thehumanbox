// @vitest-environment happy-dom
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { recoverFromStaleEngine, STALE_ENGINE_RELOAD_KEY, staleBuildCount } from './staleBuild'

beforeEach(() => window.sessionStorage.clear())
afterEach(() => vi.unstubAllGlobals())

describe('recoverFromStaleEngine', () => {
  it('reloads once for a build, then shows the reload notice instead of reloading again', () => {
    const reload = vi.fn()
    const before = staleBuildCount()
    recoverFromStaleEngine(reload, 'build-a')
    expect(reload).toHaveBeenCalledOnce()
    expect(staleBuildCount()).toBe(before)
    expect(window.sessionStorage.getItem(STALE_ENGINE_RELOAD_KEY)).toBe('build-a')

    recoverFromStaleEngine(reload, 'build-a')
    recoverFromStaleEngine(reload, 'build-a')
    expect(reload).toHaveBeenCalledOnce()
    expect(staleBuildCount()).toBe(before + 2)
  })

  it('may reload once more when a later build goes stale in the same tab', () => {
    const reload = vi.fn()
    recoverFromStaleEngine(reload, 'build-a')
    recoverFromStaleEngine(reload, 'build-b')
    expect(reload).toHaveBeenCalledTimes(2)
    recoverFromStaleEngine(reload, 'build-b')
    expect(reload).toHaveBeenCalledTimes(2)
  })

  it('never reloads when it cannot record the attempt', () => {
    const denied = () => {
      throw new Error('denied')
    }
    vi.stubGlobal('sessionStorage', { getItem: denied, setItem: denied })
    const reload = vi.fn()
    const before = staleBuildCount()
    recoverFromStaleEngine(reload, 'build-a')
    expect(reload).not.toHaveBeenCalled()
    expect(staleBuildCount()).toBe(before + 1)
  })
})
