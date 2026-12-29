import AxeBuilder from '@axe-core/playwright'
import { expect, test } from './helpers'

const NEW_VERSION = '/?whatsnew=1&appVersion=0.1.0-beta25'

test.describe('F34 get started and what is new', () => {
  test('GS1 finishing the first-run tour opens Get started, whose buttons work and which passes the accessibility scan', async ({ page }) => {
    await page.goto('/?tour=1')
    const dlg = page.getByRole('dialog')
    for (let i = 0; i < 5; i++) await dlg.getByRole('button', { name: 'Next' }).click()
    await dlg.getByRole('button', { name: 'Done' }).click()
    const gs = page.getByRole('dialog', { name: 'Get started with Lucent Raw' })
    await expect(gs).toBeVisible()
    await expect(gs.getByRole('listitem')).toHaveCount(5)
    const r = await new AxeBuilder({ page }).include('dialog[open]').analyze()
    expect(r.violations).toEqual([])
    await gs.getByRole('button', { name: 'Import photos…' }).click()
    await expect(gs).toBeHidden()
    await expect(page.getByRole('dialog', { name: /Import/ })).toBeVisible()
  })

  test('GS2 skipping the tour does not open Get started, and Help > Get started opens it, and it can start the tour', async ({ page }) => {
    await page.goto('/?tour=1')
    await page.getByRole('dialog').getByRole('button', { name: 'Skip' }).click()
    await expect(page.getByRole('dialog')).toHaveCount(0)
    await page.keyboard.press('Control+k')
    await page.getByRole('dialog', { name: 'Command palette' }).getByRole('combobox').fill('get started')
    await page.keyboard.press('Enter')
    const gs = page.getByRole('dialog', { name: 'Get started with Lucent Raw' })
    await expect(gs).toBeVisible()
    await gs.getByRole('button', { name: 'Take the short tour' }).click()
    await expect(page.getByRole('heading', { name: 'Welcome to Lucent Raw' })).toBeVisible()
  })

  test('WN1 after an update it lists what is new since the last version shown, once, and is remembered', async ({ page }) => {
    await page.addInitScript(() => {
      if (!localStorage.getItem('lucent.lastVersion')) {
        localStorage.setItem('lucent.lastVersion', '0.1.0-beta23')
        localStorage.setItem('lucent.tourSeen', '1')
      }
    })
    await page.goto(NEW_VERSION)
    const dlg = page.getByRole('dialog', { name: "What's new in Lucent Raw" })
    await expect(dlg).toBeVisible()
    await expect(dlg.getByRole('heading', { name: 'Beta 25' })).toBeVisible()
    await expect(dlg.getByRole('heading', { name: 'Beta 24' })).toBeVisible()
    await expect(dlg.getByRole('heading', { name: 'Beta 23' })).toHaveCount(0)
    const r = await new AxeBuilder({ page }).include('dialog[open]').analyze()
    expect(r.violations).toEqual([])
    await dlg.getByRole('button', { name: 'Got it' }).click()
    await expect(dlg).toBeHidden()
    expect(await page.evaluate(() => localStorage.getItem('lucent.lastVersion'))).toBe('0.1.0-beta25')
    await page.reload()
    await expect(page.getByRole('grid', { name: /photos/ })).toBeVisible()
    await expect(dlg).toHaveCount(0)
  })

  test('WN2 a fresh install gets no What is new (the tour is for that), and the version is remembered', async ({ page }) => {
    await page.goto(NEW_VERSION)
    await expect(page.getByRole('grid', { name: /photos/ })).toBeVisible()
    await expect(page.getByRole('dialog')).toHaveCount(0)
    await expect.poll(() => page.evaluate(() => localStorage.getItem('lucent.lastVersion'))).toBe('0.1.0-beta25')
  })

  test('WN3 Help > What is new opens the latest releases at any time', async ({ page }) => {
    await page.goto('/')
    await expect(page.getByRole('grid', { name: /photos/ })).toBeVisible()
    await page.keyboard.press('Control+k')
    await page.getByRole('dialog', { name: 'Command palette' }).getByRole('combobox').fill("what's new")
    await page.keyboard.press('Enter')
    const dlg = page.getByRole('dialog', { name: "What's new in Lucent Raw" })
    await expect(dlg).toBeVisible()
    await expect(dlg.getByRole('heading')).toHaveCount(3 + 1) // three releases and the window's own title
  })
})
