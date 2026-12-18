import type { MouseEvent as ReactMouseEvent } from 'react'
import { create } from 'zustand'
import { useDevelop } from './develop'
import { menusFor, type MenuItem } from './menus'
import { useStore } from './store'

/** One line of a right-click menu: an action, or a smaller menu that opens beside it. */
export interface CtxItem {
  label: string
  keys?: string
  run?: () => void
  /** why it does nothing right now, shown as its tooltip and the item is dimmed */
  disabled?: string
  danger?: boolean
  submenu?: CtxEntry[]
}
export type CtxEntry = CtxItem | 'line'

interface CtxState {
  at: { x: number; y: number } | null
  title: string
  items: CtxEntry[]
  show(x: number, y: number, title: string, items: CtxEntry[]): void
  hide(): void
}

export const useContextMenu = create<CtxState>((set) => ({
  at: null,
  title: '',
  items: [],
  show: (x, y, title, items) => set({ at: { x, y }, title, items }),
  hide: () => set({ at: null }),
}))

/** Open a right-click menu where the pointer is, and keep the browser's own menu away. */
export function showMenu(e: { clientX: number; clientY: number; preventDefault(): void; stopPropagation?(): void }, title: string, items: CtxEntry[]) {
  e.preventDefault()
  e.stopPropagation?.()
  useContextMenu.getState().show(e.clientX, e.clientY, title, items)
}

const toCtx = (m: MenuItem): CtxItem => ({ label: m.label, keys: m.keys, run: m.run, disabled: m.disabled })

/** Pick items out of the menu bar's own menus by name, so a right-click menu does exactly what the menu bar does. */
function pick(entries: (MenuItem | 'line')[], labels: (string | 'line')[]): CtxEntry[] {
  const out: CtxEntry[] = []
  for (const l of labels) {
    if (l === 'line') {
      if (out.length && out[out.length - 1] !== 'line') out.push('line')
      continue
    }
    const hit = entries.find((x): x is MenuItem => x !== 'line' && x.label === l)
    if (hit) out.push(toCtx(hit))
  }
  while (out[out.length - 1] === 'line') out.pop()
  return out
}

/** The right-click menu of a photo (in the grid, the filmstrip or the big picture). */
export function photoMenu(): CtxEntry[] {
  const ui = useStore.getState()
  const hasCopied = useDevelop.getState().clipboard !== null
  const menus = menusFor(ui.module, true, hasCopied)
  const all = (t: string) => (menus.find((m) => m.title === t)?.items ?? []).filter((x): x is MenuItem => x !== 'line')
  const photo = all('Photo')
  const edit = all('Edit')
  const file = all('File')
  const library = ui.module === 'library'
  const editing = ui.module === 'develop' || ui.module === 'retouch' || ui.module === 'relight'
  const rate: CtxEntry[] = pick(photo, ['Rate 1 star', 'Rate 2 stars', 'Rate 3 stars', 'Rate 4 stars', 'Rate 5 stars', 'Clear rating'])
  const labels: CtxEntry[] = pick(photo, ['Colour label: red', 'Colour label: yellow', 'Colour label: green', 'Colour label: blue', 'Colour label: purple', 'Colour label: none'])
  const n = ui.targetIds().length
  return [
    ...(library
      ? ([
          {
            label: n > 1 ? `Open in Develop` : 'Open in Develop',
            run: () => {
              useStore.setState({ module: 'develop' })
            },
          },
          'line',
        ] as CtxEntry[])
      : []),
    ...(editing ? [...pick(edit, ['Undo', 'Redo']), ...pick(photo, ['Auto tone', 'Auto white balance']), ...pick(edit, ['Reset all']), 'line' as const] : []),
    ...pick(photo, ['Pick', 'Reject', 'Unflag']),
    { label: 'Rating', submenu: rate },
    { label: 'Colour label', submenu: labels },
    'line',
    ...pick(photo, ['Add to or take out of the Quick Collection']),
    ...pick(edit, ['Copy settings', 'Paste settings', 'Paste settings onto the selection']),
    'line',
    ...pick(photo, ['Rotate left', 'Rotate right', 'Virtual copy']),
    'line',
    ...pick(file, ['Export…']),
    ...pick(photo, ['Open in external editor']),
    ...(library ? pick(photo, ['Remove from catalog…']).map((i) => ({ ...(i as CtxItem), danger: true })) : []),
  ]
}

