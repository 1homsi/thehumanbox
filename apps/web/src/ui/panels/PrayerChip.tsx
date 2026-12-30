import { PerilRows } from './PerilRows'
import { GiftRows, OmenRows } from './OmenAndGiftRows'
import { TimeBar } from './TimeBar'
import { knownOmens, omenTimeLeft } from '../../game/model/omens'
import clsx from 'clsx'
import { useEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import type { OmenInfo, PrayerInfo, WorldState } from '../../shared/types'
import { prayerRows, prayerRowText, prayerTimeLeft, PRAYER_KINDS } from '../../game/model/prayers'
import { ToolSprite } from '../toolbar/ToolSprite'
import { Tooltip } from '../toolbar/Tooltip'
import { formatNumber, t } from '../../i18n'

interface Props {
  world: WorldState
  onAnswer: (prayer: PrayerInfo) => void
  /** Look at where a disaster will strike and pick up the power that turns it aside. */
  onOmen: (omen: OmenInfo) => void
}

/** A single alert menu for coming disasters, endangered tribes, waiting gifts and unanswered prayers. */
export function PrayerChip({ world, onAnswer, onOmen }: Props) {
  const prayers = world.prayers ?? []
  const perils = world.tribes_in_peril?.length ?? 0
  const omens = knownOmens(world.omens)
  const gifts = world.gifts?.offers.length ?? 0
  const total = prayers.length + perils + omens.length + gifts
  const label = [
    omens.length ? t('panels.omen.label', { count: omens.length }) : '',
    perils ? t('panels.peril.label', { count: perils }) : '',
    prayers.length
      ? t('panels.prayerChip.label', { count: prayers.length, formattedCount: formatNumber(prayers.length) })
      : '',
    gifts ? t('panels.gift.label', { count: gifts }) : '',
  ]
    .filter(Boolean)
    .join(' · ')
  const [open, setOpen] = useState(false)
  const [anchor, setAnchor] = useState<{ top: number; left: number } | null>(null)
  const ref = useRef<HTMLDivElement>(null)
  const listRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    if (!open) return
    listRef.current?.querySelector<HTMLButtonElement>('[role="menuitem"]')?.focus({ preventScroll: true })
    // pointerdown covers a tap on the map, where iOS Safari skips the emulated mouse events.
    const close = (e: PointerEvent) => {
      const target = e.target as Node
      if (ref.current?.contains(target) || listRef.current?.contains(target)) return
      setOpen(false)
    }
    // Escape closes the list the way a click elsewhere does. It is taken on the document, ahead of the
    // window, where the app's own Escape (which disarms the held tool) listens.
    const onKey = (e: KeyboardEvent) => {
      if (
        (e.key === 'ArrowDown' || e.key === 'ArrowUp') &&
        listRef.current?.contains(document.activeElement)
      ) {
        const items = Array.from(listRef.current.querySelectorAll<HTMLButtonElement>('[role="menuitem"]'))
        const idx = items.findIndex((item) => item === document.activeElement)
        e.preventDefault()
        items[(idx + (e.key === 'ArrowDown' ? 1 : -1) + items.length) % items.length]?.focus()
        return
      }
      if (e.key !== 'Escape') return
      e.preventDefault()
      // A row that had focus is about to unmount: hand focus back to the chip first, or it falls to the body.
      if (listRef.current?.contains(document.activeElement)) {
        ref.current?.querySelector<HTMLElement>('.prayer-chip')?.focus({ preventScroll: true })
      }
      setOpen(false)
    }
    document.addEventListener('pointerdown', close)
    document.addEventListener('keydown', onKey)
    return () => {
      document.removeEventListener('pointerdown', close)
      document.removeEventListener('keydown', onKey)
    }
  }, [open])

  useEffect(() => {
    if (total === 0) setOpen(false)
  }, [total])

  if (total === 0) return null
  const rows = prayerRows(prayers, world.tick)
  const urgent =
    perils > 0 ||
    omens.some((o) => omenTimeLeft(o, world.tick) < 0.5) ||
    prayers.some((p) => prayerTimeLeft(p, world.tick) < 0.25)

  return (
    <div className="prayer-chip-wrap" ref={ref}>
      <Tooltip
        tip={
          <span className="tip-card">
            <strong>{label}</strong>
            {prayers.length > 0 && <span>{t('panels.prayerChip.tipBody', { count: prayers.length })}</span>}
          </span>
        }
      >
        <button
          className={clsx('hdr-chip', 'prayer-chip', urgent && 'urgent', open && 'active')}
          onClick={(e) => {
            // The header row clips overflow, so the list floats in a portal
            // anchored under the chip.
            const rect = e.currentTarget.getBoundingClientRect()
            setAnchor({
              top: rect.bottom + 6,
              left: Math.max(16, Math.min(rect.left, window.innerWidth - 356)),
            })
            setOpen((v) => !v)
          }}
          aria-expanded={open}
          aria-label={label}
          aria-haspopup="menu"
        >
          <ToolSprite icon={perils || omens.length ? '⚠️' : prayers.length ? '🙏' : '🎁'} size={18} />
          <span key={total} className="alert-count">
            {formatNumber(total)}
          </span>
        </button>
      </Tooltip>
      {open &&
        anchor &&
        createPortal(
          <div
            className="prayer-list"
            role="menu"
            aria-label={label}
            ref={listRef}
            style={{ top: anchor.top, left: anchor.left }}
          >
            <OmenRows
              world={world}
              onHelp={(omen) => {
                setOpen(false)
                onOmen(omen)
              }}
            />
            <PerilRows world={world} onClose={() => setOpen(false)} />
            <GiftRows world={world} onClose={() => setOpen(false)} />
            {rows.map((row) => {
              const p = row.prayer
              return (
                <button
                  key={p.id}
                  role="menuitem"
                  className="prayer-row"
                  onClick={() => {
                    setOpen(false)
                    onAnswer(p)
                  }}
                >
                  <ToolSprite icon={PRAYER_KINDS[p.kind]?.icon ?? '🙏'} size={16} />
                  <span className="prayer-text">{prayerRowText(row)}</span>
                  <TimeBar left={prayerTimeLeft(p, world.tick)} />
                </button>
              )
            })}
          </div>,
          document.body,
        )}
    </div>
  )
}
