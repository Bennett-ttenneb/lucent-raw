import { api } from '../lib/api'
import { useJobs, type Job } from '../lib/jobs'
import { plural } from '../lib/format'
import { ProgressBar } from './Primitives'

function line(j: Job) {
  if (j.state === 'waiting') return 'Waiting for the one before it'
  if (j.state === 'running') return `${j.done} of ${j.total}`
  if (j.state === 'failed') return j.error ?? 'It did not finish.'
  const r = j.result
  if (!r) return j.note ?? 'Done'
  return r.failed.length ? `Wrote ${plural(r.written, 'file')}, ${r.failed.length} failed: ${r.failed[0]}` : `Wrote ${plural(r.written, 'file')}`
}

/** Jobs that run while the person keeps working: what is running, what waits, what just finished. */
export function JobTray() {
  const { jobs, remove } = useJobs()
  if (jobs.length === 0) return null
  return (
    <aside className="job-tray" aria-label="Background jobs">
      {jobs.map((j) => (
        <div key={j.id} className="job" data-state={j.state}>
          <div className="job-head">
            <strong>{j.title}</strong>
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
          {j.state === 'running' && <p className="hint">You can keep working. It cannot be stopped once it has started.</p>}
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
