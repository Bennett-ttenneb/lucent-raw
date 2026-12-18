import { useEffect, useLayoutEffect, useRef, useState } from 'react'
import { createPortal } from 'react-dom'
import { useContextMenu, type CtxEntry, type CtxItem } from '../lib/context'

function Items({ items, onDone, sub, label }: { items: CtxEntry[]; onDone: () => void; sub?: boolean; label?: string }) {
  const [open, setOpen] = useState<number | null>(null)
  const list = useRef<HTMLDivElement>(null)
  const move = (dir: 1 | -1) => {
    const b = Array.from(list.current?.querySelectorAll<HTMLElement>(':scope > [role=menuitem]:not([aria-disabled=true])') ?? [])
    if (!b.length) return
    const at = b.indexOf(document.activeElement as HTMLElement)
    b[(at + dir + b.length) % b.length].focus()
  }
  return (
    <div
      ref={list}
      className={sub ? 'ctx-menu ctx-sub' : 'ctx-menu'}
      role="menu"
      aria-label={label}
      onKeyDown={(e) => {
        if (e.key === 'ArrowDown') (e.preventDefault(), e.stopPropagation(), move(1))
        else if (e.key === 'ArrowUp') (e.preventDefault(), e.stopPropagation(), move(-1))
        else if (e.key === 'ArrowLeft' && sub) (e.preventDefault(), e.stopPropagation(), (e.currentTarget.parentElement as HTMLElement | null)?.focus())
      }}
    >
      {items.map((it, i) =>
        it === 'line' ? (
          <hr key={i} role="separator" />
        ) : (
          <Row
            key={i}
            item={it}
            open={open === i}
            onOpen={() => setOpen(i)}
            onClose={() => setOpen(null)}
            onDone={onDone}
          />
        ),
      )}
    </div>
  )
}

function Row({ item, open, onOpen, onClose, onDone }: { item: CtxItem; open: boolean; onOpen: () => void; onClose: () => void; onDone: () => void }) {
  const off = item.disabled !== undefined
  return (
    <div className="ctx-wrap" onMouseEnter={() => (item.submenu ? onOpen() : onClose())}>
      <button
        type="button"
        role="menuitem"
        className={item.danger ? 'danger' : undefined}
        aria-disabled={off || undefined}
        aria-haspopup={item.submenu ? 'menu' : undefined}
        aria-expanded={item.submenu ? open : undefined}
        title={item.disabled}
        onClick={() => {
          if (off) return
          if (item.submenu) return onOpen()
          onDone()
          item.run?.()
        }}
        onKeyDown={(e) => {
          if (e.key === 'ArrowRight' && item.submenu) {
            e.preventDefault()
            e.stopPropagation()
            onOpen()
            requestAnimationFrame(() => (e.currentTarget.parentElement?.querySelector('.ctx-sub [role=menuitem]') as HTMLElement | null)?.focus())
          }
        }}
      >
        <span>{item.label}</span>
        {item.keys && <kbd>{item.keys}</kbd>}
        {item.submenu && <span aria-hidden>›</span>}
      </button>
      {item.submenu && open && <Items items={item.submenu} onDone={onDone} sub />}
    </div>
  )
}

/** The one right-click menu of the program: shown where the pointer was, closed by a click elsewhere, Escape, scrolling or a resize. */
export function ContextMenu() {
  const { at, title, items, hide } = useContextMenu()
  const box = useRef<HTMLDivElement>(null)
  const [pos, setPos] = useState<{ left: number; top: number } | null>(null)
  useLayoutEffect(() => {
    if (!at || !box.current) return setPos(null)
    const r = box.current.getBoundingClientRect()
    setPos({ left: Math.max(4, Math.min(at.x, window.innerWidth - r.width - 4)), top: Math.max(4, Math.min(at.y, window.innerHeight - r.height - 4)) })
  }, [at, items])
  useEffect(() => {
    if (!at) return
    const away = (e: Event) => {
      if (!box.current?.contains(e.target as Node)) hide()
    }
    // Escape closes the menu and nothing else (not the dialog the menu is in)
    const esc = (e: KeyboardEvent) => {
      if (e.key !== 'Escape') return
      e.preventDefault()
      e.stopPropagation()
      hide()
    }
    window.addEventListener('mousedown', away, true)
    window.addEventListener('keydown', esc, true)
    window.addEventListener('blur', hide)
    window.addEventListener('resize', hide)
    window.addEventListener('wheel', hide, { passive: true })
    return () => {
      window.removeEventListener('mousedown', away, true)
      window.removeEventListener('keydown', esc, true)
      window.removeEventListener('blur', hide)
      window.removeEventListener('resize', hide)
      window.removeEventListener('wheel', hide)
    }
  }, [at, hide])
  useEffect(() => {
    if (at && pos) requestAnimationFrame(() => (box.current?.querySelector('[role=menuitem]:not([aria-disabled=true])') as HTMLElement | null)?.focus())
  }, [at, pos])
  if (!at) return null
  // inside an open dialog the page behind is out of reach, so the menu goes inside that dialog to be clickable
  const host = Array.from(document.querySelectorAll('dialog[open]')).pop() ?? document.body
  return createPortal(
    <div ref={box} className="ctx-root" style={{ left: pos?.left ?? at.x, top: pos?.top ?? at.y, visibility: pos ? 'visible' : 'hidden' }} onContextMenu={(e) => e.preventDefault()}>
      <Items items={items} onDone={hide} label={`${title} options`} />
    </div>,
    host,
  )
}
