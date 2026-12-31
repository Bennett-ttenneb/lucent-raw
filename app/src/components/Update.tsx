import { useEffect, useState } from 'react'
import { create } from 'zustand'
import { api } from '../lib/api'
import { usePrefs } from '../lib/prefs'
import { bytesText, versionName } from '../lib/format'
import { Dialog } from './Primitives'

const SKIP_KEY = 'lucent.skippedUpdate'

/** What is known about a newer version: asked of GitHub at most once at start (when that is switched on) and on "Check now". */
export const useUpdate = create<{
  /** the version of this copy, as the installer names it */
  version: string | null
  /** the newer version, when there is one */
  latest: string | null
  /** its installer, when it can be downloaded and checked from inside the program */
  installer: { name: string; size: number } | null
  /** the version the person chose to skip, kept between runs */
  skipped: string | null
  /** whether the centred "update" box is showing */
  announce: boolean
  skip(): void
  later(): void
  showBox(): void
  /** what the last check said, in words, for Preferences */
  note: string | null
  checking: boolean
  loadVersion(): Promise<void>
  check(atStart?: boolean): Promise<void>
}>((set, get) => ({
  version: null,
  latest: null,
  installer: null,
  skipped: (() => {
    try {
      return localStorage.getItem(SKIP_KEY)
    } catch {
      return null
    }
  })(),
  announce: false,
  skip() {
    const v = get().latest
    try {
      if (v) localStorage.setItem(SKIP_KEY, v)
    } catch {
      /* just not kept */
    }
    set({ skipped: v, announce: false })
  },
  later: () => set({ announce: false }),
  showBox: () => set({ announce: true, skipped: null }),
  note: null,
  checking: false,
  async loadVersion() {
    if (get().version) return
    try {
      set({ version: await api().appVersion() })
    } catch {
      /* the version just is not shown */
    }
  },
  async check(atStart = false) {
    if (get().checking) return
    set({ checking: true, note: null })
    try {
      const u = await api().updateCheck()
      set({ version: u.current, latest: u.latest, installer: u.installer, announce: atStart && !!u.latest && u.latest !== get().skipped, note: u.latest ? `${versionName(u.latest)} is available.` : 'You have the newest version.' })
    } catch (e) {
      set({ note: (e as Error).message || String(e) })
    } finally {
      set({ checking: false })
    }
  },
}))

/** The "Buy the developer a coffee" button. It opens the donation page in the web browser, and is not there when there is no page. */
/** A line icon in the same style as the tabs, instead of an emoji (which looks different on every system). */
function DonateIcon({ d }: { d: string }) {
  return (
    <svg viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" strokeWidth="1.8" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      <path d={d} />
    </svg>
  )
}

export function DonateButton({ small = false }: { small?: boolean }) {
  const [url, setUrl] = useState<string | null>(null)
  const [card, setCard] = useState<string | null>(null)
  useEffect(() => {
    api()
      .donateUrl()
      .then(setUrl)
      .catch(() => undefined)
    api()
      .cardUrl()
      .then(setCard)
      .catch(() => undefined)
  }, [])
  if (!url && !card) return null
  const cls = `btn ${small ? 'sm ' : ''}donate`
  return (
    <>
      <p className="hint">If it is useful to you, you can help the developer keep making it.</p>
      {url && (
        <button type="button" className={cls} onClick={() => void api().donateOpen()} title="Opens the donation page in your web browser. Nothing is sent from the program.">
          <DonateIcon d="M4 9h12v5a5 5 0 0 1-5 5H9a5 5 0 0 1-5-5V9zM16 10h2a2.5 2.5 0 0 1 0 5h-2M8 3v3M12 3v3" />
          Buy the developer a coffee
        </button>
      )}
      {card && (
        <button type="button" className={cls} onClick={() => void api().cardOpen()} title="Opens a card payment page in your web browser (no PayPal account needed). Nothing is sent from the program.">
          <DonateIcon d="M3 7a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V7zM3 10h18M7 15h4" />
          Pay by card
        </button>
      )}
    </>
  )
}

/**
 * The box in the middle of the window that offers a newer version at start: Update now (downloads the installer, checks it against
 * GitHub's checksum, starts it and closes the program) or Skip this update (not offered again until a still newer one is published).
 * Escape or closing it asks again next time. Where the program cannot update itself (Linux), it opens the release page instead.
 */
