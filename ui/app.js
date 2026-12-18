const { invoke } = window.__TAURI__.core
const refresh = pins => { document.querySelector('#count').textContent = pins.length + ' pinned' }
window.__TAURI__.event.listen('pins-changed', event => refresh(event.payload))
invoke('list_pinned').then(refresh)
invoke('product_name').then(name => { document.querySelector('#name').textContent = name })
document.querySelector('#reset').onclick = () => invoke('unpin_all').catch(console.error)
