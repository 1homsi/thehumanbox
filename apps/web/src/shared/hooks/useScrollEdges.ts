import { useEffect, useState } from 'react'

export type ScrollEdges = { before: boolean; after: boolean }

export function scrollEdges(
  el: Pick<HTMLElement, 'scrollLeft' | 'clientWidth' | 'scrollWidth'>,
): ScrollEdges {
  return {
    before: el.scrollLeft > 1,
    after: el.scrollLeft + el.clientWidth < el.scrollWidth - 1,
  }
}

export function scrollEdgeClasses(edges: ScrollEdges): string {
  return ['scroll-edges', edges.before && 'more-before', edges.after && 'more-after']
    .filter(Boolean)
    .join(' ')
}

export function useScrollEdges<T extends HTMLElement>(): [(el: T | null) => void, ScrollEdges] {
  const [el, setEl] = useState<T | null>(null)
  const [edges, setEdges] = useState<ScrollEdges>({ before: false, after: false })
  useEffect(() => {
    if (!el) return
    const measure = () => {
      const next = scrollEdges(el)
      setEdges((prev) => (prev.before === next.before && prev.after === next.after ? prev : next))
    }
    measure()
    el.addEventListener('scroll', measure, { passive: true })
    const obs = typeof ResizeObserver === 'undefined' ? null : new ResizeObserver(measure)
    if (obs) {
      obs.observe(el)
      for (const child of el.children) obs.observe(child)
    }
    return () => {
      el.removeEventListener('scroll', measure)
      obs?.disconnect()
    }
  }, [el])
  return [setEl, edges]
}
