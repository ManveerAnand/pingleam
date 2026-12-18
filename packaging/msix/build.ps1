using namespace System.IO
using namespace System.IO.Compression
using namespace System.Security.Cryptography
using namespace System.Security.Cryptography.X509Certificates

[CmdletBinding()]
param([switch] $DryRun)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName System.IO.Compression.FileSystem

if ($DryRun) {
    # A test build can never sideload over the Store identity.
    $IdentityName = 'PinGleam.LocalTest'
    $Publisher = 'CN=PinGleam Local Test'
    $PublisherDisplayName = 'PinGleam Local Test'
} else {
    $identity = [File]::ReadAllText("$PSScriptRoot\identity.json") | ConvertFrom-Json
    $IdentityName = $identity.IdentityName
    $Publisher = $identity.Publisher
    $PublisherDisplayName = $identity.PublisherDisplayName
    if (!$IdentityName -or !$PublisherDisplayName -or $Publisher -notmatch '^CN=.+' -or
        $IdentityName -eq 'PinGleam.LocalTest' -or !$identity.PackageFamilyName.StartsWith("${IdentityName}_")) {
        throw 'Invalid Partner Center identity in identity.json.'
    }
}

$sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } -Descending |
    Select-Object -First 1 -ExpandProperty DirectoryName
if (!$sdk) { throw 'Install the Windows 11 SDK, including MakePri, MakeAppx and SignTool.' }

function Invoke-SdkTool([string] $tool) {
    $log = & "$sdk\$tool.exe" @args 2>&1
    if ($LASTEXITCODE) { throw "$tool failed: $(($log -join [Environment]::NewLine).Replace([string][char]0, ''))" }
}

function Sign-TestPackage([string] $package) {
    # Generate the key in memory. No installation or certificate store changes.
    $temp = [Directory]::CreateDirectory((Join-Path $env:TEMP "PinGleam-$([guid]::NewGuid())")).FullName
    $pfx = Join-Path $temp 'test.pfx'
    $cer = Join-Path $temp 'test.cer'
    $key = [RSACng]::new(2048)
    try {
        $req = [CertificateRequest]::new($Publisher, $key, [HashAlgorithmName]::SHA256, [RSASignaturePadding]::Pkcs1)
        $eku = [OidCollection]::new()
        [void]$eku.Add([Oid]::new('1.3.6.1.5.5.7.3.3'))
        $req.CertificateExtensions.Add([X509EnhancedKeyUsageExtension]::new($eku, $true))
        $req.CertificateExtensions.Add([X509BasicConstraintsExtension]::new($false, $false, 0, $true))
        $req.CertificateExtensions.Add([X509KeyUsageExtension]::new([X509KeyUsageFlags]::DigitalSignature, $true))
        $now = [DateTimeOffset]::UtcNow
        $cert = $req.CreateSelfSigned($now.AddMinutes(-5), $now.AddDays(1))
        $password = [guid]::NewGuid().ToString('N')
        [File]::WriteAllBytes($pfx, $cert.Export([X509ContentType]::Pfx, $password))
        [File]::WriteAllBytes($cer, $cert.Export([X509ContentType]::Cert))
        Invoke-SdkTool signtool sign /fd SHA256 /f $pfx /p $password $package
        Write-Host "Test certificate: $cer ($($cert.Thumbprint))"
    } finally {
        [File]::Delete($pfx)
        if ($cert) { $cert.Dispose() }
        $key.Dispose()
    }
}

$root = (Resolve-Path "$PSScriptRoot\..\..").Path
$cargo = "$root\src-tauri\Cargo.toml"
$metadata = cargo metadata --locked --no-deps --format-version 1 --manifest-path $cargo | ConvertFrom-Json
if ($LASTEXITCODE) { throw 'Cannot read Cargo metadata.' }
$version = $metadata.packages[0].version
if ($version -notmatch '^([0-9]+)\.([0-9]+)\.([0-9]+)$') { throw 'Expected a stable Cargo version.' }
# Store reserves the fourth field and does not allow a zero first field.
$packageVersion = "$([int]$Matches[1] + 1).$($Matches[2]).$($Matches[3]).0"
$name = "PinGleam_${version}_x64"
$out = "$PSScriptRoot\out\store"
if ($DryRun) { $out = "$PSScriptRoot\out\test" }
$work = [Directory]::CreateDirectory("$out\$([guid]::NewGuid())").FullName
$layout = [Directory]::CreateDirectory("$work\layout").FullName
$upload = [Directory]::CreateDirectory("$work\upload").FullName
$target = 'x86_64-pc-windows-msvc'

