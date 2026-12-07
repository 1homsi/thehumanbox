import { describe, expect, it } from 'vitest'
import { workerErrorText } from './worker-errors'

describe('workerErrorText', () => {
  it('falls back to the worker message for an unknown or missing code', () => {
    expect(workerErrorText('something_new', 'd', 'raw message')).toBe('raw message')
    expect(workerErrorText(undefined, undefined, 'raw message')).toBe('raw message')
  })
})
