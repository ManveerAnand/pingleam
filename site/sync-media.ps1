# Rebuilds every file in site/media from the real footage. Big sources stay in D:\PinGleamFootage; only these web encodes are committed.
# Run from anywhere: powershell site/sync-media.ps1   (needs ffmpeg on PATH)
# Trailer: H.264 High, yuv420p, AAC, +faststart. 1080p60 CRF 24 is ~10 MB; the 720p30 copy is for phones. Cloudflare Pages caps a file at 25 MiB.
param([string]$From = 'D:\PinGleamFootage', [string]$To = (Join-Path $PSScriptRoot 'media'))
$ErrorActionPreference = 'Stop'
New-Item -ItemType Directory -Force $To | Out-Null
# Every ffmpeg call is one array, so PowerShell never reads -c:v as a parameter name.
function Ff([string[]]$FfArgs) { & ffmpeg -v error -y $FfArgs; if ($LASTEXITCODE) { throw "ffmpeg failed: $FfArgs" } }
$h264 = @('-c:v', 'libx264', '-profile:v', 'high', '-pix_fmt', 'yuv420p', '-preset', 'slow')
$out = { param($name) Join-Path $To $name }

# Hero loop: pin, fade, click through (1280x720, kept as recorded).
$hero = Join-Path $From 'edit\loops\opacity-click-through.mp4'
Ff @('-i', $hero, '-an', '-c:v', 'copy', '-movflags', '+faststart', (& $out 'pin-fade-click.mp4'))
Ff @('-ss', '3', '-i', $hero, '-frames:v', '1', '-quality', '82', (& $out 'pin-fade-click-poster.webp'))

# Off-record loop: drop the 62 px caption strip and the bottom bar (the page carries its own labels). Left half = screen, right half = recording.
$off = Join-Path $From 'edit\loops\off-record.mp4'
Ff (@('-i', $off, '-an', '-vf', 'crop=1280:636:0:62') + $h264 + @('-crf', '23', '-movflags', '+faststart', (& $out 'off-record.mp4')))
Ff @('-ss', '4', '-i', (& $out 'off-record.mp4'), '-frames:v', '1', '-quality', '82', (& $out 'off-record-poster.webp'))

# Trailer, a 720p copy for phones, and the poster.
$trailer = Join-Path $From 'motion\trailer-motion-16x9.mp4'
Ff (@('-i', $trailer) + $h264 + @('-crf', '24', '-maxrate', '4000k', '-bufsize', '8000k', '-c:a', 'aac', '-b:a', '160k', '-movflags', '+faststart', (& $out 'trailer.mp4')))
Ff (@('-i', $trailer, '-vf', 'fps=30,scale=1280:720:flags=lanczos') + $h264 + @('-crf', '24', '-c:a', 'aac', '-b:a', '128k', '-movflags', '+faststart', (& $out 'trailer-720.mp4')))
$poster = Join-Path $From 'motion\poster-motion.png'
Ff @('-i', $poster, '-vf', 'scale=1280:720:flags=lanczos', '-quality', '82', (& $out 'trailer-poster.webp'))

# Social card: the trailer poster cropped to 1200x630.
Ff @('-i', $poster, '-vf', 'crop=1920:1008:0:36,scale=1200:630:flags=lanczos', (Join-Path $PSScriptRoot 'og.png'))
Write-Host "Done: $To"
