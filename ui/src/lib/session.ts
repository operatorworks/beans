const key = 'bn-launch-token'
const format = /^[0-9a-f]{64}$/
let current = ''
export const credential = () => current
export function bootstrap() {
  const fragment = location.hash
  const supplied = fragment.startsWith('#bn-token=')
  if (supplied) history.replaceState(history.state, '', location.pathname + location.search)
  let persistent = true
  try {
    current = supplied ? fragment.slice(10) : sessionStorage.getItem(key) ?? ''
    if (!format.test(current)) current = ''
    if (current) sessionStorage.setItem(key, current)
    else sessionStorage.removeItem(key)
  } catch {
    current = supplied && format.test(fragment.slice(10)) ? fragment.slice(10) : ''
    persistent = false
  }
  return persistent
}
export function rejectCredential(token: string) {
  if (!current || token !== current) return
  current = ''
  try { sessionStorage.removeItem(key) } catch { /* memory-only tab */ }
  window.dispatchEvent(new Event('bn-unauthorized'))
}
