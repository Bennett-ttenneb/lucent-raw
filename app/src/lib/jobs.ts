import { create } from 'zustand'
import { api } from './api'
import { usePrefs } from './prefs'
import type { ExportResult, ExportSettings, Progress } from './types'

/** What a finished job leaves: an export's result (to show the folder), or a line saying what was made. */
export interface JobDone {
  result?: ExportResult
  note?: string
}

export interface Job {
  id: number
  title: string
  state: 'waiting' | 'running' | 'done' | 'failed'
  done: number
  total: number
  result?: ExportResult
  note?: string
  error?: string
  /** asks the running work to end early; without it a running job cannot be stopped */
  stop?: () => void
  work: () => Promise<JobDone>
}

interface Jobs {
  jobs: Job[]
  /** Run `work` in the background, one job at a time. `total` is how many steps its progress events count. */
  queue: (title: string, total: number, work: () => Promise<JobDone>, stop?: () => void) => void
  queueExport: (ids: number[], dest: string, settings: ExportSettings, newFolder: string | null) => void
  /** a waiting job leaves the queue; a finished one leaves the list */
  remove: (id: number) => void
}

let next = 1
let listening = false

/** what the person asked to happen after every export: show the folder, open the pictures */
export function afterExport(r: ExportResult, onError: (e: Error) => void) {
  const prefs = usePrefs.getState()
  if (r.written > 0 && prefs.afterExport === 'folder') void api().openFolder(r.folder).catch(() => undefined)
  if (r.written > 0 && prefs.afterExportOpen !== 'no') {
    const editor = prefs.afterExportOpen === 'editor' ? prefs.externalEditor.trim() || null : null
    for (const file of r.files.slice(0, 10)) void api().openInEditor(file, editor).catch(onError)
  }
}

export const useJobs = create<Jobs>((set, get) => {
  const patch = (id: number, p: Partial<Job>) => set((s) => ({ jobs: s.jobs.map((j) => (j.id === id ? { ...j, ...p } : j)) }))
  // one at a time: two heavy jobs at once would double the memory use and slow both
  const pump = async () => {
    const job = get().jobs.find((j) => j.state === 'waiting')
    if (!job || get().jobs.some((j) => j.state === 'running')) return
    patch(job.id, { state: 'running' })
    try {
      const d = await job.work()
      patch(job.id, { state: 'done', result: d.result, note: d.note, done: job.total })
    } catch (e) {
      patch(job.id, { state: 'failed', error: (e as Error).message })
    }
    void pump()
  }
  return {
    jobs: [],
    queue: (title, total, work, stop) => {
      if (!listening) {
        listening = true
        const onProgress = (p: Progress) => {
          const running = get().jobs.find((j) => j.state === 'running')
          if (running) patch(running.id, { done: p.done, total: p.total })
        }
        void api().on<Progress>('export:progress', onProgress)
        void api().on<Progress>('merge:progress', onProgress)
      }
      const id = next++
      set((s) => ({ jobs: [...s.jobs, { id, title, state: 'waiting', done: 0, total, work, stop }] }))
      void pump()
    },
    queueExport: (ids, dest, settings, newFolder) => {
      get().queue(`Export ${ids.length} ${ids.length === 1 ? 'photo' : 'photos'}`, ids.length, async () => {
        const result = await api().exportRun(ids, dest, settings, newFolder)
        afterExport(result, () => undefined)
        return { result }
      }, () => void api().enlargeCancel())
    },
    remove: (id) => set((s) => ({ jobs: s.jobs.filter((j) => j.id !== id || j.state === 'running') })),
  }
})
