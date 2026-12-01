import AxeBuilder from '@axe-core/playwright'
import { expect, test, type Locator, type Page } from '@playwright/test'

const VIEWPORTS = [
  { width: 1440, height: 900 },
  { width: 1024, height: 768 },
  { width: 390, height: 844 },
  { width: 320, height: 568 },
] as const

const ACTIONABLE_SELECTOR = [
  'button', 'input', 'select', 'textarea', 'a[href]', '[tabindex]:not([tabindex="-1"])',
].join(',')

async function expectActionablesReachable(scope: Locator, page: Page): Promise<void> {
  const actionables = await scope.locator(ACTIONABLE_SELECTOR).all()
  let visibleCount = 0
  for (const actionable of actionables) {
    if (!await actionable.isVisible()) continue
    visibleCount += 1
    await actionable.scrollIntoViewIfNeeded()
    const result = await actionable.evaluate((element) => {
      const rect = element.getBoundingClientRect()
      const tolerance = 1
      const viewport = new DOMRect(0, 0, window.innerWidth, window.innerHeight)
      const horizontalInside = (container: DOMRect): boolean => rect.left >= container.left - tolerance
        && rect.right <= container.right + tolerance
      const verticalInside = (container: DOMRect): boolean => rect.top >= container.top - tolerance
        && rect.bottom <= container.bottom + tolerance
      const clippedBy: string[] = []
      if (!horizontalInside(viewport)) clippedBy.push('viewport horizontally')
      if (!verticalInside(viewport)) clippedBy.push('viewport vertically')
      for (let ancestor = element.parentElement; ancestor; ancestor = ancestor.parentElement) {
        const style = getComputedStyle(ancestor)
        const bounds = ancestor.getBoundingClientRect()
        const clips = (overflow: string): boolean => ['auto', 'clip', 'hidden', 'scroll'].includes(overflow)
        const label = `${ancestor.tagName.toLowerCase()}.${ancestor.className}`
        if (clips(style.overflowX) && !horizontalInside(bounds)) clippedBy.push(`${label} horizontally`)
        if (clips(style.overflowY) && !verticalInside(bounds)) clippedBy.push(`${label} vertically`)
      }
      return {
        clippedBy,
        description: element.getAttribute('aria-label')
          ?? element.textContent?.trim() ?? element.getAttribute('name') ?? element.tagName,
      }
    })
    expect(result.clippedBy, `${result.description} should be fully reachable`).toEqual([])
  }
  expect(visibleCount).toBeGreaterThan(0)
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBeLessThanOrEqual(
    await page.evaluate(() => document.documentElement.clientWidth),
  )
}

async function expectNoAxeViolations(page: Page): Promise<void> {
  const result = await new AxeBuilder({ page }).withTags(['wcag2a', 'wcag2aa']).analyze()
  expect(result.violations, result.violations.map(({ id, help }) => `${id}: ${help}`).join('\n'))
    .toEqual([])
}

test('lobby and settings preserve keyboard focus and dark-theme accessibility', async ({ page }) => {
  await page.goto('/')
  await expectNoAxeViolations(page)

  const settings = page.getByRole('button', { name: 'Open settings', exact: true })
  await settings.focus()
  await page.keyboard.press('Enter')
  const dialog = page.getByRole('dialog', { name: 'Custom match', exact: true })
  await expect(dialog).toBeVisible()
  await expect(page.locator('.settings-pane')).toHaveCSS('opacity', '1')
  await expect(page.getByRole('button', { name: 'Close settings', exact: true })).toBeFocused()
  await expectNoAxeViolations(page)

  await page.keyboard.press('Escape')
  await expect(dialog).toBeHidden()
  await expect(settings).toBeFocused()
})

test('lobby and settings actions remain unclipped at supported viewports', async ({ page }) => {
  for (const viewport of VIEWPORTS) {
    await page.setViewportSize(viewport)
    await page.goto('/')
    const controls = page.locator('.control-column')
    await expectActionablesReachable(controls, page)
    if (viewport.width === 320) {
      await expect(page.getByRole('group', { name: 'Solo match', exact: true })).toBeVisible()
    }

    await page.getByRole('button', { name: 'Open settings', exact: true }).click()
    const settingsPane = page.locator('.settings-pane')
    await expect(settingsPane).toBeVisible()
    await expectActionablesReachable(settingsPane, page)
    await page.keyboard.press('Escape')
  }
})

test('lobby actions remain reachable at 200 percent text size', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 })
  await page.goto('/')
  const baseline = await page.locator('html').evaluate((element) => parseFloat(getComputedStyle(element).fontSize))
  await page.locator('html').evaluate((element) => { element.style.fontSize = '200%' })
  await expect.poll(() => page.locator('html')
    .evaluate((element) => parseFloat(getComputedStyle(element).fontSize))).toBeGreaterThanOrEqual(baseline * 2)
  await expectActionablesReachable(page.locator('.control-column'), page)
  await page.getByRole('button', { name: 'Open settings', exact: true }).click()
  const settingsPane = page.locator('.settings-pane')
  await expect(settingsPane).toBeVisible()
  await expectActionablesReachable(settingsPane, page)
})

test('Enter submits a valid join code while incomplete codes stay disabled', async ({ browser }) => {
  const contexts = await Promise.all([browser.newContext(), browser.newContext()])
  try {
    const [creator, joiner] = await Promise.all(contexts.map((context) => context.newPage()))
    await Promise.all([creator.goto('/'), joiner.goto('/')])
    await creator.getByRole('button', { name: 'Create room', exact: true }).click()
    const invitation = creator.getByLabel('Room invitation code', { exact: true })
    await expect(invitation).toHaveText(/^[A-HJ-NP-Z2-9]{8}$/)
    const code = await invitation.innerText()

    const codeInput = joiner.getByRole('textbox', { name: 'Room code', exact: true })
    const join = joiner.getByRole('button', { name: 'Join room', exact: true })
    await codeInput.fill(code.slice(0, -1))
    await expect(join).toBeDisabled()
    await codeInput.fill(code)
    await expect(join).toBeEnabled()
    await codeInput.press('Enter')

    await expect(joiner.getByLabel('Room invitation code', { exact: true })).toHaveText(code)
    await joiner.setViewportSize({ width: 320, height: 568 })
    const roster = joiner.getByRole('list', { name: 'Players', exact: true })
    await roster.scrollIntoViewIfNeeded()
    await expect(roster).toBeInViewport()
    await expect(roster).toContainText('Player one')
    await expect(roster).toContainText('Player two')
  } finally {
    await Promise.all(contexts.map((context) => context.close()))
  }
})
