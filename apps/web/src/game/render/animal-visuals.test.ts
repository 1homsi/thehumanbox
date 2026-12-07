import { describe, expect, it } from 'vitest'
import { animalGrazing } from './animal-visuals'

describe('grazing', () => {
  it('never grazes while stepping, and alternates head down and standing while idle', () => {
    expect(animalGrazing('sheep', 3, true, 1000)).toBe(false)
    expect(animalGrazing('wolf', 3, false, 1000)).toBe(false)
    const phases = [0, 1000, 2000, 3000, 4000, 5000, 6000, 7000].map((t) => animalGrazing('cow', 3, false, t))
    expect(phases).toContain(true)
    expect(phases).toContain(false)
  })
})
