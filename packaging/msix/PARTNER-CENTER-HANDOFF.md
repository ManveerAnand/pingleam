# Handoff: fill in the PinGleam submission in Microsoft Partner Center

> Historical submission-preparation guide. Certification passed and [PinGleam is live on Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R), verified HTTP 200 with PinGleam in the page on 2026-12-19. Do not repeat these draft steps for the current submission.

You are helping the owner, Manveer Anand, fill in the first Microsoft Store submission for **PinGleam** in Partner
Center. The owner is signed in to https://partner.microsoft.com/dashboard in their browser.

## Rules (read first)

- Fill in and **Save draft** only. **Do not click "Submit to the Store"**. The owner submits after a final check.
- Don't change account, payout, tax, publisher name or identity settings. Don't buy anything. Don't invite users.
- Don't upload the package until the owner confirms the final build (section 4). Everything else can be filled now.
- Use the exact text below and follow CLAUDE.md's wording rules. Off-record wording is always:
  "Windows leaves it out of screen shares and recordings. Cameras and phones still see it."
- If a field isn't listed here, leave Microsoft's default and tell the owner.
- File uploads need the owner to pick files in the dialog. Give them the exact path when a dialog opens.

## The app

| | |
|---|---|
| App name | PinGleam |
| Store ID | 9PF1BBPR810R |
| Package identity name | ManveerAnand.PinGleam |
| Publisher | CN=6EF0F2CA-E9AF-48F0-854B-DD0DDD1B73A8 (Manveer Anand) |
| Package family name | ManveerAnand.PinGleam_j5yg2k9v28awe |
| Version | 1.1.0.0 (app version 0.1.0) |

Open: Partner Center → **Apps and games** → **PinGleam** → **Start submission** (or open the existing draft).

## 1. Pricing and availability

- Markets: **all markets** (default)
- Visibility: **Public audience**, **Make this product discoverable in the Store**
- Schedule: **As soon as possible** after certification
- Base price: **Free**
- Free trial: **No free trial**
- Sale pricing: none
- Organizational licensing: leave defaults
- **Save draft**

## 2. Properties

- Category: **Productivity** (subcategory: none, or the closest to utilities if required)
- Privacy policy URL: `https://pingleam.manveer.live/privacy` (production site).
- Website: `https://pingleam.manveer.live`
- Support contact info: `https://github.com/ManveerAnand/pingleam/issues`
- Game settings: not a game, leave unset
- Product declarations:
  - "This app has been tested to meet accessibility guidelines": **check** (accessibility pass was done)
  - "Customers can install this app to alternate drives or removable storage": leave default (checked)
  - "Windows can include this app's data in automatic backups to OneDrive": leave default
  - "This app depends on non-Microsoft drivers or NT services": **unchecked**
  - "This app allows users to make purchases, but does not use the Microsoft Store commerce system": **unchecked**
  - Pen and ink input / Xbox / etc.: unchecked
- System requirements: **Minimum**: Keyboard and Mouse. Leave hardware recommendations empty. If there is an OS field:
  Windows 11, x64.
- **Save draft**

## 3. Age ratings (IARC questionnaire)

- Email for the certificate: the owner's account email (prefilled)
- Category: **Utility, Productivity, Communication, or Other** (not a game, not a social app)
- Answer **No** to every content question: violence, fear, sexuality, gambling, drugs, language, crude humor.
- Does the app let users interact or exchange content with each other? **No**
- Does the app share the user's location with other users? **No**
- Does the app allow purchases of digital goods? **No** (the Buy Me a Coffee link is an external, optional donation
  page; nothing is unlocked)
