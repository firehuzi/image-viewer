# 生成 §5.1 桌面手工冒烟清单用的夹具目录。
#
# 用法（在仓库根目录）：
#   powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1
#   powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1 -OutDir D:\tmp\iv-smoke -Force
#
# 生成的目录包含：JPG / PNG / WebP / GIF 各若干、不同尺寸（供排序筛选）、
# 中文与空格文件名、损坏文件、非图片文件、两个子目录（含空目录）、
# 100 张 bulk 图（供虚拟滚动）、一张 4000x3000 大图（供预览缩放）。
# 全部是合成图片；WebP 由本仓库 CLI 的 thumbnails 命令生成（会触发一次 cargo 构建）。

param(
    [string]$OutDir = (Join-Path $env:TEMP "image-viewer-smoke"),
    [switch]$Force
)

$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing

$repoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")

if (Test-Path $OutDir) {
    if (-not $Force) {
        Write-Host "目标目录已存在：$OutDir" -ForegroundColor Yellow
        Write-Host "加 -Force 重新生成（会删除该目录）。" -ForegroundColor Yellow
        exit 1
    }
    Remove-Item -Recurse -Force $OutDir
}
New-Item -ItemType Directory -Path $OutDir | Out-Null

function New-Bitmap {
    param([int]$Width, [int]$Height, [int]$Seed)
    $bmp = New-Object System.Drawing.Bitmap($Width, $Height)
    $g = [System.Drawing.Graphics]::FromImage($bmp)
    $hue = ($Seed * 47) % 360
    $c1 = [System.Drawing.Color]::FromArgb(255, [int](80 + ($Seed * 37) % 120), 90, [int](120 + ($Seed * 53) % 100))
    $c2 = [System.Drawing.Color]::FromArgb(255, [int](200 - ($Seed * 29) % 80), [int](140 + ($Seed * 41) % 90), 160)
    $rect = New-Object System.Drawing.Rectangle(0, 0, $Width, $Height)
    $brush = New-Object System.Drawing.Drawing2D.LinearGradientBrush(
        $rect, $c1, $c2, [System.Drawing.Drawing2D.LinearGradientMode]::ForwardDiagonal)
    $g.FillRectangle($brush, $rect)
    $penColor = [System.Drawing.Color]::FromArgb(180, 255, 255, 255)
    $pen = New-Object System.Drawing.Pen($penColor, [Math]::Max(2, $Width / 200))
    for ($i = 1; $i -le 5; $i++) {
        $x = $Width * $i / 6
        $g.DrawLine($pen, $x, 0, $x, $Height)
    }
    $brush.Dispose(); $pen.Dispose(); $g.Dispose()
    return $bmp
}

$sizes = @(
    @(640, 480), @(1024, 768), @(1600, 900), @(800, 1200),
    @(300, 300), @(1920, 1080), @(512, 512), @(1280, 720)
)

Write-Host "生成 PNG..."
for ($i = 0; $i -lt 24; $i++) {
    $s = $sizes[$i % $sizes.Count]
    $bmp = New-Bitmap -Width $s[0] -Height $s[1] -Seed $i
    $bmp.Save((Join-Path $OutDir ("png-{0:D2}-{1}x{2}.png" -f $i, $s[0], $s[1])),
        [System.Drawing.Imaging.ImageFormat]::Png)
    $bmp.Dispose()
}

Write-Host "生成 JPG..."
for ($i = 0; $i -lt 8; $i++) {
    $s = $sizes[($i + 3) % $sizes.Count]
    $bmp = New-Bitmap -Width $s[0] -Height $s[1] -Seed ($i + 100)
    $bmp.Save((Join-Path $OutDir ("jpg-{0:D2}.jpg" -f $i)),
        [System.Drawing.Imaging.ImageFormat]::Jpeg)
    $bmp.Dispose()
}

Write-Host "生成 GIF..."
for ($i = 0; $i -lt 6; $i++) {
    $bmp = New-Bitmap -Width 400 -Height 300 -Seed ($i + 200)
    $bmp.Save((Join-Path $OutDir ("gif-{0:D2}.gif" -f $i)),
        [System.Drawing.Imaging.ImageFormat]::Gif)
    $bmp.Dispose()
}

