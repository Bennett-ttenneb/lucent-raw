import { useEffect, useState } from 'react'
import { useStore } from '../lib/store'
import { Dialog } from './Primitives'

const SEEN = 'lucent.tourSeen'

const STEPS = [
  { title: 'Welcome to Lucent Raw', text: 'A RAW photo organiser and editor that runs entirely on your computer. Nothing is uploaded and there is no account. This takes a minute, and you can open it again from Help > Take the tour.' },
  { title: '1. Bring photos in', text: 'Use File > Import. Your photos are never changed: edits live in the catalog, a small database inside the program\'s data folder.' },
  { title: '2. Sort the keepers', text: 'In the Library press 1 to 5 to rate, P to pick and X to reject. Cull… looks for out-of-focus, badly exposed and near-duplicate photos for you, and Undo takes any of it back.' },
  { title: '3. Edit', text: 'Develop has the main sliders, Retouch removes spots and red eyes and works on faces, and Relight changes the light. Ctrl+Z undoes, and the backslash key shows the photo before your edits.' },
  { title: '4. Share', text: 'File > Export makes files for the web, print or a client, and you can save your own presets. Print, Book and Slideshow are in the tabs along the top.' },
  { title: 'Finding things', text: 'Press Ctrl+K and type what you want to do, for example "export". Press ? for every keyboard shortcut.' },
]

/** A short welcome the first time the program starts with nothing saved yet (and from Help > Take the tour). */
export function Tour() {
  const open = useStore((s) => s.tourOpen)
  const [at, setAt] = useState(0)
  const close = (finished = false) => {
    let first = false
    try {
      first = localStorage.getItem(SEEN) === null
      localStorage.setItem(SEEN, '1')
    } catch {
      /* the tour just comes again next time */
    }
    // the first time it is finished, the page of first things to do follows
    useStore.setState({ tourOpen: false, ...(finished && first ? { getStartedOpen: true } : {}) })
  }
  useEffect(() => {
    // only in the real program (or with ?tour=1 for the tests), and only when this window has never stored anything
    const real = '__TAURI_INTERNALS__' in window || new URLSearchParams(location.search).get('tour') === '1'
    let fresh = false
    try {
      fresh = !Object.keys(localStorage).some((k) => k.startsWith('lucent.') || k.startsWith('penumbra.'))
    } catch {
      /* no storage: no tour */
    }
    if (real && fresh) useStore.setState({ tourOpen: true })
  }, [])
  useEffect(() => {
    if (open) setAt(0)
  }, [open])
  const s = STEPS[at]
  return (
    <Dialog open={open} onClose={() => close()} title={s.title}>
      <p>{s.text}</p>
      <p className="hint" role="status">
        Step {at + 1} of {STEPS.length}
      </p>
      <div className="row">
        <button type="button" className="btn" onClick={() => close(at === STEPS.length - 1)}>
          {at === STEPS.length - 1 ? 'Done' : 'Skip'}
        </button>
        <span className="grow" />
        <button type="button" className="btn" disabled={at === 0} onClick={() => setAt(at - 1)}>
          Back
        </button>
        {at < STEPS.length - 1 && (
          <button type="button" className="btn accent" autoFocus onClick={() => setAt(at + 1)}>
            Next
          </button>
        )}
      </div>
    </Dialog>
  )
}
