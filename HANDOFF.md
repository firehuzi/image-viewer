# 交接文件 — Image Viewer V1.0（交付完成；剩余代码签名与安装生命周期）

**日期：** 2026-12-04
**项目路径：** `D:\Projects\MicroToolsLab\image-viewer`
**产品线：** Micro Tools Lab（刃研社旗下）
**版本：** 1.0.0
**唯一实现依据：** `docs/SPEC_V1.1.md`
**当前文档：** `README.md`、`ARCHITECTURE.md`、`CLI_REFERENCE.md`、`SECURITY.md`、`TESTING.md`、`REPORT_V1.0.md`

> `HANDOFF_GIT_CI.md` 是历史任务书，已过期，不要当现状读。

---

## 0. 一句话

Windows 桌面图片浏览器 + 独立 CLI + Agent Skill，Tauri 2 + Rust，桌面与 CLI 共用一个核心。承诺：不修改、不移动、不上传原图；桌面与 CLI 对同一文件返回完全一致的格式与尺寸。

V1.0 已可用并在本机安装；`open` 冷启动与单实例转发已回归；git / GitHub / CI 已完成；Agent Skill 已有契约自检（78/78）与一次真实 Codex 调用。仍未完成：代码签名（需要证书）、安装升级/卸载/MSI/ACL 等生命周期验证。

---

## 1. 当前状态

- **交接基线：** 上一提交为 `27dcc2d Add skill contract self-check: 78/78`，已推送 `origin/main`（`https://github.com/firehuzi/image-viewer`，私有）；本次交接文档提交后 HEAD 再前进一笔。
- **提交链：** `c2e6d36`（首次，141 文件）→ `8549614` → `d530a0a` → `be573e0` → `5c159f5`（冻结 CI 逐条登记）→ `27dcc2d`（Skill 契约自检）。
- **交接提交：** 本文件与 `TESTING.md` / `README.md` / `REPORT_V1.0.md` 的"真实 Agent 调用"更新应在 `27dcc2d` 之后合并为一次提交。开工先跑 `git status`；若工作区干净，说明已提交；若只有这四个文档，直接提交即可。
- **CI 规则：** 纯文档提交触发的新运行不逐条登记（run #5 未登记）；含代码或脚本的提交按实际结果登记，最后一条为 run #6。登记表见 `TESTING.md` §9.1。

