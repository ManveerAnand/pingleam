# Show HN

Posting notes, not part of the comment: submit the runnable project, then add the first comment immediately. Use Tuesday, 8:30–10:00 AM ET, and reserve 4–6 hours for replies. Link the repo rather than the technical article. No vote requests. See the [Show HN guidelines](https://news.ycombinator.com/showhn.html).

## Title

Show HN: PinGleam, a Windows 11 app for keeping notes on top

## URL

https://github.com/ManveerAnand/pingleam

## Maker's first comment

I built PinGleam because I wanted to use a familiar notes app as a teleprompter. OBS or a camera app can handle the recording; the script can stay in Notepad, Obsidian, or whatever editor you already know. Moving it into another editor just to read it on camera felt unnecessary.

PinGleam keeps that window above your slides or recording app, with opacity and click-through. It's free, MIT licensed, written in Rust with Tauri 2, and the installer is about 4 MB.

Press Ctrl+Alt+Shift+W and click a window to pin it. Fade it with the slider, then turn on click-through to advance slides underneath it. Hold Ctrl+Alt+Shift+Space to Peek behind every pin. Those are the defaults; you can edit them. Remember saves an app's pin settings and re-pins it when it opens.

Off-record took more Win32 code. SetWindowDisplayAffinity requires a window owned by the calling process, so applying WDA_EXCLUDEFROMCAPTURE directly to another app isn't an option. PinGleam saves the source's placement, parks it beyond the virtual desktop, and uses DwmRegisterThumbnail to display it in a native window PinGleam owns. That host gets the capture-exclusion flag before its first frame is shown. No DLL injection.

Windows leaves it out of screen shares and recordings. Cameras and phones still see it. Capture paths outside that Windows mechanism can still include it too. The mirror is a picture: Touch brings the real window back for editing, including in captures. Turn Off-record on again afterward. Test your actual capture setup first; the trailer shows Windows capture and a local browser share receiver, not a verified remote call.

Ordinary pinning uses HWND_TOPMOST, WS_EX_LAYERED and WS_EX_TRANSPARENT. Before changing a window, the Rust core journals its original state to restore.json. Off-record adds placement data before moving the source. Recovery checks the window's PID and class before trying to restore it on the next launch. A failed restore keeps its journal entry for another attempt.

This is v0.1.0. Windows 11 x64 only. Minimizing while Off-record is on doesn't work yet in the published build. I'm investigating a rare self-close; the cause isn't established. Reopening the app retries recovery for surviving windows. Administrator windows and exclusive full-screen apps are outside the supported workflow.

Microsoft Store: https://apps.microsoft.com/detail/9PF1BBPR810R

The GitHub installer is unsigned and may trigger SmartScreen. The Store package is signed by Microsoft. No account or telemetry; the GitHub build checks for updates at startup and about every 12 hours when enabled. Store builds use Store updates.

The 1-minute trailer is at https://pingleam.manveer.live. I'd appreciate Rust/Win32 review of mirror.rs, especially placement recovery and mixed-DPI resizing, or a bug report with the app and capture method that misbehaved.
