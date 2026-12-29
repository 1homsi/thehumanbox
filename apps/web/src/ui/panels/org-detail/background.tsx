import { degreeEffect } from '../../../game/model/knacks'
import { Tooltip } from '../../toolbar/Tooltip'
import { Bar } from './bars'
import { TOOL_ICON, ownEntry } from './icons'
import type { OrgDetail, OrganismState, ReligionInfo } from '../../../shared/types'
import { formatNumber, t } from '../../../i18n'
import { degreeWord, diseaseWord, itemWord } from '../../sim-words'

export function EducationSection({ org }: { org: OrganismState }) {
  return (
    <>
      {((org.literacy ?? null) !== null || (org.degrees ?? []).length > 0) && (
        <>
          <div className="org-detail-section">{t('person.background.education')}</div>
          {(org.literacy ?? null) !== null && (
            <Bar label={t('person.background.literacy')} value={org.literacy ?? 0} color="#c4a8ff" />
          )}
          {(org.degrees ?? []).length > 0 && (
            <div className="relation-list">
              {(org.degrees ?? []).map((d) => (
                <span
                  key={d}
                  className="relation-tag"
                  style={{ background: '#1a0a2a', color: '#d8b8ff', cursor: 'default' }}
                  title={degreeEffect(d)}
                >
                  🎓 {degreeWord(d)}
                </span>
              ))}
            </div>
          )}
        </>
      )}
    </>
  )
}

export function WealthSection({
  org,
  trades,
}: {
  org: OrganismState
  trades?: import('../../../shared/types').WorldState['trades']
}) {
  const recent = trades?.filter((t) => t.buyer_id === org.id || t.seller_id === org.id).slice(0, 3)
  return (
    <>
      {org.wealth != null && (
        <>
          <div className="org-detail-section">{t('person.background.wealth')}</div>
          <div className="org-memory" style={{ marginBottom: 6 }}>
            <span style={{ cursor: 'default' }}>💰 {formatNumber(org.wealth)}</span>
            {recent?.map((r, i) => (
              <div key={i}>
                {r.buyer_id === org.id ? '−' : '+'}
                {formatNumber(r.price)} · {formatNumber(r.amount)} {itemWord(r.good)}
              </div>
            ))}
          </div>
        </>
      )}
    </>
  )
}

export function InventorySection({ org }: { org: OrganismState }) {
  return (
    <>
      {(() => {
        const bag: Record<string, number> = {
          ...(org.inventory ?? {}),
          ...(org.tools ?? {}),
        }
        const entries = Object.entries(bag).filter(([, n]) => n > 0)
        if (entries.length === 0) return null
        entries.sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
        return (
          <>
            <div className="org-detail-section">{t('person.background.inventory')}</div>
            <div className="relation-list">
              {entries.map(([kind, count]) => (
                <Tooltip key={kind} tip={`${itemWord(kind)} ×${formatNumber(count)}`}>
                  <span
                    className="relation-tag"
                    style={{ background: '#0a1a1a', color: '#88e6d4', cursor: 'default' }}
                  >
                    {ownEntry(TOOL_ICON, kind) ?? '🧰'} {itemWord(kind)} ×{formatNumber(count)}
                  </span>
                </Tooltip>
              ))}
            </div>
          </>
        )
      })()}
    </>
  )
}

export function ReligionSection({ org, religions }: { org: OrganismState; religions?: ReligionInfo[] }) {
  return (
    <>
      {(org.religion_id ?? null) !== null && (
        <>
          <div className="org-detail-section">{t('person.background.religion')}</div>
          <div style={{ marginBottom: 4, fontSize: 11, color: '#bbb' }}>
            ✦ {religions?.find((r) => r.id === org.religion_id)?.name ?? org.religion_id}
          </div>
          {(org.piety ?? null) !== null && (
            <Bar label={t('person.background.piety')} value={org.piety ?? 0} color="#e6c488" />
          )}
        </>
      )}
    </>
  )
}

export function DiseasesSection({ org, detail }: { org: OrganismState; detail?: OrgDetail | null }) {
  const immune = detail?.immune_to ?? []
  return (
    <>
      {(org.diseases ?? []).length > 0 && (
        <>
          <div className="org-detail-section">{t('person.background.diseases')}</div>
          <div className="relation-list">
            {(org.diseases ?? []).map((d, i) => (
              <Tooltip
                key={`${d.kind}-${i}`}
                tip={t('person.background.sickSince', {
                  kind: diseaseWord(d.kind),
                  tick: formatNumber(d.started_tick),
                })}
              >
                <span className="relation-tag enemy" style={{ cursor: 'default' }}>
                  🦠 {diseaseWord(d.kind)}
                </span>
              </Tooltip>
            ))}
          </div>
        </>
      )}
      {immune.length > 0 && (
        <div className="trait-full-row" style={{ fontSize: 11 }} title={t('person.background.immuneTip')}>
          {t('person.background.immune', { diseases: immune.map(diseaseWord).join(', ') })}
        </div>
      )}
    </>
  )
}
