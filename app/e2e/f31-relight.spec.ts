import { expect, open, pick, test } from './helpers'
import type { Page } from '@playwright/test'

async function openRelight(page: Page) {
  await open(page)
  await pick(page, 0)
  await page.getByRole('tab', { name: 'Relight' }).click()
  await expect(page.getByRole('complementary', { name: 'Relight controls' })).not.toHaveAttribute('aria-busy', 'true')
}

test.describe('F31 relight', () => {
  test('RL1 the Relight module adds a light, changes it, measures depth, removes it, and each is a history step', async ({ page }) => {
    await openRelight(page)
    const panel = page.getByRole('complementary', { name: 'Relight controls' })
    const history = page.getByRole('list', { name: /Edit history/ })
    await expect(panel.getByText(/flat wall/)).toBeVisible()
    await panel.getByRole('button', { name: 'Add a light' }).click()
    await expect(history.getByRole('button', { name: /Relight: add a light/ })).toBeVisible()
    await expect(panel.getByRole('slider', { name: 'Brightness', exact: true })).toHaveValue('50')
    const box = panel.getByRole('textbox', { name: 'Brightness value', exact: true })
    await box.click()
    await box.fill('-40')
    await box.press('Enter')
    await expect(panel.getByRole('slider', { name: 'Brightness', exact: true })).toHaveValue('-40')
    await expect(history.getByRole('button', { name: /Light 1: brightness/ })).toBeVisible()
    await panel.getByRole('button', { name: 'Measure depth' }).click()
    await expect(panel.getByRole('slider', { name: '3D shape', exact: true })).toHaveValue('50')
    await panel.getByRole('button', { name: 'Remove light 1' }).click()
    await expect(panel.getByRole('slider', { name: 'Brightness', exact: true })).toHaveCount(0)
    await page.keyboard.press('Control+z')
    await expect(panel.getByRole('slider', { name: 'Brightness', exact: true })).toHaveCount(1)
  })

  test('RL10 a light has a Depth slider once depth is measured, and moving it is one history step', async ({ page }) => {
    await openRelight(page)
    const panel = page.getByRole('complementary', { name: 'Relight controls' })
    const history = page.getByRole('list', { name: /Edit history/ })
    await panel.getByRole('button', { name: 'Add a light' }).click()
    await expect(panel.getByRole('slider', { name: 'Brightness', exact: true })).toBeVisible()
    await expect(panel.getByRole('slider', { name: 'Depth', exact: true })).toHaveCount(0) // nothing to place it in yet
    await panel.getByRole('button', { name: 'Measure depth' }).click()
    const depth = panel.getByRole('slider', { name: 'Depth', exact: true })
    await expect(depth).toHaveValue('0')
    const box = panel.getByRole('textbox', { name: 'Depth value', exact: true })
    await box.click()
    await box.fill('70')
    await box.press('Enter')
    await expect(depth).toHaveValue('70')
    await expect(history.getByRole('button', { name: /Light 1: depth/ })).toBeVisible()
  })

  test('RL2 at most four lights can be added', async ({ page }) => {
    await openRelight(page)
    const panel = page.getByRole('complementary', { name: 'Relight controls' })
    for (let i = 0; i < 4; i++) await panel.getByRole('button', { name: 'Add a light' }).click()
    await expect(panel.getByRole('button', { name: 'Add a light' })).toBeDisabled()
    await expect(panel.getByRole('button', { name: /^Remove light/ })).toHaveCount(4)
  })

  test('RL3 no accessibility violations in the Relight module', async ({ page }) => {
    const { default: AxeBuilder } = await import('@axe-core/playwright')
    await openRelight(page)
    await page.getByRole('complementary', { name: 'Relight controls' }).getByRole('button', { name: 'Add a light' }).click()
    const res = await new AxeBuilder({ page }).include('aside[aria-label="Relight controls"]').analyze()
    expect(res.violations).toEqual([])
  })

  test('RL4 a light can be dragged on the photo or moved with the arrow keys, each move is one history step', async ({ page }) => {
    await openRelight(page)
    const panel = page.getByRole('complementary', { name: 'Relight controls' })
    const history = page.getByRole('list', { name: /Edit history/ })
    await panel.getByRole('button', { name: 'Add a light' }).click()
    const handle = page.getByRole('button', { name: 'Light 1: position' })
    await expect(handle).toBeVisible()
    const across = panel.getByRole('slider', { name: 'Across', exact: true })
    await expect(across).toHaveValue('50')
    const b = (await handle.boundingBox())!
    await page.mouse.move(b.x + b.width / 2, b.y + b.height / 2)
    await page.mouse.down()
    await page.mouse.move(b.x + b.width / 2 + 120, b.y + b.height / 2 + 40, { steps: 6 })
    await page.mouse.up()
    expect(Number(await across.inputValue())).toBeGreaterThan(55)
    await expect(history.getByRole('button', { name: /Light 1: move/ })).toBeVisible()
    const before = Number(await across.inputValue())
    await handle.focus()
    await page.keyboard.press('ArrowLeft')
    expect(Number(await across.inputValue())).toBe(before - 1)
    await page.keyboard.press('Control+z')
    expect(Number(await across.inputValue())).toBe(before)
  })
})

