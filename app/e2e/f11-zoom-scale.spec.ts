import { expect, open, pick, test } from './helpers'

// a screen scaled to 125% (as on many laptops): at "100%" one picture pixel must be one screen pixel, not 1.25
test.use({ viewport: { width: 1440, height: 900 }, deviceScaleFactor: 1.25 })

test('F05-Z8 at a 125% screen scale the 100% picture is drawn one picture pixel to one screen pixel', async ({ page }) => {
  await open(page)
  await pick(page, 1)
  await page.getByRole('tab', { name: 'Develop' }).click()
  await expect(page.getByRole('complementary', { name: 'Develop controls' })).not.toHaveAttribute('aria-busy', 'true')
  await page.keyboard.press('z')
  const img = page.locator('img.zoom-img')
  await expect(img).toBeVisible()
  const m = await img.evaluate((el: HTMLImageElement) => {
    const cs = getComputedStyle(el)
    return { natural: el.naturalWidth, css: el.getBoundingClientRect().width, fit: cs.objectFit, dpr: devicePixelRatio }
  })
  expect(m.fit).toBe('fill') // not "none", which drew the picture at its natural size in page pixels and cropped it (the first version of this test saw "none")
  expect(m.css * m.dpr).toBeCloseTo(m.natural, 0)
})
