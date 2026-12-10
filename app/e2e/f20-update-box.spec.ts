import { expect, open, test } from './helpers'

test.describe('F20 the update box', () => {
  test('UB1 a newer version comes up in the middle of the window with Update now and Skip this update, and nothing when there is none', async ({ page }) => {
    await open(page)
    await expect(page.getByRole('dialog', { name: /is ready$/ })).toHaveCount(0)
    await open(page, '?newer=0.1.0-beta2')
    const box = page.getByRole('dialog', { name: 'Beta 2 is ready' })
    await expect(box).toBeVisible()
    await expect(box.getByRole('button', { name: 'Update now' })).toBeVisible()
    await expect(box.getByRole('button', { name: 'Skip this update' })).toBeVisible()
    const b = (await box.boundingBox())!
    const w = page.viewportSize()!
    expect(Math.abs(b.x + b.width / 2 - w.width / 2)).toBeLessThan(6) // in the middle
    expect(Math.abs(b.y + b.height / 2 - w.height / 2)).toBeLessThan(40)
  })

  test('UB2 Update now shows the download going; Escape leaves it for next time', async ({ page }) => {
    await open(page, '?newer=0.1.0-beta2')
    const box = page.getByRole('dialog', { name: 'Beta 2 is ready' })
    await box.getByRole('button', { name: 'Update now' }).click()
    await expect(box.getByRole('status')).toContainText('Downloading')
    await open(page, '?newer=0.1.0-beta2')
    await page.keyboard.press('Escape')
    await expect(page.getByRole('dialog', { name: 'Beta 2 is ready' })).toBeHidden()
    await page.reload()
    await expect(page.getByRole('dialog', { name: 'Beta 2 is ready' })).toBeVisible() // not skipped: it asks again
  })

  test('UB3 Skip this update is remembered, a still newer version is offered again, and the header button brings the box back', async ({ page }) => {
    await open(page, '?newer=0.1.0-beta2')
    await page.getByRole('dialog', { name: 'Beta 2 is ready' }).getByRole('button', { name: 'Skip this update' }).click()
    await expect(page.getByRole('dialog', { name: /is ready$/ })).toBeHidden()
    await page.goto('/?newer=0.1.0-beta2')
    await expect(page.getByRole('button', { name: 'Beta 2 is available' })).toBeVisible()
    await expect(page.getByRole('dialog', { name: /is ready$/ })).toHaveCount(0) // skipped: not asked again
    await page.getByRole('button', { name: 'Beta 2 is available' }).click()
    await expect(page.getByRole('dialog', { name: 'Beta 2 is ready' })).toBeVisible()
    await page.goto('/?newer=0.1.0-beta3')
    await expect(page.getByRole('dialog', { name: 'Beta 3 is ready' })).toBeVisible()
  })
})
