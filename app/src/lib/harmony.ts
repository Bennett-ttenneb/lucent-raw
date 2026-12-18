import type { Recipe } from './types'

type Grading = Recipe['grading']

/** A colour rule: how far round the colour wheel the other colours sit from the base colour. */
export type HarmonyId = 'complementary' | 'split' | 'analogous' | 'triadic' | 'square' | 'mono'

export interface Harmony {
  id: HarmonyId
  label: string
  /** one line for the person: what it does to the picture */
  note: string
}

export const HARMONIES: Harmony[] = [
  { id: 'complementary', label: 'Opposites (180°)', note: 'The shadows get the base colour and the highlights its opposite on the wheel, 180° away. Teal and orange is this rule.' },
  { id: 'split', label: 'Split opposites', note: 'The shadows get the base colour; the highlights and midtones get the two colours either side of its opposite (150° and 210° away). Calmer than a straight opposite.' },
  { id: 'analogous', label: 'Neighbours (30°)', note: 'Three colours side by side on the wheel, 30° apart. Gentle and harmonious, like a sunset.' },
  { id: 'triadic', label: 'Triangle (120°)', note: 'Three colours spread evenly round the wheel, 120° apart. Bold, so keep the strength low.' },
  { id: 'square', label: 'Square (90°)', note: 'Four colours 90° apart: shadows, midtones, highlights and a faint cast over everything. Busy; use a low strength.' },
  { id: 'mono', label: 'One colour', note: 'Only the base colour: strong in the shadows, lighter in the highlights. Looks like a tinted print.' },
]

/** Base colours to start from (hue in degrees), named the way people name them. */
export const BASE_COLOURS: { label: string; hue: number }[] = [
  { label: 'Red', hue: 0 },
  { label: 'Orange', hue: 30 },
  { label: 'Gold', hue: 48 },
  { label: 'Green', hue: 120 },
  { label: 'Teal', hue: 190 },
  { label: 'Blue', hue: 225 },
  { label: 'Purple', hue: 275 },
  { label: 'Magenta', hue: 320 },
]

const wrap = (h: number) => ((Math.round(h) % 360) + 360) % 360

/** The hues a rule uses, from the base: [shadows, midtones, highlights, global]; null where the rule leaves a wheel alone. */
export function harmonyHues(id: HarmonyId, base: number): [number | null, number | null, number | null, number | null] {
  const b = wrap(base)
  switch (id) {
    case 'complementary':
      return [b, null, wrap(b + 180), null]
    case 'split':
      return [b, wrap(b + 210), wrap(b + 150), null]
    case 'analogous':
      return [wrap(b - 30), b, wrap(b + 30), null]
    case 'triadic':
      return [b, wrap(b + 120), wrap(b + 240), null]
    case 'square':
      return [b, wrap(b + 90), wrap(b + 180), wrap(b + 270)]
    case 'mono':
      return [b, b, b, null]
  }
}

const clampSat = (v: number) => Math.max(0, Math.min(100, Math.round(v)))

/**
 * The colour grading for a rule, a base hue and a strength (0 to 100, how much colour the strongest wheel gets). The other wheels get a
 * share of it: the shadows and highlights most, the midtones less, the global wheel a faint cast. Blending and balance are kept as they are,
 * and so is every brightness setting, so a grade can be tuned by hand afterwards.
 */
export function applyHarmony(id: HarmonyId, base: number, strength: number, keep: Grading): Grading {
  const [sh, mid, hi, glob] = harmonyHues(id, base)
  const s = Math.max(0, Math.min(100, strength))
  const wheel = (hue: number | null, share: number, old: Grading['shadows']) => (hue === null ? { hue: 0, sat: 0, lum: old.lum } : { hue, sat: clampSat(s * share), lum: old.lum })
  return {
    ...keep,
    shadows: wheel(sh, 1, keep.shadows),
    midtones: wheel(mid, 0.5, keep.midtones),
    highlights: wheel(hi, id === 'mono' ? 0.55 : 0.85, keep.highlights),
    global: wheel(glob, 0.25, keep.global),
  }
}
