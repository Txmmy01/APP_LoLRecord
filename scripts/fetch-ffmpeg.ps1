$ErrorActionPreference = "Stop"
$resourceDir = Join-Path $PSScriptRoot "..\src-tauri\resources"
$ffmpegDir = Join-Path $resourceDir "ffmpeg"
$tempDir = Join-Path $env:TEMP "lolrecord-ffmpeg"
$archive = Join-Path $env:TEMP "lolrecord-ffmpeg.zip"
New-Item -ItemType Directory -Force -Path $resourceDir | Out-Null
if (Test-Path $tempDir) { Remove-Item $tempDir -Recurse -Force }
if (Test-Path $archive) { Remove-Item $archive -Force }
if (Test-Path $ffmpegDir) { Remove-Item $ffmpegDir -Recurse -Force }

Write-Host "Downloading FFmpeg essentials build..."
Invoke-WebRequest -Uri "https://www.gyan.dev/ffmpeg/builds/ffmpeg-release-essentials.zip" -OutFile $archive
Expand-Archive -Path $archive -DestinationPath $tempDir -Force
$binary = Get-ChildItem -Path $tempDir -Filter "ffmpeg.exe" -Recurse -File | Select-Object -First 1
if (-not $binary) { throw "ffmpeg.exe was not found in the downloaded archive." }

# Keep the executable and all DLLs from the same bin directory together.
# Windows resolves these DLL dependencies next to ffmpeg.exe.
New-Item -ItemType Directory -Force -Path $ffmpegDir | Out-Null
Copy-Item (Join-Path $binary.DirectoryName "*") $ffmpegDir -Recurse -Force
$license = Get-ChildItem -Path $tempDir -Filter "LICENSE.txt" -Recurse -File | Select-Object -First 1
if ($license) { Copy-Item $license.FullName (Join-Path $resourceDir "ffmpeg-LICENSE.txt") -Force }
$bundledExe = Join-Path $ffmpegDir "ffmpeg.exe"
if (-not (Test-Path $bundledExe) -or (Get-Item $bundledExe).Length -lt 1000000) { throw "Downloaded ffmpeg.exe is missing or incomplete." }
Remove-Item $tempDir -Recurse -Force
Remove-Item $archive -Force
Write-Host "Bundled FFmpeg and runtime DLLs ready: $ffmpegDir"
