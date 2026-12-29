import { useStore } from '../lib/store'
import { Dialog } from './Primitives'

interface Card {
  title: string
  text: string
  button: string
  run: () => void
  needsPhoto?: boolean
}

/** A page of first things to do, each with a button that does it. Opens after the tour, and from Help > Get started. */
export function GetStarted() {
  const open = useStore((s) => s.getStartedOpen)
  const hasPhoto = useStore((s) => s.photoAt(s.active) !== undefined)
  const close = () => useStore.setState({ getStartedOpen: false })
  const go = (patch: Partial<ReturnType<typeof useStore.getState>>) => () => {
    close()
    useStore.setState(patch)
  }
  const cards: Card[] = [
    { title: '1. Bring your photos in', text: 'Import copies or adds photos from a folder or a card. Your original files are never changed.', button: 'Import photos…', run: go({ importOpen: true }) },
    { title: '2. Sort the keepers', text: 'Press 1 to 5 to rate, P to pick, X to reject. Cull finds out-of-focus, badly exposed and near-duplicate photos for you.', button: 'Cull…', run: go({ cullOpen: true }), needsPhoto: true },
    { title: '3. Edit a photo', text: 'Select a photo, then open Develop for the main sliders. Ctrl+Z undoes, and the backslash key shows the photo before your changes.', button: 'Open Develop', run: go({ module: 'develop' }), needsPhoto: true },
    { title: '4. Export', text: 'Make files for the web, print or a client. Tick Before and after side by side to save the original and your edit in one picture.', button: 'Export…', run: go({ exportOpen: true }), needsPhoto: true },
    { title: '5. Find things fast', text: 'Press Ctrl+K and type what you want to do, such as "export", "radial mask" or "undo". Press ? for every keyboard shortcut.', button: 'Show the shortcuts', run: go({ helpOpen: true }) },
  ]
  return (
    <Dialog open={open} onClose={close} title="Get started with Lucent Raw">
      <p className="hint">Nothing is uploaded and there is no account. Everything stays on your computer. Open this again from the Help menu.</p>
      <ol className="getstarted">
        {cards.map((c) => (
          <li key={c.title}>
            <strong>{c.title}</strong>
            <p>{c.text}</p>
            <button type="button" className="btn sm" disabled={c.needsPhoto && !hasPhoto} title={c.needsPhoto && !hasPhoto ? 'Import and select a photo first' : undefined} onClick={c.run}>
              {c.button}
            </button>
          </li>
        ))}
      </ol>
      <div className="row">
        <button type="button" className="btn" onClick={go({ tourOpen: true })}>
          Take the short tour
        </button>
        <span className="grow" />
        <button type="button" className="btn accent" autoFocus onClick={close}>
          Close
        </button>
      </div>
    </Dialog>
  )
}
