$ErrorActionPreference = "Stop"
$resourceDir = Join-Path $PSScriptRoot "..\src-tauri\resources"
$tempDir = Join-Path $env:TEMP "lolrecord-ffmpeg"
$archive = Join-Path $env:TEMP "lolrecord-ffmpeg.zip"
New-Item -ItemType Directory -Force -Path $resourceDir | Out-Null
if (Test-Path $tempDir) { Remove-Item $tempDir -Recurse -Force }
if (Test-Path $archive) { Remove-Item $archive -Force }

Write-Host "Downloading FFmpeg essentials build..."
Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip" -OutFile $archive
Expand-Archive -Path $archive -DestinationPath $tempDir -Force
$binary = Get-ChildItem -Path $tempDir -Filter "ffmpeg.exe" -Recurse -File | Select-Object -First 1
if (-not $binary) { throw "ffmpeg.exe was not found in the downloaded archive." }
Copy-Item $binary.FullName (Join-Path $resourceDir "ffmpeg.exe") -Force
$license = Get-ChildItem -Path $tempDir -Filter "LICENSE.txt" -Recurse -File | Select-Object -First 1
if ($license) { Copy-Item $license.FullName (Join-Path $resourceDir "ffmpeg-LICENSE.txt") -Force }
if ((Get-Item (Join-Path $resourceDir "ffmpeg.exe")).Length -lt 1000000) { throw "Downloaded ffmpeg.exe looks incomplete." }
Remove-Item $tempDir -Recurse -Force
Remove-Item $archive -Force
Write-Host "Bundled FFmpeg ready: $resourceDir"
