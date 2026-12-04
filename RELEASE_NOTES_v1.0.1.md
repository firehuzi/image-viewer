# Image Viewer 1.0.1

Image Viewer 是 Micro Tools Lab（刃研社旗下）的 Windows 桌面图片浏览器，附独立 CLI 与 Agent Skill。桌面端与 CLI 共用同一个 Rust 核心；原始图片只读，不上传，不修改，不移动。

## 1.0.1 变更

- 修复 NSIS 与 MSI 共存时的安装目录继承问题。先安装任一包、再安装另一包时，两份安装不再共用主程序；交叉卸载也不会连带删除另一份。
- 修正 CLI `open` 对桌面主程序的定位：优先识别实际文件名 `image-viewer-desktop.exe`，并兼容 `%LOCALAPPDATA%\Image Viewer`、`%LOCALAPPDATA%\Programs\Image Viewer` 与 Program Files 布局。
- 完成冷启动、单实例转发、NSIS/MSI 安装、卸载、修复、升级与共存复测；CLI 与桌面版本均为 1.0.1。

## 下载资产

| 资产 | 用途 |
| --- | --- |
| `Image.Viewer_1.0.1_x64-setup.exe` | NSIS 安装包。按当前用户安装，普通使用优先选它。 |
| `Image.Viewer_1.0.1_x64_en-US.msi` | MSI 安装包。需要管理员权限，按机器安装。 |
| `image-viewer.exe` | 独立 CLI，不包含在桌面安装包内；把所在目录加入 `PATH` 后使用。 |
| `image-viewer-skill-1.0.1.zip` | Agent Skill，共 7 个文件，顶层目录为 `image-viewer/`。 |
| `SHA256SUMS.txt` | 三个构建产物与桌面主程序的 SHA-256 清单。 |

## 安装 Skill

将压缩包解到 Agent 的 skills 目录。以 Codex 的用户级目录为例：

```powershell
New-Item -ItemType Directory "$env:USERPROFILE\.codex\skills" -Force
Expand-Archive .\image-viewer-skill-1.0.1.zip -DestinationPath "$env:USERPROFILE\.codex\skills" -Force
```

解压后应存在 `$env:USERPROFILE\.codex\skills\image-viewer\SKILL.md`，并且 `image-viewer` 已在 `PATH` 中。

## 校验

```powershell
Get-FileHash ".\Image.Viewer_1.0.1_x64-setup.exe" -Algorithm SHA256
Get-FileHash ".\Image.Viewer_1.0.1_x64_en-US.msi" -Algorithm SHA256
Get-FileHash ".\image-viewer.exe" -Algorithm SHA256
Get-FileHash ".\image-viewer-skill-1.0.1.zip" -Algorithm SHA256
Get-FileHash ".\SHA256SUMS.txt" -Algorithm SHA256
```

| 资产 | SHA-256 |
| --- | --- |
| `Image.Viewer_1.0.1_x64-setup.exe` | `11b547373d3dbb6aba7622c7fd074ce9fa39d051801836b5405d00a273fc74cd` |
| `Image.Viewer_1.0.1_x64_en-US.msi` | `07c5b8a2258daa3cdf9a62d4a55583c2fb10eb94964657f8ecd1b3f0a0f48caa` |
| `image-viewer.exe` | `3b4a78008fb999d71270e56e4100ad72c2d97e054bc95108e5dbc77a8735b30f` |
| `image-viewer-skill-1.0.1.zip` | `0268e4167a07233744f0c76cffda27708828b20be1d75b4cf73660cbc107cf19` |
| `SHA256SUMS.txt` | `1a8c4f9721b5f602ca4e99e02b7d7551f2056fded6eb71c512ca7736585c0be6` |

## 已知限制

- 安装包未签名，Windows SmartScreen 可能显示“未知发布者”；请用上面的 SHA-256 校验文件。
- 界面语言不统一：桌面 UI 为中文（硬编码，不跟随系统语言），安装向导为英文，CLI 帮助与错误消息为英文。1.0.1 未做安装器中文化与界面双语。
- 当前只支持 Windows。实机验证环境为 Windows 11；机器需要 WebView2。
- 支持 JPEG/JPG、PNG、WebP 与 GIF；GIF 仅显示首帧，`animated` 字段标注 GIF 与 WebP。不支持 BMP、TIFF、RAW、PSD、AI、SVG 或视频。
- 不解析 EXIF，也不理解图片内容；它提供元数据、缩略图与联系表。
- 不跟随符号链接或 Windows junction；其他重解析点类型尚未逐一验证。
- NSIS 自定义安装目录不在 1.0.1 产品契约内。NSIS 卸载后可能保留 `HKCU\Software\Micro Tools Lab\Image Viewer` 的安装路径默认值和安装器语言；1.0.1 的 MSI 已不再读取该默认值。

完整测试、安全边界和验收记录见仓库中的 `TESTING.md`、`SECURITY.md` 与 `docs/ACCEPTANCE_INSTALL.md`。
