import { bindWorldModSender } from './simulation/actions/world-mods'
import { personName } from './shared/personName'
import {
  Fragment,
  useCallback,
  useEffect,
  useMemo,
  useRef,
  useState,
  useSyncExternalStore,
  Suspense,
} from 'react'
import { lazyWithRetry } from './shared/lazyWithRetry'
import { useSimulation } from './simulation/useSimulation'
import {
  getWorldSource,
  readOwnWorldSeed,
  requestOwnWorldReset,
  resolvePlayerWorldKind,
  shouldUseSimulationApi,
} from './simulation/worldSource'
import { SimulationDataProvider } from './simulation/SimulationDataProvider'
import { SandboxToolbar } from './ui/toolbar/SandboxToolbar'
import { nextBrush } from './ui/toolbar/dock-tabs'
import { WorldToolSearch } from './ui/toolbar/WorldToolSearch'
import {
  saveBlocked,
  saveWorld,
  worldActionForKey,
  type WorldActions,
  type WorldSave,
} from './ui/toolbar/world-actions'
import { HotkeyHelp } from './ui/toolbar/HotkeyHelp'
import { PhotoModeExit } from './ui/toolbar/PhotoModeExit'
import { ConfirmHost } from './ui/modals/ConfirmDialog'
import './ui/modals/modal-theme.css'
import { WorldSilent } from './ui/panels/WorldSilent'
import { PrayerHint } from './ui/panels/PrayerHint'
import { TribeCard } from './ui/panels/TribeCard'
import { askConfirm } from './shared/confirm'
import { toolFailure, toolName } from './ui/toolbar/tool-tips'
import { t } from './i18n'
import { eventDate } from './ui/event-date'
import { describeOutcome } from './simulation/command-outcome'
import { OMEN_KINDS } from './game/model/omens'
import { GUIDANCE_LABEL } from './shared/guidance-words'
import {
  PAIR_TOOLS,
  toolById,
  canPlaceAlongDrag,
  usesBrush,
  commandReach,
  type LineageStrategy,
  type SandboxTool,
} from './simulation/sandbox'
import { changeReason, watchChanges, type ChangeWatch } from './game/model/pause-on'
import { prayerRows, prayerTool } from './game/model/prayers'
import {
  escapeHandledElsewhere,
  gameKeyAction,
  mapOwnsZoomKeys,
  rightClickDisarms,
  typingTarget,
  viewKeyAction,
} from './game/model/shortcuts'
import { tribeHome } from './game/model/tribe-peril'
import { toggleSound } from './game/audio/settings'
import { placementPulse } from './shared/haptics'
import { useCameraFocus } from './state/camera-focus'
import type { OmenInfo, PrayerInfo } from './shared/types'
import { DesktopDownloadToast } from './ui/toasts/DesktopDownloadToast'
import { StarToast } from './ui/toasts/StarToast'
import { ShareToast } from './ui/toasts/ShareToast'
import { WordSplitToast } from './ui/toasts/WordSplitToast'
import { FamineWarningToast } from './ui/toasts/FamineWarningToast'
import { Farewells } from './ui/toasts/Farewells'
import { noteTourPick } from './state/tour-pick'
import { CommandPalette } from './ui/toolbar/CommandPalette'
import { HeadlineTicker } from './ui/panels/HeadlineTicker'
import { countToolApply, setWorldSummary, trackEvent } from './shared/observability'
import { achievementsFor } from './game/model/achievements'
import { createSteamAchievementSync } from './shared/steam-achievements'
import { YEAR_TICKS } from './game/model/calendar'
import { reconcileFocus, reconcileViewerSelection } from './shared/viewerSelection'
import { useUIStore } from './state/store'
import { useIsPhoneSheetViewport } from './shared/hooks/useIsPhoneSheetViewport'
import { useFollowEndsAtDeath } from './shared/hooks/useFollowEndsAtDeath'
import { useTribeFocusClosesDrawer } from './shared/hooks/useTribeFocusClosesDrawer'
import {
  hasOpenSheet as snapshotHasOpenSheet,
  shouldPauseForPhoneSheet,
  subscribeToOpenSheets,
} from './ui/modals/openSheets'
import { rememberTool } from './ui/toolbar/recent-tools'
import { useWorldStore } from './state/worldStore'
import { givingGift, noteOmenOpened, watchGifts } from './state/choice-events'
import { nearestLivingPerson } from './simulation/nearestPerson'
import { IS_LOCAL_SERVER } from './shared/config'
import { isDesktopStartupPending } from './shared/desktopStartup'
import { getDesktop, type SimMode } from './shared/desktop'
import { pickNewHeadline } from './shared/desktopHeadlines'
import {
  DESKTOP_PAUSE_WHEN_HIDDEN_EVENT,
  isDesktopWindowInactive,
  parsePauseWhenHiddenPreference,
  shouldPauseDesktopRenderer,
} from './shared/desktopVisibility'

import { WorldPanel } from './ui/panels/world/WorldPanel'
import { AppHeader } from './ui/toolbar/AppHeader'
import { WorldCrashedNotice } from './ui/WorldCrashedNotice'
import { RightPanel } from './ui/panels/RightPanel'
import { ModalRouter } from './ui/modals/ModalRouter'
import { type ScenarioPreset } from './simulation/scenarios'
import { setSandboxSender } from './simulation/commandBus'
import { useSkyOverlay } from './game/render/sky-overlay'
import { WelcomeModal } from './ui/modals/WelcomeModal'
import { OpeningGuide } from './ui/opening/OpeningGuide'
import { TutorialGuide } from './ui/opening/TutorialGuide'
import { FirstLook } from './ui/opening/FirstLook'
import { useOpeningGuide } from './state/opening-guide'
import { ReturnHint } from './ui/opening/ReturnHint'
import { FirstNudge } from './ui/opening/FirstNudge'
import { useTutorial } from './state/tutorial'
import { openPrayerOnMap } from './game/render/open-prayer'
import { UpdateToast } from './ui/toasts/UpdateToast'
import { DesktopUpdateToast } from './ui/toasts/DesktopUpdateToast'
import { useCurrentScene } from './state/scene'
import type { OrganismState } from './shared/types'
import { OCEAN, hex } from './game/render/art-palette'
import clsx from 'clsx'
import './App.css'
import './simulation/actions/mod-store'
import { clampCount } from './simulation/actions/manifest'
import { StartupScreen } from './ui/StartupScreen'
import { withActionFx } from './game/render/action-fx/with-action-fx'
import './pixel-theme.css'

