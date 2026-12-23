import { useEffect, useMemo, useRef, useState } from 'react'
import { useDevelop } from '../lib/develop'
import { menusFor } from '../lib/menus'
import { useStore } from '../lib/store'
import { Dialog } from './Primitives'

/** Ctrl+K: every command of the menu bar in one list, found by typing a few of its words. Arrow keys move, Enter runs, Escape closes. */
export function CommandPalette() {
  const open = useStore((s) => s.paletteOpen)
  const module = useStore((s) => s.module)
  const hasPhoto = useStore((s) => s.photoAt(s.active) !== undefined)
  const hasCopied = useDevelop((s) => s.clipboard !== null)
  const [text, setText] = useState('')
  const [at, setAt] = useState(0)
  const list = useRef<HTMLUListElement>(null)
  const close = () => useStore.setState({ paletteOpen: false })

  const all = useMemo(
    () => (open ? menusFor(module, hasPhoto, hasCopied).flatMap((m) => m.items.flatMap((i) => (i === 'line' ? [] : [{ ...i, menu: m.title }]))) : []),
    [open, module, hasPhoto, hasCopied],
  )
  const shown = useMemo(() => {
    const words = text.toLowerCase().split(/\s+/).filter(Boolean)
    return all.filter((c) => words.every((w) => `${c.menu} ${c.label}`.toLowerCase().includes(w))).slice(0, 50)
  }, [all, text])

  useEffect(() => {
    if (open) {
      setText('')
      setAt(0)
    }
  }, [open])
  useEffect(() => setAt(0), [text])
  useEffect(() => list.current?.children[at]?.scrollIntoView({ block: 'nearest' }), [at])

  const run = (i: number) => {
    const c = shown[i]
    if (!c || c.disabled) return
    close()
    setTimeout(() => c.run(), 0) // after the window has closed, so a command that opens its own window is not shut with it
  }

  return (
    <Dialog open={open} onClose={close} title="Command palette">
      <input
        className="field"
        type="text"
        role="combobox"
        aria-expanded="true"
        aria-controls="palette-list"
        aria-activedescendant={shown[at] ? `palette-${at}` : undefined}
        aria-label="Type what you want to do"
        placeholder="Type what you want to do, for example: export, rotate, undo"
        autoFocus
        value={text}
        onChange={(e) => setText(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'ArrowDown') {
            e.preventDefault()
            setAt((a) => Math.min(shown.length - 1, a + 1))
          } else if (e.key === 'ArrowUp') {
            e.preventDefault()
            setAt((a) => Math.max(0, a - 1))
          } else if (e.key === 'Enter') {
            e.preventDefault()
            run(at)
          }
        }}
      />
      {shown.length === 0 ? (
        <p className="hint" role="status">
          Nothing in the menus matches that.
        </p>
      ) : (
        <ul id="palette-list" ref={list} role="listbox" aria-label="Commands" className="palette-list">
          {shown.map((c, i) => (
            <li key={`${c.menu}-${c.label}`} id={`palette-${i}`} role="option" aria-selected={i === at} aria-disabled={c.disabled ? true : undefined} title={c.disabled} className={i === at ? 'on' : ''} onMouseMove={() => setAt(i)} onClick={() => run(i)}>
              <span>
                <span className="dim">{c.menu}: </span>
                {c.label}
              </span>
              {c.keys && <kbd>{c.keys}</kbd>}
            </li>
          ))}
        </ul>
      )}
    </Dialog>
  )
}
