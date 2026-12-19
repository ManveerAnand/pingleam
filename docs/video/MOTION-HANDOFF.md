# Handoff: motion-graphics trailer for PinGleam

You are taking an existing, approved screen-recording cut and turning it into a trailer that pops: motion graphics,
kinetic type, beat-synced cuts and music. The footage is real and stays real. Your job is the packaging around it.

Read first, in this order:
1. `CLAUDE.md` (repo root): product rules and the wording rules. They are hard rules.
2. This file.
3. `docs/video/TAKE-REPORT.md`: which take is best for each shot, and where the action happens.
4. `demo/edit/edit.cjs`: the current plain cut. Its cut list (source, in-point, length) and crop boxes are measured
   and correct. Reuse them; don't re-measure from scratch.

## 1. The product in one breath

PinGleam is a free, open-source Windows 11 tray app. It pins any window on top, fades it (opacity slider), makes it
click-through, and has **Off-record**: Windows leaves the pinned window out of screen shares and recordings.
Audience: people who record videos, present, stream or teach and keep notes on screen.
Site: pingleam.manveer.live. Licence: MIT. About 4 MB. Rust + Tauri.

## 2. Inputs (all local, nothing to download)

| What | Where |
|---|---|
| Raw takes, 2560×1600, 60 fps H.264 | `D:\PinGleamFootage\*.mp4` (C2 receiver is `.webm`, variable frame rate) |
| Best takes | `A1-take2, A2-take2, B1-take3, B2-take3, B3-take2, D1-take3, D2-take2, E1-take4, E2-take1, C1-screen-take3, C1-capture-take3, C2-screen-take2, C2-receiver-take2.webm` |
| Current plain cut (reference for pacing) | `D:\PinGleamFootage\edit\trailer-16x9.mp4` (55 s), `short-9x16.mp4` (30 s) |
| Frame sheets of the current cut | `D:\PinGleamFootage\edit\review\` |
| Icon | `brand/final/icon.svg` |
| Fonts (OFL) | `site/fonts/syne-latin.woff2` (display), `plus-jakarta-sans-latin.woff2` (UI/body), `jetbrains-mono-latin.woff2` (keycaps if wanted) |
| Colours | `site/tokens.css`. Orchid `#AD63EE`, deep `#6E20A8`, light `#F4BAFF`, ink `#FDF9FF`, background `#140923`. Accent orange `#FF8E36` → `#FFD373`. Rim gradient: `#F4BAFF #AD63EE #6E20A8 #FFBD4C #FF7D2F #CD78FF` |
| Default shortcuts | Pick `Ctrl+Alt+Shift+W`, Pin front `Ctrl+Alt+Shift+P`, Fade `Ctrl+Alt+Shift+↑/↓`, Click-through `Ctrl+Alt+Shift+T`, Peek hold `Ctrl+Alt+Shift+Space`, Unpin all `Ctrl+Alt+Shift+Backspace` |

### What each shot shows (source times are seconds into the best take; boxes are x, y, w, h in source pixels)

| Shot | In → length | Box | What happens |
|---|---|---|---|
| A1 problem | 2.6 → 5.7 | 126,308,1760,990 | Clicking the slides drops the Notepad notes behind them, twice |
| A2 pick | 1.95 → 7.0 | 352,286,1888,1062 | Picker outline (orchid glow) moves to Notepad, click, board shows "1 pinned" |
| B1 fade | 3.5 → 5.2 | 416,346,1728,972 | Slider 100% → 55%, then two shortcut presses to 45% |
| B2 click-through | 1.7 → 7.0 | same | Two clicks go *through* the notes and advance the slides to "First light" |
| C1 Off-record, recording | 4.4 → 6.6 | split | `C1-screen` (Off-record off = your screen) vs `C1-capture` (Off-record on = recording). Align: capture offset −0.0167 s |
| C2 Off-record, meeting | 7.35 → 5.4 | split | `C2-screen` vs `C2-receiver.webm` (Chrome screen-share view). Receiver offset +0.16 s |
| B3 peek | 2.45 → 4.0 | board | Holding the shortcut fades every pin away, release brings them back. Clearest ~4.3 s into the take |
| D1 remember | 2.95 → 7.0 | board | Remember on, Notepad closes and reopens, pins itself again at 60% |
| D2 shortcuts | 7.34 → 0.67 (flyout), 9.6 → 3.18 (editor), 16.9 → 2.4 (hint) | flyout 1836,1158,656,368; editor 1460,488,640,360; hint 1916,1248,496,278 | Tray flyout → keyboard icon → shortcut editor, record a new key (W → K), hover shows the new hint |
| E1 tray | ~8–10 | 1836,1158,656,368 | Tray icon, flyout, Pick tooltip |
| E2 unpin all | 2.45 → 3.3 | board | Two pinned windows return to normal at once |
| F1 b-roll | whole take, 20 s | wide | Notes pinned at 60%, scrolling slides, typing a line |

