import clsx from 'clsx'

/** How much time is left to act, as the bar at the end of an alert row. */
export function TimeBar({ left }: { left: number }) {
  return (
    <span className={clsx('prayer-time', left < 0.25 && 'low')}>
      <span style={{ width: `${Math.round(left * 100)}%` }} />
    </span>
  )
}
