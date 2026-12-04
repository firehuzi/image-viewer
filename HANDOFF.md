# 交接文件 — Image Viewer V1.0（Phase 0–6 完成；Phase 7 交付完成，剩余验证与签名）

**日期：** 2026-12-04（上一版 2026-12-03）
**项目路径：** `D:\Projects\MicroToolsLab\image-viewer`
**产品线：** Micro Tools Lab（刃研社旗下）
**版本：** 1.0.0
**唯一实现依据：** `docs/SPEC_V1.1.md`
**当前文档：** `README.md`、`ARCHITECTURE.md`、`CLI_REFERENCE.md`、`SECURITY.md`、`TESTING.md`、`REPORT_V1.0.md`

---

## 0. 一句话

Windows 桌面图片浏览器 + 独立 CLI + Agent Skill，Tauri 2 + Rust，桌面与 CLI 共用一个核心。承诺：不修改、不移动、不上传原图；桌面与 CLI 对同一文件返回完全一致的格式与尺寸。

V1.0 功能已可用，安装包已生成并在本机安装，`open` 冷启动与单实例转发已回归。代码已进 git，私有仓库 `https://github.com/firehuzi/image-viewer` 已推送，GitHub Actions 前四次运行全绿；`info` / `open` 路径契约偏差已修复，宿主机 `cargo test` 93/93 通过。仍未完成：代码签名、Agent Skill 真实全链路、安装升级/卸载/MSI 验证。

---

## 1. 进度

| 阶段 | 状态 | 说明 |
| --- | --- | --- |
| 0 仓库审计 | 完成 | — |
| 1 Shared Core | 完成 | 4 个核心 crate；Rust 93 测试（含 CLI） |
| 2 CLI | 完成 | 六命令；信封/退出码/缓存/`open` |
| 3 Desktop | 完成 | 44 Vitest；手工冒烟 9/9；`npm run build` 通过 |
| 4 Agent Skill | 文件完成 | 7 文件 816 行；契约自检 78/78；**真实 Agent 调用未做** |
| 5 集成证明 | 完成 | parity 3/3；`cargo tree` 手跑无 tauri |
| 6 QA / 性能 | 完成 | 性能实测、只读抽样、权限手检 |
| 7 交付 | 完成（签名除外） | 打包、NSIS 安装、`open` 回归、文档/报告、git、GitHub、CI 均完成；代码签名与部分未测试项见 §7 |

### 最近一次代码改动

`crates/cli/src/main.rs` 的 `resolve_desktop_exe` 按实际安装结果修正：

- 每个候选目录依次查 `image-viewer-desktop.exe` 与 `Image Viewer.exe`。
- 顺序：CLI 同级 → `%LOCALAPPDATA%\Image Viewer` → `%LOCALAPPDATA%\Programs\Image Viewer` → `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%`。
- 原因：NSIS 实际安装为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`，旧代码只找 `Image Viewer.exe`，会误报 `APP_NOT_FOUND`。

改后（当时）`cargo test` 90 通过；`cargo build --release` 成功。CLI exe 哈希因此变化（见 `TESTING.md` §2.1）。

**2026-12-04：修 `info` / `open` 路径绝对化。**

- `crates/cli/src/main.rs` 的 `run_info` / `run_open` 先对输入做 `std::path::absolute`，再 `read_info`、序列化与 spawn；错误项 `path` 也随之变成绝对路径。
- `crates/cli/tests/cli.rs` 新增 3 个用例：`info` 相对路径输出绝对路径、`info` 缺失文件错误路径绝对、`open` 缺失文件错误路径绝对。
- **已验证：** 2026-12-04 在 Windows 宿主机跑 `cargo test`，93 个全部通过；上述 3 个用例都在输出里（debug test profile）。

**2026-12-04 交付收尾（git / GitHub / CI）。**

- 提交顺序：`c2e6d36`（首次，141 文件）→ `8549614`（填 `tool.json.repo`、记录 run #1）→ `d530a0a`（记录 run #2）→ `be573e0`（记录 run #3）；均已推送到私有仓库 `https://github.com/firehuzi/image-viewer`。
- `.github/workflows/ci.yml` 三个 job（rust / frontend / versions）；run #1（`c2e6d36`）、run #2（`8549614`）、run #3（`d530a0a`）与 run #4（`be573e0`）均全绿，链接见 `TESTING.md` §9.1。
- `LICENSE`（MIT）、`tool.json`（1.0.0 / released，`repo` 已填）、`scripts/check-versions.mjs` 已入仓。
- CI 逐条登记到此为止：最后记录为 run #4（`be573e0`）。此后纯文档提交触发的新运行不再登记；代码或配置变更仍按实际结果更新。