Source slide changes for split alignment: C1 at 5.867 / 9.817 (screen) vs 5.850 / 9.833 (capture);
C2 at 5.883 / 9.833 (screen) vs 6.038 / 10.000 (receiver). Keep splits matched within one frame.

## 3. Deliverables

Write to `D:\PinGleamFootage\motion\` (big files stay out of the repo):

1. `trailer-motion-16x9.mp4`: 1920×1080, 60 fps, H.264 High, yuv420p, AAC 320k stereo 48 kHz, −14 LUFS integrated,
   true peak ≤ −1 dBTP, `+faststart`. Length 50–65 s.
2. `short-motion-9x16.mp4`: 1080×1920, 60 fps, 25–30 s, same audio spec. Built for muted autoplay: the hook must work
   in the first 1.5 s with no sound.
3. `trailer-motion-silent.mp4`: the 16:9 cut without music (so the owner can swap the track).
4. `music\pingleam-theme.wav` (48 kHz, 24-bit) plus stems if you made them (drums, bass, music, fx), and a
   `music\LICENSE.md` that proves the music is free to use commercially (see §6).
5. `poster-motion.png` (1920×1080) and `thumb-motion.png` (1280×720, YouTube thumbnail: big readable words + product shot).
6. `review\`: contact sheets (one frame every 1 s) for each video, and a loudness report (ffmpeg `ebur128`).

In the repo: the source project (e.g. `demo/motion/`), one command to re-render everything, and
`docs/video/MOTION-REPORT.md` (what you made, durations, the beat map, music source/licence, anything unsure).
`demo/motion/package.json` exists as an empty stub; take it over or replace it. Add `node_modules`, build output
and any footage symlink to `.gitignore`.

## 4. Creative direction

**Feel:** premium Windows 11 utility, calm confidence, not hype. Think Apple/Linear product film energy on a tiny
budget: dark glass, orchid light, crisp type, motion that explains. One bold move per beat, everything else quiet.

**Tempo:** 116–124 BPM. Cut on beats. Big moments (Pick click, Off-record reveal, end card) land on downbeats.

### Storyboard (16:9, ~58 s at 120 BPM; 1 bar = 2 s)

| Bars | Time | Picture | Motion graphics | Music |
|---|---|---|---|---|
| 1–2 | 0–4 s | A1: notes fall behind the slides, twice. Quick punch-ins on each drop | Kinetic headline builds word by word: "Your notes keep" / "falling behind." Second line drops down like the window does | Filtered pad, muffled kick, riser into bar 3 |
| 3 | 4–6 s | Hard cut to dark orchid background | Icon springs in, "PinGleam" in Syne, tagline "Keep any window on top." Light sweep across the wordmark | **Drop**: full beat starts |
| 4–6 | 6–12 s | A2: picker glides to Notepad, click | Keycaps `Ctrl Alt Shift W` pop in bottom-left as the picker opens, each key presses on a 16th. Click ripple + glow pulse on the pinned window. Caption "Pick any window." | Pluck arp enters |
| 7–8 | 12–16 s | B1 fade | Big live counter "100%" → "45%" tracking the slider, gradient bar fill. Caption "Fade it." | |
| 9–10 | 16–20 s | B2 click-through | Click ripples where the pointer clicks *through* the notes; slide titles change on beat. Caption "Click right through it." | |
| 11 | 20–22 s | Black-orchid title card | "Now the clever part." small, then **"Off-record."** big with orchid rim glow | Break: drums drop out, riser |
| 12–15 | 22–30 s | C1 split | Split wipes open from centre. Left label "Your screen", right label "What the recording sees" with a pulsing red REC pill. Optional thin animated arrow pointing at where the notes are missing. Lower-third: "Windows leaves it out of screen shares and recordings." small line "Cameras and phones still see it." | Second drop |
| 16–17 | 30–34 s | C2 split | Same layout, right label "What the meeting sees" + "Sharing" pill | |
| 18–21 | 34–42 s | Montage, 1 bar each: B3 peek, D1 remember, D2 shortcuts, E2 unpin all | Each with a one-line caption and its keycaps: Peek shows `Ctrl Alt Shift Space` with a hold-bar filling while held. Remember: small bookmark icon pop. Shortcuts: W key flips to K. Unpin all: `Backspace` key slam + quick flash | Fills, snare roll into the outro |
| 22–24 | 42–48 s | F1 b-roll, slow push-in | Three short facts stagger in: "Free & open source" / "About 4 MB" / "No account. No telemetry." | Music opens up, fewer drums |
| 25–29 | 48–58 s | End card | Icon + "PinGleam", "Free · Open source · Windows 11", "pingleam.manveer.live". Slow orchid light drift. Hold ≥3 s still at the end | Final hit on bar 25, pad tail fades out |

**Short (9:16, 30 s):** hook first frame (A1 with the headline already on screen), then Pick → Fade → Click-through →
Off-record (stacked top/bottom, top "Your screen", bottom "What the recording sees") → Peek → Unpin all → end card.
Captions larger, inside the middle 80% (platform UI covers the bottom ~15% and the right edge). Crop tight to the
action; no empty dark bands (the plain cut had them).

### Motion-graphics toolkit (build these once, reuse)
- **Camera:** animated crop on the 2560×1600 source. Ease between boxes (cubic in-out or spring), small punch-in
  (1.00 → 1.04) on cuts, gentle drift during holds. No shake, no rotation.
- **Kinetic type:** per-word or per-line reveal (rise 20–30 px + fade + slight blur-to-sharp, 6–10 frame stagger).
  Syne for headlines, Plus Jakarta Sans for captions. Sentence case. Max ~6 words on screen at once.
- **Keycaps:** glass keycaps (dark glass, 1 px light top edge) that pop in staggered and depress on press.
- **Click ripple:** orchid ring that expands and fades at the pointer position on real clicks (read the click
  times from the footage).
- **Transitions:** cuts on the beat, plus at most 3 accent transitions in the whole trailer (light sweep, quick
  zoom-through or a glass wipe). Never use stock slideshow transitions.
- **Labels/pills:** dark glass pill, white text, 1 px light border. REC pill: red dot pulsing at the beat.
- **Background for title cards:** `#140923` with slow orchid radial glows and a little film grain.
- Keep every graphic away from the real UI you're showing; never cover the notes, the board or the pointer action.

