import { SalesChart } from './SalesChart'
import clsx from 'clsx'
import { useEffect, useRef, useState } from 'react'
import { useUIStore } from '../../state/store'
import { trackEvent } from '../../shared/observability'
import { popHistory, tribeSeries } from '../../state/worldStore'
import { sparklinePoints, trend } from '../../game/model/pop-history'
import type { GiftName, PrayerInfo, TribeUnrest, WorldState } from '../../shared/types'
import { lineageColor } from '../../shared/constants'
import { PRAYER_KINDS, prayerPleaText } from '../../game/model/prayers'
import { lossLine, PERIL_HELP, perilOf, remainingLine, tribeHome } from '../../game/model/tribe-peril'
import { activeBattles, enemiesOf } from '../../game/render/battles'
import { relationsLine, relationsOf } from '../../game/model/diplomacy'
import { leadershipOf } from '../../game/model/leadership'
import { festivalLabel } from '../../game/render/festivals'
import { tribeStatus } from '../../game/model/tribe-status'
import { guideLines, type GuideLine } from '../../game/model/era-guide'
import { wealthGapOf } from '../../game/model/inequality'
import { crimeLineOf } from '../../game/model/crime'
import { generationLine, generationsOf } from '../../game/model/generations'
import { familyLineText, familyLines } from '../../game/model/family-lines'
import { eldestByLineage, eldestLine } from '../../game/model/tribe-eldest'
import { insightLine } from '../../game/model/insights'
import { customLines } from '../../game/model/tribe-customs'
import { ToolSprite } from '../toolbar/ToolSprite'
import { TribeGifts } from './TribeGifts'
import { TribeHistory } from './TribeHistory'
import { TribeTimeline } from './TribeTimeline'
import { TribeReasoning } from './TribeReasoning'
import { FollowTribe } from './FollowTribe'
import { FallenTribe } from './FallenTribe'
import { TribeUrgency } from './TribeUrgency'
import { tribeUrgency } from '../../game/model/tribe-urgency'
import { extinctionOf } from '../../game/model/tribe-end'
import { focusedTribe } from '../../shared/viewerSelection'
import { formatNumber, t, type MessageKey } from '../../i18n'
import { knownTribeName } from '../../state/worldStore'

interface Props {
  world: WorldState
  onAnswer: (prayer: PrayerInfo) => Promise<string | null> | void
  onTool: (toolId: string, at: { x: number; y: number }) => Promise<string | null> | void
  /** Give the tribe a name of the player's choosing. */
  onRename: (lineage: string, name: string) => Promise<boolean>
  /** Teach the tribe the next secret it lacks. */
  onTeach: (lineage: string) => Promise<string> | void
  /** Give the tribe one of the gifts its new age offers. */
  onGift: (lineage: string, gift: GiftName) => Promise<boolean>
}

const NOTE_MS = 5_000

function useCardNote(): [string | null, (text: string) => void] {
  const [note, setNote] = useState<string | null>(null)
  const timer = useRef<number | null>(null)
  const mounted = useRef(true)
  useEffect(() => {
    mounted.current = true
    return () => {
      mounted.current = false
      if (timer.current !== null) window.clearTimeout(timer.current)
    }
  }, [])
  const show = (text: string) => {
    if (!mounted.current) return
    setNote(text)
    if (timer.current !== null) window.clearTimeout(timer.current)
    timer.current = window.setTimeout(() => setNote(null), NOTE_MS)
  }
  return [note, show]
}

