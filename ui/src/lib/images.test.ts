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

it('scrubs launch tokens from same-origin links while keeping them navigable in-app', async () => {
  const { handleRenderedContentClick, isInterceptableContentLink } = await import('./nav')
  const node = document.createElement('section')
  const origin = location.origin
  node.innerHTML = [
    '<a id="rel" href="/issues/bn-1#bn-token=abc">relative</a>',
    '<a id="query" href="/search?q=hello#bn-token=abc">query</a>',
    '<a id="dot" href="issues/bn-2#bn-token=abc">dot</a>',
    '<a id="abs" href="' + origin + '/wiki/page?x=1#bn-token=abc">absolute same-origin</a>',
    '<a id="proto" href="//' + location.host + '/issues/bn-3#bn-token=abc">protocol-relative</a>',
    '<a id="slash" href="//' + location.host + '//evil.invalid/x#bn-token=abc">double slash</a>',
    '<a id="ext" href="https://example.invalid/issues/bn-1#bn-token=abc">external</a>',
  ].join('')
  document.body.append(node)
  const action = images(node)
  const href = (id: string) => node.querySelector('#' + id)!.getAttribute('href')!
  expect(href('rel')).toBe('/issues/bn-1')
  expect(href('query')).toBe('/search?q=hello')
  expect(href('dot')).toBe('/issues/bn-2')
  expect(href('abs')).toBe('/wiki/page?x=1')
  expect(href('proto')).toBe('/issues/bn-3')
  expect(href('slash')).toBe('/.//evil.invalid/x')
  expect(new URL(href('slash'), origin).pathname).toBe('//evil.invalid/x')
  expect(new URL(href('slash'), origin).origin).toBe(origin)
  expect(href('ext')).toBe('https://example.invalid/issues/bn-1#bn-token=abc')
  for (const id of ['rel', 'query', 'dot', 'abs', 'proto']) {
    expect(href(id)).not.toContain('bn-token')
    expect(isInterceptableContentLink(href(id))).toBe(true)
  }
  const navigate = vi.fn()
  node.addEventListener('click', event => handleRenderedContentClick(event, navigate))
  const click = new MouseEvent('click', { bubbles: true, cancelable: true, button: 0 })
  node.querySelector('#rel')!.dispatchEvent(click)
  expect(click.defaultPrevented).toBe(true)
  expect(navigate).toHaveBeenCalledWith('/issues/bn-1')
  action.destroy()
  node.remove()
})

it('scrubs token fragments hidden by character references and keeps blob links on their scheme', () => {
  const node = document.createElement('section')
  node.innerHTML = '<a id="tab" href="/issues/bn-1#bn-token&#9;=example">tab</a><a id="plain" href="/issues/bn-4#section">plain</a><a id="blob" href="blob:' + location.origin + '/abc#bn-token=x">blob</a>'
  const tab = node.querySelector<HTMLAnchorElement>('#tab')!
  expect(new URL(tab.href).hash).toBe('#bn-token=example')
  const action = images(node)
  const href = (id: string) => node.querySelector('#' + id)!.getAttribute('href')!
  expect(href('tab')).toBe('/issues/bn-1')
  expect(href('plain')).toBe('/issues/bn-4#section')
  expect(href('blob')).toBe('blob:' + location.origin + '/abc')
  action.destroy()
})

it('scrubs token fragments from SVG anchors and image-map areas', () => {
  const node = document.createElement('section')
  node.innerHTML = '<svg><a id="svg" href="/issues/bn-5#bn-token=abc"><text>svg</text></a></svg><map name="m"><area id="area" href="/issues/bn-6?q=1#bn-token=abc"></map>'
  const action = images(node)
  expect(node.querySelector('#svg')!.getAttribute('href')).toBe('/issues/bn-5')
  expect(node.querySelector('#area')!.getAttribute('href')).toBe('/issues/bn-6?q=1')
  action.destroy()
})
