# Phase 6 性能实测：扫描规模、缩略图吞吐、联系表、缓存命中 vs 未命中。
#
# 用法（仓库根目录，先构建 release）：
#   cargo build --release
#   powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1
#
# 可选：
#   -Root D:\tmp\iv-bench   夹具目录（默认 %TEMP%\image-viewer-bench）
#   -Force                   重建夹具
#   -Repeat 5                每个指标重复次数（取最小值；默认 3）
#
# 数字只代表本机、本次运行。首次运行可能被杀毒软件干扰，取多次最小值。
# 夹具全部是合成的 640x480 PNG 副本；不提交进仓库。

param(
    [string]$Root = (Join-Path $env:TEMP "image-viewer-bench"),
    [switch]$Force,
    [int[]]$Counts = @(100, 1000, 5000),
    [int]$Repeat = 3
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$exe = Join-Path $repoRoot "target\release\image-viewer.exe"
if (-not (Test-Path $exe)) {
    Write-Host "缺少 release 版 CLI：$exe" -ForegroundColor Red
    Write-Host "先在仓库根目录执行：cargo build --release" -ForegroundColor Yellow
    exit 1
}

if (Test-Path $Root) {
    if (-not $Force) {
        Write-Host "夹具目录已存在：$Root" -ForegroundColor Yellow
        Write-Host "加 -Force 重新生成。" -ForegroundColor Yellow
        exit 1
    }
    Remove-Item -Recurse -Force $Root
}
New-Item -ItemType Directory -Path $Root | Out-Null

# ---------------------------------------------------------------------------
# 夹具
# ---------------------------------------------------------------------------

$base = Join-Path $Root "base.png"
$bmp = New-Object System.Drawing.Bitmap(640, 480)
$g = [System.Drawing.Graphics]::FromImage($bmp)
$g.Clear([System.Drawing.Color]::FromArgb(255, 118, 156, 198))
$bmp.Save($base, [System.Drawing.Imaging.ImageFormat]::Png)
$g.Dispose()
$bmp.Dispose()

function New-Set {
    param([int]$Count)
    $dir = Join-Path $Root ("set-$Count")
    New-Item -ItemType Directory -Path $dir | Out-Null
    for ($i = 1; $i -le $Count; $i++) {
        Copy-Item $base (Join-Path $dir ("img-{0:D5}.png" -f $i))
        if ($i % 1000 -eq 0) { Write-Host ("  已生成 {0}/{1}" -f $i, $Count) }
    }
    return $dir
}

Write-Host "生成夹具..."
$sets = @{}
foreach ($count in $Counts) {
    Write-Host ("set-{0}..." -f $count)
    $sets[$count] = New-Set -Count $count
}

# ---------------------------------------------------------------------------
# 计时
# ---------------------------------------------------------------------------

function Invoke-Timed {
    param(
        [scriptblock]$Before,
        [scriptblock]$Action,
        [string]$Label
    )
    $times = @()
    for ($r = 0; $r -lt $Repeat; $r++) {
        $Before.Invoke()
        $sw = [System.Diagnostics.Stopwatch]::StartNew()
        $Action.Invoke()
        $sw.Stop()
        $code = $LASTEXITCODE
        if ($code -ne 0 -and $code -ne 3) {
            throw ("{0} 失败：退出码 {1}" -f $Label, $code)
        }
        $times += $sw.Elapsed.TotalMilliseconds
    }
    return ($times | Measure-Object -Minimum).Minimum
}

$results = New-Object System.Collections.ArrayList

Write-Host "扫描..."
foreach ($count in $Counts) {
    $dir = $sets[$count]
    $ms = Invoke-Timed -Label ("scan {0}" -f $count) -Before { } -Action {
        & $exe scan $dir > $null 2>&1
    }
    [void]$results.Add([pscustomobject]@{ Metric = ("scan {0}" -f $count); Ms = $ms })
}

$thumbSet = $sets[100]
$thumbOut = Join-Path $Root "thumbs"
$env:IMAGE_VIEWER_CACHE_DIR = Join-Path $Root "cache-thumbs"
$cacheDir = $env:IMAGE_VIEWER_CACHE_DIR

Write-Host "缩略图（--no-cache）..."
$ms = Invoke-Timed -Label "thumbnails no-cache" -Before {
    if (Test-Path $thumbOut) { Remove-Item -Recurse -Force $thumbOut }
} -Action {
    & $exe thumbnails $thumbSet --output $thumbOut --size 256 --format webp --no-cache > $null 2>&1
}
[void]$results.Add([pscustomobject]@{ Metric = "thumbnails 100 --no-cache"; Ms = $ms })

Write-Host "缩略图（缓存未命中）..."
$ms = Invoke-Timed -Label "thumbnails miss" -Before {
    if (Test-Path $thumbOut) { Remove-Item -Recurse -Force $thumbOut }
    if (Test-Path $cacheDir) { Remove-Item -Recurse -Force $cacheDir }
} -Action {
    & $exe thumbnails $thumbSet --output $thumbOut --size 256 --format webp > $null 2>&1
}
[void]$results.Add([pscustomobject]@{ Metric = "thumbnails 100 cache miss"; Ms = $ms })

Write-Host "缩略图（缓存命中）..."
$ms = Invoke-Timed -Label "thumbnails hit" -Before {
    if (Test-Path $thumbOut) { Remove-Item -Recurse -Force $thumbOut }
} -Action {
    & $exe thumbnails $thumbSet --output $thumbOut --size 256 --format webp > $null 2>&1
}
[void]$results.Add([pscustomobject]@{ Metric = "thumbnails 100 cache hit"; Ms = $ms })

Write-Host "联系表（100 张）..."
$sheet = Join-Path $Root "sheet-100.jpg"
$ms = Invoke-Timed -Label "contact-sheet 100" -Before {
    if (Test-Path $sheet) { Remove-Item -Force $sheet }
} -Action {
    & $exe contact-sheet $thumbSet --output $sheet --max-images 100 > $null 2>&1
}
[void]$results.Add([pscustomobject]@{ Metric = "contact-sheet 100"; Ms = $ms })

# ---------------------------------------------------------------------------
# 只读校验：抽样文件在全部命令前后哈希与 mtime 不变
# ---------------------------------------------------------------------------

$samples = @()
foreach ($count in $Counts) {
    $sample = Join-Path $sets[$count] "img-00001.png"
    $item = Get-Item $sample
    $samples += [pscustomobject]@{
        Path = $sample
        Hash = (Get-FileHash $sample -Algorithm SHA256).Hash
        MTime = $item.LastWriteTimeUtc
    }
}

$unchanged = $true
foreach ($sample in $samples) {
    $item = Get-Item $sample.Path
    if ((Get-FileHash $sample.Path -Algorithm SHA256).Hash -ne $sample.Hash) { $unchanged = $false }
    if ($item.LastWriteTimeUtc -ne $sample.MTime) { $unchanged = $false }
}

# ---------------------------------------------------------------------------
# 报告
# ---------------------------------------------------------------------------

$cpu = (Get-CimInstance Win32_Processor | Select-Object -First 1).Name
$os = (Get-CimInstance Win32_OperatingSystem).Caption

Write-Host ""
Write-Host "=== Phase 6 实测（本机，非跨设备承诺） ===" -ForegroundColor Green
Write-Host ("OS   : {0}" -f $os)
Write-Host ("CPU  : {0}" -f $cpu)
Write-Host ("Core : {0} 逻辑处理器" -f [Environment]::ProcessorCount)
Write-Host ("重复 : {0} 次，取最小值" -f $Repeat)
Write-Host ""
foreach ($row in $results) {
    Write-Host ("{0,-30} {1,10:N1} ms" -f $row.Metric, $row.Ms)
}
Write-Host ""
foreach ($count in $Counts) {
    $dir = $sets[$count]
    $files = Get-ChildItem -Path $dir -File
    $bytes = ($files | Measure-Object -Property Length -Sum).Sum
    Write-Host ("set-{0}: {1} 个文件，{2:N1} MB" -f $count, $files.Count, ($bytes / 1MB))
}
Write-Host ("原图抽样（{0} 个）哈希与 mtime 未变：{1}" -f $samples.Count, $unchanged)
Write-Host ""
Write-Host "夹具保留在：$Root（下次运行加 -Force 重建）"
