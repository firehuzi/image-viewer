# 测试

本文记录测试环境、自动化基线、用例覆盖、手工验证与**尚未测试**的部分。未测试的项目不会写成"应该没问题"。

本文的基线数字来自 2026-12-03 在 Windows 宿主机上的实测记录。整理这份文档时，Claude 侧没有可用的 `cargo`；`node_modules` 里的原生包是 win32 版本（`@esbuild/win32-x64`），Linux 沙箱无法加载，`vite` / `vitest` 跑不起来。因此 Rust 与前端测试的"通过"是宿主机记录，不是本次文档整理时重跑的结果。作为补充，本次在 Linux 沙箱里跑了 `node node_modules/typescript/bin/tsc --noEmit`，退出码 0（Node 22.23.5）；这只验证类型检查，不等于 Vitest 通过。

2026-12-04 补记：`info` / `open` 路径绝对化的改动由用户在 Windows 宿主机重跑 `cargo test`，93 个全部通过（含新增 3 个），输出见 §2。

2026-12-04 1.0.1 复测补记：用户在宿主机重建 1.0.1 的 NSIS、MSI 与 CLI，并重跑全部套件——`cargo test` 93/93、`npm run test` 44/44、`cargo test --lib` 3/3、`verify-skill.ps1` 78/78、`check-versions` 四处一致 1.0.1。修复版共存 A/B 两轮均通过，记录见 §5.10；产物哈希见 §2.1。

2026-12-04 1.0.1 交互安装补测：首次双击未签名 NSIS 包触发 SmartScreen，选择运行后继续；未弹 UAC，默认安装到 `%LOCALAPPDATA%\Image Viewer`，完成页可直接启动。同哈希第二次运行不再弹 SmartScreen。记录见 §5.11。

---

## 1. 测试环境（2026-12-03）

| 项 | 值 |
| --- | --- |
| 操作系统 | Windows 11 |
| CPU | AMD Ryzen 9 8945HX，32 逻辑处理器 |
| Rust | rustc 1.100.1 / cargo 1.100.1，host `x86_64-pc-windows-msvc` |
| C 工具链 | Visual Studio 2022 Build Tools（MSVC） |
| Node.js | v24.15.0 |
| npm | 11.12.1 |
| WebView2 | 随 Windows 11 |
| 主要依赖 | tauri 2.13.0、tauri-plugin-dialog 2.9.0、tauri-build 2.8.0、image 0.25.10 |

性能数字只代表本机、当次运行；不是跨设备承诺。

**记录约定（2026-12-04）：** 本文与验收清单中的本机路径按实测原样记录，因此保留了测试机用户名（如 `C:\Users\xheih\...`）。这是本地用户名，不是凭据；仓库公开后决定不重写历史。今后新增记录统一用 `%USERPROFILE%`、`%LOCALAPPDATA%` 等环境变量表达，不写死用户名。

---

## 2. 自动化基线

| 套件 | 命令 | 数量 | 结果 |
| --- | --- | --- | --- |
| Rust workspace（核心 + CLI） | `cargo test` | 93 | 通过（2026-12-05，1.1.0 构建后） |
| 桌面前端纯逻辑 | `npm run test`（Vitest） | 54 | 通过（2026-12-05，1.1.0 构建后） |
| 桌面 / 核心一致性 + 剪贴板 | `cd src-tauri && cargo test --lib` | 12 | 通过（2026-12-05，1.1.0 构建后） |
| 前端类型检查 + 构建 | `npm run build` | — | 通过（2026-12-05，1.1.0 构建后） |

Rust 93 的构成：

| 位置 | 数量 |
| --- | --- |
| `crates/image-core/src/time.rs` | 4 |
| `crates/image-core/tests/header.rs` | 18 |
| `crates/image-core/tests/info.rs` | 4 |
| `crates/image-scanner/tests/scan.rs` | 13 |
| `crates/thumbnail-engine/tests/thumbnail.rs` | 12 |
| `crates/sheet-engine/tests/sheet.rs` | 6 |
| `crates/cli/tests/cli.rs` | 36（2026-12-04 新增 3 个路径用例） |

Vitest 54 的构成：`virtualize.test.ts` 15、`sortFilter.test.ts` 13、`zoom.test.ts` 19、`infoFields.test.ts` 7。

### 2.1 打包产物（2026-12-05，1.1.0）

`cargo build --release` 与 `npm run tauri build` 在 1.1.0 上通过，NSIS、MSI、桌面主程序、CLI 与 Skill ZIP 均已生成：

| 产物 | 路径 | 大小 | SHA-256 |
| --- | --- | --- | --- |
| NSIS 安装包 | `apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.1.0_x64-setup.exe` | 2,683,529 B（2.56 MiB） | `ab02cfe69559da4c4ad776691093188a2830a7a51fa99a708f2da6971607faff` |
| MSI 安装包 | `apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.1.0_x64_en-US.msi` | 4,026,368 B（3.84 MiB） | `f72ab4c13005ca71cce331d7b1a7efd8d67cdf0dda5c42ea8c72ac7ab947e126` |
| 桌面 exe | `apps\desktop\src-tauri\target\release\image-viewer-desktop.exe` | 11,735,040 B（11.19 MiB） | `422cec01a1aa226ecd8491fcf65008f7744dd012c13dc1ea1c547611b0c41c58` |
| CLI exe | `target\release\image-viewer.exe` | 2,354,688 B（2.25 MiB） | `d5d0f3de4e8f512b1a7159d9629cea14f525d11322cf2c3eba1d57e5768ba270` |
| Skill ZIP | `image-viewer-skill-1.1.0.zip` | 18,073 B（17.65 KiB） | `430133fb07d2112252acdf3378e313c188afd01927226bbba957eb2e954be2bd` |
| `SHA256SUMS.txt` | `SHA256SUMS.txt` | 624 B | `f372a97e4feb4c43867056824bbda5f645f90eb0d0b5020dac1f16aac53ef88d` |

前五行与 `SHA256SUMS.txt`（`scripts\release-hashes.ps1` 生成）逐条一致；Skill ZIP 含 7 个文件，顶层目录为 `image-viewer/`。本构建的 MSI ProductCode 为 `{3A52C030-66B0-4126-969B-1C1A8E870B0F}`。GitHub 会把资产名中的空格规范成点号，下载文件名可能显示为 `Image.Viewer_1.1.0_x64-setup.exe` 与 `Image.Viewer_1.1.0_x64_en-US.msi`。

1.0.1 的历史产物仍在 bundle 目录：NSIS 2,552,728 B、`11b54737…`；MSI 3,776,512 B、`07c5b8a2…`；桌面 exe 11,162,112 B、`c169ea17…`；CLI 2,354,688 B、`3b4a7800…`。这些只代表上一个版本。

### 2.2 1.1.0 构建、冒烟与发布（完成）

2026-12-05 已把四处声明、`package-lock.json`、`App.tsx` 版本占位、`tool.json`、Skill 版本示例与 `release-hashes.ps1` 注释升为 1.1.0。两个 `Cargo.lock` 已由宿主机构建回写，`image-core` / `image-scanner` / `thumbnail-engine` / `image-viewer-cli` / `image-viewer-desktop` 均为 1.1.0。

| 步骤 | 结果 |
| --- | --- |
| 版本一致性 | `node scripts/check-versions.mjs` 输出 `OK: 4 declarations agree on 1.1.0.` |
| 全量测试 | `cargo test` 93/93；Vitest 54/54；`src-tauri` lib 12/12 |
| 前端构建 | `tsc --noEmit` 与 Vite production build 通过 |
| CLI 构建 | `cargo build --release` 通过；`target\release\image-viewer.exe --version` 输出 `image-viewer 1.1.0`，退出码 0 |
| 安装包构建 | `npm run tauri build` 通过，NSIS / MSI 均生成 |
| 哈希清单 | `release-hashes.ps1` 退出码 0，`SHA256SUMS.txt` 5 条 |
| Skill 契约自检 | `verify-skill.ps1`：`ALL PASS (78/78)` |
| NSIS 安装 | `/S` 退出码 0；安装到 `%LOCALAPPDATA%\Image Viewer`，主程序 ProductVersion 1.1.0；HKCU ARP 一条、版本 1.1.0 |
| 功能冒烟 | 从安装版打开 `%TEMP%\image-viewer-smoke`，大图预览顺时针旋转一次后标题显示 `↻ 90°`；剪贴板图片粘贴成功，预览显示 `剪贴板图片 — 640×480` |
| 卸载清场 | `/S` 退出码 0；安装目录不存在、HKCU ARP 0、进程 0；卸载留下的仅默认安装路径键已手工删除，父键不存在；剪贴板测试缓存已删除 |

本节只覆盖单次全新安装冒烟，没有重跑 1.0.1 → 1.1.0 的 NSIS/MSI 跨版本升级和整套安装生命周期；安装器配置沿用 1.0.1，不把“未重跑”写成“无需测试”。

