import { personName } from '../../shared/personName'
import { useState, useMemo, useRef, useEffect } from 'react'
import clsx from 'clsx'
import type { OrganismState } from '../../shared/types'
import { lineageColor, cbColor } from '../../shared/constants'
import { useUIStore } from '../../state/store'
import { OrgDetail } from '../panels/OrgDetail'
import { Modal, ModalHeader } from './Modal'
import { PixelIcon, type SpriteName } from '../toolbar/ToolSprite'
import { shownGeneration } from '../../game/model/generations'
import { formatNumber, formatPercent, t, type MessageKey } from '../../i18n'
import { scrollEdgeClasses, useScrollEdges } from '../../shared/hooks/useScrollEdges'
import { ASPIRATIONS, aspirationLabel, ownEntry } from '../panels/org-detail/icons'

const DAY_LENGTH = 600

interface Props {
  organisms: OrganismState[]
  onTrack?: (id: string) => void
  onClose: () => void
  lineageNames?: Record<string, string>
}

type StatusFilter = 'all' | 'alive' | 'dead'

const STATUS_LABEL: Record<StatusFilter, MessageKey> = {
  all: 'dialogs.orgSearch.statusAll',
  alive: 'dialogs.orgSearch.statusAlive',
  dead: 'dialogs.orgSearch.statusDead',
}
type DiscoveryFilter = 'all' | 'fire' | 'shelter'
type AspirationFilter = 'all' | (typeof ASPIRATIONS)[number]

import { discoveryWord } from '../sim-words'

const ASPIRATION_SPRITE: Record<string, SpriteName> = {
  seeker: 'search',
  wanderer: 'compass',
  warrior: 'swords',
  connector: 'tribe',
  builder: 'hammer',
  devout: 'dove',
  sage: 'scroll',
  provider: 'wheat',
  artist: 'pencil',
  healer: 'bandage',
}

const DISCOVERY_BADGES: ReadonlyArray<[string, SpriteName]> = [
  ['fire', 'fire'],
  ['shelter', 'house'],
  ['cooking', 'apple'],
  ['spear', 'sword'],
]

