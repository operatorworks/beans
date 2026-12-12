import { afterEach, expect, it, vi } from 'vitest'
import { bootstrap, credential, rejectCredential } from './session'
import { ApiClient } from './api/client'

afterEach(() => {
  vi.restoreAllMocks()
  sessionStorage.clear()
  history.replaceState({}, '', '/')
  bootstrap()
})

it('consumes only reserved fragments, replaces stale storage and clears failed credentials', () => {
  const token = '1'.repeat(64)
  sessionStorage.setItem('bn-launch-token', '2'.repeat(64))
  history.replaceState({}, '', '/wiki/page?q=a#bn-token=' + token)
  expect(bootstrap()).toBe(true)
  expect(credential() === token).toBe(true)
  expect(location.pathname + location.search + location.hash).toBe('/wiki/page?q=a')
  history.replaceState({}, '', '/wiki/page#heading')
  bootstrap()
  expect(location.hash).toBe('#heading')
  expect(credential() === token).toBe(true)
  rejectCredential(token)
  expect(credential()).toBe('')
  expect(sessionStorage.length).toBe(0)
})

it('keeps a page credential when tab storage is disabled', () => {
  history.replaceState({}, '', '/#bn-token=' + '1'.repeat(64))
  vi.spyOn(Storage.prototype, 'setItem').mockImplementation(() => { throw Error() })
  expect(bootstrap()).toBe(false)
  expect(credential()).toHaveLength(64)
})

it('rejects foreign origins and destinations outside the API before fetch', async () => {
  const fetcher = vi.fn()
  for (const baseUrl of ['https://example.invalid/api', '/public']) {
    const api = new ApiClient({ token: () => 'test', fetch: fetcher, baseUrl })
    await expect(api.health()).rejects.toThrow('Invalid API destination')
  }
  expect(fetcher).not.toHaveBeenCalled()
})
