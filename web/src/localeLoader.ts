export type LocalePair = { app: object; game: object }
export const requestsPolish = (language: string | undefined): boolean => Boolean(language?.startsWith('pl'))

function matchesShape(value: unknown, template: unknown): boolean {
  if (typeof template === 'string') return typeof value === 'string'
  if (!value || typeof value !== 'object' || Array.isArray(value)
    || !template || typeof template !== 'object' || Array.isArray(template)) return false
  return Object.entries(template).every(([key, child]) => matchesShape(Reflect.get(value, key), child))
}

export async function fetchLocalePair(appUrl: string, gameUrl: string,
  template: LocalePair, fetcher: typeof fetch = fetch, timeoutMs = 3_000): Promise<LocalePair | null> {
  const load = async (url: string): Promise<object> => {
    const response = await fetcher(url, { signal: AbortSignal.timeout(timeoutMs) })
    if (!response.ok) throw new Error(`Locale request failed: ${response.status}`)
    const value: unknown = await response.json()
    if (!value || typeof value !== 'object' || Array.isArray(value)) throw new Error('Invalid locale resource')
    return value
  }
  try {
    const [app, game] = await Promise.all([load(appUrl), load(gameUrl)])
    return matchesShape(app, template.app) && matchesShape(game, template.game) ? { app, game } : null
  } catch {
    return null
  }
}
