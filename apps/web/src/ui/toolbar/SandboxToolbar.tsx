import { ToolSprite } from './ToolSprite'
import { Tooltip } from './Tooltip'
import { TimeControl } from './TimeControl'
import { firesOnPick, toolHowTo, toolName, toolTip } from './tool-tips'
import {
  memo,
  useCallback,
  useEffect,
  useLayoutEffect,
  useRef,
  useState,
  useSyncExternalStore,
  type CSSProperties,
} from 'react'
import { registryVersion, subscribeRegistry } from '../../simulation/actions/registry'
import { createPortal } from 'react-dom'
import { useWorldStore } from '../../state/worldStore'
import { useUIStore } from '../../state/store'
import clsx from 'clsx'
import {
  toolById,
  commandReach,
  reachesArea,
  usesBrush,
  isSandboxViewControlActive,
  rollRandomEvent,
  type SandboxTool,
  type SandboxViewFlag,
} from '../../simulation/sandbox'
import {
  BRUSH_SIZES,
  LARGE_BRUSH_SIZES,
  isLargeBrush,
  nextBrush,
  DOCK_TABS,
  groupLabel,
  groupsFor,
  markNewToolsSeen,
  readRememberedGroups,
  readSeenNewTools,
  rememberGroup,
  resolveGroup,
  resolveTab,
  tabLabel,
  toolPlace,
  unseenNewTools,
  unseenNewToolsInGroup,
} from './dock-tabs'
import { hotkeysFor, toolForHotkey } from './tool-hotkeys'
import { typingTarget } from '../../game/model/shortcuts'
import { formatNumber, t } from '../../i18n'
import { takeTutorialHandoff } from '../../state/tutorial'
import { openingHides, useOpeningGuide } from '../../state/opening-guide'
import { DOCK_TAB_STORAGE_KEY } from '../../shared/empty-world'
import { useIsPhoneSheetViewport } from '../../shared/hooks/useIsPhoneSheetViewport'

interface Props {
  armedToolId: string | null
  armedToolLabel?: string | null
  brush: number
  status?: string | null
  runtimePaused?: boolean
  runtimeSpeed?: number
  activeOverlay?: string | null
  activeViewFlags?: Partial<Record<SandboxViewFlag, boolean>>
  onBrush: (n: number) => void
  count?: number
  onCount?: (n: number) => void
  onPick: (tool: SandboxTool) => void
  onClearArmed: () => void
  onClearView?: () => void
}

function readInitialTab(): string {
  if (typeof window === 'undefined') return DOCK_TABS[0].id
  try {
    return resolveTab(window.localStorage.getItem(DOCK_TAB_STORAGE_KEY))
  } catch {
    // Storage can be unavailable in private or locked-down browser contexts.
    return DOCK_TABS[0].id
  }
}

function TipCard({ title, body, how }: { title: string; body?: string; how?: string }) {
  return (
    <span className="tip-card">
      <span className="tip-title">{title}</span>
      {body && <span className="tip-body">{body}</span>}
      {how && <span className="tip-how">{how}</span>}
    </span>
  )
}

const SIZE_DISCS = [4, 6, 8, 10, 12, 14]

function discRows(size: number): number[] {
  const r = size / 2
  return Array.from({ length: size }, (_, row) => {
    const dy = row + 0.5 - r
    return Math.max(2, 2 * Math.round(Math.sqrt(Math.max(0, r * r - dy * dy))))
  })
}

function PixelDisc({ size }: { size: number }) {
  const rows = discRows(size)
  return (
    <svg
      className="dock-size-disc"
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      shapeRendering="crispEdges"
      aria-hidden="true"
    >
      {rows.map((w, row) => (
        <rect key={row} x={(size - w) / 2} y={row} width={w} height={1} />
      ))}
    </svg>
  )
}

const SIZE_RINGS = [8, 10, 12, 14, 16]

