# Microsoft Store · English (US)

## Title

PinGleam

## Short description

Keep your notes in sight and your recording controls in reach. With PinGleam, an open window becomes a floating teleprompter on Windows.

## Long description

Your script is ready in your notes app. Open your recording preview, pin the script just below the camera and adjust the opacity until you can see both. Turn on click-through and press Record through the notes.

PinGleam works with the window you already have open. Keep speaker cues above your slides, a running order over your stream controls or a browser tutorial beside the code you’re writing. For a closer comparison, float a PDF diagram over your canvas and fade it back.

To edit or scroll your notes, turn off click-through and use the original app. Manage your pinned windows from the system tray and unpin them when you finish.

PinGleam is free. Pinning runs locally on Windows without AI or transcription.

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
Keep an open window on top
Adjust opacity for each pinned window
Click through to the app underneath
Manage pins from the system tray
Unpin all windows at once
```

## Screenshot captions in upload order

1. Pin your speaking notes above the recording preview with PinGleam.
2. Adjust opacity to compare a PDF reference with your drawing.
3. Turn on click-through to advance slides through your notes.

## Publisher checklist (internal, omit from listing)

- Use **PinGleam** and the site [pingleam.manveer.live](https://pingleam.manveer.live/).
  Set the price to **Free**. The desktop publisher is **Manveer Anand**. Use the exact Store
  identity, publisher and display name assigned when reserving the app in Partner Center.
- Prepare a separate x64 MSIX for Store certification using `src-tauri/target/release/pingleam.exe`
  and the artwork in `src-tauri/icons/`. Map app version `0.1.0` to package version `0.1.0.0`.
  Before packaging, disable GitHub updates for this channel and use the packaged Windows startup
  task API for startup consent. Test both against an installed package. The MSIX is still pending.
- [Microsoft signs certified MSIX packages](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/msix/app-package-requirements).
  GitHub and WinGet distribute [PinGleam_0.1.0_x64-setup.exe](https://github.com/ManveerAnand/pingleam/releases/download/v0.1.0/PinGleam_0.1.0_x64-setup.exe)
  from `src-tauri/target/release/bundle/nsis/`. This installer has no Authenticode certificate
  and may trigger SmartScreen. The Store does not sign a submitted EXE. The separate Tauri
  signature authenticates updates for existing installs.