- Does the app contain unrestricted internet access (a browser or search engine)? **No** (it only checks GitHub for
  updates and opens one fixed donation link in the user's browser)
- Expected result: rated for everyone (e.g. IARC 3+ / ESRB Everyone). **Save**.

## 4. Packages (only after the owner confirms the final build)

Upload this file (owner picks it in the dialog):

```
D:\Dev 2.0\BABY EASY MEETING\packaging\msix\out\store\PinGleam_0.1.0_x64.msixupload
```

- Device families: **Windows 10/11 Desktop** only. Uncheck Xbox, HoloLens, Team, etc. if shown.
- If Partner Center flags the **runFullTrust** restricted capability, paste this justification:

> PinGleam is a desktop utility that keeps a window the user picks on top of other windows. It uses standard Win32
> APIs (SetWindowPos, SetLayeredWindowAttributes, extended window styles) to change the chosen window's z-order,
> opacity and click-through, registers global keyboard shortcuts the user can change, and shows a DWM thumbnail of
> the chosen window inside its own window, which it marks with SetWindowDisplayAffinity so Windows leaves it out of
> screen shares and recordings. It runs as the signed-in user, never reads other apps' content, memory or files,
> and does not inject code into other processes. These Win32 calls require a full-trust desktop process.

- **Save draft**

## 5. Store listings → English (United States)

**Product name:** PinGleam

**Description:**

```
Keep your script in the notes app you already use. With PinGleam, you can pin that window just below the camera, fade it until you can see the recording preview and press Record right through your notes.

Presenting slides? Pick your speaker cues with the mouse or keyboard. Turn on click-through to advance a slide without moving the notes. Turn it off to edit them. You can also float a reference over a drawing or keep a running order above your stream controls.

Off-record shows a live copy of your pinned window. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. Capture tools that bypass Windows can still show it, so test your setup before presenting. Choose Touch to edit the original window. It appears in shares again while you edit.

Need to see what is behind your notes for a second? Hold Ctrl+Alt+Shift+Space to Peek: every pin fades away and lets clicks through until you let go. Bookmark a pinned app and PinGleam remembers it, pinning it the same way the next time it opens. Every shortcut can be changed in Settings.

Manage pins from the system tray. When you finish, press Ctrl+Alt+Shift+Backspace to unpin everything. PinGleam is free and runs locally on Windows 11. No account or transcription needed.
```

**What's new in this version:** `First release.`

**Product features** (one per line):

```
Pin an open window using the picker or a keyboard shortcut
Adjust each window's opacity from 15% to 100%
Click through notes to advance slides or press Record
Use Off-record for a live copy. Windows leaves it out of screen shares and recordings.
Bring the original window back to edit with Touch
Hold a key to Peek behind every pin, then let go
Remember an app and pin it automatically when it opens
Change every shortcut key in Settings
Manage pins from the system tray and unpin everything with one shortcut
Choose whether to start PinGleam when you sign in
```

**Screenshots (Desktop), upload in this order with these captions.** Folder:
`D:\Dev 2.0\BABY EASY MEETING\packaging\msix\listing\showcase\`

| # | File | Caption |
|---|---|---|
| 1 | 01-hero.png | Keep speaker notes in your own app and pin them over your slides. |
| 2 | 02-picker.png | Press Ctrl+Alt+Shift+W, then click the highlighted window to pin it. |
| 3 | 03-opacity.png | Drag the opacity slider from 15% to 100% to balance your notes against the slide. |
| 4 | 04-click-through.png | Turn on click-through to advance a slide without moving your notes. |
| 5 | 05-recording.png | Off-record shows a live copy of your notes. Windows leaves it out of screen shares and recordings. |
| 6 | 06-meeting.png | Compare your screen with the meeting view. Windows leaves the Off-record copy out of screen shares. |
| 7 | 07-peek.png | Hold Ctrl+Alt+Shift+Space to fade every pin and click through. Release the keys to restore each pin's settings. |
| 8 | 08-remember.png | Bookmark a pinned app. Its main window pins automatically with the same settings the next time it opens. |
| 9 | 09-tray.png | Manage pinned windows from the tray flyout or the main board in light or dark mode. |
| 10 | 10-unpin.png | Press Ctrl+Alt+Shift+Backspace to unpin all windows. After a crash, reopen PinGleam to restore your windows. |

**Store logos** (same folder):
- 1:1 box art (2160 × 2160): `box-art.png`
- 2:3 poster art (1440 × 2160): `poster.png`
- 16:9 Super hero art (3840 × 2160), if offered: `hero-art.png`

**Trailers:** none for now.

**Supplemental fields:**
- Short title: `PinGleam`
- Sort title: leave empty
- Voice title: leave empty
- Short description (if shown): `Turn your notes into a floating teleprompter. Pin a window over your slides, adjust its opacity and click through to the controls underneath.`
- Search terms (7 max): `always on top`, `pin window`, `floating notes`, `transparent window`, `click through`, `teleprompter`, `window opacity`
- Copyright and trademark info: `Copyright (c) 2026 Manveer Anand. MIT licence.`
- Additional license terms: `https://github.com/ManveerAnand/pingleam/blob/main/LICENSE`
- Developed by: `Manveer Anand`
- Additional system requirements: `Windows 11, 64-bit.`

**Save draft**

## 6. Submission options

- Publishing hold options: **Publish this submission as soon as it passes certification**
- **Notes for certification** (paste):

> PinGleam is a free, open-source (MIT) tray app: https://github.com/ManveerAnand/pingleam
> How to test: 1) Open Notepad. 2) Open PinGleam from the Start menu; its icon appears in the system tray. 3) Click
> the tray icon, choose "Pick a window", then click Notepad: it stays on top. 4) Drag the opacity slider. 5) Turn on
> click-through (pointer icon) and click through Notepad to the window behind. 6) Turn on Off-record: PinGleam shows
> a live copy of Notepad in its own window, which Windows leaves out of screen captures. Press Touch (pencil) to
> edit the real window. 7) Hold Ctrl+Alt+Shift+Space to Peek. 8) Press Ctrl+Alt+Shift+Backspace to unpin all.
> 9) Right-click the tray icon and choose Quit; every window is restored. No account, sign-in or test credentials
> are needed. The Store build has no self-updater; updates come through the Store. "Start with Windows" uses the
> MSIX StartupTask and is off by default.

- **Save draft**. Stop here and tell the owner every section's status. Do not submit.

## Before the owner submits (owner + Claude)

- [ ] Final package built from the latest main and uploaded (section 4)
- [ ] `https://pingleam.manveer.live/privacy` loads (site go-live)
- [ ] Windows App Certification Kit run on the package
- [ ] Every section shows "Complete"
