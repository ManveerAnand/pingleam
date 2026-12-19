# PinGleam trailer: real recording plan

Goal: replace the generated mockups with real footage of PinGleam on a real Windows 11 desktop.
You record the raw clips once. Another AI cuts them into:

- **Trailer**, 16:9, 1920×1080, 45–60 s (site hero, YouTube, Store trailer, Product Hunt)
- **Short**, 9:16, 1080×1920, 30 s (Shorts, Reels, TikTok, X, LinkedIn)
- **Stills** pulled from the same clips for the v2 Store cards, site shots and og.png

## 1. Set up the desktop (10 min, once)

- [ ] **Privacy first.** Close everything personal: interview notes, chats, mail, browser tabs with accounts.
      Nothing in the clips should show your files, names or messages.
- [ ] Focus / Do not disturb **on** (no toasts mid-take). Quit KDE Connect, WhatsApp, Orca and other tray noise if you can.
- [ ] A clean, real wallpaper (Windows default bloom or a plain photo). No other app's branding in frame.
- [ ] Display scale 125% or 150% so text reads on a phone. Resolution 1920×1080 if the monitor allows.
- [ ] Taskbar: only the apps used in the shoot. Clock visible is fine.
- [ ] Theme: record everything in **dark**, then repeat shot A2 in **light** (for the Store card variant).
- [ ] Reset PinGleam: Unpin all, opacity default, onboarding already done.

**Props (real apps, neutral content):**

| Prop | Use | Content |
|---|---|---|
| Notepad | the "notes" window | `demo/scene/talk-notes.txt` (a teleprompter script, nothing personal) |
| PowerPoint or a browser with `demo/scene/slides.html` | what sits underneath | a short slide deck (eclipse talk, matches the notes; click advances) |
| OBS Studio | the recorder | one Display Capture source, preview visible |
| Teams / Meet / Zoom | screen share | a meeting with yourself on a second device (phone or laptop) |

## 2. How to record

- **Screen:** OBS, Display Capture, 1920×1080, 60 fps, MKV (remux to MP4 later), CQP/CRF ~18.
  Turn on a cursor highlight if you have one (PowerToys Mouse Highlighter is fine).
- **Phone:** for Off-record shots only (see C1). Landscape, 4K/30 or 1080/60, locked exposure, on a stand,
  pointed square at the monitor. Turn off the room lights that reflect on the screen.
- **Takes:** each clip 3 times. Move the mouse **slowly** and pause ~1 s before and after every click.
  Leave 2 s of stillness at the start and end of every take (gives the editor cut room).
- **No voice** while recording. The voiceover/captions are added in the edit.
- Name files `<id>-take<n>.mp4`, e.g. `B1-take2.mp4`. Put them in `D:\PinGleamFootage\` (outside the repo, they are big).

**Important about Off-record:** OBS and every screen share *cannot* see an Off-record window. That is the feature.
So for C-shots you need two views of the same moment: the **phone** filming the real monitor (you see the notes),
and the **OBS / meeting** recording (notes are gone). The editor puts them side by side.

## 3. Shot list

Default shortcuts (if you changed any, reset them first: Settings → Shortcuts → Reset).

| ID | Feature | What to do on screen | Length |
|---|---|---|---|
| **A1** | The problem | Notepad over slides. Click the slide window to advance: Notepad drops behind it. Click Notepad back. Do it twice, looking annoyed with the mouse. | 6 s |
| **A2** | Pick | Press `Ctrl+Alt+Shift+W` (or the tray board's Pick button). Hover over 2–3 windows so the orchid outline moves, then click Notepad. Card appears on the board. | 6 s |
| **A3** | Pin from front | Focus Notepad, press `Ctrl+Alt+Shift+P`. Click the slides: Notepad stays on top. | 4 s |
| **B1** | Opacity | Drag the card's slider from 100% to ~55% slowly, then `Ctrl+Alt+Shift+Down` twice. Slides visible through the notes. | 6 s |
| **B2** | Click-through | Turn click-through on (`Ctrl+Alt+Shift+T`). Click *through* Notepad onto the slides 2–3 times (a click advances them); the notes stay put. | 6 s |
| **B3** | Peek | Hold `Ctrl+Alt+Shift+Space` ~2 s: every pin fades away. Release: they come back. | 4 s |
| **C1** | Off-record, recording | OBS recording + preview visible. Turn Off-record on for Notepad. **Phone films the monitor** (notes visible) while **OBS records** (notes absent). Advance a slide or two. | 10 s |
| **C2** | Off-record, meeting | Share the whole screen in Teams/Meet. Phone films your monitor *and* the second device showing the meeting view in one frame if possible; otherwise film each. Notes on your screen, not in the share. | 10 s |
| **D1** | Remember | Turn on Remember for Notepad. Close Notepad. Reopen it: it pins itself with the same opacity. | 6 s |
| **D2** | Shortcuts | Tray flyout → keyboard icon → change one shortcut (record a new key), then hover a flyout button to show the new hint. Reset after. | 6 s |
| **E1** | Tray | Click the tray icon: flyout opens. Hover across its buttons. Open the board. | 4 s |
| **E2** | Unpin all | With 2–3 windows pinned (some faded, one click-through), press `Ctrl+Alt+Shift+Backspace`. Everything returns to normal at once. | 4 s |
| **F1** | B-roll | 15 s of you simply working: notes pinned at 60%, scrolling slides, typing a line in the notes. Calm, no clicks needed. | 15 s |

Also grab: 3 s close-up of the tray icon (zoom in OBS, or crop later), and the board in light theme (A2 again).

## 4. Hand-off to the editing AI

Give it: the footage folder, this file, `brand/` (icon, colours), and these rules.

**Trailer order (≈55 s):** A1 → A2 → B1 → B2 → C1 (split) → C2 (split) → B3 → D1 → E2 → end card.
**Short order (30 s):** use `docs/research/launch.md` §5.4, swapping in the real clips (A1, A2, B1+B2, C1 split, B3+E2, end card).

**End card:** PinGleam icon, `pingleam.manveer.live`, "Free · Open source · Windows 11", official Microsoft Store badge from `media/microsoft-store-dark.svg` or its light variant. The Store listing is live at https://apps.microsoft.com/detail/9PF1BBPR810R.

**Caption wording (must follow, from CLAUDE.md):**
- Off-record = "Windows leaves this out of screen shares and recordings. Cameras and phones still see it."
- Follow CLAUDE.md wording rules; describe capture exclusion precisely for recording and presenting.
- Pitch it for recording, presenting, streaming, teleprompter notes.
- Short captions, sentence case, one idea per caption.

**Style:** cut on the click, no zoom-shake effects, soft cursor zooms only where text must be read,
quiet music, orchid (`brand/`) accent only on captions and end card.

## 5. After the shoot

- [ ] Stills from A2, B1, B2, C1, D1, E1 → v2 Store cards (regenerate with `packaging/msix/listing/showcase/build.mjs`)
- [ ] New site shots and `site/og.png`
- [ ] Replace `media/*.mp4/gif` used in README with real-footage loops
