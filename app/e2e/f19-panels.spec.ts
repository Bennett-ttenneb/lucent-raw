import { expect, open, test } from './helpers'

test.describe('F19 hide and resize the panels', () => {
  test('PH1 F7 and F8 hide and show the side panels, and the tab at the edge does the same', async ({ page }) => {
    await open(page)
    const left = page.getByRole('complementary', { name: 'Library panels' })
    const right = page.getByRole('complementary', { name: 'Photo details' })
    await expect(left).toBeVisible()
    await page.keyboard.press('F7')
    await expect(left).toBeHidden()
    await expect(right).toBeVisible()
    await page.getByRole('button', { name: 'Show the left panel' }).click()
    await expect(left).toBeVisible()
    await page.keyboard.press('F8')
    await expect(right).toBeHidden()
    await page.keyboard.press('F8')
    await expect(right).toBeVisible()
  })

  test('PH2 the filmstrip can be hidden with F6, and the View menu can hide every panel and bring them back', async ({ page }) => {
    await open(page)
    await page.keyboard.press('F6')
    await expect(page.getByRole('contentinfo', { name: 'Filmstrip' })).toBeHidden()
    await page.keyboard.press('F6')
    await expect(page.getByRole('contentinfo', { name: 'Filmstrip' })).toBeVisible()
    await page.getByRole('menuitem', { name: 'View' }).click()
    await page.getByRole('menuitem', { name: 'Hide all the panels, or show them all again' }).click()
    await expect(page.getByRole('complementary', { name: 'Library panels' })).toBeHidden()
    await expect(page.getByRole('complementary', { name: 'Photo details' })).toBeHidden()
    await expect(page.getByRole('contentinfo', { name: 'Filmstrip' })).toBeHidden()
    await page.getByRole('menuitem', { name: 'View' }).click()
    await page.getByRole('menuitem', { name: 'Hide all the panels, or show them all again' }).click()
    await expect(page.getByRole('complementary', { name: 'Library panels' })).toBeVisible()
    await expect(page.getByRole('contentinfo', { name: 'Filmstrip' })).toBeVisible()
  })

  test('PH3 dragging the edge makes a panel wider, the arrow keys step it, and double-click puts it back; the choice is kept after a reload', async ({ page }) => {
    await open(page)
    const left = page.getByRole('complementary', { name: 'Library panels' })
    const before = (await left.boundingBox())!.width
    const grip = page.getByRole('separator', { name: 'Resize the left panel' })
    const g = (await grip.boundingBox())!
    await page.mouse.move(g.x + g.width / 2, g.y + 200)
    await page.mouse.down()
    await page.mouse.move(g.x + g.width / 2 + 80, g.y + 200, { steps: 5 })
    await page.mouse.up()
    const wider = (await left.boundingBox())!.width
    expect(wider).toBeGreaterThan(before + 60)
    await grip.focus()
    await page.keyboard.press('ArrowLeft')
    expect((await left.boundingBox())!.width).toBeLessThan(wider)
    await page.reload()
    await expect(left).toBeVisible()
    expect((await left.boundingBox())!.width).toBeGreaterThan(before + 40)
    await page.getByRole('separator', { name: 'Resize the left panel' }).dblclick()
    expect(Math.abs((await left.boundingBox())!.width - before)).toBeLessThan(2)
  })
})
