import { expect, type Page } from '@playwright/test'

const panelName = /^(Match and players|Mecz i gracze)$/
const openName = /^(Open match panel|Otwórz panel meczu)$/

export async function openMatchPanel(page: Page): Promise<boolean> {
  const standingControls = page.locator('.game-shell[data-play-mode="false"] > .control-column')
  if (await standingControls.isVisible()) return false
  const panel = page.getByRole('dialog', { name: panelName })
  if (await panel.isVisible()) return false
  const toggle = page.getByRole('button', { name: openName })
  await expect(toggle).toBeVisible()
  await toggle.click()
  await expect(panel).toBeVisible()
  return true
}

export async function withMatchPanel<T>(page: Page, inspect: () => Promise<T>): Promise<T> {
  const opened = await openMatchPanel(page)
  try { return await inspect() } finally {
    const panel = page.getByRole('dialog', { name: panelName })
    if (opened && await panel.isVisible()) {
      // The final rematch vote can unmount the drawer between this visibility
      // check and cleanup. Escape also succeeds after that authoritative reset.
      await page.keyboard.press('Escape')
      await expect(panel).toBeHidden()
    }
  }
}