function NextAgeActions({
  canTeach,
  teachCost,
  onInspire,
  onTeach,
}: {
  canTeach: boolean
  /** Faith it takes; 0 when it is free. */
  teachCost: number
  onInspire: () => Promise<string | null> | void
  onTeach: () => Promise<string> | void
}) {
  const [note, show] = useCardNote()
  return (
    <>
      <span className="tribe-next-actions">
        <button
          type="button"
          className="tribe-inspire"
          title={t('panels.tribe.inspireTitle')}
          onClick={() => {
            void Promise.resolve(onInspire()).then((text) => show(text ?? t('panels.tribe.inspireReady')))
          }}
        >
          ✦ {t('panels.tribe.inspire')}
        </button>
        {canTeach && (
          <button
            type="button"
            className="tribe-inspire"
            title={[
              t('panels.tribe.teachTitle'),
              teachCost ? t('dock.how.costsFaith', { faith: teachCost }) : '',
            ]
              .filter(Boolean)
              .join(' · ')}
            onClick={() => {
              void onTeach()?.then(show)
            }}
          >
            ✎ {t('panels.tribe.teach')}
            {teachCost > 0 && ` · ✧${formatNumber(teachCost)}`}
          </button>
        )}
      </span>
      {note && (
        <span className="tribe-next-note" role="status">
          {note}
        </span>
      )}
    </>
  )
}

function Need({ label, value }: { label: string; value: number }) {
  const low = value < 0.45
  return (
    <div className={clsx('tribe-need', low && 'low')}>
      <span>{label}</span>
      <span
        className="tribe-need-bar"
        role="meter"
        aria-label={label}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={Math.round(Math.max(0, Math.min(1, value)) * 100)}
      >
        <span style={{ width: `${Math.round(value * 100)}%` }} />
      </span>
    </div>
  )
}

/** How a tribe's numbers have moved over the last few seasons. */
function Sparkline({ lineage }: { lineage: string }) {
  const samples = popHistory.get(lineage) ?? []
  if (samples.length < 3) return null
  const direction = trend(samples)
  return (
    <div
      className={clsx('tribe-spark', direction)}
      title={t('panels.tribe.sparkTitle', {
        from: formatNumber(samples[0]!),
        to: formatNumber(samples[samples.length - 1]!),
      })}
    >
      <svg width="72" height="14" viewBox="0 0 72 14" aria-hidden="true">
        <polyline points={sparklinePoints(samples, 72, 14)} fill="none" strokeWidth="1.5" />
      </svg>
      <span>
        {direction === 'up'
          ? t('panels.tribe.growing')
          : direction === 'down'
            ? t('panels.tribe.shrinking')
            : t('panels.tribe.steady')}
      </span>
    </div>
  )
}

/**
 * The tribe's name, with its rename field. The draft lives here, keyed by tribe, so it is dropped when the
 * card moves to another tribe or hides (the card unmounts this with it).
 */
function TribeName({
  lineage,
  name,
  onRename,
}: {
  lineage: string
  name: string
  onRename: Props['onRename']
}) {
  const [editing, setEditing] = useState<string | null>(null)
  // The world answers later. By then the field may be gone, and a refused name keeps it open with a message.
  const [pending, setPending] = useState(false)
  const [refused, setRefused] = useState(false)
  const open = useRef(true)
  const input = useRef<HTMLInputElement>(null)
  useEffect(() => {
    open.current = true
    return () => {
      open.current = false
    }
  }, [])
  // Disabling the field while the world answers can drop keyboard focus. When a refusal lands, the field is
  // enabled again, so the player can correct the name without reaching for the mouse.
  useEffect(() => {
    if (!pending && refused && editing !== null) input.current?.focus()
  }, [pending, refused, editing])

  const save = (next: string) => {
    if (pending) return
    setRefused(false)
    setPending(true)
    onRename(lineage, next).then(
      (saved) => {
        trackEvent('tribe_rename', { saved })
        if (!open.current) return
        setPending(false)
        if (saved) setEditing(null)
        else setRefused(true)
      },
      () => {
        trackEvent('tribe_rename', { saved: false })
        if (!open.current) return
        setPending(false)
        setRefused(true)
      },
    )
  }

  if (editing === null) {
    return (
      <button
        className="tribe-card-name tribe-card-rename"
        title={t('panels.tribe.rename')}
        onClick={() => {
          // A new edit starts clean: the last refusal belonged to the previous attempt.
          setRefused(false)
          setEditing(name)
        }}
      >
        {name} <span aria-hidden="true">✎</span>
      </button>
    )
  }
  return (
    <>
      <input
        ref={input}
        className="tribe-card-name-input"
        autoFocus
        maxLength={24}
        value={editing}
        disabled={pending}
        aria-label={t('panels.tribe.nameLabel')}
        onChange={(e) => {
          setRefused(false)
          setEditing(e.target.value)
        }}
        // A blur while the world answers must not close the field: the name is still being saved.
        onBlur={() => {
          if (!pending) setEditing(null)
        }}
        onKeyDown={(e) => {
          e.stopPropagation()
          // Enter and Escape that end an IME composition finish the word, not the name.
          if (e.nativeEvent.isComposing || e.keyCode === 229) return
          if (e.key === 'Enter') {
            const next = editing.trim()
            // Nothing new to save: the field just closes.
            if (!next || next === name) setEditing(null)
            else save(next)
          } else if (e.key === 'Escape') setEditing(null)
        }}
      />
      {refused && (
        <span role="alert" style={{ color: '#ff9b6b', fontSize: 11 }}>
          {t('panels.rename.refused')}
        </span>
      )}
    </>
  )
}

