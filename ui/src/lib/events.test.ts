import { afterEach, expect, it, vi } from 'vitest'
import { api } from './api'
import { subscribe } from './events'

afterEach(() => { vi.restoreAllMocks(); vi.useRealTimers() })

it('reassembles frames, ignores heartbeats and reconnects after EOF or network failure', async () => {
  vi.useFakeTimers()
  const response = new Response(new ReadableStream({
    start(controller) {
      for (const text of [': heartbeat\r', '\n\r\nevent: re', 'load\r\ndata: {}\r\n', '\r\nevent: reload\n']) {
        controller.enqueue(new TextEncoder().encode(text))
      }
      controller.close()
    },
  }), { headers: { 'content-type': 'text/event-stream' } })
  const fetcher = vi.spyOn(api, 'transport').mockResolvedValueOnce(response)
    .mockRejectedValueOnce(Error()).mockResolvedValueOnce(new Response(new ReadableStream(), {
      headers: { 'content-type': 'text/event-stream' },
    }))
  const reload = vi.fn()
  const stop = subscribe(reload)
  await vi.advanceTimersByTimeAsync(1)
  expect(reload).toHaveBeenCalledTimes(1)
  await vi.advanceTimersByTimeAsync(1000)
  expect(reload).toHaveBeenCalledTimes(2)
  stop()
  expect(fetcher.mock.lastCall?.[1].signal?.aborted).toBe(true)
  await vi.advanceTimersByTimeAsync(10000)
  expect(fetcher).toHaveBeenCalledTimes(3)
})

it('ends retries on a rejected credential', async () => {
  vi.useFakeTimers()
  const fetcher = vi.spyOn(api, 'transport').mockResolvedValue(new Response(null, { status: 401 }))
  const stop = subscribe(vi.fn())
  await vi.advanceTimersByTimeAsync(20000)
  expect(fetcher).toHaveBeenCalledTimes(1)
  stop()
})