`v1.1.0` 标签指向发布提交 `737714d`，[GitHub Release](https://github.com/firehuzi/image-viewer/releases/tag/v1.1.0) 已发布五个资产。GitHub API 返回的 `size` 与 `digest=sha256:...` 和上表逐项一致。

---

## 3. 如何运行

在仓库根目录，一行一条：

```powershell
cargo test
cargo build --release
```

桌面前端：

```powershell
cd apps\desktop
npm install
npm run test
npm run build
```

一致性测试（单独 workspace）：

```powershell
cd apps\desktop\src-tauri
cargo test --lib
```

依赖树检查：

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo tree -p image-viewer-cli | Select-String tauri
```

预期无输出。`.github/workflows/ci.yml` 的 `rust` 任务会在 push / PR 时执行同一检查；2026-12-04 的首次 GitHub Actions 运行已实际通过，日志输出 `no tauri in the image-viewer-cli dependency tree`。

版本一致性检查：

```powershell
node scripts\check-versions.mjs
```

预期打印四处声明并输出 `OK: 4 declarations agree on <当前版本>.`（2026-12-05 为 `1.1.0`）；不一致时列出冲突版本并退出 1。脚本已在 Linux 沙箱的 Node 22 上跑过（一致与不一致两种输入），1.1.0 升版后复跑输出 `OK: 4 declarations agree on 1.1.0.`。

Skill 契约自检（先 `cargo build --release`）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1
```

在临时目录生成三组夹具：主目录 7 个文件（5 张可读图含一个带空格文件名、`notes.txt`、一个子目录）、partial 目录（1 张可读图 + 1 张只有 PNG 签名的损坏图）、空目录。按 `skills/image-viewer/` 文档逐条调用 `--version` / `scan` / `info` / `find` / `thumbnails` / `contact-sheet`，断言 JSON 契约：字段与数值、绝对路径正斜杠、字节序排序、partial 与 truncated 语义、错误码与退出码、stderr 默认为空、原图哈希与 mtime 不变。全部通过时最后一行是 `ALL PASS (N/N)`；失败逐条打印 `FAIL`，退出码 1。**该脚本只验证 CLI 契约，不等于真实 Agent 调用。2026-12-04 宿主机执行：首跑 74 项 70 通过（partial 目录误放进主夹具导致递归扫描 3 项错；truncated warning 断言 1 项错），修正夹具与断言后重跑 `ALL PASS (78/78)`。**

真实 Agent 调用已于 2026-12-04 完成（Codex，Skill 与 CLI 均已安装到用户 PATH），命令序列、输出与只读校验见 §9.2；验收点全部满足：首条命令是 `--version`、未加 `--recursive`、未调用 `open`、原图未变、结论只引用 JSON 元数据。

---

## 4. 自动化覆盖明细

### 4.1 image-core（26）

文件头与格式：

- PNG / GIF / JPEG（跨 APP0 段）/ WebP（VP8X、VP8L、VP8 三种）尺寸读取。
- 内容优先于扩展名：`.jpg` 实为 PNG 时按内容判定。
- 头部声明超大单边、超大像素、超大文件：均在进入解码器之前拒绝。
- 零尺寸、未知 magic、截断 PNG、无 SOF 的 JPEG、无图像块的 WebP：稳定错误码。
- 读取头部不修改文件。
- 默认限制与 SPEC §8 一致；环境变量钳制不会抬高硬上限。

时间格式化：

- Unix 纪元、闰日、年份起点、时分秒；契约只要求秒级精度。

### 4.2 image-scanner（13）

- 非递归只扫根目录文件；递归能找到嵌套图片。
- 扩展名筛选、自定义扩展名列表。
- 损坏文件进 `errors` 而不是 `images`。
- `max_files` 截断并产生警告；`max_depth` 停止继续下降。
- 符号链接目录跳过；Windows junction 跳过（测试真用 `cmd /C mklink /J`，不需要提权）。
- `relative_path` 使用正斜杠。
- 根不存在 → `FILE_NOT_FOUND`；根是文件 → `PATH_NOT_DIRECTORY`；空目录 → 空结果。
- 中文、空格、`#&()[]~` 特殊字符、中文子目录：`relative_path` 原样保留。

### 4.3 thumbnail-engine（12）

- 等比缩放；渲染尺寸符合预期；非法尺寸被拒绝。
- 头部超限在解码前拒绝。
- 解码失败不写缓存。
- 首次生成 `from_cache=false`，第二次命中 `from_cache=true`。
- 缓存键随尺寸与输出格式变化。
- 写缩略图保持宽高比与格式；拒绝覆盖原图。
- WebP 输出带正确文件头。
- `clear` 删除缓存文件；容量不足时淘汰较旧条目，保留刚写入项。

### 4.4 sheet-engine（6）

- 无标签时按网格合成。
- 列数越界、图片数超过 `--max-images` 被拒绝。
- 跳过无法解码的输入。
- 有可用系统字体时，标签会增加单元格高度（测试断言 176×118 的布局）。
- 全部输入不可解码时拒绝生成空表。

> 标签测试在 `label_font_available()` 为假时会提前返回（仍计为通过）。本次运行没有单独记录字体是否实际加载；若字体缺失，该用例不会真正断言标签布局。

### 4.5 CLI（36，黑盒）

信封与退出码：

- `scan` 成功信封；根缺失 → 退出 2；部分失败 → 退出 3；截断只产生警告。
- `info` 字段、动画 GIF、文件缺失 → 退出 2。
- 相对路径绝对化（2026-12-04 新增并实测）：`info` 用相对路径时 `data.path` 为绝对路径；`info` 与 `open` 在文件缺失时错误项的 `path` 也是绝对路径。
- 参数错误 → JSON 信封 + 退出 1。
- `--help` 文本 + 退出 0；`--version` 含 `image-viewer` 与当前 crate 版本（`env!("CARGO_PKG_VERSION")`，2026-12-04 起不再硬编码）。
- `scan --format table` 输出 TSV，不是 JSON。

命令行为：

- `find` 按宽度、按格式筛选；未知格式与倒置区间被拒绝。
- `thumbnails` 命名、重名追加、输出等于输入拒绝、单文件失败为 partial、非法尺寸拒绝。
- `contact-sheet` 生成文件、超过 `--max-images` 拒绝、超过硬上限拒绝、未知输出扩展名拒绝、拒绝覆盖原图、损坏文件导致 partial、`--label` 运行成功。
- `thumbnails` 默认写缓存；`--no-cache` 不写缓存。
- `open` 文件缺失 → `FILE_NOT_FOUND`；无桌面应用 → `APP_NOT_FOUND`。
- `--verbose` 写 stderr；`--quiet` 压制 verbose。
- 中文与空格文件名扫描。

### 4.6 桌面前端（54）

- `virtualize`：列数、最小一列、随窗口变宽增长、列块居中、余量均分、溢出回退、行数向上取整、行高、内容高度（无尾部 gap）、空表仍留边距、可见行范围与 overscan、滚动位移、尾部裁剪、行到索引映射。
- `sortFilter`：空筛选、格式筛选、最小宽高、大小区间、名称升降序、按大小与宽度数值排序、缺失 mtime 视为最早、不修改输入、先筛后排。
- `zoom`：10%–800% 钳制、非有限值回退、适应窗口受较紧轴限制、零尺寸防护、鼠标锚点保持、最大/最小钳制、步进缩放；视角旋转的角度归一化、90° 增量、旋转后宽高交换、按旋转包围盒适应、保持缩放并清空平移、角度标记。
- `infoFields`：字节/KB/MB、异常输入、宽高拼接、字段顺序、文件名提取、缺失 mtime 与动画状态、两种斜杠、父目录、盘符根、裸文件名。

### 4.7 一致性（3）

- `browse_matches_shared_scanner`：同目录夹具，桌面 `browse` 与 `image_scanner::scan` 逐字段相等；非递归不漏子目录文件；坏文件进 `DECODE_FAILED`。
- `image_info_matches_shared_read_info`：640×480 PNG，`mime` / `animated` 全等。
- `error_codes_match_cli_contract`：`FILE_NOT_FOUND`、`PATH_NOT_DIRECTORY`。

这些测试直接调用阻塞命令体，不启动 Tauri 运行时或窗口。

### 4.8 桌面剪贴板（9）

`src-tauri/src/clipboard.rs` 的内联测试，不依赖真实剪贴板：PNG 编码后 alpha 往返；101 MP 与单边 30001 px 拒绝、99,990,000 px 通过；32 位 BI_RGB DIB 解码为不透明；BITMAPV5HEADER 解析；同内容去重；21 项保留为 20；按字节预算淘汰；清空计数；`clip-` 文件名时间戳格式。

---

## 5. 桌面手工冒烟（2026-12-03，9/9 通过）

夹具生成：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1
```

默认生成到 `%TEMP%\image-viewer-smoke`；`-Force` 重建。夹具包含 JPG / PNG / WebP / GIF、多尺寸、中文与空格文件名、损坏文件、非图片文件、两个子目录（含空目录）、100 张 bulk 图、一张 4000×3000 大图。

清单：

1. 打开文件夹弹系统目录选择框；选含 JPG/PNG/WebP/GIF 的目录后出缩略图。
2. 左侧子文件夹可进入，"↑ 上一级"可返回，单层不递归。
3. 滚动到底再回，视口外不挂载、不重复解码到卡顿。
4. 单击选中（高亮 + 信息面板更新），方向键移动，双击进大图，Esc 回网格。
5. 预览滚轮以鼠标为锚点缩放（10%–800%），`+/-`、`0`、`1`、`←/→`、拖拽平移正常。
6. 信息面板字段齐全且无 EXIF；`I` 可折叠。
7. 5 种排序 + 升降序；格式 / 最小宽高 / 大小筛选即时生效且计数一致；重置筛选恢复全量。
8. 损坏 `.jpg` 进错误计数、不崩溃；网格解码失败显示"无法解码"占位。
9. 小/中/大三档切换后列数重排正常；拉伸窗口列数与预览"适应窗口"跟随。

这是手工目测，不是自动化 E2E。

### 5.1 打包版安装与 open 回归（2026-12-03）

- `npm run tauri build` 成功，NSIS 与 MSI 均生成（见 §2.1）。
- NSIS 包按 per-user 安装，实际位置：`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。
- 发现原 `resolve_desktop_exe` 只找 `Image Viewer.exe`，与实际文件名不符；已改为每个候选目录依次查 `image-viewer-desktop.exe` 与 `Image Viewer.exe`，并把 `%LOCALAPPDATA%\Image Viewer` 放在 `Programs` 子目录之前。
- 改动后重新 `cargo test`：当时 90 通过；`cargo build --release` 成功。
- 冷启动：应用未运行时 `image-viewer open png-05-1920x1080.png` → JSON `status=success`，进程数 0→1。
- 单实例转发：应用已运行时再 `open jpg-00.jpg` → JSON `status=success`，进程数仍为 1。
- 版本：`image-viewer --version` 与安装版 exe 的 `ProductVersion` 均为 `1.0.0`（版本数字为 2026-12-03 快照，后续 1.0.1 补测见 §5.11）。
- SmartScreen、UAC 与安装向导已在 1.0.1 上补测（§5.11）：首次运行安装包有 SmartScreen，无 UAC，默认路径与立即启动项符合预期，同哈希第二次运行无 SmartScreen。应用运行中卸载已在 1.0.1 上复跑两轮（§5.12）：未出现单独的“应用正在运行”警告，普通确认页与进度页的文案和按钮已读取，第一轮进程日志记录应用在卸载事务中 1→0、卸载器退出码 0；精确点击时刻和有效对话框截图未保留。`/D` 自定义目录已决定跳过（非产品契约，理由见 `docs/ACCEPTANCE_INSTALL.md` §C3）。开始菜单快捷方式、MSI 安装目录写权限、MSI 修复与升级已在 §5.3 / §5.6 实测；共存 A/B 轮见 §5.8–§5.9（修复前 1.0.0 包），修复版 1.0.1 复测见 §5.10。

上述未测项的验收步骤、判定口径与记录表见 [`docs/ACCEPTANCE_INSTALL.md`](docs/ACCEPTANCE_INSTALL.md)。该清单**执行完成（含跳过项）**：NSIS 卸载 / 全新安装 / 维护安装 / 静默安装与卸载、MSI 安装 / 卸载 / 修复 / 升级已实测（§5.2–§5.6），共存 A、B 两轮已测（§5.8–§5.9），1.0.1 修复版 A/B、SmartScreen / UAC / 向导与运行中卸载两轮复跑已记录（§5.10–§5.12）；多用户验证（标准用户、中文用户名、K3）见 §5.13；K3 的交互证据（UAC 文案与取消分支）已决定跳过，跨用户卸载的 ARP 时点已补采样；M2/M4/M5 与 J1/J2 见 §5.14，M1 与 `/D` 记录为跳过。

### 5.2 NSIS 卸载实测（2026-12-04）

环境：Windows 11 宿主机；卸载对象为 2026-12-03 的 NSIS 安装（`%LOCALAPPDATA%\Image Viewer`，`image-viewer-desktop.exe` 11,162,112 B、`uninstall.exe` 80,934 B）。

操作：PowerShell 直接执行 `& "$env:LOCALAPPDATA\Image Viewer\uninstall.exe"`，同一会话连续执行两次，两次均无 stdout / stderr 输出。**未记录**是否出现确认窗口、提示文案与耗时（执行人未观察），§F1 的这部分仍缺。

结果：

| 检查项 | 实际 | 结论 |
| --- | --- | --- |
| 安装目录 | `C:\Users\xheih\AppData\Local\Image Viewer` 已不存在 | 清理 |
| HKCU 卸载登记 | 无 `DisplayName -like '*Image Viewer*'` 条目 | 清理 |
| HKLM 卸载登记 | 无条目 | 清理 |
| 开始菜单快捷方式 | 无 `*Image Viewer*` 快捷方式 | 清理 |
| 桌面快捷方式 | 无 | 清理 |
| 缓存 | `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs` 保留；6,044 个文件，共 26.4 MB | 保留（未承诺删除） |
| CLI `open` | `status=error`、`errors[0].code=APP_NOT_FOUND`、退出码 2、stderr 空 | 符合契约 |
| CLI 自身 | 能正常执行并输出 JSON | 不受卸载影响 |

未覆盖：静默卸载 `/S` 的退出码（清单 §C4）；卸载时应用正在运行（§F5）；卸载后重装（§F6）；升级安装；MSI 安装与卸载。卸载是否应清除缓存没有契约规定，本次只记录"保留"这一事实；是否写入 README / SECURITY 待定。

### 5.3 NSIS 全新安装实测（2026-12-04）

对象：`Image Viewer_1.0.0_x64-setup.exe`，SHA-256 `adf3379f…b7375c4`，与 §2.1 记录一致（交互安装，非静默）。安装前机器处于 §5.2 卸载后的干净状态。

结果：

| 检查项 | 实际 |
| --- | --- |
| 安装目录内容 | 仅两文件：`image-viewer-desktop.exe` 11,162,112 B（12-03 18:26）、`uninstall.exe` 80,934 B（12-04 15:29） |
| 桌面 exe SHA-256 | `92717926d33a600f0b6c64d5ba1041fc69f703cc3154889473809cb8341190f5` |
| VersionInfo | `ProductVersion` 1.0.0 / `FileVersion` 1.0.0 / `ProductName` Image Viewer / `CompanyName` Micro Tools Lab |
| HKCU 卸载登记 | 一条：DisplayName `Image Viewer`、DisplayVersion 1.0.0、Publisher `Micro Tools Lab`、PSChildName `Image Viewer`；`InstallLocation` 值带字面引号 `"C:\Users\xheih\AppData\Local\Image Viewer"`；`UninstallString` `"C:\Users\xheih\AppData\Local\Image Viewer\uninstall.exe"` |
| 开始菜单快捷方式 | 存在：`%APPDATA%\Microsoft\Windows\Start Menu\Programs\Image Viewer.lnk`；目标 `C:\Users\xheih\AppData\Local\Image Viewer\image-viewer-desktop.exe`，工作目录 `C:\Users\xheih\AppData\Local\Image Viewer` |
| 桌面快捷方式 | 存在：`C:\Users\xheih\Desktop\Image Viewer.lnk`；目标与工作目录同上 |
| HKLM 卸载登记 | 无 `DisplayName -like '*Image Viewer*'` 条目 |
| `--version` | `image-viewer 1.0.0` 文本，退出码 0（文本输出，非 JSON） |
| `open` 冷启动 | `status=success`、`data.path` 绝对路径正斜杠、退出码 0；进程数 0→1；进程路径为 `C:\Users\xheih\AppData\Local\Image Viewer\image-viewer-desktop.exe` |
| `open` 第二次（另一张图） | `status=success`；进程数仍为 1（单实例转发） |

未覆盖：安装时的 UAC 与 SmartScreen 观察、向导默认路径与完成页（§B2/§B3，执行人未记录）；安装后首次启动的窗口行为（§B7 只核对了 `open` 起的进程路径）；缓存目录未重新统计（沿用 §5.2 的 6,044 文件 / 26.4 MB）。

`InstallLocation` 是否应含引号未作判断：这是 NSIS 写出的原值，按"记录实际"保留；若后续有工具消费该值，需要单独评估。

### 5.4 同版本维护安装（2026-12-04）

前置：§5.3 安装完成，应用运行中（PID 69580）。操作：双击同一个 `Image Viewer_1.0.0_x64-setup.exe`，出现 NSIS 维护页 "Already Installed"，选择 `Add/Reinstall components`，Next。

结果（第一次尝试，应用运行中，点击取消）：

| 检查项 | 实际 |
| --- | --- |
| 安装器提示 | "Image Viewer is running! Click OK to kill it"（确定 / 取消） |
| 点击取消后 | "Installation Aborted — Setup was not completed successfully. Image Viewer is running! Please close it first then try again."；进度条停在中途，向导不再继续 |
| 进程 | PID 69580 未被结束 |
| 安装目录 | 两文件 mtime 未变：`image-viewer-desktop.exe` 12-03 18:26:48、`uninstall.exe` 12-04 15:29:09 |
| HKCU 卸载登记 | 仍一条，DisplayVersion 1.0.0 |
| `open` | `status=success`、退出码 0；进程数仍为 1 |

结论（应用运行中）：同版本维护安装不会静默覆盖。选取消即中止，安装器不改文件、不结束进程。选"确定"会结束进程并继续，该分支未测。

第二次尝试（关闭应用，进程数 0）：维护页 → `Add/Reinstall components` → 无 running 提示 → 到完成页。结果：

| 检查项 | 实际 |
| --- | --- |
| 安装目录 | 仍两个文件，无 `-1` 副本或其他残留 |
| `uninstall.exe` | CreationTime 15:29:09（未变）、LastWriteTime 15:42:45（首次安装为 15:29:09） |
| `image-viewer-desktop.exe` | LastWriteTime 仍 12-03 18:26:48；未用其他手段证明本次被重写 |
| HKCU 卸载登记 | 仍一条，DisplayVersion 1.0.0 |
| `open` | `status=success`、退出码 0；进程数 1 |

解释：NSIS 解包时会保留包内文件的原始时间，桌面 exe 的 mtime 是构建时间（12-03 18:26:48）；`uninstall.exe` 由安装器现场生成，所以它的写时间能反映本次安装（15:42:45）。因此 **LastWriteTime 不能用来判断主程序是否被替换**，本次主程序是否重写未单独证明，但其内容与版本未变。

更正记录：首次观察时把中止页误记为完成页，按截图与实际时间戳已更正为"被安装器中止"，前面的"完成但未重写文件"结论作废。

### 5.5 NSIS 静默安装与卸载（2026-12-04）

前置：§5.4 结束，先 `Stop-Process` 至进程数 0。

静默卸载（清单 §C4）：

```powershell
$p = Start-Process -FilePath "$env:LOCALAPPDATA\Image Viewer\uninstall.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

结果：退出码 0；3 秒后 `Test-Path "$env:LOCALAPPDATA\Image Viewer"` 为 `False`（目录已删除）；HKCU 与 HKLM 的 `DisplayName -like '*Image Viewer*'` 查询均无条目。**注册表仍有残留：** `HKCU\Software\Micro Tools Lab\Image Viewer` 保留 `InstallDir`、`Installer Language`、`Desktop Shortcut`、`Start Menu Shortcut` 等值（根据 §5.6 的 AppSearch 结果推断，ARP 清理不等于注册表清理）。

静默安装（清单 §C1，从干净状态）：

```powershell
$p = Start-Process -FilePath "...\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

结果：

| 检查项 | 实际 |
| --- | --- |
| 退出码 | 0 |
| 安装目录 | 两文件：`image-viewer-desktop.exe` 11,162,112 B（mtime 12-03 18:26:48，包内时间）、`uninstall.exe` 80,934 B（15:57:37） |
| 进程 | 安装完成后无实例启动（静默安装不自动启动应用） |
| HKCU 卸载登记 | 一条，1.0.0 |
| 快捷方式 | 开始菜单与桌面 `.lnk` 均存在，路径与 §5.3 相同 |
| `open` | `status=success`、退出码 0、进程数 1 |

应用运行中执行静默安装（清单 §C2）：应用有 1 个实例时执行同一 `/S` 命令。

结果：退出码 0；3 秒后进程数 1 → 0（**静默模式直接结束运行中的实例，没有交互提示**）；`uninstall.exe` 写时间更新为 16:01:13；桌面 exe 仍为包内时间 12-03 18:26:48。这与交互模式"提示并等待用户确认"不同，属静默安装的既有行为，记录在案。

未覆盖：`/D` 自定义目录（§C3，已决定跳过）；静默安装是否出现任何 UI（`/S` 下未目测到窗口）。

### 5.6 MSI 安装、卸载、修复与升级实测（2026-12-04）

对象：`Image Viewer_1.0.0_x64_en-US.msi`。安装前 NSIS 已按 §5.5 静默卸载。管理员权限执行 `msiexec /i ... /qn /l*v %TEMP%\iv-msi-install.log`，退出码 0。

结果：

| 检查项 | 实际 |
| --- | --- |
| `ALLUSERS` | 1（per-machine 登记） |
| `INSTALLDIR` | `C:\Users\xheih\AppData\Local\Image Viewer\`（per-user 路径） |
| 安装文件 | `image-viewer-desktop.exe` 11,162,112 B（mtime 12-03 18:27）、`Uninstall Image Viewer.lnk` 982 B |
| HKLM 卸载登记 | 一条，ProductCode `{EFA67D1C-2146-427B-9330-3FB625233BAB}`，DisplayVersion 1.0.0，Publisher `Micro Tools Lab`，InstallLocation 为上述路径 |
| HKCU 卸载登记 | 无 |
| 开始菜单快捷方式 | `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Image Viewer\Image Viewer.lnk` |
| 桌面快捷方式 | `C:\Users\Public\Desktop\Image Viewer.lnk` |
| PATH | Machine 与 User 均无新增条目（未改 PATH） |
| 版本 | ProductVersion / FileVersion 1.0.0、ProductName Image Viewer |

**异常与来源：** 日志 130–143 行显示 `AppSearch` 在 `CostFinalize` 之前 "Adding INSTALLDIR property"，值为 `C:\Users\xheih\AppData\Local\Image Viewer`；日志 404 行安装时又向 `HKCU\Software\Micro Tools Lab\Image Viewer\InstallDir` 写入同一值。安装前该键已存在（`AppSearch` 在安装前就读到了它；键中还有 `Installer Language` 等由 NSIS 写入的值），说明 NSIS 卸载（至少 §5.5 的静默路径）没有清理 `HKCU\Software\Micro Tools Lab\Image Viewer`。MSI 的 AppSearch 读取了它，把 **ALLUSERS=1 的机器级安装导向了当前用户的 profile**。

风险：其他用户能看到 HKLM 卸载项和公共桌面快捷方式，但程序文件在 `xheih` 名下；由其他管理员卸载会删除该用户目录中的文件。Windows 的"所有用户"预期与 per-user 实际路径不一致。

**决定性实验（2026-12-04 16:13）：** 卸载 MSI（`/x`）退出码 0、安装目录删除；卸载后 `HKCU\Software\Micro Tools Lab\Image Viewer` 仍存在，剩 `(default)` 与 `Installer Language`。手工删除该键后重装 MSI：`ALLUSERS = 1`、`INSTALLDIR = C:\Program Files\Image Viewer\`（日志 180 / 468 / 475 行），实际目录为 `C:\Program Files\Image Viewer`，`%LOCALAPPDATA%\Image Viewer` 不存在。

结论：MSI 在干净环境下按 per-machine 安装到 Program Files；此前的 LOCALAPPDATA 路径是 **NSIS 卸载残留的 `InstallDir` 被 MSI `AppSearch` 继承**所致。两个行为都需要记录：NSIS 卸载不清理 `HKCU\Software\Micro Tools Lab\Image Viewer`；MSI 无条件采用该键中的 `InstallDir`，即使 `ALLUSERS=1`。后果：先装 NSIS、卸载后再装 MSI，会得到"机器级登记 + 当前用户目录文件"；多用户机器上，其他用户能看到 HKLM 卸载项与公共桌面快捷方式，却访问不到文件，卸载还会删除该用户目录中的文件。

干净 per-machine 安装的结果：

| 检查项 | 实际 |
| --- | --- |
| `INSTALLDIR` | `C:\Program Files\Image Viewer\`（`ALLUSERS = 1`，日志 180 / 468 / 475 行） |
| 版本 | ProductVersion / FileVersion 1.0.0、ProductName Image Viewer |
| 目录内容 | 仅两文件：`image-viewer-desktop.exe` 11,162,112 B（12-03 18:27:06）、`Uninstall Image Viewer.lnk` 964 B（16:13:56） |
| HKLM 卸载登记 | 一条，ProductCode `{EFA67D1C-2146-427B-9330-3FB625233BAB}`，InstallLocation `C:\Program Files\Image Viewer\` |
| HKCU 安装注册表 | `InstallDir = C:\Program Files\Image Viewer\`、`Desktop Shortcut` / `Uninstaller Shortcut` / `Start Menu Shortcut` = 1（MSI 自己写入，非残留） |
| 开始菜单快捷方式 | `C:\ProgramData\Microsoft\Windows\Start Menu\Programs\Image Viewer\Image Viewer.lnk` |
| 桌面快捷方式 | `C:\Users\Public\Desktop\Image Viewer.lnk` |
| `open`（冷启动） | `status=success`、退出码 0；进程路径 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`（CLI 的 `PROGRAMFILES` 分支首次实际走到）；进程数 0→1 |
| `open`（第二次） | `status=success`；进程数仍为 1（单实例转发） |
| ACL | 继承 Program Files 默认 ACL：Users `(RX)`，Administrators / SYSTEM / TrustedInstaller `(F)`；写探测在非提权窗口执行（`IsInRole(Administrator)` = `False`），`New-Item` 失败、`Test-Path` 为 `False`，即标准用户不可写 |

**MSI 卸载（2026-12-04）：** 管理员权限执行：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/x','{EFA67D1C-2146-427B-9330-3FB625233BAB}','/qn','/l*v',"$env:TEMP\iv-msi-uninstall2.log") -Wait -PassThru; $p.ExitCode
```

结果：

| 检查项 | 实际 |
| --- | --- |
| 退出码 | 0（`/qn`，日志 `%TEMP%\iv-msi-uninstall2.log`） |
| 安装目录 | 3 秒后 `Test-Path "C:\Program Files\Image Viewer"` 为 `False` |
| HKLM 卸载登记 | 无（64 位视图按 `DisplayName -like '*Image Viewer*'` 查询为空） |
| HKCU 卸载登记 | 无 |
| `HKCU\Software\Micro Tools Lab\Image Viewer` | 已删除；父键 `HKCU\Software\Micro Tools Lab` 也不存在（两个 `Test-Path` 均为 `False`；此前 `Get-ItemProperty` 空输出不能作为证据，`-ErrorAction SilentlyContinue` 会吞"找不到路径"） |
| 开始菜单快捷方式 | `ProgramData\Microsoft\Windows\Start Menu\Programs` 下无 Image Viewer `.lnk` |
| 桌面快捷方式 | `C:\Users\Public\Desktop` 下无 `.lnk` |
| 其他路径 | `%LOCALAPPDATA%\Image Viewer`、`%LOCALAPPDATA%\Programs\Image Viewer` 均不存在 |
| 缓存残留 | 保留：`%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs` 6,065 文件 / 28,795,606 B（约 27.5 MB） |
| `open` | `status=error`、`data=null`、`errors[0].code=APP_NOT_FOUND`、退出码 2、stderr 空、进程数 0 |

备注：缓存从 §5.2 的 6,044 文件 / 26.4 MB 增至 6,065 / 27.5 MB，差 21 个文件；推测与 MSI 安装后两次 `open` 时网格生成的缩略图有关，未逐文件核对。两种安装包的卸载都不清缓存。

与 16:13 第一次卸载的差异：那次卸载后 `HKCU\Software\Micro Tools Lab\Image Viewer` 仍剩 `(default)` 与 `Installer Language`（该键最初由 NSIS 写入）；本次是干净键重装后卸载，键与父键均不存在。差异来源未进一步定位，结论只写到"本次无残留"。

**MSI 修复（2026-12-04）：** 从干净状态重装 MSI（同上 `/i` 命令，日志 `%TEMP%\iv-msi-reinstall.log`），随后管理员执行：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/fvomus','{EFA67D1C-2146-427B-9330-3FB625233BAB}','/qn','/l*v',"$env:TEMP\iv-msi-repair.log") -Wait -PassThru; $p.ExitCode
```

结果：

| 检查项 | 实际 |
| --- | --- |
| 重装（前置） | 退出码 0；装回 `C:\Program Files\Image Viewer`；HKLM ARP 一条（同一 ProductCode、1.0.0、InstallLocation `C:\Program Files\Image Viewer\`） |
| 修复退出码 | 0 |
| 目录 / ARP | 均不变 |
| 主程序 mtime | 修复前后均为 2026-12-03 18:27:06（包内时间），**文件未被重写** |
| `open` | `status=success`、退出码 0、进程路径 `C:\Program Files\Image Viewer\image-viewer-desktop.exe` |

解释：`/fvomus` 中 `o` 的重装条件是"文件缺失或已安装版本更旧"，同版本且文件存在时不重写，因此 mtime 不变不能判为修复失败。

**补回实验（同日）：** 把主程序改名为 `image-viewer-desktop.exe.bak`，再执行同一 `/fvomus` 命令：

| 检查项 | 实际 |
| --- | --- |
| 修复退出码 | 0（日志 `%TEMP%\iv-msi-repair2.log`） |
| 文件恢复 | `image-viewer-desktop.exe` 重新出现，11,162,112 B，mtime 2026-12-03 18:27:06（包内时间） |
| `open` | `status=success`、退出码 0（该轮旧实例仍在运行，属单实例转发；新 exe 的冷启动见上一轮修复） |
| 残留与删除 | `.bak` 为测试残留。删除失败原因：改名时应用仍在运行，进程映像即被改名的文件（image section 句柄不允许删除）；表现为提权窗口 `Remove-Item` 报 Access denied、`[IO.File]::Open(..., ReadWrite, ReadWrite,Delete)` 报"正在被另一进程使用"，而目录可写、ACL 正常、属性仅 Archive。`Stop-Process` 后 `Remove-Item` 成功，`Test-Path` 为 `False` |

结论：修复对缺失文件有效（`o` 模式正确触发重装）。

**MSI 升级（2026-12-04，1.0.0 → 1.0.1）：** 四处版本改为 1.0.1，`node scripts/check-versions.mjs` 输出 `OK: 4 declarations agree on 1.0.1.`。`npm run tauri build` 首次在 NSIS 打包阶段下载 `nsis_tauri_utils.zip`（GitHub）超时失败；Rust 编译已成功，桌面 exe 已是 1.0.1。改用 `npm run tauri build -- --bundles msi` 成功，生成 `Image Viewer_1.0.1_x64_en-US.msi`，3,776,512 B，SHA-256 `99aa3efeafaa346ec33911dd91a8c45d37aa5a6aa1bd976dff4f5059c2069de5`。

安装：非管理员窗口直接执行 `msiexec /i ... /qn` 返回 **1603**（静默模式无法弹 UAC，属环境限制，不是包缺陷）；管理员窗口执行同一命令退出码 0（日志 `%TEMP%\iv-msi-upgrade.log`）。

| 检查项 | 实际 |
| --- | --- |
| ARP | 恰好一条，DisplayVersion 1.0.1，InstallLocation `C:\Program Files\Image Viewer\` |
| ProductCode | 新 `{28BFC220-80A5-43E2-8513-869C7817D6B4}`；旧 `{EFA67D1C-2146-427B-9330-3FB625233BAB}` 已不存在 |
| 安装目录 | `image-viewer-desktop.exe` 11,162,112 B、`Uninstall Image Viewer.lnk` 964 B；无两份并存 |
| ProductVersion | 1.0.1 |
| `%LOCALAPPDATA%\Image Viewer` | 不存在 |
| `open` | `status=success`、退出码 0、进程路径 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`；运行中 exe 的 ProductVersion = 1.0.1 |

备注：安装目录里的 0 B `probe.txt`（16:47:50）是 ACL 诊断用的探针文件，非 MSI 产物，卸载前已删除。

卸载 1.0.1：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/x','{28BFC220-80A5-43E2-8513-869C7817D6B4}','/qn','/l*v',"$env:TEMP\iv-msi-uninstall-101.log") -Wait -PassThru; $p.ExitCode
```

结果：退出码 0；安装目录删除；HKLM/HKCU ARP 均 0 条；`HKCU\Software\Micro Tools Lab\Image Viewer` 不存在；公共桌面与 ProgramData 开始菜单无快捷方式；`%LOCALAPPDATA%\Image Viewer` 不存在；`open` → `APP_NOT_FOUND`、退出码 2、进程数 0。

收尾：四处版本已改回 1.0.0，`check-versions` 输出 `OK: 4 declarations agree on 1.0.0.`。升级构建覆盖了 `target\release\image-viewer-desktop.exe`：现为 1.0.1 构建，11,162,112 B，SHA-256 `9bc3c3a170d191304d0818b64e3dc8c8876de39deefc3dc8ae1092c35aedc3ae`，mtime 2026-12-04 16:56:30。1.0.0 的 MSI / NSIS 产物哈希未变（`9da18b60…` / `adf3379f…`）；1.0.1 MSI 保留在 bundle 目录作证据。`src-tauri\Cargo.lock` 在 1.0.1 构建中被更新，下次构建会随 1.0.0 清单自动回写。

### 5.7 发布校验脚本 `release-hashes.ps1`（2026-12-04）

签名暂缓后，发布完整性校验由 `scripts\release-hashes.ps1` 生成 `SHA256SUMS.txt`。本次为第一次运行，使用绝对输出路径（同时验证 `-Output` 能接受绝对路径）。

命令（宿主机 Windows PowerShell 5.1）：

```powershell
powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1 -Version 1.0.1 -Output "$env:TEMP\SHA256SUMS-1.0.1.txt"
```

退出码 0，stdout：

```text
WARNING: missing, skipped: apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe
99aa3efeafaa346ec33911dd91a8c45d37aa5a6aa1bd976dff4f5059c2069de5  apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.1_x64_en-US.msi
9bc3c3a170d191304d0818b64e3dc8c8876de39deefc3dc8ae1092c35aedc3ae  apps\desktop\src-tauri\target\release\image-viewer-desktop.exe
3a24b8a904620b4171f6da5870aa7fde214ca05d26a9d17faa96a7dfb0a41e36  target\release\image-viewer.exe
Wrote C:\Users\xheih\AppData\Local\Temp\SHA256SUMS-1.0.1.txt with 3 entries (version 1.0.1)
```

`SHA256SUMS-1.0.1.txt` 内容为上面中间三行（哈希 + 两个空格 + 仓库相对路径，反斜杠），顺序与 stdout 相同，不含 WARNING 与 `Wrote` 行。

判定：

- 退出码 0；文件确实写到 `%TEMP%`，未落到仓库根目录。
- 三条哈希与首次失败运行为同一组值，说明两次之间没有重新构建产物。
- NSIS 缺失警告符合现状：1.0.1 只构建过 MSI，没有 1.0.1 的 NSIS 安装包。
- 未签名状态下的校验链路成立：`Get-FileHash <文件> -Algorithm SHA256` 的结果可直接与清单逐行比对。

**首次运行失败并修复的 bug：** 原脚本第 59 行 `$outPath = Join-Path $root $Output` 在 Windows PowerShell 5.1 下对已带盘符的 `$Output` 只做字符串拼接，得到 `D:\...\C:\Users\...\SHA256SUMS-1.0.1.txt`；`Set-Content` 把它解释为文件 `D:\...\C:` 的备用数据流，报 `Could not open the alternate data stream`，文件未写出（三条哈希本身已经算对）。现改为先用 `[System.IO.Path]::IsPathRooted` 判断，绝对路径直接用，相对路径才拼 `$root`；另加输出目录存在性检查。修复后复跑通过。

附注：1.0.1 MSI 与 1.0.0 MSI 大小同为 3,776,512 B，但哈希不同（`99aa3efe…` vs `9da18b60…`）。版本字符串等长，不能凭文件大小判断是哪个版本。

**1.0.1 重建后复跑（2026-12-04）：** 上面记录的是升级测试产物（当时还没有 1.0.1 的 NSIS）。修复版重建后再次运行 `release-hashes.ps1`，四条产物齐全、退出码 0，写出仓库根 `SHA256SUMS.txt`；值见 §2.1（NSIS `11b54737…`、MSI `07c5b8a2…`、桌面 exe `c169ea17…`、CLI `3b4a7800…`），不再有 NSIS 缺失警告。

**1.1.0 发布清单扩展（2026-12-05）：** Skill ZIP 也纳入发布资产后，脚本清单从 4 条扩展到 5 条；`image-viewer-skill-1.1.0.zip` 位于仓库根并由 `.gitignore` 排除。退出码 0，5 条哈希写出 `SHA256SUMS.txt`，值见 §2.1。

### 5.8 NSIS 与 MSI 共存 A 轮：先装 NSIS 再装 MSI（2026-12-04）

清单：`docs/ACCEPTANCE_INSTALL.md` §9 I1。两包均为 1.0.0（**修复前**构建；1.0.1 修复版的 A/B 复测见 §5.10）。B 轮（MSI → NSIS）见 §5.9。

**起手基线：** `C:\Program Files\Image Viewer`、`%LOCALAPPDATA%\Image Viewer`、`%LOCALAPPDATA%\Programs\Image Viewer` 均不存在；`HKCU\Software\Micro Tools Lab\Image Viewer` 不存在；进程 0；HKLM / HKCU ARP 均 0 条。

**步骤 1：静默安装 NSIS**（`setup.exe /S`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| 安装目录 | `%LOCALAPPDATA%\Image Viewer` 存在；`C:\Program Files\Image Viewer` 不存在 |
| HKCU 注册表 | 键存在；默认值 = `C:\Users\xheih\AppData\Local\Image Viewer` |
| ARP | HKCU 一条（1.0.0，`InstallLocation` 为该目录）；HKLM 0 条 |
| 快捷方式 | 2 个：用户桌面、用户开始菜单 |

**步骤 2：管理员安装 MSI 1.0.0**（`msiexec /i ... /qn /l*v %TEMP%\iv-coexist-a.log`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| `ALLUSERS` | 1 |
| `INSTALLDIR` | `C:\Users\xheih\AppData\Local\Image Viewer\`（继承自 NSIS 写入的键） |
| 安装位置 | 仍只有 `%LOCALAPPDATA%\Image Viewer`；`C:\Program Files\Image Viewer` 不存在 |
| 目录内容 | `image-viewer-desktop.exe` 11,162,112 B、`Uninstall Image Viewer.lnk` 982 B、NSIS 的 `uninstall.exe` 80,934 B |
| ARP | HKLM 一条（ProductCode `{EFA67D1C-2146-427B-9330-3FB625233BAB}`，`InstallLocation` = 用户目录）；HKCU 一条；共 2 条 |
| 快捷方式 | 4 个：用户桌面、用户开始菜单、公共桌面、ProgramData 开始菜单 |
| `open` | `status=success`、退出码 0；进程路径 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe` |

未区分 MSI 是否重写了目录里的 `image-viewer-desktop.exe`：两包是同一构建、同字节，本轮没有记录 mtime。

**步骤 3：静默卸载 NSIS，保留 MSI**（`uninstall.exe /S`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| 目录 | `%LOCALAPPDATA%\Image Viewer` 仍存在，但只剩 MSI 的 `Uninstall Image Viewer.lnk` 982 B |
| 被连带删除 | `image-viewer-desktop.exe` 与 NSIS 自己的 `uninstall.exe` 均消失（该 exe 同时是 MSI 的安装文件） |
| ARP | HKLM 一条仍在，`InstallLocation` 仍指向该用户目录；HKCU 0 条 |
| HKCU 注册表 | 键仍在；默认值与 `InstallDir` 均仍指向 `C:\Users\xheih\AppData\Local\Image Viewer\` |
| 快捷方式 | 只剩公共桌面与 ProgramData 开始菜单两个 MSI 项 |
| `open` | `status=error`、`data=null`、`errors[0].code=APP_NOT_FOUND`、退出码 2；进程数 0 |

**步骤 4：管理员修复 MSI**（`msiexec /fvomus {EFA67D1C-...} /qn /l*v %TEMP%\iv-coexist-repair.log`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| 目录 | `image-viewer-desktop.exe` 11,162,112 B 与 `Uninstall Image Viewer.lnk` 982 B 恢复；仍在 `%LOCALAPPDATA%\Image Viewer` |
| ARP | HKLM 一条；HKCU 0 条；`C:\Program Files\Image Viewer` 仍不存在 |
| `open` | `status=success`、退出码 0、进程路径回到用户目录 |

**A 轮结论：** 机器级登记的 MSI 被 `AppSearch` 拽进 NSIS 的用户目录，两包实际共用一份文件；卸载 NSIS 会删掉 MSI 的主程序，而 HKLM 登记与 `InstallLocation` 仍指向该空目录，`open` 随即 `APP_NOT_FOUND`；修复可以补回主程序，但修复目标仍是用户目录。这与 §5.6 的机制一致，只是把后果从"卸载后装 MSI"扩展到了"卸载共存中的 NSIS"。

**与清单预期不一致的一处：** 原以为 NSIS 卸载会整目录删除，实际只删了它自己的文件，留下了 MSI 的快捷方式文件——目录因此没有被清空，但可执行文件照样没了。

**A 轮结束时机器状态：** MSI 仍登记（HKLM，1.0.0）并修复在 `%LOCALAPPDATA%\Image Viewer`；`C:\Program Files\Image Viewer` 不存在；`HKCU` 键残留默认值与 `InstallDir`；进程 0。B 轮开始前需卸载 MSI、删该键、确认目录消失。

**未覆盖：** 没有用第二个用户账号登录验证多用户后果（预期：其他用户能看到 HKLM 登记与公共桌面快捷方式，但访问不到 `xheih` 目录里的程序）。A 轮只用单用户账号。

日志：`%TEMP%\iv-coexist-a.log`、`%TEMP%\iv-coexist-repair.log`。

### 5.9 NSIS 与 MSI 共存 B 轮：先装 MSI 再装 NSIS（2026-12-04）

清单：`docs/ACCEPTANCE_INSTALL.md` §9 I2。两包均为 1.0.0。起手从 A 轮的不干净状态清场。

**步骤 1：清场。** 管理员 `/x {EFA67D1C-2146-427B-9330-3FB625233BAB} /qn` 退出码 0；删 `HKCU` 键。结果：三处目录均 `False`、键不存在、ARP 0 条、快捷方式 0。

**步骤 2：干净状态先装 MSI**（管理员 `/i ... /qn /l*v %TEMP%\iv-coexist-b-clean.log`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| `ALLUSERS` | 1 |
| `INSTALLDIR` | `C:\Program Files\Image Viewer\` |
| 目录 | 只有 `C:\Program Files\Image Viewer`；`%LOCALAPPDATA%\Image Viewer` 不存在 |
| 目录内容 | `image-viewer-desktop.exe` 11,162,112 B、`Uninstall Image Viewer.lnk` 964 B |
| ARP | HKLM 一条（1.0.0，`InstallLocation = C:\Program Files\Image Viewer\`）；HKCU 0 条 |

**步骤 3：再静默装 NSIS**（`setup.exe /S`），退出码 0。两份并存：

| 检查项 | 实际 |
| --- | --- |
| 两个目录 | `C:\Program Files\Image Viewer`（MSI，两文件）与 `%LOCALAPPDATA%\Image Viewer`（NSIS，`image-viewer-desktop.exe` 11,162,112 B + `uninstall.exe` 80,934 B）同时存在 |
| ARP | HKLM 一条 + HKCU 一条；`InstallLocation` 分别指向两个目录 |
| 快捷方式 | 4 个（用户桌面、用户开始菜单、公共桌面、ProgramData 开始菜单） |
| `open` | `status=success`、退出码 0；进程路径 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`；ProductVersion 1.0.0 |

**步骤 4：卸载 NSIS，保留 MSI**（`uninstall.exe /S`），退出码 0。

| 检查项 | 实际 |
| --- | --- |
| 目录 | 用户目录删除；`C:\Program Files\Image Viewer` 两文件完好 |
| ARP | HKLM 一条仍在；HKCU 0 条 |
| 快捷方式 | 剩 2 个 MSI 项 |
| HKCU 键 | 仍存在：`InstallDir = C:\Program Files\Image Viewer\`（MSI 步骤 2 写入）、默认值 = `C:\Users\xheih\AppData\Local\Image Viewer`（NSIS 写入，卸载未清） |
| `open` | `status=success`、退出码 0；进程路径 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`，按代码顺序改走 `PROGRAMFILES` 分支 |

**步骤 5：残键下对已安装的 MSI 做维护安装**（`/i ... /qn /l*v %TEMP%\iv-coexist-b2.log`），退出码 0，`ALLUSERS=1`。日志顺序：

```text
Adding INSTALLDIR = C:\Users\xheih\AppData\Local\Image Viewer
Modifying INSTALLDIR = C:\Program Files\Image Viewer\
Property INSTALLDIR = C:\Program Files\Image Viewer\
```

结果：仍装在 `C:\Program Files\Image Viewer`，用户目录不存在，ARP 一条。**残键只影响"全新安装"，不会把已安装的 MSI 迁到用户目录。**

**步骤 6：重装 NSIS，再卸载 MSI**（`/x ... /qn /l*v %TEMP%\iv-coexist-b-msi-uninstall.log`）。两次退出码均 0。

| 检查项 | 实际 |
| --- | --- |
| 目录 | `C:\Program Files\Image Viewer` 删除；`%LOCALAPPDATA%\Image Viewer` 保持两文件 |
| ARP | HKLM 0 条；HKCU 1 条 |
| 快捷方式 | 2 个（NSIS 的） |
| HKCU 键 | 仍存在，只剩默认值 = `C:\Users\xheih\AppData\Local\Image Viewer`；MSI 命名的值（含 `InstallDir`）已清除 |
| `open` | `status=success`、退出码 0；进程路径回到用户目录；ProductVersion 1.0.0 |

**步骤 7：收尾卸载 NSIS**，退出码 0：

```text
PROGRAM_FILES=False
LOCALAPPDATA_IMAGE_VIEWER=False
LOCALAPPDATA_PROGRAMS_IMAGE_VIEWER=False
HKCU_KEY=False
HKLM_ARP_COUNT=0
HKCU_ARP_COUNT=0
SHORTCUT_COUNT=0
CACHE_COUNT=6065
CACHE_BYTES=28795606
PROCESS_COUNT=0
```

`open` → `APP_NOT_FOUND`、退出码 2、进程数 0。

**B 轮结论：** 干净环境先装 MSI、再装 NSIS 时两份真正并存：两个目录各两文件、ARP 两条、快捷方式两套；`open` 按代码顺序先命中 `%LOCALAPPDATA%`，卸载 NSIS 后改走 `PROGRAMFILES`；双向交叉卸载都没有连带删除。A 轮的风险是**顺序相关**的：先装 NSIS（或留下指向用户目录的残键）再全新安装 MSI，才会被拽进用户目录。

**两处新增事实：**

1. **维护安装不重定向。** 日志先 `Adding INSTALLDIR` 为用户目录（读残键默认值），随后被现有安装覆盖为 `Modifying ... Program Files`，最终属性为 Program Files。A 轮的继承只发生在"该产品尚未安装"的全新安装。
2. **NSIS 卸载后是否残留键不固定。** B 轮收尾时 `HKCU\Software\Micro Tools Lab\Image Viewer` 整个不存在；§5.5 与 A 轮则残留多个值。B 轮卸载前该键只剩 NSIS 写入的默认值（MSI 卸载清掉了自己命名的值），NSIS 卸载清掉默认值后键为空并被删除。机制未进一步定位，只能写"与键中剩余值有关"。

**未覆盖：** 两轮都只用单用户账号；未测"NSIS 仍在安装、卸载 MSI 后立刻全新重装 MSI"——按 A 轮机制，默认值仍指向用户目录，预期会被继承，但本轮没做。日志：`%TEMP%\iv-coexist-b-clean.log`、`iv-coexist-b.log`、`iv-coexist-b2.log`、`iv-coexist-b-msi-uninstall.log`。

### 5.10 共存修复的构建与复测（1.0.1，2026-12-04）

**根因（上游模板，已核对源码）：** NSIS 安装时执行 `WriteRegStr SHCTX "${MANUPRODUCTKEY}" "" $INSTDIR`，即把安装目录写进 `HKCU\Software\Micro Tools Lab\Image Viewer` 的**默认值**；卸载时只有勾选"删除应用数据"才 `DeleteRegKey`（`installer.nsi`，Tauri CLI 2.13.0）。MSI 的 WiX 模板（同版本 `main.wxs`）在 `INSTALLDIR` 属性下按顺序搜索两条 HKCU 记录：先 NSIS 默认值，再 MSI 自己写的 `InstallDir`，**最后命中的生效**。NSIS 在装时只有默认值，于是 MSI 的 perMachine 安装被导向用户目录。

**修复：** 新增 `apps/desktop/src-tauri/wix/main.wxs`，从 Tauri CLI 2.13.0 的模板复制，只删除第一条搜索（NSIS 默认值），保留 `InstallDir` 搜索；`tauri.conf.json` 的 `bundle.windows` 增加 `wix.template = "wix/main.wxs"`。SPEC 新增 §2.1 安装与共存契约（安装位置自决、共存独立、卸载边界、`open` 顺序不变、改行为必须复跑 A/B）。

**为什么保留第二条搜索：** 已安装的 MSI 用它记住用户选择的目录，升级时不被重置；该值只由本产品的 MSI 写入。

**版本：** 定为 **1.0.1**（2026-12-04）。四处声明（根 `Cargo.toml`、`apps/desktop/package.json`、`tauri.conf.json`、`src-tauri/Cargo.toml`）均为 1.0.1，`node scripts/check-versions.mjs` 输出 `OK: 4 declarations agree on 1.0.1.`；`package-lock.json`、`App.tsx` 的版本占位与 `release-hashes.ps1` 注释同步。CLI 测试改为断言 `env!("CARGO_PKG_VERSION")`，`verify-skill.ps1` 的期望版本改读 `tauri.conf.json`（不依赖 `tool.json`）。两个 `Cargo.lock` 内的 `image-viewer-cli` / `image-viewer-desktop` 均已回写为 1.0.1；`tool.json` 已改为 1.0.1 / released。

**构建（2026-12-04，宿主机）：** `npm run tauri build` 首次成功，NSIS 组件下载未超时；NSIS 2,552,728 B、MSI 3,776,512 B；`cargo build --release` 通过。测试：`cargo test` 93/93、`npm run test` 44/44、桌面 parity 3/3、`verify-skill.ps1` `ALL PASS (78/78)`、`check-versions.mjs` 四处一致。四条产物哈希见 §2.1，`SHA256SUMS.txt` 与本构建一致。

**A 轮复测（修复版，先 NSIS 后 MSI）：** 静默装 NSIS 退出码 0；管理员装 MSI 退出码 0，`ALLUSERS=1`，`INSTALLDIR=C:\Program Files\Image Viewer\`，不再被 NSIS 目录继承。新 ProductCode `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`；`C:\Program Files\Image Viewer` 与 `%LOCALAPPDATA%\Image Viewer` 同时存在；ARP 为 HKLM 1 条 + HKCU 1 条；两次 `open` 均先命中用户目录（`open` 顺序未变）。

卸载 NSIS：

```text
NSIS_UNINSTALL_EXIT=0
LOCALAPPDATA_IMAGE_VIEWER=False
PROGRAM_FILES=True
PF_HASH_BEFORE=D10CED4E6ABBAF17276E49435F1014AE07FFA0366C2968D7E13A655500CDADF6
PF_HASH_AFTER =D10CED4E6ABBAF17276E49435F1014AE07FFA0366C2968D7E13A655500CDADF6
HKLM_ARP_COUNT=1
HKCU_ARP_COUNT=0
```

主程序哈希前后一致，即卸载 NSIS 未触碰 MSI 主程序；随后 `open` 改走 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`，退出码 0。

**B 轮复测（修复版，先 MSI 后 NSIS）：** 干净环境先装 MSI → `Program Files`，HKLM 一条；再装 NSIS → 用户目录出现，HKCU 一条。两目录各两文件，ARP 共两条，快捷方式共四份；并存时 `open` 命中用户目录。卸载 NSIS：MSI 主程序哈希不变，`open` 改走 `PROGRAMFILES`。重装 NSIS 后卸载 MSI：NSIS 两文件完好，ARP 只剩 HKCU 一条，`open` 回到用户目录。

**最终清场：**

```text
PROGRAM_FILES=False
LOCALAPPDATA_IMAGE_VIEWER=False
HKCU_KEY=False
HKLM_ARP_COUNT=0
HKCU_ARP_COUNT=0
PROCESS_COUNT=0
CACHE_COUNT=6065
CACHE_BYTES=28795606
```

最终 `open` → `APP_NOT_FOUND`，退出码 2。缓存保留 6,065 文件 / 28,795,606 B。

**判定：** 满足 `docs/ACCEPTANCE_INSTALL.md` §9 I4 第 5 条——先 NSIS 后 MSI 时 `INSTALLDIR` 为 `C:\Program Files\Image Viewer\`，卸载 NSIS 不改 MSI 主程序哈希、`open` 走 `PROGRAMFILES`。共存修复在 1.0.1 构建上通过 A/B 两轮复测（单用户账号）。

**未执行：** B 轮可选的"残键下维护安装"一次因 UAC 取消未执行，不影响 A/B 核心判定；SmartScreen / UAC / 向导页观察已在 1.0.1 上补测（§5.11），应用运行中卸载两轮复跑见 §5.12，多用户主路径见 §5.13；后两项仍需补的交互/时点证据已分别列在对应小节。`/D` 自定义目录已决定跳过（`docs/ACCEPTANCE_INSTALL.md` §C3）。

### 5.11 NSIS 交互安装：SmartScreen / UAC / 向导（1.0.1，2026-12-04）

**被测包：** `apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe`，2,552,728 B，SHA-256 `11b547373d3dbb6aba7622c7fd074ce9fa39d051801836b5405d00a273fc74cd`，`Get-AuthenticodeSignature` 为 `NotSigned`，与 §2.1 一致。

**操作：** 在资源管理器双击安装包，按安装向导完成安装；安装后从完成页启动应用。随后再次双击同一个、哈希未变的安装包。

**实际结果：**

- 首次双击出现 Windows SmartScreen 提示；执行人查看提示并点击继续运行，安装器随后正常启动。
- 安装过程未弹 UAC。该包按 per-user 安装，与 `docs\ACCEPTANCE_INSTALL.md` §B2 的预期一致。
- 默认安装位置为 `C:\Users\xheih\AppData\Local\Image Viewer`。向导允许修改目录；完成页提供立即启动选项，应用已启动。
- 同哈希第二次双击未再出现 SmartScreen，安装器直接启动。
- 安装完成后目录内为 `image-viewer-desktop.exe` 11,162,112 B 与 `uninstall.exe` 80,934 B；主程序 `ProductVersion` / `FileVersion` 均为 `1.0.1`。
- ARP 只有一条 Image Viewer 记录：版本 `1.0.1`，`InstallLocation` 为 `"C:\Users\xheih\AppData\Local\Image Viewer"`，卸载命令指向该目录的 `uninstall.exe`。桌面和当前用户开始菜单快捷方式均存在。

**判定：** SmartScreen、UAC、默认路径、目录可修改、完成页启动、安装产物、版本与 ARP 均符合验收口径。安装耗时、SmartScreen 提示原文和向导页数未逐项记录，不据此补写。

**同日后续：** 应用运行中卸载结果见 §5.12。

### 5.12 NSIS 应用运行中卸载（1.0.1，2026-12-04）

**前置：** 起手复核 `%LOCALAPPDATA%\Image Viewer`、`C:\Program Files\Image Viewer` 均不存在，应用进程 0，ARP 0。用 1.0.1 NSIS 包静默安装，退出码 0，再启动应用做两轮交互卸载复跑。

**第一轮：进程时序。** 应用 PID 77484，启动时间 `20:47:46.549721+08:00`；卸载器启动时间 `20:47:58.628`。进程监控日志 `%TEMP%\iv-f5-procs.log` 从 `20:47:57.722` 开始，应用进程数一直为 1，至 `20:48:13.421`；下一次采样 `20:48:13.638` 变为 0，转换间隔约 0.217 s。外围卸载器结束时间 `20:48:16.742`，退出码 0。未出现单独的 “Image Viewer is running!” 阻断提示，应用是在卸载事务中被关闭的。

第一轮卸载后：

- `%LOCALAPPDATA%\Image Viewer` 不存在；应用进程 0；HKCU/HKLM ARP 0 条；桌面与开始菜单的 Image Viewer `.lnk` 0 个。
- `HKCU\Software\Micro Tools Lab\Image Viewer` 仍存在：`(default)=C:\Users\xheih\AppData\Local\Image Viewer`，`Installer Language=1033`。
- 缓存目录 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs` 保留：6,080 文件 / 28,957,450 B。
- `image-viewer open png-05-1920x1080.png` 返回 `status=error`、`APP_NOT_FOUND`、退出码 2。

**第二轮：交互文案。** NSIS 再次静默安装，退出码 0；应用 PID 33248，启动时间约 `21:07:29`。卸载启动器 PID 5068，启动时间 `21:07:36.096`，`Un.exe` 窗口名为 `Image Viewer Uninstall`。首屏控件实际文字为：

- 标题：`Uninstall Image Viewer`
- 说明：`Remove Image Viewer from your computer.`
- 路径标签：`Uninstalling from:`
- 路径：`C:\Users\xheih\AppData\Local\Image Viewer\`
- 说明：`Image Viewer will be uninstalled from the following folder. Click Uninstall to start the uninstallation.`
- 复选框：`Delete the application data`
- 按钮：`Uninstall`、`Cancel`

没有出现单独的“应用正在运行”警告，直接进入普通卸载确认页。点击 `Uninstall` 时勾选了 `Delete the application data`；操作路径随后进入进度页，精确点击时刻没有可靠捕获。进度页实际文字为 `Uninstalling`、`Please wait while Image Viewer is being uninstalled.`，按钮为 `Show details`，并显示进度与 `Remove folder:` 路径。

尝试保存的 `%TEMP%\iv-f5-dialog-1.png` 实际内容是当前聊天屏幕，不是卸载器窗口，不能作为对话框截图证据；`%TEMP%\iv-f5-dialog-2.png` 未生成。

**最终复核（第二轮卸载后）：** `%LOCALAPPDATA%\Image Viewer` 与 `C:\Program Files\Image Viewer` 均不存在；应用进程 0；HKCU/HKLM ARP 0 条；Image Viewer 快捷方式 0；`Test-Path 'HKCU:\Software\Micro Tools Lab\Image Viewer'` 为 `False`；缓存仍为 6,080 文件 / 28,957,450 B；`open` → `APP_NOT_FOUND`、退出码 2。第一轮卸载后键仍在（该轮勾选状态未记录）；第二次勾选了 `Delete the application data`，键与父键被删除，与 `installer.nsi` 仅在勾选时才 `DeleteRegKey` 的行为一致。缓存目录位于 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`，不在该勾选清理的路径内，仍保留。

**判定：部分通过。** F5 的核心行为已完整观察：运行中不阻断卸载、没有单独的运行中警告、应用在卸载事务中自动退出、卸载器退出码 0、没有半删目录，目录/ARP/快捷方式/进程清理正确。仍缺的是精确点击时刻与有效对话框截图，因此保留“部分通过”，不把推导出的点击顺序写成时间戳证据。

### 5.13 多用户验证（1.0.1，2026-12-04）

**方法：** NSIS 多用户轮次未做完整注销登录，使用 `CreateProcessWithLogonW` + `LoadUserProfile` 在当前交互会话中以目标账户启动进程；验证了实际用户令牌、用户目录、HKCU、快捷方式与 `open`。K3 复跑轮次的启动方式没有记录，真实登录与上述方法无法确认；两轮都没有捕获安全桌面上的 UAC 文案，也都不能完全替代真机登录。测试结束后两个临时账户及配置文件均已删除。

**NSIS per-user（标准用户 `ivtest` 与中文用户名 `测试用户`）：**

| 项 | `ivtest` | `测试用户` |
| --- | --- | --- |
| `/S` 退出码 / 耗时 | 0 / 1.05 s | 0 / 1.37 s |
| `consent.exe` | 未观察到 | 未观察到 |
| `%LOCALAPPDATA%` | 该账户自己的目录 | 中文路径，正常创建 |
| 安装产物 | `image-viewer-desktop.exe` 11,162,112 B、`uninstall.exe` 80,934 B | 同左 |
| `ProductVersion` | 1.0.1 | 1.0.1 |
| ARP | HKCU 1 条，`InstallLocation` 为该用户 `%LOCALAPPDATA%\Image Viewer` | 同左 |
| 快捷方式 | 桌面 / 开始菜单各 1 | 同左 |
| `open` | `success`、退出码 0、进程路径为该用户安装目录 | `success`、退出码 0、从中文用户目录启动 |

**K3 标准用户安装 MSI：** `ivtest` 已确认启用、不是 Administrators 组成员；以该用户令牌执行 `whoami` 得到 `XHEIHEIHEI\ivtest`。第一次误用了 GitHub Release 规范化后的文件名 `Image.Viewer_1.0.1_x64_en-US.msi`，本地不存在，`msiexec` 返回 1619、耗时 37.59 s，且未出现 `consent.exe`；这是路径错误，不是 UAC 取消。

改用本地实际文件 `Image Viewer_1.0.1_x64_en-US.msi` 后，从 `ivtest` 启动观察到 `consent.exe`，安装退出码 0，耗时 18.05 s（结束约 `20:56:22.933`）。安装结果：`C:\Program Files\Image Viewer\image-viewer-desktop.exe` 存在且 `ProductVersion=1.0.1`；HKLM ARP 1 条，ProductCode `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`、`DisplayVersion=1.0.1`、`InstallLocation=C:\Program Files\Image Viewer\`；公共桌面快捷方式 `C:\Users\Public\Desktop\Image Viewer.lnk` 与公共开始菜单快捷方式均存在。从 `ivtest` 调用 CLI `open` 退出码 0，启动 PID 54980，路径为 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`。再次从该标准用户启动正确 MSI 也安装成功（PID 83748），Program Files 落点与 HKLM ARP 不变——1.0.1 的目录隔离在真实多用户令牌下复现。

**K3 交互证据（决定跳过）：** 安全桌面上的 UAC 标题、发布者文字、正文字段、按钮、是否需要输入管理员凭据均未捕获；"取消 UAC 后安装未发生"分支未执行。2026-12-04 曾准备第二轮（真实登录标准用户、把 MSI 复制到 `C:\Users\Public`、手机拍安全桌面），在启动 `msiexec` 前决定停止：本轮未创建标准用户、未安装 MSI，机器仍为未安装状态。清理脚本输出 `%TEMP%\iv-k3-cleanup.json`：`MsiExit=0`、`ProgramFiles=false`、`UserExists=false`、`ProfileCount=0`。

**K3 判定：跳过（交互证据不再补测）。** 批准分支、安装结果与目录隔离已实测通过，记录保留在上一段；UAC 文案与取消分支作为已知缺口保留，不把未执行写成"未观察到"或"被拒绝"，也不以"预期 UAC 会拒绝"代替实际观察。

**跨用户卸载：** `ivtest` 静默卸载自己的 NSIS，退出码 0、耗时 0.25 s；该用户的安装目录、HKCU ARP 与用户快捷方式清理；`HKCU\Software\Micro Tools Lab\Image Viewer` 仍保留（NSIS 已知残留，落在该用户 profile）；MSI 的 Program Files 主程序仍在。随后 `open` 返回 `success`，进程路径切换到 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`。**未采样：** "卸载 NSIS 后、卸载 MSI 前"这一精确时点的 HKLM ARP 值；该条已于同日补采样，见下一段。

**ARP 时点补采样（2026-12-04，管理员账户 `XHEIHEIHEI\xheih`）：** 为关闭上一条缺口，在单账户、管理员权限下按 MSI 安装 → NSIS 静默安装 → NSIS 静默卸载 → 查 ARP → MSI 卸载的顺序走一遍。退出码：MSI 安装 0、NSIS 安装 0、NSIS 卸载 0、MSI 卸载 0。关键时点（卸 NSIS 之后、卸 MSI 之前）：HKLM ARP 1 条，`PSChildName={32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`、`DisplayName=Image Viewer`、`DisplayVersion=1.0.1`、`InstallLocation=C:\Program Files\Image Viewer\`；`C:\Program Files\Image Viewer\image-viewer-desktop.exe` 存在，`%LOCALAPPDATA%\Image Viewer` 不存在；HKCU ARP 0 条——卸 NSIS 不影响 MSI 的机器级登记与安装目录。随后卸 MSI 退出码 0，清场：两处安装目录不存在、`HKCU\Software\Micro Tools Lab\Image Viewer` 不存在、HKLM/HKCU ARP 0 条、进程 0、快捷方式 0、`open` → `APP_NOT_FOUND`/2、缓存 6,080 文件 / 28,957,450 B。结果文件：`%TEMP%\iv-arp-timing-result.json`、`%TEMP%\iv-arp-timing.log`；临时脚本已删除，仓库无源码改动。

**补采样口径：** 这一轮使用的是当前管理员账户，不是重新登录 `ivtest`。它只补证"卸 NSIS 后、卸 MSI 前 MSI 的 HKLM 登记仍在且指向 Program Files"这一个时点，不代表重跑了整套跨用户流程；多用户流程的记录仍以本节的 `ivtest` / `测试用户` 轮次为准。

**判定：** NSIS per-user 在标准用户与中文用户名下通过；MSI 的目录隔离通过；K3 的交互证据项（UAC 文案、取消分支）按 2026-12-04 决定跳过，批准分支仍按实测记录；跨用户卸载的 ARP 时点已由管理员账户单机流程补采样（见上段），该缺口关闭，多用户流程本身未重跑。测试后机器安装目录、ARP、快捷方式、进程均为 0；`ivtest` 与对应 `Win32_UserProfile` 已再次明确不存在。缓存仍在 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`（6,080 文件 / 28,957,450 B），HKCU 的 `Micro Tools Lab\Image Viewer` 键不存在。

### 5.14 M2/M4/M5 与 J1/J2 验收（1.0.1，2026-12-04）

**对象与前置：** 1.0.1 NSIS（2,552,728 B）与 MSI（3,776,512 B）复制到 `C:\Users\Public\安装 测试`，目录名同时含中文和空格。起手 `C:\Program Files\Image Viewer`、`%LOCALAPPDATA%\Image Viewer` 均不存在，HKLM/HKCU ARP 0，应用进程 0。

**M2 路径含空格/中文：**

| 项 | 结果 |
| --- | --- |
| NSIS 安装 | 从中文+空格包路径静默安装，退出码 0、耗时 2.18 s |
| NSIS 产物 | `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe` 存在，`ProductVersion=1.0.1` |
| NSIS 卸载 | 退出码 0 |
| MSI 安装 | 从同一中文+空格目录静默安装，退出码 0、耗时 1.04 s |
| MSI 产物 | `C:\Program Files\Image Viewer\image-viewer-desktop.exe` 存在，`ProductVersion=1.0.1` |
| MSI 卸载 | 退出码 0 |

“路径按原样保留”指安装包所在路径可正常传给安装器；NSIS 实际目标仍是 per-user 的 `%LOCALAPPDATA%\Image Viewer`，MSI 目标仍是 `C:\Program Files\Image Viewer`。

**M4 断网安装：** 第一次尝试时 Tailscale 仍为 `Up`，不能证明完全离线，因此作废。第二次先将 WLAN 2 与 WSL 虚拟网卡设为 `Disabled`，并停止 Tailscale 服务；随后访问公开连通性地址超时，确认外网不可达。该状态下 NSIS 安装退出码 0、耗时 1.02 s；应用进程在 0.29 s 内出现，PID 87244，路径 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。这里只测到进程出现，没有测量窗口完成 WebView2 初始化并可交互的时间。机器已有 WebView2 `158.0.4370.33`。结束时 WLAN/WSL 恢复 `Up`，Tailscale 服务恢复 `Running`。

**M5 安装中途取消：** 从干净状态交互启动安装器，进入第二页。页面标题为 `Choose Install Location`，正文说明安装到列出的目录，输入框为 `%LOCALAPPDATA%\Image Viewer`，按钮为 `Browse...`、`< Back`、`Next >`、`Cancel`；显示 `Space available: 72.4 GB`、`Space required: 10.6 MB`。点击 `Cancel` 后安装器退出；立即检查：安装目录不存在、HKCU/HKLM ARP 0、应用键不存在、应用进程 0。宽匹配快捷方式查询只命中四个既有桌面文档/图片文件，没有安装器快捷方式。随后 `/S` 重装退出码 0，主程序 1.0.1，桌面与开始菜单 `.lnk` 各 1。

**J1 三种启动：** 从干净状态启动桌面快捷方式后进程数 1；再直接启动 exe，进程数仍 1；最后 CLI 对实际图片 `中文 名称 (1).png` 执行 `open`，返回 `status=success`、退出码 0，进程数仍 1。应用可访问性树显示选中并预览 `%TEMP%\image-viewer-smoke\中文 名称 (1).png`。执行包原命令传的是目录，CLI 按契约返回 `INVALID_ARGUMENT: path is not a regular file`；改用实际文件后通过。

**J2 文件关联：** `assoc .jpg` 输出 `.jpg=jpegfile`；`ftype` 中无 `Image Viewer`；HKCU 与 HKLM 的 `Software\Classes` 均无 `Image Viewer` 项。在资源管理器双击 `中文 名称 (1).png`，由既有默认程序 `WPS图片` 打开，标题为 `中文 名称 (1).png  WPS图片`；Image Viewer 进程数保持 1，没有接管关联。

**M1 磁盘空间不足：跳过。** 人为占满系统盘的风险高于收益；安装器不预检空间，包体为 3.8 MB 量级。

**F 清场：** NSIS 卸载退出码 0；MSI 已在 M2 卸载，因此对 ProductCode 再执行 `/x` 返回 `1605`（产品未安装，不是卸载失败）。NSIS 卸载后留下已知 HKCU 应用键，已手工删除。公共测试目录已删除；最终两个安装目录、HKCU/HKLM ARP、应用键、进程均为 0；用实际图片执行 `open` 返回 `APP_NOT_FOUND`、退出码 2；缓存 6,080 文件 / 28,957,450 B。

**G 回传表：**

| 字段 | 结果 |
| --- | --- |
| 前置四项（目录/键/进程/ARP） | 全部为空 / 0 |
| `$dir` 两个包的大小 | NSIS 2,552,728 B；MSI 3,776,512 B |
| M2：NSIS 退出码 / 版本 / 路径 | 0 / 1.0.1 / `%LOCALAPPDATA%\Image Viewer` |
| M2：MSI 退出码 / 版本 / 路径 | 0 / 1.0.1 / `C:\Program Files\Image Viewer` |
| M5：取消向导的页面文案与按钮 | `Choose Install Location`；`Browse...` / `< Back` / `Next >` / `Cancel` |
| M5：取消后残留 | 目录 0、ARP 0、应用键 0、进程 0、无安装器快捷方式 |
| M5：重装退出码 | 0；主程序 1.0.1；桌面/开始菜单快捷方式各 1 |
| M4：断网前网卡列表 | WLAN 2、WSL、Tailscale 为 Up；以太网、蓝牙 Disconnected |
| M4：断网后网卡状态 | WLAN 2、WSL Disabled；Tailscale 服务停止并从网卡列表消失；外网探测超时 |
| M4：离线安装退出码 / 是否报错 | 0 / 未报错，耗时 1.02 s |
| M4：应用进程是否出现、进程路径 | 是，0.29 s 内出现；`%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`；窗口可交互时间未测量 |
| M4：恢复后网卡状态 | WLAN 2、WSL、Tailscale 均 Up；Tailscale 服务 Running |
| J1：三种启动的进程数（1/1/1） | 1 / 1 / 1 |
| J1：`open` 是否切到目标图、退出码 | 是，`status=success`，退出码 0 |
| J2：`.jpg` 的 assoc 输出 | `.jpg=jpegfile` |
| J2：HKCU/HKLM Classes 是否有 Image Viewer | 均无 |
| J2：双击图片是否启动本应用 | 否；由 `WPS图片` 打开 |
| 清理：卸载退出码、四项检查、`open` 退出码 | NSIS 0；MSI 再卸载 1605（已不存在）；目录/键/ARP/进程均为 0；`APP_NOT_FOUND`/2 |
| 清理：缓存文件数 / 字节 | 6,080 / 28,957,450 B |

**判定：** M2、M4、M5、J1、J2 均通过；M1 按风险决定跳过。

### 5.15 预览视图旋转（SPEC_V1.2 §2，2026-12-04）

**对象：** 当前工作区的 Tauri 开发构建，版本声明仍为 1.0.1；功能契约见 `docs/SPEC_V1.2.md` §2。实现只在预览视图应用 CSS 旋转，不写回图片，不改 CLI、JSON、缩略图网格或信息面板。

**自动化：**

| 项 | 结果 |
| --- | --- |
| `npm run test` | 4 个测试文件通过，54/54；其中 `zoom.test.ts` 19/19 |
| 角度归一化 | `-90 → 270`、`450 → 90`、四次 90° → 0 |
| 角度换轴 | 90°/270° 交换宽高，0°/180° 保持宽高 |
| 按旋转包围盒 fit | 通过；90° 用例与未旋转 `fitScale` 明确区分 |
| 旋转后变换 | `centeredTransform` 保持 scale、清零 tx/ty；Vitest 已覆盖 |
| 角度标记 | 0° 空、90° `↻ 90°`、180° `↻ 180°`、270° `↺ 90°` |
| `npm run build` | `tsc --noEmit` 通过；Vite production build 通过 |

**Windows 手工验收：**

- 当前缩放 154% 时按 `Ctrl+]`，角度变为 90°，缩放仍为 154%；标题追加 `↻ 90°`；信息面板仍显示文件原始 `640 × 480`。
- 90° 下按 `0`，缩放变为 115%，旋转后的整图完整可见；按 `1` 回到 100%。
- 按 `Ctrl+[`，角度变为 270°，标题显示 `↺ 90°`；按 `R` 复位，标记消失且复位按钮禁用。
- 从 0° 连续四次 `Ctrl+]`，依次观察到 90°、180°、270°、0°；回到 0° 后图片内容与初始画面一致。整窗 PNG 的字节哈希会受鼠标光标和合成层影响，未将整窗字节哈希作为图片像素判据。
- 在 90° 状态按 `→` 切到下一张，角度自动归零；再按 `←` 返回原图，角度仍为 0°，未恢复先前旋转。
- 在网格视图依次按 `Ctrl+[`、`Ctrl+]`、`R`，前后无障碍树完全一致，没有旋转、缩放或选择变化。
- 原图 SHA-256 旋转前后均为 `B26844146B05543A69DA9547C95BE1C591319C9AD192501A891FCF87A21A3F49`；mtime 前后均为 `2026-12-02T17:07:00.6727091Z`；长度 54,056 B 未变。

**判定：** SPEC_V1.2 §2 的自动化 1–3 与手工 4–9 均完成；未提升版本号，也未修改 README 的 V1.0 范围声明。

---

### 5.16 从剪贴板打开（SPEC_V1.2 §3，2026-12-05）

**对象：** 当前工作区。验收时版本声明为 1.0.1；2026-12-05 已随发布准备升为 1.1.0（与旋转合并发布）。已完成 Windows 宿主机编译、自动化与 §3.5 手工验收。

**实现：**

- 新增 `apps/desktop/src-tauri/src/clipboard.rs`；命令 `open_clipboard_image`（`spawn_blocking`）。
- 读取顺序 `CF_PNG` → `CF_DIBV5` → `CF_DIB`；直连 Win32（`windows-sys 0.61`，Tauri 依赖树已有），不引入剪贴板封装 crate；理由：格式顺序与"解码前先看头部"需要显式控制。
- 解码复用 `image` crate（`src-tauri` 新增 `image` 的 `bmp` 特性，与 `thumbnail-engine` 的 0.25 统一）；统一重编码为 PNG（保留 alpha）。
- 头部宽高先经 `DecodeLimits::check_dimensions` 判定，再进解码器；剪贴板缓冲超过 `max_file_bytes` 时不复制。
- 32 位 BI_RGB DIB 的第四字节无 alpha 语义，解码后强制不透明（避免截图整张透明）；带 alpha 掩码的 DIBV5 与 CF_PNG 保留 alpha。
- 缓存目录 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\clipboard`（`IMAGE_VIEWER_CACHE_DIR` 覆盖时为其下 `clipboard`）；文件名 `clip-<yyyyMMdd-HHmmss-SSS>.png`，时间戳明确使用 UTC。
- 去重按编码后字节 SHA-256（同长度文件才比较哈希），命中则刷新 mtime；保留策略 20 个 / 512 MiB，按 mtime 从旧到新淘汰，刚写入项不淘汰。
- `clear_cache` 现在同时清空 `cache\clipboard`，返回值是两处删除数之和。
- 前端：工具栏新增 `从剪贴板打开`；网格与预览中 `Ctrl+V` 生效，焦点在 `INPUT` / `TEXTAREA` / `SELECT` / contentEditable 时不拦截；粘贴成功直接进入单项相册的 `Preview`（标题 `剪贴板图片`，副标题显示临时路径与编码后字节数）；`Esc` 关闭后原目录、筛选、选中项不变。
- **信息呈现决定：** 现有 `Preview` 是全屏覆盖层，右侧 `InfoPanel` 被它盖住。实现保持全屏布局，标题行显示 `剪贴板图片` 与像素尺寸，副标题显示临时文件路径和编码后字节数；SPEC §3.1 已按这个可见结构写明，不再要求改布局。
- 失败码与中文提示：`CLIPBOARD_NO_IMAGE` / `CLIPBOARD_TOO_LARGE` / `CLIPBOARD_READ_FAILED` / `CLIPBOARD_UNAVAILABLE` / `CACHE_WRITE_FAILED`。

**新增 Rust 单元测试（9 个，纯函数与临时目录，不需要剪贴板）：** PNG 编解码 alpha 往返；上限判定（101 MP、30001 px 拒绝，99,990,000 px 通过）；32 位 BI_RGB DIB 解码为不透明红/蓝；BITMAPV5HEADER 解析；同内容去重；21 项保留为 20；按字节预算淘汰；清空计数；文件名时间戳。`src-tauri` 的 `cargo test --lib` 实测由 3 个 parity 用例增加到 12 个。

**宿主机自动化结果（2026-12-05）：**

```powershell
cargo test --lib
```

结果：`12 passed; 0 failed`（原 3 个 parity + 9 个 clipboard 用例）。

```powershell
npm run test
npm run build
```

结果：Vitest `54/54`；TypeScript / Vite production build 通过。`src-tauri/Cargo.lock` 已由宿主机构建更新。

**手工验收（SPEC_V1.2 §3.5）：**

| 项 | 实测 |
| --- | --- |
| 截图来源 | 在 Snipping Tool 中打开 640×480 PNG 后按 `Ctrl+C`，再在应用中按 `Ctrl+V`，预览显示 `剪贴板图片 — 640×480`；系统截图得到的 1296×859 PNG 也已成功导入。Snipping Tool 的拖选覆盖层未由自动化操作，复制来源来自其已打开图片的编辑视图 |
| 浏览器复制图片 | 在 Chrome 本地图片页右键“复制图片”，剪贴板含 `PNG`；`Ctrl+V` 导入成功，预览显示 `剪贴板图片 — 640×480` |
| 透明 PNG | 64×64 PNG 的 `(0,0)` alpha=0，绘制区 alpha=255；缓存重编码 PNG 保持相同 alpha |
| 空剪贴板 | 显示“剪贴板里没有图片”；目录、筛选和选中项不变；缓存文件数保持 3 |
| 超 100 MP DIB | 原生 `CF_DIB` 放入 40 字节 `BITMAPINFOHEADER`、声明 `10001×10001`；粘贴后返回“图片超过解码上限”，未生成缓存文件；Rust 单测同时覆盖 101 MP 与单边 30001 px 的预解码拒绝 |
| `Esc` 返回 | 从筛选后的网格粘贴图片，再按 `Esc`，前后无障碍树一致：目录、`最小高度=640`、命中 21、选中 `big-4000x3000.jpg` 均保留 |
| 滚动位置 | 先滚动到 `bulk-001`–`bulk-027` 可见区域，再粘贴并 `Esc`；返回后仍停在同一可见区域 |
| 剪贴板不变 | 截图 PNG 粘贴前后均为 `176854 B`、SHA-256 `cb801627…4f585`，格式仍为 `PNG` |
| `clear_cache` | 使用隔离 `IMAGE_VIEWER_CACHE_DIR`；清理前 20 个缩略图 + 2 个剪贴板文件，共 22 个；点击后两处文件数均 0，状态栏显示“已清理 22 个缓存文件”，目录浏览仍正常 |
| 输入框粘贴 | 剪贴板同时含 PNG 与文本 `640`；在筛选数值框按 `Ctrl+V`，值变为 640、命中 145→21，未打开剪贴板预览，缓存文件数不变 |

**判定：** 自动化与 §3.5 手工功能路径通过。截图工具覆盖层本身未由自动化拖选，但“在 Snipping Tool 中复制图片 → 应用粘贴”来源已完成端到端验证。1.1.0 发布构建前的版本号与范围声明已按 SPEC_V1.2 §5 更新；安装包与安装冒烟见 §2.2。

---

## 6. 性能实测

脚本：`scripts/bench-phase6.ps1`。release 1.0.0，每项 3 次取最小值。夹具为合成的 640×480 PNG 副本（100 / 1000 / 5000 三组，共 11.2 MB）。

| 指标 | 结果 |
| --- | --- |
| scan 100 | 15.2 ms |
| scan 1000 | 61.2 ms |
| scan 5000 | 258.2 ms |
| thumbnails 100，`--no-cache` | 235.3 ms |
| thumbnails 100，缓存未命中 | 342.0 ms |
| thumbnails 100，缓存命中 | 74.8 ms |
| contact-sheet 100 | 284.0 ms |

解释与限定：

- scan 5000 时夹具刚生成、仍在系统文件缓存中，258.2 ms 属乐观值。
- 缓存未命中比 `--no-cache` 慢是预期行为：要写缓存并维护 LRU。
- 数字是单机、单次运行结果；本机杀毒软件、磁盘状态与文件缓存都会影响。
- 没有做跨设备、冷启动磁盘、机械硬盘或网络盘的测试。

桌面观察（目测，非性能承诺）：dev 构建下 `set-5000` 首屏 < 0.5 s，快速滚动无明显卡顿；内存滚动前约 155 MB，滚约 20 屏峰值约 700 MB，峰值来源未定位（未做 WebView2 heap snapshot，读数可能包含 WebView2 子进程）。

打包版单次复核（同一 `set-5000`）：初始约 155 MB，滚约 20 屏峰值约 201 MB，应用与 WebView2 共 7 个进程；用户未报告卡顿。打包版没有复现 dev 的 700 MB，但两次观察的构建类型与测量方式未必一致，未做逐项对照，也没有 heap snapshot。网格只挂视口 + 2 行 overscan、内存 store 上限 400 条，结构上不随总量线性增长。

---

## 7. 只读验证

`bench-phase6.ps1` 在全部命令执行前后，对三个规模目录各抽样一张原图，比较 SHA-256 与 `LastWriteTimeUtc`。本次结果：3 个抽样文件的哈希与 mtime 均未变化。

覆盖范围仅限这三个抽样文件；代码层面没有写原图的路径，但这不是"所有文件逐一断言"的证明。

---

## 8. 权限拒绝（手工）

- 命令：`scan "C:\System Volume Information"`
- 结果：`status = "error"`、`data = null`、`errors[0].code = "PERMISSION_DENIED"`（"拒绝访问 (os error 5)"），进程未崩溃。
- 退出码未单独记录；按状态映射应为 2。
- 该场景没有自动化测试，因为需要修改 ACL 或提权。

---

## 9. 已知缺口与 CI 验证记录

以下项目记录尚未完成的风险；原 CI 两个旧缺口已由首次运行解除，保留记录便于追溯：

1. **NSIS 与 MSI 的安装、卸载、修复、升级均已实测；共存 A、B 两轮均已测。** 2026-12-04 实测：NSIS 交互卸载（§5.2）、静默安装 / 卸载（§5.5）、重装（§5.3）、同版本维护安装（§5.4）、MSI 安装 / 卸载 / 修复 / 升级（§5.6，修复含缺失文件补回实验，升级为 1.0.1 覆盖 1.0.0）。共存 A 轮（§5.8）：NSIS 在装时 MSI 继承其 `InstallDir` 写进同一用户目录；卸载 NSIS 连带删除 MSI 主程序，HKLM 登记仍在、`open` → `APP_NOT_FOUND`；`/fvomus` 可补回。共存 B 轮（§5.9）：干净环境先 MSI 后 NSIS 时两份真正并存，双向交叉卸载无连带删除；残键只影响全新安装，不迁移已装的 MSI。共同结果：安装目录、ARP、快捷方式清理，缓存保留。MSI 卸载后 `HKCU` 键与父键均不存在；NSIS 路径是否残留该键与键中剩余值有关（见第 13 条）。1.0.1 修复版已重建并复跑 A/B（§5.10）：先 NSIS 后 MSI 时 `INSTALLDIR` 为 `C:\Program Files\Image Viewer\`，卸载 NSIS 后 MSI 主程序哈希不变。运行中卸载已两轮复跑（§5.12）：无单独运行中警告，确认页/进度页文案与按钮、进程 1→0、卸载器退出码与清理结果均已记录；仅精确点击时刻和有效截图未采集。仍缺：SmartScreen 提示原文（§5.11）；K3 的 UAC 文案与取消分支按 2026-12-04 决定不再补测，交互证据记为跳过（§5.13）。代码签名暂缓（成本决定，`HANDOFF.md` §8.1），发布附 `SHA256SUMS.txt`。
2. **打包版内存只有单次观察。** 155 MB → 201 MB / 7 进程是目测级别的一次结果（未记录具体读数工具），没有 WebView2 heap snapshot，也没有重复测量。
3. **Agent Skill 已完成真实 Agent 调用（2026-12-04）。** Codex 按 Skill 文档执行 `--version → scan → contact-sheet`，详见 §9.2；CLI 契约自检同日 78/78。
4. **桌面 UI 自动化 E2E 不在 V1.0 范围。** 只有 Vitest 纯逻辑测试 + 9 条手工冒烟。
5. **权限拒绝只有一次手工记录**，无自动化用例。
6. **依赖树"无 tauri"已由 CI 实际验证。** 2026-12-04 首次 GitHub Actions 运行的 `rust` job 成功，日志明确输出无 tauri。
7. **版本一致性已由 CI 实际验证。** 2026-12-04 首次运行的 `versions` job 输出 `OK: 4 declarations agree on 1.0.0.`；1.0.1 提交后 run #8 的 `versions` job 同样成功（四处一致 1.0.1）。脚本本地的一致 / 不一致输入测试仍保留。
8. **性能只覆盖单机一次结果**，未做冷缓存、跨设备或长时间稳定性测试。
9. **`std::path::absolute` 与 `canonicalize` 的差异**（大小写、短名、verbatim 前缀）未在打包环境验证。
10. **macOS** 未实现，也未测试。
11. **其他 reparse point 类型未测试。** 自动化用例覆盖符号链接与 Windows junction；OneDrive 等云端占位文件的行为未验证，`is_symlink()` 可能不把它们视为链接。
12. **桌面无权限目录未单独验证。** CLI 有一次手工记录；桌面侧只确认了"不崩溃"这一设计目标，未实际用受 ACL 保护的目录跑过。
13. **NSIS 卸载残留 `HKCU\Software\Micro Tools Lab\Image Viewer`，MSI 会继承其 `InstallDir`。** 2026-12-04 实测（§5.6）：静默卸载后该键仍在（`InstallDir`、`Installer Language`、快捷方式开关等值）；随后 MSI 的 `AppSearch` 在 `ALLUSERS=1` 下仍把 `INSTALLDIR` 设为残留的用户目录路径，产生"机器级登记 + 用户目录文件"；手工删除该键后 MSI 正常装到 `C:\Program Files\Image Viewer`。多用户机器上存在跨用户卸载风险。修复方向：NSIS 卸载清理该键，或 MSI 不再采用外部 `InstallDir`（改行为前先改 SPEC）。2026-12-04 干净键重装 MSI 后再卸载：该键与父键均不存在（§5.6），即本次 MSI 卸载清掉了自己写入的值；NSIS 侧的残留问题不变。共存 A 轮（§5.8）表明不需要"卸载 NSIS"这一步：NSIS 安装期间的键同样被 MSI 采用，两包直接写进同一用户目录，卸载 NSIS 时 NSIS 的卸载器会删除共用的主程序，MSI 登记却保留。共存 B 轮（§5.9）补充两点：继承只发生在**全新安装**——对已装的 MSI 做维护安装时，日志先 `Adding INSTALLDIR` 为用户目录，随即被现有安装覆盖为 Program Files；NSIS 卸载后键是否残留不固定，B 收尾时键为空被整个删除，与 §5.5/A 轮的多值残留不同，机制未定位。修复（MSI 不再读取 NSIS 默认值）已构建并在 1.0.1 上复测通过（§5.10）：NSIS 在装时 MSI 的 `INSTALLDIR` 仍为 Program Files。1.0.1 运行中卸载两轮复跑（§5.12）：第一轮后键仍存在，剩默认值 `C:\Users\xheih\AppData\Local\Image Viewer` 与 `Installer Language=1033`（该轮是否勾选未记录）；第二轮勾选了 `Delete the application data`，键与父键被删除，与模板仅在勾选时才 `DeleteRegKey` 的行为一致。未勾选时的残留行为未再单独采样；在 1.0.1 下它不再影响 MSI 安装。

### 9.1 GitHub Actions 运行记录

仓库为公开仓库（`https://github.com/firehuzi/image-viewer`），以下链接无需 GitHub 登录即可打开。

| 运行 | 提交 | 范围 | 结果 |
| --- | --- | --- | --- |
| [run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041) | `c2e6d36` | 首次推送，`rust` / `frontend` / `versions` | 三个 job 全绿 |
| [run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991) | `8549614` | 文档与 `tool.json` 更新后 | 三个 job 再次全绿 |
| [run #3](https://github.com/firehuzi/image-viewer/actions/runs/47280887301) | `d530a0a` | 记录 run #2 的文档提交后 | 三个 job 再次全绿 |
| [run #4](https://github.com/firehuzi/image-viewer/actions/runs/47282035215) | `be573e0` | 记录 run #3 的文档提交后 | 三个 job 再次全绿 |
| [run #6](https://github.com/firehuzi/image-viewer/actions/runs/47285717727) | `27dcc2d` | 新增 Skill 契约自检脚本 + 文档 | 三个 job 再次全绿 |
| [run #8](https://github.com/firehuzi/image-viewer/actions/runs/47310637717) | `4178eb1` | 1.0.1 构建、WiX 模板、SHA256SUMS.txt 与文档 | `rust` / `frontend` / `versions` 全绿 |
| [run #11](https://github.com/firehuzi/image-viewer/actions/runs/47324791014) | `dfc69e4` | 安装验收文档与 `.gitattributes` 仓库配置 | `rust` / `frontend` / `versions` 全绿 |
| [run #16](https://github.com/firehuzi/image-viewer/actions/runs/47327546148) | `afa7ae9` | `v1.0.1` 发布标签目标；Release 资产名与 Skill 版本对齐 | `rust` / `frontend` / `versions` 全绿 |
| [run #17](https://github.com/firehuzi/image-viewer/actions/runs/47327758308) | `afa7ae9` | 同一提交的 `v1.0.1` 标签推送运行 | `rust` / `frontend` / `versions` 全绿 |
| [run #26](https://github.com/firehuzi/image-viewer/actions/runs/47363123116) | `53674e1` | SPEC_V1.2 与预览视图旋转实现、测试、验收记录 | `rust` / `frontend` / `versions` 全绿 |
| [run #28](https://github.com/firehuzi/image-viewer/actions/runs/47374660670) | `a05fb02` | SPEC_V1.2 从剪贴板打开实现、自动化与手工验收记录 | `rust` / `frontend` / `versions` 全绿 |
| [run #30](https://github.com/firehuzi/image-viewer/actions/runs/47377221833) | `737714d` | 1.1.0 发布提交 | `rust` / `frontend` / `versions` 全绿 |
| [run #31](https://github.com/firehuzi/image-viewer/actions/runs/47377694195) | `737714d` | 同一提交的 `v1.1.0` 标签推送运行 | `rust` / `frontend` / `versions` 全绿 |

记录来自运行页面的实际结果；本文档未在本地复现 CI 环境。纯文档提交触发的新运行不再逐条登记（run #5、#7、#9、#10、#18、#21 等未登记）；含代码、脚本或影响 checkout / CI 行为的仓库配置（如 `.gitattributes`、workflow、构建配置）的提交按实际结果登记。**例外：`vX.Y.Z` 发布标签指向的提交即使只改文档也登记其分支/标签运行。** 最后登记的是 run #31（`737714d`，`v1.1.0` 标签运行）。

### 9.2 Agent Skill 真实调用（2026-12-04）

环境：Skill 安装在 `C:\Users\xheih\.codex\skills\image-viewer`；CLI 安装在 `C:\Users\xheih\.cargo\bin\image-viewer.exe`（PATH 上的 `image-viewer`，不是仓库里的 `cargo run`）。Agent 为 Codex。

实际命令序列（与 Skill 文档一致，无额外参数）：

```powershell
image-viewer --version
image-viewer scan "$env:TEMP\image-viewer-smoke"
image-viewer contact-sheet "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\iv-agent-sheet.jpg" --label --max-images 145
```

结果：

- `--version` → `image-viewer 1.0.0`，退出码 0。
- `scan` → 145 张可读图（PNG 126 / JPEG 9 / GIF 6 / WebP 4），`recursive=false`、`truncated=false`，`status=partial`、退出码 3；`errors[0] = UNSUPPORTED_FORMAT`（`not-an-image.jpg`）。
- `contact-sheet` → 表内 144 张，`status=partial`、退出码 3；`broken.jpg` 在解码阶段 `DECODE_FAILED`。只写 `%TEMP%\iv-agent-sheet.jpg`。
- 只读：原目录 149 个文件在调用前后 SHA-256 与 mtime 全部一致（`changed_entries=0`）。

验收：首条命令是 `--version`；未加 `--recursive`；未调用 `open`；未移动/修改原图；回复只引用 CLI JSON 字段，未描述画面内容。同日契约自检脚本再跑 `ALL PASS (78/78)`。

---

## 10. 通过 / 部分 / 未完成一览

| 项目 | 状态 |
| --- | --- |
| Rust 93 测试 | 通过（2026-12-05 1.1.0 宿主机实测；含 3 个路径用例） |
| Vitest 54 | 通过（2026-12-05 宿主机实测；含旋转 19） |
| parity + clipboard 12 | 通过（2026-12-05 宿主机实测；3 parity + 9 clipboard） |
| `npm run build` | 通过（2026-12-05 宿主机实测） |
| 手工冒烟 9/9 | 通过（目测） |
| 性能实测 | 完成（单机、有乐观值） |
| 只读抽样验证 | 通过（3 个抽样文件） |
| 权限拒绝 | 部分（一次手工记录，无自动化） |
| 安装包构建（NSIS / MSI） | 通过（2026-12-05 构建 1.1.0；产物见 §2.1，安装冒烟见 §2.2） |
| 1.1.0 NSIS 全新安装冒烟 | 通过：退出码 0、版本 1.1.0、旋转 `↻ 90°`、剪贴板 `640×480`；卸载与清场通过（§2.2） |
| NSIS 安装 / 启动 / `open` 回归 | 通过（2026-12-03 首次；2026-12-04 重装复核，见 §5.3） |
| NSIS 交互安装：SmartScreen / UAC / 向导 | 通过（1.0.1，2026-12-04，见 §5.11：首次有 SmartScreen、无 UAC、默认 per-user 路径、同哈希第二次无 SmartScreen） |
| NSIS 卸载（交互） | 通过（2026-12-04，见 §5.2；缓存保留 26.4 MB） |
| 同版本维护安装 | 已测（2026-12-04，见 §5.4：运行中会提示，取消即中止；关闭应用后完成，ARP 一条、无重复、`open` 正常） |
| 升级安装 | 通过（MSI 1.0.0→1.0.1，见 §5.6：覆盖安装退出码 0，ARP 一条、版本 1.0.1） |
| MSI 安装 | 通过（干净键后 per-machine 至 `C:\Program Files`；`open` 走 PROGRAMFILES 分支；用户只读 ACL；见 §5.6）；NSIS→MSI 顺序存在路径污染，见 §9 第 13 条 |
| MSI 卸载 | 通过（2026-12-04，见 §5.6：安装目录 / HKLM·HKCU ARP / HKCU 键与父键 / 快捷方式均清理；缓存保留 6,065 文件 / 27.5 MB；`open` → `APP_NOT_FOUND`、退出码 2） |
| MSI 修复 | 通过（2026-12-04，见 §5.6：`/fvomus` 退出码 0；同版本文件不重写；改名后重跑可补回主程序；`open` 正常） |
| MSI 升级（1.0.0→1.0.1） | 通过（2026-12-04，见 §5.6：覆盖安装退出码 0；ARP 一条、版本 1.0.1、无并存；卸载后清理干净） |
| NSIS 静默卸载 `/S` | 通过（退出码 0；目录删除；HKCU/HKLM 均无条目，见 §5.5） |
| NSIS 静默安装 `/S` | 通过（退出码 0、产物/ARP/快捷方式正常；未自动启动；运行中安装会直接结束应用，见 §5.5） |
| `/D` 自定义目录 | 跳过（非产品契约；安装器默认 per-user，理由见 `docs/ACCEPTANCE_INSTALL.md` §C3） |
| 应用运行中卸载 | 部分通过（Install 清单 §7 F5，见 §5.12）：两轮复跑；无单独运行中警告，确认页/进度页文案与按钮已读取；第一轮进程日志记录应用 1→0、卸载器退出码 0；卸载后目录 / ARP / 快捷方式清理、进程 0、无半删目录，`open` → `APP_NOT_FOUND`/2；精确点击时刻与有效截图未采集 |
| 多用户 NSIS per-user（标准用户 / 中文用户名） | 通过（§5.13）：`ivtest` 与 `测试用户` 下 `/S` 退出码 0、产物与版本正确、HKCU ARP 1 条、快捷方式各 1、`open` success |
| K3 标准用户装 MSI | 跳过（交互证据不再补测）：批准分支已实测——装到 `C:\Program Files\Image Viewer`、HKLM ARP 1 条、未被 NSIS 用户副本带偏；UAC 文案与取消分支按 2026-12-04 决定不采集（§5.13） |
| 预览视图旋转（SPEC_V1.2 §2） | 通过（随 1.1.0 发布）：Vitest 54/54、TypeScript/Vite build 通过；90° 适应 115%、原始尺寸 100%、切图/R 复位、原图 SHA/mtime 不变、信息面板不变、网格快捷键无副作用（§5.15） |
| 从剪贴板打开（SPEC_V1.2 §3） | 通过（随 1.1.0 发布）：Rust 12/12、Vitest 54/54、build 通过；Snipping Tool 与浏览器复制、透明 alpha、空剪贴板、超限、Esc/滚动恢复、剪贴板不变、清理缓存、输入框文本粘贴均实测（§5.16） |
| M1 磁盘空间不足 | 跳过：人为占满系统盘风险高于收益；安装器不预检空间，包体约 3.8 MB（§5.14） |
| M2 包路径含中文/空格 | 通过（§5.14）：NSIS 与 MSI 安装/卸载退出码均 0，版本 1.0.1，安装目标不变 |
| M4 断网安装 | 通过（§5.14）：WLAN/WSL 禁用、Tailscale 停止且外网探测超时；NSIS 安装 0，应用进程在 0.29 s 内出现（窗口可交互时间未测量），网络随后恢复 |
| M5 安装中途取消 | 通过（§5.14）：第二页 Cancel 后无目录/ARP/键/进程残留；重装 0 |
| J1 三种启动方式 | 通过（§5.14）：桌面快捷方式 / 直接 exe / CLI `open`，进程数 1/1/1，`open` 成功切图 |
| J2 文件关联 | 通过（§5.14）：`.jpg=jpegfile`，无 Image Viewer Classes，双击由 WPS 图片打开 |
| 打包版内存复核 | 通过（单次观察：155→201 MB / 7 进程） |
| Agent Skill 全链路 | 通过（Codex 真实调用 2026-12-04，见 §9.2；契约自检 78/78） |
| UI E2E | 未测试（V1.0 范围外） |
| 版本一致性脚本 | 通过（本地 + 2026-12-04 CI） |
| 发布校验脚本 `release-hashes.ps1` | 通过（2026-12-05 在 1.1.0 上退出码 0，5 条哈希，含 Skill ZIP；历史修复记录见 §5.7） |
| NSIS+MSI 共存（修复前 1.0.0，A 轮 NSIS→MSI） | 已记录（存在风险）：MSI 落到用户目录；卸载 NSIS 连带删主程序，HKLM 登记残留，`open` → `APP_NOT_FOUND`，修复可补回（§5.8） |
| NSIS+MSI 共存（修复前 1.0.0，B 轮 MSI→NSIS） | 已记录：两份真并存，ARP / 快捷方式两套；`open` 先命中用户目录，卸载 NSIS 后走 Program Files；双向交叉卸载无连带删除；残键不迁移已装 MSI（§5.9） |
| 共存问题修复（MSI 不继承 NSIS 目录） | 通过（1.0.1，2026-12-04）：A 轮 `INSTALLDIR=C:\Program Files\Image Viewer\`、卸载 NSIS 后主程序哈希不变、`open` 走 PROGRAMFILES；B 轮交叉卸载无连带删除；清场干净（§5.10） |
| 共存卸载时点 ARP 补采样 | 通过（2026-12-04，管理员账户单机）：卸 NSIS 后、卸 MSI 前 HKLM ARP 1 条、`InstallLocation=C:\Program Files\Image Viewer\`、Program Files 主程序在、用户目录不在；随后卸 MSI 清场；非重跑多用户流程（§5.13） |
| 版本 1.0.1 | 历史通过：四处声明、两个 `Cargo.lock`、`tool.json` 与 `check-versions` 一致 |
| 版本 1.1.0 | 通过：四处声明、两个 `Cargo.lock`、`package-lock`、`tool.json` 与 `check-versions` 一致；安装包与 CLI 版本 1.1.0 |
| CI（依赖树 / 测试 / 版本） | 通过（十三次已登记 Actions 运行：run #1–#4、#6、#8、#11、#16、#17、#26、#28、#30、#31；`rust` / `frontend` / `versions` 均全绿，见 §9.1；纯文档提交不逐条登记，仓库配置变更与发布标签目标按实际运行登记） |
