# Generate SHA256SUMS.txt for the current release artifacts.
# Installers are unsigned by decision; this file is the integrity check users
# can compare against after downloading.
#
# Usage (from the repo root, or anywhere):
#   powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1 -Version 1.1.0 -Output %TEMP%\SHA256SUMS.txt
#
# The version defaults to apps\desktop\src-tauri\tauri.conf.json. The desktop
# exe's ProductVersion is checked against it and a warning is printed on
# mismatch (a stale build is the usual cause).

param(
    [string]$Version = "",
    [string]$Output = "SHA256SUMS.txt"
)

$ErrorActionPreference = "Stop"

$root = Split-Path -Parent $PSScriptRoot

if (-not $Version) {
    $confPath = Join-Path $root "apps\desktop\src-tauri\tauri.conf.json"
    $conf = Get-Content $confPath -Raw | ConvertFrom-Json
    $Version = $conf.version
}

$artifacts = @(
    "apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_${Version}_x64-setup.exe",
    "apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_${Version}_x64_en-US.msi",
    "apps\desktop\src-tauri\target\release\image-viewer-desktop.exe",
    "target\release\image-viewer.exe",
    "image-viewer-skill-${Version}.zip"
)

$desktopExe = Join-Path $root "apps\desktop\src-tauri\target\release\image-viewer-desktop.exe"
if (Test-Path $desktopExe) {
    $productVersion = (Get-Item $desktopExe).VersionInfo.ProductVersion
    if ($productVersion -ne $Version) {
        Write-Warning "desktop exe ProductVersion is $productVersion, expected $Version; hashes may not describe this release"
    }
}

$lines = New-Object System.Collections.Generic.List[string]
foreach ($rel in $artifacts) {
    $path = Join-Path $root $rel
    if (-not (Test-Path $path)) {
        Write-Warning "missing, skipped: $rel"
        continue
    }
    $hash = (Get-FileHash -Algorithm SHA256 -Path $path).Hash.ToLowerInvariant()
    $lines.Add("$hash  $rel")
    Write-Output ("{0}  {1}" -f $hash, $rel)
}

if ($lines.Count -eq 0) {
    throw "no artifacts found; build the installers first"
}

# Join-Path in Windows PowerShell 5.1 does not handle a rooted child path:
# Join-Path "D:\repo" "C:\tmp\x.txt" yields "D:\repo\C:\tmp\x.txt", which
# Set-Content then reads as an alternate data stream on "D:\repo\C:".
if ([System.IO.Path]::IsPathRooted($Output)) {
    $outPath = $Output
} else {
    $outPath = Join-Path $root $Output
}

$outDir = Split-Path -Parent $outPath
if ($outDir -and -not (Test-Path -LiteralPath $outDir)) {
    throw "output directory does not exist: $outDir"
}

$lines | Set-Content -Path $outPath -Encoding Ascii
Write-Output "Wrote $outPath with $($lines.Count) entries (version $Version)"
