# What the meeting receives

This local participant view displays the whole-monitor video track from
`navigator.mediaDevices.getDisplayMedia()`. It saves that same track with
MediaRecorder. No audio, overlays, crops or other edits are added to the WebM.

## Run on Windows

Use Node 22 and installed Google Chrome. From the repo root, install once and
run the headless test with a synthetic stream.

```powershell
Push-Location demo/meeting
npm ci --ignore-scripts
npm test
Pop-Location
```

**The next command records the entire monitor without prompting.** Run only
during an approved capture session. Use one active monitor and cover the whole
desktop with the demo, including during focus changes. A fullscreen presentation
can drop behind another window when Chrome takes focus. Keep notifications and
personal data off screen. Check the footage before publishing.

```powershell
node demo/meeting/run.mjs 12
```

- Pass 1–90 seconds. Playwright launches a separate Chrome with a disposable
  profile, starts sharing while focused, then minimizes the receiver and waits
  for the animation to settle. Leave the receiver minimized.
- Start demo actions when stdout prints `RECORDING` and JSON with `startedAt`
  (Unix milliseconds at recorder start), width, height, displaySurface and
  frameRate. This is a clock reference. Use a visible slide change for precise
  alignment with the other recording.
- Wait for `SAVED` and exit code 0. A single-use loopback endpoint accepts
  the WebM and replaces `demo/meeting/out/meeting.webm` on success. On failure,
  an older take may still be there. The output directory is ignored by Git.
- For a manual preview, open `receiver.html` directly in Chrome, click
  **Share and record**, select the whole screen, minimize, then restore,
  stop and download. A visible receiver on the shared screen creates feedback.

## What this proves

The track represents the local browser input to a whole-screen presentation
such as Google Meet. Chrome can use
[Windows.Graphics.Capture for monitor sharing](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/content/browser/media/capture/desktop_capture_device.cc)
on supported Windows configurations. Chrome chooses the backend. The track
settings cannot confirm which implementation ran. A 30 fps request allows
variable output as the screen changes or the encoder falls behind.

The [screen selection switch](https://chromium.googlesource.com/chromium/src/+/refs/heads/main/chrome/common/chrome_switches.h)
`--auto-select-screen-capture-source` avoids localized screen names and can
select any screen. The runner rejects extended displays when Chrome reports
them and checks for a monitor track. It uses
[`--use-fake-ui-for-media-stream`](https://chromium.googlesource.com/chromium/src/+/lkgr/content/browser/renderer_host/media/media_stream_manager.cc)
to automate consent in this isolated browser. The capture run supplies no
fake device. Only the headless test substitutes a canvas for the screen.

For the Off-record comparison, check that notes appear before enabling the
switch and that the changing slides remain visible behind them afterward.
Touch makes the real source visible while editing. Windows leaves the
Off-record mirror out of supported screen shares and recordings. Cameras and
phones still see it.

No Meet call, network transmission or remote decoding happens here. The owner
still needs to check a real Meet whole-screen share with a remote viewer.
