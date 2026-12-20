# Reddit drafts

Copy only the title and body for the chosen community. These are separate posts, not cross-posts. Disclose authorship, participate beyond your own links, and leave several hours between submissions. Treat the research's roughly 90/10 participation guideline as a conservative practice, not a universal Reddit rule.

Rules baseline: [launch research](../research/launch.md), checked 2026-12-19. On 2026-12-20, automated reads of all five rule pages returned empty rule tables. Exact live flairs and account eligibility remain unverified. Read the sidebar and post composer before submitting; use a designated promotion thread if required. Do not manufacture participation to meet a ratio.

## r/windowsapps

Day: Wednesday, US morning, staggered from r/software. Suggested flair: app showcase or developer/self-promotion if available; select the actual live label. Media: upload the 30-second vertical short natively, or use `media/opacity-click-through.gif`. Put links after the explanation.

### Title

I made PinGleam so your usual notes app can stay above OBS or slides

### Body

I built PinGleam so a familiar notes app can double as a teleprompter. OBS can do the recording; the script can stay in Notepad or Obsidian. PinGleam keeps that window above the recording app or slides.

Press Ctrl+Alt+Shift+W and click your notes. No script import. It's free, MIT licensed, and the installer is about 4 MB.

You can lower the opacity and switch on click-through, so clicking over your notes advances the slide underneath. Hold Ctrl+Alt+Shift+Space to Peek behind all pins. Release it and your settings come back. The bookmark remembers an app's settings for next time.

On a one-screen laptop, that means your cues can stay in view when you click the deck. During a stream, the same pinning can keep a separate chat window in view beside your notes.

Off-record uses a live copy of the notes. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. It depends on Windows capture exclusion, so check your recorder or share first. Touch brings the original window back to edit, and it appears in captures while you do that.

A couple of v0.1.0 issues: minimizing with Off-record on doesn't work yet, and I'm investigating a rare case where the app closes itself. Reopen PinGleam to retry restoring the pinned windows. Windows 11 x64 only.

[Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) · [1-minute demo](https://pingleam.manveer.live) · [Source](https://github.com/ManveerAnand/pingleam)

The Store package is signed by Microsoft. The GitHub installer is unsigned, so SmartScreen may warn. There's no account or telemetry.

## r/rust

Day: Tuesday after Show HN, while available to answer. Maximum one self-promotional post in a week, per research; count the maker account's other submissions too. Suggested flair: project/showcase, only if present in the live composer. Text post with repo and source links; use the article link once published, not a landing-page-only submission.

### Title

PinGleam: using Rust and DWM thumbnails for a Windows notes overlay

### Body

I built PinGleam to keep a notes window above OBS or slides, so I could use an editor I already knew as a teleprompter. It's an MIT Windows 11 tray app in Rust + Tauri 2, with an installer of about 4 MB.

Off-record uses a native Win32 host, separate from the WebView2 controls. SetWindowDisplayAffinity needs a window owned by the caller. I create a host, set WDA_EXCLUDEFROMCAPTURE on it, check the affinity, and register a DwmRegisterThumbnail relationship to the source. The source stays restored outside the virtual desktop so DWM can keep drawing it.

In src-tauri/src/mirror.rs, begin_mirror persists placement before any move. If starting the mirror fails, stop_mirror attempts to restore the source. src-tauri/src/store.rs writes a temporary journal, syncs it, then renames it. The core uses Windows and Journal traits so failure paths can be tested without moving real windows.

The host's thumbnail opacity is separate from the source's layered-window alpha. Resizing also has to account for the host and parked source being at different DPIs. Most of the implementation is bookkeeping around those two facts.

Windows leaves it out of screen shares and recordings. Cameras and phones still see it. That depends on the capture method honoring Windows exclusion. Touch restores the original for editing, including in captures. No DLL injection.

The published v0.1.0 still has an Off-record minimize issue. There's also a rare self-close under investigation, with no established cause. Later source changes aren't evidence that the released binary is fixed.

Repo: https://github.com/ManveerAnand/pingleam

Write-up: [ARTICLE_URL: published How Off-record works post]

I'd welcome review of the rollback paths in mirror.rs and the identity checks in win.rs. For trying it, the [Store package](https://apps.microsoft.com/detail/9PF1BBPR810R) is signed by Microsoft; the GitHub installer is unsigned and can trigger SmartScreen. Windows 11 x64, no account or telemetry.

## r/tauri

Day: Tuesday, several hours after r/rust, or Monday's ecosystem warm-up if the maker can cover replies. Suggested flair: showcase if available; confirm the live label. Attach `media/app-dark.png` and `media/opacity-click-through.gif`. Keep architecture in the body.

### Title

PinGleam, a Tauri 2 tray app with a native DWM overlay

### Body

I wanted my recording app and notes app to keep doing their own jobs. The script could stay in Notepad or Obsidian; I needed a way to keep its window above OBS or slides. I made PinGleam with Tauri 2 for that.

It's a Windows 11 tray app with an installer of about 4 MB. WebView2 provides the controls, Rust handles the Win32 calls, and the source is MIT licensed.

Press Ctrl+Alt+Shift+W, pick Notepad, then use the card to fade it or let clicks pass through to your slides. The board and tray flyout have glass light and dark themes. Shortcuts are editable.

For anyone doing native integration: the Off-record surface is a separate Win32 window, not a webview containing screenshots. Rust registers a DWM thumbnail of the source inside that host and applies WDA_EXCLUDEFROMCAPTURE to the host. The web UI calls into the Rust core through Tauri commands. No DLL injection.

Windows leaves it out of screen shares and recordings. Cameras and phones still see it. Capture exclusion depends on the recorder or share path. Editing uses Touch, which brings the original back into captures.

v0.1.0 has rough edges. Off-record minimize doesn't work yet in the published build; a rare self-close is being investigated. Reopening retries recovery of saved window state. I'd like feedback on the tray controls and the handoff between the web UI and native mirror.

[Source](https://github.com/ManveerAnand/pingleam) · [Trailer](https://pingleam.manveer.live) · [Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R)

Windows 11 x64, no account or telemetry. The Store package is signed by Microsoft. The alternate GitHub installer is unsigned and may show SmartScreen.

## r/software, Self-Promotion Wednesday

Day: Wednesday only. Flair: the community's current Self-Promotion Wednesday/Self-Promo label; verify it. If the current rule requires a weekly megathread, paste the body as a comment there and omit the title. Do not move this to another day. Media: `media/opacity-click-through.gif` if allowed.

### Title

[Self-Promo] PinGleam: free window pinning for notes while recording or presenting

### Body

I built PinGleam because I wanted to keep using a familiar notes app while recording. If a script is already in Notepad or Obsidian, I'd rather keep it there than copy it into another editor just to read it above OBS.

PinGleam pins that existing window. It's a free Windows 11 tray app with an MIT license and an installer of about 4 MB. There's no subscription.

It's in the same general category as DeskPins, WindowTop and PowerToys Always On Top: keep an existing window above other apps. PinGleam adds an opacity slider, click-through, and Remember to re-pin an app when it opens. Hold Ctrl+Alt+Shift+Space to temporarily fade all pins and click behind them.

You keep your existing outline or demo checklist, including its formatting. PinGleam doesn't import or convert it. There's no account or telemetry. If you need to edit notes or follow a link, turn off click-through first; Off-record editing uses Touch as described below.

Off-record shows a live copy. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. This relies on Windows capture exclusion; test your actual setup. Touch returns the original window for editing, so captures can see it while you type.

Windows 11 x64 only. In the published v0.1.0, Off-record minimize doesn't work yet. I'm also investigating a rare self-close. Starting the app again retries window restoration. I wouldn't make a first run five minutes before a presentation.

[Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R) · [Demo](https://pingleam.manveer.live) · [GitHub](https://github.com/ManveerAnand/pingleam)

Use the Store for the Microsoft-signed package. The GitHub installer is unsigned and may trigger SmartScreen. The comparisons above are about window pinning, not a claim to replace the other tools' whole feature sets.

## r/Windows11, modmail only

Day: send during preparation, several days before the proposed Wednesday post. Destination: the community's Message the mods link. No post or flair until moderators approve; ask them to specify the flair. Attach no unsolicited files. This is a permission request, not public launch copy.

### Subject

Permission to share PinGleam, a free Windows 11 notes-on-top app

### Body

Hi mods,

I'm the developer of PinGleam, a free, MIT-licensed Windows 11 tray app. I built it so a script can stay in a familiar notes app while recording or presenting, rather than moving into another teleprompter editor. I'd like permission to share a short native video of picking a notes window, keeping it above slides, and clicking through to the presentation underneath.

It also has Off-record, a Windows capture-exclusion setting applied to a live copy. Windows leaves it out of screen shares and recordings. Cameras and phones still see it. I'd include those limits and explain that editing brings the original back into captures.

Store: https://apps.microsoft.com/detail/9PF1BBPR810R

Source: https://github.com/ManveerAnand/pingleam

Demo: https://pingleam.manveer.live

I'd disclose that I made it and include the v0.1.0 issues: Off-record minimize doesn't work yet, and a rare self-close is under investigation. The Store package is signed by Microsoft; the alternate GitHub installer is unsigned and can trigger SmartScreen.

Would this be allowed, and is there a particular flair or thread I should use?
