import { useEffect, useState, type ComponentType } from 'react'
import type { VoxelViewProps } from './VoxelView'

/** From this zoom the 3D code is fetched, so it is ready by the time the player gets close enough to need it. */
const FETCH_FROM_ZOOM = 1.6

/** Holds the place of the 3D close-up and downloads it the first time the player zooms in towards it. */
export function VoxelGate(props: VoxelViewProps) {
  const { cameraStateRef } = props
  const [View, setView] = useState<ComponentType<VoxelViewProps> | null>(null)
  useEffect(() => {
    if (View) return
    let gone = false
    const timer = window.setInterval(() => {
      if (cameraStateRef.current.zoom < FETCH_FROM_ZOOM) return
      window.clearInterval(timer)
      import('./VoxelView').then(
        (m) => {
          if (!gone) setView(() => m.VoxelView)
        },
        // Offline, or a new version replaced the file: the flat map carries on.
        () => {},
      )
    }, 250)
    return () => {
      gone = true
      window.clearInterval(timer)
    }
  }, [View, cameraStateRef])
  return View && <View {...props} />
}
