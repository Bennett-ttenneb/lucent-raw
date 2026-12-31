import { api } from '../lib/api'
import { useJobs, type Job } from '../lib/jobs'
import { plural } from '../lib/format'
import { useState } from 'react'
import { ProgressBar } from './Primitives'

function line(j: Job) {
  if (j.state === 'waiting') return 'Waiting for the one before it'
  if (j.state === 'running') return `${j.done} of ${j.total}`
  if (j.state === 'failed') return j.error ?? 'It did not finish.'
  const r = j.result
  if (!r) return j.note ?? 'Done'
  const wrote = `Wrote ${plural(r.written, 'file')}${r.stopped ? `, stopped before the other ${r.stopped}` : ''}`
  return r.failed.length ? `${wrote}, ${r.failed.length} failed: ${r.failed[0]}` : wrote
}

/** Jobs that run while the person keeps working: what is running, what waits, what just finished. */
export function JobTray() {
  const { jobs, remove } = useJobs()
  const [stopping, setStopping] = useState<number | null>(null)
  if (jobs.length === 0) return null
  return (
    <aside className="job-tray" aria-label="Background jobs">
      {jobs.map((j) => (
        <div key={j.id} className="job" data-state={j.state}>
          <div className="job-head">
            <strong>{j.title}</strong>
            {j.state === 'running' && j.stop && (
              <button
                type="button"
                className="btn sm"
                aria-label={`Stop: ${j.title}`}
                disabled={stopping === j.id}
                onClick={() => {
                  setStopping(j.id)
                  j.stop!()
                }}
              >
                Stop
              </button>
            )}
            {j.state !== 'running' && (
              <button type="button" className="btn sm" aria-label={`${j.state === 'waiting' ? 'Cancel' : 'Dismiss'}: ${j.title}`} onClick={() => remove(j.id)}>
                {j.state === 'waiting' ? 'Cancel' : 'Dismiss'}
              </button>
            )}
          </div>
          {j.state === 'running' && <ProgressBar done={j.done} total={j.total} label={`${j.title} progress`} />}
          <p className={j.state === 'failed' || (j.result && j.result.failed.length > 0) ? 'err' : 'hint'} role="status">
            {line(j)}
          </p>
          {j.state === 'running' && <p className="hint">{stopping === j.id ? 'Stopping after this photo…' : j.stop ? 'You can keep working.' : 'You can keep working. It cannot be stopped once it has started.'}</p>}
          {j.state === 'done' && j.result && j.result.written > 0 && (
            <button type="button" className="btn sm" onClick={() => void api().openFolder(j.result!.folder).catch(() => undefined)}>
              Show in folder
            </button>
          )}
        </div>
      ))}
    </aside>
  )
}
