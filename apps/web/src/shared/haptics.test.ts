import { it, expect, vi } from 'vitest'
import { placementPulse, useHaptics } from './haptics'
it('is silent by default and throttles a drag', () => {
  const vibrate = vi.fn()
  vi.stubGlobal('navigator', { vibrate })
  try {
    useHaptics.setState(false)
    placementPulse(0)
    expect(vibrate).not.toHaveBeenCalled()
    useHaptics.setState(true)
    for (const t of [10, 20, 30, 200]) placementPulse(t)
    expect(vibrate).toHaveBeenCalledTimes(2)
  } finally {
    vi.unstubAllGlobals()
    useHaptics.setState(false)
  }
})
