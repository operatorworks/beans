import { api } from './api'

export function subscribe(reload: () => void) {
  const controller = new AbortController()
  const { signal } = controller
  let timer: ReturnType<typeof setTimeout>
  let delay = 250
  let retry = false
  async function connect() {
    try {
      const response = await api.transport(api.eventsUrl(), { signal })
      if (response.status === 401 || signal.aborted) return
      if (!response.ok || response.headers.get('content-type')?.split(';')[0] !== 'text/event-stream' || !response.body) {
        await response.body?.cancel()
        throw new Error('Event stream unavailable')
      }
      const reader = response.body.pipeThrough(new TextDecoderStream()).getReader()
      const cancel = () => { void reader.cancel() }
      signal.addEventListener('abort', cancel, { once: true })
      try {
        if (retry) reload()
        let buffer = ''
        let event = ''
        while (!signal.aborted) {
          const { value, done } = await reader.read()
          if (done) break
          buffer += value
          let end: number
          while ((end = buffer.indexOf('\n')) >= 0) {
            const line = buffer.slice(0, end).replace(/\r$/, '')
            buffer = buffer.slice(end + 1)
            if (!line) {
              if (event === 'reload') reload()
              event = ''
              delay = 250
            } else if (line.startsWith('event:')) event = line.slice(6).replace(/^ /, '')
          }
        }
      } finally {
        signal.removeEventListener('abort', cancel)
        reader.releaseLock()
      }
    } catch { /* A dropped connection is retried while mounted. */ }
    if (!signal.aborted) {
      retry = true
      timer = setTimeout(connect, delay)
      delay = Math.min(delay * 2, 10000)
    }
  }
  void connect()
  return () => { controller.abort(); clearTimeout(timer) }
}
