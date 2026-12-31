/** What changed in each beta, newest first, in words for a photographer. The What's new window shows the ones since the last version it showed. */
export interface Release {
  version: string
  items: string[]
}

export const RELEASES: Release[] = [
  {
    version: '0.1.0-beta30',
    items: [
      'Previews of new photos are made faster, so an import is ready sooner, and sliders do less work at every step.',
      'A running export can be stopped, from its window or from the tray. It finishes the photo it is on.',
      'Show mask tints the mask red while zoomed in too.',
    ],
  },
  {
    version: '0.1.0-beta29',
    items: [
      'Sliders follow your hand more closely while zoomed in.',
      'Spot removal: the circle starts smaller while zoomed in, and a healing spot grows to cover the speck under it, so no faint ring is left. On a cropped photo it now looks in the right place for what to copy.',
      'Going quickly from photo to photo no longer keeps preparing the ones you left, so 100% opens sooner on the one you stop at.',
    ],
  },
  {
    version: '0.1.0-beta28',
    items: [
      'Zooming no longer flashes blank, and each picture is drawn once instead of twice.',
      'Remove blemishes while zoomed in: click to remove, drag to move around, [ and ] for the size of the circle. Masks, red eye, faces and Relight lights work zoomed in too.',
      '100% opens sooner after you pause on a photo, and dialogs, menus and panels fade in softly.',
    ],
  },
  {
    version: '0.1.0-beta27',
    items: [
      'Relight: each light has a Depth slider (after Measure depth), so you can light just the background. Relight is also about 7 times faster to export.',
      'The 50% zoom pans about 3 times faster, and a pinch or the wheel steps as you move.',
      'A liquid-glass module selector that slides to the module you choose, new icons for Retouch, Relight and Print, and a quieter title bar.',
    ],
  },
  {
    version: '0.1.0-beta26',
    items: [
      'A Get started page opens after the first-run tour (and from Help > Get started), and this What\'s new window opens after an update (and from Help > What\'s new).',
      'Zoom levels: Ctrl+wheel or a pinch steps through 50%, 100%, 200% and 400% at the pointer. Zoom in and Zoom out are in the View menu.',
      'Fixed: on a screen scaled to 125% (or 150%) the 100% view was drawn too large and the picture drifted when panning. 100% is now one picture pixel to one screen pixel at any screen scale.',
    ],
  },
  {
    version: '0.1.0-beta25',
    items: [
      'Smoother zooming: a click to zoom in answers at once, Ctrl+wheel or a pinch zooms in at the pointer, and a mouse wheel now pans the 100% view by a real distance.',
      'Before and after side by side also works for 16-bit PNG and TIFF files.',
      'Ctrl+K also does Relight: add a light and Relight: measure depth.',
    ],
  },
  {
    version: '0.1.0-beta24',
    items: ['The Export preview shows before and after when that is ticked.', 'Ctrl+K has Mask: select the subject, background, sky, near part and far part.'],
  },
  {
    version: '0.1.0-beta23',
    items: ['Ctrl+K also finds the tools: masks, Straighten, Spot removal, Red eye and Portrait.'],
  },
  {
    version: '0.1.0-beta22',
    items: [
      'Export has a Before and after side by side tick box: the original on the left, your edit on the right, labelled.',
      'The Library remembers its thumbnail size, sort order and direction.',
    ],
  },
  {
    version: '0.1.0-beta21',
    items: [
      'Ctrl+K opens a command palette: type a few words to find any command.',
      'Undo and Redo buttons in the Library toolbar.',
      'Importing a Lightroom preset lists what the file had that Lucent Raw does not use.',
      'A short tour the first time the program starts.',
    ],
  },
]

/** The number after "beta" in a version such as 0.1.0-beta25 (0 when there is none). */
export function betaNumber(version: string | null | undefined): number {
  const m = /beta(\d+)/.exec(version ?? '')
  return m ? Number(m[1]) : 0
}

/** The releases newer than `last` and not newer than `current`, newest first, at most five. Without a last version: the newest one alone. */
export function releasesSince(last: string | null, current: string): Release[] {
  const now = betaNumber(current)
  const upTo = RELEASES.filter((r) => betaNumber(r.version) <= now)
  if (!last) return upTo.slice(0, 1)
  return upTo.filter((r) => betaNumber(r.version) > betaNumber(last)).slice(0, 5)
}
