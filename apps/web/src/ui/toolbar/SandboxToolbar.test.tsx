import { renderToStaticMarkup } from 'react-dom/server'
import { describe, expect, it } from 'vitest'
import { SandboxToolbar } from './SandboxToolbar'

function renderBar(overrides: Partial<Parameters<typeof SandboxToolbar>[0]> = {}): string {
  return renderToStaticMarkup(
    <SandboxToolbar
      armedToolId={null}
      brush={2}
      onBrush={() => {}}
      onPick={() => {}}
      onClearArmed={() => {}}
      {...overrides}
    />,
  )
}

describe('persistent transport controls', () => {
  it('offers resume when the acknowledged world state is paused', () => {
    const markup = renderBar({ runtimePaused: true })
    expect(markup).toContain('aria-label="Resume simulation"')
    expect(markup).not.toContain('aria-label="Pause simulation"')
  })
})
