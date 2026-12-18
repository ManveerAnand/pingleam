# Microsoft Store · English (US)

## Title

PinGleam

## Short description

Turn your notes into a floating teleprompter. Pin a window over your slides, adjust its opacity and click through to the controls underneath.

## Long description

Keep your script in the notes app you already use. With PinGleam, you can pin that window just below the camera, fade it until you can see the recording preview and press Record right through your notes.

Presenting slides? Pick your speaker cues with the mouse or keyboard. Turn on click-through to advance a slide without moving the notes. Turn it off to edit them. You can also float a reference over a drawing or keep a running order above your stream controls.

Off-record shows a live copy of your pinned window. Windows leaves this out of screen shares and recordings. Cameras and phones still see it. Capture tools that bypass Windows can still show it, so test your setup before presenting. Choose Touch to edit the original window. It appears in shares again while you edit.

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
Use Off-record for a live copy excluded from supported Windows captures
Bring the original window back to edit with Touch
Manage pins from the system tray and unpin everything with one shortcut
Choose whether to start PinGleam when you sign in
```

## Desktop screenshots in upload order

Export a single 1440 × 794 PNG from each recording at the indicated point. Review the
frames before uploading. The existing cropped PNGs in `media/` are smaller than the
[desktop minimum of 1366 × 768](https://learn.microsoft.com/windows/apps/publish/publish-your-app/msix/screenshots-and-images).

| Recording and moment | Caption |
| --- | --- |
| [Hero](../../media/hero.mp4) after the pin appears | Keep your speaking notes above your slides. |
| [Picker](../../media/pick.mp4) while the outline is visible | Point to the window you want to pin. |
| [Opacity](../../media/opacity.mp4) during the slider adjustment | Fade your notes until the slide shows through. |
| [Click-through](../../media/click-through.mp4) after the first slide change | Advance slides through your notes. |
| [Unpin all](../../media/unpin-all.mp4) with both rows visible | Release both windows with Unpin all. |

## Age rating and privacy (internal)

- Complete the IARC questionnaire in Partner Center for a general productivity utility.
  PinGleam supplies no game, mature content, chat or public content feed. Review the
  external support link and answer for the submitted build. Record the assigned
  regional ratings after the questionnaire.
- Planned privacy policy URL is [https://pingleam.manveer.live/privacy](https://pingleam.manveer.live/privacy).
  Publish and verify it before submission. Cover local window metadata, settings,
  restoration data, live DWM previews, capture limits and the optional external
  support link. The Store build does not poll GitHub for updates.

## Publisher checklist (internal, omit from listing)

- Use **PinGleam** and the site [pingleam.manveer.live](https://pingleam.manveer.live/).
  Set the price to **Free**. The desktop publisher is **Manveer Anand**. Use the exact Store
  identity, publisher and display name assigned when reserving the app in Partner Center.
- In Partner Center open the reserved app → Product management → Product identity.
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
