import { useEffect, useState } from 'react'
import { api } from '../lib/api'
import { useStore } from '../lib/store'
import { betaNumber, RELEASES, releasesSince, type Release } from '../lib/whatsNew'
import { Dialog } from './Primitives'

const LAST = 'lucent.lastVersion'

/** After an update: what changed since the version that was last shown. Never on a fresh install (the tour is for that). Also Help > What's new. */
export function WhatsNew() {
  const open = useStore((s) => s.whatsNewOpen)
  const [releases, setReleases] = useState<Release[]>([])
  const [version, setVersion] = useState<string | null>(null)

  useEffect(() => {
    // only in the real program (or with ?whatsnew=1 for the tests)
    const real = '__TAURI_INTERNALS__' in window || new URLSearchParams(location.search).get('whatsnew') === '1'
    if (!real) return
    void api()
      .appVersion()
      .then((v) => {
        setVersion(v)
        let last: string | null = null
        let used = false
        try {
          last = localStorage.getItem(LAST)
          used = Object.keys(localStorage).some((k) => (k.startsWith('lucent.') && k !== LAST) || k.startsWith('penumbra.'))
          if (last === v) return
          if (last === null && !used) return void localStorage.setItem(LAST, v) // a fresh install: the tour, not this
        } catch {
          return
        }
        const list = releasesSince(last, v)
        if (list.length === 0) return void localStorage.setItem(LAST, v)
        setReleases(list)
        useStore.setState({ whatsNewOpen: true })
      })
      .catch(() => {})
  }, [])

  // from the Help menu: the newest few
  useEffect(() => {
    if (open && releases.length === 0) setReleases(RELEASES.slice(0, 3))
  }, [open, releases.length])

  const close = () => {
    try {
      if (version && betaNumber(version) > 0) localStorage.setItem(LAST, version)
    } catch {
      /* it just shows again next time */
    }
    useStore.setState({ whatsNewOpen: false })
  }
  return (
    <Dialog open={open} onClose={close} title="What's new in Lucent Raw">
      {releases.map((r) => (
        <section key={r.version} aria-label={`Beta ${betaNumber(r.version)}`}>
          <h3>Beta {betaNumber(r.version)}</h3>
          <ul>
            {r.items.map((t) => (
              <li key={t}>{t}</li>
            ))}
          </ul>
        </section>
      ))}
      <div className="row">
        <span className="grow" />
        <button type="button" className="btn accent" autoFocus onClick={close}>
          Got it
        </button>
      </div>
    </Dialog>
  )
}
