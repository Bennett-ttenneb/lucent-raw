import AxeBuilder from '@axe-core/playwright'
import { cells, expect, open, pick, test } from './helpers'

test.describe('F32 background jobs', () => {
  test('JB1 an export can run in the background: the window closes, the tray shows the result, and it is sent once', async ({ page }) => {
    await open(page)
    await cells(page).first().click()
    await page.getByRole('button', { name: 'Export…' }).click()
    const dlg = page.getByRole('dialog', { name: 'Export photos' })
    const bg = dlg.getByRole('button', { name: 'Export in the background' })
    await expect(bg).toBeDisabled()
    await dlg.getByRole('button', { name: 'Choose folder…' }).click()
    await bg.click()
    await expect(dlg).toHaveCount(0)
    const tray = page.getByRole('complementary', { name: 'Background jobs' })
    await expect(tray.getByText('Export 1 photo')).toBeVisible()
    await expect(tray.getByText('Wrote 1 file')).toBeVisible()
    expect(await page.evaluate(() => (globalThis as { __exports?: unknown[] }).__exports?.length)).toBe(1)
    expect((await new AxeBuilder({ page }).analyze()).violations).toEqual([])
    await tray.getByRole('button', { name: /Dismiss/ }).click()
    await expect(tray).toHaveCount(0)
  })

  test('JB3 a running export can be stopped, from the tray and from the window, and it says how many photos were left out', async ({ page }) => {
    await open(page)
    await page.evaluate(() => ((globalThis as { __exportSlow?: boolean }).__exportSlow = true))
    const start = async (button: string) => {
      await cells(page).first().click()
      await page.keyboard.press('Control+a')
      await page.getByRole('button', { name: 'Export…' }).click()
      const dlg = page.getByRole('dialog', { name: 'Export photos' })
      await dlg.getByRole('button', { name: 'Choose folder…' }).click()
      await dlg.getByRole('button', { name: button, exact: true }).click()
      return dlg
    }
    await start('Export in the background')
    const tray = page.getByRole('complementary', { name: 'Background jobs' })
    await tray.getByRole('button', { name: /^Stop: Export/ }).click()
    await expect(tray.getByText(/^Wrote \d+ files?, stopped before the other \d+$/)).toBeVisible()
    await tray.getByRole('button', { name: /Dismiss/ }).click()
    const dlg = await start('Export')
    await dlg.getByRole('button', { name: 'Stop', exact: true }).click()
    await expect(dlg.getByText(/Stopped: \d+ photos not exported\./)).toBeVisible()
    await expect(dlg.getByRole('button', { name: 'Done' })).toBeVisible()
  })

  test('JB2 a second export waits its turn and both finish', async ({ page }) => {
    await open(page)
    for (let i = 0; i < 2; i++) {
      await cells(page).nth(i).click()
      await page.getByRole('button', { name: 'Export…' }).click()
      const dlg = page.getByRole('dialog', { name: 'Export photos' })
      await dlg.getByRole('button', { name: 'Choose folder…' }).click()
      await dlg.getByRole('button', { name: 'Export in the background' }).click()
    }
    const tray = page.getByRole('complementary', { name: 'Background jobs' })
    await expect(tray.getByText('Wrote 1 file')).toHaveCount(2)
    expect(await page.evaluate(() => (globalThis as { __exports?: unknown[] }).__exports?.length)).toBe(2)
  })
})

test.describe('F32 preset import', () => {
  test('PI1 presets from other programs are taken in under Imported, and a file that is not a preset is named with the reason', async ({ page }) => {
    await open(page)
    await pick(page, 0)
    await page.getByRole('tab', { name: 'Develop' }).click()
    await expect(page.getByRole('complementary', { name: 'Develop controls' })).not.toHaveAttribute('aria-busy', 'true')
    const panel = page.locator('section.panel', { hasText: 'Presets' }).first()
    await panel.getByRole('button', { name: 'Import presets' }).click()
    await expect(panel.getByText('Imported 1 preset.')).toBeVisible()
    await expect(panel.getByText(/Broken\.xmp: it has no Lightroom develop settings in it/)).toBeVisible()
    await expect(panel.getByText(/left out: Warm Glow \(GrainAmount, SplitToningShadowHue\)/)).toBeVisible()
    await expect(panel.getByRole('group', { name: 'Imported' })).toBeVisible()
    await panel.getByRole('button', { name: 'Warm Glow', exact: true }).click()
    await expect(page.getByRole('slider', { name: 'Exposure' })).toHaveValue('0.35')
  })
})