## 5. Tools (suggested, your call)

- **Remotion 4** (React → video) is a good fit: `<OffthreadVideo>` with trim + CSS transforms for the camera,
  `spring()`/`interpolate()` for motion, `<Audio>` for music, renders with `npx remotion render`. Check the current
  Remotion docs for the trim prop name (`startFrom` vs `trimBefore`) and licence terms (free for individuals).
  Point it at the footage with a gitignored junction or `--public-dir`, not by copying gigabytes into the repo.
- Alternative: HTML/Canvas timeline rendered frame by frame with Playwright, then muxed with ffmpeg.
- ffmpeg 6 is installed. Node 22. Python 3 with numpy (scipy installable).
- Loudness: `ffmpeg -i x.mp4 -af ebur128=peak=true -f null -` and normalize with `loudnorm` two-pass.

## 6. Music (must be clean)

Pick one, in this order of preference:
1. **Compose it yourself in code** (numpy/scipy synthesis or a JS/Python sequencer writing WAV): modern, warm
   electronic, 116–124 BPM, minor-key but bright. Elements: soft kick, clap/snare, closed hats, sub bass, wide pad
   chords, a plucked arp, risers/whooshes for transitions, impacts on the drops. Mix it properly (sidechain the pad to
   the kick, high-pass non-bass parts, gentle bus compression, limiter). Because you generate every sample, it is
   original and free to use. State that in `music/LICENSE.md` and commit the generator script.
2. A **CC0 / public-domain** track whose licence page you save next to the file (URL, date, licence text).
   No "free for personal use", no attribution-required tracks unless the credit fits in the YouTube description,
   no Content ID-registered music, nothing ripped from YouTube or games.

Never use copyrighted songs. If unsure about a licence, use option 1.
Add matching SFX (keycap clicks, soft whooshes, the REC blip) generated the same way.

## 7. Hard rules

- **Real footage only.** No AI-generated or faked UI, desktops or screenshots. Do not paint the notes into the
  Off-record capture or remove them from the "Your screen" side. Graphics go *around* the footage.
- **Wording:** never use invisible, undetectable, hidden, stealth, secret, or anything about interviews, exams,
  proctoring or cheating. Off-record is always described as "Windows leaves it out of screen shares and
  recordings", and wherever it appears, add "Cameras and phones still see it." Pitch: recording, presenting,
  streaming, teaching, teleprompter notes.
- No Microsoft Store badge yet (not approved). No claims you can't see in the footage (no "AI", no "#1").
- Don't drive or record the screen, don't touch any running `pingleam.exe`. Work on files only.
- Don't publish, upload or post anything. Don't commit the footage or rendered videos.
- If you use git: commit only your project files, report, `.gitignore` changes and `HANDOFF.md` notes.

## 8. Quality bar (check before you report)

- [ ] Watch every second at 1 s contact-sheet resolution: no caption covers the action, nothing clipped at the
      edges, text readable at 50% size, the 9:16 version has no empty bands and nothing in the bottom 15%.
- [ ] Splits stay in sync (slide changes within one frame on both sides).
- [ ] Cuts land on beats (list the beat map in the report).
- [ ] Audio −14 LUFS ±1, true peak ≤ −1 dBTP, no clipping, music fades out cleanly, no silence gaps.
- [ ] Captions spelled right and compliant with §7.
- [ ] Re-render from a clean checkout with the one command, and it matches.

Report back with: file paths, durations, sizes, loudness numbers, the music source and licence, the contact-sheet
paths and anything you'd change with more time.
