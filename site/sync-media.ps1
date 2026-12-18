# Copies the two clips the site uses from ../media into site/media and cuts a poster for each.
# Run from anywhere: pwsh site/sync-media.ps1   (needs ffmpeg on PATH)
param([string]$From = (Join-Path $PSScriptRoot '..\media'), [string]$To = (Join-Path $PSScriptRoot 'media'))
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $To | Out-Null
foreach ($name in 'hero', 'off-record-meeting') {
    $src = Join-Path $From "$name.mp4"
    if (-not (Test-Path $src)) { throw "Missing $src" }
    Copy-Item $src (Join-Path $To "$name.mp4") -Force
    # Poster at full clip width (the page crops it with CSS, so it must match the clip). Hero: 2.2 s, where the picker outline is lit. Off-record: 4 s.
    $poster = Join-Path $To "$name-poster.webp"
    $at = if ($name -eq 'hero') { 2.2 } else { 4 }
    ffmpeg -v error -y -ss $at -i $src -frames:v 1 -quality 80 $poster
    if (-not (Test-Path $poster) -or (Get-Item $poster).Length -eq 0) {
        ffmpeg -v error -y -i $src -frames:v 1 -quality 80 $poster
    }
}
Write-Host "Done: $To"