Write-Host "生成大图 4000x3000（预览缩放用）..."
$big = New-Bitmap -Width 4000 -Height 3000 -Seed 77
$big.Save((Join-Path $OutDir "big-4000x3000.jpg"), [System.Drawing.Imaging.ImageFormat]::Jpeg)
$big.Dispose()

Write-Host "生成 WebP（经 CLI thumbnails）..."
$webpSrc = Join-Path $env:TEMP ("iv-webp-src-" + [guid]::NewGuid().ToString("N"))
$webpOut = Join-Path $env:TEMP ("iv-webp-out-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $webpSrc, $webpOut | Out-Null
Get-ChildItem -Path $OutDir -Filter "png-*.png" | Select-Object -First 4 | ForEach-Object {
    Copy-Item $_.FullName (Join-Path $webpSrc $_.Name)
}
Push-Location $repoRoot
try {
    $cliJson = cargo run --quiet --bin image-viewer -- thumbnails $webpSrc --output $webpOut --size 512 --format webp 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host ($cliJson | Out-String) -ForegroundColor Red
        throw "CLI thumbnails 生成 WebP 失败（退出码 $LASTEXITCODE）"
    }
} finally {
    Pop-Location
}
$n = 0
Get-ChildItem -Path $webpOut -Filter "*.webp" | ForEach-Object {
    $n++
    Copy-Item $_.FullName (Join-Path $OutDir ("webp-{0:D2}.webp" -f ($n - 1)))
}
Remove-Item -Recurse -Force $webpSrc, $webpOut

Write-Host "生成中文/空格文件名、损坏文件、非图片文件..."
Copy-Item (Join-Path $OutDir "png-00-640x480.png") (Join-Path $OutDir "中文 名称 (1).png")
$allPng = Get-ChildItem -Path $OutDir -Filter "png-*.png" | Select-Object -First 1
$bytes = [System.IO.File]::ReadAllBytes($allPng.FullName)
$brokenLen = [int][Math]::Min(64, [int]($bytes.Length / 4))
$broken = New-Object byte[] $brokenLen
[Array]::Copy($bytes, $broken, $brokenLen)
[System.IO.File]::WriteAllBytes((Join-Path $OutDir "broken.jpg"), $broken)
Set-Content -Path (Join-Path $OutDir "not-an-image.jpg") -Value "this is not an image" -NoNewline
Set-Content -Path (Join-Path $OutDir "notes.txt") -Value "non-image file, must be ignored by the grid"

Write-Host "生成子目录..."
New-Item -ItemType Directory -Path (Join-Path $OutDir "子目录 A") | Out-Null
New-Item -ItemType Directory -Path (Join-Path $OutDir "sub B\更深一层") -Force | Out-Null
New-Item -ItemType Directory -Path (Join-Path $OutDir "空目录") | Out-Null
Copy-Item (Join-Path $OutDir "jpg-00.jpg") (Join-Path $OutDir "子目录 A\sub-img.jpg")
Copy-Item (Join-Path $OutDir "png-01-1024x768.png") (Join-Path $OutDir "sub B\更深一层\nested.png")

Write-Host "生成 100 张 bulk 图（虚拟滚动用）..."
$bulkSrc = Join-Path $OutDir "png-04-300x300.png"
if (-not (Test-Path $bulkSrc)) { $bulkSrc = (Get-ChildItem -Path $OutDir -Filter "png-*.png" | Select-Object -First 1).FullName }
for ($i = 1; $i -le 100; $i++) {
    Copy-Item $bulkSrc (Join-Path $OutDir ("bulk-{0:D3}.png" -f $i))
}

$count = (Get-ChildItem -Path $OutDir -File).Count
Write-Host ""
Write-Host "完成：$OutDir" -ForegroundColor Green
Write-Host ("根目录文件 {0} 个，子目录 {1} 个。" -f $count, (Get-ChildItem -Path $OutDir -Directory).Count)
Write-Host "在应用里打开该目录，按 HANDOFF §5.1 逐条核对。"
