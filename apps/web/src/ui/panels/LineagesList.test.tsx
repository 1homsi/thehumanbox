// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, describe, expect, it, vi } from 'vitest'
import type { OrganismState, WorldState } from '../../shared/types'
import { useWorldStore } from '../../state/worldStore'
import { AllLineagesModal } from '../modals/AllLineagesModal'
import { LineagesList } from './LineagesList'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

let root: Root | null = null
function mount(el: React.ReactElement) {
  const host = document.createElement('div')
  document.body.append(host)
  root = createRoot(host)
  act(() => root?.render(el))
}
afterEach(() => {
  if (root) act(() => root?.unmount())
  root = null
  document.body.replaceChildren()
  useWorldStore.setState({ world: null })
})

const person = {
  id: 'a',
  name: 'A',
  alive: true,
  age: 900,
  generation: 0,
  lineage_id: 'L',
} as unknown as OrganismState

const brinkMarks = () =>
  [...document.querySelectorAll('.lineage-row .lineage-peril')].map((m) => [
    m.getAttribute('role'),
    m.getAttribute('aria-label'),
  ])

describe('tribe on the brink mark', () => {
  it('is a named image in the tribe list', () => {
    useWorldStore.setState({
      world: {
        tick: 0,
        organisms: [person],
        lineage_names: { L: 'Lions' },
        tribes_in_peril: [{ lineage_id: 'L', cause: 'hunger' }],
      } as unknown as WorldState,
    })
    mount(<LineagesList />)
    expect(brinkMarks()).toEqual([['img', 'on the brink']])
  })

  it('is a named image in the all-tribes dialog', () => {
    mount(
      <AllLineagesModal
        lineages={{ L: { count: 1, minGen: 0, maxGen: 0, orgs: [] } }}
        lineageNames={{ L: 'Lions' }}
        peril={[{ lineage_id: 'L', cause: 'hunger' }] as never}
        onClose={() => {}}
      />,
    )
    expect(brinkMarks()).toEqual([['img', 'on the brink']])
  })
})
