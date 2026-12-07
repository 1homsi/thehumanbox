import { afterEach, describe, expect, it, vi } from 'vitest'
import { showNotice } from '../shared/confirm'
import { requestOwnWorldRecovery } from './worldSource'

vi.mock('../shared/confirm', () => ({ showNotice: vi.fn(() => Promise.resolve()) }))

describe('world notices in the active language', () => {
  afterEach(() => {
    vi.clearAllMocks()
  })

  it('says why a save cannot be restored, in English', () => {
    requestOwnWorldRecovery('not-this-world')
    expect(showNotice).toHaveBeenCalledWith(
      'Can’t restore that save',
      'That recovery save is not valid for this local world.',
    )
  })
})