test.describe('F31 relight: command palette', () => {
  test('RL11 zoomed in, a light can be dragged and lands where it was dropped, as one history step', async ({ page }) => {
    await openRelight(page)
    const panel = page.getByRole('complementary', { name: 'Relight controls' })
    await panel.getByRole('button', { name: 'Add a light' }).click()
    const down = panel.getByRole('textbox', { name: 'Down value', exact: true }) // a new light is above the part 100% opens on
    await down.click()
    await down.fill('50')
    await down.press('Enter')
    await page.evaluate(() => (document.activeElement as HTMLElement).blur())
    await page.keyboard.press('z')
    await expect(page.locator('img.zoom-img')).toBeVisible()
    const handle = page.getByRole('button', { name: 'Light 1: position' })
    const middle = async () => {
      const b = (await handle.boundingBox())!
      return { x: b.x + b.width / 2, y: b.y + b.height / 2 }
    }
    const a = await middle()
    await page.mouse.move(a.x, a.y)
    await page.mouse.down()
    await page.mouse.move(a.x + 150, a.y + 60, { steps: 6 })
    await page.mouse.up()
    const b = await middle()
    expect(Math.abs(b.x - a.x - 150)).toBeLessThan(2)
    expect(Math.abs(b.y - a.y - 60)).toBeLessThan(2)
    await expect(page.locator('img.zoom-img')).toBeVisible()
    await expect(page.getByRole('list', { name: /Edit history/ }).getByRole('button', { name: /Light 1: move/ })).toHaveCount(1)
  })

  test('RL9 Ctrl+K adds a light from Develop, goes to Relight and the light is one history step', async ({ page }) => {
    await open(page)
    await pick(page, 0)
    await page.getByRole('tab', { name: 'Develop' }).click()
    await expect(page.getByRole('complementary', { name: 'Develop controls' })).not.toHaveAttribute('aria-busy', 'true')
    await page.keyboard.press('Control+k')
    const dlg = page.getByRole('dialog', { name: 'Command palette' })
    await dlg.getByRole('combobox').fill('relight add a light')
    await page.keyboard.press('Enter')
    await expect(page.getByRole('tab', { name: 'Relight' })).toHaveAttribute('aria-selected', 'true')
    const history = page.getByRole('list', { name: /Edit history/ })
    await expect(history.getByRole('button', { name: /Relight: add a light/ })).toHaveCount(1)
    await expect(page.getByRole('complementary', { name: 'Relight controls' }).getByRole('slider', { name: 'Brightness', exact: true })).toHaveValue('50')
    await page.keyboard.press('Control+k')
    await dlg.getByRole('combobox').fill('relight measure depth')
    await page.keyboard.press('Enter')
    await expect(history.getByRole('button', { name: /Relight: measure depth/ })).toHaveCount(1)
  })
})
