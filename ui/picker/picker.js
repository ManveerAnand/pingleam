'use strict';

let theme;
try { theme = localStorage.getItem('pingleam.theme'); } catch {}
document.documentElement.dataset.theme = ['light', 'dark'].includes(theme)
  ? theme : matchMedia('(prefers-color-scheme: light)').matches ? 'light' : 'dark';

const frame = document.querySelector('#frame');
const chip = document.querySelector('#chip');
const title = chip.querySelector('strong');
const actionHint = chip.querySelector('#chip-action');
const icon = chip.querySelector('img');
const cancel = document.querySelector('#cancel-btn');
const srStatus = document.querySelector('#sr-status');

let lastAnnouncement = '';
let announceRaf = 0;

function announce(message) {
  if (!srStatus || !message || message === lastAnnouncement) return;
  lastAnnouncement = message;
  if (announceRaf) {
    cancelAnimationFrame(announceRaf);
    announceRaf = 0;
  }
  srStatus.textContent = '';
  announceRaf = requestAnimationFrame(() => {
    announceRaf = 0;
    srStatus.textContent = message;
  });
}

window.paintPicker = ([bounds, detail, announcement]) => {
  frame.hidden = !bounds;
  chip.hidden = !detail;
  if (announcement) {
    announce(String(announcement));
  } else if (!bounds) {
    lastAnnouncement = '';
  }
  if (!bounds) return;
  for (const [prop, value] of Object.entries(bounds)) {
    frame.style[prop] = value + 'px';
  }
  if (!detail) return;
  title.textContent = detail.title || 'Window';
  if (actionHint) actionHint.textContent = detail.keyboard ? 'Enter' : 'Click';
  icon.hidden = !detail.icon;
  if (detail.icon) icon.src = detail.icon;
  const left = Math.min(bounds.left + 3, innerWidth - chip.offsetWidth - 10);
  const top = bounds.top >= 60 ? bounds.top - chip.offsetHeight - 10 : bounds.top + 12;
  chip.style.left = Math.max(10, left) + 'px';
  chip.style.top = Math.max(10, Math.min(top, innerHeight - chip.offsetHeight - 18)) + 'px';
};

function invoke(cmd, args) {
  const fn = window.__TAURI__ && window.__TAURI__.core && window.__TAURI__.core.invoke;
  if (typeof fn === 'function') return fn(cmd, args);
  return Promise.resolve();
}

function finish(click = null) {
  return invoke('finish_picker', { click });
}

function pickerKey(action) {
  return invoke('picker_key', { action });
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
  if (event.key === 'Escape') {
    event.preventDefault();
    finish();
  } else if (event.key === 'Tab') {
    event.preventDefault();
    pickerKey(event.shiftKey ? 'prev' : 'next');
  } else if (event.key === 'ArrowDown' || event.key === 'ArrowRight') {
    event.preventDefault();
    pickerKey('next');
  } else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') {
    event.preventDefault();
    pickerKey('prev');
  } else if (event.key === 'Enter' || event.key === ' ') {
    event.preventDefault();
    if (event.target === cancel) finish();
    else pickerKey('confirm');
  }
});