/** One line of a tribe's starter guide to its next age, in words. */
function guideText(line: GuideLine): string {
  switch (line.kind) {
    case 'secrets':
      return t('panels.tribe.stillToLearn', { list: line.names.join(', ') })
    case 'people':
      return t('panels.tribe.guide.worldPeople', {
        have: formatNumber(line.have),
        need: formatNumber(line.need),
        short: formatNumber(line.short),
      })
    case 'ready':
      return t('panels.tribe.guide.ready')
  }
}

const UNREST_KEYS: Record<TribeUnrest['state'], MessageKey> = {
  restless: 'panels.tribe.unrest.restless',
  protest: 'panels.tribe.unrest.protest',
  brink: 'panels.tribe.unrest.brink',
}

const TRADE_KEYS: Record<string, MessageKey> = {
  woodcutting: 'panels.tribe.history.crafts.woodcutting',
  quarrying: 'panels.tribe.history.crafts.quarrying',
  foraging: 'panels.tribe.history.crafts.foraging',
  fishing: 'panels.tribe.history.crafts.fishing',
  hunting: 'panels.tribe.history.crafts.hunting',
  farming: 'panels.tribe.history.crafts.farming',
  building: 'panels.tribe.history.crafts.building',
  crafting: 'panels.tribe.history.crafts.crafting',
  healing: 'panels.tribe.history.crafts.healing',
}

/** What a tribe known for each craft is said to be known for. */
const CRAFT_KEYS: Record<string, MessageKey> = {
  woodcutting: 'panels.tribe.lore.craft.woodcutting',
  quarrying: 'panels.tribe.lore.craft.quarrying',
  foraging: 'panels.tribe.lore.craft.foraging',
  fishing: 'panels.tribe.lore.craft.fishing',
  hunting: 'panels.tribe.lore.craft.hunting',
  farming: 'panels.tribe.lore.craft.farming',
  building: 'panels.tribe.lore.craft.building',
  crafting: 'panels.tribe.lore.craft.crafting',
  healing: 'panels.tribe.lore.craft.healing',
}

/**
 * The focused tribe at a glance: what they need, how they feel about the
 * gods, and what they are praying for. Appears when a tribe is focused from
 * the tribe list or the territory map.
 */
