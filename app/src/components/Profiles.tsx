import { useEffect, useState } from 'react'
import { api } from '../lib/api'
import { useDevelop } from '../lib/develop'
import { PROFILES, type DcpItem } from '../lib/types'
import { Dialog } from './Primitives'
import { SliderRow } from './SliderRow'

const labelOf = (id: string) => (id.startsWith('dcp:') ? id.slice(4) : PROFILES.find((p) => p.id === id)?.label ?? 'Standard')

/** The profile of the open photo: the look it starts from. Browse shows the photo itself in every profile. */
export function ProfileRow() {
  const profile = useDevelop((s) => s.recipe.profile)
  const amount = useDevelop((s) => s.recipe.profileAmount)
  const [browsing, setBrowsing] = useState(false)
  return (
    <fieldset className="sgroup">
      <legend>Profile</legend>
      <div className="row">
        <span className="trunc" role="status">
          {labelOf(profile)}
        </span>
        <button type="button" className="btn sm" onClick={() => setBrowsing(true)} title="See the photo in every profile">
          Browse profiles…
        </button>
      </div>
      {profile !== '' && (
        <SliderRow
          id="profile-amount"
          label="Profile amount"
          value={amount}
          min={0}
          max={200}
          step={1}
          digits={0}
          neutral={100}
          onLive={(v) => useDevelop.getState().live({ profileAmount: v })}
          onCommit={() => void useDevelop.getState().commit({ label: 'Profile amount', deltaText: null, valueText: String(Math.round(useDevelop.getState().recipe.profileAmount)) })}
          onReset={() => void useDevelop.getState().setAndCommit({ profileAmount: 100 }, { label: 'Reset profile amount', deltaText: null, valueText: '100' })}
        />
      )}
      {profile.startsWith('dcp:') && <p className="hint">A camera profile from a DCP file: its colour looks and tone curve. The camera's own colour matrices in the file are not used.</p>}
      <ProfileBrowser open={browsing} onClose={() => setBrowsing(false)} />
    </fieldset>
  )
}

/** A look from a .cube file (the open 3D colour table format): chosen from the ones taken in, or one more from the computer. */
export function LookRow() {
  const look = useDevelop((s) => s.recipe.look)
  const amount = useDevelop((s) => s.recipe.lookAmount)
  const [items, setItems] = useState<DcpItem[]>([])
  const [problem, setProblem] = useState<string | null>(null)
  useEffect(() => {
    void api().lookList().then(setItems).catch(() => undefined)
  }, [])
  const choose = (id: string) => void useDevelop.getState().setAndCommit({ look: id }, { label: id ? 'Look' : 'Remove look', deltaText: null, valueText: id ? id.slice(4) : null })
  const add = async () => {
    setProblem(null)
    try {
      const it = await api().lookChoose()
      if (!it) return
      setItems(await api().lookList())
      choose(it.id)
    } catch (e) {
      setProblem(typeof e === 'string' ? e : (e as Error).message)
    }
  }
  return (
    <fieldset className="sgroup">
      <legend>Look</legend>
      <div className="row">
        <select className="field" aria-label="Look" value={look} onChange={(e) => choose(e.target.value)}>
          <option value="">None</option>
          {items.map((i) => (
            <option key={i.id} value={i.id}>
              {i.label}
            </option>
          ))}
          {look !== '' && !items.some((i) => i.id === look) && <option value={look}>{look.slice(4)} (file missing)</option>}
        </select>
        <button type="button" className="btn sm" onClick={() => void add()} title="Take in a .cube look from your computer">
          Add a look…
        </button>
      </div>
      {look !== '' && (
        <SliderRow
          id="look-amount"
          label="Look amount"
          value={amount}
          min={0}
          max={100}
          step={1}
          digits={0}
          neutral={100}
          onLive={(v) => useDevelop.getState().live({ lookAmount: v })}
          onCommit={() => void useDevelop.getState().commit({ label: 'Look amount', deltaText: null, valueText: String(Math.round(useDevelop.getState().recipe.lookAmount)) })}
          onReset={() => void useDevelop.getState().setAndCommit({ lookAmount: 100 }, { label: 'Reset look amount', deltaText: null, valueText: '100' })}
        />
      )}
      {problem && (
        <p className="err" role="alert">
          {problem}
        </p>
      )}
      <p className="hint">A .cube file is the open colour-table format other editors and free look packs use. It is put on last, after your sliders.</p>
    </fieldset>
  )
}

function ProfileBrowser({ open, onClose }: { open: boolean; onClose: () => void }) {
  const photoId = useDevelop((s) => s.photoId)
  const recipe = useDevelop((s) => s.recipe)
  const version = useDevelop((s) => s.version)
  const choose = (id: string) => {
    onClose()
    if (id === recipe.profile) return
    void useDevelop.getState().setAndCommit({ profile: id, profileAmount: 100 }, { label: `Profile: ${labelOf(id)}`, deltaText: null, valueText: labelOf(id) })
  }
  return (
    <Dialog open={open} onClose={onClose} title="Profiles" wide>
      <div className="form">
        <p className="hint">A profile is the look the photo starts from, before the sliders. Each picture below is your photo with that profile on it.</p>
        <ul className="profile-grid" aria-label="Profiles">
          {PROFILES.map((p) => (
            <li key={p.id || 'standard'}>
              <button type="button" className="profile-tile" aria-pressed={recipe.profile === p.id} onClick={() => choose(p.id)}>
                {photoId !== null && <img src={api().renderUrl(photoId, { ...recipe, profile: p.id, profileAmount: 100 }, version, 240)} alt="" draggable={false} />}
                <strong>{p.label}</strong>
                <small>{p.note}</small>
              </button>
            </li>
          ))}
        </ul>
        <CameraProfiles open={open} choose={choose} />
      </div>
      <div className="dialog-foot">
        <button type="button" className="btn" onClick={onClose}>
          Close
        </button>
      </div>
    </Dialog>
  )
}

/** Camera profiles from DCP files: the ones made for this photo's camera, a search, and a button to bring in a file. */
function CameraProfiles({ open, choose }: { open: boolean; choose: (id: string) => void }) {
  const photoId = useDevelop((s) => s.photoId)
  const recipe = useDevelop((s) => s.recipe)
  const version = useDevelop((s) => s.version)
  const [mine, setMine] = useState<DcpItem[]>([])
  const [others, setOthers] = useState(0)
  const [query, setQuery] = useState('')
  const [found, setFound] = useState<DcpItem[]>([])
  const [problem, setProblem] = useState<string | null>(null)
  useEffect(() => {
    if (!open || photoId === null) return
    let live = true
    void api()
      .dcpList(photoId)
      .then((r) => {
        if (live) {
          setMine(r.mine)
          setOthers(r.others)
        }
      })
    return () => {
      live = false
    }
  }, [open, photoId])
  const search = async (q: string) => {
    setQuery(q)
    setFound(q.trim().length < 2 ? [] : await api().dcpSearch(q.trim()))
  }
  const bringIn = async () => {
    setProblem(null)
    try {
      const item = await api().dcpChoose()
      if (item) choose(item.id)
    } catch (e) {
      setProblem(String(e))
    }
  }
  const tile = (d: DcpItem) => (
    <li key={d.id}>
      <button type="button" className="profile-tile" aria-pressed={recipe.profile === d.id} onClick={() => choose(d.id)}>
        {photoId !== null && <img src={api().renderUrl(photoId, { ...recipe, profile: d.id, profileAmount: 100 }, version, 240)} alt="" draggable={false} />}
        <strong>{d.label}</strong>
      </button>
    </li>
  )
  return (
    <section aria-label="Camera profiles">
      <h3>Camera profiles</h3>
      <p className="hint">
        These are DCP files, such as the ones Adobe's programs keep on this computer. The program does not come with any: it reads the ones you have. {others > 0 ? `${others} others are on this computer.` : ''}
      </p>
      {mine.length > 0 ? <ul className="profile-grid" aria-label="Profiles for this camera">{mine.map(tile)}</ul> : <p className="hint">No profile for this photo's camera was found on this computer.</p>}
      <div className="row">
        <input type="search" aria-label="Search camera profiles" placeholder="Search by name, e.g. Nikon D850 landscape" value={query} onChange={(e) => void search(e.target.value)} />
        <button type="button" className="btn sm" onClick={() => void bringIn()}>
          Open a .dcp file…
        </button>
      </div>
      {problem && <p role="alert" className="hint">{problem}</p>}
      {found.length > 0 && <ul className="profile-grid" aria-label="Search results">{found.map(tile)}</ul>}
    </section>
  )
}
