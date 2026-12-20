# Product Hunt

Owner notes: proposed Sunday at 12:01 AM Pacific, after early feedback. Confirm the scheduler's current timezone and date. The [product-page guide](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page) specifies name ≤40, tagline ≤60, description ≤500. Upload a 240×240 logo and prepare five 1270×760 gallery images from the real footage. Captions below are copy, not finished image assets. Check available topic labels in the form. No vote requests.

## Name

PinGleam

## Tagline

Use your own notes app as a teleprompter on Windows 11

## Description

Keep your script in Notepad, Obsidian or your usual notes app. PinGleam pins its window above OBS or slides, with opacity and click-through. Free, MIT, Windows 11, about 4 MB. No account or telemetry. Off-record: Windows leaves it out of screen shares and recordings. Cameras and phones still see it. v0.1.0 has an Off-record minimize issue and a rare self-close under investigation.

## Links

Primary: https://pingleam.manveer.live

Store: https://apps.microsoft.com/detail/9PF1BBPR810R

Source: https://github.com/ManveerAnand/pingleam

Video: [YOUTUBE_TRAILER_URL: public 60-second trailer after owner upload]

## Five gallery captions

1. Your usual notes app, above your slides. Keep the editor you already know.
2. Press Ctrl+Alt+Shift+W and click the window you want to pin.
3. Lower the opacity. Turn on click-through to advance the slide underneath.
4. Off-record: Windows leaves it out of screen shares and recordings. Cameras and phones still see it.
5. Hold Ctrl+Alt+Shift+Space to Peek. Bookmark an app to re-pin it next time.

Image sources, in order: `D:\PinGleamFootage\edit\stills\A2.png`, `media/picker.png`, `D:\PinGleamFootage\edit\stills\B2.png`, `D:\PinGleamFootage\edit\stills\C1-split.png`, `D:\PinGleamFootage\edit\stills\D1.png`. Keep the Off-record limits legible on slide 4; pair slide 5 with the tray controls if cropping D1 loses them.

## Maker's first comment

I wanted to record with OBS or a camera app and read from the notes app I already knew. A separate teleprompter meant another place to put the script. I built PinGleam to keep that existing window on top.

Use Notepad for a plain script, or keep a formatted outline and demo checklist in your usual editor. You don't need to import either into PinGleam. It works with the window.

Press Ctrl+Alt+Shift+W, click your notes, and use the opacity slider. Click-through lets you press Record or advance slides through the notes. You can change the shortcuts, and the bookmark remembers an app's settings when you reopen it.

Off-record displays a live copy in PinGleam's own window. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. It's OS capture exclusion, so try it with your recorder or a viewer before presenting. Touch brings the real notes back for editing, including in captures.

It's free and MIT licensed, built with Rust + Tauri 2. About a 4 MB installer, no account or telemetry. The Store package is signed by Microsoft; the GitHub installer is unsigned and may trigger SmartScreen.

This is v0.1.0. Minimizing with Off-record on doesn't work yet in the published build. I'm also investigating a rare self-close. If it happens, reopen PinGleam so it can retry restoring your windows. Windows 11 x64 only.

I'd find reports from presenters using mixed-DPI monitors useful, especially anything awkward about editing notes and returning to Off-record. The code and issue tracker are linked above.

## Topics

Productivity, Open Source, Windows. Use the closest available labels; don't add unrelated topics for reach.
