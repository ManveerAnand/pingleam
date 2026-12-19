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

  // Every clip starts muted when it scrolls into view and pauses when it leaves,
  // to save battery and data. The HTML has muted and playsinline (iOS needs both) but not
  // autoplay, which ignores reduced motion and fetches video before it is seen. Reduced motion skips the autostart: the poster stays
  // and a play button (hidden for everyone else) starts it. Sound is never automatic.
  const still = matchMedia('(prefers-reduced-motion: reduce)');
  document.querySelectorAll('.shot-hero, .shot-off, .shot-trailer').forEach(clip => {
    const video = clip.querySelector('video');
    const toggle = clip.querySelector('.toggle');
    const sound = clip.querySelector('.sound');
    const label = toggle.getAttribute('aria-label');
    // The HTML names the 720p file, which is what phones download. A frame over 720 px wide gets 1080p.
    if (sound && clip.clientWidth > 720 && !navigator.connection?.saveData) video.src = 'media/trailer.mp4';

    function syncButton() {
      toggle.classList.toggle('paused', video.paused);
      toggle.setAttribute('aria-label', video.paused ? label : label.replace('Play', 'Pause'));
    }
    function setSound(on) {
      video.muted = !on;
      sound.setAttribute('aria-label', on ? 'Turn sound off' : 'Turn sound on');
      sound.classList.toggle('on', on);
    }
    function play() {
      video.play().catch(e => { if (e.name === 'NotAllowedError') toggle.hidden = false; }); // autoplay refused (low-power mode): offer a tap; a play() cut short by scrolling away is not a refusal
    }
    function syncMotion() {
      toggle.hidden = !still.matches;
      if (still.matches) video.pause();
    }
    video.addEventListener('play', syncButton);
    video.addEventListener('pause', syncButton);
    toggle.addEventListener('click', () => (video.paused ? play() : video.pause()));
    still.addEventListener('change', syncMotion);
    syncMotion();
    if (sound) {
      sound.hidden = false;
      sound.addEventListener('click', () => setSound(video.muted));
    }
    new IntersectionObserver(([entry]) => {
      if (entry.isIntersecting) {
        if (!still.matches) play();
      } else {
        video.pause();
        if (sound) setSound(false);
      }
    }, { threshold: .2 }).observe(clip);
  });
})();
