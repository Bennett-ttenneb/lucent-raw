import { useRef, type KeyboardEvent, type PointerEvent } from 'react'
import { SIDE_MAX, SIDE_MIN, useLayout } from '../lib/layout'

/**
 * The strips at the edges of the side panels, like Lightroom's: drag the edge between a panel and the picture to make the panel wider
 * or narrower (double-click, or the Home key, puts it back), and click the small tab at the window edge to hide or show the panel.
 */
export function PanelEdges() {
  const l = useLayout()
  const drag = useRef<{ side: 'left' | 'right'; x: number; w: number } | null>(null)

  const down = (side: 'left' | 'right') => (e: PointerEvent<HTMLDivElement>) => {
    drag.current = { side, x: e.clientX, w: side === 'left' ? l.leftW : l.rightW }
    e.currentTarget.setPointerCapture(e.pointerId)
  }
  const move = (e: PointerEvent<HTMLDivElement>) => {
    const d = drag.current
    if (!d) return
    // the left panel grows when the edge moves right, the right panel when it moves left
    useLayout.getState().setWidth(d.side, d.w + (d.side === 'left' ? e.clientX - d.x : d.x - e.clientX))
  }
  const up = () => {
    drag.current = null
  }
  const key = (side: 'left' | 'right') => (e: KeyboardEvent<HTMLDivElement>) => {
    const w = side === 'left' ? l.leftW : l.rightW
    const grow = side === 'left' ? 'ArrowRight' : 'ArrowLeft'
    const shrink = side === 'left' ? 'ArrowLeft' : 'ArrowRight'
    if (e.key === grow || e.key === shrink) {
      e.preventDefault()
      l.setWidth(side, w + (e.key === grow ? 16 : -16))
    } else if (e.key === 'Home') {
      e.preventDefault()
      l.resetWidth(side)
    }
  }

  const edge = (side: 'left' | 'right') => {
    const hidden = side === 'left' ? l.hideLeft : l.hideRight
    const w = side === 'left' ? l.leftW : l.rightW
    return (
      <>
        {!hidden && (
          <div
            className={`edge-grip ${side}`}
            role="separator"
            aria-orientation="vertical"
            aria-label={`Resize the ${side} panel`}
            aria-valuemin={SIDE_MIN}
            aria-valuemax={SIDE_MAX}
            aria-valuenow={w}
            tabIndex={0}
            title="Drag to make the panel wider or narrower. Double-click to put it back."
            onPointerDown={down(side)}
            onPointerMove={move}
            onPointerUp={up}
            onPointerCancel={up}
            onDoubleClick={() => l.resetWidth(side)}
            onKeyDown={key(side)}
          />
        )}
        <button
          type="button"
          className={`edge-tab ${side}`}
          aria-label={`${hidden ? 'Show' : 'Hide'} the ${side} panel`}
          title={`${hidden ? 'Show' : 'Hide'} the ${side} panel (${side === 'left' ? 'F7' : 'F8'})`}
          onClick={() => l.toggle(side)}
        >
          {(side === 'left') === hidden ? '▶' : '◀'}
        </button>
      </>
    )
  }
  return (
    <>
      {edge('left')}
      {edge('right')}
    </>
  )
}
