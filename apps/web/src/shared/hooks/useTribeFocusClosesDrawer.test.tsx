// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot, type Root } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest'
import { useUIStore } from '../../state/store'
import { useTribeFocusClosesDrawer } from './useTribeFocusClosesDrawer'

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())

function Probe({ phone }: { phone: boolean }) {
  useTribeFocusClosesDrawer(phone)
  return null
}

describe('useTribeFocusClosesDrawer', () => {
  let host: HTMLDivElement
  let root: Root

  beforeEach(() => {
    useUIStore.setState({ focus: 'all', leftOpen: false })
    host = document.createElement('div')
    document.body.appendChild(host)
    root = createRoot(host)
  })

  afterEach(() => {
    act(() => root.unmount())
    host.remove()
  })

  it('closes the world drawer on a phone when a tribe is picked from it', () => {
    act(() => root.render(<Probe phone />))
    act(() => useUIStore.setState({ leftOpen: true }))
    act(() => useUIStore.getState().setFocus('lineage:abc'))
    expect(useUIStore.getState().leftOpen).toBe(false)
  })

  it('closes it again when a different tribe is picked', () => {
    act(() => root.render(<Probe phone />))
    act(() => useUIStore.getState().setFocus('lineage:abc'))
    act(() => useUIStore.setState({ leftOpen: true }))
    act(() => useUIStore.getState().setFocus('lineage:def'))
    expect(useUIStore.getState().leftOpen).toBe(false)
  })

  it('leaves the drawer open when the player opens it while a tribe is already focused', () => {
    act(() => root.render(<Probe phone />))
    act(() => useUIStore.getState().setFocus('lineage:abc'))
    act(() => useUIStore.setState({ leftOpen: true }))
    expect(useUIStore.getState().leftOpen).toBe(true)
  })

  it('leaves the drawer open when the focus goes back to everyone', () => {
    act(() => root.render(<Probe phone />))
    act(() => useUIStore.setState({ leftOpen: true }))
    act(() => useUIStore.getState().setFocus('all'))
    expect(useUIStore.getState().leftOpen).toBe(true)
  })

  it('keeps the side panel open on a wide screen, where the card shows beside it', () => {
    act(() => root.render(<Probe phone={false} />))
    act(() => useUIStore.setState({ leftOpen: true }))
    act(() => useUIStore.getState().setFocus('lineage:abc'))
    expect(useUIStore.getState().leftOpen).toBe(true)
  })
})
