import { afterEach, expect, it, vi } from 'vitest'
import { images } from './images'
import { api } from './api'

afterEach(() => vi.restoreAllMocks())

it('ignores foreign images, keeps missing alt text and drops late content after replacement', async () => {
  const node = document.createElement('section')
  node.innerHTML = '<a href="#bn-token=invalid">local</a><a href="https://example.invalid/#bn-token=fragment">external</a><img data-bn-src="https://example.invalid/api/assets/a"><img alt="missing" data-bn-src="/api/assets/missing"><img data-bn-src="/api/assets/late">'
  let finish!: (response: Response) => void
  const pending = new Promise<Response>(resolve => { finish = resolve })
  const fetcher = vi.spyOn(api, 'transport').mockResolvedValueOnce(new Response(null, { status: 404 })).mockReturnValueOnce(pending)
  const action = images(node)
  expect(fetcher).toHaveBeenCalledTimes(2)
  expect(node.querySelector('a')?.hash).toBe('')
  expect(node.querySelectorAll('a')[1].hash).toBe('#bn-token=fragment')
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

it('refetches retained image nodes after reload and preserves SVG view fragments', async () => {
  const node = document.createElement('section')
  node.innerHTML = '<img data-bn-src="/api/assets/diagram.svg#detail">'
  const response = new Response()
  vi.spyOn(response, 'blob').mockResolvedValue(new Blob(['<svg/>'], { type: 'image/svg+xml' }))
  const fetcher = vi.spyOn(api, 'transport').mockResolvedValue(response)
  const action = images(node, 0)
  const image = node.querySelector('img')!
  await vi.waitFor(() => expect(image.src).toMatch(/^data:image\/svg\+xml;base64,.*#detail$/))
  fetcher.mockResolvedValueOnce(new Response(null, { status: 404 }))
  action.update(1)
  expect(image.hasAttribute('src')).toBe(false)
  expect(fetcher).toHaveBeenCalledTimes(2)
  action.destroy()
})
