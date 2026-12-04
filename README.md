# Image Viewer

A minimal image viewer for humans and agents.

Micro Tools Lab（刃研社旗下产品线）的 Windows 桌面图片浏览器，附独立 CLI 与 Agent Skill。桌面与 CLI 共用同一个 Rust 核心。

**一句话承诺：不修改、不移动、不上传任何原始图片；Desktop 与 CLI 对同一文件返回完全一致的格式与尺寸。**

**定位：** Browse Images. Understand Files. Work with Agents. 它不做图片编辑，不做图片管理，也不"理解"图片内容——内容理解交给具备视觉能力的 Agent 或模型。

---

## 当前状态（2026-12-05）

| 部分 | 状态 | 验证情况 |
| --- | --- | --- |
| Shared Core（Rust workspace，5 个 crate） | 完成 | `cargo test` 93 个通过 |
| CLI（六命令） | 完成 | 36 个黑盒测试通过；信封 / 退出码 / stdout 分离均有测试 |
| Desktop（Tauri 2 + React/TS） | 功能完成 | `npm run test` 54 个通过；`cargo test --lib` 12 个通过；`npm run build` 通过；手工冒烟 9/9（见 TESTING.md） |
| 桌面独有功能（预览旋转 / 从剪贴板打开） | 完成，随 1.1.0 发布 | 旋转 Vitest 19 条与手工 9 条（§5.15）；剪贴板 Rust 9 条、手工 8 条（§5.16）；CLI、JSON 与 Skill 均不受影响 |
| 桌面 / CLI 一致性 | 完成 | `src-tauri` parity 测试 3/3；`cargo tree -p image-viewer-cli` 无 tauri（CI 每次运行） |
| Agent Skill | 完成 | 7 个文件；契约自检 78/78；Codex 真实调用 2026-12-04 |
| 性能实测 | 完成 | 数字见 [TESTING.md](TESTING.md)，仅代表本机一次结果 |
| 安装包（NSIS / MSI） | 1.1.0 已发布 | [GitHub Release](https://github.com/firehuzi/image-viewer/releases/tag/v1.1.0) 已发布五个资产；1.1.0 通过一次全新 NSIS 安装，版本、旋转与剪贴板粘贴正确，跨版本升级未重跑（`TESTING.md` §2.2） |
| `open` 定位与单实例回归 | 通过 | 冷启动 0→1；运行中转发进程数保持 1；1.0.1 时 CLI 与安装版版本一致 |
| 打包版内存复核 | 通过（单次观察） | set-5000：初始 155 MB，20 屏峰值 201 MB，7 个进程 |
| 五份文档 | 完成 | 本文件与 ARCHITECTURE / CLI_REFERENCE / SECURITY / TESTING |
| 交付报告 | 完成 | [REPORT_V1.0.md](REPORT_V1.0.md)，按已完成 / 部分完成 / 未完成 / 未测试四分法 |

尚未完成与未测试的项目没有被标记为通过。完整清单见 [TESTING.md](TESTING.md) 的"已知缺口"。

---

## 支持格式

JPEG / JPG、PNG、WebP、GIF（仅首帧，`animated` 字段标注 GIF 与 WebP）。

不支持 BMP、TIFF、RAW、PSD、AI、SVG 与视频。格式始终按文件内容判定；扩展名只用于决定哪些文件进入候选。

---

## 安装

### 安装包

从 [GitHub Releases v1.1.0](https://github.com/firehuzi/image-viewer/releases/tag/v1.1.0) 下载：

| 资产 | 用途 |
| --- | --- |
| [Image Viewer 1.1.0 NSIS 安装包](https://github.com/firehuzi/image-viewer/releases/download/v1.1.0/Image.Viewer_1.1.0_x64-setup.exe) | 按当前用户安装，日常使用优先选择 |
| [Image Viewer 1.1.0 MSI](https://github.com/firehuzi/image-viewer/releases/download/v1.1.0/Image.Viewer_1.1.0_x64_en-US.msi) | 按机器安装，需要管理员权限 |
| [独立 CLI `image-viewer.exe`](https://github.com/firehuzi/image-viewer/releases/download/v1.1.0/image-viewer.exe) | 不包含在桌面安装包内，需单独放入 `PATH` |
| [Agent Skill](https://github.com/firehuzi/image-viewer/releases/download/v1.1.0/image-viewer-skill-1.1.0.zip) | 解压到 Agent 的 skills 目录 |
| [SHA-256 清单](https://github.com/firehuzi/image-viewer/releases/download/v1.1.0/SHA256SUMS.txt) | 校验构建产物 |

NSIS 安装包按 per-user 安装，本机实测位置是 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。CLI `open` 的定位候选已按这个实际文件名修正，同时保留 `Image Viewer.exe` 与 `%LOCALAPPDATA%\Programs\Image Viewer\` 作为兼容回退。回归结果：应用未运行时 `open` 冷启动 0→1；应用已运行时第二个实例转发后进程数仍为 1；1.1.0 已通过一次全新 NSIS 安装冒烟，版本、旋转与剪贴板粘贴均正确。

**1.0.1 已修复两包共存时的安装目录继承问题。** 1.0.0 时期实测：先装 NSIS 再装 MSI 时，MSI 会继承 NSIS 写入的用户目录、两包共用文件，卸载 NSIS 会连带删除 MSI 主程序（`TESTING.md` §5.8）。1.0.1 改用自定义 WiX 模板，不再读取 NSIS 的安装目录；复测确认先 NSIS 后 MSI 时 MSI 仍装到 `C:\Program Files\Image Viewer\`，卸载 NSIS 不影响 MSI 主程序，先 MSI 后 NSIS 也互不连带（§5.10）。1.1.0 沿用同一模板，安装器本身未改，因此只做一次安装冒烟，不重跑整套安装验收。

独立 CLI 可执行文件不包含在安装包内。Release 中提供预构建版本，也可从源码构建：

```text
target\release\image-viewer.exe
```

1.1.0 的 CLI 为 2,354,688 B；NSIS、MSI、桌面主程序、CLI 与 Skill ZIP 的大小与哈希以 Release 中的 `SHA256SUMS.txt` 和 `TESTING.md` §2.1 为准。1.0.0 与 1.0.1 包仅作历史记录。

安装包未签名（2026-12-04 决定暂缓，理由见 `HANDOFF.md` §8.1），Windows SmartScreen 可能提示"未知发布者"。每个发布用 `powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1` 生成 `SHA256SUMS.txt`；下载后用 `Get-FileHash <文件> -Algorithm SHA256` 对照。

**界面语言（1.1.0）：** 桌面界面为中文硬编码，不跟随系统语言；NSIS 安装向导默认英文（MSI 为 `en-US`）；CLI 的帮助与错误消息为英文。中文用户的实际组合是"英文向导 + 中文界面 + 英文 CLI"。安装器中文化与界面双语不在 1.1.0 范围，取舍见 `HANDOFF.md` §8.4。

### 从源码构建

前置条件：Windows 11（V1.0 仅支持 Windows）、WebView2（Win11 自带）、Rust 1.79+、Node.js 18 或更高（Vite 5 的最低要求；本项目实测 v24.15.0）、Visual Studio 2022 Build Tools（MSVC 工具链）。本项目实测环境为 rustc 1.100.1。

以下命令一行一条，均在仓库根目录执行：

```powershell
cargo build --release
cd apps\desktop
npm install
npm run build
npm run tauri build
```

只构建 CLI：

```powershell
cargo build --release
.\target\release\image-viewer.exe --version
```

开发模式启动桌面（依赖 Vite dev server，冷启动可能短暂白屏）：

```powershell
cd apps\desktop
npm run tauri dev
```

> 开发构建的 exe 依赖 5173 端口的 Vite dev server；打包版没有这个问题。

### 发布

发布物包括：桌面安装包（NSIS / MSI）、独立 CLI exe、`skills/image-viewer/` 目录与 Skill 压缩包。安装包通过 `npm run tauri build` 生成；CLI 通过 `cargo build --release` 生成；Skill 目录打包为 `image-viewer-skill-1.1.0.zip` 随 Release 分发。

版本号（当前 1.1.0，2026-12-05 由 1.0.1 升版，合并发布旋转与剪贴板）同时写在四处：

- 根 `Cargo.toml` 的 `workspace.package.version`
- `apps/desktop/package.json` 的 `version`
- `apps/desktop/src-tauri/tauri.conf.json` 的 `version`
- `apps/desktop/src-tauri/Cargo.toml` 的 `version`

发版前跑 `node scripts/check-versions.mjs`，四处不一致会退出 1；CI 的 `versions` 任务也调用它。CLI 测试用 `env!("CARGO_PKG_VERSION")` 断言 `--version`，无需随版本改测试。

---

## 快速开始

### CLI

```powershell
# 列出目录中的图片及元数据（默认 JSON，非递归）
.\target\release\image-viewer.exe scan "D:\Pictures"

# 单张图片的格式、尺寸、大小、mtime、animated
.\target\release\image-viewer.exe info "D:\Pictures\photo.jpg"

# 按格式与尺寸筛选（条件之间是 AND）
.\target\release\image-viewer.exe find "D:\Pictures" --format png --min-width 1920

# 批量生成缩略图（默认走共享缓存；--no-cache 旁路缓存）
.\target\release\image-viewer.exe thumbnails "D:\Pictures" --output "D:\thumbs" --size 256 --no-cache

# 生成联系表（单张输出图）
.\target\release\image-viewer.exe contact-sheet "D:\Pictures" --output "D:\sheet.jpg" --label

# 交给桌面应用显示
.\target\release\image-viewer.exe open "D:\Pictures\photo.jpg"
```

所有命令输出统一 JSON 信封；stdout 只放 JSON（`scan --format table` 除外），诊断只进 stderr。完整契约见 [CLI_REFERENCE.md](CLI_REFERENCE.md)。

### 桌面

打开文件夹后只浏览当前目录（不递归），左侧列出单层子文件夹，可进入或返回上一级。中间为虚拟滚动缩略图网格，右侧为信息面板（不含 EXIF），底部状态栏显示目录、数量与选中项。

排序支持文件名、修改时间、文件大小、宽度、高度，均可升降序。筛选支持格式、最小宽高、文件大小区间。缩略图三档尺寸。大图预览缩放 10%–800%，滚轮以鼠标位置为锚点。

快捷键：`←` / `→` 选择或切换上一张 / 下一张，`Enter` 或双击进大图，`Esc` 返回网格，`+` / `-` 缩放，`0` 适应窗口，`1` 原始尺寸，`I` 显示 / 隐藏信息面板。

1.1.0 新增两个桌面独有能力。预览旋转：`Ctrl+]` 顺时针、`Ctrl+[` 逆时针，`R` 复位；只改显示，不写副本、不改原图，切换图片时角度归零。从剪贴板打开：工具栏按钮或 `Ctrl+V` 把剪贴板中的图片位图（`CF_PNG` / `CF_DIBV5` / `CF_DIB`）直接送进预览；可编辑控件获得焦点时 `Ctrl+V` 仍是普通文本粘贴。两者都只在桌面版可用，CLI 与 Skill 不提供对应命令。

---

## Agent Skill

位置：`skills/image-viewer/`，包含 `SKILL.md`、3 个 references 与 3 个工作流示例。Skill 不含业务逻辑，只指导 Agent 调用 CLI 并解析 JSON。

安装前提是本机已有可执行的 `image-viewer`。Skill 的第一步固定为：

```bash
image-viewer --version
```

失败即报告"未安装"，不猜测路径。三个工作流：扫描目录、按尺寸 / 格式筛选、生成联系表。

参数、字段与错误码已与源码逐项核对；`scripts/verify-skill.ps1` 契约自检 78/78 通过；2026-12-04 已在 Codex 完成真实调用（`--version → scan → contact-sheet`，原图未变），记录见 [TESTING.md](TESTING.md) §9.2。

---

## 测试

```powershell
# 核心 + CLI
cargo test

# 桌面前端
cd apps\desktop
npm run test
npm run build

# 桌面与核心的一致性测试（独立 workspace）
cd src-tauri
cargo test --lib
```

当前基线：Rust 93 通过（2026-12-04），Vitest 54 通过（含旋转 19），`src-tauri` lib 12 通过（parity 3 + 剪贴板 9，2026-12-05）。测试环境、用例分布、手工冒烟清单与已知缺口见 [TESTING.md](TESTING.md)。

---

## 性能（实测，本机一次结果）

release 1.0.0，Ryzen 9 8945HX / 32 逻辑处理器 / Windows 11，每项 3 次取最小值。夹具为合成的 640×480 PNG：

| 指标 | 结果 |
| --- | --- |
| scan 100 / 1000 / 5000 | 15.2 ms / 61.2 ms / 258.2 ms |
| thumbnails 100，`--no-cache` | 235.3 ms |
| thumbnails 100，缓存未命中 | 342.0 ms |
| thumbnails 100，缓存命中 | 74.8 ms |
| contact-sheet 100 | 284.0 ms |

这些数字不代表跨设备承诺；5000 张扫描时夹具在系统缓存中，属乐观值。打包版桌面内存单次复核：set-5000 初始约 155 MB，滚动约 20 屏峰值约 201 MB，应用与 WebView2 共 7 个进程；未做 WebView2 heap snapshot。

---

## 隐私与安全

本地处理，不上传图片，不调用云端存储或外部 AI API。不解析 EXIF，因此没有 GPS、相机或拍摄时间泄露。代码中没有写原图的路径：`scan` / `info` / `find` 不产生文件，`open` 只启动桌面应用（桌面渲染缩略图时可能写缓存），`thumbnails` / `contact-sheet` 只写用户指定的输出路径，且拒绝覆盖原图。

不跟随符号链接与 Windows junction（其他重解析点类型未逐一验证）。解码不可信图片有字节数、像素数、单边尺寸与超时限制，超限文件在进入解码器之前被拒绝。缩略图缓存只写成功项，可清理，缓存文件与原图可区分。

完整规则与边界见 [SECURITY.md](SECURITY.md)。

---

## 文档

| 文件 | 内容 |
| --- | --- |
| [ARCHITECTURE.md](ARCHITECTURE.md) | 模块边界、依赖规则、数据流、关键设计取舍 |
| [CLI_REFERENCE.md](CLI_REFERENCE.md) | 命令、参数、JSON 结构、错误码、退出码、环境变量 |
| [SECURITY.md](SECURITY.md) | 只读原则、路径与链接、解码限制、缓存、桌面攻击面 |
| [TESTING.md](TESTING.md) | 测试环境、用例、实测结果、手工清单、已知缺口 |
| [REPORT_V1.0.md](REPORT_V1.0.md) | 交付报告：交付物、依赖、测试、性能、安装包、四分法问题清单 |
| [RELEASE_NOTES_v1.1.0.md](RELEASE_NOTES_v1.1.0.md) | 1.1.0 下载资产、新增能力、升级说明与已知限制 |
| [RELEASE_NOTES_v1.0.1.md](RELEASE_NOTES_v1.0.1.md) | 1.0.1 下载资产、哈希与已知限制（历史） |
| [docs/SPEC_V1.1.md](docs/SPEC_V1.1.md) | 基础产品规格与开发任务书（唯一实现依据） |
| [docs/SPEC_V1.2.md](docs/SPEC_V1.2.md) | 1.1.0 功能规格：预览旋转与从剪贴板打开 |

---

## 已知限制

仍不做：图片编辑、另存旋转副本、主题切换、EXIF 解析、多级目录树、桌面端递归浏览、联系表分页。macOS 未实现。桌面 UI 自动化 E2E 不在当前范围。

从剪贴板打开只接受位图格式（`CF_PNG` / `CF_DIBV5` / `CF_DIB`），不支持"在资源管理器复制文件"产生的 `CF_HDROP`；这是 1.1.0 的明确取舍。剪贴板图片会重编码成 PNG 写入 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\clipboard`（可用 `IMAGE_VIEWER_CACHE_DIR` 覆盖），按 20 个 / 512 MiB 保留，`clear_cache` 一并清理；文件名时间戳使用 UTC。解码沿用 `docs/SPEC_V1.1.md` §8 的字节数、像素数与单边限制，超限在解码前拒绝。

`thumbnails` 默认写入用户缓存，批量生成会填充 1 GiB LRU；需要干净输出时使用 `--no-cache`。预览通过全量字节的 data URL 传给 WebView，在大图（但在解码限制内）时 IPC 偏重。

产品线目录用的 `tool.json` 已更新为 `1.1.0 / released`；`repo` 字段指向公开仓库 `https://github.com/firehuzi/image-viewer`。

---

## 许可证

MIT，见仓库根目录的 `LICENSE`（Copyright (c) 2026 刃研社）。
