import AxeBuilder from '@axe-core/playwright'
import { cells, expect, open, test } from './helpers'

test.describe('F34 right-click menus', () => {
  test('RC1 right-clicking a photo shows the photo actions, picks the photo, and a flag from the menu is applied', async ({ page }) => {
    await open(page)
    await cells(page).nth(2).click({ button: 'right' })
    const menu = page.getByRole('menu', { name: 'Photo options' })
    await expect(menu.getByRole('menuitem', { name: /^Pick/ })).toBeVisible()
    await expect(menu.getByRole('menuitem', { name: 'Remove from catalog…' })).toBeVisible()
    await expect(menu.getByRole('menuitem', { name: 'Refresh' })).toHaveCount(0)
    await expect(cells(page).nth(2)).toHaveAttribute('aria-selected', 'true')
    await menu.getByRole('menuitem', { name: /^Pick/ }).click()
    await expect(menu).toHaveCount(0)
    await expect(cells(page).nth(2)).toHaveAttribute('data-flag', '1')
  })

  test('RC2 a text box gets cut, copy, paste and select all; Escape closes the menu', async ({ page }) => {
    await open(page)
    await page.getByRole('tab', { name: 'Text' }).click()
    const box = page.getByLabel('Search file names, cameras and lenses')
    await box.fill('hello')
    await box.click({ button: 'right' })
    const menu = page.getByRole('menu', { name: 'Text options' })
    for (const n of ['Cut', 'Copy', 'Paste', 'Select all']) await expect(menu.getByRole('menuitem', { name: new RegExp(`^${n}`) })).toBeVisible()
    await page.keyboard.press('Escape')
    await expect(menu).toHaveCount(0)
  })

  test('RC3 the browser menu never shows: a right-click on the plain window is claimed by the program', async ({ page }) => {
    await open(page)
    const prevented = await page.evaluate(() => {
      const ev = new MouseEvent('contextmenu', { bubbles: true, cancelable: true, clientX: 5, clientY: 5 })
      document.body.dispatchEvent(ev)
      return ev.defaultPrevented
    })
    expect(prevented).toBe(true)
    await expect(page.getByRole('menu')).toHaveCount(0)
  })

  test('RC4 the photo menu has no accessibility violations', async ({ page }) => {
    await open(page)
    await cells(page).first().click({ button: 'right' })
    await expect(page.getByRole('menu', { name: 'Photo options' })).toBeVisible()
    const r = await new AxeBuilder({ page }).include('.ctx-root').analyze()
    expect(r.violations.map((v) => v.id + ': ' + v.nodes.map((n) => n.html.slice(0, 80)).join(' | '))).toEqual([])
  })
})
