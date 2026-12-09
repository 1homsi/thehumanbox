import { describe, expect, it } from 'vitest'
import { workerErrorText } from './worker-errors'

describe('workerErrorText', () => {
  it('tells the player a new version is ready when the engine file is from an older build', () => {
    expect(workerErrorText('stale_build', undefined, 'raw message')).toBe('A new version is ready')
  })

  it('falls back to the worker message for an unknown or missing code', () => {
    expect(workerErrorText('something_new', 'd', 'raw message')).toBe('raw message')
    expect(workerErrorText(undefined, undefined, 'raw message')).toBe('raw message')
  })
})