export function UpdatePrompt() {
  const { latest, installer, announce, version } = useUpdate()
  const [busy, setBusy] = useState(false)
  const [err, setErr] = useState<string | null>(null)
  const [got, setGot] = useState<[number, number]>([0, 0])
  useEffect(() => {
    if (!busy) return
    const t = setInterval(() => void api().updateProgress().then(setGot).catch(() => undefined), 500)
    return () => clearInterval(t)
  }, [busy])
  if (!latest) return null
  const install = async () => {
    setErr(null)
    setBusy(true)
    try {
      await api().updateInstall(latest) // the program closes itself once the installer has started
    } catch (e) {
      setErr((e as Error).message || String(e))
      setBusy(false)
    }
  }
  return (
    <Dialog open={announce} onClose={() => useUpdate.getState().later()} title={`${versionName(latest)} is ready`} busy={busy}>
      <p>
        A newer version of Lucent Raw is available{version ? ` (you have ${versionName(version)})` : ''}.
        {installer ? ' Update now downloads it from GitHub, checks it, and starts the installer; Lucent Raw closes so it can be replaced. Your photos and catalog are not touched.' : ' Update now opens its download page.'}
      </p>
      {busy && (
        <p role="status">
          {got[1] > 0 ? `Downloading… ${bytesText(got[0])} of ${bytesText(got[1])}` : 'Starting the download…'}
          <progress max={got[1] || 1} value={got[0]} style={{ display: 'block', width: '100%', marginTop: 8 }} />
        </p>
      )}
      {err && <p className="err" role="alert">{err} You can still use the download page.</p>}
      <div className="row" style={{ justifyContent: 'flex-end', marginTop: 16 }}>
        {err && (
          <button type="button" className="btn" onClick={() => void api().updateOpen(latest)}>
            Open the download page
          </button>
        )}
        <button type="button" className="btn" disabled={busy} onClick={() => useUpdate.getState().skip()}>
          Skip this update
        </button>
        <button type="button" className="btn accent" disabled={busy} autoFocus onClick={() => (installer ? void install() : (void api().updateOpen(latest), useUpdate.getState().later()))}>
          Update now
        </button>
      </div>
    </Dialog>
  )
}

/** A small button in the header when a newer version has been published. It opens that release's page in the web browser. */
export function UpdateChip() {
  const latest = useUpdate((s) => s.latest)
  useEffect(() => {
    void useUpdate.getState().loadVersion()
    // once at start, and only if the person has left it switched on
    if (usePrefs.getState().checkUpdates) void useUpdate.getState().check(true)
  }, [])
  if (!latest) return null
  return (
    <button type="button" className="btn sm licence-chip" data-state="trial" onClick={() => useUpdate.getState().showBox()} title="A newer version is on GitHub. Click to update now or skip it.">
      {versionName(latest)} is available
    </button>
  )
}

/** The update part of Preferences: the switch, "Check now", and what the last check said. */
export function UpdateSection() {
  const { latest, note, checking } = useUpdate()
  const on = usePrefs((s) => s.checkUpdates)
  const [store, setStore] = useState(false)
  useEffect(() => {
    api()
      .storeCopy()
      .then(setStore)
      .catch(() => undefined)
  }, [])
  if (store)
    return (
      <fieldset className="export-group">
        <legend>Updates</legend>
        <p>The Microsoft Store keeps this copy up to date.</p>
      </fieldset>
    )
  return (
    <fieldset className="export-group">
      <legend>Updates</legend>
      <label>
        <input type="checkbox" checked={on} onChange={(e) => usePrefs.getState().setCheckUpdates(e.target.checked)} /> Look for a newer version when the program starts
      </label>
      <p className="hint">This asks GitHub for the list of Lucent Raw's releases. Nothing about you, your photos or your catalog is sent, and nothing is downloaded or installed by itself: you are shown the page and decide.</p>
      <div className="row">
        <button type="button" className="btn sm" aria-busy={checking} disabled={checking} onClick={() => void useUpdate.getState().check()}>
          {checking ? 'Checking…' : 'Check now'}
        </button>
        {latest && (
          <button type="button" className="btn sm" onClick={() => void api().updateOpen(latest)}>
            Open the download page
          </button>
        )}
      </div>
      {note && (
        <p className="hint" role="status">
          {note}
        </p>
      )}
    </fieldset>
  )
}
