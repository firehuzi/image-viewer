# Image Viewer V1.0 Development Report

**日期：** 2026-12-03
**产品：** Image Viewer
**产品线：** Micro Tools Lab（刃研社旗下）
**版本：** 1.0.0
**平台：** Windows（macOS 未实现）
**仓库：** `D:\Projects\MicroToolsLab\image-viewer`

---

## 0. 结论摘要

V1.0 的核心功能、测试、文档、安装包与 `open` 回归均已完成；NSIS 包已在本机安装并启动，CLI 与安装版版本一致为 1.0.0。`open` 的桌面 exe 定位按实际安装结果修正后通过冷启动与单实例转发。

仍存在的关键缺口：升级、卸载、MSI 安装未测试；代码签名未配置。GitHub 私有仓库已建立，首次 GitHub Actions 运行中 `rust` / `frontend` / `versions` 三个 job 全部成功（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041)）。`info` / `open` 的相对路径输出已改为先 `std::path::absolute`，新增 3 个 CLI 用例，2026-12-04 在宿主机 `cargo test` 实测 93/93 通过。`LICENSE`、`tool.json`（1.0.0 / released，`repo` 已填）、版本一致性脚本与 CI 已补齐。以上未完成项均未被标为通过。

| 交付门槛 | 结果 |
| --- | --- |
| Shared Core + CLI + Desktop | 完成 |
| 自动化测试 | Rust 93 / Vitest 44 / parity 3，通过 |
| 手工冒烟 | 9/9 通过 |
| 性能实测 | 完成，单机结果 |
| 安装包 | NSIS / MSI 已生成 |
| NSIS 安装与启动 | 通过 |
| `open` 冷启动与单实例转发 | 通过 |
| 打包版内存复核 | 单次观察：155 MB → 201 MB / 7 进程 |
| 五份文档 | 完成 |
| Agent Skill 全链路 | 通过（契约自检 78/78；Codex 真实调用 2026-12-04） |
| 升级 / 卸载 / MSI 安装 | **未测试** |

---

## 1. 交付物

| 交付物 | 路径 | 状态 |
| --- | --- | --- |
| 桌面安装包（NSIS） | `apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe` | 已生成并安装 |
| 桌面安装包（MSI） | `apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi` | 已生成，未安装 |
| 桌面可执行文件 | `apps\desktop\src-tauri\target\release\image-viewer-desktop.exe` | 已生成 |
| CLI 可执行文件 | `target\release\image-viewer.exe` | 已生成，独立分发 |
| Agent Skill | `skills\image-viewer\`（7 个文件，816 行） | 完成：契约自检 78/78；Codex 真实调用 2026-12-04 |
| 文档 | 根目录 5 份 + `docs\SPEC_V1.1.md` | 完成 |

安装后的实际路径：`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。安装版 `ProductVersion` 为 `1.0.0`。

---

## 2. 已完成功能

### 2.1 Shared Core

Rust workspace，5 个 crate：`image-core`、`image-scanner`、`thumbnail-engine`、`sheet-engine`、`cli`。桌面与 CLI 共用同一套扫描、头部解析、缩略图与限制逻辑。

- 格式：JPEG / PNG / WebP / GIF，按文件内容判定，扩展名只用于筛选候选。
- 头部解析：JPEG SOF、PNG IHDR、GIF 逻辑屏幕描述符、WebP VP8X / VP8 / VP8L。
- 资源限制：文件字节、像素总数、单边尺寸、解码超时；默认值与硬上限按 SPEC §8。
- 扫描：单层 / 递归、扩展名过滤、`max-files` / `max-depth`、链接与 junction 跳过、相对路径正斜杠。
- 缩略图：等比缩放、JPEG / PNG / WebP 编码、磁盘缓存、LRU、`--no-cache`。
- 联系表：白底等宽网格、自动列数、标签字体回退、失败项留空。
- 只读：没有写原图的代码路径；输出冲突有显式检查。

### 2.2 CLI

六个命令全部可用：`scan`、`info`、`find`、`thumbnails`、`contact-sheet`、`open`。统一 JSON 信封、退出码 0/1/2/3、stdout/stderr 分离、`--verbose` / `--quiet`、`--help` / `--version`。

`open` 的定位顺序已按实际安装结果修正：每个候选目录依次查找 `image-viewer-desktop.exe` 与 `Image Viewer.exe`，优先 `%LOCALAPPDATA%\Image Viewer`，其次 `%LOCALAPPDATA%\Programs\Image Viewer`，再其次 Program Files。

