# Motion trailer · 19 December 2026

The approved real footage, wrapped in motion graphics, kinetic type, keycaps, click ripples and an
original soundtrack. Every pixel of the desktop is the recorded take. The graphics sit around the
footage, on the background or in pills. Nothing is painted into the captures or removed from them.

## Re-render

```powershell
cd demo/motion; npm install; python build.py D:/PinGleamFootage
```

The build reads only the raw takes and writes to `D:\PinGleamFootage\motion\`. It runs music, clip
proxies, two Remotion renders, two stills, mux and loudness, then review sheets. It takes about 10–15 minutes.
Run a single step with `python build.py D:/PinGleamFootage music|proxies|render|finish|review`.
Preview frames: `node frames.mjs Trailer 600 1500`. Live editing: `npm run studio`.

| Path in the repo | What it is |
| --- | --- |
| `demo/motion/src/timeline.json` | The single source of truth. It holds both cuts (segments, source in-points, speed, crop boxes), every graphic and SFX event, the music arrangement and the measured slider curve. |
| `demo/motion/src/Film.tsx` | Remotion scenes: camera, cards, captions, keycaps, ripples, counter, splits, title and end cards, poster and thumbnail. |
| `demo/motion/music.py` | Synthesizes the theme, stems and UI sound effects from the timeline. |
| `demo/motion/build.py` | The one command. |
| `demo/motion/MUSIC-LICENSE.md` | Copied to `music\LICENSE.md`. |

## Deliverables (`D:\PinGleamFootage\motion\`)

| File | Spec | Length | Size | Loudness |
| --- | --- | ---: | ---: | --- |
| `trailer-motion-16x9.mp4` | 1920×1080, 60 fps, H.264 High, yuv420p, AAC 320k 48 kHz, faststart | 60.000 s | 32.8 MB | −14.0 LUFS, true peak −3.5 dBTP, LRA 3.8 |
| `short-motion-9x16.mp4` | 1080×1920, same spec | 30.000 s | 14.8 MB | −14.0 LUFS, true peak −1.7 dBTP, LRA 4.5 |
| `trailer-motion-silent.mp4` | 16:9 picture with **UI SFX only**, no music | 60.000 s | 30.5 MB | Not normalised. Lay a new track under it. |
| `poster-motion.png` | 1920×1080 | | 1.9 MB | |
| `thumb-motion.png` | 1280×720 YouTube thumbnail, "Notes stay on top." | | 0.9 MB | |
| `music\pingleam-theme.wav` | 48 kHz 24-bit, −14 LUFS | 60 s | | |
| `music\pingleam-short.wav` | Arrangement for the short | 30 s | | |
| `music\stems\` | drums, bass, music (pad + arp), fx (risers, impacts), pre-master | 60 s | | |
| `music\LICENSE.md` | Original, generated in code, MIT | | | |
| `review\` | 1 fps contact sheets for each video, `loudness.md` (ebur128 summaries) | | | |

## Beat map (120 BPM, 1 beat = 0.5 s = 30 frames, 1 bar = 2 s)

16:9 trailer:

| Bars | Time | Picture | Sync points |
| --- | --- | --- | --- |
| 1–2 | 0–4 s | A1, two pieces, card on the right. The headline "Your notes keep / falling behind." stands on the left. | Notes drop at 1.0 s and 3.0 s, both on beats. The second line falls in on the first drop and bounces on the second. Punch-in on each drop. Muffled intro and a riser. |
| 3 | 4–6 s | Title card: icon springs in, PinGleam wordmark with a light sweep, "Keep any window on top." | **Downbeat drop** with an impact and the full beat |
| 4–6 | 6–12 s | A2 Pick at 1.129× | Keycaps Ctrl Alt Shift W press on 16ths at 6.1–6.5 s. The picker opens at 6.5 s. **Click at 10.0 s (bar 6 downbeat)** brings a ripple, a glow pulse on Notepad and a punch-in. The pluck arp enters at bar 4. |
| 7–8 | 12–16 s | B1 Fade at 1.3× | A live counter tracks the real slider from 100% to 55%. The ↓ shortcut presses land at 15.05 s (to 50%) and 15.75 s (to 45%). |
| 9–10 | 16–20 s | B2 click-through at 1.34× | The clicks fall on beats at 17.0 s and 19.0 s. Each ripple lands where the pointer clicks, and the slide title changes on the same beat. |
| 11 | 20–22 s | "Now the clever part." then "Off-record." with the rim gradient | Break: drums out, pad and sub hold, riser |
| 12–15 | 22–30 s | C1 split, which wipes open from the centre. "Your screen" sits beside "What the recording sees" and a REC pill that pulses on the beat. The lower third reads "Windows leaves it out of screen shares and recordings." / "Cameras and phones still see it." | **Second drop at 22.0 s**. Slide changes at 23.98 s (bar 13 downbeat) and 27.93 s, matched to the frame on both sides. |
| 16–17 | 30–34 s | C2 split: "What the meeting sees" with a Sharing pill | Slide change at 32.48 s, the same frame on both sides |
| 18–23 | 34–46 s | Montage, 1.5 bars each, cuts on beat 3. B3 shows Ctrl Alt Shift Space and a hold bar that fills while the key is held. D1 adds a "Remembered" bookmark pill as Notepad re-pins at 60%. D2's W keycap flips to K when the real editor records K. E2 slams the Backspace keycap, flashes, and both pins restore at 43.0 s. | Snare roll through the second half of bar 23 |
| 24–26 | 46–52 s | F1 b-roll, slow push-in. Three facts stagger in on beats: "Free & open source", "About 4 MB", "No account. No telemetry." (from README and the privacy page) | Music opens up: half-time kick, light hats |
| 27–30 | 52–60 s | End card: icon, PinGleam, "Free · Open source · Windows 11", pingleam.manveer.live | **Final hit at 52.0 s**. Graphics settle by about 53.2 s. Background drift and grain freeze at 56.7 s, so the frame holds still for 3.3 s. The pad tail fades to silence at 60.0 s. |

9:16 short (15 bars): headline on screen at frame 0, notes drop at 0.5 s. Bar 2 drop opens Pick, with
its click on the bar 4 downbeat at 6.0 s. Fade 8–10 s with the counter. Click-through 10–12 s, click at 11.0 s.
Off-record stacked 12–20 s ("Your screen" over "What the recording sees"). Break at bar 7, second drop at 14.0 s
on the first slide change. Peek 20–22 s. Unpin all 22–24 s. End card 24–30 s from the final hit, with the last 3.3 s still.
Captions and keycaps sit in the top band. The footage card ends at y = 1620, so nothing is in the bottom 15%.
There are no letterbox bands.

## Measured, not guessed

- Event times came from frame-by-frame luma analysis of the takes (`ffmpeg` raw frames + numpy). A1 drops at
  4.067 / 9.967 s. A2 picker 2.683 s, click 6.633 s. B1 slider drag 4.3–6.15 s, shortcut presses 8.167 / 9.083 s.
  B2 slide changes 4.983 / 7.667 s. B3 hold 3.400–5.433 s. D1 close 6.8 s, re-pin 8.633 s. D2 records K at 11.65 s.
  E2 restore 3.917 s. The counter reads the slider fill per frame: 100% → 55% → 50% → 45%.
- **B1's second shortcut press is at 9.083 s**, after the plain cut's out-point (8.7 s). The motion cut runs to 9.4 s, so both presses are shown.
- **C1 sync:** the two C1 recordings run at slightly different speeds. The slide changes sit 3.950 s apart on
  screen and 3.983 s apart in the capture. A constant offset left the second change 3 frames out. The capture side
  is retimed by 0.835% (`otherRate`), so both changes match to the frame. C2 needed only the +0.16 s offset and is
  frame-exact. Checked on the proxies and on the final trailer.
- Captions follow CLAUDE.md: no "invisible", "hidden" or similar. Off-record is described only as Windows
  leaving it out of screen shares and recordings, always with "Cameras and phones still see it." There is no Store badge.

## Music

`music.py` writes an original electronic track at 120 BPM in A minor. The chords are Am9, Fmaj7, Cadd9 and G6.
It has a synthesized kick, clap, closed and open hats, a sine sub, an offbeat mid bass, a detuned five-saw pad,
a plucked 16th arpeggio with a ping-pong delay, noise risers and impacts. The pad and bass are sidechained to
the kick. A synthetic-IR reverb, high-passes, bus saturation and a look-ahead limiter finish the mix.
ffmpeg `loudnorm` then sets the level in two passes with linear gain.
The UI SFX are generated the same way: keycap ticks, a slam thump, click pops, a REC blip and glass whooshes.
They are placed from the timeline events. A fixed seed makes reruns byte-identical (checked with md5).
**Source and licence:** generated entirely by this script. It uses no samples or third-party audio. It is MIT
like the project and has no Content ID registration.

## Not verified / unsure

- **Nobody has listened to the mix on speakers.** The checks were spectrogram, waveform and loudness meters only.
  The arrangement matches the beat map visually, but the sound itself (taste, balance, harshness of the naive saws)
  needs a human ear.
- The contact sheets were reviewed at 1 s. Single frames were inspected at the key moments. Not every frame was watched in motion.
- Clean-checkout re-render: the build ran end to end from this tree, and the music is deterministic. Video
  renders were not byte-compared across two runs, because x264 output is stable for the same input but this wasn't proven here.
- Remotion licence: free for individuals and companies of up to 3 people. Larger teams need a company licence.
- Text in the app UI at 9:16 is small, because the short shows the real window at about 1:1.
- `review\` uses `C:\Windows\Fonts\arial.ttf` for sheet timestamps (Windows-only).

## With more time

- Stereo-widened, warmer music using band-limited oscillators, plus a pass on real monitors.
- A thin animated arrow or bracket pointing at the gap on the capture side of C1. It was optional and left out
  to keep the split clean.
- A D2 crop that hides the partly covered Notepad on the left of the shortcut editor.
- Accent transitions are limited to two: the split wipe and the title light sweep. A third (zoom-through into
  the end card) could add lift.
