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
    find('.paper').disabled = on;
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

  // The mobile comparison stacks the two halves of one recording. Copy the
  // received view from the same decoded frame, so it can't drift out of sync.
  const meeting = find('.shot-off video');
  const received = find('.shot-off canvas');
  const phone = matchMedia('(max-width: 640px)');
  let nextFrame = 0;
  function followMeeting() {
    if (nextFrame) meeting.cancelVideoFrameCallback(nextFrame);
    if (!phone.matches || meeting.readyState < 2) return;
    received.getContext('2d').drawImage(meeting, 640, 0, 640, 636, 0, 0, 640, 636);
    if (!meeting.paused) nextFrame = meeting.requestVideoFrameCallback(followMeeting);
  }
  if (meeting.requestVideoFrameCallback) {
    meeting.addEventListener('playing', followMeeting);
    phone.addEventListener('change', followMeeting);
  } else {
    find('.band').classList.remove('can-stack');
  }

  // Playing the trailer pauses the muted loops. It never starts on its own.
  find('video.trailer').addEventListener('play', () => {
    document.querySelectorAll('.shot-hero video, .shot-off video').forEach(video => video.pause());
  });

  // Only the hero starts on its own, once the monitor has settled. A user's
  // choice during the entrance takes precedence over the automatic start.
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  document.querySelectorAll('.shot-hero, .shot-off').forEach(clip => {
    const video = clip.querySelector('video');
    const toggle = clip.querySelector('.toggle');
    const label = toggle.getAttribute('aria-label');
    let autoplay = clip.classList.contains('shot-hero') && !still.matches;
    video.controls = false;
    toggle.hidden = false;

    function syncButton() {
      toggle.classList.toggle('paused', video.paused);
      toggle.setAttribute('aria-label', video.paused ? label : label.replace('Play', 'Pause'));
    }
    function play() {
      video.play().catch(syncButton);
    }
    video.addEventListener('play', syncButton);
    video.addEventListener('pause', syncButton);
    toggle.addEventListener('click', () => {
      autoplay = false;
      if (video.paused) play(); else video.pause();
    });
    still.addEventListener('change', () => {
      autoplay = false;
      if (still.matches) video.pause();
    });
    new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) video.pause();
    }).observe(clip);
    if (autoplay) addEventListener('load', async () => {
      await Promise.allSettled(clip.parentElement.getAnimations().map(a => a.finished));
      const bounds = clip.getBoundingClientRect();
      if (autoplay && bounds.bottom > 0 && bounds.top < innerHeight) play();
    });
  });
})();