export function TribeCard({ world, onAnswer, onTool, onRename, onTeach, onGift }: Props) {
  const focus = useUIStore((s) => s.focus)
  const setFocus = useUIStore((s) => s.setFocus)
  const [helpNote, showHelpNote] = useCardNote()
  const [prayerNote, showPrayerNote] = useCardNote()
  const lineage = focusedTribe(focus)
  if (lineage === null) return null
  const status = tribeStatus(world, lineage)
  // A tribe with no one alive keeps its card while its history is kept: how it ended, and its last events.
  if (!status)
    return extinctionOf(world.tribe_chronicle?.[lineage]) ? (
      <FallenTribe world={world} lineage={lineage} />
    ) : null
  const market = world.labor?.[status.id]
  const gap = wealthGapOf(world.lineage_inequality, status.id)
  const gens = generationsOf(world.lineage_generations, status.id)
  const crime = crimeLineOf(world.lineage_crime, status.id)
  const prayer = status.prayer
  const enemies = enemiesOf(world.battles, status.id).map(
    (l) => knownTribeName(world.lineage_names, l) ?? l.slice(0, 6),
  )
  const field = activeBattles(world.battles).find(
    (b) => b.attackers.includes(status.id) || b.defenders.includes(status.id),
  )
  const relations = relationsLine(relationsOf(world, status.id))
  const leadership = leadershipOf(world, status.id)
  const unrest = world.lineage_unrest?.find((u) => u.lineage_id === status.id)?.state
  const unrestKey = unrest && UNREST_KEYS[unrest]
  const festival = festivalLabel(world.festivals, status.id)
  const peril = perilOf(world, status.id)
  const losses = lossLine(world.tribe_losses?.[status.id])
  const urgency = tribeUrgency({
    peril,
    losses: world.tribe_losses?.[status.id],
    alive: status.people,
    food: status.food,
  })
  const families = familyLines(world.organisms, status.id)
  const eldest = eldestByLineage(world.organisms)[status.id]
  const lore = world.lineage_lore?.[status.id]
  const craftKey = lore?.craft ? CRAFT_KEYS[lore.craft] : undefined
  const favours = lore?.favours ? TRADE_KEYS[lore.favours] : undefined
  const shuns = lore?.shuns ? TRADE_KEYS[lore.shuns] : undefined
  const ways = customLines(lore?.ways)
  const help = peril ? PERIL_HELP[peril.cause] : null
  const lookAtTribe = (tool: string) => {
    const home = tribeHome(world, status.id)
    return home ? onTool(tool, { x: Math.round(home.x), y: Math.round(home.y) }) : undefined
  }
  const noteHelp = (result: Promise<string | null> | void) =>
    void result?.then((text) => text && showHelpNote(text))

  return (
    <div
      className="tribe-card"
      role="region"
      aria-label={t('panels.tribe.regionLabel', { name: status.name })}
    >
      <div className="tribe-card-head">
        <span className="lineage-dot" style={{ background: lineageColor(status.id) }} />
        <TribeName key={status.id} lineage={status.id} name={status.name} onRename={onRename} />
        <FollowTribe lineage={status.id} />
        <button
          type="button"
          className="tribe-card-close"
          aria-label={t('panels.tribe.close')}
          onClick={() => setFocus('all')}
        >
          ×
        </button>
      </div>
      {leadership && (
        <div className="tribe-card-leader">
          {leadership.government}
          {leadership.leader && (
            <>
              {` · ${t('panels.tribe.ledBy')} `}
              <button
                className="tribe-leader-link"
                title={t('panels.tribe.followLeader')}
                onClick={() => {
                  const ui = useUIStore.getState()
                  ui.selectOrg(leadership.leader!.id)
                  ui.followOrg(leadership.leader!.id)
                }}
              >
                {leadership.leader.name}
              </button>
            </>
          )}
        </div>
      )}
      {festival && (
        <div className="tribe-card-festival">♫ {t('panels.tribe.festival', { name: festival })}</div>
      )}
      <div className="tribe-card-sub">
        {t('panels.tribe.people', { count: formatNumber(status.people) })}
        {status.era && ` · ${t('panels.tribe.eraAge', { era: status.era })}`}
        {gap && ` · ${t('panels.tribe.wealth', { gap })}`}
        {gens && ` · ${generationLine(gens)}`}
        {crime && ` · ${crime}`}
      </div>
      <TribeGifts key={`gifts:${status.id}`} world={world} lineage={status.id} onGift={onGift} />
      {market && market.workers > 0 && (
        <div className="tribe-card-sub">
          {t('model.territory.jobSearch')} {formatNumber(market.seeking)}/{formatNumber(market.workers)}
          <SalesChart market={market} />
          {market.recession && (
            <div style={{ color: market.rebound ? '#9ad09b' : '#eea283' }}>
              {market.rebound ? t('model.territory.rebound') : t('model.territory.downturn')} ·{' '}
              {t('model.territory.threeDays')}{' '}
              {formatNumber(market.sales.slice(-3).reduce((a, b) => a + b, 0))}/
              {formatNumber(Math.ceil(market.normal_sales * 0.75))}
            </div>
          )}
        </div>
      )}
      {peril && help && (
        <div className="tribe-peril" role="alert">
          <span>
            ⚠{' '}
            {t('panels.tribe.onBrink', {
              line: remainingLine(peril.population),
              peak: formatNumber(peril.peak),
              reason: t(help.reason),
            })}
          </span>
          <button className="tribe-peril-help" onClick={() => noteHelp(lookAtTribe(help.tool))}>
            {t(help.action)}
          </button>
        </div>
      )}
      {enemies.length > 0 && field && (
        <div className="tribe-peril tribe-war" role="status">
          <span>⚔ {t('panels.tribe.atWar', { enemies: enemies.join(', ') })}</span>
          <button
            className="tribe-peril-help"
            onClick={() => noteHelp(onTool('peace', { x: field.location[0], y: field.location[1] }))}
          >
            {t('panels.tribe.makePeace')}
          </button>
        </div>
      )}
      {unrestKey && (
        <div className="tribe-peril tribe-war" role="status" title={t('panels.tribe.unrest.title')}>
          <span>{t(unrestKey)}</span>
        </div>
      )}
      {helpNote && (
        <div className="tribe-next-note" role="status">
          {helpNote}
        </div>
      )}
      <TribeUrgency key={status.id} tick={world.tick} urgency={urgency} />
      <Sparkline lineage={status.id} />
      <Need label={t('panels.tribe.food')} value={status.food} />
      {status.stores > 0 && (
        <p className="tribe-stores">{t('panels.tribe.granary', { count: formatNumber(status.stores) })}</p>
      )}
      {status.bread > 0 && (
        <p className="tribe-stores">{t('panels.tribe.bakery', { count: formatNumber(status.bread) })}</p>
      )}
      {status.livestock > 0 && (
        <p className="tribe-stores">{t('panels.tribe.pen', { count: formatNumber(status.livestock) })}</p>
      )}
      <Need label={t('panels.tribe.water')} value={status.water} />
      <Need label={t('panels.tribe.health')} value={status.health} />
      <TribeReasoning world={world} status={status} />
      <TribeTimeline world={world} lineage={status.id} samples={tribeSeries.get(status.id) ?? []} />
      <TribeHistory world={world} lineage={status.id} />
      {losses && <div className="tribe-card-losses">{t('panels.tribe.lostLately', { losses })}</div>}
      {relations && <div className="tribe-card-relations">{relations}</div>}
      {craftKey && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.craftTitle')}>
          {t(craftKey)}
        </div>
      )}
      {lore?.hungry_winter && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.winterTitle')}>
          {t('panels.tribe.lore.winter', { year: lore.hungry_winter })}
        </div>
      )}
      {!!lore?.war_weary && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.warWearyTitle')}>
          {t('panels.tribe.lore.warWeary', { count: formatNumber(lore.war_weary) })}
        </div>
      )}
      {!!lore?.customs && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.customsTitle')}>
          {t('panels.tribe.lore.customs', { count: formatNumber(lore.customs) })}
        </div>
      )}
      {favours && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.leaningTitle')}>
          {t('panels.tribe.lore.favours', { craft: t(favours) })}
          {shuns ? ` · ${t('panels.tribe.lore.shuns', { craft: t(shuns) })}` : ''}
        </div>
      )}
      {!favours && shuns && (
        <div className="tribe-card-relations" title={t('panels.tribe.lore.leaningTitle')}>
          {t('panels.tribe.lore.shuns', { craft: t(shuns) })}
        </div>
      )}
      {!!lore?.beliefs?.length && (
        <div className="tribe-card-ways" title={t('panels.tribe.lore.beliefs.title')}>
          <div className="tribe-card-ways-head">{t('panels.tribe.lore.beliefs.head')}</div>
          <ul>
            {lore.beliefs.map((b) => (
              <li key={`${b.when}-${b.do}-${b.good}`}>
                {t('panels.tribe.lore.beliefs.line', {
                  belief: insightLine(b),
                  percent: formatNumber(b.share),
                })}
              </li>
            ))}
          </ul>
        </div>
      )}
      {ways && (
        <div className="tribe-card-ways" title={t('panels.tribe.lore.ways.title')}>
          {ways.readily.length > 0 && (
            <>
              <div className="tribe-card-ways-head">{t('panels.tribe.lore.ways.readily')}</div>
              <ul>
                {ways.readily.map((line, i) => (
                  <li key={i}>{line}</li>
                ))}
              </ul>
            </>
          )}
          {ways.avoided.length > 0 && (
            <>
              <div className="tribe-card-ways-head">{t('panels.tribe.lore.ways.avoided')}</div>
              <ul className="tribe-card-ways-avoided">
                {ways.avoided.map((line, i) => (
                  <li key={i}>{line}</li>
                ))}
              </ul>
            </>
          )}
        </div>
      )}
      {eldest && (
        <div className="tribe-card-relations" title={t('panels.tribe.oldestTitle')}>
          {t('panels.tribe.oldest', { line: eldestLine(eldest) })}
        </div>
      )}
      {families.length > 0 && (
        <div className="tribe-card-relations" title={t('panels.tribe.familiesTitle')}>
          {t('panels.tribe.families', { list: families.map(familyLineText).join(' · ') })}
        </div>
      )}
      <div className="tribe-card-row">
        <span
          className={clsx('tribe-faith', status.blessed && 'blessed', status.despairing && 'despair')}
          title={status.lostFaith ? t('panels.tribe.faithLostTitle') : t('panels.tribe.faithTitle')}
        >
          ✧ {t('panels.tribe.faith', { faith: formatNumber(status.faith) })}
          {status.blessed
            ? ` · ${t('panels.tribe.blessed')}`
            : status.lostFaith
              ? ` · ${t('panels.tribe.lostFaith')}`
              : status.despairing
                ? ` · ${t('panels.tribe.despairing')}`
                : ''}
        </span>
        {status.sick > 0 && (
          <span className="tribe-sick">{t('panels.tribe.sick', { count: formatNumber(status.sick) })}</span>
        )}
      </div>
      {status.nextAge && (
        <div className="tribe-next">
          <div className="tribe-next-head">
            <span>{t('panels.tribe.nextAge', { era: status.nextAge.era })}</span>
            <NextAgeActions
              canTeach={status.nextAge.missing.length > 0}
              teachCost={world.faith?.costs?.teach ?? 0}
              onInspire={() => lookAtTribe('inspire')}
              onTeach={() => onTeach(status.id)}
            />
          </div>
          <span className="tribe-need-bar">
            <span
              style={{
                width: `${Math.round((status.nextAge.known / Math.max(1, status.nextAge.required)) * 100)}%`,
              }}
            />
          </span>
          <div className="tribe-next-missing">
            {t('panels.tribe.guide.known', {
              known: formatNumber(status.nextAge.known),
              required: formatNumber(status.nextAge.required),
            })}
          </div>
          {guideLines(status.nextAge).map((line) => (
            <div key={line.kind} className="tribe-next-missing">
              {guideText(line)}
            </div>
          ))}
        </div>
      )}
      {prayer && (
        <button
          className="tribe-card-prayer"
          onClick={() => void onAnswer(prayer)?.then((text) => text && showPrayerNote(text))}
        >
          <ToolSprite icon={PRAYER_KINDS[prayer.kind]?.icon ?? '🙏'} size={16} />
          <span>{prayerPleaText(prayer.kind) ?? t('panels.tribe.praying')}</span>
          <span className="tribe-card-help">{t('panels.tribe.help')}</span>
        </button>
      )}
      {prayerNote && (
        <div className="tribe-next-note" role="status">
          {prayerNote}
        </div>
      )}
    </div>
  )
}
