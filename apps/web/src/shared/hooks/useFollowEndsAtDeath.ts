import { useEffect } from 'react'
import { useUIStore } from '../../state/store'
import type { WorldState } from '../types'
import { reconcileViewerSelection } from '../viewerSelection'

/** Someone can be followed without being selected, so their death has to end the follow on its own. */
export function useFollowEndsAtDeath(world: Pick<WorldState, 'organisms'> | null): void {
  const followOrgId = useUIStore((s) => s.followOrgId)
  useEffect(() => {
    if (!world || !followOrgId) return
    if (reconcileViewerSelection(followOrgId, world) === null) useUIStore.getState().followOrg(null)
  }, [world, followOrgId])
}