// The map renderer (the xipjs engine plus every draw layer and sprite painter) is a
// third of the app's JavaScript and is only needed once the first world frame has
// arrived, which takes seconds of WebAssembly start-up. It is its own chunk, fetched in
// parallel with the entry through a modulepreload hint (see vite.config.ts), so the app
// shell parses and the simulation worker starts without waiting for it.
const WorldView = lazyWithRetry(
  () => import('./game/render/WorldView').then((m) => ({ default: m.WorldView })),
  { onMissingChunk: 'reload', prefetch: false },
)
function WorldViewPending() {
  // Same footprint and colour as the map's own loading cover.
  return <div className="map2d-world" style={{ flex: 1, minWidth: 0, background: hex(OCEAN.abyss) }} />
}

const SceneView = lazyWithRetry(() =>
  import('./game/scenes/components/SceneView').then((m) => ({ default: m.SceneView })),
)
// Opened from the toolbar only; its dialog pulls in Radix Dialog through `Modal`, which would
// otherwise sit in the entry chunk.
const ScenariosModal = lazyWithRetry(() =>
  import('./ui/modals/ScenariosModal').then((m) => ({ default: m.ScenariosModal })),
)
const STEAM_ACHIEVEMENT_CHECK_MS = 5000

function App() {
  return <LiveApp />
}

