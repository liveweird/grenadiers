import { expect, it, vi } from 'vitest'
import { fetchLocalePair, requestsPolish } from './localeLoader'

it('recognizes a requested Polish locale before resources resolve it', () => {
  expect(requestsPolish('pl-PL')).toBe(true)
  expect(requestsPolish('en')).toBe(false)
})

it('loads both locale namespaces with bounded fetches', async () => {
  const fetcher = vi.fn(async (url: RequestInfo | URL, init?: RequestInit) => {
    return { ok: true, json: async () => ({ url: String(url), bounded: Boolean(init?.signal) }) }
  })
  const template = { app: { url: '' }, game: { url: '' } }
  await expect(fetchLocalePair('/app.json', '/game.json', template,
    fetcher as unknown as typeof fetch, 25))
    .resolves.toEqual({ app: { url: '/app.json', bounded: true }, game: { url: '/game.json', bounded: true } })
  expect(fetcher).toHaveBeenCalledTimes(2)
  expect(fetcher.mock.calls.every((call) => call[1]?.signal instanceof AbortSignal)).toBe(true)
})

it.each([
  ['non-ok response', async () => ({ ok: false, status: 503 })],
  ['invalid JSON shape', async () => ({ ok: true, json: async () => [] })],
  ['network rejection', async () => { throw new TypeError('offline') }],
])('returns a safe fallback for %s', async (_name, implementation) => {
  const fetcher = vi.fn(implementation)
  await expect(fetchLocalePair('/app.json', '/game.json', { app: {}, game: {} },
    fetcher as unknown as typeof fetch))
    .resolves.toBeNull()
})

it.each([{}, { section: 'wrong' }, { section: {} }])('rejects incomplete locale dictionaries', async (value) => {
  const fetcher = vi.fn(async () => ({ ok: true, json: async () => value }))
  await expect(fetchLocalePair('/app.json', '/game.json', {
    app: { section: { label: '' } }, game: { section: { label: '' } },
  }, fetcher as unknown as typeof fetch)).resolves.toBeNull()
})
