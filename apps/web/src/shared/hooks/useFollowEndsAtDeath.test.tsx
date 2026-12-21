// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, expect, it, vi } from 'vitest'
import { useUIStore } from '../../state/store'
import type { OrganismState, WorldState } from '../types'
import { useFollowEndsAtDeath } from './useFollowEndsAtDeath'

vi.mock('../observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
})

const frame = (...people: Array<[string, boolean]>) =>
  ({ organisms: people.map(([id, alive]) => ({ id, alive }) as OrganismState) }) as WorldState

function Probe({ world }: { world: WorldState | null }) {
  useFollowEndsAtDeath(world)
  return null
}

function show(world: WorldState | null) {
  root ??= createRoot(document.createElement('div'))
  act(() => root?.render(<Probe world={world} />))
}

it.each([
  ['dies', frame(['ada', false], ['bo', true])],
  ['is gone from the world', frame(['bo', true])],
])('stops following an unselected person who %s, and leaves the selection alone', (_, after) => {
  useUIStore.setState({ selectedOrgId: 'bo', followOrgId: 'ada' })
  show(null)
  show(frame(['ada', true], ['bo', true]))
  expect(useUIStore.getState().followOrgId).toBe('ada')
  show(after)
  expect(useUIStore.getState()).toMatchObject({ selectedOrgId: 'bo', followOrgId: null })
})
