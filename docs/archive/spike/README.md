# Phase 0 Win32 probe

Use a disposable test window on an unlocked Windows desktop. Keep it restored, with its center
on screen. Use a long synthetic file at the top of the document. The probe temporarily changes
the target's z-order, opacity and click-through, asks for capture exclusion and posts wheel
messages. It does not open or close the source. Close your test window when finished.

From this folder in PowerShell, run `cargo run --locked` to list visible candidate HWNDs,
PIDs and classes. Confirm both identifiers, for example with
`Get-Process Notepad | Select-Object Id,MainWindowHandle`. Calculator uses the PID of its
ApplicationFrameWindow. Run `cargo run --locked -- <decimal-HWND> <PID>` with those numbers.
Keep the upper left of the primary display clear and allow the probe to finish.

A drop guard restores the original extended style, layered attributes and topmost band on
ordinary errors or unwind, checking PID and class. The test tries to restore the original
z-order neighbor as well. Forced termination bypasses cleanup. Opposite wheel messages do
not guarantee the exact scroll position in arbitrary documents. Use fixtures only.

The two popups are native Win32 STATIC windows. The foreground host displays the DWM
thumbnail above a white backdrop. Desktop BitBlt reads only the 540 × 360 test rectangle.
No images are written to disk. See [Spike results](../../../HANDOFF.md#spike-results) for how
to read the percentages. The process exits on API errors in the pin or restore steps.
Check the printed measurements for unexpected values even when it exits successfully.

## Manual share check

Use a test desktop without private material and a second device viewing the whole-screen
share. Keep the original test window away from the mirror area. Set
`$env:PINNER_SHARE_CHECK = '1'` before running the same probe to hold each frame for eight
seconds. For both opaque and layered hosts, compare the local view with what the other
device receives over the off → on → off sequence. Record the client, OS, share type,
whether the local thumbnail stayed visible, and whether the receiver saw the thumbnail,
the white backdrop, or something else. The source itself remains visible in the share.
Run `Remove-Item Env:PINNER_SHARE_CHECK` to return to short holds.
