import { useState, useEffect } from 'react'
import type { OrgLife, LifeEvent } from '../../shared/types'
import { Modal, ModalHeader } from './Modal'
import { eventDate } from '../event-date'
import { API_BASE } from '../../shared/config'
import { useSimulationData } from '../../simulation/simulationData'
import { shownGeneration } from '../../game/model/generations'
import { formatNumber, t } from '../../i18n'
import { lifeCategoryWord } from './life-category'
import { lifeEntryText } from '../../game/model/life-entry'

const DAY_LENGTH = 600

const CATEGORY_ICON: Record<string, string> = {
  love: '❤️',
  loss: '💔',
  birth: '🌱',
  friendship: '🤝',
  discovery: '🔍',
  achievement: '⭐',
  trauma: '⚡',
  witnessed: '👁',
  aspiration: '✦',
  partnership: '💞',
  courtship: '💛',
  farewell: '🕯️',
  danger: '⚠',
  specialty: '🛠',
  graduated: '🎓',
  skill: '🛠',
  insight: '💡',
  learned: '👁',
  religion: '🕯️',
  milestone: '🏁',
  elder: '◈',
  death: '⚰',
  betrayal: '🗡️',
  event: '•',
}

const CATEGORY_COLOR: Record<string, string> = {
  love: '#ff88aa',
  loss: '#9966cc',
  birth: '#55dd88',
  friendship: '#ffcc44',
  discovery: '#88ccff',
  achievement: '#ffaa33',
  trauma: '#ff6644',
  witnessed: '#bfa9d6',
  aspiration: '#f6d062',
  partnership: '#ff88aa',
  courtship: '#d4a843',
  farewell: '#778',
  danger: '#ff6644',
  specialty: '#88ccff',
  graduated: '#88ccff',
  skill: '#79d6b0',
  insight: '#ffe08a',
  learned: '#79d6b0',
  religion: '#f6d062',
  milestone: '#ffaa33',
  elder: '#ffcf6a',
  death: '#888',
  betrayal: '#e85040',
  event: '#888',
}

function EventRow({ ev }: { ev: LifeEvent }) {
  const icon = CATEGORY_ICON[ev.category] ?? '•'
  const color = CATEGORY_COLOR[ev.category] ?? '#888'
  const day = ev.tick > 0 ? eventDate(ev.tick) : ''
  return (
    <div
      className="life-event-row"
      style={{ borderLeft: `2px solid ${color}`, paddingLeft: 8, marginBottom: 6 }}
    >
      <div style={{ display: 'flex', gap: 6, alignItems: 'center' }}>
        <span style={{ fontSize: 13 }}>{icon}</span>
        <span style={{ color, fontSize: 8, textTransform: 'uppercase', letterSpacing: 1 }}>
          {lifeCategoryWord(ev.category)}
        </span>
        {day && <span style={{ color: 'var(--px-muted)', fontSize: 8, marginLeft: 'auto' }}>{day}</span>}
      </div>
      <div style={{ color: '#ccc', fontSize: 10, marginTop: 2, lineHeight: 1.4 }}>{lifeEntryText(ev)}</div>
      {ev.related_name && ev.category !== 'event' && (
        <div style={{ color: 'var(--px-muted)', fontSize: 9, marginTop: 1 }}>↳ {ev.related_name}</div>
      )}
    </div>
  )
}

interface Props {
  orgId: string
  orgName: string
  /** A life already read, shown as it was instead of being looked up again. */
  known?: OrgLife | null
  onClose: () => void
}

import { discoveryWord, memoryKindWord } from '../sim-words'

