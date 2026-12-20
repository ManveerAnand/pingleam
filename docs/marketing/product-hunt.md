# Product Hunt

Owner notes: proposed Sunday at 12:01 AM Pacific, after early feedback. Confirm the scheduler's current timezone and date. The [product-page guide](https://help.producthunt.com/en/articles/17834537-4-build-your-product-page) specifies name ≤40, tagline ≤60, description ≤500. Upload a 240×240 logo and prepare five 1270×760 gallery images from the real footage. Captions below are copy, not finished image assets. Check available topic labels in the form. No vote requests.

## Name

PinGleam

## Tagline

Keep your notes on top while recording or presenting

## Description

PinGleam is a free, MIT Windows 11 tray app. Pin a notes window above slides, fade it, and click through to the app underneath. Hold a shortcut to Peek behind all pins, or Remember an app for next time. Off-record: Windows leaves it out of screen shares and recordings. Cameras and phones still see it. About 4 MB, no account or telemetry. v0.1.0 has an Off-record minimize issue and a rare self-close under investigation.

## Links

Primary: https://pingleam.manveer.live

Store: https://apps.microsoft.com/detail/9PF1BBPR810R

Source: https://github.com/ManveerAnand/pingleam

Video: [YOUTUBE_TRAILER_URL: public 60-second trailer after owner upload]

## Five gallery captions

1. Keep your own notes above the slides. No script import needed.
2. Press Ctrl+Alt+Shift+W and click the window you want to pin.
3. Lower the opacity. Turn on click-through to advance the slide underneath.
4. Off-record: Windows leaves it out of screen shares and recordings. Cameras and phones still see it.
5. Hold Ctrl+Alt+Shift+Space to Peek. Bookmark an app to re-pin it next time.

Image sources, in order: `D:\PinGleamFootage\edit\stills\A2.png`, `media/picker.png`, `D:\PinGleamFootage\edit\stills\B2.png`, `D:\PinGleamFootage\edit\stills\C1-split.png`, `D:\PinGleamFootage\edit\stills\D1.png`. Keep the Off-record limits legible on slide 4; pair slide 5 with the tray controls if cropping D1 loses them.

## Maker's first comment

I built PinGleam for notes on top while recording or presenting. It works with a window you already have open, such as Notepad or a PDF reader.

[YOUR STORY: what made you build this, 1–2 sentences]

Press Ctrl+Alt+Shift+W, click your notes, and use the opacity slider. Click-through lets you press Record or advance slides through the notes. You can change the shortcuts, and the bookmark remembers an app's settings when you reopen it.

Off-record displays a live copy in PinGleam's own window. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. It's OS capture exclusion, so try it with your recorder or a viewer before presenting. Touch brings the real notes back for editing, including in captures.

It's free and MIT licensed, built with Rust + Tauri 2. About a 4 MB installer, no account or telemetry. The Store package is signed by Microsoft; the GitHub installer is unsigned and may trigger SmartScreen.

This is v0.1.0. Minimizing with Off-record on doesn't work yet in the published build. I'm also investigating a rare self-close. If it happens, reopen PinGleam so it can retry restoring your windows. Windows 11 x64 only.

I'd find reports from presenters using mixed-DPI monitors useful, especially anything awkward about editing notes and returning to Off-record. The code and issue tracker are linked above.

## Topics

Productivity, Open Source, Windows. Use the closest available labels; don't add unrelated topics for reach.