function PixelRing({ size }: { size: number }) {
  const rows = discRows(size)
  const inner = discRows(size - 4)
  return (
    <svg
      className="dock-size-disc"
      width={size}
      height={size}
      viewBox={`0 0 ${size} ${size}`}
      shapeRendering="crispEdges"
      aria-hidden="true"
    >
      {rows.map((w, row) => {
        const hole = row >= 2 && row < size - 2 ? inner[row - 2] : 0
        if (!hole) return <rect key={row} x={(size - w) / 2} y={row} width={w} height={1} />
        const side = (w - hole) / 2
        return (
          <g key={row}>
            <rect x={(size - w) / 2} y={row} width={side} height={1} />
            <rect x={(size + hole) / 2} y={row} width={side} height={1} />
          </g>
        )
      })}
    </svg>
  )
}

const COUNT_PICKS = [2, 5, 10, 20, 50]

function countText(slot: NonNullable<SandboxTool['count']>, count: number): string {
  return t(slot.text ?? 'dock.count.generic', { count })
}

function CountControl({
  slot,
  value,
  onChange,
}: {
  slot: NonNullable<SandboxTool['count']>
  value: number
  onChange: (count: number) => void
}) {
  const picks = COUNT_PICKS.filter((p) => p >= slot.min && p <= slot.max)
  return (
    <div className="dock-size dock-count" role="group" aria-label={t('dock.aria.count')}>
      <button
        type="button"
        className="dock-size-nudge ph-no-rageclick"
        aria-label={t('dock.aria.fewer')}
        disabled={value <= slot.min}
        onClick={() => onChange(value - 1)}
      >
        −
      </button>
      <output className="dock-count-value" aria-live="polite" title={countText(slot, value)}>
        {formatNumber(value)}
      </output>
      <button
        type="button"
        className="dock-size-nudge ph-no-rageclick"
        aria-label={t('dock.aria.more')}
        disabled={value >= slot.max}
        onClick={() => onChange(value + 1)}
      >
        +
      </button>
      {picks.map((p) => (
        <button
          key={p}
          type="button"
          className={clsx('dock-size-step dock-count-pick', p === value && 'active')}
          title={countText(slot, p)}
          aria-label={countText(slot, p)}
          aria-pressed={p === value}
          onClick={() => onChange(p)}
        >
          {formatNumber(p)}
        </button>
      ))}
    </div>
  )
}

function sizeTitle(tool: SandboxTool | undefined, size: number, value: number): string {
  const label = t('dock.aria.brushSize', { size })
  const built = tool?.build?.(0, 0, value)
  if (!built || !reachesArea(built)) return label
  return `${label} · ${t('dock.how.reachTiles', { tiles: Math.round(commandReach(built)) })}`
}

/**
 * Scrolls the nearest scrolling line that holds `el` just far enough to show it: sideways along the bar, and up
 * or down in the phone's sheet, where the tools are a grid that scrolls.
 */
function revealInLine(el: HTMLElement) {
  for (
    let line = el.parentElement;
    line && !line.classList.contains('sandbox-bar');
    line = line.parentElement
  ) {
    const wide = line.scrollWidth > line.clientWidth
    // A line that only clips its overflow (the bar's own lines, around the dot under a word) does not scroll.
    const tall = line.scrollHeight > line.clientHeight && /auto|scroll/.test(getComputedStyle(line).overflowY)
    if (!wide && !tall) continue
    const a = el.getBoundingClientRect()
    const b = line.getBoundingClientRect()
    if (wide) {
      if (a.left < b.left) line.scrollLeft -= b.left - a.left + 8
      else if (a.right > b.right) line.scrollLeft += a.right - b.right + 8
    }
    if (tall) {
      if (a.top < b.top) line.scrollTop -= b.top - a.top + 8
      else if (a.bottom > b.bottom) line.scrollTop += a.bottom - b.bottom + 8
    }
    return
  }
}

