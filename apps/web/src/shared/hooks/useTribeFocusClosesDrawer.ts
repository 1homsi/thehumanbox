import { useEffect } from 'react'
import { useUIStore } from '../../state/store'
import { focusedTribe } from '../viewerSelection'

export function useTribeFocusClosesDrawer(phoneSheetViewport: boolean): void {
  const tribe = useUIStore((s) => focusedTribe(s.focus))
  useEffect(() => {
    if (phoneSheetViewport && tribe !== null && useUIStore.getState().leftOpen)
      useUIStore.setState({ leftOpen: false })
  }, [phoneSheetViewport, tribe])
}
