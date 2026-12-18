(() => {
  const find = selector => document.querySelector(selector);
  const root = document.documentElement;
  const scheme = matchMedia('(prefers-color-scheme: light)');
  const theme = find('#theme');
  function nextTheme() {
    const light = root.dataset.theme ? root.dataset.theme === 'light' : scheme.matches;
    return light ? 'dark' : 'light';
  }
  function syncTheme() {
    theme.setAttribute('aria-label', 'Switch to ' + nextTheme() + ' theme');
  }
  syncTheme();
  scheme.addEventListener('change', syncTheme);
  theme.addEventListener('click', () => {
    root.dataset.theme = nextTheme();
    syncTheme();
    try { localStorage.setItem('pingleam-theme', root.dataset.theme); } catch {}
  });

  const demo = find('.demo');
  const notes = find('.notes');
  const slider = find('#opacity');
  const ghost = find('.ghost-btn');
  const pin = find('#pin');
  const frame = find('#frame');
  const status = find('#status');
  const slides = find('.slides');
  const title = find('#slide-name');
  const line = find('#line');
  const deck = [
    [title.textContent, line.textContent],
    ['The corona', 'That pale halo is the outer atmosphere of the Sun.'],
    ['First light', 'One bright bead of sunlight breaks over the lunar rim.']
  ];
  let current = 0;
  let timeout;
  function announce(message, showFrame = false) {
    clearTimeout(timeout);
    frame.hidden = !showFrame;
    status.textContent = message;
    timeout = setTimeout(() => {
      status.textContent = '';
      frame.hidden = true;
    }, 2300);
  }

  // The same 15–100 range, fill and readout as ui/app.js.
  function fade() {
    const value = slider.valueAsNumber;
    const fill = (value - slider.min) / (slider.max - slider.min);
    slider.style.setProperty('--val', Math.round(fill * 100) + '%');
    slider.setAttribute('aria-valuetext', value + '%');
    find('.opacity-value').textContent = value + '%';
    notes.style.setProperty('--opacity', value / 100);
  }
  slider.addEventListener('input', fade);
  fade();

  pin.addEventListener('click', () => {
    announce('Speaker notes pinned', true);
    frame.getAnimations().forEach(animation => {
      animation.currentTime = 0;
    });
  });
  demo.addEventListener('keydown', event => {
    if (event.key.toLowerCase() === 'p' && !event.altKey && !event.ctrlKey &&
        !event.metaKey && !event.repeat) pin.click();
  });
  ghost.addEventListener('click', () => {
    const on = ghost.getAttribute('aria-pressed') === 'false';
    ghost.setAttribute('aria-pressed', on);
    find('#mode').textContent = on ? 'On' : 'Off';
    find('.pinned-card').classList.toggle('is-ghost', on);
    notes.classList.toggle('through', on);
    announce(on ? 'Click through the notes to advance' : 'Clicks stop at the notes');
  });
  notes.addEventListener('click', () => announce('Turn on click-through to advance here'));
  slides.addEventListener('click', () => {
    current = (current + 1) % deck.length;
    slides.dataset.slide = current;
    [title.textContent, line.textContent] = deck[current];
    find('#count').textContent = '0' + (current + 1) + ' / 03';
    announce('');
  });

  // Clips play only while visible, never with reduced motion. Without JS or with
  // reduced motion the poster and the native controls remain.
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  document.querySelectorAll('.shot').forEach(clip => {
    const video = clip.querySelector('video');
    const toggle = clip.querySelector('.toggle');
    let paused = still.matches;
    if (paused) return;
    video.controls = false;
    toggle.hidden = false;
    // Start well after load so decoding never competes with the first paint or input.
    addEventListener('load', () => setTimeout(() => new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting && !paused) video.play().catch(() => {});
      else video.pause();
    }).observe(video), 3000));
    toggle.addEventListener('click', () => {
      paused = !paused;
      if (paused) video.pause(); else video.play().catch(() => {});
      toggle.classList.toggle('paused', paused);
      toggle.setAttribute('aria-label', toggle.getAttribute('aria-label').replace(paused ? 'Pause' : 'Play', paused ? 'Play' : 'Pause'));
    });
  });
})();
