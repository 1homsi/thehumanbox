import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { ToolSprite } from './ToolSprite'

describe('ToolSprite markup', () => {
  it('renders the same markup on repeated renders', () => {
    for (const icon of ['🚶', '🌙', 'not-a-real-icon']) {
      const first = renderToStaticMarkup(<ToolSprite icon={icon} />)
      expect(renderToStaticMarkup(<ToolSprite icon={icon} />)).toBe(first)
    }
  })
})
