import { expect, open, pick, test } from './helpers'
import type { Page } from '@playwright/test'

const lights = (page: Page) => page.evaluate(() => document.documentElement.dataset.lights ?? 'on')

test.describe('F24 lights dim and out', () => {
  test('LT1 L steps on, dim, out, on; Escape brings the lights back', async ({ page }) => {
    await open(page)
    expect(await lights(page)).toBe('on')
    await page.keyboard.press('l')
    expect(await lights(page)).toBe('dim')
    await page.keyboard.press('l')
    expect(await lights(page)).toBe('out')
    await page.keyboard.press('l')
    expect(await lights(page)).toBe('on')
    await page.keyboard.press('l')
    await page.keyboard.press('Escape')
    expect(await lights(page)).toBe('on')
  })

  test('LT2 in Lights out the parts round the photo are invisible, in Lights dim they are faint, and the photo area stays', async ({ page }) => {
    await open(page)
    const bar = page.locator('.foot')
    await page.keyboard.press('l')
    expect(Number(await bar.evaluate((e) => getComputedStyle(e).opacity))).toBeLessThan(0.5)
    await page.keyboard.press('l')
    expect(await bar.evaluate((e) => getComputedStyle(e).opacity)).toBe('0')
    await expect(page.locator('.stage').first()).toBeVisible()
  })

  test('LT3 the stars and the flag show on the single photo, also with the lights out, and nothing shows for an unmarked photo', async ({ page }) => {
    await open(page)
    await pick(page, 0)
    await page.keyboard.press('e')
    await expect(page.getByRole('img', { name: /star|Picked|Rejected/ })).toHaveCount(0)
    await page.keyboard.press('3')
    await page.keyboard.press('p')
    const marks = page.getByRole('img', { name: '3 stars, Picked' })
    await expect(marks).toBeVisible()
    await page.keyboard.press('l')
    await page.keyboard.press('l')
    expect(await lights(page)).toBe('out')
    await expect(marks).toBeVisible()
    expect(await marks.evaluate((e) => getComputedStyle(e.closest('.loupe')!).opacity)).toBe('1')
  })
})
