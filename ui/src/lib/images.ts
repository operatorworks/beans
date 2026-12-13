import { api } from './api'

export function images(node: HTMLElement, generation = 0) {
  const entries = new Map<HTMLImageElement, { abort: AbortController; url?: string }>()
  function release(image: HTMLImageElement) {
    const entry = entries.get(image)!
    entry.abort.abort()
    image.removeAttribute('src')
    if (entry.url) URL.revokeObjectURL(entry.url)
    entries.delete(image)
  }
  async function load(image: HTMLImageElement, url: URL) {
    const entry = { abort: new AbortController(), url: '' }
    entries.set(image, entry)
    try {
      const response = await api.transport(url.href, { signal: entry.abort.signal })
      if (!response.ok) return
      const blob = await response.blob()
      if (entry.abort.signal.aborted || !node.contains(image)) return
      if (blob.type === 'image/svg+xml') {
        const reader = new FileReader()
        reader.onload = () => {
          if (!entry.abort.signal.aborted && node.contains(image)) image.src = String(reader.result) + url.hash
        }
        reader.readAsDataURL(blob)
      } else if (['image/png', 'image/jpeg', 'image/gif', 'image/webp', 'image/x-icon'].includes(blob.type)) {
        entry.url = URL.createObjectURL(blob)
        image.src = entry.url
      }
    } catch { /* Keep alt text for unavailable images. */ }
  }
  function update() {
    // Inspect every link's resolved URL: the raw attribute can hide the
    // fragment behind character references or escapes (e.g. &#9;). Resolve
    // from the attribute so SVG anchors (whose .href is not a string) and
    // <area> links are covered too.
    for (const link of node.querySelectorAll<Element>('a[href], area[href]')) {
      const url = URL.parse(link.getAttribute('href')!, link.baseURI)
      if (url?.origin === location.origin && url.hash.startsWith('#bn-token=')) {
        url.hash = ''
        // Keep same-origin links root-relative so in-app navigation still
        // intercepts them; link.href would write the absolute URL.
        if (url.protocol !== 'http:' && url.protocol !== 'https:') {
          // Other same-origin schemes (e.g. blob:) keep their serialized URL.
          link.setAttribute('href', url.href)
          continue
        }
        // A path starting with "//" would be read back as protocol-relative;
        // the "/." prefix resolves to the same path on this origin.
        const path = url.pathname.startsWith('//') ? '/.' + url.pathname : url.pathname
        link.setAttribute('href', path + url.search)
      }
    }
    for (const image of entries.keys()) if (!node.contains(image)) release(image)
    for (const image of node.querySelectorAll<HTMLImageElement>('img[data-bn-src]')) {
      if (entries.has(image)) continue
      const url = URL.parse(image.dataset.bnSrc!, location.origin)
      if (url?.origin === location.origin && url.pathname.startsWith('/api/assets/')) void load(image, url)
    }
  }
  const observer = new MutationObserver(update)
  observer.observe(node, { childList: true, subtree: true })
  update()
  function clear() {
    for (const image of entries.keys()) release(image)
  }
  return {
    update(next: number) {
      if (next === generation) return
      generation = next
      clear()
      update()
    },
    destroy() {
      observer.disconnect()
      clear()
    },
  }
}
