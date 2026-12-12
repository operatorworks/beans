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
    const stored = sessionStorage.getItem(key) ?? ''
    const offered = supplied ? fragment.slice(10) : stored
    // An invalid launch fragment (for example an authored in-page link) must not
    // discard a credential this tab already holds.
    current = format.test(offered) ? offered : supplied && format.test(stored) ? stored : ''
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
  // A newer document in this tab may have stored a rotated token; keep it.
  try { if (sessionStorage.getItem(key) === token) sessionStorage.removeItem(key) } catch { /* memory-only tab */ }
  window.dispatchEvent(new Event('bn-unauthorized'))
}
