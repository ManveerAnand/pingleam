'use strict';

let theme;
try { theme = localStorage.getItem('pingleam.theme'); } catch {}
document.documentElement.dataset.theme = ['light', 'dark'].includes(theme)
  ? theme : matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';

const frame = document.querySelector('#frame');
const chip = document.querySelector('#chip');
const title = chip.querySelector('strong');
const icon = chip.querySelector('img');
const cancel = document.querySelector('button');

window.paintPicker = ([bounds, detail]) => {
  frame.hidden = !bounds;
  chip.hidden = !detail;
  if (!bounds) return;
  for (const [prop, value] of Object.entries(bounds)) {
    frame.style[prop] = value + 'px';
  }
  if (!detail) return;
  title.textContent = detail.title || 'Window';
  icon.hidden = !detail.icon;
  if (detail.icon) icon.src = detail.icon;
  const left = Math.min(bounds.left + 3, innerWidth - chip.offsetWidth - 10);
  const top = bounds.top >= 60 ? bounds.top - 50 : bounds.top + 12;
  chip.style.left = Math.max(10, left) + 'px';
  chip.style.top = Math.max(10, Math.min(top, innerHeight - 58)) + 'px';
};

function finish(click = null) {
  return window.__TAURI__.core.invoke('finish_picker', { click });
}

addEventListener('click', event => {
  if (cancel.contains(event.target)) finish();
  else if (event.button === 0) finish({ x: event.clientX, y: event.clientY });
});
addEventListener('contextmenu', event => {
  event.preventDefault();
  finish();
});
addEventListener('keydown', event => {
  if (event.key === 'Escape') finish();
});
