import { describe, expect, it } from 'vitest'
import { parsePauseWhenHiddenPreference, shouldPauseDesktopRenderer } from './desktopVisibility'

describe('desktop visibility preferences', () => {
  it('only pauses renderer work when the preference is enabled', () => {
    expect(shouldPauseDesktopRenderer(true, 'minimized')).toBe(true)
    expect(shouldPauseDesktopRenderer(true, 'hidden')).toBe(true)
    expect(shouldPauseDesktopRenderer(false, 'minimized')).toBe(false)
    expect(shouldPauseDesktopRenderer(true, 'restored')).toBe(false)
  })

  it('accepts only saved boolean preference values', () => {
    expect(parsePauseWhenHiddenPreference(false)).toBe(false)
    expect(parsePauseWhenHiddenPreference(true)).toBe(true)
    expect(parsePauseWhenHiddenPreference('false')).toBeNull()
  })
})
