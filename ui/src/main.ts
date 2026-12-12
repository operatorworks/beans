import { mount, unmount } from 'svelte'
import './app.css'
import App from './App.svelte'
import { bootstrap, credential } from './lib/session'

const target = document.getElementById('app')!
// Opening another launch URL in this tab can be a fragment-only navigation.
window.addEventListener('hashchange', () => {
  if (location.hash.startsWith('#bn-token=')) location.reload()
})
const persistent = bootstrap()
function recover() {
  target.textContent = 'Open the current private launch URL from bn serve to access this hub.'
}
if (credential()) {
  if (!persistent) target.before('Tab storage is unavailable. Reopen the launch URL after refreshing.')
  const app = mount(App, { target })
  window.addEventListener('bn-unauthorized', async () => {
    await unmount(app)
    recover()
  }, { once: true })
} else recover()
