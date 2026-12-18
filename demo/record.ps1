[CmdletBinding()]
param([switch]$Test, [switch]$EncodeOnly)
$ErrorActionPreference = 'Stop'
$oldTarget = $env:CARGO_TARGET_DIR
Push-Location "$PSScriptRoot\.."
try {
    if ($Test) {
        python -B demo/test_demo.py
    } elseif ($EncodeOnly) {
        python -B demo/encode.py
    } else {
        $env:CARGO_TARGET_DIR = 'D:/cargo-target/pingleam-demo'
        npx.cmd @tauri-apps/cli@2.12.6 build --no-bundle -- --locked
        if ($LASTEXITCODE) { throw 'Release build failed' }
        if (!(Test-Path demo/meeting/node_modules/playwright-core)) {
            npm.cmd ci --prefix demo/meeting --ignore-scripts
            if ($LASTEXITCODE) { throw 'Receiver dependency installation failed' }
        }
        python -B -u demo/record.py --capture
    }
    if ($LASTEXITCODE) { throw 'Demo command failed' }
} finally {
    $env:CARGO_TARGET_DIR = $oldTarget
    Pop-Location
}