| 运行 | 提交 | 结果 |
| --- | --- | --- |
| [run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041) | `c2e6d36` | rust / frontend / versions 全绿 |
| [run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991) | `8549614` | 全绿 |
| [run #3](https://github.com/firehuzi/image-viewer/actions/runs/47280887301) | `d530a0a` | 全绿 |
| [run #4](https://github.com/firehuzi/image-viewer/actions/runs/47282035215) | `be573e0` | 全绿 |
| [run #6](https://github.com/firehuzi/image-viewer/actions/runs/47285717727) | `27dcc2d` | 全绿 |

---

## 2. 进度

| 阶段 | 状态 | 说明 |
| --- | --- | --- |
| 0 仓库审计 | 完成 | — |
| 1 Shared Core | 完成 | 4 个核心 crate；Rust 93 测试（含 CLI） |
| 2 CLI | 完成 | 六命令；信封/退出码/缓存/`open` |
| 3 Desktop | 完成 | 44 Vitest；手工冒烟 9/9；`npm run build` 通过 |
| 4 Agent Skill | 完成 | 7 文件 816 行；契约自检 78/78；Codex 真实调用（`TESTING.md` §9.2） |
| 5 集成证明 | 完成 | parity 3/3；`cargo tree` 无 tauri |
| 6 QA / 性能 | 完成 | 性能实测、只读抽样、权限手检 |
| 7 交付 | 完成（签名除外） | 打包、NSIS 安装、`open` 回归、文档/报告、git、GitHub、CI、Skill 验证；剩余见 §8 |

### 最近改动（按时间）

1. `resolve_desktop_exe` 按实际安装结果修正：每个候选目录依次找 `image-viewer-desktop.exe` 与 `Image Viewer.exe`；顺序 CLI 同级 → `%LOCALAPPDATA%\Image Viewer` → `%LOCALAPPDATA%\Programs\Image Viewer` → `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%`。原因：NSIS 实际安装为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。
2. `info` / `open` 路径绝对化：`run_info` / `run_open` 先 `std::path::absolute`，错误项 `path` 也绝对；新增 3 个 CLI 用例。宿主机 `cargo test` 93/93。
3. 交付卫生：`LICENSE`（MIT）、`tool.json`（1.0.0 / released，`repo` 已填）、`scripts/check-versions.mjs`、`.github/workflows/ci.yml`。
4. Skill 验证：新增 `scripts/verify-skill.ps1`（六命令契约自检）；2026-12-04 宿主机 `ALL PASS (78/78)`；同日 Codex 真实调用通过。

---

## 3. 环境（实测）

- `rustc 1.100.1` / `cargo 1.100.1`，host `x86_64-pc-windows-msvc`；VS 2022 Build Tools 位于 `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`。
- `node v24.15.0` / `npm 11.12.1`；WebView2 随 Win11；Ryzen 9 8945HX / 32 逻辑处理器。
- cargo 镜像使用 `rsproxy-sparse`；首次拉 Tauri 依赖偶发超时，重试可恢复。
- 已解析版本：`tauri 2.13.0`、`tauri-plugin-dialog 2.9.0`、`tauri-plugin-single-instance 2.5.5`、`tauri-build 2.8.0`、`image 0.25.10`；前端 Vite 5.4.21 / TS 5.9.3 / Vitest 2.1.9 / React 18.3.1 / `@tauri-apps/api` 2.13.0。
- **已安装的 Skill 与 CLI（用于真实 Agent 调用）：**
  - Skill：`C:\Users\xheih\.codex\skills\image-viewer`
  - CLI：`C:\Users\xheih\.cargo\bin\image-viewer.exe`（在 PATH 上，命令名 `image-viewer`）

**Claude 侧能力：** Linux shell 可用，但**没有 cargo / PowerShell**；`apps\desktop\node_modules` 是 win32 原生包，`vite` / `vitest` 跑不了；可以跑 `node node_modules/typescript/bin/tsc --noEmit`。`cargo`、`npm run build/test`、安装包运行、PowerShell 脚本必须由用户在宿主机执行。不要声称跑过没跑过的命令。

---

## 4. 代码结构与测试命令

```text
image-viewer/
├── Cargo.toml                  workspace 1.0.0; exclude = ["apps/desktop/src-tauri"]
├── crates/
│   ├── image-core/             26 tests（time 4 + header 18 + info 4）
│   ├── image-scanner/          13 tests（含 Windows junction）
│   ├── thumbnail-engine/       12 tests
│   ├── sheet-engine/            6 tests
│   └── cli/                    36 black-box tests
├── apps/desktop/               Tauri 2 + React/TS + Vite；src/lib 4 个 *.test.ts（44 用例）
│   └── src-tauri/              独立 workspace；lib.rs 末 parity_tests（3 个）
├── scripts/
│   ├── make-smoke-fixtures.ps1 冒烟夹具
│   ├── bench-phase6.ps1        性能实测
│   ├── check-versions.mjs      四处版本一致性校验
│   └── verify-skill.ps1        Skill 契约自检（78 项）
├── .github/workflows/ci.yml    CI：cargo test / 依赖树 / 前端 / 版本
├── LICENSE                     MIT
├── skills/image-viewer/        SKILL.md + references×3 + examples×3（7 文件 816 行）
├── docs/SPEC_V1.1.md           唯一实现依据
├── README.md / ARCHITECTURE.md / CLI_REFERENCE.md / SECURITY.md / TESTING.md
├── REPORT_V1.0.md              交付报告（四分法）
└── HANDOFF.md                  本文件
```

命令（一行一条，PowerShell）：

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri
node scripts\check-versions.mjs
powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1
```

```powershell
cd apps\desktop
npm install
npm run test
npm run build
```

```powershell
cd apps\desktop\src-tauri
cargo test --lib
```

注意：根 `cargo test` 永远不会编译 Tauri；`src-tauri` 是独立 workspace 且在根 workspace 被 `exclude`。这是"CLI 树里无 tauri"的机械保证。

---

## 5. 当前基线

| 套件 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test` | 93 通过 | 2026-12-04 宿主机；含 3 个路径用例 |
| Vitest | 44 通过 | 2026-12-03 宿主机记录；未在沙箱重跑 |
| parity `cargo test --lib` | 3 通过 | 2026-12-03 记录；桌面代码未改 |
| `npm run build` | 通过 | `tsc --noEmit && vite build` |
| 手工冒烟 | 9/9 | 目测，非 E2E |
| 打包 | NSIS + MSI | 2026-12-03，release 约 1m22s |
| NSIS 安装 / 启动 | 通过 | per-user |
| `open` 冷启动 / 单实例转发 | 通过 | 0→1；再次调用进程数保持 1，窗口置前并切图 |
| 版本 | 1.0.0 | CLI 与安装版 `ProductVersion` 一致 |
| Skill 契约自检 | 78/78 | 2026-12-04 宿主机，`scripts/verify-skill.ps1` |
| Skill 真实调用 | 通过 | Codex，2026-12-04；145 张 → 表内 144，原目录 149 文件未变（`TESTING.md` §9.2） |
| CI（GitHub Actions） | 通过 | run #1–#4、#6，见 `TESTING.md` §9.1 |

打包产物（2026-12-03 构建；路径绝对化修复后**未重新打包桌面包**，CLI 已在 2026-12-04 重建）：

```text
apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe   2,555,562 B
apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi    3,776,512 B
apps\desktop\src-tauri\target\release\image-viewer-desktop.exe                       11,162,112 B
target\release\image-viewer.exe                                                      （12-03 为 2,353,664 B，12-04 重建后哈希变化）
```

安装位置：`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。SHA-256 见 `TESTING.md` §2.1（CLI 哈希为 12-03 记录，已被 12-04 重建取代）。

性能（release，3 次取最小）：

```text
scan 100 / 1000 / 5000      15.2 / 61.2 / 258.2 ms
thumbnails 100 no-cache     235.3 ms
thumbnails 100 cache miss   342.0 ms
thumbnails 100 cache hit     74.8 ms
contact-sheet 100           284.0 ms
```

内存：dev 构建 155 → 700 MB（未定位）；打包版单次复核 155 → 201 MB、7 进程，未复现 700 MB。只读校验：性能脚本前后抽样 3 个原图，SHA-256 与 mtime 未变。

---

## 6. 已实现契约（不要回退）

### CLI

- 信封固定：`{status, command, data, errors, warnings}`；`status` ∈ success/partial/error；错误/警告元素 `{code, message, path?}`，无 path 时字段省略。
- 退出码：0 成功、1 参数错误（`INVALID_ARGUMENT`，`command` 为空串）、2 失败无结果、3 部分成功。
- stdout 只放 JSON（`scan --format table` 除外）；默认 stderr 为空；`--verbose` 写 stderr，`--quiet` 优先。
- `scan --format` 是输出格式；`find --format` 是图片格式，同名不同义。

### 路径与扫描

- 扫描类命令输出绝对路径 + 正斜杠；`relative_path` 相对扫描根，根自身为空字符串。
- `std::path::absolute`，不解析符号链接。
- 先按扩展名筛候选，再由内容判定格式。
- 跳过符号链接与 junction，计入 `skipped_links`，附 `LINK_SKIPPED`；其他 reparse point 类型未验证。
- `max_files` 只统计成功解析的图片；触顶/超深置 `truncated = true` + `SCAN_TRUNCATED`。
- 结果按 `relative_path` 字节序排序。

### 解码安全与缓存

- 默认 256 MiB / 100 MP / 单边 30000 px / 5 s；硬上限 1 GiB / 400 MP / 65535 px / 30 s。
- 环境变量：`IMAGE_VIEWER_MAX_FILE_BYTES` / `MAX_PIXELS` / `MAX_SIDE` / `DECODE_TIMEOUT_MS`，一律钳制到硬上限。
- 先看元数据大小，再读头部判尺寸，超限不进解码器；缩略图在独立线程 + `recv_timeout`，超时结果丢弃、不写缓存；线程本身无法强制终止。
- 缓存目录默认 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`；`IMAGE_VIEWER_CACHE_DIR` 可覆盖。
- 缓存键 `sha256(绝对路径 + mtime 纳秒 + 大小 + 目标尺寸 + 输出格式)`；成功才写；LRU 按缓存文件 mtime 淘汰，刚写入项不淘汰。
- `thumbnails` 默认走共享缓存；`--no-cache` 不读不写。

### 桌面

- 命令：`browse`、`image_info`、`thumbnail`、`preview`、`clear_cache`、`app_version`、`take_pending_open`。
- 耗时命令 async + `spawn_blocking`；payload 全 camelCase，与 `src/types.ts` 对应；CLI JSON 是 snake_case。
- `tauri-plugin-single-instance` **必须第一个注册**。
- `src-tauri` 到仓库根是三级：`../../../crates/...`。
- 前端：虚拟网格只挂视口 + 2 行 overscan；内存缩略图 store 上限 400；三档尺寸；5 种排序 + 升降序；格式/最小宽高/大小筛选；预览 10%–800% 鼠标锚点缩放。
- NSIS 安装后的进程名是 `image-viewer-desktop`，不是 `Image Viewer`。

### Skill

- 只是 CLI 的薄封装；第一条命令固定 `image-viewer --version`，失败即报告未安装，不猜路径。
- 始终按 JSON 解析 stdout；`partial` 不丢弃结果；`truncated` 必须如实说明；不调用 `open`（除非用户明确要求）；不移动/修改原图；不描述画面内容。
- 契约自检见 `scripts/verify-skill.ps1`；真实调用记录见 `TESTING.md` §9.2。

---

## 7. 文档与验证入口

| 文件 | 用途 |
| --- | --- |
| `README.md` | 产品、安装、构建、发布、Skill、隐私、状态 |
| `ARCHITECTURE.md` | 模块边界、依赖方向、数据流、设计取舍 |
| `CLI_REFERENCE.md` | 参数、JSON Schema、错误码、退出码、环境变量、已知偏差 |
| `SECURITY.md` | 只读、路径与链接、解码限制、缓存、桌面攻击面 |
| `TESTING.md` | 测试环境、用例、实测、手工清单、CI 记录、Skill 真实调用（§9.2） |
| `REPORT_V1.0.md` | 交付报告：交付物、依赖、测试、性能、安装包、四分法 |
| `docs/SPEC_V1.1.md` | 产品规格与任务书（契约冲突时先改 SPEC 再改代码） |

测试夹具：

- 冒烟：`powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1`，默认 `%TEMP%\image-viewer-smoke`。
- 性能：`powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force`，默认 `%TEMP%\image-viewer-bench\set-100/1000/5000`。
- Skill 自检：`powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1`；临时生成夹具，默认跑完删除，`-KeepFixtures` 保留。

---

## 8. 剩余工作（按建议优先级）

### 8.1 代码签名（需要证书）

- 安装包未签名；Windows SmartScreen 可能提示。
- 有证书后改 `tauri.conf.json` 的 Windows 签名配置并重打包；签名结果必须在宿主机验证，不能只看配置。
- 没有证书时不要动 CI 的签名步骤，避免写出未验证的发布流程。

### 8.2 安装生命周期（无需证书，现有安装包可测）

- 升级安装（旧版覆盖）、卸载、MSI 安装。
- 开始菜单快捷方式、安装目录 ACL、SmartScreen 实际提示。
- 建议先写验收清单再操作，结果按实际记录，不把"预期"写成"通过"。

### 8.3 其他未测试项

- 权限拒绝自动化；桌面无权限目录。
- WebView2 heap snapshot；打包版内存重复测量。
- 其他 reparse point 类型（OneDrive 等云端占位文件）。
- 跨设备 / 冷缓存性能。
- `csp = null` 的安全加固评估。
- 桌面 UI 自动化 E2E（V1.0 明确不在范围）。
- macOS（未实现）。
- Skill 的 `find` / `thumbnails` 与异常路径尚无真实 Agent 调用记录（scan / contact-sheet 已覆盖）。

---

## 9. 已知偏差 / 风险（不要当成已完成）

1. **`scan --format table` 吞诊断**：不打印 errors / warnings；整体失败时 stdout 为空。
2. **`thumbnails` 不幂等**：同一输出目录重复运行不覆盖，会累积 `-1`、`-2` 副本。
3. **`contact-sheet` 只接受目录**：`find` 的 JSON 不能直接喂给它；V1.0 无分页。
4. **内部扫描限额不可调**：`thumbnails` / `contact-sheet` 固定 `max-files=10000` / `max-depth=8`，无参数。
5. **`contact-sheet` 扩展名校验接受 `.jpeg`**，但错误提示只写 `.jpg, .png or .webp`。
6. **其他 reparse point 类型未验证**；目前依赖 `is_symlink()`，junction 有测试，OneDrive 等未测。
7. **解码超时不能杀死后台线程**；只保证不返回、不缓存超时结果。
8. **路径冲突检查不解析链接、不统一大小写/短名**；相关差异未在打包环境验证。
9. **预览用全量字节 data URL**，大图 IPC 偏重；未改 asset 协议。
10. **打包版内存只有单次目测**（155 → 201 MB / 7 进程），无 heap snapshot；dev 的 700 MB 峰值未定位。
11. **安装包未签名；MSI 未安装；升级/卸载未测。**
12. **`csp = null`**：当前不加载远程内容，但没有额外纵深防御，未做安全评估。
13. **`tauri-plugin-fs` 出现在构建日志**，是 dialog 的传递依赖；未 `init()`，capabilities 无 `fs:*` 权限。
14. **桌面安装包仍是 2026-12-03 构建**，不包含 12-04 的 CLI 路径修复（CLI 已单独重建）；重新验证 `open` 前先决定是否重打包。

---

## 10. 常用验收命令

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri
node scripts\check-versions.mjs
powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1

powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1
powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force

.\target\release\image-viewer.exe scan "$env:TEMP\image-viewer-smoke"
.\target\release\image-viewer.exe thumbnails "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\iv-thumbs" --size 128 --no-cache
.\target\release\image-viewer.exe contact-sheet "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\sheet.jpg" --max-images 200
```

```powershell
cd apps\desktop
npm run test
npm run build
npm run tauri dev
npm run tauri build
```

`open` 回归（先关掉运行中的应用）：

```powershell
Get-Process -Name "image-viewer-desktop" -ErrorAction SilentlyContinue | Stop-Process
Remove-Item Env:IMAGE_VIEWER_DESKTOP -ErrorAction SilentlyContinue
.\target\release\image-viewer.exe open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
(Get-Process -Name "image-viewer-desktop" -ErrorAction SilentlyContinue).Count
```

预期：JSON `status=success`，进程数 0→1；再次 `open` 另一张图，进程数仍为 1，窗口置前并切图。

---

## 11. 沟通偏好

- 中文、直接、具体；技术背景强，不需要铺垫。
- 反感"半成品"与"形式干净但内容悄悄改错"；未编译/未测试的必须明说。
- 性能与体积必须实测；不接受虚构数字。
- 不做装饰性动效与皮肤。
- 粘贴命令容易多行拼接出错，给命令时一行一条。
- 不要把"文件已写"说成"功能已验证"；不要用"应该没问题"代替测试。

---

## 12. 新会话开场

1. 读本文件；读 `docs/SPEC_V1.1.md`（至少 §0、§4、§6、§8、§9、§15、§16、§17）；需要细节时读五份文档与 `REPORT_V1.0.md`。
2. 先跑 `git status`：HEAD 应为 `27dcc2d` 或其后的交接提交；工作区应干净。若只有 HANDOFF / TESTING / README / REPORT 四个文档未提交，确认后提交并推送。
3. 基线：`cargo test` 93（2026-12-04 宿主机）、`npm run test` 44、`cd src-tauri && cargo test --lib` 3；Vitest 与 parity 是 2026-12-03 记录，需要时重跑。CI run #1–#4、#6 全绿；Skill 契约自检 78/78，真实 Codex 调用通过（`TESTING.md` §9.2）。
4. 当前状态：Phase 0–6 完成；Phase 7 交付完成（打包、NSIS 安装、`open` 回归、文档/报告、路径修复、LICENSE、`tool.json`、版本脚本、git、GitHub、CI、Skill 验证）。剩余见 §8。
5. 下一步优先级：代码签名（需要证书）> 安装生命周期（升级/卸载/MSI/ACL）> 其他未测项。不要重复已完成项。
6. 改 `src-tauri` 的 path 依赖时记住相对 `src-tauri` 是 `../../../crates/...`；单实例插件必须第一个注册。
7. 用户负责在 Windows 上跑 cargo / npm / 安装包 / PowerShell；Claude 负责读写文件、分析输出、沙箱内跑 `tsc` 与静态检查。不要声称跑过没跑过的命令。
8. 沙箱跑 `git status` 会在 `.git/index.lock` 留锁且 `rm` 被拒；先 `allow_cowork_file_delete`，再删锁，否则宿主机 git 会被锁住。
9. Windows PowerShell 5.1 把原生命令的 stderr 当 error record；脚本若有 `$ErrorActionPreference = "Stop"`，调用原生 exe 前要临时切 `Continue`，否则 `scan --verbose` 这类写 stderr 的命令会抛 `NativeCommandError`（`verify-skill.ps1` 已这样处理）。
10. 没有 PowerShell 时可用 tree-sitter-powershell（Python）做语法解析；`System.Drawing` 不能解 WebP，缩略图尺寸要用 CLI `info` 验证。
11. 实现中发现契约问题，先改任务书再改代码；不要重写任务书，不要先做 UI 装饰。
