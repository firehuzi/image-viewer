# Image Viewer V1.0 Development Report

**日期：** 2026-12-04
**产品：** Image Viewer
**产品线：** Micro Tools Lab（刃研社旗下）
**版本：** 1.0.1
**平台：** Windows（macOS 未实现）
**仓库：** `D:\Projects\MicroToolsLab\image-viewer`

---

## 0. 结论摘要

V1.0 的核心功能、测试、文档、安装包与 `open` 回归均已完成；1.0.1 安装包已在本机完成安装、卸载、修复、升级与共存 A/B 复测，CLI 与安装版版本一致为 1.0.1。`open` 的桌面 exe 定位按实际安装结果修正后通过冷启动与单实例转发。

共存问题已在 1.0.1 上修复并复测：先 NSIS 后 MSI 时 MSI 仍装到 `C:\Program Files\Image Viewer\`，卸载 NSIS 不改变 MSI 主程序哈希；先 MSI 后 NSIS 时交叉卸载无连带删除（`TESTING.md` §5.10；修复前 1.0.0 的两轮见 §5.8–§5.9）。安装包未签名（2026-12-04 决定暂缓，发布附 `SHA256SUMS.txt`）。GitHub 仓库已建立并转为公开，首次 GitHub Actions 运行中 `rust` / `frontend` / `versions` 三个 job 全部成功（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041)）；1.0.1 提交 `4178eb1` 触发的 [run #8](https://github.com/firehuzi/image-viewer/actions/runs/47310637717) 同样三个 job 全绿。`info` / `open` 的相对路径输出已改为先 `std::path::absolute`，新增 3 个 CLI 用例，在宿主机 `cargo test` 实测 93/93 通过。`LICENSE`、`tool.json`（1.0.1 / released，`repo` 已填）、版本一致性脚本与 CI 已补齐。以上未完成项均未被标为通过。

[`v1.0.1` 公开 Release](https://github.com/firehuzi/image-viewer/releases/tag/v1.0.1) 已发布，包含 NSIS、MSI、独立 CLI、Agent Skill ZIP 与 SHA-256 清单五个资产；Release notes 记录安装、校验、Skill 安装和已知限制。

| 交付门槛 | 结果 |
| --- | --- |
| Shared Core + CLI + Desktop | 完成 |
| 自动化测试 | Rust 93 / Vitest 44 / parity 3，通过 |
| 手工冒烟 | 9/9 通过 |
| 性能实测 | 完成，单机结果 |
| 安装包 | NSIS / MSI 1.0.1 已生成 |
| NSIS 安装与启动 | 通过 |
| `open` 冷启动与单实例转发 | 通过 |
| 打包版内存复核 | 单次观察：155 MB → 201 MB / 7 进程 |
| 五份文档 | 完成 |
| Agent Skill 全链路 | 通过（契约自检 78/78；Codex 真实调用 2026-12-04） |
| 卸载（NSIS / MSI） | 通过（2026-12-04） |
| MSI 修复 | 通过（2026-12-04，含缺失文件补回） |
| MSI 升级（1.0.0→1.0.1） | 通过（2026-12-04） |
| 共存 | 通过（1.0.1，2026-12-04）：A/B 复测均通过；修复前 1.0.0 的顺序风险记录在 §5.8–§5.9，修复见 §5.10 |

---

## 1. 交付物

| 交付物 | 路径 | 状态 |
| --- | --- | --- |
| 桌面安装包（NSIS） | `apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe` | 已生成并完成安装 / 卸载 / 共存复测 |
| 桌面安装包（MSI） | `apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.1_x64_en-US.msi` | 已生成；已安装、卸载、修复与升级 |
| 桌面可执行文件 | `apps\desktop\src-tauri\target\release\image-viewer-desktop.exe` | 已生成 |
| CLI 可执行文件 | `target\release\image-viewer.exe` | 已生成，独立分发 |
| Agent Skill | `skills\image-viewer\`（7 个文件，816 行） | 完成：契约自检 78/78；Codex 真实调用 2026-12-04 |
| 文档 | 根目录 5 份 + `docs\SPEC_V1.1.md` | 完成 |

安装后的实际路径：NSIS 为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`，MSI 为 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`。安装版 `ProductVersion` 为 `1.0.1`。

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
| parity `cargo test --lib` | 3 | 通过 | 2026-12-04 1.0.1 构建后 |
| `npm run build` | — | 通过 | `tsc --noEmit && vite build` |
| 桌面手工冒烟 | 9/9 | 通过 | 目测，非自动化 E2E |
| 打包 | — | 通过 | NSIS + MSI |
| NSIS 安装 / 启动 | — | 通过 | per-user |
| `open` 冷启动 | — | 通过 | 进程数 0→1，JSON success |
| `open` 单实例转发 | — | 通过 | 进程数保持 1，窗口置前，切到目标图 |
| 版本一致性 | — | 通过 | CLI 与安装版均为 1.0.1 |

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
- 安装包未做代码签名（2026-12-04 决定暂缓；发布附 `SHA256SUMS.txt` 供校验）。

---

## 10. 安装包信息

| 产物 | 大小 | SHA-256 |
| --- | --- | --- |
| NSIS `Image Viewer_1.0.1_x64-setup.exe` | 2,552,728 B（2.43 MiB） | `11b547373d3dbb6aba7622c7fd074ce9fa39d051801836b5405d00a273fc74cd` |
| MSI `Image Viewer_1.0.1_x64_en-US.msi` | 3,776,512 B（3.60 MiB） | `07c5b8a2258daa3cdf9a62d4a55583c2fb10eb94964657f8ecd1b3f0a0f48caa` |
| 桌面 exe `image-viewer-desktop.exe` | 11,162,112 B（10.64 MiB） | `c169ea173accabb33232e1df3d6805d12c730071d6d0f01170b04f5ecfc8b6af` |
| CLI `image-viewer.exe` | 2,354,688 B（2.25 MiB） | `3b4a78008fb999d71270e56e4100ad72c2d97e054bc95108e5dbc77a8735b30f` |

以上为 2026-12-04 的 1.0.1 构建，`SHA256SUMS.txt` 与四条哈希逐条一致。本构建 MSI 的 ProductCode 为 `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`。2026-12-03 的 1.0.0 包仍留在 bundle 目录，仅作历史记录。

安装状态（2026-12-04）：NSIS（per-user，`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`）与 MSI（per-machine，装到 `C:\Program Files\Image Viewer`）均完成安装与卸载；MSI 修复 `/fvomus` 走通（同版本文件不重写；改名后重跑可补回主程序）；1.0.1 覆盖 1.0.0 升级通过。修复版 1.0.1 复跑共存 A/B：先 NSIS 后 MSI 时 MSI 的 `INSTALLDIR` 为 Program Files、卸载 NSIS 后主程序哈希不变；先 MSI 后 NSIS 交叉卸载无连带删除；清场后目录、ARP、注册表键、快捷方式与进程均为空，缓存保留 6,065 文件 / 28.8 MB（`TESTING.md` §5.10）。SmartScreen 提示仍未测试。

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
- CLI 与安装版版本 1.0.1。
- 打包版内存单次复核（155 → 201 MB / 7 进程）。
- `info` / `open` 路径绝对化：改为先 `std::path::absolute`，新增 3 个 CLI 用例，`cargo test` 93/93 通过。
- LICENSE（MIT，Copyright (c) 2026 刃研社）。
- `tool.json` 更新为 `1.0.1 / released`，`entry.desktop` 为 `image-viewer-desktop.exe`。
- `scripts/check-versions.mjs`：四处版本一致性校验，本地跑通（一致与不一致两种输入）。
- GitHub 公开仓库 `https://github.com/firehuzi/image-viewer` 已建立并推送 `main`；CI 多轮全绿（最近登记 run #11，见 `TESTING.md` §9.1）。
- Agent Skill：契约自检 78/78；Codex 真实调用通过原图未变（2026-12-04）。

