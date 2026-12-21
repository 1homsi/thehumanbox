import type { StateCreator } from 'zustand'
import type { UIState } from '../types'
import { trackEvent } from '../../../shared/observability'
import { sendSandboxCommand } from '../../../simulation/commandBus'

function tellFollowed(prev: string | null, next: string | null): void {
  if (prev === next) return
  void sendSandboxCommand(next == null ? { cmd: 'follow' } : { cmd: 'follow', id: next })
}

export interface SelectionSlice {
  selectedOrgId: string | null
  followOrgId: string | null
  selectOrg: (id: string | null) => void
  followOrg: (id: string | null) => void
  /** The random tour's own pick: selects and follows someone without ending the tour, as a player's pick does. */
  tourTo: (id: string) => void
  /** The person whose name is being edited on their card, if any. */
  renamingOrgId: string | null
  startRename: (id: string) => void
  stopRename: () => void
}

export const createSelectionSlice: StateCreator<UIState, [], [], SelectionSlice> = (set, get) => {
  const endTour = () => {
    if (get().viewFlags.randomTour) get().setViewFlag('randomTour', false)
  }
  const select = (id: string | null) => {
    const prev = get().selectedOrgId
    if (id != null && id !== prev) {
      trackEvent('org_select', { org_id: id })
    }
    // An edit belongs to the person it started on: selecting anyone else abandons it.
    const renamingOrgId = id === get().renamingOrgId ? id : null
    const followed = get().followOrgId
    tellFollowed(followed, id == null || followed !== id ? null : id)
    set(
      id == null
        ? { selectedOrgId: null, followOrgId: null, renamingOrgId }
        : {
            selectedOrgId: id,
            followOrgId: get().followOrgId === id ? id : null,
            renamingOrgId,
          },
    )
  }
  const follow = (id: string | null) => {
    if (id != null && id !== get().followOrgId) {
      trackEvent('org_follow', { org_id: id })
    }
    tellFollowed(get().followOrgId, id)
    set({ followOrgId: id })
  }
  return {
    selectedOrgId: null,
    followOrgId: null,
    renamingOrgId: null,
    startRename: (id) => {
      endTour()
      set({ renamingOrgId: id, selectedOrgId: id })
    },
    stopRename: () => set({ renamingOrgId: null }),
    selectOrg: (id) => {
      if (id != null) endTour()
      select(id)
    },
    followOrg: (id) => {
      if (id != null) endTour()
      follow(id)
    },
    tourTo: (id) => {
      select(id)
      follow(id)
    },
  }
}
