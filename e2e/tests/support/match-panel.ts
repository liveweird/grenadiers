import { expect, type Page } from '@playwright/test'

const panelName = /^(Match and players|Mecz i gracze)$/
const openName = /^(Open match panel|Otwórz panel meczu)$/
const closeName = /^(Close match panel|Zamknij panel meczu)$/

export async function openMatchPanel(page: Page): Promise<boolean> {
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
      await panel.getByRole('button', { name: closeName }).click()
      await expect(panel).toBeHidden()
    }
  }
}