---

## 2. 环境（实测）

- `rustc 1.100.1` / `cargo 1.100.1`，host `x86_64-pc-windows-msvc`。
- VS 2022 Build Tools：`C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`。
- `node v24.15.0` / `npm 11.12.1`；WebView2 随 Win11。
- 机器：Ryzen 9 8945HX / 32 逻辑处理器 / Windows 11。
- cargo 镜像：`%USERPROFILE%\.cargo\config.toml` 使用 `rsproxy-sparse`；首次拉 Tauri 依赖偶发 `Timeout` / `HTTP/2 PROTOCOL_ERROR`，重试可恢复。
- 已解析版本：`tauri 2.13.0`、`tauri-plugin-dialog 2.9.0`、`tauri-plugin-single-instance 2.5.5`、`tauri-build 2.8.0`、`image 0.25.10`。
- 前端实测：Vite 5.4.21、TypeScript 5.9.3、Vitest 2.1.9、React 18.3.1、`@tauri-apps/api` 2.13.0。

**Claude 侧能力：** Linux shell 可用，但**没有 cargo**；`apps\desktop\node_modules` 是 win32 原生包，`vite` / `vitest` 在沙箱里跑不了。可以跑 `node node_modules/typescript/bin/tsc --noEmit`（2026-12-03 沙箱实测退出码 0，Node 22.23.5）。**`cargo`、`npm run build/test`、安装包运行必须由用户在 Windows 宿主机执行**；Claude 负责读写文件、分析输出、静态检查。不要声称跑过没跑过的命令。

---

## 3. 代码结构与测试命令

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
│   └── verify-skill.ps1        Skill 契约自检（未在宿主机运行）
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

cd apps\desktop
npm install
npm run test
npm run build

cd src-tauri
cargo test --lib
```

注意：根 `cargo test` 永远不会编译 Tauri；`src-tauri` 是独立 workspace，同时在根 workspace 被 `exclude`。这是依赖规则"CLI 树里无 tauri"的机械保证。

---

## 4. 当前基线（2026-12-04 更新 Rust，其余为 2026-12-03 记录）

| 套件 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test` | 93 通过 | 2026-12-04 宿主机重跑；含新增 3 个路径用例 |
| Vitest | 44 通过 | 2026-12-03 宿主机记录；未在沙箱重跑 |
| parity `cargo test --lib` | 3 通过 | 2026-12-03 宿主机记录；桌面代码未改 |
| `npm run build` | 通过 | `tsc --noEmit && vite build` |
| Skill 契约自检 | 78/78 | `scripts/verify-skill.ps1`，2026-12-04 宿主机；真实 Agent 调用未做 |
| 手工冒烟 | 9/9 | 目测，非 E2E |
| 打包 | NSIS + MSI | release 编译约 1m22s |
| NSIS 安装 / 启动 | 通过 | per-user |
| `open` 冷启动 | 通过 | 进程数 0→1，JSON success |
| `open` 单实例转发 | 通过 | 进程数保持 1，窗口置前，切到目标图 |
| 版本 | 1.0.0 | CLI 与安装版 `ProductVersion` 一致 |
| CI（GitHub Actions） | 前四次全绿 | run #1 / #2 / #3 / #4，2026-12-04，见 `TESTING.md` §9.1；此后纯文档提交不逐条登记 |
| git / 远端 | 已推送 | 最后记录 run #4 对应 `be573e0`；`origin` = `https://github.com/firehuzi/image-viewer`（私有） |

打包产物（2026-12-03 构建；2026-12-04 的路径改动未重新打包）：

```text
apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe   2,555,562 B
apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi    3,776,512 B
apps\desktop\src-tauri\target\release\image-viewer-desktop.exe                       11,162,112 B
target\release\image-viewer.exe                                                      2,353,664 B
```

