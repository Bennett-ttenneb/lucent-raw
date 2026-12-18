import { describe, expect, it } from 'vitest'
import { applyHarmony, harmonyHues, HARMONIES } from './harmony'
import { DEFAULT_RECIPE } from './types'

const zero = DEFAULT_RECIPE.grading

describe('colour rules', () => {
  it('opposites put the highlights exactly 180 degrees from the shadows, and wrap round the wheel', () => {
    expect(harmonyHues('complementary', 30)).toEqual([30, null, 210, null])
    expect(harmonyHues('complementary', 300)).toEqual([300, null, 120, null])
    expect(harmonyHues('complementary', -60)).toEqual([300, null, 120, null])
  })

  it('every rule gives hues inside 0 to 359 and the spacing the rule names', () => {
    for (const h of HARMONIES) for (const base of [0, 45, 190, 359, 720, -10]) for (const v of harmonyHues(h.id, base)) if (v !== null) expect(v >= 0 && v < 360).toBe(true)
    expect(harmonyHues('triadic', 0)).toEqual([0, 120, 240, null])
    expect(harmonyHues('analogous', 10)).toEqual([340, 10, 40, null])
    expect(harmonyHues('square', 0)).toEqual([0, 90, 180, 270])
    expect(harmonyHues('split', 0)).toEqual([0, 210, 150, null])
    expect(harmonyHues('mono', 200)).toEqual([200, 200, 200, null])
  })

  it('applying a rule sets the wheels, scales the colour by the strength, and keeps blending, balance and brightness', () => {
    const keep = { ...zero, blending: 70, balance: -20, shadows: { hue: 0, sat: 0, lum: 15 } }
    const g = applyHarmony('complementary', 200, 40, keep)
    expect(g.shadows).toEqual({ hue: 200, sat: 40, lum: 15 })
    expect(g.highlights.hue).toBe(20)
    expect(g.highlights.sat).toBe(34)
    expect(g.midtones.sat).toBe(0)
    expect([g.blending, g.balance]).toEqual([70, -20])
    // strength 0 is no colour at all, and a wild strength is held to the wheel's limit
    expect(applyHarmony('triadic', 0, 0, zero).shadows.sat).toBe(0)
    expect(applyHarmony('triadic', 0, 900, zero).shadows.sat).toBe(100)
  })
})
