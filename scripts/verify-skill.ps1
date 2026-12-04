# Contract check for skills/image-viewer against the real CLI.
#
# Runs exactly the commands the skill documents (--version, scan, info, find,
# thumbnails, contact-sheet) on a generated fixture and asserts the JSON
# contract from skills/image-viewer/references/*.md.
#
# Usage (repo root, after `cargo build --release`):
#   powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1 -KeepFixtures
#   powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1 -Cli D:\path\to\image-viewer.exe
#
# Exit code: 0 = every check passed, 1 = at least one check failed,
#            2 = preflight failed (CLI missing or unable to start).
#
# This checks the CLI contract the skill relies on. It does NOT replace a real
# Agent run (an agent reading SKILL.md and choosing the commands itself).

param(
    [string]$Cli = "",
    [string]$WorkDir = "",
    [switch]$KeepFixtures
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path

if (-not $Cli) {
    $candidate = Join-Path $repoRoot "target\release\image-viewer.exe"
    if (Test-Path $candidate) {
        $Cli = $candidate
    } else {
        $cmd = Get-Command "image-viewer" -ErrorAction SilentlyContinue
        if ($cmd) {
            $Cli = $cmd.Source
        } else {
            Write-Host "FAIL  preflight: no CLI found. Build it first: cargo build --release" -ForegroundColor Red
            exit 2
        }
    }
}
$Cli = (Resolve-Path $Cli).Path

# The CLI version follows tauri.conf.json, which check-versions keeps in sync
# with the workspace. tool.json is release metadata and may lag until release,
# so it is not used here.
$conf = Get-Content (Join-Path $repoRoot "apps\desktop\src-tauri\tauri.conf.json") -Raw | ConvertFrom-Json
$expectedVersion = "image-viewer " + $conf.version

if (-not $WorkDir) {
    $WorkDir = Join-Path $env:TEMP ("iv-skill-verify-" + [guid]::NewGuid().ToString("N"))
}
$fixture = Join-Path $WorkDir "fixture"
$partialDir = Join-Path $WorkDir "partial-input"
$emptyDir = Join-Path $WorkDir "empty-input"
$outDir = Join-Path $WorkDir "out"

if (Test-Path $WorkDir) { Remove-Item -Recurse -Force $WorkDir }
New-Item -ItemType Directory -Path $fixture -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $fixture "sub") -Force | Out-Null
New-Item -ItemType Directory -Path $partialDir -Force | Out-Null
New-Item -ItemType Directory -Path $emptyDir -Force | Out-Null
New-Item -ItemType Directory -Path $outDir -Force | Out-Null

$script:Pass = 0
$script:Fail = 0

function Check {
    param([string]$Name, [bool]$Condition, [string]$Detail = "")
    if ($Condition) {
        $script:Pass++
        Write-Host ("PASS  " + $Name) -ForegroundColor Green
    } else {
        $script:Fail++
        if ($Detail) { Write-Host ("FAIL  " + $Name + "  -- " + $Detail) -ForegroundColor Red }
        else { Write-Host ("FAIL  " + $Name) -ForegroundColor Red }
    }
}

function New-TestImage {
    param([string]$Path, [int]$Width, [int]$Height, [string]$Format)
    $bmp = New-Object System.Drawing.Bitmap($Width, $Height)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $g.Clear([System.Drawing.Color]::FromArgb(255, 70, 120, 180))
    $g.Dispose()
    switch ($Format) {
        "png"  { $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Png) }
        "jpeg" { $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Jpeg) }
        "gif"  { $bmp.Save($Path, [System.Drawing.Imaging.ImageFormat]::Gif) }
        default { throw "unsupported fixture format: $Format" }
    }
    $bmp.Dispose()
}

function Invoke-Cli {
    param([string[]]$CliArgs)
    $errFile = Join-Path $WorkDir ("stderr-" + [guid]::NewGuid().ToString("N") + ".txt")
    # Windows PowerShell turns native stderr lines into error records; with
    # $ErrorActionPreference = "Stop" that aborts the script even though the
    # lines are redirected to a file. Relax it only around the native call.
    $previousEap = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $raw = & $Cli @CliArgs 2> $errFile
        $code = $LASTEXITCODE
    } finally {
        $ErrorActionPreference = $previousEap
    }
    $stdout = (@($raw) -join "`n").Trim()
    $stderr = ""
    if (Test-Path $errFile) {
        $stderr = [IO.File]::ReadAllText($errFile)
        Remove-Item $errFile -Force
    }
    return [pscustomobject]@{ ExitCode = $code; Stdout = $stdout; Stderr = $stderr }
}

