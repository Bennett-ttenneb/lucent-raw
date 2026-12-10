import { create } from 'zustand'

export const SIDE_MIN = 200
export const SIDE_MAX = 520
export const LEFT_DEFAULT = 290
export const RIGHT_DEFAULT = 275
const KEY = 'lucent.layout'

export const clampSide = (w: number) => Math.round(Math.min(SIDE_MAX, Math.max(SIDE_MIN, Number.isFinite(w) ? w : SIDE_MIN)))

interface Saved {
  leftW: number
  rightW: number
  hideLeft: boolean
  hideRight: boolean
  hideFilm: boolean
  hideTop: boolean
}

const DEFAULTS: Saved = { leftW: LEFT_DEFAULT, rightW: RIGHT_DEFAULT, hideLeft: false, hideRight: false, hideFilm: false, hideTop: false }

function load(): Saved {
  try {
    const j = JSON.parse(localStorage.getItem(KEY) ?? '{}') as Partial<Saved>
    return {
      leftW: clampSide(j.leftW ?? LEFT_DEFAULT),
      rightW: clampSide(j.rightW ?? RIGHT_DEFAULT),
      hideLeft: j.hideLeft === true,
      hideRight: j.hideRight === true,
      hideFilm: j.hideFilm === true,
      hideTop: j.hideTop === true,
    }
  } catch {
    return DEFAULTS
  }
}

export type PanelName = 'left' | 'right' | 'film' | 'top'

/** Which side panels, the filmstrip and the module bar are shown, and how wide the side panels are. Kept between runs, like Lightroom. */
export const useLayout = create<
  Saved & {
    setWidth(side: 'left' | 'right', w: number): void
    resetWidth(side: 'left' | 'right'): void
    toggle(p: PanelName, hide?: boolean): void
    /** Hide everything, or when everything is already hidden, show it all again. */
    toggleAll(): void
  }
>((set, get) => {
  const keep = (patch: Partial<Saved>) => {
    set(patch)
    const s = get()
    try {
      localStorage.setItem(KEY, JSON.stringify({ leftW: s.leftW, rightW: s.rightW, hideLeft: s.hideLeft, hideRight: s.hideRight, hideFilm: s.hideFilm, hideTop: s.hideTop }))
    } catch {
      /* the choice just is not kept */
    }
  }
  const flag = { left: 'hideLeft', right: 'hideRight', film: 'hideFilm', top: 'hideTop' } as const
  return {
    ...load(),
    setWidth: (side, w) => keep(side === 'left' ? { leftW: clampSide(w) } : { rightW: clampSide(w) }),
    resetWidth: (side) => keep(side === 'left' ? { leftW: LEFT_DEFAULT } : { rightW: RIGHT_DEFAULT }),
    toggle: (p, hide) => keep({ [flag[p]]: hide ?? !get()[flag[p]] }),
    toggleAll: () => {
      const s = get()
      const allHidden = s.hideLeft && s.hideRight && s.hideFilm && s.hideTop
      keep({ hideLeft: !allHidden, hideRight: !allHidden, hideFilm: !allHidden, hideTop: !allHidden })
    },
  }
})
