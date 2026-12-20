# X and Bluesky

Copy each fenced block as one post. Attach `D:\PinGleamFootage\motion\short-motion-9x16.mp4` to the launch post. Suggested alt text: “Notes stay above slides, fade, and let clicks through. A paired view compares the screen with a Windows recording. Later shots show Peek and Unpin all.”

Tuesday after Show HN, with time to reply. Never ask people to vote on another launch. Use the launch post as the thread root, then replies 2–6 in order. The optional launch-context reply belongs after that thread, or under a standalone launch.

X uses the normal [280-character limit](https://help.x.com/en/using-x/how-to-post). Bluesky allows [300 graphemes](https://www.trackmedia.app/blog/bluesky-character-limit). All blocks below fit even if URLs are counted at full length. No paid long-post feature required.

## X launch / thread post 1

```text
I wanted to record in OBS and keep my script in a familiar notes app. I built PinGleam to pin that window above OBS or slides, with opacity and click-through.

Free, Windows 11, about 4 MB. Keep the editor you know.

https://pingleam.manveer.live
```

## X thread post 2

```text
Your outline stays in its editor, with its formatting and checklists. Press Ctrl+Alt+Shift+W and click the notes window. Fade it or use Ctrl+Alt+Shift+T for click-through. On one screen, clicking the next slide won't bury it.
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
MIT, Rust + Tauri 2. No account or telemetry. Off-record uses DwmRegisterThumbnail and SetWindowDisplayAffinity on a window PinGleam owns. No DLL injection.

Source: https://github.com/ManveerAnand/pingleam
Install: https://apps.microsoft.com/detail/9PF1BBPR810R
```

## X launch-context reply

```text
The Store package is signed by Microsoft. The alternate GitHub installer is unsigned and may trigger SmartScreen. Capture methods outside Windows' exclusion mechanism may still include the notes. The trailer's share test uses a local browser receiver.
```

## Bluesky launch / thread post 1

```text
I wanted to keep the notes app I knew when recording in OBS. So I built PinGleam to keep its window on top. Your script stays in Notepad, Obsidian or your usual editor.

Free, MIT, Windows 11. About a 4 MB installer. Here's the 30-second demo.

https://pingleam.manveer.live
```

## Bluesky thread

Use X replies 2–6 verbatim as Bluesky replies 2–6; each fits within 300 graphemes. Add the launch-context reply afterward so the unsigned-installer and capture-method caveats travel with the thread. No hashtags needed.
