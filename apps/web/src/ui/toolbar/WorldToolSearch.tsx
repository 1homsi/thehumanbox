import { memo, useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { ToolSprite } from './ToolSprite'
import type { SandboxTool } from '../../simulation/sandbox'
import { recentTools } from './recent-tools'
import { searchWorldTools } from './tool-search'
import { toolName } from './tool-tips'
import { t, formatNumber } from '../../i18n'
import './world-tool-search.css'

type ToolResult = ReturnType<typeof searchWorldTools>[number]

const ToolResults = memo(function ToolResults({
  results,
  enterPicksFirst,
  onPick,
}: {
  results: ToolResult[]
  enterPicksFirst: boolean
  onPick: (tool: SandboxTool) => void
}) {
  return (
    <div className="tool-search-results">
      {results.map(({ category, tool }, i) => (
        <button
          key={tool.id}
          className={enterPicksFirst && i === 0 ? 'tool-search-default' : undefined}
          onClick={() => onPick(tool)}
        >
          <span className="tool-search-icon" aria-hidden="true">
            <ToolSprite icon={tool.icon} />
          </span>
          <span>
            <strong>{toolName(tool)}</strong>
            <small>
              {category} · {tool.mode === 'point' ? t('dock.search.placeOnMap') : t('dock.search.applyNow')}
            </small>
          </span>
          <span aria-hidden="true">→</span>
        </button>
      ))}
    </div>
  )
})

/**
 * The tool search dialog. It opens from "Find a tool" in the ⋯ menu or the phone menu, and from
 * the `/` key; closing it hands focus back to whatever had it, or to the map.
 */
export function WorldToolSearch({
  open,
  onClose,
  onPick,
}: {
  open: boolean
  onClose: () => void
  onPick: (tool: SandboxTool) => void
}) {
  const [query, setQuery] = useState('')
  const [listShown, setListShown] = useState(open)
  if (open && !listShown) setListShown(true)
  const dialog = useRef<HTMLDialogElement>(null)
  const input = useRef<HTMLInputElement>(null)
  const returnFocus = useRef<HTMLElement | null>(null)
  const results = useMemo(() => {
    const hits = searchWorldTools(query)
    if (!open || query.trim()) return hits
    const recent = recentTools()
    const top = recent.flatMap((id) => hits.filter((hit) => hit.tool.id === id))
    return [
      ...top.map((hit) => ({ ...hit, category: t('settings.recentTools') })),
      ...hits.filter((hit) => !recent.includes(hit.tool.id)),
    ]
  }, [query, open])
  const onPickRef = useRef(onPick)
  useEffect(() => {
    onPickRef.current = onPick
  })
  useEffect(() => {
    if (open) {
      const active = document.activeElement
      returnFocus.current = active instanceof HTMLElement && active !== document.body ? active : null
      setQuery('')
      if (!dialog.current?.open) dialog.current?.showModal()
      input.current?.focus()
    } else if (dialog.current?.open) dialog.current.close()
  }, [open])
  const close = useCallback(() => {
    onClose()
    const target = returnFocus.current?.isConnected
      ? returnFocus.current
      : document.querySelector<HTMLElement>('.map2d-world')
    target?.focus({ preventScroll: true })
  }, [onClose])
  const pick = useCallback(
    (tool: SandboxTool) => {
      onPickRef.current(tool)
      close()
    },
    [close],
  )
  if (typeof document === 'undefined') return null
  return createPortal(
    <dialog
      ref={dialog}
      className="world-tool-search"
      aria-labelledby="tool-search-title"
      onCancel={(e) => {
        e.preventDefault()
        close()
      }}
      onClose={() => open && onClose()}
    >
      <header>
        <div>
          <span>{t('dock.search.kicker')}</span>
          <h2 id="tool-search-title">{t('dock.search.title')}</h2>
        </div>
        <button onClick={close} aria-label={t('dock.search.close')}>
          ×
        </button>
      </header>
      <input
        ref={input}
        type="search"
        placeholder={t('dock.search.placeholder')}
        aria-label={t('dock.search.inputAria')}
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        onKeyDown={(e) => {
          // An Enter that commits a composed word (Japanese, Chinese, Korean input) is not a pick.
          if (e.nativeEvent.isComposing || e.keyCode === 229) return
          if (e.key === 'Enter' && query.trim() && results.length > 0) {
            e.preventDefault()
            pick(results[0].tool)
          }
        }}
      />
      <p className="tool-search-count" role="status">
        {t(query ? 'dock.search.found' : 'dock.search.available', { count: formatNumber(results.length) })}
      </p>
      {listShown && <ToolResults results={results} enterPicksFirst={query.trim() !== ''} onPick={pick} />}
      {!results.length && <p className="tool-search-empty">{t('dock.search.empty')}</p>}
    </dialog>,
    document.body,
  )
}
