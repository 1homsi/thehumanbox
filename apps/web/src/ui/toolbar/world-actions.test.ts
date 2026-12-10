import { beforeEach, describe, expect, it, vi } from 'vitest'
import { trackEvent } from '../../shared/observability'
import { saveWorld } from './world-actions'

vi.mock('../../shared/observability', () => ({ trackEvent: vi.fn() }))

const flush = () => new Promise((resolve) => setTimeout(resolve, 0))

describe('saveWorld', () => {
  beforeEach(() => vi.mocked(trackEvent).mockReset())

  it('reports a save and where it was asked for', async () => {
    const save = vi.fn(() => Promise.resolve(true))
    saveWorld(save, 'key')
    await flush()
    expect(save).toHaveBeenCalledTimes(1)
    expect(trackEvent).toHaveBeenCalledWith('world_save', { ok: true, via: 'key' })
  })

  it('reports a save that failed or threw as not saved', async () => {
    saveWorld(() => Promise.resolve(false), 'menu')
    saveWorld(() => Promise.reject(new Error('disk full')), 'menu')
    await flush()
    expect(vi.mocked(trackEvent).mock.calls).toEqual([
      ['world_save', { ok: false, via: 'menu' }],
      ['world_save', { ok: false, via: 'menu' }],
    ])
  })
})