export function OrgSearchModal({ organisms, onTrack, onClose, lineageNames }: Props) {
  const [query, setQuery] = useState('')
  const [status, setStatus] = useState<StatusFilter>('all')
  const [lineageF, setLineageF] = useState('all')
  const [discF, setDiscF] = useState<DiscoveryFilter>('all')
  const [aspirationF, setAspirationF] = useState<AspirationFilter>('all')
  const [sexF, setSexF] = useState<'all' | 'male' | 'female'>('all')
  const [selectedId, setSelectedId] = useState<string | null>(null)
  const followOrgId = useUIStore((s) => s.followOrgId)
  const [tribeOpen, setTribeOpen] = useState(false)
  const tribeRef = useRef<HTMLDivElement>(null)
  const [filtersRef, filterEdges] = useScrollEdges<HTMLDivElement>()
  const listRef = useRef<HTMLDivElement>(null)
  // Set by the back button: the list is hidden while a person is open, so its scroll is reset once it shows again.
  const returningToList = useRef(false)
  // Focusing the search box on a touch screen raises the keyboard over the list before anyone asked for it.
  const [autoFocus] = useState(() => !window.matchMedia?.('(pointer: coarse)').matches)

  useEffect(() => {
    if (!returningToList.current || !listRef.current) return
    returningToList.current = false
    listRef.current.scrollTop = 0
  }, [selectedId])

  useEffect(() => {
    if (!tribeOpen) return
    // pointerdown, not mousedown, so a touch tap dismisses the same way a mouse click does.
    const handler = (e: PointerEvent) => {
      if (tribeRef.current && !tribeRef.current.contains(e.target as Node)) setTribeOpen(false)
    }
    document.addEventListener('pointerdown', handler)
    return () => document.removeEventListener('pointerdown', handler)
  }, [tribeOpen])

  const tn = (lid: string) => lineageNames?.[lid] ?? (lid ?? '').slice(0, 6)
  const currentTribeLabel = lineageF === 'all' ? t('dialogs.orgSearch.allTribes') : tn(lineageF)

  const lineages = useMemo(() => [...new Set(organisms.map((o) => o.lineage_id))].sort(), [organisms])

  const filtered = useMemo(() => {
    const q = query.toLowerCase()
    return organisms
      .filter((o) => {
        if (status === 'alive' && !o.alive) return false
        if (status === 'dead' && o.alive) return false
        if (lineageF !== 'all' && o.lineage_id !== lineageF) return false
        if (discF === 'fire' && !(o.discoveries ?? []).includes('fire')) return false
        if (discF === 'shelter' && !(o.discoveries ?? []).includes('shelter')) return false
        if (aspirationF !== 'all' && o.aspiration !== aspirationF) return false
        if (sexF !== 'all' && o.sex !== sexF) return false
        // `name` and `lineage_id` are cold fields and are genuinely absent
        // for an organism whose cache entry was seeded from a cold-less
        // frame, so the search box threw a TypeError on the first
        // keystroke.
        // The name searched is the one the card shows (the player's name when they gave one), and the generated name still finds them.
        if (
          q &&
          !(personName(o) ?? '').toLowerCase().includes(q) &&
          !(o.name ?? '').toLowerCase().includes(q) &&
          !(o.thought ?? '').toLowerCase().includes(q) &&
          !(o.lineage_id ?? '').toLowerCase().includes(q)
        )
          return false
        return true
      })
      .sort((a, b) => {
        if (a.alive !== b.alive) return a.alive ? -1 : 1
        return b.age - a.age
      })
  }, [organisms, status, lineageF, discF, aspirationF, sexF, query])

  const selectedOrg = selectedId ? (organisms.find((o) => o.id === selectedId) ?? null) : null

  return (
    <Modal
      open
      onClose={onClose}
      className="org-search-modal"
      title={t('dialogs.orgSearch.title')}
      hideTitle
      // With the tribe list open, Escape closes the list and keeps the search (and its filters) on screen.
      onEscapeKeyDown={(event) => {
        if (!tribeOpen) return
        event.preventDefault()
        setTribeOpen(false)
      }}
    >
      <ModalHeader
        title={t('dialogs.orgSearch.heading')}
        sub={t('dialogs.orgSearch.summary', {
          shown: formatNumber(filtered.length),
          alive: formatNumber(organisms.filter((o) => o.alive).length),
          dead: formatNumber(organisms.filter((o) => !o.alive).length),
        })}
        onClose={onClose}
        closeLabel={t('dialogs.orgSearch.close')}
      />

      <div className={clsx('org-search-toolbar', selectedOrg && 'org-search-toolbar--behind-detail')}>
        <input
          className="org-search-input"
          aria-label={t('dialogs.orgSearch.searchLabel')}
          placeholder={t('dialogs.orgSearch.placeholder')}
          value={query}
          onChange={(e) => setQuery(e.target.value)}
          autoFocus={autoFocus}
        />
        <div className="org-search-filterbar">
          <div className={clsx('org-search-filters', scrollEdgeClasses(filterEdges))} ref={filtersRef}>
            {(['all', 'alive', 'dead'] as StatusFilter[]).map((s) => (
              <button
                key={s}
                className={clsx('filter-chip', status === s && 'active')}
                aria-pressed={status === s}
                onClick={() => setStatus(s)}
              >
                {t(STATUS_LABEL[s])}
              </button>
            ))}
            <span className="filter-sep">·</span>
            <button
              className={clsx('filter-chip', discF === 'fire' && 'active')}
              aria-pressed={discF === 'fire'}
              onClick={() => setDiscF(discF === 'fire' ? 'all' : 'fire')}
            >
              <PixelIcon name="fire" size={11} />
              {t('dialogs.orgSearch.fire')}
            </button>
            <button
              className={clsx('filter-chip', discF === 'shelter' && 'active')}
              aria-pressed={discF === 'shelter'}
              onClick={() => setDiscF(discF === 'shelter' ? 'all' : 'shelter')}
            >
              <PixelIcon name="house" size={11} />
              {t('dialogs.orgSearch.shelter')}
            </button>
            <span className="filter-sep">·</span>
            <button
              className={clsx('filter-chip', sexF === 'female' && 'active')}
              aria-pressed={sexF === 'female'}
              aria-label={t('dialogs.orgSearch.women')}
              onClick={() => setSexF(sexF === 'female' ? 'all' : 'female')}
              style={{ color: sexF === 'female' ? '#e09ab0' : undefined }}
            >
              ♀
            </button>
            <button
              className={clsx('filter-chip', sexF === 'male' && 'active')}
              aria-pressed={sexF === 'male'}
              aria-label={t('dialogs.orgSearch.men')}
              onClick={() => setSexF(sexF === 'male' ? 'all' : 'male')}
              style={{ color: sexF === 'male' ? '#7ab0e0' : undefined }}
            >
              ♂
            </button>
            <span className="filter-sep">·</span>
            {ASPIRATIONS.map((a) => (
              <button
                key={a}
                className={clsx('filter-chip', aspirationF === a && 'active')}
                aria-pressed={aspirationF === a}
                onClick={() => setAspirationF(aspirationF === a ? 'all' : a)}
                title={aspirationLabel(a)}
                aria-label={aspirationLabel(a)}
              >
                <PixelIcon name={ASPIRATION_SPRITE[a] ?? 'star'} size={12} />
              </button>
            ))}
            <span className="filter-sep">·</span>
          </div>
          <div className="tribe-dropdown" ref={tribeRef}>
            <button
              className={clsx('filter-chip', 'tribe-dropdown-btn', lineageF !== 'all' && 'active')}
              aria-expanded={tribeOpen}
              onClick={() => setTribeOpen((o) => !o)}
            >
              {lineageF !== 'all' && (
                <span className="tribe-dot" style={{ background: lineageColor(lineageF) }} />
              )}
              {currentTribeLabel} ▾
            </button>
            {tribeOpen && (
              <div className="tribe-dropdown-menu">
                <button
                  type="button"
                  className={clsx('tribe-dropdown-item', lineageF === 'all' && 'active')}
                  aria-pressed={lineageF === 'all'}
                  onClick={() => {
                    setLineageF('all')
                    setTribeOpen(false)
                  }}
                >
                  {t('dialogs.orgSearch.allTribes')}
                </button>
                {lineages.map((lid) => (
                  <button
                    type="button"
                    key={lid}
                    className={clsx('tribe-dropdown-item', lineageF === lid && 'active')}
                    aria-pressed={lineageF === lid}
                    onClick={() => {
                      setLineageF(lid)
                      setTribeOpen(false)
                    }}
                  >
                    <span className="tribe-dot" style={{ background: lineageColor(lid) }} />
                    {tn(lid)}
                  </button>
                ))}
              </div>
            )}
          </div>
        </div>
      </div>

      <div className={clsx('org-search-body', selectedOrg && 'has-selection')}>
        <div className="org-search-list" ref={listRef}>
          {filtered.length === 0 && <div className="org-search-empty">{t('dialogs.orgSearch.empty')}</div>}
          {filtered.map((org) => {
            const color = lineageColor(org.lineage_id)
            const isSelected = org.id === selectedId
            const discs = org.discoveries ?? []
            return (
              <div
                key={org.id}
                className={clsx('org-search-entry', !org.alive && 'dead', isSelected && 'selected')}
                style={{ borderLeft: `3px solid ${org.alive ? color : '#3a3a3a'}` }}
                onClick={() => setSelectedId(isSelected ? null : org.id)}
              >
                <div className="org-search-entry-top">
                  <button
                    type="button"
                    className="org-search-name org-search-pick"
                    aria-pressed={isSelected}
                    style={{ color: org.alive ? '#eee' : 'var(--px-muted-raised)' }}
                  >
                    {!org.alive && <span style={{ marginRight: 4 }}>✝</span>}
                    {personName(org)}
                  </button>
                  <span className="org-search-badges">
                    {/* An aspiration this build does not know still shows, as ✦ like the person panel. */}
                    {org.aspiration &&
                      (() => {
                        const sprite = ownEntry(ASPIRATION_SPRITE, org.aspiration)
                        return (
                          <span
                            title={aspirationLabel(org.aspiration)}
                            className="org-search-badge"
                            role="img"
                            aria-label={aspirationLabel(org.aspiration)}
                          >
                            {sprite ? <PixelIcon name={sprite} size={11} /> : '✦'}
                          </span>
                        )
                      })()}
                    {DISCOVERY_BADGES.filter(([id]) => discs.includes(id)).map(([id, sprite]) => (
                      <span
                        key={id}
                        title={discoveryWord(id)}
                        className="org-search-badge"
                        role="img"
                        aria-label={discoveryWord(id)}
                      >
                        <PixelIcon name={sprite} size={11} />
                      </span>
                    ))}
                  </span>
                  <span className="org-search-meta" style={{ color: 'var(--dialog-muted)' }}>
                    {t('dialogs.orgSearch.genAge', {
                      gen: formatNumber(shownGeneration(org.generation)),
                      days: formatNumber(Math.floor(org.age / DAY_LENGTH)),
                    })}
                  </span>
                  {org.alive && onTrack && (
                    <button
                      className="org-action-btn org-track-btn"
                      title={t('dialogs.orgSearch.track')}
                      aria-label={t('dialogs.orgSearch.track')}
                      onClick={(e) => {
                        e.stopPropagation()
                        onTrack(org.id)
                      }}
                      style={{ marginLeft: 4 }}
                    >
                      ⊕
                    </button>
                  )}
                </div>

                {org.alive ? (
                  <>
                    <div className="org-search-thought">{org.thought}</div>
                    <div className="org-search-bars">
                      <div
                        className="org-mini-bar"
                        role="img"
                        aria-label={`${t('person.vitals.energy')} ${formatPercent(org.energy)}`}
                        style={{ width: `${org.energy * 100}%`, background: cbColor('#55dd55') }}
                      />
                      <div
                        className="org-mini-bar"
                        role="img"
                        aria-label={`${t('person.vitals.hydration')} ${formatPercent(org.hydration)}`}
                        style={{ width: `${org.hydration * 100}%`, background: '#4499ff' }}
                      />
                      <div
                        className="org-mini-bar"
                        role="img"
                        aria-label={`${t('person.vitals.health')} ${formatPercent(org.health)}`}
                        style={{ width: `${org.health * 100}%`, background: cbColor('#ff6644') }}
                      />
                    </div>
                  </>
                ) : (
                  <div className="org-search-memorial">
                    {discs.length > 0 && (
                      <div className="org-memorial-discs">
                        {discs
                          .filter((d) => !d.startsWith('pact:'))
                          .map((d) => (
                            <span key={d} className="org-memorial-disc">
                              {discoveryWord(d)}
                            </span>
                          ))}
                      </div>
                    )}
                  </div>
                )}
              </div>
            )
          })}
        </div>

        <div className="org-search-detail">
          {selectedOrg ? (
            <>
              <button
                className="org-search-back"
                onClick={() => {
                  returningToList.current = true
                  setSelectedId(null)
                }}
              >
                {t('dialogs.orgSearch.back')}
              </button>
              <OrgDetail
                org={selectedOrg}
                onClose={() => setSelectedId(null)}
                onFollow={(id) => {
                  if (id === null) useUIStore.getState().followOrg(null)
                  else onTrack?.(id)
                }}
                following={followOrgId === selectedOrg.id}
                lineageNames={lineageNames}
                organisms={organisms}
                onSelectOrg={(id) => setSelectedId(id)}
              />
            </>
          ) : (
            <div className="org-search-placeholder">{t('dialogs.orgSearch.placeholderDetail')}</div>
          )}
        </div>
      </div>
    </Modal>
  )
}
