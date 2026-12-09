import { describe, expect, it } from 'vitest'
import { SHORTCUT_HELP } from '../../game/model/shortcuts'
import { shortcutWhat } from './shortcut-text'

describe('shortcutWhat', () => {
  it('has translated text for every row of the keys list', () => {
    for (const [keys] of SHORTCUT_HELP)
      expect(shortcutWhat(keys, 'untranslated'), keys).not.toBe('untranslated')
  })

  it('lists the keys that move the map', () => {
    expect(SHORTCUT_HELP.some(([keys]) => keys.includes('W A S D'))).toBe(true)
  })
})
