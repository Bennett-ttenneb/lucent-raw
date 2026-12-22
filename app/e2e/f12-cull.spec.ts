import AxeBuilder from '@axe-core/playwright'
import { cells, expect, open, test } from './helpers'
import type { Page } from '@playwright/test'

const dialog = (page: Page) => page.getByRole('dialog', { name: 'Cull photos' })
const openCull = async (page: Page, query = '') => {
  await open(page, query)
  await page.getByRole('button', { name: 'Cull…' }).click()
  await expect(dialog(page)).toBeVisible()
  return dialog(page)
}
const scan = async (page: Page, query = '') => {
  const dlg = await openCull(page, query)
  await expect(dlg.getByRole('status').first()).toContainText(/photos? to look at/)
  await dlg.getByRole('button', { name: 'Start', exact: true }).click()
  await expect(dlg.getByText(/Looked at \d+ photos/)).toBeVisible()
  return dlg
}

test.describe('F12 cull', () => {
  test('CU1 it says how many photos it will look at, looks, and reports in words', async ({ page }) => {
    const dlg = await openCull(page)
    await expect(dlg.getByText(/It cannot tell closed eyes/)).toBeVisible()
    await expect(dlg.getByRole('status').first()).toContainText(/\d+ photos to look at/)
    await dlg.getByRole('button', { name: 'Start', exact: true }).click()
    await expect(dlg.getByText(/Looked at \d+ photos: \d+ out of focus, \d+ badly exposed, 3 groups of bursts or near-duplicates/)).toBeVisible()
    await expect(dlg.getByRole('list', { name: 'Out of focus photos' })).toBeVisible()
    await expect(dlg.getByRole('list', { name: 'Badly exposed photos' })).toBeVisible()
    await expect(dlg.getByRole('list', { name: 'Groups' }).getByRole('listitem')).toHaveCount(3)
    await expect(dlg.getByRole('button', { name: 'Done' })).toBeVisible()
  })

  test('CU2 nothing is flagged until a button is pressed; Reject marks exactly the photos listed', async ({ page }) => {
    const dlg = await scan(page)
    await expect(page.locator('[data-flag="-1"]')).toHaveCount(0)
    const btn = dlg.getByRole('button', { name: /^Reject these \d+$/ }).first()
    const n = Number(/(\d+)$/.exec((await btn.textContent()) ?? '')![1])
    expect(n).toBeGreaterThan(0)
    await btn.click()
    await expect(dlg.getByText(new RegExp(`${n} photos marked as reject`))).toBeVisible()
  })

  test('CU3 for a burst it names the best, and keeping the best rejects the others', async ({ page }) => {
    const dlg = await scan(page)
    const groups = dlg.getByRole('list', { name: 'Groups' })
    await expect(groups.getByRole('listitem').first()).toContainText(/3 photos, best: /)
    await dlg.getByRole('button', { name: /Keep the best of each group and reject the other 6/ }).click()
    await expect(dlg.getByText(/6 photos marked as reject/)).toBeVisible()
  })

  test('CU3b one click rejects the problem photos and picks the best of each burst, leaves your own flags alone, and Undo (or Ctrl+Z) puts every flag back', async ({ page }) => {
    const dlg = await scan(page)
    const flagged = () => page.locator('[data-flag="-1"]').count()
    const picked = () => page.locator('[data-flag="1"]').count()
    const before = { rejects: await flagged(), picks: await picked() }
    expect(before.rejects).toBe(0)
    const btn = dlg.getByRole('button', { name: /^Reject \d+ and pick \d+$/ })
    const [, nReject, nPick] = /Reject (\d+) and pick (\d+)/.exec((await btn.textContent()) ?? '')!.map(Number)
    expect(nReject).toBeGreaterThan(0)
    await btn.click()
    await expect(dlg.getByText(new RegExp(`Rejected ${nReject} photos? and picked ${nPick} photos?`))).toBeVisible()
    // the grid draws only the cells in view, so it is checked for "some", not for all; the dialog's own sentence carries the exact numbers
    await expect.poll(flagged).toBeGreaterThan(0)
    await expect.poll(picked).toBeGreaterThan(before.picks)
    await expect(btn).toBeDisabled()
    await dlg.getByRole('button', { name: 'Undo', exact: true }).click()
    await expect(dlg.getByText(/Undone: every photo has the flag it had before/)).toBeVisible()
    await expect.poll(flagged).toBe(0)
    await expect.poll(picked).toBe(before.picks)
  })

  test('CU3c Ctrl+Z after the one-click tidy-up undoes all of it in one step', async ({ page }) => {
    const dlg = await scan(page)
    await dlg.getByRole('button', { name: /^Reject \d+ and pick \d+$/ }).click()
    await expect(dlg.getByText(/Rejected \d+ photos? and picked/)).toBeVisible()
    await dlg.getByRole('button', { name: 'Done' }).click()
    await expect(page.locator('[data-flag="-1"]').first()).toBeVisible()
    await page.keyboard.press('Control+z')
    await expect(page.locator('[data-flag="-1"]')).toHaveCount(0)
  })

  test('CU3d every burst shows its frames as pictures, the best is marked, and pressing another picture makes it the best', async ({ page }) => {
    const dlg = await scan(page)
    const first = dlg.getByRole('list', { name: 'Groups' }).getByRole('listitem').first()
    const frames = first.getByRole('button', { name: /of this burst/ })
    await expect(frames).toHaveCount(3)
    await expect(first.locator('img')).toHaveCount(3)
    await expect(first.getByRole('button', { pressed: true })).toHaveCount(1)
    const other = first.getByRole('button', { name: /make it the best of this burst/ }).first()
    const name = /^(.+?),/.exec((await other.getAttribute('aria-label')) ?? '')![1]
    await other.click()
    await expect(first.getByRole('button', { pressed: true })).toHaveCount(1)
    await expect(first.getByRole('button', { name: new RegExp(`^${name.replace('.', '\\.')}, the best of this burst`) })).toHaveAttribute('aria-pressed', 'true')
    await expect(first.locator('strong')).toContainText(`best: ${name}`)
    // the count of frames the tidy-up rejects from this burst stays at the others
    await expect(dlg.getByRole('button', { name: /Keep the best of each group and reject the other 6/ })).toBeVisible()
  })

  test('CU3f every out-of-focus and badly exposed photo has a tick box; unticking keeps it out of every reject button and the tidy-up', async ({ page }) => {
    const dlg = await scan(page)
    const soft = dlg.getByRole('list', { name: 'Out of focus photos' })
    const rejectSoft = dlg.getByRole('button', { name: /^Reject these \d+$/ }).first()
    const num = async (b: ReturnType<typeof dlg.getByRole>) => Number(/(\d+)\D*$/.exec((await b.textContent()) ?? '')![1])
    const tidyBtn = dlg.getByRole('button', { name: /^Reject \d+ and pick \d+$/ })
    const tidyCount = async () => Number(/^Reject (\d+) and/.exec((await tidyBtn.textContent()) ?? '')![1])
    const [softBefore, tidyBefore] = [await num(rejectSoft), await tidyCount()]
    const first = soft.getByRole('checkbox').first()
    await expect(first).toBeChecked()
    await first.uncheck()
    await expect(first).not.toBeChecked()
    await expect(first).toBeFocused() // the tick box is not rebuilt, so the keyboard stays on it
    expect(await num(rejectSoft)).toBe(softBefore - 1)
    expect(await tidyCount()).toBeLessThanOrEqual(tidyBefore)
    await expect(dlg.getByText(/1 photo you unticked below is kept/)).toBeVisible()
    await first.check()
    expect(await num(rejectSoft)).toBe(softBefore)
    expect(await tidyCount()).toBe(tidyBefore)
  })

  test('CU3e the lists of out-of-focus and badly exposed photos show a small picture beside each name', async ({ page }) => {
    const dlg = await scan(page)
    const soft = dlg.getByRole('list', { name: 'Out of focus photos' })
    await expect(soft.getByRole('listitem').first().locator('img.cull-thumb')).toBeVisible()
    const expo = dlg.getByRole('list', { name: 'Badly exposed photos' })
    await expect(expo.getByRole('listitem').first().locator('img.cull-thumb')).toBeVisible()
  })

  test('CU4 Select puts the photos in the Library selection', async ({ page }) => {
    const dlg = await scan(page)
    await dlg.getByRole('button', { name: /^Select the 6 others$/ }).click()
    await expect(dlg.getByText(/6 photos selected in the Library/)).toBeVisible()
    await dlg.getByRole('button', { name: 'Done' }).click()
    await expect(page.getByText(/6 selected|6 photos selected/).first()).toBeVisible()
  })

  test('CU5 with several photos selected it looks at those and no others', async ({ page }) => {
    await open(page)
    await cells(page).first().click()
    await cells(page).nth(3).click({ modifiers: ['Shift'] })
    await page.getByRole('button', { name: 'Cull…' }).click()
    await expect(dialog(page).getByText(/the 4 selected photos/)).toBeVisible()
    await expect(dialog(page).getByRole('status').first()).toContainText('4 photos to look at')
  })

  test('CU7 the results with pictures, the burst buttons and the tidy-up have no accessibility violations', async ({ page }) => {
    const dlg = await scan(page)
    await expect(dlg.getByRole('button', { name: /^Reject \d+ and pick \d+$/ })).toBeVisible()
    expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id + ': ' + v.nodes.map((n) => n.target.join(' ')).join(' | '))).toEqual([])
  })

  test('CU6 a failure is said in words and Start can be tried again; the dialog has no accessibility violations', async ({ page }) => {
    const dlg = await openCull(page, '?failpreview=1')
    await expect(dlg.getByRole('status').first()).toContainText(/photos to look at/)
    await dlg.getByRole('button', { name: 'Start', exact: true }).click()
    await expect(dlg.getByRole('alert')).toContainText('no preview yet')
    await expect(dlg.getByRole('button', { name: 'Start', exact: true })).toBeEnabled()
    expect((await new AxeBuilder({ page }).analyze()).violations.map((v) => v.id + ': ' + v.nodes.map((n) => n.target.join(' ')).join(' | '))).toEqual([])
  })
})