interface DockTileProps {
  tool: SandboxTool
  active: boolean
  flashed: boolean
  hotkey: string | undefined
  body: string
  how: string
  /** The tool's name shown under its icon (a setting). */
  showName: boolean
  /** The tool the opening suggests: it glows while the rest of the bar waits. */
  suggested: boolean
  onPick: (tool: SandboxTool) => void
}

/** Widest the tap-again prompt grows, and how far it keeps from the window's edges. */
const CONFIRM_MAX_W = 240
const EDGE_PAD = 8

/** The name of a world tool tapped once, over its tile, asking for the tap that starts it. */
function TapAgain({ anchor, name }: { anchor: HTMLElement; name: string }) {
  const rect = anchor.getBoundingClientRect()
  // Kept inside the window like the tooltips, so a tool at the end of the bar still shows its name.
  const half = CONFIRM_MAX_W / 2
  const left = Math.min(
    Math.max(rect.left + rect.width / 2, half + EDGE_PAD),
    window.innerWidth - half - EDGE_PAD,
  )
  return createPortal(
    <span
      className="dock-tile-confirm"
      role="status"
      style={{ left, top: rect.top - 8, maxWidth: CONFIRM_MAX_W }}
    >
      {t('dock.tapAgain', { tool: name })}
    </span>,
    document.body,
  )
}

/** How long a first tap on touch waits for the second that confirms it. */
const TOUCH_CONFIRM_MS = 3000

/**
 * One tool on the bar: its icon, no frame. Memoized: a pick re-renders the bar to flash its tool,
 * and only that tool's props change, so the others (each with its tooltip and sprite) are not
 * reconciled again.
 */
const DockTile = memo(function DockTile({
  tool,
  active,
  flashed,
  hotkey,
  body,
  how,
  showName,
  suggested,
  onPick,
}: DockTileProps) {
  const lastPointer = useRef<string>('mouse')
  const button = useRef<HTMLButtonElement>(null)
  const [confirming, setConfirming] = useState(false)
  useEffect(() => {
    if (!confirming) return
    const timer = window.setTimeout(() => setConfirming(false), TOUCH_CONFIRM_MS)
    return () => window.clearTimeout(timer)
  }, [confirming])
  const name = toolName(tool)
  return (
    <Tooltip tip={<TipCard title={name} body={body} how={how} />}>
      <button
        ref={button}
        type="button"
        className={clsx(
          'dock-tile',
          active && 'active',
          flashed && 'flash',
          showName && 'named',
          confirming && 'confirming',
          suggested && 'suggested',
        )}
        data-tool={tool.id}
        aria-label={name}
        aria-keyshortcuts={hotkey}
        aria-pressed={active}
        onPointerDown={(e) => {
          lastPointer.current = e.pointerType
        }}
        onClick={() => {
          // A tap fires a world tool only once its name has been seen: the first tap names it.
          if (lastPointer.current !== 'mouse' && firesOnPick(tool) && !confirming) {
            setConfirming(true)
            return
          }
          setConfirming(false)
          onPick(tool)
        }}
      >
        <ToolSprite icon={tool.icon} size={26} />
        {showName && <span className="dock-tile-name">{name}</span>}
        {confirming && button.current && <TapAgain anchor={button.current} name={name} />}
      </button>
    </Tooltip>
  )
})

