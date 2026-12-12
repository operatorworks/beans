import { afterEach, expect, it, vi } from 'vitest'
import { images } from './images'
import { api } from './api'

afterEach(() => vi.restoreAllMocks())

it('ignores foreign images, keeps missing alt text and drops late content after replacement', async () => {
  const node = document.createElement('section')
  node.innerHTML = '<img data-bn-src="https://example.invalid/api/assets/a"><img alt="missing" data-bn-src="/api/assets/missing"><img data-bn-src="/api/assets/late">'
  let finish!: (response: Response) => void
  const pending = new Promise<Response>(resolve => { finish = resolve })
  const fetcher = vi.spyOn(api, 'transport').mockResolvedValueOnce(new Response(null, { status: 404 })).mockReturnValueOnce(pending)
  const action = images(node)
  expect(fetcher).toHaveBeenCalledTimes(2)
  const late = node.lastElementChild!
  expect(node.querySelector('[alt=missing]')?.hasAttribute('src')).toBe(false)
  late.remove()
  await Promise.resolve()
  expect(fetcher.mock.lastCall?.[1].signal?.aborted).toBe(true)
  finish(new Response(new Blob(['test'], { type: 'image/png' })))
  await pending
  expect(late.hasAttribute('src')).toBe(false)
  action.destroy()
})
