import { describe, expect, it } from 'vitest'
import type { CaptureResult } from 'posthog-js'
import { dropForeignExceptions } from './analytics-exceptions'

function exception(list: unknown[]): CaptureResult {
  return { uuid: '1', event: '$exception', properties: { $exception_list: list } } as CaptureResult
}

describe('dropForeignExceptions', () => {
  it('drops the bare "Script error." a browser reports for a script from another origin', () => {
    const event = exception([
      {
        type: 'Error',
        value: 'Script error.',
        mechanism: { handled: false, synthetic: true, type: 'generic' },
      },
    ])
    expect(dropForeignExceptions(event)).toBeNull()
  })

  it('drops errors thrown wholly inside a browser extension', () => {
    const event = exception([
      {
        type: 'TypeError',
        value: "Cannot read properties of null (reading 'x')",
        stacktrace: {
          frames: [
            { filename: 'chrome-extension://abcdef/content.js' },
            { filename: 'safari-web-extension://1234/inject.js' },
          ],
        },
      },
    ])
    expect(dropForeignExceptions(event)).toBeNull()
  })

  it('keeps an error from the app even when an extension frame is in its stack', () => {
    const event = exception([
      {
        type: 'TypeError',
        value: "Cannot read properties of undefined (reading 'slice')",
        stacktrace: {
          frames: [
            { filename: 'chrome-extension://abcdef/content.js' },
            { filename: 'https://thehumanbox.com/assets/index-abc.js' },
          ],
        },
      },
    ])
    expect(dropForeignExceptions(event)).toBe(event)
  })

  it('keeps a "Script error." that does carry a stack, and every error with a message', () => {
    const withStack = exception([
      {
        type: 'Error',
        value: 'Script error.',
        stacktrace: { frames: [{ filename: '/assets/index-abc.js' }] },
      },
    ])
    expect(dropForeignExceptions(withStack)).toBe(withStack)
    const real = exception([{ type: 'Error', value: 'the local simulation worker stopped unexpectedly' }])
    expect(dropForeignExceptions(real)).toBe(real)
  })

  it('leaves other events alone', () => {
    const event = { uuid: '2', event: '$pageview', properties: {} } as CaptureResult
    expect(dropForeignExceptions(event)).toBe(event)
    expect(dropForeignExceptions(null)).toBeNull()
  })
})