/** Cut, copy, paste and select all, for a text box. */
export function textMenu(el: HTMLInputElement | HTMLTextAreaElement | HTMLElement): CtxEntry[] {
  const editable = !(el as HTMLInputElement).readOnly && !(el as HTMLInputElement).disabled
  const hasSel = (() => {
    const i = el as HTMLInputElement
    if (typeof i.selectionStart === 'number') return i.selectionStart !== i.selectionEnd
    return (window.getSelection()?.toString().length ?? 0) > 0
  })()
  const cmd = (c: string) => () => {
    el.focus()
    document.execCommand(c)
  }
  return [
    { label: 'Cut', keys: 'Ctrl+X', run: cmd('cut'), disabled: !editable ? 'This box cannot be changed' : hasSel ? undefined : 'Select some text first' },
    { label: 'Copy', keys: 'Ctrl+C', run: cmd('copy'), disabled: hasSel ? undefined : 'Select some text first' },
    {
      label: 'Paste',
      keys: 'Ctrl+V',
      run: () => {
        el.focus()
        void navigator.clipboard
          .readText()
          .then((t) => document.execCommand('insertText', false, t))
          .catch(() => document.execCommand('paste'))
      },
      disabled: editable ? undefined : 'This box cannot be changed',
    },
    'line',
    {
      label: 'Select all',
      keys: 'Ctrl+A',
      run: () => {
        el.focus()
        if (typeof (el as HTMLInputElement).select === 'function') (el as HTMLInputElement).select()
        else document.execCommand('selectAll')
      },
    },
  ]
}

const isText = (el: Element | null): el is HTMLInputElement | HTMLTextAreaElement => {
  if (!el) return false
  if (el instanceof HTMLTextAreaElement) return true
  if (el instanceof HTMLInputElement) return ['text', 'search', 'email', 'url', 'tel', 'password', 'number', ''].includes(el.type)
  return false
}

/**
 * Everywhere that has no right-click menu of its own: a text box gets Cut, Copy, Paste and Select all; selected text gets Copy; the rest
 * of the window gets nothing, rather than the browser's own menu (Back, Refresh, Save as, Print...).
 */
export function installContextMenus(): () => void {
  const onMenu = (e: MouseEvent) => {
    if (e.defaultPrevented) return // a part of the program has already shown its own
    const t = e.target as Element | null
    e.preventDefault()
    const field = t?.closest?.('input, textarea, [contenteditable=""], [contenteditable="true"]') ?? null
    if (field && (isText(field) || (field as HTMLElement).isContentEditable)) {
      useContextMenu.getState().show(e.clientX, e.clientY, 'Text', textMenu(field as HTMLElement))
      return
    }
    if ((window.getSelection()?.toString().length ?? 0) > 0) {
      useContextMenu.getState().show(e.clientX, e.clientY, 'Text', [{ label: 'Copy', keys: 'Ctrl+C', run: () => document.execCommand('copy') }])
      return
    }
    useContextMenu.getState().hide()
  }
  document.addEventListener('contextmenu', onMenu)
  return () => document.removeEventListener('contextmenu', onMenu)
}

/** Right-click on a photo cell: the photo joins the selection first if it is not in it, as in every photo program. */
export function selectForMenu(id: number, index: number) {
  const s = useStore.getState()
  if (!s.selected.has(id)) s.clickIndex(index, 'single')
}

export type { ReactMouseEvent }