export function SandboxToolbar({
  armedToolId,
  armedToolLabel,
  brush,
  status,
  runtimePaused = false,
  runtimeSpeed = 1,
  activeOverlay = null,
  activeViewFlags = {},
  onBrush,
  count,
  onCount,
  onPick,
  onClearArmed,
}: Props) {
  useSyncExternalStore(subscribeRegistry, registryVersion, registryVersion)
  const [largeChoice, setLargeChoice] = useState<boolean | null>(null)
  const [seenBrush, setSeenBrush] = useState(brush)
  if (seenBrush !== brush) {
    setSeenBrush(brush)
    setLargeChoice(null)
  }
  const [savedTabId, setTabId] = useState(readInitialTab)
  const tabId = DOCK_TABS.some((tab) => tab.id === savedTabId) ? savedTabId : DOCK_TABS[0].id
  const locked = useOpeningGuide((st) => openingHides(st.beat, 'powers'))
  const [speedHint, setSpeedHint] = useState(false)
  useEffect(() => {
    if (!locked && takeTutorialHandoff()) setSpeedHint(true)
  }, [locked])
  useEffect(() => {
    if (!speedHint) return
    if (runtimeSpeed !== 1 || armedToolId || status) {
      setSpeedHint(false)
      return
    }
    const timer = window.setTimeout(() => setSpeedHint(false), 12000)
    return () => window.clearTimeout(timer)
  }, [speedHint, runtimeSpeed, armedToolId, status])
  const suggested = useOpeningGuide((st) => st.suggested)
  const [remembered, setRemembered] = useState(readRememberedGroups)
  // The group the opening opened to show the tool it suggests: shown, never remembered, until the player picks a
  // tab or a group themselves.
  const [shownGroup, setShownGroup] = useState<{ tab: string; group: string } | null>(null)
  const groupId = shownGroup?.tab === tabId ? shownGroup.group : resolveGroup(tabId, remembered[tabId])
  const [seenNew, setSeenNew] = useState(() => markNewToolsSeen(groupId, readSeenNewTools()))
  // Toasts sit above the bar, and its height depends on the viewport, so publish it as a CSS
  // variable instead of hard-coding a guess in three stylesheets.
  const barRef = useRef<HTMLElement>(null)
  useLayoutEffect(() => {
    const el = barRef.current
    if (!el) return
    const publish = () => document.documentElement.style.setProperty('--dock-h', `${el.offsetHeight}px`)
    publish()
    const obs = new ResizeObserver(publish)
    obs.observe(el)
    return () => {
      obs.disconnect()
      document.documentElement.style.removeProperty('--dock-h')
    }
  }, [])
  // On a phone the bar is one row (the held tool and the time control), and the categories, groups and tools
  // open above it as a sheet of large, named tiles.
  const phone = useIsPhoneSheetViewport()
  const [sheetWanted, setSheetOpen] = useState(false)
  const sheetOpen = phone && sheetWanted && !locked
  useEffect(() => {
    if (!sheetOpen) return
    const onPointerDown = (event: PointerEvent) => {
      if (event.target instanceof Node && !barRef.current?.contains(event.target)) setSheetOpen(false)
    }
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === 'Escape') setSheetOpen(false)
    }
    document.addEventListener('pointerdown', onPointerDown, true)
    document.addEventListener('keydown', onKeyDown)
    return () => {
      document.removeEventListener('pointerdown', onPointerDown, true)
      document.removeEventListener('keydown', onKeyDown)
    }
  }, [sheetOpen])
  const groups = groupsFor(tabId)
  const group = groups.find((g) => g.id === groupId) ?? groups[0]
  const worldGrid = useWorldStore((s) => s.world?.grid)
  const faithCosts = useWorldStore((s) => s.world?.faith?.costs)
  const weather = useWorldStore((s) => s.world?.weather?.kind)
  const drought = useWorldStore((s) => s.world?.drought ?? false)
  const [flashId, setFlashId] = useState<string | null>(null)
  const flashTimer = useRef<number | undefined>(undefined)
  useEffect(() => () => window.clearTimeout(flashTimer.current), [])
  const isViewActive = (tool: SandboxTool) =>
    isSandboxViewControlActive(tool.view, activeOverlay, activeViewFlags)
  // Weather and drought are states of the world, so their tools light up
  // while that state holds, and clicking a lit one switches it off.
  const isStateActive = (tool: SandboxTool) =>
    (tool.id === 'rain' && weather === 'rain') ||
    (tool.id === 'storm' && weather === 'storm') ||
    (tool.id === 'snow_weather' && weather === 'snow') ||
    (tool.id === 'fog' && weather === 'fog') ||
    (tool.id === 'drought_on' && drought)
  const engaged = (tools: readonly SandboxTool[]) =>
    tools.some((t) => armedToolId === t.id || isViewActive(t))
  const tabEngaged = (id: string) => engaged(groupsFor(id).flatMap((c) => c.tools))

  const openGroup = (tab: string, id: string) => {
    setShownGroup(null)
    setSeenNew((seen) => markNewToolsSeen(id, seen))
    setRemembered((prev) => (prev[tab] === id ? prev : rememberGroup(prev, tab, id)))
  }
  // The tool the opening suggests is on the open row, wherever the player left the bar. Neither the tab nor the
  // group is saved: the player has not chosen them.
  useEffect(() => {
    const place = suggested ? toolPlace(suggested) : null
    if (!place) return
    setTabId(place.tab)
    setShownGroup(place)
  }, [suggested])
  const selectTab = (id: string) => {
    setSpeedHint(false)
    setTabId(id)
    openGroup(id, resolveGroup(id, remembered[id]))
    try {
      window.localStorage.setItem(DOCK_TAB_STORAGE_KEY, id)
    } catch {
      // The toolbar still works when browser storage is unavailable.
    }
  }
  const pickTool = (picked: SandboxTool) => {
    if (armedToolId === picked.id) return onClearArmed()
    // The dice roll a new random event, at a new spot, every time they are picked.
    let tool = picked
    if (picked.id === 'dice') {
      if (!worldGrid) return
      tool = { ...picked, fire: rollRandomEvent(worldGrid.width, worldGrid.height) }
    }
    if (tool.mode === 'instant') {
      // Instant tools fire straight away; a flash shows the click landed.
      setFlashId(tool.id)
      window.clearTimeout(flashTimer.current)
      flashTimer.current = window.setTimeout(() => setFlashId((id) => (id === tool.id ? null : id)), 450)
      if (isStateActive(tool)) {
        const off: SandboxTool =
          tool.id === 'drought_on'
            ? { ...tool, fire: { cmd: 'drought', active: false } }
            : { ...tool, fire: { cmd: 'weather', kind: 'clear' } }
        return onPick(off)
      }
    }
    // A tool picked up for the map needs the map, so the phone's sheet gets out of its way.
    if (tool.mode === 'point' && !tool.view) setSheetOpen(false)
    onPick(tool)
  }

  // Q to G pick the first ten tools of the open group, the ones on the bar.
  const rowTools = group?.tools ?? []
  const hotkeys = hotkeysFor(rowTools)
  useEffect(() => {
    const onHotkey = (event: KeyboardEvent) => {
      if (
        event.metaKey ||
        event.ctrlKey ||
        event.altKey ||
        event.repeat ||
        event.isComposing ||
        locked ||
        typingTarget(event.target)
      )
        return
      const tool = toolForHotkey(rowTools, event.key)
      if (!tool) return
      event.preventDefault()
      pickTool(tool)
    }
    window.addEventListener('keydown', onHotkey)
    return () => window.removeEventListener('keydown', onHotkey)
  })

  // The tiles are memoized, so they get one pick function that never changes and calls this render's pick.
  const pickRef = useRef(pickTool)
  useLayoutEffect(() => {
    pickRef.current = pickTool
  })
  const pickStable = useCallback((tool: SandboxTool) => pickRef.current(tool), [])

  const armedTool = armedToolId ? toolById(armedToolId) : undefined
  const heldName = armedTool ? toolName(armedTool) : (armedToolLabel ?? undefined)

  // The held tool's name sits above its icon; it follows the icon as the row scrolls, stays inside
  // the bar over a tool near either end, and sits at the bar's left end when the tool is in another
  // group or scrolled out of sight. The row also fades at an edge with more tools past it.
  const toolsRef = useRef<HTMLDivElement>(null)
  const heldRef = useRef<HTMLDivElement>(null)
  const [heldX, setHeldX] = useState<number | null>(null)
  const [edges, setEdges] = useState({ before: false, after: false })
  const measureRow = useCallback(() => {
    const bar = barRef.current
    const row = toolsRef.current
    if (!bar || !row) return
    const before = row.scrollLeft > 1
    const after = row.scrollLeft + row.clientWidth < row.scrollWidth - 1
    setEdges((prev) => (prev.before === before && prev.after === after ? prev : { before, after }))
    const tile = armedToolId ? row.querySelector<HTMLElement>(`[data-tool="${armedToolId}"]`) : null
    if (!tile) return setHeldX(null)
    const t = tile.getBoundingClientRect()
    const r = row.getBoundingClientRect()
    const mid = t.left + t.width / 2
    if (mid < r.left || mid > r.right) return setHeldX(null)
    const b = bar.getBoundingClientRect()
    const half = (heldRef.current?.offsetWidth ?? 0) / 2
    setHeldX(Math.round(Math.min(Math.max(mid - b.left, half + 6), b.width - half - 6)))
  }, [armedToolId])
  useLayoutEffect(measureRow, [measureRow, groupId, heldName])
  useEffect(() => {
    const row = toolsRef.current
    if (!row) return
    const obs = new ResizeObserver(measureRow)
    obs.observe(row)
    return () => obs.disconnect()
  }, [measureRow])

  // A remembered group far along its line (on a phone, or between open drawers) is scrolled to.
  const navRef = useRef<HTMLDivElement>(null)
  useLayoutEffect(() => {
    navRef.current
      ?.querySelectorAll<HTMLElement>('.dock-tab.active, .dock-group-chip.active')
      .forEach(revealInLine)
  }, [tabId, groupId, sheetOpen])

  // A long row is scrolled until the suggested tool is in sight.
  useLayoutEffect(() => {
    const tile = suggested ? toolsRef.current?.querySelector<HTMLElement>(`[data-tool="${suggested}"]`) : null
    if (tile) revealInLine(tile)
  }, [suggested, groupId, sheetOpen])

  // One tool on the row: a click arms or fires it.
  const showNames = useUIStore((st) => st.viewFlags.toolNames)
  const renderTile = (tool: SandboxTool) => {
    const active = armedToolId === tool.id || isViewActive(tool) || isStateActive(tool)
    const how = isStateActive(tool)
      ? t('dock.how.happening')
      : active && !tool.view
        ? t('dock.how.stop')
        : `${hotkeys.has(tool.id) ? t('dock.how.press', { key: hotkeys.get(tool.id) ?? '' }) : ''}${toolHowTo(tool, brush, faithCosts)}`
    return (
      <DockTile
        key={tool.id}
        tool={tool}
        active={active}
        flashed={flashId === tool.id}
        hotkey={hotkeys.get(tool.id)}
        body={toolTip(tool)}
        how={how}
        showName={showNames || phone}
        suggested={tool.id === suggested}
        onPick={pickStable}
      />
    )
  }

  const suggesting = !!suggested && rowTools.some((tool) => tool.id === suggested)
  const smaller = nextBrush(brush, -1)
  const larger = nextBrush(brush, 1)
  const sized = usesBrush(armedTool)
  const countSlot = sized ? undefined : armedTool?.count
  const showLarge = largeChoice ?? isLargeBrush(brush)
  const sizes = showLarge ? LARGE_BRUSH_SIZES : BRUSH_SIZES
  // The brush or count control and the time control: at the row's end, or on the phone's bar.
  const corner = (
    <div className="dock-corner">
      {countSlot && onCount ? (
        <CountControl
          slot={countSlot}
          value={count ?? countSlot.default}
          onChange={(n) => onCount(Math.min(countSlot.max, Math.max(countSlot.min, n)))}
        />
      ) : (
        <div
          className={clsx('dock-size', !sized && 'idle', showLarge && 'large')}
          role="group"
          aria-label={t('dock.aria.brushSizes')}
          aria-hidden={!sized || undefined}
          inert={!sized}
          title={`${t('dock.aria.brushTitle')} · ${t('dock.aria.brushWheel')}`}
        >
          <button
            type="button"
            className="dock-size-nudge ph-no-rageclick"
            aria-label={t('dock.aria.smallerBrush')}
            title={smaller === null ? t('dock.aria.smallestBrush') : undefined}
            disabled={smaller === null}
            onClick={() => smaller !== null && onBrush(smaller)}
          >
            −
          </button>
          {sizes.map(([size, value], step) => (
            <button
              key={size}
              type="button"
              className={clsx('dock-size-step', brush === value && 'active')}
              title={sizeTitle(armedTool, size, value)}
              aria-label={t('dock.aria.brushSize', { size })}
              aria-pressed={brush === value}
              onClick={() => onBrush(value)}
            >
              {showLarge ? (
                <PixelRing size={SIZE_RINGS[step] ?? SIZE_RINGS[SIZE_RINGS.length - 1]} />
              ) : (
                <PixelDisc size={SIZE_DISCS[step] ?? SIZE_DISCS[SIZE_DISCS.length - 1]} />
              )}
            </button>
          ))}
          {LARGE_BRUSH_SIZES.length > 0 && (
            <button
              type="button"
              className={clsx('dock-size-step dock-size-more', showLarge && 'on')}
              aria-label={t(showLarge ? 'dock.aria.smallBrushes' : 'dock.aria.largeBrushes')}
              title={t(showLarge ? 'dock.aria.smallBrushes' : 'dock.aria.largeBrushes')}
              aria-pressed={showLarge}
              onClick={() => setLargeChoice(!showLarge)}
            >
              {showLarge ? '−' : '+'}
            </button>
          )}
          <button
            type="button"
            className="dock-size-nudge ph-no-rageclick"
            aria-label={t('dock.aria.largerBrush')}
            title={larger === null ? t('dock.aria.largestBrush') : undefined}
            disabled={larger === null}
            onClick={() => larger !== null && onBrush(larger)}
          >
            +
          </button>
        </div>
      )}
      <TimeControl paused={runtimePaused} speed={runtimeSpeed} onPick={onPick} />
    </div>
  )
  const openTab = DOCK_TABS.find((tab) => tab.id === tabId)
  const peopleTip = `${t('dock.peopleGroup')}: ${t('dock.tools.follow')} · ${t('dock.tools.name')} · ${t('dock.tools.marry')}`
  return (
    <section
      className={clsx('sandbox-bar', suggesting && 'suggesting', phone && 'phone', sheetOpen && 'sheet-open')}
      aria-label={t('dock.aria.world')}
      aria-disabled={locked || undefined}
      inert={locked}
      ref={barRef}
    >
      {armedToolId && heldName && (
        <div
          ref={heldRef}
          className={clsx('dock-held', heldX === null && 'detached')}
          style={heldX === null ? undefined : { left: heldX }}
          aria-hidden="true"
        >
          {t('dock.held', { name: heldName })}
        </div>
      )}
      <div className="dock-hint" role="status" aria-live="polite">
        {status ? <span>{status}</span> : speedHint && <span>{t('dock.time.tryFaster')}</span>}
      </div>

      <div className="dock-sheet" id="dock-sheet">
        <div className="dock-nav" ref={navRef}>
          <nav className="dock-tabs" aria-label={t('dock.aria.worldTools')}>
            {DOCK_TABS.map((tab) => (
              <Tooltip
                key={tab.id}
                tip={
                  <TipCard
                    title={t(tab.label)}
                    body={tab.groups.includes('life') ? `${t(tab.tip)}. ${peopleTip}` : t(tab.tip)}
                    how={tabEngaged(tab.id) ? t('dock.how.engaged') : undefined}
                  />
                }
              >
                <button
                  type="button"
                  className={clsx('dock-tab', tab.id === tabId && 'active', tabEngaged(tab.id) && 'engaged')}
                  aria-pressed={tab.id === tabId}
                  aria-description={tab.groups.includes('life') ? peopleTip : t(tab.tip)}
                  onClick={() => selectTab(tab.id)}
                >
                  <ToolSprite icon={tab.icon} size={24} />
                  <span className="dock-tab-label">{t(tab.label)}</span>
                  {unseenNewTools(tab.id, seenNew).length > 0 && (
                    <span className="dock-new" role="img" aria-label={t('dock.aria.newTools')} />
                  )}
                </button>
              </Tooltip>
            ))}
          </nav>
          {groups.length > 1 && (
            <div
              className="dock-groups"
              role="group"
              aria-label={t('dock.aria.groups', { name: tabLabel(tabId) })}
            >
              {groups.map((g) => (
                <button
                  key={g.id}
                  type="button"
                  className={clsx(
                    'dock-group-chip',
                    g.id === group?.id && 'active',
                    engaged(g.tools) && 'engaged',
                  )}
                  aria-pressed={g.id === group?.id}
                  onClick={() => openGroup(tabId, g.id)}
                >
                  <ToolSprite icon={g.icon} size={18} />
                  {groupLabel(g)}
                  {unseenNewToolsInGroup(g.id, seenNew).length > 0 && (
                    <span className="dock-new" role="img" aria-label={t('dock.aria.newTools')} />
                  )}
                </button>
              ))}
            </div>
          )}
        </div>

        <div className="dock-row">
          <div
            className={clsx('dock-tools', edges.before && 'more-before', edges.after && 'more-after')}
            role="group"
            aria-label={t('dock.aria.tools', { name: group ? groupLabel(group) : tabLabel(tabId) })}
            style={{ '--dock-cols': Math.max(1, Math.ceil(rowTools.length / 2)) } as CSSProperties}
            ref={toolsRef}
            onScroll={measureRow}
            onWheel={(e) => {
              // A mouse wheel scrolls the row sideways when it overflows.
              const el = e.currentTarget
              if (el.scrollWidth > el.clientWidth && Math.abs(e.deltaY) > Math.abs(e.deltaX))
                el.scrollLeft += e.deltaY
            }}
          >
            {rowTools.map(renderTile)}
          </div>
          {!phone && corner}
        </div>
      </div>
      {phone && (
        <div className="dock-thumb">
          <button
            type="button"
            className={clsx(
              'dock-thumb-open',
              sheetOpen && 'open',
              armedTool && 'holding',
              suggesting && !sheetOpen && 'suggested',
            )}
            aria-expanded={sheetOpen}
            aria-controls="dock-sheet"
            aria-label={t(sheetOpen ? 'dock.sheet.close' : 'dock.sheet.open')}
            onClick={() => setSheetOpen(!sheetOpen)}
          >
            <ToolSprite icon={armedTool?.icon ?? openTab?.icon ?? 'cursor'} size={30} />
            <span className="dock-thumb-text">
              <span className="dock-thumb-title">{heldName ?? t('dock.sheet.tools')}</span>
              <span className="dock-thumb-sub">
                {heldName
                  ? t('dock.sheet.tapMap')
                  : [tabLabel(tabId), group && groups.length > 1 ? groupLabel(group) : null]
                      .filter(Boolean)
                      .join(' · ')}
              </span>
            </span>
            <span className="dock-thumb-caret" aria-hidden="true">
              {sheetOpen ? '▾' : '▴'}
            </span>
          </button>
          {armedToolId && heldName && (
            <button
              type="button"
              className="dock-thumb-drop"
              aria-label={t('dock.sheet.drop', { name: heldName })}
              onClick={onClearArmed}
            >
              ×
            </button>
          )}
          {corner}
        </div>
      )}
    </section>
  )
}
