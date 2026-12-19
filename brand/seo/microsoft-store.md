# Microsoft Store · English (US)

## Title

PinGleam

## Short description

Turn your notes into a floating teleprompter. Pin a window over your slides, adjust its opacity and click through to the controls underneath.

## Long description

Keep your script in the notes app you already use. With PinGleam, you can pin that window just below the camera, fade it until you can see the recording preview and press Record right through your notes.

Presenting slides? Pick your speaker cues with the mouse or keyboard. Turn on click-through to advance a slide without moving the notes. Turn it off to edit them. You can also float a reference over a drawing or keep a running order above your stream controls.

Off-record shows a live copy of your pinned window. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. Capture tools that bypass Windows can still show it, so test your setup before presenting. Choose Touch to edit the original window. It appears in shares again while you edit.

Need to see what is behind your notes for a second? Hold Ctrl+Alt+Shift+Space to Peek: every pin fades away and lets clicks through until you let go. Bookmark a pinned app and PinGleam remembers it, pinning it the same way the next time it opens.

Manage pins from the system tray. When you finish, press Ctrl+Alt+Shift+Backspace to unpin everything. PinGleam is free and runs locally on Windows 11. No account or transcription needed.

## Keywords

```text
always on top
pin window
floating notes
transparent window
click through
teleprompter
window opacity
```

## Features

```text
Pin an open window using the picker or a keyboard shortcut
Adjust each window’s opacity from 15% to 100%
Click through notes to advance slides or press Record
Use Off-record for a live copy. Windows leaves it out of screen shares and recordings.
Bring the original window back to edit with Touch
Hold a key to Peek behind every pin, then let go
Remember an app and pin it automatically when it opens
Manage pins from the system tray and unpin everything with one shortcut
Choose whether to start PinGleam when you sign in
```

## Desktop screenshots in upload order

Upload the ten 1920 × 1080 sRGB PNGs in this order. Copy the second column into Partner Center.

| Showcase PNG | Caption |
| --- | --- |
| [01-hero.png](../../packaging/msix/listing/showcase/01-hero.png) | Keep speaker notes in your own app and pin them over your slides. |
| [02-picker.png](../../packaging/msix/listing/showcase/02-picker.png) | Press Ctrl+Alt+Shift+W, then click the highlighted window to pin it. |
| [03-opacity.png](../../packaging/msix/listing/showcase/03-opacity.png) | Drag the opacity slider from 15% to 100% to balance your notes against the slide. |
| [04-click-through.png](../../packaging/msix/listing/showcase/04-click-through.png) | Turn on click-through to advance a slide without moving your notes. |
| [05-recording.png](../../packaging/msix/listing/showcase/05-recording.png) | Off-record shows a live copy of your notes. Windows leaves it out of screen shares and recordings. |
| [06-meeting.png](../../packaging/msix/listing/showcase/06-meeting.png) | Compare your screen with the meeting view. Off-record shows a live copy of your notes. Windows leaves it out of screen shares and recordings. |
| [07-peek.png](../../packaging/msix/listing/showcase/07-peek.png) | Hold Ctrl+Alt+Shift+Space to fade every pin and click through. Release the keys to restore each pin’s settings. |
| [08-remember.png](../../packaging/msix/listing/showcase/08-remember.png) | Bookmark a pinned app. Its main window pins automatically with the same settings the next time it opens. |
| [09-tray.png](../../packaging/msix/listing/showcase/09-tray.png) | Manage pinned windows from the tray flyout or the main board in light or dark mode. |
| [10-unpin.png](../../packaging/msix/listing/showcase/10-unpin.png) | Press Ctrl+Alt+Shift+Backspace to unpin all windows. After a crash, reopen PinGleam to restore your windows. |

### Display art

- [Box art](../../packaging/msix/listing/showcase/box-art.png) · 2160 × 2160
- [Poster](../../packaging/msix/listing/showcase/poster.png) · 1440 × 2160
- [Optional hero art](../../packaging/msix/listing/showcase/hero-art.png) · 3840 × 2160, text-free

### Sources and regeneration (internal)

Cards 01–03 and 08 pair cropped footage with the current board. Card 04 pairs two frames
from the same click-through clip. The rings on 04 and 08 mark the cursor and bookmark.
Cards 05–06 use the two sides of their [recorded comparisons](../../media/README.md).
The presenter view comes from a matching take with Off-record off. The outputs are a
Windows recording and a local Chrome monitor-share stream. No remote call was made.

Card 07 layers the opaque Notepad crop at 10% over the clear slide from the same hero
clip, next to the active Peek button. Card 08 shows the saved bookmark state. Neither
is a recording of the action. Cards 09–10 use the current flyout and board. All panels
come from `ui/index.html` with sample data from `ui/dev-mock.js`. Keycaps are annotations.

Run the [generator](../../packaging/msix/listing/showcase/build.mjs) from the repo root
with Node 22+, FFmpeg and Playwright's headless Chromium installed.

```powershell
$env:NODE_PATH = "$env:TEMP/pg-uitest/node_modules"
node packaging/msix/listing/showcase/build.mjs
```

### Fallback set of five direct frames

Use the [five exported PNGs](../../packaging/msix/listing/) at 1440 × 794.
Each is a frame from the named recording in `media/` and exceeds the
[desktop minimum of 1366 × 768](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/screenshots-and-images).

| PNG | Source frame | Caption |
| --- | --- | --- |
| [01 Notes](../../packaging/msix/listing/01-notes.png) | hero.mp4 at 2.75 s | Keep your speaking notes above your slides. |
| [02 Picker](../../packaging/msix/listing/02-picker.png) | pick.mp4 at 2.08 s | Point to the window you want to pin. |
| [03 Opacity](../../packaging/msix/listing/03-opacity.png) | opacity.mp4 at 2.53 s | Fade your notes until the slide shows through. |
| [04 Click-through](../../packaging/msix/listing/04-click-through.png) | click-through.mp4 at 2.82 s | Advance slides through your notes. |
| [05 Unpin all](../../packaging/msix/listing/05-unpin-all.png) | unpin-all.mp4 at 0.42 s | Release both windows with Unpin all. |

## Age rating and privacy (internal)

- Complete the IARC questionnaire in Partner Center for a general productivity utility.
  PinGleam supplies no game, mature content, chat or public content feed. Review the
  external support link and answer for the submitted build. Record the assigned
  regional ratings after the questionnaire.
- Publish [the privacy page](../../site/privacy.html) and verify
  [https://pingleam.manveer.live/privacy](https://pingleam.manveer.live/privacy) before submission.

## Publisher checklist (internal, omit from listing)

- [PinGleam on Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) is live,
  verified HTTP 200 with PinGleam in the page on 2026-12-19. The site is
  [pingleam.manveer.live](https://pingleam.manveer.live/). Set the price to **Free**.
- The [reserved identity](../../packaging/msix/identity.json) belongs to Manveer Anand.
  Use [the MSIX build instructions](../../packaging/msix/README.md) and upload only
  the real identity `.msixupload`. Cargo `0.1.0` maps to MSIX `1.1.0.0`.
- Explain `runFullTrust` to reviewers. PinGleam uses Win32 to change the selected
  window's position and opacity, register shortcuts and show a DWM thumbnail.
  It runs as the signed-in user. Include instructions to pin Notepad, open the
  tray, try Off-record and Touch, unpin all and quit.
- Check startup consent and installed behavior, confirm the support destination
  and run the Windows App Certification Kit before submission.
- [Microsoft signs certified MSIX packages](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering).
  The separate GitHub and WinGet NSIS installer remains unsigned for Authenticode.
