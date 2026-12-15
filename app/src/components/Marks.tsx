import type { Photo } from '../lib/types'

/** The stars, flag and colour label of a photo, for the pictures shown large (also in dim and lights-out mode, where the panels are hidden). */
export function Marks({ photo }: { photo: Photo }) {
  const flag = photo.flag === 1 ? 'Picked' : photo.flag === -1 ? 'Rejected' : null
  if (photo.rating === 0 && !flag && !photo.label) return null
  const text = [photo.rating > 0 ? `${photo.rating} ${photo.rating === 1 ? 'star' : 'stars'}` : null, flag, photo.label].filter(Boolean).join(', ')
  return (
    <div className="marks" role="img" aria-label={text}>
      {photo.rating > 0 && <span className="marks-stars">{'★'.repeat(photo.rating)}</span>}
      {flag && <span className={`marks-flag ${photo.flag === 1 ? 'pick' : 'reject'}`}>{photo.flag === 1 ? '⚑ Pick' : '✕ Reject'}</span>}
      {photo.label && <span className="marks-label" data-label={photo.label} />}
    </div>
  )
}
