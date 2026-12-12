import { useId, useRef, useState, useLayoutEffect, useMemo, useCallback, type PointerEvent } from 'react'
import { formatNumber, t } from '../../../i18n'

interface Sample {
  at: number
  label: string
  value: number
  below?: number
  description: string
  secondary?: string
}
interface Props {
  samples: Sample[]
  kind: 'population' | 'wealth' | 'years'
  label: string
}

const green = '#a5d86a',
  rose = '#f38b79',
  gold = '#f5c365'
const snap = (v: number) => Math.round(v / 4) * 4

/** Rasterize between samples in four-pixel steps, keeping both peaks and valleys. */
function staircase(points: { x: number; y: number }[]) {
  let { x, y } = points[0]
  let path = 'M' + x + ' ' + y
  for (const next of points.slice(1)) {
    const count = Math.max(1, (next.x - x) / 4)
    for (let i = 1; i <= count; i++) {
      const h = snap(y + ((next.y - y) * i) / count)
      path += 'H' + (x === next.x ? x : x + i * 4) + 'V' + h
    }
    x = next.x
    y = next.y
  }
  return path
}

export function PixelChart({ samples, kind, label }: Props) {
  const ref = useRef<HTMLDivElement>(null)
  const [width, setWidth] = useState(720)
  const [index, setIndex] = useState<number | null>(null)
  const pattern = 'hatch' + useId().replace(/:/g, '')
  useLayoutEffect(() => {
    const el = ref.current
    if (!el || typeof ResizeObserver === 'undefined') return
    const observer = new ResizeObserver(([entry]) => {
      if (entry.contentRect.width) setWidth(Math.max(216, Math.floor(entry.contentRect.width)))
    })
    observer.observe(el)
    return () => observer.disconnect()
  }, [])
  const bars = kind === 'years'
  const color = kind === 'wealth' ? gold : green
  const top = kind === 'wealth' ? 1 : samples.reduce((n, s) => Math.max(n, s.value, s.below ?? 0), 1)
  const left = Math.max(32, formatNumber(top).length * 8 + 10)
  const right = width - 20
  const span = right - left
  const baseline = bars ? 76 : 140
  const range = baseline - 12
  const height = useCallback(
    (value: number) => (value > 0 ? Math.max(4, snap(Math.min(1, value / top) * range)) : 0),
    [top, range],
  )
  const first = samples[0].at,
    last = samples[samples.length - 1].at
  const slot = span / samples.length
  const points = useMemo(
    () =>
      samples.map((s, i) => ({
        x: snap(
          left +
            (bars ? slot * (i + 0.5) : last === first ? span / 2 : (span * (s.at - first)) / (last - first)),
        ),
        y: baseline - height(s.value),
      })),
    [samples, bars, baseline, first, height, last, left, slot, span],
  )
  const line = useMemo(() => (bars ? '' : staircase(points)), [bars, points])
  const active = Math.min(index ?? samples.length - 1, samples.length - 1)
  const cursor = points[active]
  const current = samples[active]
  const ticks = bars ? [top, -top] : [...new Set([0, Math.floor(top / 2), top])]
  const labels: number[] = []
  const gap = Math.max(48, samples[samples.length - 1].label.length * 8 + 12)
  for (let i = samples.length - 1; i >= 0; i--) {
    const after = labels[labels.length - 1]
    if (
      after === undefined ||
      (points[after].x - points[i].x >= gap && samples[after].label !== samples[i].label)
    )
      labels.push(i)
  }
  function inspect(e: PointerEvent<HTMLDivElement>) {
    const rect = e.currentTarget.getBoundingClientRect()
    const x = ((e.clientX - rect.left) * width) / rect.width
    let lo = 0,
      hi = points.length - 1
    while (lo < hi) {
      const mid = (lo + hi) >> 1
      if (x > (points[mid].x + points[mid + 1].x) / 2) lo = mid + 1
      else hi = mid
    }
    setIndex(lo)
  }
  const describe = [current.description, current.secondary].filter(Boolean).join(' · ')
  return (
    <div ref={ref} className="pixel-chart">
      <div className="pixel-readout">
        <span style={{ color }}>{current.description}</span>
        {current.secondary && <span style={{ color: rose }}>{current.secondary}</span>}
      </div>
      <div
        role="slider"
        tabIndex={0}
        aria-label={label}
        aria-valuemin={1}
        aria-valuemax={samples.length}
        aria-valuenow={active + 1}
        aria-valuetext={describe}
        onKeyDown={(e) => {
          const next = {
            ArrowLeft: active - 1,
            ArrowDown: active - 1,
            ArrowRight: active + 1,
            ArrowUp: active + 1,
            Home: 0,
            End: samples.length - 1,
          }[e.key]
          if (next === undefined) return
          e.preventDefault()
          setIndex(Math.max(0, Math.min(samples.length - 1, next)))
        }}
        onPointerMove={inspect}
        onPointerDown={inspect}
        onPointerLeave={(e) => {
          if (e.pointerType === 'mouse' && document.activeElement !== e.currentTarget) setIndex(null)
        }}
      >
        <svg
          viewBox={`0 0 ${width} 166`}
          width="100%"
          shapeRendering="crispEdges"
          role="img"
          aria-label={label}
        >
          <defs>
            <pattern id={pattern} width="6" height="6" patternUnits="userSpaceOnUse">
              <rect width="6" height="6" fill={color} opacity=".1" />
              <rect width="2" height="2" fill={color} opacity=".3" />
            </pattern>
          </defs>
          {[12, 44, 76, 108, 140].map((y) => (
            <path key={y} d={`M${left} ${y}H${right}`} stroke="#55412e" strokeDasharray="3 5" />
          ))}
          {ticks.map((v) => (
            <text key={v} x={left - 8} y={baseline - Math.sign(v) * height(Math.abs(v)) + 4} textAnchor="end">
              {formatNumber(Math.abs(v))}
            </text>
          ))}
          {kind === 'wealth' && (
            <text x={right} y={70} textAnchor="end">
              {t('dialogs.stats.stark')}
            </text>
          )}
          <path d={`M${left} ${baseline}H${right}`} stroke="#9e8157" strokeWidth="2" />
          {bars ? (
            samples.map((s, i) => {
              const w = Math.max(1, Math.min(32, Math.floor(slot * 0.68)))
              const x = points[i].x - w / 2
              return (
                <g key={i} opacity={active === i ? 1 : 0.83}>
                  {[s.value, s.below ?? 0].map((v, j) => {
                    const h = height(v),
                      y = j ? baseline + 1 : baseline - 1 - h
                    return (
                      h > 0 && (
                        <g key={j}>
                          <rect x={x} y={y} width={w} height={h} fill={j ? rose : green}>
                            <title>{j ? s.secondary : s.description}</title>
                          </rect>
                          <rect x={x} y={j ? y + h - 2 : y} width={w} height="2" fill="#fff1c4" />
                          <path
                            d={`M${x + w / 2} ${y}v${h}`}
                            stroke="#221709"
                            strokeWidth={w}
                            opacity=".28"
                            strokeDasharray="1 5"
                          />
                        </g>
                      )
                    )
                  })}
                </g>
              )
            })
          ) : (
            <>
              <path d={line + 'V140H' + points[0].x + 'Z'} fill={`url(#${pattern})`} />
              <path d={line} stroke={color} fill="none" strokeWidth="3" />
              <title>{current.description}</title>
            </>
          )}
          <path d={`M${cursor.x} 8V142`} stroke="#ffe2a6" strokeDasharray="3 3" opacity=".7" />
          <rect
            x={cursor.x - 4}
            y={cursor.y - 4}
            width="8"
            height="8"
            fill="#fff0c3"
            stroke="#432b18"
            strokeWidth="2"
          />
          {labels.reverse().map((i) => (
            <text
              key={i}
              x={Math.min(width - 6 - samples[i].label.length * 3.6, points[i].x)}
              y="159"
              textAnchor="middle"
            >
              {samples[i].label}
            </text>
          ))}
        </svg>
      </div>
    </div>
  )
}