function Parse-Json {
    param($Result)
    if ([string]::IsNullOrWhiteSpace($Result.Stdout)) { return $null }
    try { return ($Result.Stdout | ConvertFrom-Json) } catch { return $null }
}

function Check-Envelope {
    param([string]$Name, $Result, [string]$Status, [int]$ExitCode, [string]$Command)
    $e = Parse-Json $Result
    $ok = $null -ne $e -and $e.status -eq $Status -and $Result.ExitCode -eq $ExitCode -and $e.command -eq $Command
    $detail = "exit=" + $Result.ExitCode + " status=" + $(if ($e) { $e.status } else { "<no-json>" }) + " command=" + $(if ($e) { $e.command } else { "<none>" })
    Check $Name $ok $detail
    return $e
}

function Get-State {
    param([string]$Root)
    Get-ChildItem -Path $Root -Recurse -File | Sort-Object FullName | ForEach-Object {
        [pscustomobject]@{
            Path  = $_.FullName
            Hash  = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash
            MTime = $_.LastWriteTimeUtc.Ticks
        }
    }
}

function Get-RelativeState {
    param($State, [string]$Root)
    ($State | ForEach-Object {
        $_.Path.Substring($Root.Length).TrimStart("\") + "|" + $_.Hash + "|" + $_.MTime
    }) -join "`n"
}

# --- fixtures ---------------------------------------------------------------

New-TestImage (Join-Path $fixture "a-640x480.png")   640  480  "png"
New-TestImage (Join-Path $fixture "b-800x600.png")   800  600  "png"
New-TestImage (Join-Path $fixture "c-1024x768.jpg")  1024 768  "jpeg"
New-TestImage (Join-Path $fixture "d-320x240.gif")   320  240  "gif"
Copy-Item (Join-Path $fixture "a-640x480.png") (Join-Path $fixture "space name.png")
New-TestImage (Join-Path $fixture "sub\e-800x600.png") 800 600 "png"
New-TestImage (Join-Path $partialDir "good-400x300.png") 400 300 "png"
Set-Content -Path (Join-Path $fixture "notes.txt") -Value "not an image" -NoNewline

# 8-byte PNG signature only: same shape as the CLI unit tests use for DECODE_FAILED.
[IO.File]::WriteAllBytes((Join-Path $partialDir "broken.png"), [byte[]](0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A))

$fixtureFwd = $fixture.Replace('\', '/')
$beforeState = Get-RelativeState (Get-State $fixture) $fixture
$beforePartialState = Get-RelativeState (Get-State $partialDir) $partialDir

$expectedRoot = @(
    @{ Rel = "a-640x480.png";   Fmt = "png";  W = 640;  H = 480 },
    @{ Rel = "b-800x600.png";   Fmt = "png";  W = 800;  H = 600 },
    @{ Rel = "c-1024x768.jpg";  Fmt = "jpeg"; W = 1024; H = 768 },
    @{ Rel = "d-320x240.gif";   Fmt = "gif";  W = 320;  H = 240 },
    @{ Rel = "space name.png";  Fmt = "png";  W = 640;  H = 480 }
)
$expectedRecursive = @(
    @{ Rel = "a-640x480.png";   Fmt = "png";  W = 640;  H = 480 },
    @{ Rel = "b-800x600.png";   Fmt = "png";  W = 800;  H = 600 },
    @{ Rel = "c-1024x768.jpg";  Fmt = "jpeg"; W = 1024; H = 768 },
    @{ Rel = "d-320x240.gif";   Fmt = "gif";  W = 320;  H = 240 },
    @{ Rel = "space name.png";  Fmt = "png";  W = 640;  H = 480 },
    @{ Rel = "sub/e-800x600.png"; Fmt = "png"; W = 800; H = 600 }
)

Write-Host ""
Write-Host ("CLI:     " + $Cli)
Write-Host ("Fixture: " + $fixture)
Write-Host ""

# --- 1. version -------------------------------------------------------------

$r = Invoke-Cli @("--version")
Check "version_exit_0" ($r.ExitCode -eq 0) ("exit=" + $r.ExitCode)
Check "version_text" ($r.Stdout -eq $expectedVersion) ("stdout=" + $r.Stdout + " expected=" + $expectedVersion)

# --- 2. scan (single level) -------------------------------------------------

$r = Invoke-Cli @("scan", $fixture)
$e = Check-Envelope "scan_single_envelope" $r "success" 0 "scan"
Check "scan_single_count_5" ($e -and $e.data.count -eq 5) ("count=" + $(if ($e) { $e.data.count } else { "?" }))
Check "scan_single_recursive_false" ($e -and $e.data.recursive -eq $false)
Check "scan_single_truncated_false" ($e -and $e.data.truncated -eq $false)
Check "scan_root_absolute_forward" ($e -and $e.data.root -eq $fixtureFwd -and $e.data.root -notmatch '\\') ("root=" + $(if ($e) { $e.data.root } else { "?" }))
Check "scan_stderr_empty_by_default" ($r.Stderr.Length -eq 0) ("stderr bytes=" + $r.Stderr.Length)

if ($e) {
    $images = @($e.data.images)
    for ($i = 0; $i -lt $expectedRoot.Count; $i++) {
        $exp = $expectedRoot[$i]
        $img = $images[$i]
        $detail = "index=$i"
        if (-not $img) {
            Check ("scan_image_" + $i + "_present") $false $detail
            continue
        }
        $sizeOnDisk = (Get-Item -Path (Join-Path $fixture $exp.Rel.Replace('/', '\'))).Length
        $ok = ($img.relative_path -eq $exp.Rel) -and
              ($img.path -eq ($fixtureFwd + "/" + $exp.Rel)) -and
              ($img.path -notmatch '\\') -and
              ($img.format -eq $exp.Fmt) -and
              ($img.width -eq $exp.W) -and
              ($img.height -eq $exp.H) -and
              ($img.size_bytes -eq $sizeOnDisk) -and
              ($img.mtime -match '^\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}(\.\d+)?Z$')
        Check ("scan_image_" + $i + "_meta") $ok
        if (-not $ok) {
            Write-Host ("      rel=" + $img.relative_path + " fmt=" + $img.format + " " + $img.width + "x" + $img.height + " size=" + $img.size_bytes + " mtime=" + $img.mtime) -ForegroundColor DarkGray
        }
    }
}

# verbose / quiet
$r = Invoke-Cli @("scan", $fixture, "--verbose")
Check "scan_verbose_exit_0" ($r.ExitCode -eq 0) ("exit=" + $r.ExitCode)
Check "scan_verbose_stderr_nonempty" ($r.Stderr.Length -gt 0) ("stderr bytes=" + $r.Stderr.Length)
Check "scan_verbose_stdout_json" ($null -ne (Parse-Json $r))

$r = Invoke-Cli @("scan", $fixture, "--quiet")
Check "scan_quiet_stderr_empty" ($r.ExitCode -eq 0 -and $r.Stderr.Length -eq 0) ("exit=" + $r.ExitCode + " stderr bytes=" + $r.Stderr.Length)

# --- 3. scan (recursive / truncation / edge paths) --------------------------

$r = Invoke-Cli @("scan", $fixture, "--recursive")
$e = Check-Envelope "scan_recursive_envelope" $r "success" 0 "scan"
Check "scan_recursive_count_6" ($e -and $e.data.count -eq 6) ("count=" + $(if ($e) { $e.data.count } else { "?" }))
if ($e) {
    $images = @($e.data.images)
    $ok = $true
    for ($i = 0; $i -lt $expectedRecursive.Count; $i++) {
        if (-not $images[$i]) { $ok = $false; break }
        if ($images[$i].relative_path -ne $expectedRecursive[$i].Rel) { $ok = $false; break }
    }
    Check "scan_recursive_order" $ok
}

$r = Invoke-Cli @("scan", $fixture, "--max-files", "2")
$e = Check-Envelope "scan_truncated_envelope" $r "success" 0 "scan"
Check "scan_truncated_flag" ($e -and $e.data.truncated -eq $true -and $e.data.count -eq 2) ("truncated=" + $(if ($e) { $e.data.truncated } else { "?" }) + " count=" + $(if ($e) { $e.data.count } else { "?" }))
$warningCodes = @($e.warnings) | ForEach-Object { $_.code }
Check "scan_truncated_warning" ($e -and ($warningCodes -contains "SCAN_TRUNCATED")) ("codes=" + ($warningCodes -join ","))

$missing = Join-Path $fixture "does-not-exist"
$r = Invoke-Cli @("scan", $missing)
$e = Check-Envelope "scan_missing_envelope" $r "error" 2 "scan"
Check "scan_missing_data_null" ($e -and $null -eq $e.data)
if ($e) {
    $err0 = @($e.errors)[0]
    Check "scan_missing_FILE_NOT_FOUND" ($err0.code -eq "FILE_NOT_FOUND") ("code=" + $err0.code)
    Check "scan_missing_path_absolute" ($err0.path -and $err0.path -notmatch '\\' -and $err0.path.StartsWith($fixtureFwd))
}

$r = Invoke-Cli @("scan", $emptyDir)
$e = Check-Envelope "scan_empty_envelope" $r "success" 0 "scan"
Check "scan_empty_count_0" ($e -and $e.data.count -eq 0 -and @($e.data.images).Count -eq 0)

$r = Invoke-Cli @("scan", $partialDir)
$e = Check-Envelope "scan_partial_envelope" $r "partial" 3 "scan"
Check "scan_partial_count_1" ($e -and $e.data.count -eq 1) ("count=" + $(if ($e) { $e.data.count } else { "?" }))
if ($e) {
    $err0 = @($e.errors)[0]
    Check "scan_partial_DECODE_FAILED" ($err0.code -eq "DECODE_FAILED" -and $err0.path -like "*broken.png") ("code=" + $err0.code + " path=" + $err0.path)
}

# --- 4. info ----------------------------------------------------------------

$r = Invoke-Cli @("info", (Join-Path $fixture "a-640x480.png"))
$e = Check-Envelope "info_envelope" $r "success" 0 "info"
Check "info_fields" ($e -and $e.data.format -eq "png" -and $e.data.mime -eq "image/png" -and $e.data.width -eq 640 -and $e.data.height -eq 480 -and $e.data.animated -eq $false -and $e.data.path -notmatch '\\')

$r = Invoke-Cli @("info", (Join-Path $fixture "nope.png"))
$e = Check-Envelope "info_missing_envelope" $r "error" 2 "info"
Check "info_missing_data_null" ($e -and $null -eq $e.data)
if ($e) {
    $err0 = @($e.errors)[0]
    Check "info_missing_FILE_NOT_FOUND" ($err0.code -eq "FILE_NOT_FOUND") ("code=" + $err0.code)
    Check "info_missing_path_absolute" ($err0.path -and $err0.path -notmatch '\\' -and $err0.path.StartsWith($fixtureFwd))
}

$r = Invoke-Cli @("info", (Join-Path $fixture "notes.txt"))
$e = Check-Envelope "info_not_image_envelope" $r "error" 2 "info"
if ($e) {
    Check "info_not_image_UNSUPPORTED_FORMAT" ((@($e.errors)[0]).code -eq "UNSUPPORTED_FORMAT") ("code=" + (@($e.errors)[0]).code)
}

# --- 5. find ----------------------------------------------------------------

$r = Invoke-Cli @("find", $fixture, "--format", "png", "--min-width", "700")
$e = Check-Envelope "find_png_min_width_envelope" $r "success" 0 "find"
Check "find_png_min_width_count_1" ($e -and $e.data.count -eq 1) ("count=" + $(if ($e) { $e.data.count } else { "?" }))
Check "find_png_min_width_hit" ($e -and (@($e.data.images)[0]).relative_path -eq "b-800x600.png" -and (@($e.data.images)[0]).format -eq "png")

$r = Invoke-Cli @("find", $fixture, "--format", "jpg")
$e = Check-Envelope "find_jpg_alias_envelope" $r "success" 0 "find"
Check "find_jpg_alias_count_1" ($e -and $e.data.count -eq 1 -and (@($e.data.images)[0]).format -eq "jpeg") ("count=" + $(if ($e) { $e.data.count } else { "?" }))

$r = Invoke-Cli @("find", $fixture, "--min-width", "600", "--max-width", "500")
Check "find_invalid_range_exit_1" ($r.ExitCode -eq 1) ("exit=" + $r.ExitCode)
$e = Parse-Json $r
Check "find_invalid_range_envelope" ($e -and $e.command -eq "" -and (@($e.errors)[0]).code -eq "INVALID_ARGUMENT")

# --- 6. thumbnails ----------------------------------------------------------

$thumbs = Join-Path $outDir "thumbs"
$r = Invoke-Cli @("thumbnails", $fixture, "--output", $thumbs, "--size", "128", "--format", "webp", "--no-cache")
$e = Check-Envelope "thumbnails_envelope" $r "success" 0 "thumbnails"
Check "thumbnails_counts" ($e -and $e.data.generated -eq 5 -and $e.data.failed -eq 0) ("generated=" + $(if ($e) { $e.data.generated } else { "?" }) + " failed=" + $(if ($e) { $e.data.failed } else { "?" }))
Check "thumbnails_output_dir_absolute" ($e -and $e.data.output_dir -eq $thumbs.Replace('\', '/') -and $e.data.output_dir -notmatch '\\')

$files = @(Get-ChildItem -Path $thumbs -Filter "*.webp" -File)
Check "thumbnails_files_5" ($files.Count -eq 5) ("files=" + $files.Count)
$allSized = $true
$firstInfo = $null
foreach ($f in $files) {
    $ir = Invoke-Cli @("info", $f.FullName)
    $ie = Parse-Json $ir
    if (-not $ie -or $ie.status -ne "success") { $allSized = $false; continue }
    if ($null -eq $firstInfo) { $firstInfo = $ie }
    $maxSide = [Math]::Max([int]$ie.data.width, [int]$ie.data.height)
    if ($maxSide -ne 128) { $allSized = $false }
}
Check "thumbnails_longest_side_128" $allSized
Check "thumbnails_info_reports_webp" ($firstInfo -and $firstInfo.data.format -eq "webp") ("format=" + $(if ($firstInfo) { $firstInfo.data.format } else { "?" }))
if ($files.Count -gt 0) {
    $bytes = [IO.File]::ReadAllBytes($files[0].FullName)
    $isWebp = $bytes.Length -gt 12 -and
              $bytes[0] -eq 0x52 -and $bytes[1] -eq 0x49 -and $bytes[2] -eq 0x46 -and $bytes[3] -eq 0x46 -and
              $bytes[8] -eq 0x57 -and $bytes[9] -eq 0x45 -and $bytes[10] -eq 0x42 -and $bytes[11] -eq 0x50
    Check "thumbnails_webp_magic" $isWebp
}

$r = Invoke-Cli @("thumbnails", $fixture, "--output", $fixture)
Check "thumbnails_output_conflict_exit_2" ($r.ExitCode -eq 2) ("exit=" + $r.ExitCode)
$e = Parse-Json $r
Check "thumbnails_output_conflict_code" ($e -and (@($e.errors)[0]).code -eq "OUTPUT_CONFLICT") ("code=" + $(if ($e) { (@($e.errors)[0]).code } else { "?" }))

$r = Invoke-Cli @("thumbnails", $fixture, "--output", (Join-Path $outDir "bad-size"), "--size", "32")
Check "thumbnails_bad_size_exit_1" ($r.ExitCode -eq 1) ("exit=" + $r.ExitCode)
$e = Parse-Json $r
Check "thumbnails_bad_size_code" ($e -and (@($e.errors)[0]).code -eq "INVALID_ARGUMENT")

$r = Invoke-Cli @("thumbnails", $partialDir, "--output", (Join-Path $outDir "partial-thumbs"), "--size", "128", "--no-cache")
$e = Check-Envelope "thumbnails_partial_envelope" $r "partial" 3 "thumbnails"
Check "thumbnails_partial_counts" ($e -and $e.data.generated -eq 1 -and $e.data.failed -eq 1) ("generated=" + $(if ($e) { $e.data.generated } else { "?" }) + " failed=" + $(if ($e) { $e.data.failed } else { "?" }))
if ($e) {
    $err0 = @($e.errors)[0]
    Check "thumbnails_partial_DECODE_FAILED" ($err0.code -eq "DECODE_FAILED" -and $err0.path -like "*broken.png") ("code=" + $err0.code + " path=" + $err0.path)
}

# --- 7. contact-sheet -------------------------------------------------------

$sheet = Join-Path $outDir "sheet.png"
$r = Invoke-Cli @("contact-sheet", $fixture, "--output", $sheet)
$e = Check-Envelope "contact_sheet_envelope" $r "success" 0 "contact-sheet"
Check "contact_sheet_included_5" ($e -and $e.data.images_included -eq 5) ("included=" + $(if ($e) { $e.data.images_included } else { "?" }))
Check "contact_sheet_output_absolute" ($e -and $e.data.output -eq $sheet.Replace('\', '/') -and $e.data.output -notmatch '\\')
Check "contact_sheet_file_created" (Test-Path $sheet -PathType Leaf)
if (Test-Path $sheet) {
    $b = [IO.File]::ReadAllBytes($sheet)
    $isPng = $b.Length -gt 8 -and $b[0] -eq 0x89 -and $b[1] -eq 0x50 -and $b[2] -eq 0x4E -and $b[3] -eq 0x47
    Check "contact_sheet_png_magic" $isPng
}

$r = Invoke-Cli @("contact-sheet", $partialDir, "--output", (Join-Path $outDir "partial-sheet.png"))
$e = Check-Envelope "contact_sheet_partial_envelope" $r "partial" 3 "contact-sheet"
Check "contact_sheet_partial_included_1" ($e -and $e.data.images_included -eq 1) ("included=" + $(if ($e) { $e.data.images_included } else { "?" }))
if ($e) {
    Check "contact_sheet_partial_DECODE_FAILED" ((@($e.errors)[0]).code -eq "DECODE_FAILED")
}

$r = Invoke-Cli @("contact-sheet", $emptyDir, "--output", (Join-Path $outDir "empty-sheet.png"))
$e = Check-Envelope "contact_sheet_empty_envelope" $r "error" 2 "contact-sheet"
Check "contact_sheet_empty_DECODE_FAILED" ($e -and $null -eq $e.data -and (@($e.errors)[0]).code -eq "DECODE_FAILED")

$r = Invoke-Cli @("contact-sheet", $fixture, "--output", (Join-Path $outDir "sheet.txt"))
Check "contact_sheet_bad_ext_exit_1" ($r.ExitCode -eq 1) ("exit=" + $r.ExitCode)
$e = Parse-Json $r
Check "contact_sheet_bad_ext_code" ($e -and (@($e.errors)[0]).code -eq "INVALID_ARGUMENT")

$r = Invoke-Cli @("contact-sheet", $fixture, "--output", (Join-Path $outDir "too-large.png"), "--max-images", "2")
Check "contact_sheet_too_large_exit_2" ($r.ExitCode -eq 2) ("exit=" + $r.ExitCode)
$e = Parse-Json $r
Check "contact_sheet_too_large_code" ($e -and (@($e.errors)[0]).code -eq "CONTACT_SHEET_TOO_LARGE") ("code=" + $(if ($e) { (@($e.errors)[0]).code } else { "?" }))

# --- 8. read-only -----------------------------------------------------------

$afterState = Get-RelativeState (Get-State $fixture) $fixture
$afterPartialState = Get-RelativeState (Get-State $partialDir) $partialDir
Check "fixture_unchanged_hash_mtime" ($beforeState -eq $afterState)
Check "partial_input_unchanged_hash_mtime" ($beforePartialState -eq $afterPartialState)
Check "no_extra_files_in_fixture" ((Get-ChildItem -Path $fixture -Recurse -File).Count -eq 7)

# --- summary ----------------------------------------------------------------

$total = $script:Pass + $script:Fail
Write-Host ""
if ($script:Fail -eq 0) {
    Write-Host ("ALL PASS (" + $script:Pass + "/" + $total + ")") -ForegroundColor Green
} else {
    Write-Host ("FAILED " + $script:Fail + " of " + $total + " checks") -ForegroundColor Red
}
Write-Host ("Fixture kept: " + $fixture)
if (-not $KeepFixtures) {
    Remove-Item -Recurse -Force $WorkDir
    Write-Host "Fixture removed (use -KeepFixtures to keep it)."
}
if ($script:Fail -eq 0) { exit 0 } else { exit 1 }
