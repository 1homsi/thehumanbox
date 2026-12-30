import { useEffect, useRef, useState } from 'react'
import type { WorldState } from '../../shared/types'
import { everLived, livingCount, worldEpitaph } from '../../game/model/world-end'
import { recordWorld, type BestWorld } from '../../game/model/best-world'
import { noteWorldEnded } from '../../state/choice-events'
import { goalNearness, goalNearnessText } from '../../game/model/goals'
import { Modal } from '../modals/LazyModal'
import { formatNumber, t } from '../../i18n'

interface Props {
  world: WorldState | null
  /** Pick up the tribe tool so the player can seed new people. */
  onSeed: () => void
  /** Start over in a new world, or null when this world can't be reset here. */
  onNewWorld: (() => void) | null
  /** Start the same land over, or null when this world can't be reset here. */
  onSameWorld?: (() => void) | null
  /** This browser's own world, whose endings are held against each other; null for a shared one. */
  seed?: string | null
}

/**
 * When the last person dies the world falls silent. Nobody migrates into
 * an empty land, so this is the end unless the player seeds new people.
 */
export function WorldSilent({ world, onSeed, onNewWorld, onSameWorld = null, seed = null }: Props) {
  const silent = !!world && world.tick > 0 && livingCount(world) === 0 && everLived(world)
  const [dismissed, setDismissed] = useState(false)

  // Mourn again if a later world (or a later extinction) falls silent.
  useEffect(() => {
    if (!silent) setDismissed(false)
  }, [silent])

  const years = silent ? worldEpitaph(world).years : null
  const [toBeat, setToBeat] = useState<BestWorld | null>(null)
  const recorded = useRef(false)
  const sawLife = useRef(false)
  const alive = !!world && !silent && livingCount(world) > 0
  useEffect(() => {
    if (alive) sawLife.current = true
  }, [alive])
  useEffect(() => {
    if (years === null) recorded.current = false
    if (years === null || !world || recorded.current) return
    recorded.current = true
    const best = seed ? recordWorld({ years, seed }) : null
    setToBeat(best)
    noteWorldEnded(world, { seed, toBeat: best, witnessed: sawLife.current })
    sawLife.current = false
  }, [years, seed, world])

  if (!silent || dismissed || !world) return null
  const e = worldEpitaph(world)
  const goals = world.goals ?? []
  const close = () => setDismissed(true)

  return (
    <Modal open onClose={close} className="confirm-modal world-silent" title={t('panels.silent.title')}>
      <div className="confirm-body">
        <p>{t('panels.silent.body')}</p>
        <dl className="world-silent-stats">
          <dt>{t('panels.silent.lasted')}</dt>
          <dd>
            {t('panels.silent.years', { count: formatNumber(e.years) })}
            {toBeat && e.years > toBeat.years && ` · ${t('panels.silent.record')}`}
          </dd>
          {toBeat && (
            <>
              <dt>{t('panels.silent.best')}</dt>
              <dd>{t('panels.silent.years', { count: formatNumber(toBeat.years) })}</dd>
            </>
          )}
          <dt>{t('panels.silent.mostAlive')}</dt>
          <dd>{formatNumber(e.peak)}</dd>
          <dt>{t('panels.silent.tribes')}</dt>
          <dd>{formatNumber(e.tribes)}</dd>
          {e.era && (
            <>
              <dt>{t('panels.silent.furthestAge')}</dt>
              <dd>{e.era}</dd>
            </>
          )}
          <dt>{t('panels.silent.prayersAnswered')}</dt>
          <dd>
            {formatNumber(e.answered)}
            {e.forsaken > 0 && (
              <span className="world-silent-forsaken">
                {' · '}
                {t('panels.silent.unanswered', { count: formatNumber(e.forsaken) })}
              </span>
            )}
          </dd>
        </dl>
        {goals.length > 0 && (
          <>
            <h4 className="world-silent-goals">{t('panels.silent.goals')}</h4>
            <ul className="goal-list">
              {goals.map((g) => (
                <li key={g.id} className="goal-row" data-done={g.done}>
                  <div className="goal-head">
                    <span className="goal-title">{g.title}</span>
                    <span className="tree-modal-sub">{goalNearnessText(g)}</span>
                  </div>
                  <div className="bar-track goal-bar" aria-hidden="true">
                    <div className="bar-fill" style={{ width: `${Math.round(goalNearness(g) * 100)}%` }} />
                  </div>
                </li>
              ))}
            </ul>
          </>
        )}
      </div>
      <div className="confirm-actions">
        <button className="lang-btn" onClick={close}>
          {t('panels.silent.keepWatching')}
        </button>
        {onSameWorld && (
          <button
            className="lang-btn"
            onClick={() => {
              close()
              onSameWorld()
            }}
          >
            {t('panels.silent.retry')}
          </button>
        )}
        {onNewWorld && (
          <button
            className="lang-btn"
            onClick={() => {
              close()
              onNewWorld()
            }}
          >
            {t('panels.silent.newWorld')}
          </button>
        )}
        <button
          className="lang-btn primary"
          autoFocus
          onClick={() => {
            close()
            onSeed()
          }}
        >
          {t('panels.silent.seed')}
        </button>
      </div>
    </Modal>
  )
}
