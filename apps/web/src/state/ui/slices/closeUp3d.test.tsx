// @vitest-environment happy-dom
import { act } from 'react'
import { createRoot } from 'react-dom/client'
import { afterAll, afterEach, beforeAll, expect, it, vi } from 'vitest'
import { MAX_MAP_ZOOM, maxMapZoom } from '../../../game/render/camera-controls'
import { setVoxelBackend, voxelOn, voxelState } from '../../../game/render/voxel/bridge'
import { DesktopSettingsModal } from '../../../ui/modals/DesktopSettingsModal'
import { useUIStore } from '../../store'

vi.mock('../../../shared/observability', () => ({ trackEvent: vi.fn() }))

beforeAll(() => vi.stubGlobal('IS_REACT_ACT_ENVIRONMENT', true))
afterAll(() => vi.unstubAllGlobals())
afterEach(() => {
  act(() => useUIStore.getState().setCloseUp3d(true))
  voxelState.off = false
  document.body.innerHTML = ''
})

it('is on until the player turns it off, which keeps the flat map and its zoom limit', () => {
  expect(voxelOn()).toBe(true)
  expect(maxMapZoom()).toBeGreaterThan(MAX_MAP_ZOOM)
  act(() => useUIStore.getState().setCloseUp3d(false))
  expect(voxelOn()).toBe(false)
  expect(maxMapZoom()).toBe(MAX_MAP_ZOOM)
})

it('stays on the flat map on a device that cannot run it, whatever the setting', () => {
  voxelState.off = true
  expect(useUIStore.getState().closeUp3d).toBe(true)
  expect(voxelOn()).toBe(false)
})

it('keeps the flat zoom limit when the map is drawn without the graphics card', () => {
  setVoxelBackend(false)
  expect(maxMapZoom()).toBe(MAX_MAP_ZOOM)
  setVoxelBackend(true)
  expect(maxMapZoom()).toBeGreaterThan(MAX_MAP_ZOOM)
})

it('has a switch in the Display settings', async () => {
  const host = document.createElement('div')
  document.body.append(host)
  const root = createRoot(host)
  await act(async () => root.render(<DesktopSettingsModal onClose={() => {}} />))
  const tab = [...document.querySelectorAll<HTMLButtonElement>('.settings-tab')].find((b) =>
    /display/i.test(b.textContent ?? ''),
  )
  await act(async () => tab!.click())
  const toggle = document.querySelector<HTMLButtonElement>('[role="switch"][aria-label="3D close-up"]')!
  expect(toggle.getAttribute('aria-checked')).toBe('true')
  await act(async () => toggle.click())
  expect(useUIStore.getState().closeUp3d).toBe(false)
  act(() => root.unmount())
})