try {
    # Explicit target keeps the NSIS release executable untouched.
    $previousConfig = $env:TAURI_CONFIG
    try {
        $env:TAURI_CONFIG = '{"plugins":{"updater":null},"bundle":{"createUpdaterArtifacts":false}}'
        cargo build --manifest-path $cargo --release --locked --target $target --features store
        if ($LASTEXITCODE) { throw 'Store build failed.' }
    } finally {
        $env:TAURI_CONFIG = $previousConfig
    }
    Copy-Item -LiteralPath "$($metadata.target_directory)\$target\release\pingleam.exe" -Destination $layout
    $binary = [Text.Encoding]::ASCII.GetString([File]::ReadAllBytes("$layout\pingleam.exe"))
    if ($binary.Contains('Update and restart') -or $binary.Contains('/download/latest.json')) {
        throw 'Found the desktop updater in the Store binary.'
    }
    node "$PSScriptRoot\assets.mjs" "$layout\Assets"
    if ($LASTEXITCODE) { throw 'Asset generation failed. Run npm ci --prefix packaging/msix first.' }

    $manifest = [File]::ReadAllText("$PSScriptRoot\AppxManifest.xml.in")
    $values = @{
        IDENTITY_NAME = $IdentityName
        PUBLISHER = $Publisher
        PUBLISHER_DISPLAY_NAME = $PublisherDisplayName
        VERSION = $packageVersion
    }
    foreach ($key in $values.Keys) {
        $manifest = $manifest.Replace("{{$key}}", [Security.SecurityElement]::Escape($values[$key]))
    }
    if ($manifest.Contains('{{')) { throw 'Unresolved manifest field.' }
    [File]::WriteAllText("$layout\AppxManifest.xml", $manifest)

    $configPath = "$work\priconfig.xml"
    Invoke-SdkTool makepri createconfig /cf $configPath /dq en-US /pv 10.0.0
    # Keep every scale in the one neutral PRI, without satellite resource packs.
    [xml]$config = [File]::ReadAllText($configPath)
    [void]$config.resources.RemoveChild($config.resources.packaging)
    $config.Save($configPath)
    Invoke-SdkTool makepri new /pr $layout /cf $configPath /mn "$layout\AppxManifest.xml" /of "$layout\resources.pri"
    Invoke-SdkTool makepri dump /if "$layout\resources.pri" /of "$work\index.xml"
    [xml]$index = [File]::ReadAllText("$work\index.xml")
    $indexed = $index.SelectNodes('//Candidate/Value').InnerText
    foreach ($asset in Get-ChildItem "$layout\Assets\*.png") {
        if ($indexed -notcontains "Assets\$($asset.Name)") { throw "Unindexed asset: $asset" }
    }
    Invoke-SdkTool makeappx pack /d $layout /p "$upload\$name.msix" /h SHA256
    [ZipFile]::CreateFromDirectory($upload, "$work\$name.msixupload")

    if ($DryRun) {
        Copy-Item -LiteralPath "$upload\$name.msix" -Destination "$work\$name.test.msix"
        Sign-TestPackage "$work\$name.test.msix"
        Move-Item -LiteralPath "$work\$name.test.msix" -Destination "$out\$name.test.msix" -Force
        Write-Warning 'Local test identity only. Do not submit this upload to Partner Center.'
    }
    Move-Item -LiteralPath "$work\$name.msixupload" -Destination "$out\$name.msixupload" -Force
    Write-Host "MSIX $packageVersion ($IdentityName): $out\$name.msixupload"
} finally {
    if ([Path]::GetDirectoryName($work) -eq $out) {
        Remove-Item -LiteralPath $work -Recurse -Force
    }
}