### 部分完成

- 权限处理：CLI 有一次手工记录；桌面无权限目录未实测，无自动化。
- 性能：单机、系统缓存偏乐观；无跨设备、冷磁盘、长时间测试。
- 内存：一次目测，无 heap snapshot、无重复测量。
- 安装生命周期：NSIS 与 MSI 的安装、卸载、`open` 回归通过，MSI 修复与 1.0.1 升级通过；修复前 1.0.0 的共存 A/B 两轮已记录（`TESTING.md` §5.8–§5.9），1.0.1 修复版 A/B 复测通过（§5.10）；SmartScreen / UAC / 向导、运行中卸载两轮与多用户主路径已记录（§5.11–§5.13）。K3 的 UAC 文案与取消分支已决定不再补测（2026-12-04，交互证据记为跳过）；跨用户卸载的 ARP 时点已于同日用管理员账户单机流程补采样（`TESTING.md` §5.13），多用户流程本身未重跑。M2 中文/空格路径、M4 完全离线安装、M5 向导取消、J1 三种启动与 J2 文件关联均已通过（§5.14）；M4 只测到应用进程出现，窗口可交互时间未测量；M1 因占满系统盘风险跳过。

### 未完成

- 安装包未签名：暂缓（证书成本；EV 自 2024 年起不再自动通过 SmartScreen）。发布以 `SHA256SUMS.txt` 提供完整性校验。
- macOS 未实现（V1.0 范围外）。

### 未测试

- 桌面 UI 自动化 E2E（V1.0 明确不在范围）。
- `/D` 自定义目录；K3 的 UAC 提示文字与取消分支（已决定跳过，不再补测）。
- M1 磁盘空间不足（已决定跳过）：人为占满系统盘的风险高于收益，安装器不预检空间，包体约 3.8 MB。
- 权限拒绝的自动化测试；桌面无权限目录。
- WebView2 heap snapshot。
- 其他 reparse point 类型（OneDrive 等云端占位文件）。
- 跨设备性能与冷缓存性能。
- `csp = null` 的安全加固评估。

---

## 12. 后续建议

1. git / GitHub 准备工作已完成：GitHub 仓库已创建并转为公开、`tool.json.repo` 已填写，首次 CI 的 `rust` / `frontend` / `versions` 三个任务均通过（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041)）；后续推送继续以 Actions 结果为准。
2. Skill 已完成一次真实调用（scan / contact-sheet）；如需更完整覆盖，可补 `find` / `thumbnails` 与异常路径的真实调用记录。
3. 补 SmartScreen 观察。共存问题已在 1.0.1 修复并复跑 A/B 通过（`TESTING.md` §5.10）：先 NSIS 后 MSI 时 MSI 仍装到 Program Files、卸载 NSIS 不动 MSI 主程序；修复前 1.0.0 的顺序风险见 §5.8–§5.9。签名已暂缓（证书成本），如日后分发规模上来再评估。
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