function LiveApp() {
  const worldSourceRef = useRef(getWorldSource())
  const desktop = getDesktop()
  const desktopStartupPending = isDesktopStartupPending(!!desktop, window.location.search)
  const isLocalWebWorld = !desktop && worldSourceRef.current === 'wasm'
  const [desktopMode, setDesktopMode] = useState<SimMode | null>(desktop ? null : 'local')
  const [desktopPauseWhenHidden, setDesktopPauseWhenHidden] = useState(true)
  const [desktopRendererPaused, setDesktopRendererPaused] = useState(false)
  const desktopWindowInactiveRef = useRef(false)
  // A phone modal sheet covers most of the map, so the map behind it is not worth drawing. This
  // follows the sheets that are actually mounted (see Modal), not the store flags, so a flag set
  // while no modal renders cannot leave the map paused.
  const modalSheetOpen = useSyncExternalStore(subscribeToOpenSheets, snapshotHasOpenSheet, () => false)
  const phoneSheetViewport = useIsPhoneSheetViewport()
  useTribeFocusClosesDrawer(phoneSheetViewport)
  const pauseForPhoneSheet = shouldPauseForPhoneSheet(modalSheetOpen, phoneSheetViewport)
  const {
    world,
    connected,
    interp,
    resume,
    sandboxAvailable,
    sendCommand: sendWorldCommand,
    pauseSim,
    setSpeed,
    runtimeState,
    localSaveStatus,
    saveLocalWorld,
    loadLocalOrgDetail,
    loadLocalOrgLife,
    startMode,
  } = useSimulation(worldSourceRef.current)
  // Every god tool plays its effect where it lands and floats what it did (see game/render/action-fx).
  const sendCommand = useMemo(() => withActionFx(sendWorldCommand), [sendWorldCommand])
  const localStartupFailed = !world && localSaveStatus.phase === 'error' && localSaveStatus.fatal === true
  const localWorldCrashed = !!world && localSaveStatus.phase === 'error' && localSaveStatus.fatal === true
  const playerWorldKind = resolvePlayerWorldKind(worldSourceRef.current, {
    desktop: !!desktop,
    desktopMode,
    localServer: IS_LOCAL_SERVER,
  })
  const simulationApiEnabled = shouldUseSimulationApi(worldSourceRef.current)
  const simulationData = useMemo(
    () => ({ apiEnabled: simulationApiEnabled, playerWorldKind, loadLocalOrgDetail, loadLocalOrgLife }),
    [loadLocalOrgDetail, loadLocalOrgLife, playerWorldKind, simulationApiEnabled],
  )
  const currentScene = useCurrentScene()

  const [armedTool, setArmedTool] = useState<SandboxTool | null>(null)
  useEffect(() => {
    setSandboxSender(sendCommand)
    return () => setSandboxSender(null)
  }, [sendCommand])
  useEffect(() => {
    bindWorldModSender(sendWorldCommand)
    return () => bindWorldModSender(null)
  }, [sendWorldCommand])
  /** The first click of a two-click tool (see PAIR_TOOLS), waiting for the second. */
  const pairFirstRef = useRef<{ x: number; y: number } | null>(null)
  const [brush, setBrush] = useState(2)
  const [counts, setCounts] = useState<Record<string, number>>({})
  const armedSlot = armedTool?.count
  const armedCount = armedTool && armedSlot ? (counts[armedTool.id] ?? armedSlot.default) : undefined
  const setArmedCount = useCallback(
    (count: number) => {
      if (!armedTool?.count) return
      const slot = armedTool.count
      setCounts((all) => ({ ...all, [armedTool.id]: clampCount(slot, count) }))
    },
    [armedTool],
  )
  const adjustArmed = useCallback(
    (delta: 1 | -1) => {
      if (armedTool?.count && !usesBrush(armedTool)) {
        const slot = armedTool.count
        const id = armedTool.id
        setCounts((all) => ({ ...all, [id]: clampCount(slot, (all[id] ?? slot.default) + delta) }))
      } else setBrush((b) => nextBrush(b, delta) ?? b)
    },
    [armedTool],
  )
  useEffect(() => {
    if (!armedTool || (!usesBrush(armedTool) && !armedTool.count)) return
    let carried = 0
    const onWheel = (event: WheelEvent) => {
      if (!event.shiftKey) return
      const target = event.target as HTMLElement | null
      if (!target?.closest?.('.map2d-world')) return
      event.preventDefault()
      event.stopPropagation()
      carried += event.deltaY || event.deltaX
      if (Math.abs(carried) < 40) return
      adjustArmed(carried < 0 ? 1 : -1)
      carried = 0
    }
    window.addEventListener('wheel', onWheel, { capture: true, passive: false })
    return () => window.removeEventListener('wheel', onWheel, { capture: true })
  }, [armedTool, adjustArmed])
  const [hotkeysOpen, setHotkeysOpen] = useState(false)
  const [sandboxStatus, setSandboxStatus] = useState<string | null>(null)
  const showScenarios = useUIStore((s) => s.showScenarios)
  const closeScenarios = useUIStore((s) => s.closeScenarios)
  const sandboxStatusTimer = useRef<number | null>(null)
  const sandboxControlsEnabled = sandboxAvailable && (!desktop || desktopMode === 'local')

  const setTemporarySandboxStatus = useCallback((message: string | null, ms = 1800) => {
    if (sandboxStatusTimer.current !== null) window.clearTimeout(sandboxStatusTimer.current)
    setSandboxStatus(message)
    if (message) {
      sandboxStatusTimer.current = window.setTimeout(() => {
        setSandboxStatus(null)
        sandboxStatusTimer.current = null
      }, ms)
    } else {
      sandboxStatusTimer.current = null
    }
  }, [])

  useEffect(
    () => () => {
      if (sandboxStatusTimer.current !== null) window.clearTimeout(sandboxStatusTimer.current)
    },
    [],
  )

  useEffect(() => {
    if (!desktop) return
    let alive = true
    let settingsRevision = 0
    const applyInitialSettings = (settings: { mode: SimMode; pauseWhenHidden: boolean }) => {
      if (!alive) return
      setDesktopMode(settings.mode)
      setDesktopPauseWhenHidden(settings.pauseWhenHidden)
    }
    void desktop.settings
      .get()
      .then((settings) => {
        if (settingsRevision === 0) applyInitialSettings(settings)
      })
      .catch(() => undefined)
    const onPreferenceChange = (event: Event) => {
      const next = parsePauseWhenHiddenPreference((event as CustomEvent<unknown>).detail)
      if (next === null) return
      settingsRevision += 1
      if (alive) setDesktopPauseWhenHidden(next)
    }
    window.addEventListener(DESKTOP_PAUSE_WHEN_HIDDEN_EVENT, onPreferenceChange)
    return () => {
      alive = false
      window.removeEventListener(DESKTOP_PAUSE_WHEN_HIDDEN_EVENT, onPreferenceChange)
    }
  }, [desktop])

  // Find a tool and save the world live in the header's ⋯ menu (and the phone menu), not the dock.
  const [toolSearchOpen, setToolSearchOpen] = useState(false)
  const openToolSearch = useCallback(() => setToolSearchOpen(true), [])
  const closeToolSearch = useCallback(() => setToolSearchOpen(false), [])
  const worldSave: WorldSave | undefined =
    world && (isLocalWebWorld || (desktop && desktopMode === 'local'))
      ? {
          onSave: () => saveWorld(saveLocalWorld, saveFromKey.current ? 'key' : 'menu'),
          busy:
            localSaveStatus.phase === 'loading' ||
            localSaveStatus.phase === 'retrying' ||
            localSaveStatus.phase === 'saving',
          error: localSaveStatus.phase === 'error',
          retryable: localSaveStatus.phase === 'error' && localSaveStatus.retryable === true,
          status:
            localSaveStatus.phase === 'loading'
              ? t('header.save.loading')
              : localSaveStatus.phase === 'retrying'
                ? t('header.save.retrying')
                : localSaveStatus.phase === 'ready'
                  ? localSaveStatus.restored
                    ? t('header.save.restored', { when: eventDate(localSaveStatus.tick) })
                    : t('header.save.newWorld')
                  : localSaveStatus.phase === 'saving'
                    ? t('header.save.saving', { when: eventDate(localSaveStatus.tick) })
                    : localSaveStatus.phase === 'saved'
                      ? t('header.save.saved', { when: eventDate(localSaveStatus.tick) })
                      : localSaveStatus.phase === 'error'
                        ? localSaveStatus.message
                        : undefined,
        }
      : undefined
  const canFindTool = !!world && sandboxControlsEnabled
  const worldActions: WorldActions = {
    findTool: canFindTool ? openToolSearch : undefined,
    save: worldSave,
  }

  // `/` finds a tool and ⌘S or Ctrl+S saves, now that neither has a button on the dock.
  const saveFromKey = useRef(false)
  const worldSaveRef = useRef(worldSave)
  useEffect(() => {
    worldSaveRef.current = worldSave
  })
  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const action = worldActionForKey(event)
      if (action === 'save') {
        const save = worldSaveRef.current
        if (!save) return
        // The browser's "save page" is never what a player means here.
        event.preventDefault()
        if (event.repeat || saveBlocked(save)) return
        saveFromKey.current = true
        save.onSave()
      } else if (action === 'find' && canFindTool) {
        event.preventDefault()
        setToolSearchOpen(true)
      }
    }
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  }, [canFindTool])
  // A save from the keyboard has no menu open to show how it went, so the dock's status line says.
  useEffect(() => {
    if (!saveFromKey.current) return
    if (localSaveStatus.phase === 'saved' || localSaveStatus.phase === 'error') {
      saveFromKey.current = false
      setTemporarySandboxStatus(worldSaveRef.current?.status ?? null, 2400)
    } else if (localSaveStatus.phase === 'saving')
      setTemporarySandboxStatus(t('header.save.savingWorld'), 4000)
  }, [localSaveStatus, setTemporarySandboxStatus])

  useEffect(() => {
    if (sandboxControlsEnabled) return
    setArmedTool(null)
    setTemporarySandboxStatus(null)
  }, [sandboxControlsEnabled, setTemporarySandboxStatus])

  const onPickTool = useCallback(
    (tool: SandboxTool) => {
      pairFirstRef.current = null
      rememberTool(tool.id)
      trackEvent('tool_pick', {
        tool: tool.id,
        kind: tool.view ? 'view' : tool.time ? 'time' : tool.mode === 'instant' ? 'instant' : 'armed',
        speed: tool.time?.mult ?? null,
      })
      if (tool.view) {
        setArmedTool(null)
        const ui = useUIStore.getState()
        let enabled: boolean
        if (tool.view.control === 'overlay') {
          enabled = ui.overlay !== tool.view.value
          ui.setOverlay(enabled ? tool.view.value : null)
        } else if (tool.view.value === 'territory') {
          enabled = !ui.viewFlags.territory
          ui.setTerritoryView(enabled)
        } else {
          enabled = !ui.viewFlags[tool.view.value]
          ui.setViewFlag(tool.view.value, enabled)
        }
        setTemporarySandboxStatus(
          tool.id.endsWith('_view')
            ? enabled
              ? t('header.sandbox.toolShown', { tool: toolName(tool) })
              : t('header.sandbox.toolHidden', { tool: toolName(tool) })
            : enabled
              ? t('header.sandbox.toolMapOn', { tool: toolName(tool) })
              : t('header.sandbox.toolMapOff', { tool: toolName(tool) }),
        )
        return
      }
      if (tool.mode === 'instant') {
        setSandboxStatus(t('header.sandbox.toolWorking', { tool: toolName(tool) }))
        let handled = true
        if (tool.time) {
          const result =
            tool.time.control === 'pause'
              ? pauseSim()
              : tool.time.control === 'resume'
                ? resume()
                : tool.time.control === 'speed' && tool.time.mult
                  ? setSpeed(tool.time.mult)
                  : Promise.resolve(false)
          void result.then((ok) =>
            setTemporarySandboxStatus(
              ok
                ? t('header.sandbox.toolApplied', { tool: toolName(tool) })
                : t('header.sandbox.toolFailed', { tool: toolName(tool) }),
            ),
          )
        } else if (tool.fire) {
          void sendCommand(tool.fire).then((outcome) => {
            if (outcome.applied) {
              countToolApply(tool.id)
              useTutorial.getState().noteTool(tool.id)
            }
            if (outcome.applied && tool.overlay) useSkyOverlay.getState().start(tool.overlay)
            setTemporarySandboxStatus(
              describeOutcome(outcome) ??
                (outcome.applied
                  ? t('header.sandbox.toolApplied', { tool: toolName(tool) })
                  : t('header.sandbox.toolFailed', { tool: toolName(tool) })),
            )
          })
        } else {
          handled = false
        }
        if (!handled) setTemporarySandboxStatus(null)
        return
      }
      setArmedTool((prev) => {
        const next = prev?.id === tool.id ? null : tool
        if (sandboxStatusTimer.current !== null) {
          window.clearTimeout(sandboxStatusTimer.current)
          sandboxStatusTimer.current = null
        }
        // The bar labels the held tool above its icon, so arming leaves the status line clear.
        setSandboxStatus(null)
        return next
      })
    },
    [pauseSim, resume, setSpeed, sendCommand, setTemporarySandboxStatus],
  )

  // Answering a prayer: look at the tribe and pick up the power that helps.
  const handleAnswerPrayer = useCallback(
    (prayer: PrayerInfo) => {
      useCameraFocus.getState().focusTile(prayer.x, prayer.y)
      const id = prayerTool(prayer.kind)
      const tool = toolById(id)
      if (!tool || armedTool?.id === tool.id) return
      onPickTool(tool)
    },
    [armedTool, onPickTool],
  )

  // A disaster has shown its sign: look at where it will strike and pick up the power that turns it aside.
  const handleOmen = useCallback(
    (omen: OmenInfo) => {
      noteOmenOpened(omen, useWorldStore.getState().world?.tick ?? 0)
      if (omen.radius > 0) useCameraFocus.getState().focusTile(omen.x, omen.y)
      const tool = toolById(OMEN_KINDS[omen.kind].tool)
      if (tool && armedTool?.id !== tool.id) onPickTool(tool)
    },
    [armedTool, onPickTool],
  )

  // After the last person dies: seed new people by hand, or start over.
  const handleSeedPeople = useCallback(() => {
    const tool = toolById('spawn5')
    if (tool && armedTool?.id !== tool.id) onPickTool(tool)
    setSandboxStatus(t('header.sandbox.seedHint'))
  }, [armedTool, onPickTool])
  const handleNewWorld = useMemo(
    () =>
      getWorldSource() === 'wasm'
        ? () => {
            void askConfirm({
              title: t('dialogs.newWorld.title'),
              body: t('dialogs.newWorld.body'),
              confirmLabel: t('dialogs.newWorld.confirm'),
            }).then((ok) => {
              if (!ok) return
              trackEvent('world_reset', undefined, { send_instantly: true })
              requestOwnWorldReset()
            })
          }
        : null,
    [],
  )
  // Or live through the same land again, knowing what happened to it.
  const ownSeed = getWorldSource() === 'wasm' ? readOwnWorldSeed() : null
  const handleSameWorld = useMemo(
    () =>
      ownSeed
        ? () => {
            void askConfirm({
              title: t('dialogs.sameLand.title'),
              body: t('dialogs.newWorld.body'),
              confirmLabel: t('panels.silent.retry'),
            }).then((ok) => {
              if (!ok) return
              trackEvent('world_reset', { same_land: true }, { send_instantly: true })
              requestOwnWorldReset(ownSeed)
            })
          }
        : null,
    [ownSeed],
  )

  // Pick up a dock tool by id while looking at a spot (the tribe card).
  const handlePickToolAt = useCallback(
    (toolId: string, at: { x: number; y: number }) => {
      useCameraFocus.getState().focusTile(at.x, at.y)
      const tool = toolById(toolId)
      if (tool && armedTool?.id !== tool.id) onPickTool(tool)
    },
    [armedTool, onPickTool],
  )

  const applyToolAt = useCallback(
    async (tool: SandboxTool, wx: number, wy: number, count?: number): Promise<string> => {
      const label = toolName(tool)
      const x = Math.round(wx)
      const y = Math.round(wy)
      setSandboxStatus(t('header.sandbox.toolAt', { tool: label, x, y }))
      const outcome = await sendCommand(tool.build!(x, y, brush, count))
      if (outcome.applied) {
        placementPulse()
        countToolApply(tool.id)
        useTutorial.getState().noteTool(tool.id)
        useOpeningGuide.getState().noteResult({ tool: tool.id, code: outcome.code, name: outcome.name })
      }
      const text =
        describeOutcome(outcome) ??
        (outcome.applied
          ? t('model.status.applied', { label, x, y })
          : t('model.status.failed', { label, reason: toolFailure(tool) }))
      setTemporarySandboxStatus(text)
      return text
    },
    [brush, sendCommand, setTemporarySandboxStatus],
  )

  const handleSandboxApply = useCallback(
    (wx: number, wy: number) => {
      if (!sandboxControlsEnabled || !armedTool) return
      useOpeningGuide.getState().noteAction()
      if (armedTool.id === 'follow') {
        // Following is the camera's business, not a world command: keep the nearest person in view.
        const person = nearestLivingPerson(useWorldStore.getState().world?.organisms ?? [], wx, wy, 4)
        if (!person) {
          setTemporarySandboxStatus(t('header.sandbox.followNobody'))
          return
        }
        useUIStore.getState().followOrg(person.id)
        countToolApply('follow')
        setTemporarySandboxStatus(t('model.status.following', { name: personName(person) }))
        return
      }
      if (armedTool.id === 'name') {
        const person = nearestLivingPerson(useWorldStore.getState().world?.organisms ?? [], wx, wy, 4)
        if (!person) {
          setTemporarySandboxStatus(t('header.sandbox.nameNobody'))
          return
        }
        useUIStore.getState().startRename(person.id)
        countToolApply('name')
        setTemporarySandboxStatus(t('model.status.naming', { name: personName(person) }))
        return
      }
      const pair = PAIR_TOOLS[armedTool.id]
      if (pair) {
        const first = pairFirstRef.current
        if (!first) {
          pairFirstRef.current = { x: wx, y: wy }
          setTemporarySandboxStatus(t(pair.next))
          return
        }
        pairFirstRef.current = null
        const pairId = armedTool.id
        void sendCommand(pair.build(first, { x: wx, y: wy })).then((outcome) => {
          if (outcome.applied) {
            countToolApply(pairId)
            useOpeningGuide.getState().noteResult({ tool: pairId, code: outcome.code, name: outcome.name })
          }
          setTemporarySandboxStatus(describeOutcome(outcome) ?? t(outcome.applied ? pair.done : pair.failed))
        })
        return
      }
      if (!armedTool.build) return
      void applyToolAt(armedTool, wx, wy, armedCount)
    },
    [armedTool, armedCount, sandboxControlsEnabled, applyToolAt, sendCommand, setTemporarySandboxStatus],
  )

  const handleUseToolAt = useCallback(
    async (toolId: string | null, at: { x: number; y: number }): Promise<string | null> => {
      useCameraFocus.getState().focusTile(at.x, at.y)
      const tool = toolById(toolId)
      if (!tool) return null
      if (!sandboxControlsEnabled || !tool.build || PAIR_TOOLS[tool.id]) {
        if (armedTool?.id !== tool.id) onPickTool(tool)
        return null
      }
      trackEvent('tool_pick', { tool: tool.id, kind: 'card', speed: null })
      return applyToolAt(tool, at.x, at.y)
    },
    [armedTool, applyToolAt, onPickTool, sandboxControlsEnabled],
  )

  const guideLineage = useCallback(
    async (lineage: string, strategy: LineageStrategy) => {
      if (!sandboxControlsEnabled) return false
      const ok = (
        await sendCommand({
          cmd: 'guide',
          lineage,
          strategy,
          duration_ticks: 7200,
        })
      ).applied
      setTemporarySandboxStatus(
        ok
          ? t('header.sandbox.guidanceSet', { strategy: t(GUIDANCE_LABEL[strategy]) })
          : t('header.sandbox.guidanceFailed'),
      )
      return ok
    },
    [sandboxControlsEnabled, sendCommand, setTemporarySandboxStatus],
  )

  const selectedOrgId = useUIStore((s) => s.selectedOrgId)
  const leftOpen = useUIStore((s) => s.leftOpen)
  const toggleLeft = useUIStore((s) => s.toggleLeft)
  const overlay = useUIStore((s) => s.overlay)
  const viewFlags = useUIStore((s) => s.viewFlags)
  const palette = viewFlags.colorBlind ? 'colorblind' : 'standard'
  const openDesktopSettings = useUIStore((s) => s.openDesktopSettings)

  useEffect(() => {
    if (window.thbDesktop?.platform === 'darwin') {
      document.body.classList.add('thb-desktop-mac')
      return () => document.body.classList.remove('thb-desktop-mac')
    }
  }, [])

  useEffect(() => {
    const desk = window.thbDesktop
    if (!desk) return
    return desk.on('menu:openSettings', () => openDesktopSettings())
  }, [openDesktopSettings])

  useEffect(() => {
    if (!desktop) return
    const applyVisibility = (visibility: 'minimized' | 'hidden' | 'restored') => {
      desktopWindowInactiveRef.current = isDesktopWindowInactive(visibility)
      const paused = shouldPauseDesktopRenderer(desktopPauseWhenHidden, visibility)
      setDesktopRendererPaused(paused)
      document.body.classList.toggle('thb-app-minimized', paused)
    }
    const currentVisibility =
      desktopWindowInactiveRef.current || document.visibilityState === 'hidden' ? 'hidden' : 'restored'
    applyVisibility(currentVisibility)
    const stopListening = desktop.on('app:visibility', applyVisibility)
    return () => {
      stopListening()
      document.body.classList.remove('thb-app-minimized')
    }
  }, [desktop, desktopPauseWhenHidden])

  useEffect(() => {
    function onKey(e: KeyboardEvent): void {
      const action = viewKeyAction(e)
      if (action !== 'previous' && action !== 'next') return
      const orgs = world?.organisms.filter((o) => o.alive)
      if (!orgs || orgs.length === 0) return
      e.preventDefault()
      const dir = action === 'previous' ? -1 : 1
      const currentIdx = selectedOrgId ? orgs.findIndex((o) => o.id === selectedOrgId) : -1
      const next = orgs[(currentIdx + dir + orgs.length) % orgs.length]
      if (next) {
        useUIStore.getState().selectOrg(next.id)
        useUIStore.getState().followOrg(next.id)
      }
    }
    document.addEventListener('keydown', onKey)
    return () => document.removeEventListener('keydown', onKey)
  }, [world, selectedOrgId])

  // Game keys: speeds, sound, the next prayer, the next tribe on the brink.
  const brinkIndex = useRef(0)
  useEffect(() => {
    const onGameKey = (event: KeyboardEvent) => {
      if (typingTarget(event.target)) return
      const action = gameKeyAction(event, sandboxControlsEnabled)
      if (!action || (event.repeat && action.kind !== 'brush')) return
      if (action.kind === 'brush' && mapOwnsZoomKeys(event.target)) return
      event.preventDefault()
      if (action.kind === 'speed') {
        const tool = toolById(action.tool)
        if (tool) onPickTool(tool)
      } else if (action.kind === 'brush') {
        adjustArmed(action.delta)
      } else if (action.kind === 'help') {
        setHotkeysOpen((open) => !open)
      } else if (action.kind === 'mute') {
        setTemporarySandboxStatus(toggleSound() ? t('header.soundOn') : t('header.soundOff'))
      } else if (action.kind === 'prayer') {
        const prayers = world?.prayers ?? []
        const first = prayerRows(prayers, world?.tick ?? 0)[0]
        if (first) handleAnswerPrayer(first.prayer)
        else setTemporarySandboxStatus(t('header.sandbox.noOnePraying'))
      } else {
        const perils = [...(world?.tribes_in_peril ?? [])].sort((a, b) => a.population - b.population)
        if (!world || perils.length === 0) {
          setTemporarySandboxStatus(t('header.sandbox.noTribeBrink'))
          return
        }
        const peril = perils[brinkIndex.current++ % perils.length]!
        useUIStore.getState().setFocus(`lineage:${peril.lineage_id}`)
        const home = tribeHome(world, peril.lineage_id)
        if (home) useCameraFocus.getState().focusTile(Math.round(home.x), Math.round(home.y))
      }
    }
    window.addEventListener('keydown', onGameKey)
    return () => window.removeEventListener('keydown', onGameKey)
  }, [onPickTool, adjustArmed, sandboxControlsEnabled, world, handleAnswerPrayer, setTemporarySandboxStatus])

  const runScenario = useCallback(
    (preset: ScenarioPreset, width: number, height: number) => {
      const steps = preset.steps(width, height)
      trackEvent('scenario_start', { scenario: preset.id })
      const title = t(preset.title)
      setTemporarySandboxStatus(t('model.scenarios.starting', { title }))
      void (async () => {
        let worked = 0
        for (const step of steps) {
          if ((await sendCommand(step)).applied) worked += 1
        }
        setTemporarySandboxStatus(
          worked === steps.length
            ? t('model.scenarios.inWorld', { title })
            : t('model.scenarios.partial', { title, worked, total: steps.length }),
        )
      })()
    },
    [sendCommand, setTemporarySandboxStatus],
  )

  useEffect(() => {
    const togglePlayback = (event: KeyboardEvent) => {
      if (!sandboxControlsEnabled) return
      if (event.code !== 'Space' || event.repeat || event.ctrlKey || event.metaKey || event.altKey) return
      if (!(event.target instanceof HTMLElement) || !event.target.classList.contains('map2d-world')) return
      event.preventDefault()
      onPickTool({
        id: 'keyboard-playback',
        // The status line names the tool, so the label is in the player's language (the time control's words).
        label: t(runtimeState.paused ? 'dock.time.play' : 'dock.time.pause'),
        icon: '',
        mode: 'instant',
        time: { control: runtimeState.paused ? 'resume' : 'pause' },
      })
    }
    window.addEventListener('keydown', togglePlayback)
    return () => window.removeEventListener('keydown', togglePlayback)
  }, [onPickTool, runtimeState.paused, sandboxControlsEnabled])

  useEffect(() => {
    const clearTool = (event: KeyboardEvent) => {
      if (event.key === 'Escape' && !escapeHandledElsewhere(event, hotkeysOpen)) {
        setArmedTool(null)
        setTemporarySandboxStatus(null)
        // Esc also leaves photo mode, which hides every other way out.
        const ui = useUIStore.getState()
        if (ui.viewFlags.photoMode) ui.setViewFlag('photoMode', false)
      }
    }
    window.addEventListener('keydown', clearTool)
    return () => window.removeEventListener('keydown', clearTool)
  }, [hotkeysOpen, setTemporarySandboxStatus])

  useEffect(() => {
    // A right-click on the map puts the held tool down, as Esc does, without the browser's menu.
    const putToolDown = (event: MouseEvent) => {
      if (!rightClickDisarms(event.target, armedTool !== null)) return
      event.preventDefault()
      setArmedTool(null)
      setTemporarySandboxStatus(null)
    }
    window.addEventListener('contextmenu', putToolDown)
    return () => window.removeEventListener('contextmenu', putToolDown)
  }, [armedTool, setTemporarySandboxStatus])

  useEffect(() => {
    // H toggles immersive mode (hides panels + bottom dock). Matches
    // the observation-mode option in the command palette.
    function onKey(e: KeyboardEvent): void {
      if (viewKeyAction(e) !== 'hide') return
      const ui = useUIStore.getState()
      ui.setViewFlag('hideUI', !ui.viewFlags.hideUI)
    }
    document.addEventListener('keydown', onKey)
    return () => document.removeEventListener('keydown', onKey)
  }, [])

  useEffect(() => {
    if (!world) return
    const reconciledSelection = reconcileViewerSelection(selectedOrgId, world)
    if (reconciledSelection !== selectedOrgId) {
      useUIStore.getState().selectOrg(reconciledSelection)
    }
  }, [world, selectedOrgId])

  useFollowEndsAtDeath(world)

  // A focused tribe that dies out would leave every living person dimmed and no tribe card to leave it by.
  const focus = useUIStore((s) => s.focus)
  useEffect(() => {
    if (!world) return
    const reconciled = reconcileFocus(focus, world)
    if (reconciled !== focus) useUIStore.getState().setFocus(reconciled)
  }, [world, focus])

  // Optionally stop the clock when a chosen change happens: a tribe on the brink, a new era, a war,
  // a famine or a tribe dying out. The first look only learns what is already true, so loading a
  // save never pauses for it.
  const changeWatch = useRef<ChangeWatch | null>(null)
  useEffect(() => {
    if (!world) return
    const { hits, watch } = watchChanges(changeWatch.current, world)
    changeWatch.current = watch
    const pauseOn = useUIStore.getState().pauseOn
    const reasons = hits.filter((h) => pauseOn[h.trigger]).map((h) => changeReason(h))
    if (reasons.length > 0) {
      pauseSim()
      setTemporarySandboxStatus(t('model.status.pausedFor', { reasons: reasons.join('; ') }))
    }
  }, [world, pauseSim, setTemporarySandboxStatus])

  useEffect(() => {
    if (world) watchGifts(world)
  }, [world])

  const headlineSeenTickRef = useRef<number | null>(null)
  useEffect(() => {
    if (!world?.headlines) return
    const picked = pickNewHeadline(headlineSeenTickRef.current, world.headlines)
    headlineSeenTickRef.current = picked.seenTick
    const desk = window.thbDesktop
    if (!desk || !picked.headline) return
    if (document.visibilityState !== 'visible' || desktopWindowInactiveRef.current) {
      void desk.app.notify({ title: 'The Human Box', body: picked.headline.text })
    }
  }, [world?.headlines])

  useEffect(() => {
    const steam = window.thbDesktop?.distribution === 'steam' ? window.thbDesktop.steam : undefined
    if (!steam) return
    const sync = createSteamAchievementSync((name) => steam.unlockAchievement(name))
    const check = () => {
      const w = useWorldStore.getState().world
      if (w) sync(achievementsFor(w))
    }
    const timer = setInterval(check, STEAM_ACHIEVEMENT_CHECK_MS)
    return () => clearInterval(timer)
  }, [])

  // What the session summary reports about the world when the player leaves.
  const runtimeRef = useRef(runtimeState)
  runtimeRef.current = runtimeState
  useEffect(() => {
    setWorldSummary(() => {
      const w = useWorldStore.getState().world
      if (!w) return null
      const alive = w.organisms.filter((o) => o.alive)
      return {
        tick: w.tick,
        world_years: Math.floor(w.tick / YEAR_TICKS),
        alive: alive.length,
        tribes: new Set(alive.map((o) => o.lineage_id)).size,
        settlements: w.settlements?.length ?? 0,
        achievements_unlocked: achievementsFor(w).filter((a) => a.unlocked).length,
        paused: runtimeRef.current.paused,
        speed: runtimeRef.current.speed,
      }
    })
    return () => setWorldSummary(null)
  }, [])

  const splashHiddenRef = useRef(false)
  useEffect(() => {
    if (desktopStartupPending) return
    if ((!world && !localStartupFailed) || splashHiddenRef.current) return
    splashHiddenRef.current = true
    window.dispatchEvent(new Event('thb-world-ready'))
    if (world) {
      trackEvent('world_first_loaded', {
        tick: world.tick,
        alive: world.organisms.filter((o) => o.alive).length,
        load_ms: Math.round(performance.now()),
      })
    }
  }, [desktopStartupPending, localStartupFailed, world])

  useEffect(() => {
    if (viewFlags.photoMode) document.body.classList.add('thb-photo-mode')
    else document.body.classList.remove('thb-photo-mode')
    return () => {
      document.body.classList.remove('thb-photo-mode')
    }
  }, [viewFlags.photoMode])

  useEffect(() => {
    if (viewFlags.colorBlind) document.body.classList.add('thb-colorblind')
    else document.body.classList.remove('thb-colorblind')
    return () => {
      document.body.classList.remove('thb-colorblind')
    }
  }, [viewFlags.colorBlind])

  const selectedOrg = selectedOrgId ? (world?.organisms.find((o) => o.id === selectedOrgId) ?? null) : null

  const orgList = world?.organisms
  const sickOrgs = useMemo(
    () => (orgList ? orgList.filter((o) => o.alive && o.infection > 0.15).length : 0),
    [orgList],
  )

  const liveOrgs = useMemo(() => orgList?.filter((o) => o.alive) ?? [], [orgList])
  const deadOrgs = useMemo(() => orgList?.filter((o) => !o.alive) ?? [], [orgList])

  const liveOrgsRef = useRef<OrganismState[]>([])
  useEffect(() => {
    liveOrgsRef.current = liveOrgs
  }, [liveOrgs])
  useEffect(() => {
    if (!viewFlags.randomTour) return
    const tick = () => {
      const pool = liveOrgsRef.current
      if (pool.length === 0) return
      const pick = pool[Math.floor(Math.random() * pool.length)]
      noteTourPick(pick.id)
      useUIStore.getState().tourTo(pick.id)
    }
    tick()
    const id = window.setInterval(tick, 8000)
    return () => window.clearInterval(id)
  }, [viewFlags.randomTour])

  const lineages = useMemo(() => {
    const result: Record<string, { count: number; minGen: number; maxGen: number; orgs: OrganismState[] }> =
      {}
    if (!world) return result
    for (const org of liveOrgs) {
      if (!result[org.lineage_id]) {
        result[org.lineage_id] = { count: 0, minGen: org.generation, maxGen: org.generation, orgs: [] }
      }
      result[org.lineage_id].count++
      result[org.lineage_id].orgs.push(org)
      result[org.lineage_id].minGen = Math.min(result[org.lineage_id].minGen, org.generation)
      result[org.lineage_id].maxGen = Math.max(result[org.lineage_id].maxGen, org.generation)
    }
    return result
  }, [world, liveOrgs])

  return (
    <SimulationDataProvider value={simulationData}>
      <div className="app">
        <AppHeader
          world={world ?? null}
          connected={connected}
          sickOrgs={sickOrgs}
          livePopulation={liveOrgs.length}
          onAnswerPrayer={handleAnswerPrayer}
          onOmen={handleOmen}
          worldActions={worldActions}
        />
        <HeadlineTicker world={world ?? null} enabled={viewFlags.headlineTicker} />

        <DesktopDownloadToast />
        <StarToast world={world ?? null} startMode={startMode} />
        <ShareToast />
        <WordSplitToast world={world ?? null} />
        <FamineWarningToast world={world ?? null} />
        <Farewells speed={runtimeState.speed} />
        <CommandPalette />
        <PhotoModeExit />
        <ConfirmHost />
        <WorldSilent
          world={world ?? null}
          onSeed={handleSeedPeople}
          onNewWorld={handleNewWorld}
          onSameWorld={handleSameWorld}
          seed={ownSeed}
        />

        <main className="main" data-tour="world-canvas">
          {world ? (
            <div className="layout">
              {leftOpen && <div className="panel-overlay panel-overlay-left" onClick={toggleLeft} />}
              <aside className={clsx('panel', 'panel-left', leftOpen && 'open')}>
                {leftOpen && (
                  // Keyed by palette: these bake lineage colours in at
                  // render, so the colourblind toggle remounts them.
                  <Fragment key={palette}>
                    <WorldPanel world={world} />
                  </Fragment>
                )}
              </aside>

              {currentScene ? (
                <Suspense fallback={null}>
                  <SceneView world={world} />
                </Suspense>
              ) : (
                <Suspense fallback={<WorldViewPending />}>
                  <WorldView
                    world={world}
                    interp={interp}
                    rendererPaused={desktopRendererPaused || pauseForPhoneSheet}
                    sandboxArmed={sandboxControlsEnabled && !!armedTool}
                    sandboxLabel={armedTool ? toolName(armedTool) : null}
                    sandboxIcon={armedTool?.icon}
                    sandboxId={armedTool?.id}
                    sandboxRadius={(() => {
                      const preview = armedTool?.build?.(0, 0, brush, armedCount)
                      return preview ? commandReach(preview) : 0
                    })()}
                    sandboxDragPlaces={sandboxControlsEnabled && canPlaceAlongDrag(armedTool)}
                    sandboxBrush={brush}
                    onSandboxApply={handleSandboxApply}
                    onPrayerClick={openPrayerOnMap}
                  />
                </Suspense>
              )}

              {!currentScene && !viewFlags.hideUI && (
                <TribeCard
                  world={world}
                  onAnswer={(prayer) =>
                    handleUseToolAt(prayerTool(prayer.kind), { x: prayer.x, y: prayer.y })
                  }
                  onTool={handleUseToolAt}
                  onRename={(lineage, name) =>
                    sendCommand({ cmd: 'rename_tribe', lineage, name }).then((outcome) => outcome.applied)
                  }
                  onTeach={(lineage) =>
                    sendCommand({ cmd: 'teach', lineage }).then((outcome) => {
                      const said =
                        describeOutcome(outcome) ??
                        t(outcome.applied ? 'header.sandbox.taughtSecret' : 'header.sandbox.cannotTeach')
                      setTemporarySandboxStatus(said)
                      return said
                    })
                  }
                  onGift={(lineage, gift) =>
                    givingGift(lineage, gift, () => sendCommand({ cmd: 'choose_gift', lineage, gift }))
                  }
                />
              )}

              <RightPanel
                key={palette}
                world={world}
                liveOrgs={liveOrgs}
                deadOrgs={deadOrgs}
                selectedOrg={selectedOrg}
              />
            </div>
          ) : (
            <StartupScreen
              failed={localStartupFailed}
              unsupported={localStartupFailed && localSaveStatus.code === 'wasm_unavailable'}
              desktop={!!desktop}
              detail={localStartupFailed ? localSaveStatus.message : undefined}
            />
          )}
        </main>
        {localWorldCrashed && localSaveStatus.phase === 'error' && (
          <WorldCrashedNotice detail={localSaveStatus.message} />
        )}

        {canFindTool && (
          <WorldToolSearch open={toolSearchOpen} onClose={closeToolSearch} onPick={onPickTool} />
        )}
        {world && sandboxControlsEnabled && !viewFlags.hideUI && (
          <SandboxToolbar
            armedToolId={armedTool?.id ?? null}
            armedToolLabel={armedTool?.label ?? null}
            brush={brush}
            status={sandboxStatus}
            runtimePaused={runtimeState.paused}
            runtimeSpeed={runtimeState.speed}
            activeOverlay={overlay}
            activeViewFlags={{
              territory: viewFlags.territory,
              history: viewFlags.history,
              names: viewFlags.names,
              thoughts: viewFlags.thoughts,
              animals: viewFlags.animals,
              grid: viewFlags.grid,
              tradeRoutes: viewFlags.tradeRoutes,
            }}
            onBrush={setBrush}
            count={armedCount}
            onCount={setArmedCount}
            onPick={onPickTool}
            onClearArmed={() => {
              setArmedTool(null)
              setTemporarySandboxStatus(null)
            }}
            onClearView={() => {
              const ui = useUIStore.getState()
              ui.setOverlay(null)
              ui.setTerritoryView(false)
              ui.setViewFlag('history', false)
              setTemporarySandboxStatus(t('header.sandbox.layersCleared'))
            }}
          />
        )}

        {world && (
          <ModalRouter
            world={world}
            lineages={lineages}
            onGuide={sandboxControlsEnabled ? guideLineage : undefined}
          />
        )}
        {showScenarios && isLocalWebWorld && sandboxControlsEnabled && world && (
          <Suspense fallback={null}>
            <ScenariosModal
              onStart={(preset) => runScenario(preset, world.grid.width, world.grid.height)}
              onClose={closeScenarios}
            />
          </Suspense>
        )}

        {hotkeysOpen && <HotkeyHelp onClose={() => setHotkeysOpen(false)} />}

        {world && <WelcomeModal />}
        <FirstLook world={world ?? null} resumed={startMode === 'resume'} />
        <OpeningGuide
          world={world ?? null}
          armedToolId={armedTool?.id ?? null}
          onPickTool={sandboxControlsEnabled ? onPickTool : undefined}
        />
        <ReturnHint
          world={world ?? null}
          resumed={startMode === 'resume'}
          onPickToolAt={sandboxControlsEnabled ? handlePickToolAt : undefined}
        />
        {sandboxControlsEnabled && (
          <TutorialGuide world={world ?? null} armedToolId={armedTool?.id ?? null} onPickTool={onPickTool} />
        )}
        <UpdateToast />
        <PrayerHint world={world ?? null} onAnswer={handleAnswerPrayer} />
        <FirstNudge world={world ?? null} />
        <DesktopUpdateToast />
      </div>
    </SimulationDataProvider>
  )
}

export default App
