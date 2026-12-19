# PinGleam for the Microsoft Store

[Get PinGleam from Microsoft Store](https://apps.microsoft.com/detail/9PF1BBPR810R). The listing is live as of 2026-12-19; these instructions build packages for future versions, not a new submission of 0.1.0.

Run from the repository root on Windows 11 x64 with Windows PowerShell 5.1,
the Windows 11 SDK (MakePri, MakeAppx and SignTool), MSVC, Rust 1.95 and Node 22.

## Local build

```powershell
npm.cmd ci --prefix packaging/msix --ignore-scripts
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/msix/build.ps1 -DryRun
```

This builds a real release with the disposable identity `PinGleam.LocalTest`.
`packaging/msix/out/test/` contains a test-only upload archive and a signed
`.test.msix`. SignTool uses a one-day code-signing certificate. The script prints
the public certificate path and thumbprint, removes the temporary PFX and leaves
certificate trust and app registration alone. Never submit these test files.

Use a disposable Windows test machine for installation. Stop if a demo is in
progress or PinGleam is running. On that machine, verify the locally generated
`.cer` against the printed thumbprint and the signer reported by
`Get-AuthenticodeSignature` on the test MSIX. For an elevated test session,
use [Microsoft's test certificate guidance](https://learn.microsoft.com/en-us/windows/msix/package/create-certificate-package-signing)
to trust only that certificate in Local Machine → Trusted People. Remove the
temporary trust entry after testing. Never add it to Trusted Root.

```powershell
if (Get-Process pingleam -ErrorAction SilentlyContinue) { throw 'PinGleam is running' }
if (Get-AppxPackage -Name PinGleam.LocalTest) { throw 'Test app already registered' }
Add-AppxPackage -Path .\packaging\msix\out\test\PinGleam_0.1.0_x64.test.msix
Get-AppxPackage -Name PinGleam.LocalTest | Select-Object PackageFullName, Status
# After the checks below, quit PinGleam before removing the test package.
Get-AppxPackage -Name PinGleam.LocalTest | Remove-AppxPackage
```

### Installed checks

- Launch from Start. Right-click the tray icon. **Start with Windows** begins
  unchecked. Enable it, check Startup Apps, sign out and in, then turn it off.
  A user or policy block in Windows takes precedence over the
  [StartupTask](https://learn.microsoft.com/en-us/uwp/api/windows.applicationmodel.startuptask).
  There should be no update command, Run-key registration or request for GitHub's latest.json.
- Pin a disposable Notepad window with the picker, change opacity and click-through,
  try keyboard shortcuts and unpin all. Verify the Off-record thumbnail, Touch,
  dragging and exclusion in a supported Windows capture with known test content.
- Check crash recovery using a disposable pin. Verify that a relaunch restores
  the original and clears the journal. Inspect `restore.json` and `settings.json`
  under `%LOCALAPPDATA%\Packages\<PackageFamilyName>\LocalState` before removal.
  The app asks [ApplicationData.LocalFolder](https://learn.microsoft.com/en-us/uwp/api/windows.storage.applicationdata.localfolder)
  for this location. Updates retain it. Removing the package deletes it. Quit
  cleanly in the old channel before switching. NSIS has its own journal in
  `%APPDATA%\dev.windowtools.pingleam` and keeps its existing legacy recovery.

## Partner Center build

The committed [identity.json](identity.json) holds the public values from
**Partner Center → PinGleam → Product management → Product identity**. The build
fills the manifest's name, publisher and publisher display name from this file.
Windows derives the package family name from the name and publisher.
The Store ID identifies the [listing](https://apps.microsoft.com/detail/9PF1BBPR810R).

```powershell
npm.cmd ci --prefix packaging/msix --ignore-scripts
powershell -NoProfile -ExecutionPolicy Bypass -File packaging/msix/build.ps1
```

Alternatively, run **Microsoft Store MSIX** manually in Actions. The workflow uploads a
build artifact only. Extract the Actions artifact and submit the inner
`PinGleam_<version>_x64.msixupload` on the [Packages page](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/upload-app-packages?pivots=store-installer-msix).
Local output is under `packaging/msix/out/store/`. Each submission needs a new
version. Map Cargo `major.minor.patch` to `(major+1).minor.patch.0` for all
releases, so `0.1.0` becomes `1.1.0.0`. The [Store version rules](https://learn.microsoft.com/en-us/windows/apps/publish/publish-your-app/package-version-numbering)
require a positive first field and reserve the fourth.

### Package contents

Cargo builds the x64 release with `store` and the embedded Tauri UI. The
NSIS workflow and its signing keys are independent. The [manual desktop layout](https://learn.microsoft.com/en-us/windows/msix/desktop/desktop-to-uwp-manual-conversion)
uses a full-trust desktop entry point at normal user privilege, a disabled
startup task and Windows 11 build 22000 as its minimum. MakePri indexes the
[scaled and target-size icons](https://learn.microsoft.com/en-us/windows/apps/design/iconography/app-icon-construction)
rendered from `brand/final/`. [MakeAppx](https://learn.microsoft.com/en-us/windows/uwp/packaging/create-app-package-with-makeappx-tool)
packs the executable, manifest, resources and artwork. The [upload archive](https://learn.microsoft.com/en-us/windows/uwp/packaging/packaging-uwp-apps#create-your-app-package-upload-file-manually)
contains one unsigned MSIX at its root. Optional crash symbols are omitted.
Microsoft signs the package after certification.
