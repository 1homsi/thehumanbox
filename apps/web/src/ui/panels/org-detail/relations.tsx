import { Tooltip } from '../../toolbar/Tooltip'
import type { OrganismState } from '../../../shared/types'
import { formatPercent, t } from '../../../i18n'

export function RelationsSection({ org, tn }: { org: OrganismState; tn: (lid: string) => string }) {
  const allies = Object.entries(org.attitudes ?? {})
    .filter(([, v]) => v >= 0.25)
    .sort((a, b) => b[1] - a[1])
  const enemies = Object.entries(org.attitudes ?? {})
    .filter(([, v]) => v <= -0.25)
    .sort((a, b) => a[1] - b[1])
  return (
    <>
      {(allies.length > 0 || enemies.length > 0) && (
        <>
          <div className="org-detail-section">{t('person.relations.title')}</div>
          <div className="relation-list">
            {allies.map(([lid, v]) => (
              <Tooltip
                key={lid}
                tip={t('person.relations.allied', { name: tn(lid), percent: (v * 100).toFixed(0) })}
              >
                <span className="relation-tag ally" style={{ cursor: 'default' }}>
                  ♥ {tn(lid)} {formatPercent(v)}
                </span>
              </Tooltip>
            ))}
            {enemies.map(([lid, v]) => (
              <Tooltip
                key={lid}
                tip={t('person.relations.hostile', {
                  name: tn(lid),
                  percent: (Math.abs(v) * 100).toFixed(0),
                })}
              >
                <span className="relation-tag enemy" style={{ cursor: 'default' }}>
                  ✕ {tn(lid)} {formatPercent(v)}
                </span>
              </Tooltip>
            ))}
          </div>
        </>
      )}
    </>
  )
}

export function PersonalBondsSection({ org, on }: { org: OrganismState; on: (oid: string) => string }) {
  const trustedOrgs = Object.entries(org.org_trust ?? {})
    .filter(([, v]) => v >= 0.2)
    .sort((a, b) => b[1] - a[1])
  const fearedOrgs = Object.entries(org.org_trust ?? {})
    .filter(([, v]) => v <= -0.2)
    .sort((a, b) => a[1] - b[1])
  return (
    <>
      {(trustedOrgs.length > 0 || fearedOrgs.length > 0) && (
        <>
          <div className="org-detail-section">{t('person.bonds.title')}</div>
          <div className="relation-list">
            {trustedOrgs.slice(0, 4).map(([oid, v]) => (
              <Tooltip
                key={oid}
                tip={t('person.bonds.trusts', { name: on(oid), percent: (v * 100).toFixed(0) })}
              >
                <span className="relation-tag ally" style={{ fontSize: '9px', cursor: 'default' }}>
                  ◆ {on(oid)} {(v * 100).toFixed(0)}
                </span>
              </Tooltip>
            ))}
            {fearedOrgs.slice(0, 4).map(([oid, v]) => (
              <Tooltip
                key={oid}
                tip={t('person.bonds.fears', { name: on(oid), percent: (Math.abs(v) * 100).toFixed(0) })}
              >
                <span className="relation-tag enemy" style={{ fontSize: '9px', cursor: 'default' }}>
                  ◇ {on(oid)} {(v * 100).toFixed(0)}
                </span>
              </Tooltip>
            ))}
          </div>
        </>
      )}
    </>
  )
}
