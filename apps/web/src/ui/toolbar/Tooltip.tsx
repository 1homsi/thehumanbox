import { useEffect, useId, useState, useRef, cloneElement } from 'react'
import { createPortal } from 'react-dom'
import clsx from 'clsx'
import type { ReactElement, ReactNode } from 'react'

const OFFSET = 8
const FLIP_PX = 80
const MAX_TOOLTIP_W = 320
const EDGE_PAD = 8
const LONG_PRESS_MS = 400

/**
 * Whether the focus that just landed came from the player tabbing to the element. Radix hands focus back to the
 * trigger when a modal closes (by click, Enter or Escape); that is not a visit, and showing a tip for it leaves one
 * stuck over the header. `:focus-visible` alone is not enough: after an Escape it matches.
 */
let lastKeyWasTab = false
if (typeof document !== 'undefined') {
  document.addEventListener('keydown', (e) => (lastKeyWasTab = e.key === 'Tab'), true)
  document.addEventListener('pointerdown', () => (lastKeyWasTab = false), true)
}

interface Props {
  tip: ReactNode
  children: ReactElement<Record<string, unknown>>
}

export function Tooltip({ tip, children }: Props) {
  const [rect, setRect] = useState<DOMRect | null>(null)
  const shownOn = useRef<HTMLElement | null>(null)
  const longPressTimer = useRef<number | null>(null)
  const shownByLongPress = useRef(false)
  const tipId = useId()
  const shown = rect !== null && tip != null && tip !== ''
  const ownDescription = children.props['aria-describedby'] as string | undefined

  const show = (target: HTMLElement) => {
    shownOn.current = target
    setRect(target.getBoundingClientRect())
  }
  const hide = () => {
    shownOn.current = null
    setRect(null)
  }
  // The control the tip belongs to. When it is replaced (a new key, or a re-mount) no mouseleave ever comes,
  // so the tip is taken down here instead of floating over whatever took its place.
  useEffect(() => {
    if (shownOn.current && !shownOn.current.isConnected) hide()
  })
  // A tip stays beside its control while the page scrolls or resizes under it, rather than being left where it
  // first appeared.
  useEffect(() => {
    if (!rect) return
    const follow = () => {
      const el = shownOn.current
      if (!el) return
      if (!el.isConnected) {
        shownOn.current = null
        setRect(null)
        return
      }
      setRect(el.getBoundingClientRect())
    }
    window.addEventListener('scroll', follow, true)
    window.addEventListener('resize', follow)
    return () => {
      window.removeEventListener('scroll', follow, true)
      window.removeEventListener('resize', follow)
    }
  }, [rect])

  const clearLongPressTimer = () => {
    if (longPressTimer.current !== null) {
      window.clearTimeout(longPressTimer.current)
      longPressTimer.current = null
    }
  }
  // A long press still running when the control goes away would otherwise fire on a tooltip that no longer exists.
  useEffect(
    () => () => {
      if (longPressTimer.current !== null) window.clearTimeout(longPressTimer.current)
    },
    [],
  )

  const endTouch = () => {
    clearLongPressTimer()
    if (shownByLongPress.current) {
      shownByLongPress.current = false
      hide()
    }
  }

  const child = cloneElement(children, {
    'aria-describedby': shown ? [ownDescription, tipId].filter(Boolean).join(' ') : ownDescription,
    onMouseEnter: (e: React.MouseEvent) => {
      show(e.currentTarget as HTMLElement)
      ;(children.props.onMouseEnter as ((e: React.MouseEvent) => void) | undefined)?.(e)
    },
    onMouseLeave: (e: React.MouseEvent) => {
      hide()
      ;(children.props.onMouseLeave as ((e: React.MouseEvent) => void) | undefined)?.(e)
    },
    onFocus: (e: React.FocusEvent) => {
      if (lastKeyWasTab) show(e.currentTarget as HTMLElement)
      ;(children.props.onFocus as ((e: React.FocusEvent) => void) | undefined)?.(e)
    },
    onBlur: (e: React.FocusEvent) => {
      hide()
      ;(children.props.onBlur as ((e: React.FocusEvent) => void) | undefined)?.(e)
    },
    onClick: (e: React.MouseEvent) => {
      // A click often opens a modal above the trigger while the pointer is
      // still hovering it. Close the portal immediately so the old tooltip
      // never floats over the newly opened screen.
      hide()
      ;(children.props.onClick as ((e: React.MouseEvent) => void) | undefined)?.(e)
    },
    // Touch/pen: long-press (>=400ms) reveals the tooltip. A short tap is
    // ignored here so the wrapped element's onClick fires normally without
    // a lingering tooltip from synthesized mouseenter on iOS.
    onPointerDown: (e: React.PointerEvent) => {
      if (e.pointerType !== 'mouse') {
        const target = e.currentTarget as HTMLElement
        clearLongPressTimer()
        shownByLongPress.current = false
        longPressTimer.current = window.setTimeout(() => {
          longPressTimer.current = null
          shownByLongPress.current = true
          show(target)
        }, LONG_PRESS_MS)
      }
      ;(children.props.onPointerDown as ((e: React.PointerEvent) => void) | undefined)?.(e)
    },
    onPointerUp: (e: React.PointerEvent) => {
      if (e.pointerType !== 'mouse') endTouch()
      ;(children.props.onPointerUp as ((e: React.PointerEvent) => void) | undefined)?.(e)
    },
    onPointerCancel: (e: React.PointerEvent) => {
      if (e.pointerType !== 'mouse') endTouch()
      ;(children.props.onPointerCancel as ((e: React.PointerEvent) => void) | undefined)?.(e)
    },
    onPointerLeave: (e: React.PointerEvent) => {
      if (e.pointerType !== 'mouse') endTouch()
      ;(children.props.onPointerLeave as ((e: React.PointerEvent) => void) | undefined)?.(e)
    },
  })

  const above = rect ? rect.top > FLIP_PX : true

  let clampedLeft = 0
  if (rect) {
    const ideal = rect.left + rect.width / 2
    const half = MAX_TOOLTIP_W / 2
    const minL = half + EDGE_PAD
    const maxL = window.innerWidth - half - EDGE_PAD
    clampedLeft = Math.min(Math.max(ideal, minL), maxL)
  }

  return (
    <>
      {child}
      {shown &&
        createPortal(
          <div
            id={tipId}
            role="tooltip"
            className={clsx('ui-tooltip', above ? 'ui-tooltip--above' : 'ui-tooltip--below')}
            style={{
              left: clampedLeft,
              top: above ? rect.top - OFFSET : rect.bottom + OFFSET,
            }}
          >
            {tip}
            <div className="ui-tooltip-arrow" />
          </div>,
          document.body,
        )}
    </>
  )
}