### 2.3 Desktop

Tauri 2 + React/TS。已实现：打开文件夹、单层子目录进出、虚拟滚动网格、三档缩略图尺寸、5 种排序 + 升降序、格式/最小宽高/大小筛选、大图预览（10%–800%，鼠标锚点缩放）、信息面板（无 EXIF）、快捷键、浅深色跟随系统、清理缓存。

打包版已安装并启动；冷启动与单实例转发回归通过。`open` 第二次调用时窗口置前并切到 `jpg-00.jpg`（用户目测确认）。

### 2.4 Agent Skill

`skills/image-viewer/` 共 7 个文件、816 行：`SKILL.md`、3 个 references、3 个 examples。参数、JSON 字段、错误码已与源码逐项机械核对；首个步骤固定为 `image-viewer --version`。2026-12-04 新增 `scripts/verify-skill.ps1`，对六个命令的 JSON 结构、退出码、partial/truncated 语义与只读行为做契约自检，宿主机 `ALL PASS (78/78)`。

2026-12-04 同一台机器上由 Codex 完成真实调用（Skill 装于 `C:\Users\xheih\.codex\skills\image-viewer`，CLI 装于 `C:\Users\xheih\.cargo\bin\image-viewer.exe`）：`--version` → `scan` → `contact-sheet`，单层扫出 145 张（PNG 126 / JPEG 9 / GIF 6 / WebP 4，`partial` 因 `not-an-image.jpg`），联系表含 144 张（`broken.jpg` 解码失败），原目录 149 个文件前后 SHA-256 与 mtime 未变；Agent 未加 `--recursive`、未调用 `open`、未描述画面内容。

---

## 3. 架构

模块边界、依赖方向与数据流见 [ARCHITECTURE.md](ARCHITECTURE.md)。核心约束：

- `image-core` 是叶子，只依赖标准库。
- `cli` 单向依赖四个核心 crate；`cargo tree -p image-viewer-cli` 手跑无 tauri。
- `apps/desktop/src-tauri` 是独立 workspace，被根 workspace `exclude`；根 `cargo test` 永不编译 Tauri。
- 桌面通过 7 个 Tauri command 调用共享 crate，没有第二套扫描/解码/缩略图实现。
- 桌面未使用 `sheet-engine`：联系表在 V1.0 是 CLI 能力。

---

## 4. 依赖清单

### 4.1 Rust

| Crate | 主要依赖 |
| --- | --- |
| `image-core` | 仅标准库 |
| `image-scanner` | `image-core` |
| `thumbnail-engine` | `image-core`、`image` 0.25.10、`sha2` 0.10 |
| `sheet-engine` | `image-core`、`thumbnail-engine`、`image` 0.25.10、`ab_glyph` 0.2 |
| `image-viewer-cli` | 四个核心 crate、`clap` 4、`serde` 1、`serde_json` 1 |
| `image-viewer-desktop` | 上述三个核心 crate、`tauri` 2.13.0、`tauri-plugin-dialog` 2.9.0、`tauri-plugin-single-instance` 2.5.5、`base64` 0.22、`serde` / `serde_json` |

`tauri-build` 2.8.0。构建日志中出现的 `tauri-plugin-fs` 是 `tauri-plugin-dialog` 的传递依赖；应用未调用其 `init()`，capabilities 也未授予 `fs:*` 权限。

### 4.2 前端

`react` / `react-dom` 18.3.1、`@tauri-apps/api` 2.13.0、`@tauri-apps/plugin-dialog` 2.9.0、`@tauri-apps/cli` 2.13.0；构建与测试使用 Vite 5.4.21、TypeScript 5.9.3、Vitest 2.1.9。

### 4.3 工具链

rustc / cargo 1.100.1（`x86_64-pc-windows-msvc`）、Node.js v24.15.0、npm 11.12.1、Visual Studio 2022 Build Tools、WebView2（Windows 11 自带）。

---

## 5. 命令列表

```text
image-viewer scan <path> [--recursive] [--format json|table] [--max-files N] [--max-depth N] [--extensions ...]
image-viewer info <file>
image-viewer find <path> [--recursive] [--format png,jpeg] [--min-width N] [--max-width N]
                         [--min-height N] [--max-height N] [--min-size BYTES] [--max-size BYTES]
                         [--max-files N] [--max-depth N] [--extensions ...]
image-viewer thumbnails <path> --output <dir> [--size N] [--format jpg|png|webp] [--recursive] [--no-cache]
image-viewer contact-sheet <path> --output <file> [--columns N] [--thumb-size N] [--label] [--recursive] [--max-images N]
image-viewer open <file>
```

