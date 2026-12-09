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

  it('falls back for a name every object inherits', () => {
    expect(workerErrorText('toString', 'd', 'raw message')).toBe('raw message')
    expect(workerErrorText('constructor', 'd', 'raw message')).toBe('raw message')
    expect(workerErrorText('__proto__', 'd', 'raw message')).toBe('raw message')
  })

  it('shows the localized message with its detail for a known code', () => {
    expect(workerErrorText('engine_failed', 'out of memory', 'raw message')).toBe(
      'the simulation engine could not load: out of memory',
    )
    expect(workerErrorText('engine_failed', '', 'raw message')).toBe('the simulation engine could not load')
  })

  it('formats a known code in a browser without Object.hasOwn', () => {
    const original = Object.hasOwn
    Reflect.deleteProperty(Object, 'hasOwn')
    try {
      expect(workerErrorText('engine_failed', 'externref', 'raw message')).toBe(
        'the simulation engine could not load: externref',
      )
      expect(workerErrorText('toString', 'd', 'raw message')).toBe('raw message')
    } finally {
      Object.hasOwn = original
    }
  })
})