安装位置：`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。SHA-256 见 `TESTING.md` §2.1。

性能（release，3 次取最小）：

```text
scan 100 / 1000 / 5000      15.2 / 61.2 / 258.2 ms
thumbnails 100 no-cache     235.3 ms
thumbnails 100 cache miss   342.0 ms
thumbnails 100 cache hit     74.8 ms
contact-sheet 100           284.0 ms
```

桌面内存：dev 构建 155 → 700 MB（未定位）；打包版单次复核 155 → 201 MB、7 个进程，未复现 700 MB。未做 WebView2 heap snapshot，未重复测量。

只读校验：性能脚本前后抽样 3 个原图，SHA-256 与 mtime 未变。

---

## 5. 已实现契约（不要回退）

详细契约以 `CLI_REFERENCE.md`、`ARCHITECTURE.md`、`SECURITY.md` 为准；这里只列最容易回退的点。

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
- 先看元数据大小，再读头部判尺寸，超限不进解码器；缩略图在独立线程 + `recv_timeout`，超时结果丢弃、不写缓存。线程本身无法强制终止。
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

---

## 6. 文档与验证入口

| 文件 | 用途 |
| --- | --- |
| `README.md` | 产品、安装、构建、发布、Skill、隐私、状态 |
| `ARCHITECTURE.md` | 模块边界、依赖方向、数据流、设计取舍 |
| `CLI_REFERENCE.md` | 参数、JSON Schema、错误码、退出码、环境变量、已知偏差 |
| `SECURITY.md` | 只读、路径与链接、解码限制、缓存、桌面攻击面 |
| `TESTING.md` | 测试环境、用例、实测、手工清单、已知缺口 |
| `REPORT_V1.0.md` | 交付报告：交付物、依赖、测试、性能、安装包、四分法 |
| `docs/SPEC_V1.1.md` | 产品规格与任务书（契约冲突时先改 SPEC 再改代码） |

测试夹具：

- 冒烟：`powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1`，默认 `%TEMP%\image-viewer-smoke`。
- 性能：`powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force`，默认 `%TEMP%\image-viewer-bench\set-100/1000/5000`。

---

## 7. 剩余工作（按建议优先级）

> 原 7.1「`info` / `open` 路径绝对化」已完成：2026-12-04 宿主机 `cargo test` 93/93 通过，详见 §1 与 §4。

### 7.1 交付卫生

已完成（2026-12-04）：

- `LICENSE`（MIT，Copyright (c) 2026 刃研社）。
- `tool.json` 更新为 `1.0.0 / released`，`entry.desktop` 改为 `image-viewer-desktop.exe`；`repo` 指向 `https://github.com/firehuzi/image-viewer`。
- `scripts/check-versions.mjs`：校验四处版本一致，本地已跑通（并验证过不一致会退出 1）。
- `.github/workflows/ci.yml`：rust（`cargo test` + 依赖树无 tauri）、frontend（`npm ci` / `test` / `build`）、versions 三个任务。
- GitHub 私有仓库已建立并推送 `main`；四次 Actions 运行（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041) / [run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991) / [run #3](https://github.com/firehuzi/image-viewer/actions/runs/47280887301) / [run #4](https://github.com/firehuzi/image-viewer/actions/runs/47282035215)）三个 job 均全绿。

仍待处理：

- 安装包未做代码签名；Windows SmartScreen 可能提示。

### 7.2 未测试项

- Agent Skill 真实全链路：`--version → scan → contact-sheet`。`scripts/verify-skill.ps1`（六个命令的 JSON/退出码/只读断言）2026-12-04 宿主机跑通 `ALL PASS (78/78)`；首跑 70/74 暴露的夹具与断言错误已修。**真实 Agent 调用仍未做。**
- 安装升级、卸载、MSI 安装、开始菜单快捷方式、安装目录 ACL。
- 权限拒绝自动化；桌面无权限目录。
- WebView2 heap snapshot；打包版内存重复测量。
- 其他 reparse point 类型（OneDrive 等云端占位文件）。
- 跨设备 / 冷缓存性能。
- `csp = null` 的安全加固评估。
- 桌面 UI 自动化 E2E（V1.0 明确不在范围）。
- macOS（未实现）。

---

## 8. 已知偏差 / 风险（除标注已修复外，不要当成已完成）

1. **已修复（2026-12-04）**：`info` / `open` 路径绝对化，`cargo test` 93/93 通过。保留此行仅为对照历史。
2. **`scan --format table` 吞诊断**：不打印 errors / warnings；整体失败时 stdout 为空。
3. **`thumbnails` 不幂等**：同一输出目录重复运行不覆盖，会累积 `-1`、`-2` 副本。
4. **`contact-sheet` 只接受目录**：`find` 的 JSON 不能直接喂给它；V1.0 无分页。
5. **内部扫描限额不可调**：`thumbnails` / `contact-sheet` 固定 `max-files=10000` / `max-depth=8`，无参数。
6. **`contact-sheet` 扩展名校验接受 `.jpeg`**，但错误提示只写 `.jpg, .png or .webp`。
7. **其他 reparse point 类型未验证**；目前依赖 `is_symlink()`，junction 有测试，OneDrive 等未测。
8. **解码超时不能杀死后台线程**；只保证不返回、不缓存超时结果。
9. **路径冲突检查不解析链接、不统一大小写/短名**；相关差异未在打包环境验证。
10. **预览用全量字节 data URL**，大图 IPC 偏重；未改 asset 协议。
11. **打包版内存只有单次目测**（155 → 201 MB / 7 进程），无 heap snapshot。
12. **dev 的 700 MB 峰值未定位**；打包版未复现，但测量方式未必一致。
13. **安装包未签名；MSI 未安装；升级/卸载未测。**
14. **Skill 未真实 Agent 调用。** 契约自检 `scripts/verify-skill.ps1` 2026-12-04 宿主机 78/78 通过；真实 Agent 全链路仍未做。
15. **版本一致性已由 CI 验证**：`scripts/check-versions.mjs` 校验根 Cargo、`package.json`、`tauri.conf.json`、`src-tauri/Cargo.toml`；2026-12-04 首次 GitHub Actions 的 `versions` job 通过。
16. **`csp = null`**：当前不加载远程内容，但没有额外纵深防御，未做安全评估。
17. **`tauri-plugin-fs` 出现在构建日志**，是 dialog 的传递依赖；未 `init()`，capabilities 无 `fs:*` 权限。
18. **`tool.json` 已更新为 1.0.0 / released**；`repo` 已填为 `https://github.com/firehuzi/image-viewer`。

---

## 9. 常用验收命令

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri
node scripts\check-versions.mjs

powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1
powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force

.\target\release\image-viewer.exe scan "$env:TEMP\image-viewer-smoke"
.\target\release\image-viewer.exe thumbnails "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\iv-thumbs" --size 128 --no-cache
.\target\release\image-viewer.exe contact-sheet "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\sheet.jpg" --max-images 100

cd apps\desktop
npm run test
npm run build
npm run tauri dev
npm run tauri build

cd src-tauri
cargo test --lib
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

## 10. 沟通偏好

- 中文、直接、具体；技术背景强，不需要铺垫。
- 反感"半成品"与"形式干净但内容悄悄改错"；未编译/未测试的必须明说。
- 性能与体积必须实测；不接受虚构数字。
- 不做装饰性动效与皮肤。
- 粘贴命令容易多行拼接出错，给命令时一行一条。
- 不要把"文件已写"说成"功能已验证"；不要用"应该没问题"代替测试。

---

## 11. 新会话开场

1. 读本文件；读 `docs/SPEC_V1.1.md`（至少 §0、§4、§6、§8、§9、§15、§16、§17）；需要细节时读五份文档与 `REPORT_V1.0.md`。
2. **先看工作区是否干净：** 最后记录的提交是 `be573e0`（run #4）；此后纯文档提交触发的新运行不逐条登记。开工先跑 `git status`，不要把模板或未确认的外部改动一起提交。
3. 基线：`cargo test` 93（2026-12-04 宿主机实测）、`npm run test` 44、`cd src-tauri && cargo test --lib` 3；Vitest 与 parity 是 2026-12-03 记录，需要时重跑。CI run #1–#4 均全绿（此后纯文档提交不逐条登记），见 `TESTING.md` §9.1；Skill 契约自检 78/78（2026-12-04 宿主机）。
4. 当前状态：Phase 0–6 完成；Phase 7 交付完成（打包、NSIS 安装、`open` 回归、文档/报告、路径修复、LICENSE、`tool.json`、版本脚本、git、GitHub、CI）。剩余见 §7。
5. 下一步优先级：代码签名（需要证书）> Agent Skill 真实全链路 > 安装升级/卸载/MSI 与 ACL。不要重复已完成项。
6. 改 `src-tauri` 的 path 依赖时记住相对 `src-tauri` 是 `../../../crates/...`；单实例插件必须第一个注册。
7. 用户负责在 Windows 上跑 cargo / npm / 安装包；Claude 负责读写文件、分析输出、沙箱内跑 `tsc` 与静态检查。不要声称跑过没跑过的命令。
8. 在沙箱里跑 `git status` 会在 `.git/index.lock` 留锁且 `rm` 被拒；先申请删除权限再删，否则宿主机 git 会被锁住。
9. 实现中发现契约问题，先改任务书再改代码；不要重写任务书，不要先做 UI 装饰。