构建与测试：

```powershell
cargo test
cargo build --release
cd apps\desktop
npm run test
npm run build
npm run tauri build
cd src-tauri
cargo test --lib
```

完整参数、默认值、JSON 结构与错误码见 [CLI_REFERENCE.md](CLI_REFERENCE.md)。

---

## 6. Agent Skill 结构

```text
skills/image-viewer/
├── SKILL.md
├── references/
│   ├── cli.md
│   ├── json-schema.md
│   └── security.md
└── examples/
    ├── scan-directory.md
    ├── find-images.md
    └── contact-sheet.md
```

三个工作流：扫描目录、按尺寸/格式筛选、生成联系表。Skill 只调用 CLI，不重新实现扫描或解码。

---

## 7. 测试结果

| 套件 | 数量 | 结果 | 说明 |
| --- | --- | --- | --- |
| `cargo test` | 93 | 通过 | 2026-12-04 宿主机重跑，含新增 3 个路径用例 |
| Vitest | 44 | 通过 | 2026-12-03 宿主机记录，本次未重跑 |
| parity `cargo test --lib` | 3 | 通过 | 2026-12-03 宿主机记录；桌面代码未改动 |
| `npm run build` | — | 通过 | `tsc --noEmit && vite build` |
| 桌面手工冒烟 | 9/9 | 通过 | 目测，非自动化 E2E |
| 打包 | — | 通过 | NSIS + MSI |
| NSIS 安装 / 启动 | — | 通过 | per-user |
| `open` 冷启动 | — | 通过 | 进程数 0→1，JSON success |
| `open` 单实例转发 | — | 通过 | 进程数保持 1，窗口置前，切到目标图 |
| 版本一致性 | — | 通过 | CLI 与安装版均为 1.0.0 |

测试明细与用例分布见 [TESTING.md](TESTING.md)。

---

## 8. 性能实测

release 1.0.0，Ryzen 9 8945HX / 32 逻辑处理器 / Windows 11，每项 3 次取最小值。夹具为合成的 640×480 PNG：

| 指标 | 结果 |
| --- | --- |
| scan 100 | 15.2 ms |
| scan 1000 | 61.2 ms |
| scan 5000 | 258.2 ms（夹具在系统缓存中，乐观值） |
| thumbnails 100，`--no-cache` | 235.3 ms |
| thumbnails 100，缓存未命中 | 342.0 ms |
| thumbnails 100，缓存命中 | 74.8 ms |
| contact-sheet 100 | 284.0 ms |

桌面内存：

- dev 构建：`set-5000` 滚动前约 155 MB，峰值约 700 MB；峰值来源未定位。
- 打包版单次复核：同一 `set-5000`，初始约 155 MB，滚动约 20 屏峰值约 201 MB，应用与 WebView2 共 7 个进程；用户未报告卡顿。
- 打包版没有复现 dev 的 700 MB，但构建类型与测量方式未必一致，未做逐项对照，也没有 WebView2 heap snapshot。

只读校验：性能脚本在全部命令前后抽样 3 个原图，SHA-256 与 mtime 均未变化。

性能数字只代表本机、当次环境，不是跨设备承诺。

---

## 9. 安全检查

详见 [SECURITY.md](SECURITY.md)。V1.0 已实现：

- 不修改、不移动、不上传原图；代码中没有写原图的路径。
- `thumbnails` / `contact-sheet` 只写指定输出；拒绝输出等于输入目录或原图。
- 不跟随符号链接与 Windows junction；其他 reparse point 类型未验证。
- 解码限制在进入解码器之前生效：文件字节、像素总数、单边尺寸；缩略图解码有超时与结果丢弃。
- 缓存只写成功项，先写 `.tmp` 再 rename，命中时重新校验；默认 1 GiB LRU。
- 不解析 EXIF，不访问网络，无遥测。
- Tauri 仅 7 个 command；capabilities 只有 `core:default` 与 `dialog:default`。
- `tauri-plugin-fs` 仅是 dialog 的传递依赖，未初始化、无 `fs:*` 权限。
- `csp` 为 `null`；未做 CSP 加固评估。
- 安装包未做代码签名。

---

## 10. 安装包信息

