import { expect, open, test } from './helpers'

test.describe('F35 module selector', () => {
  test('GL1 the six modules each have their own icon', async ({ page }) => {
    await open(page)
    const icons = await page.getByRole('tablist', { name: 'Modules' }).getByRole('tab').evaluateAll((tabs) => tabs.map((t) => t.querySelector('svg')?.innerHTML ?? ''))
    expect(icons).toHaveLength(6)
    expect(icons.every((i) => i.length > 0)).toBe(true)
    expect(new Set(icons).size).toBe(6)
  })

  test('GL2 the glass pill sits under the chosen module and slides to the next one', async ({ page }) => {
    await open(page)
    const tabs = page.getByRole('tablist', { name: 'Modules' })
    const pill = page.locator('.glass-slider')
    const under = async (name: string) => {
      const [t, p] = [await tabs.getByRole('tab', { name }).boundingBox(), await pill.boundingBox()]
      expect(t && p).toBeTruthy()
      return Math.abs(p!.x - t!.x) + Math.abs(p!.width - t!.width)
    }
    await expect.poll(() => under('Library')).toBeLessThan(2)
    await page.getByRole('tab', { name: 'Print' }).click()
    await expect.poll(() => under('Print')).toBeLessThan(2) // after its slide
    await expect(page.getByRole('tab', { name: 'Print' })).toHaveAttribute('aria-selected', 'true')
  })

  test.describe('with animation on', () => {
    test.use({ reducedMotion: 'no-preference' })
    test('GL3 changing the theme fades the colours for a moment and then leaves nothing behind', async ({ page }) => {
    await open(page)
    const root = page.locator('html')
    const before = await root.getAttribute('data-theme')
    // record what the page's class was at each change, so a slow machine cannot miss the short fade
    await page.evaluate(() => {
      const w = window as unknown as { __classes: string[] }
      w.__classes = []
      new MutationObserver(() => w.__classes.push(document.documentElement.className)).observe(document.documentElement, { attributes: true })
    })
    await page.getByRole('button', { name: /Switch to (light|dark) mode/ }).click()
    await expect(root).not.toHaveAttribute('data-theme', before ?? '')
    await expect.poll(() => page.evaluate(() => (window as unknown as { __classes: string[] }).__classes.some((c) => c.includes('theme-fade')))).toBe(true)
    await expect(root).not.toHaveClass(/theme-fade/, { timeout: 3000 })
    })
  })

  test('GL3b with reduced motion the theme changes at once, with no fade', async ({ page }) => {
    await open(page)
    const root = page.locator('html')
    const before = await root.getAttribute('data-theme')
    await page.getByRole('button', { name: /Switch to (light|dark) mode/ }).click()
    await expect(root).not.toHaveAttribute('data-theme', before ?? '')
    await expect(root).not.toHaveClass(/theme-fade/)
  })

  test('GL4 no accessibility violations in the title bar', async ({ page }) => {
    await open(page)
    const { default: AxeBuilder } = await import('@axe-core/playwright')
    const res = await new AxeBuilder({ page }).include('header.modbar').analyze()
    expect(res.violations, JSON.stringify(res.violations.map((v) => v.id))).toEqual([])
  })
})
