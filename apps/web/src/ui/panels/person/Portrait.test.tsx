// @vitest-environment happy-dom
import { act, type ReactElement } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, expect, it, vi } from 'vitest'
import type { WorldState } from '../../../shared/types'
import { useWorldStore } from '../../../state/worldStore'

const picked = vi.hoisted(() => [] as unknown[][])
vi.mock('../../../shared/sprites', () => ({
  PEOPLE_CELL: 32,
  getPeopleAtlas: () => document.createElement('canvas'),
  onAnyAtlasLoaded: () => {},
  pickHumanSprite: (...args: unknown[]) => {
    picked.push(args)
    return [0, 0]
  },
}))

import { Portrait } from './Portrait'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
let root: Root | null = null
function render(node: ReactElement) {
  const host = document.body.appendChild(document.createElement('div'))
  root = createRoot(host)
  act(() => root?.render(node))
}

beforeEach(() => {
  picked.length = 0
  HTMLCanvasElement.prototype.getContext = (() => ({
    clearRect: () => {},
    drawImage: () => {},
    imageSmoothingEnabled: false,
  })) as unknown as HTMLCanvasElement['getContext']
})
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  useWorldStore.setState({ world: null })
})

it('draws a person in the clothes of their tribe era', () => {
  useWorldStore.setState({ world: { lineage_eras: { river: 'space' } } as unknown as WorldState })
  render(<Portrait person={{ id: 'a', sex: 'female', lineage_id: 'river' }} />)
  expect(picked[picked.length - 1][4]).toBe('space')
})

it('falls back to the default clothes for someone with no known tribe', () => {
  useWorldStore.setState({ world: { lineage_eras: { river: 'space' } } as unknown as WorldState })
  render(<Portrait person={{ id: 'a', sex: 'male' }} />)
  expect(picked[picked.length - 1][4]).toBeUndefined()
})
