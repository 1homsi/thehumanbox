export interface ViewFlags {
  territory: boolean
  names: boolean
  thoughts: boolean
  animals: boolean
  grid: boolean
  tradeRoutes: boolean
  trails: boolean
  structures: boolean
  fertility: boolean
  hazard: boolean
  lineageDot: boolean
  health: boolean
  age: boolean
  fear: boolean
  partners: boolean
  pregnancy: boolean
  history: boolean
  owners: boolean
  fps: boolean
  hideUI: boolean
  photoMode: boolean
  randomTour: boolean
  slowMo: boolean
  fastMo: boolean
  colorBlind: boolean
  territoryMap: boolean
  headlineTicker: boolean
  /** Each dock tool's name under its icon. */
  toolNames: boolean
}

import type {
  SelectionSlice,
  StarredSlice,
  ModalsSlice,
  PanelsSlice,
  OverlaySlice,
  ViewFlagsSlice,
  NerdStatsSlice,
  CloseUp3dSlice,
  PauseOnChangeSlice,
  FullscreenSlice,
  InteriorSlice,
} from './slices'

export type UIState = SelectionSlice &
  StarredSlice &
  ModalsSlice &
  PanelsSlice &
  OverlaySlice &
  ViewFlagsSlice &
  NerdStatsSlice &
  CloseUp3dSlice &
  PauseOnChangeSlice &
  FullscreenSlice &
  InteriorSlice
