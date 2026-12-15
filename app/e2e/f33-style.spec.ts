import { expect, open, pick, test } from './helpers'

async function openDevelop(page: import('@playwright/test').Page) {
  await open(page)
  await pick(page, 0)
  await page.getByRole('tab', { name: 'Develop' }).click()
  await expect(page.getByRole('complementary', { name: 'Develop controls' })).not.toHaveAttribute('aria-busy', 'true')
}

test.describe('F33 learn my style', () => {
  test('LS1 My style sets the sliders, says how many photos it learned from, and is one undoable step', async ({ page }) => {
    await openDevelop(page)
    await page.getByRole('button', { name: 'My style' }).click()
    await expect(page.getByText('In your style, blended from 7 of your 20 edited photos.')).toBeVisible()
    await expect(page.getByRole('slider', { name: 'Exposure', exact: true })).toHaveValue('0.6')
    await expect(page.getByRole('slider', { name: 'Contrast', exact: true })).toHaveValue('12')
    await page.keyboard.press('Control+z')
    await expect(page.getByRole('slider', { name: 'Exposure', exact: true })).toHaveValue('0')
  })

  test('LS2 with too few edited photos it says so and changes nothing', async ({ page }) => {
    await page.addInitScript(() => ((globalThis as { __styleFew?: boolean }).__styleFew = true))
    await openDevelop(page)
    await page.getByRole('button', { name: 'My style' }).click()
    await expect(page.getByText(/needs at least 15 photos you have edited/)).toBeVisible()
    await expect(page.getByRole('slider', { name: 'Exposure', exact: true })).toHaveValue('0')
  })
})

test.describe('F33 looks from .cube files', () => {
  test('LK1 a .cube look is added, chosen, has an amount, and the choice is one undoable step', async ({ page }) => {
    await openDevelop(page)
    const look = page.getByRole('combobox', { name: 'Look', exact: true })
    await expect(look).toHaveValue('')
    await expect(page.getByRole('slider', { name: 'Look amount' })).toHaveCount(0)
    await page.getByRole('button', { name: 'Add a look…' }).click()
    await expect(look).toHaveValue('lut:Warm film')
    await expect(page.getByRole('slider', { name: 'Look amount' })).toHaveValue('100')
    await page.keyboard.press('Control+z')
    await expect(look).toHaveValue('')
  })
})
