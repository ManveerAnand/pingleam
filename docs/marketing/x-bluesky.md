# X and Bluesky

Copy each fenced block as one post. Attach `D:\PinGleamFootage\motion\short-motion-9x16.mp4` to the launch post. Suggested alt text: “Notes stay above slides, fade, and let clicks through. A paired view compares the screen with a Windows recording. Later shots show Peek and Unpin all.”

Tuesday after Show HN, with time to reply. Never ask people to vote on another launch. Use the launch post as the thread root, then replies 2–6 in order. The optional launch-context reply belongs after that thread, or under a standalone launch.

X uses the normal [280-character limit](https://help.x.com/en/using-x/how-to-post). Bluesky allows [300 graphemes](https://www.trackmedia.app/blog/bluesky-character-limit). All blocks below fit even if URLs are counted at full length. No paid long-post feature required.

## X launch / thread post 1

```text
I built PinGleam, a free Windows 11 tray app for notes on top while recording or presenting.

Pin your notes, fade them, click through to the slides underneath. About 4 MB, MIT, no account or telemetry.

https://pingleam.manveer.live
```

## X thread post 2

```text
Press Ctrl+Alt+Shift+W, then click your notes window. Use the slider to fade it and Ctrl+Alt+Shift+T for click-through. Your next click can advance the slide underneath. You can edit the shortcuts.
```

## X thread post 3

```text
Off-record shows a live copy of your notes. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. This depends on Windows capture exclusion. Test your setup first; Touch brings the original into captures for editing.
```

## X thread post 4

```text
Hold Ctrl+Alt+Shift+Space to Peek behind every pin. Let go to restore their settings. Bookmark an app and Remember re-pins it when it opens. Ctrl+Alt+Shift+Backspace unpins everything.
```

## X thread post 5

```text
v0.1.0 has rough edges: Off-record minimize doesn't work yet in the published build, and I'm investigating a rare self-close. Reopen PinGleam to retry restoring your windows. Windows 11 x64 only.
```

## X thread post 6

```text
Rust + Tauri 2. Off-record uses DwmRegisterThumbnail and SetWindowDisplayAffinity on a window PinGleam owns. No DLL injection.

Source: https://github.com/ManveerAnand/pingleam
Install: https://apps.microsoft.com/detail/9PF1BBPR810R
```

## X launch-context reply

```text
The Store package is signed by Microsoft. The alternate GitHub installer is unsigned and may trigger SmartScreen. Capture methods outside Windows' exclusion mechanism may still include the notes. The trailer's share test uses a local browser receiver.
```

## Bluesky launch / thread post 1

```text
I made PinGleam for notes on top while recording or presenting on Windows 11. Pick a window, fade it, click through to the slides underneath.

Free, MIT, about a 4 MB installer. No account or telemetry. Here's the 30-second demo.

https://pingleam.manveer.live
```

## Bluesky thread

Use X replies 2–6 verbatim as Bluesky replies 2–6; each fits within 300 graphemes. Add the launch-context reply afterward so the unsigned-installer and capture-method caveats travel with the thread. No hashtags needed.
