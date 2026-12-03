import { expect, it } from 'vitest'
import i18n, { changeAppLanguage } from './i18n'

it('keeps the latest language choice when an older Polish load finishes later', async () => {
  let finishPolish!: (loaded: boolean) => void
  const delayedPolish = new Promise<boolean>((resolve) => { finishPolish = resolve })
  const polish = changeAppLanguage('pl', () => delayedPolish)
  await changeAppLanguage('en')
  finishPolish(true)
  await polish
  expect(i18n.resolvedLanguage).toBe('en')
})