export function LifeModal({ orgId, orgName, known, onClose }: Props) {
  const { apiEnabled, loadLocalOrgLife } = useSimulationData()
  const [life, setLife] = useState<OrgLife | null>(known ?? null)
  const [loading, setLoading] = useState(!known)
  const [error, setError] = useState(false)

  useEffect(() => {
    if (known) return
    setLoading(true)
    setError(false)
    setLife(null)
    // Abort the in-flight fetch when the modal unmounts or orgId
    // changes, so the late .then doesn't flip stale state onto the
    // next-opened modal.
    const ctrl = new AbortController()
    let cancelled = false
    const request = apiEnabled
      ? fetch(`${API_BASE}/org/${orgId}/life`, { signal: ctrl.signal }).then((r) => {
          if (!r.ok) throw new Error()
          return r.json() as Promise<OrgLife>
        })
      : loadLocalOrgLife(orgId).then((localLife) => {
          if (!localLife) throw new Error()
          return localLife
        })
    request
      .then((result) => {
        if (cancelled) return
        setLife(result)
        setLoading(false)
      })
      .catch((e: unknown) => {
        if (cancelled) return
        if (e instanceof DOMException && e.name === 'AbortError') return
        setError(true)
        setLoading(false)
      })
    return () => {
      cancelled = true
      ctrl.abort()
    }
  }, [apiEnabled, known, loadLocalOrgLife, orgId])

  const ageInDays = life ? Math.floor(life.age_ticks / DAY_LENGTH) : 0

  const categories = life ? [...new Set(life.events.map((e) => e.category))].filter((c) => c !== 'event') : []

  const recent = life ? life.events.slice(-10) : []
  const stuckCount = recent.length >= 6 && recent.every((e) => e.text === recent[0].text) ? recent.length : 0

  return (
    <Modal
      open
      onClose={onClose}
      className="lang-modal life-modal"
      title={t('dialogs.life.title', { name: orgName })}
      hideTitle
    >
      <ModalHeader
        title={t('dialogs.life.heading', { name: orgName.toUpperCase() })}
        onClose={onClose}
        closeLabel={t('dialogs.life.close')}
      />
      <div className="lang-modal-body">
        {loading && (
          <div className="life-skeleton">
            <div className="life-skel-meta" />
            <div className="life-skel-row" />
            <div className="life-skel-row short" />
            <div className="life-skel-section" />
            <div className="life-skel-event" />
            <div className="life-skel-event" />
            <div className="life-skel-event" />
            <div className="life-skel-event" />
          </div>
        )}
        {error && (
          <div style={{ color: '#ff6644', textAlign: 'center', padding: 20 }}>{t('dialogs.life.failed')}</div>
        )}
        {life && (
          <>
            <div
              style={{
                display: 'flex',
                flexWrap: 'wrap',
                gap: 8,
                marginBottom: 12,
                fontSize: 9,
                color: 'var(--px-muted)',
              }}
            >
              <span>{t('dialogs.life.gen', { gen: formatNumber(shownGeneration(life.generation)) })}</span>
              <span>·</span>
              <span>{t('dialogs.life.age', { count: formatNumber(ageInDays) })}</span>
              <span>·</span>
              <span>{life.sex === 'female' ? '♀' : life.sex === 'male' ? '♂' : life.sex}</span>
              {life.is_elder && (
                <>
                  <span>·</span>
                  <span style={{ color: '#ffcc44' }}>{t('dialogs.life.elder')}</span>
                </>
              )}
              {life.partner_id && (
                <>
                  <span>·</span>
                  <span style={{ color: '#ff88aa' }}>{t('dialogs.life.partnered')}</span>
                </>
              )}
              {life.children_count > 0 && (
                <>
                  <span>·</span>
                  <span>{t('dialogs.life.children', { count: life.children_count })}</span>
                </>
              )}
            </div>

            <div
              className="life-emotional-state"
              style={{
                background: '#1a1a1a',
                border: '1px solid #333',
                borderRadius: 4,
                padding: '6px 10px',
                marginBottom: 12,
                fontSize: 10,
                color: '#aaa',
              }}
            >
              <span style={{ color: '#888', fontSize: 8, textTransform: 'uppercase', letterSpacing: 1 }}>
                {t('dialogs.life.feeling')}
              </span>
              <span style={{ marginLeft: 8, color: '#ddd' }}>{life.emotional_state}</span>
            </div>

            {life.friends.length > 0 && (
              <div style={{ marginBottom: 12 }}>
                <div
                  style={{
                    fontSize: 8,
                    color: 'var(--px-muted)',
                    textTransform: 'uppercase',
                    letterSpacing: 1,
                    marginBottom: 4,
                  }}
                >
                  {t('dialogs.life.friends')}
                </div>
                <div style={{ display: 'flex', flexWrap: 'wrap', gap: 4 }}>
                  {life.friends.map((f) => (
                    <span
                      key={f}
                      style={{
                        background: '#2a2200',
                        border: '1px solid #ffcc44',
                        borderRadius: 3,
                        padding: '2px 6px',
                        fontSize: 9,
                        color: '#ffcc44',
                      }}
                    >
                      {f}
                    </span>
                  ))}
                </div>
              </div>
            )}

            {life.discoveries.length > 0 && (
              <div style={{ marginBottom: 12 }}>
                <div
                  style={{
                    fontSize: 8,
                    color: 'var(--px-muted)',
                    textTransform: 'uppercase',
                    letterSpacing: 1,
                    marginBottom: 4,
                  }}
                >
                  {t('dialogs.life.discoveries')}
                </div>
                <div style={{ display: 'flex', flexWrap: 'wrap', gap: 4 }}>
                  {life.discoveries.map((d) => (
                    <span
                      key={d}
                      style={{
                        background: '#001a2a',
                        border: '1px solid #88ccff',
                        borderRadius: 3,
                        padding: '2px 6px',
                        fontSize: 9,
                        color: '#88ccff',
                      }}
                    >
                      {discoveryWord(d)}
                    </span>
                  ))}
                </div>
              </div>
            )}

            {categories.length > 0 && (
              <div style={{ marginBottom: 12, display: 'flex', gap: 4, flexWrap: 'wrap' }}>
                {categories.map((c) => (
                  <span
                    key={c}
                    style={{
                      fontSize: 8,
                      color: CATEGORY_COLOR[c] ?? '#888',
                      border: `1px solid ${CATEGORY_COLOR[c] ?? '#888'}`,
                      borderRadius: 3,
                      padding: '1px 5px',
                    }}
                  >
                    {CATEGORY_ICON[c]} {lifeCategoryWord(c)}
                  </span>
                ))}
              </div>
            )}

            {life.memories && life.memories.length > 0 && (
              <>
                <div
                  style={{
                    fontSize: 8,
                    color: 'var(--px-muted)',
                    textTransform: 'uppercase',
                    letterSpacing: 1,
                    marginBottom: 6,
                    marginTop: 4,
                  }}
                >
                  {t('dialogs.life.memories', { count: formatNumber(life.memories.length) })}
                </div>
                <div style={{ display: 'flex', flexDirection: 'column', gap: 3, marginBottom: 10 }}>
                  {life.memories.slice(0, 8).map((m, i) => {
                    const kindColor: Record<string, string> = {
                      core: '#d8c060',
                      episode: '#bfa9d6',
                      fact: '#90c8b0',
                      bond: '#e09ab0',
                      place: '#a8c0e0',
                      dream: '#888',
                    }
                    const emoColor =
                      m.emotion >= 2
                        ? '#f6c46a'
                        : m.emotion >= 1
                          ? '#d8c060'
                          : m.emotion <= -2
                            ? '#6090c0'
                            : m.emotion <= -1
                              ? '#80a8c0'
                              : '#cccccc'
                    return (
                      <div
                        key={`mem-${i}`}
                        style={{ display: 'flex', gap: 6, fontSize: 10, alignItems: 'flex-start' }}
                      >
                        <span
                          style={{
                            color: kindColor[m.kind] ?? '#999',
                            minWidth: 48,
                            fontWeight: 600,
                            fontSize: 9,
                          }}
                        >
                          {memoryKindWord(m.kind)}
                        </span>
                        <span style={{ color: emoColor, lineHeight: 1.4 }}>{m.text}</span>
                      </div>
                    )
                  })}
                </div>
              </>
            )}

            <div
              style={{
                fontSize: 8,
                color: 'var(--px-muted)',
                textTransform: 'uppercase',
                letterSpacing: 1,
                marginBottom: 8,
              }}
            >
              {t('dialogs.life.events', { count: formatNumber(life.events.length) })}
            </div>

            {stuckCount > 0 && (
              <div className="life-stuck-banner">{t('dialogs.life.stuck', { count: stuckCount })}</div>
            )}

            {life.events.length === 0 ? (
              <div style={{ color: 'var(--px-muted)', fontSize: 10, textAlign: 'center', padding: 12 }}>
                {t('dialogs.life.noEvents')}
              </div>
            ) : (
              <div className={life.events.length > 8 ? 'life-events-grid' : ''}>
                {[...life.events].reverse().map((ev, i) => (
                  <EventRow key={i} ev={ev} />
                ))}
              </div>
            )}
          </>
        )}
      </div>
    </Modal>
  )
}
