import type { StateCreator } from 'zustand'
import type { UIState } from '../types'
import { loadBool, saveBool } from '../../persistence'
import { trackEvent } from '../../../shared/observability'

const KEY = 'thb-3d-close-up'

export interface CloseUp3dSlice {
  /** Zoomed in close, the map turns into a 3D view. On unless the player turned it off. */
  closeUp3d: boolean
  setCloseUp3d: (on: boolean) => void
}

export const createCloseUp3dSlice: StateCreator<UIState, [], [], CloseUp3dSlice> = (set, get) => ({
  closeUp3d: loadBool(KEY, true),
  setCloseUp3d: (on) => {
    if (get().closeUp3d === on) return
    saveBool(KEY, on)
    set({ closeUp3d: on })
    trackEvent('close_up_3d_toggle', { on })
  },
})
