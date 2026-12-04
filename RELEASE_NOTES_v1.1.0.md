# Image Viewer 1.1.0

Image Viewer 是 Micro Tools Lab（刃研社旗下）的 Windows 桌面图片浏览器，附独立 CLI 与 Agent Skill。桌面端与 CLI 共用同一个 Rust 核心；原始图片只读，不上传，不修改，不移动。

## 1.1.0 变更

- 预览旋转（桌面独有）：预览中按 `Ctrl+]` 顺时针、`Ctrl+[` 逆时针，`R` 复位。只改变显示，不写副本、不改原图；切换图片时角度归零。
- 从剪贴板打开（桌面独有，仅 Windows）：工具栏「从剪贴板打开」或 `Ctrl+V` 导入剪贴板中的图片位图，直接进入预览。支持截图工具与浏览器复制的图片；焦点在输入框时 `Ctrl+V` 仍是普通文本粘贴。
- 剪贴板图片统一重编码为 PNG 后写入独立缓存（20 个 / 512 MiB，按最近使用淘汰）；「清理缓存」同时清理缩略图与剪贴板缓存。
- CLI、JSON 结构、退出码与 Agent Skill 均未变化；两项新能力不在 CLI 中提供。

## 下载资产

| 资产 | 用途 |
| --- | --- |
| `Image.Viewer_1.1.0_x64-setup.exe` | NSIS 安装包。按当前用户安装，普通使用优先选它。 |
| `Image.Viewer_1.1.0_x64_en-US.msi` | MSI 安装包。需要管理员权限，按机器安装。 |
| `image-viewer.exe` | 独立 CLI，不包含在桌面安装包内；把所在目录加入 `PATH` 后使用。 |
| `image-viewer-skill-1.1.0.zip` | Agent Skill，共 7 个文件，顶层目录为 `image-viewer/`。 |
| `SHA256SUMS.txt` | 安装包、桌面主程序、CLI 与 Skill ZIP 的 SHA-256 清单。 |

## 升级说明

- 安装器配置与 1.0.1 相同，已修复的 NSIS/MSI 共存目录继承问题继续有效。
- 1.1.0 本轮完成了未安装状态下的 NSIS 全新安装冒烟；未重跑 1.0.1 → 1.1.0 的 NSIS/MSI 跨版本升级。升级前建议保留旧安装包，确认新版本可用后再清理。
- 升级后确认应用版本为 1.1.0；缓存目录沿用原位置，剪贴板缓存为新增的 `cache\clipboard`。

## 安装 Skill

将压缩包解到 Agent 的 skills 目录。以 Codex 的用户级目录为例：

```powershell
New-Item -ItemType Directory "$env:USERPROFILE\.codex\skills" -Force
Expand-Archive .\image-viewer-skill-1.1.0.zip -DestinationPath "$env:USERPROFILE\.codex\skills" -Force
```

解压后应存在 `$env:USERPROFILE\.codex\skills\image-viewer\SKILL.md`，并且 `image-viewer` 已在 `PATH` 中。

## 校验

```powershell
Get-FileHash ".\Image.Viewer_1.1.0_x64-setup.exe" -Algorithm SHA256
Get-FileHash ".\Image.Viewer_1.1.0_x64_en-US.msi" -Algorithm SHA256
Get-FileHash ".\image-viewer.exe" -Algorithm SHA256
Get-FileHash ".\image-viewer-skill-1.1.0.zip" -Algorithm SHA256
```

各资产的 SHA-256 以同页 `SHA256SUMS.txt` 为准；清单在每次构建后用 `scripts\release-hashes.ps1` 生成。GitHub 会把资产名中的空格规范成点号，下载文件名可能显示为 `Image.Viewer_1.1.0_x64-setup.exe`。

## 已知限制

- 安装包未签名，Windows SmartScreen 可能显示“未知发布者”；请用 `SHA256SUMS.txt` 校验文件。
- 界面语言不统一：桌面 UI 为中文（硬编码，不跟随系统语言），安装向导为英文，CLI 帮助与错误消息为英文。1.1.0 未做安装器中文化与界面双语。
- 当前只支持 Windows。实机验证环境为 Windows 11；机器需要 WebView2。
- 支持 JPEG/JPG、PNG、WebP 与 GIF；GIF 仅显示首帧，`animated` 字段标注 GIF 与 WebP。不支持 BMP、TIFF、RAW、PSD、AI、SVG 或视频。
- 不解析 EXIF，也不理解图片内容；它提供元数据、缩略图与联系表。
- 不跟随符号链接或 Windows junction；其他重解析点类型尚未逐一验证。
- 从剪贴板打开只接受位图（`CF_PNG` / `CF_DIBV5` / `CF_DIB`），不支持在资源管理器复制文件产生的 `CF_HDROP`。
- 桌面独有能力（旋转、剪贴板）不在 CLI 与 Skill 中提供；macOS 未实现。
- NSIS 自定义安装目录不在产品契约内。NSIS 卸载后可能保留 `HKCU\Software\Micro Tools Lab\Image Viewer` 的安装路径默认值和安装器语言；MSI 已不再读取该默认值。

完整测试、安全边界和验收记录见仓库中的 `TESTING.md`、`SECURITY.md` 与 `docs/ACCEPTANCE_INSTALL.md`。
