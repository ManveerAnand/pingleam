# Copies the two clips the site uses from ../media into site/media and cuts a poster for each.
# Run from anywhere: pwsh site/sync-media.ps1   (needs ffmpeg on PATH)
param([string]$From = (Join-Path $PSScriptRoot '..\media'), [string]$To = (Join-Path $PSScriptRoot 'media'))
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $To | Out-Null
foreach ($name in 'hero', 'off-record-meeting') {
    $src = Join-Path $From "$name.mp4"
    if (-not (Test-Path $src)) { throw "Missing $src" }
    Copy-Item $src (Join-Path $To "$name.mp4") -Force
    # Poster: the frame at 3 s, or the first frame if the clip is shorter.
    $poster = Join-Path $To "$name-poster.webp"
    ffmpeg -v error -y -ss 3 -i $src -frames:v 1 -vf scale=1000:-2 -quality 82 $poster
    if (-not (Test-Path $poster) -or (Get-Item $poster).Length -eq 0) {
        ffmpeg -v error -y -i $src -frames:v 1 -vf scale=1000:-2 -quality 82 $poster
    }
}
Write-Host "Done: $To"