| 产物 | 大小 | SHA-256 |
| --- | --- | --- |
| NSIS `Image Viewer_1.0.0_x64-setup.exe` | 2,555,562 B（2.44 MiB） | `adf3379fae0f47ea68e57e98e97ee86bb4bd216ff8feed3b6e69ec995b7375c4` |
| MSI `Image Viewer_1.0.0_x64_en-US.msi` | 3,776,512 B（3.60 MiB） | `9da18b60eb35b4eca8adca0f3b497d4874f617f830fccb50e273246d0d611c1c` |
| CLI `image-viewer.exe` | 2,353,664 B（2.24 MiB） | `6145d214e7b7e35c81fdfc8943e583f51c8e7461d62394bcfee739f3ae8d03ad` |

桌面 exe 大小 11,162,112 B（10.64 MiB）。CLI 哈希是修正 `open` 定位后重新构建的版本；NSIS / MSI 仍是 18:27 的桌面构建，桌面代码未改动。2026-12-04 的 `info` / `open` 路径修复未重新构建 release 产物，上表是 2026-12-03 的构建结果。

已安装：NSIS，per-user，实际路径 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。MSI 未安装。升级、卸载、开始菜单快捷方式、SmartScreen 提示、安装目录写权限均未测试。

---

## 11. 已知问题（四分法）

### 已完成

- 5 个 Rust crate、六个 CLI 命令、桌面主要功能。
- Rust 93 测试（2026-12-04 宿主机实测）、Vitest 44、parity 3、`npm run build`、手工冒烟 9/9。
- 五份文档。
- 性能实测与只读抽样。
- NSIS / MSI 构建；NSIS 安装与启动。
- `open` 冷启动、单实例转发、窗口置前与切图回归。
- `resolve_desktop_exe` 按实际安装文件名修正。
- CLI 与安装版版本 1.0.0。
- 打包版内存单次复核（155 → 201 MB / 7 进程）。
- `info` / `open` 路径绝对化：改为先 `std::path::absolute`，新增 3 个 CLI 用例，`cargo test` 93/93 通过。
- LICENSE（MIT，Copyright (c) 2026 刃研社）。
- `tool.json` 更新为 `1.0.0 / released`，`entry.desktop` 改为 `image-viewer-desktop.exe`。
- `scripts/check-versions.mjs`：四处版本一致性校验，本地跑通（一致与不一致两种输入）。
- GitHub 私有仓库 `https://github.com/firehuzi/image-viewer` 已建立并推送 `main`；CI 多轮全绿（run #1–#4、#6，见 `TESTING.md` §9.1）。
- Agent Skill：契约自检 78/78；Codex 真实调用通过原图未变（2026-12-04）。

### 部分完成

- 权限处理：CLI 有一次手工记录；桌面无权限目录未实测，无自动化。
- 性能：单机、系统缓存偏乐观；无跨设备、冷磁盘、长时间测试。
- 内存：一次目测，无 heap snapshot、无重复测量。
- 安装生命周期：安装、启动、`open` 通过；升级、卸载、MSI 安装未测。

### 未完成

- 安装包代码签名未配置。
- macOS 未实现（V1.0 范围外）。

### 未测试

- 桌面 UI 自动化 E2E（V1.0 明确不在范围）。
- 升级安装、卸载、MSI 安装、开始菜单快捷方式、SmartScreen 行为、安装目录 ACL。
- 权限拒绝的自动化测试；桌面无权限目录。
- WebView2 heap snapshot。
- 其他 reparse point 类型（OneDrive 等云端占位文件）。
- 跨设备性能与冷缓存性能。
- `csp = null` 的安全加固评估。

---

## 12. 后续建议

1. git / GitHub 准备工作已完成：私有仓库已创建、`tool.json.repo` 已填写，首次 CI 的 `rust` / `frontend` / `versions` 三个任务均通过（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041)）；后续推送继续以 Actions 结果为准。
2. Skill 已完成一次真实调用（scan / contact-sheet）；如需更完整覆盖，可补 `find` / `thumbnails` 与异常路径的真实调用记录。
3. 补安装生命周期测试：升级、卸载、MSI 安装；再决定是否做代码签名。
4. 若后续再出现内存增长，做 WebView2 heap snapshot；预览的大文件 IPC 可考虑改 asset 协议。
5. 权限拒绝加自动化用例（构造受限目录或使用测试账号）。
6. macOS 留到后续版本，不在 V1.0 内承诺。

---

## 13. 验证命令

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri

cd apps\desktop
npm run test
npm run build

cd src-tauri
cargo test --lib

cd D:\Projects\MicroToolsLab\image-viewer
.\target\release\image-viewer.exe open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
.\target\release\image-viewer.exe --version
```
