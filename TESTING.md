# 测试

本文记录测试环境、自动化基线、用例覆盖、手工验证与**尚未测试**的部分。未测试的项目不会写成"应该没问题"。

本文的基线数字来自 2026-12-03 在 Windows 宿主机上的实测记录。整理这份文档时，Claude 侧没有可用的 `cargo`；`node_modules` 里的原生包是 win32 版本（`@esbuild/win32-x64`），Linux 沙箱无法加载，`vite` / `vitest` 跑不起来。因此 Rust 与前端测试的"通过"是宿主机记录，不是本次文档整理时重跑的结果。作为补充，本次在 Linux 沙箱里跑了 `node node_modules/typescript/bin/tsc --noEmit`，退出码 0（Node 22.23.5）；这只验证类型检查，不等于 Vitest 通过。

2026-12-04 补记：`info` / `open` 路径绝对化的改动由用户在 Windows 宿主机重跑 `cargo test`，93 个全部通过（含新增 3 个），输出见 §2。Vitest 44 与 parity 3 仍是 2026-12-03 记录，本次未重跑。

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

---

## 2. 自动化基线

| 套件 | 命令 | 数量 | 结果 |
| --- | --- | --- | --- |
| Rust workspace（核心 + CLI） | `cargo test` | 93 | 通过（2026-12-04 宿主机实测） |
| 桌面前端纯逻辑 | `npm run test`（Vitest） | 44 | 通过（2026-12-03） |
| 桌面 / 核心一致性 | `cd src-tauri && cargo test --lib` | 3 | 通过（2026-12-03） |
| 前端类型检查 + 构建 | `npm run build` | — | 通过（2026-12-03） |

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

Vitest 44 的构成：`virtualize.test.ts` 15、`sortFilter.test.ts` 13、`zoom.test.ts` 9、`infoFields.test.ts` 7。

### 2.1 打包产物（2026-12-03）

`npm run tauri build` 成功，release 编译约 1 分 22 秒，NSIS 与 MSI 两条 bundle 均生成：

| 产物 | 路径 | 大小 | SHA-256 |
| --- | --- | --- | --- |
| NSIS 安装包 | `apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe` | 2.44 MiB | `adf3379fae0f47ea68e57e98e97ee86bb4bd216ff8feed3b6e69ec995b7375c4` |
| MSI 安装包 | `apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi` | 3.60 MiB | `9da18b60eb35b4eca8adca0f3b497d4874f617f830fccb50e273246d0d611c1c` |
| 桌面 exe | `apps\desktop\src-tauri\target\release\image-viewer-desktop.exe` | 10.64 MiB | — |
| CLI exe | `target\release\image-viewer.exe` | 2.24 MiB | `6145d214e7b7e35c81fdfc8943e583f51c8e7461d62394bcfee739f3ae8d03ad` |

构建成功只证明产物能生成，不证明安装、启动、路径定位或升级可用。CLI exe 的哈希是修正 `open` 定位后重新构建的版本；NSIS / MSI 仍是 18:27 的桌面构建（桌面代码未改动）。

2026-12-04 的 `info` / `open` 路径改动只跑过 `cargo test`（debug test profile），**没有重新 `cargo build --release`**。下一版 release CLI exe 的大小与哈希会与上表不同；安装包也尚未重建。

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

预期打印四处声明并输出 `OK: 4 declarations agree on 1.0.0.`；不一致时列出冲突版本并退出 1。脚本已在 Linux 沙箱的 Node 22.23.5 上跑过（一致与不一致两种输入）。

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
- `--help` 文本 + 退出 0；`--version` 含 `image-viewer` 与 `1.0.0`。
- `scan --format table` 输出 TSV，不是 JSON。

命令行为：

- `find` 按宽度、按格式筛选；未知格式与倒置区间被拒绝。
- `thumbnails` 命名、重名追加、输出等于输入拒绝、单文件失败为 partial、非法尺寸拒绝。
- `contact-sheet` 生成文件、超过 `--max-images` 拒绝、超过硬上限拒绝、未知输出扩展名拒绝、拒绝覆盖原图、损坏文件导致 partial、`--label` 运行成功。
- `thumbnails` 默认写缓存；`--no-cache` 不写缓存。
- `open` 文件缺失 → `FILE_NOT_FOUND`；无桌面应用 → `APP_NOT_FOUND`。
- `--verbose` 写 stderr；`--quiet` 压制 verbose。
- 中文与空格文件名扫描。

### 4.6 桌面前端（44）

- `virtualize`：列数、最小一列、随窗口变宽增长、列块居中、余量均分、溢出回退、行数向上取整、行高、内容高度（无尾部 gap）、空表仍留边距、可见行范围与 overscan、滚动位移、尾部裁剪、行到索引映射。
- `sortFilter`：空筛选、格式筛选、最小宽高、大小区间、名称升降序、按大小与宽度数值排序、缺失 mtime 视为最早、不修改输入、先筛后排。
- `zoom`：10%–800% 钳制、非有限值回退、适应窗口受较紧轴限制、零尺寸防护、鼠标锚点保持、最大/最小钳制、步进缩放。
- `infoFields`：字节/KB/MB、异常输入、宽高拼接、字段顺序、文件名提取、缺失 mtime 与动画状态、两种斜杠、父目录、盘符根、裸文件名。

### 4.7 一致性（3）

- `browse_matches_shared_scanner`：同目录夹具，桌面 `browse` 与 `image_scanner::scan` 逐字段相等；非递归不漏子目录文件；坏文件进 `DECODE_FAILED`。
- `image_info_matches_shared_read_info`：640×480 PNG，`mime` / `animated` 全等。
- `error_codes_match_cli_contract`：`FILE_NOT_FOUND`、`PATH_NOT_DIRECTORY`。

这些测试直接调用阻塞命令体，不启动 Tauri 运行时或窗口。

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
- 版本：`image-viewer --version` 与安装版 exe 的 `ProductVersion` 均为 `1.0.0`。
- 未测试：升级安装、卸载、MSI 安装、开始菜单快捷方式、SmartScreen 提示、安装目录写权限。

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

1. **安装后的升级与卸载未测试。** NSIS 已安装并完成启动与 `open` 回归（§5.1），但升级、卸载、开始菜单快捷方式、SmartScreen 提示、安装目录写权限未测；MSI 产物已生成但未安装。代码签名未配置。
2. **打包版内存只有单次观察。** 155 MB → 201 MB / 7 进程是目测级别的一次结果（未记录具体读数工具），没有 WebView2 heap snapshot，也没有重复测量。
3. **Agent Skill 已完成真实 Agent 调用（2026-12-04）。** Codex 按 Skill 文档执行 `--version → scan → contact-sheet`，详见 §9.2；CLI 契约自检同日 78/78。
4. **桌面 UI 自动化 E2E 不在 V1.0 范围。** 只有 Vitest 纯逻辑测试 + 9 条手工冒烟。
5. **权限拒绝只有一次手工记录**，无自动化用例。
6. **依赖树"无 tauri"已由 CI 实际验证。** 2026-12-04 首次 GitHub Actions 运行的 `rust` job 成功，日志明确输出无 tauri。
7. **版本一致性已由 CI 实际验证。** 同日 `versions` job 成功，输出 `OK: 4 declarations agree on 1.0.0.`；脚本本地的一致 / 不一致输入测试仍保留。
8. **性能只覆盖单机一次结果**，未做冷缓存、跨设备或长时间稳定性测试。
9. **`std::path::absolute` 与 `canonicalize` 的差异**（大小写、短名、verbatim 前缀）未在打包环境验证。
10. **macOS** 未实现，也未测试。
11. **其他 reparse point 类型未测试。** 自动化用例覆盖符号链接与 Windows junction；OneDrive 等云端占位文件的行为未验证，`is_symlink()` 可能不把它们视为链接。
12. **桌面无权限目录未单独验证。** CLI 有一次手工记录；桌面侧只确认了"不崩溃"这一设计目标，未实际用受 ACL 保护的目录跑过。

### 9.1 GitHub Actions 运行记录

仓库为私有仓库（`https://github.com/firehuzi/image-viewer`），以下链接需要 GitHub 登录才能打开。

| 运行 | 提交 | 范围 | 结果 |
| --- | --- | --- | --- |
| [run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041) | `c2e6d36` | 首次推送，`rust` / `frontend` / `versions` | 三个 job 全绿 |
| [run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991) | `8549614` | 文档与 `tool.json` 更新后 | 三个 job 再次全绿 |
| [run #3](https://github.com/firehuzi/image-viewer/actions/runs/47280887301) | `d530a0a` | 记录 run #2 的文档提交后 | 三个 job 再次全绿 |
| [run #4](https://github.com/firehuzi/image-viewer/actions/runs/47282035215) | `be573e0` | 记录 run #3 的文档提交后 | 三个 job 再次全绿 |
| [run #6](https://github.com/firehuzi/image-viewer/actions/runs/47285717727) | `27dcc2d` | 新增 Skill 契约自检脚本 + 文档 | 三个 job 再次全绿 |

记录来自运行页面的实际结果；本文档未在本地复现 CI 环境。纯文档提交触发的新运行不再逐条登记（run #5 未登记）；含代码或脚本的提交仍按实际结果登记，最后一条为 run #6（`27dcc2d`）。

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
| Rust 93 测试 | 通过（2026-12-04 宿主机实测；含新增 3 个路径用例） |
| Vitest 44 | 通过（同上） |
| parity 3 | 通过（同上） |
| `npm run build` | 通过（同上） |
| 手工冒烟 9/9 | 通过（目测） |
| 性能实测 | 完成（单机、有乐观值） |
| 只读抽样验证 | 通过（3 个抽样文件） |
| 权限拒绝 | 部分（一次手工记录，无自动化） |
| 安装包构建（NSIS / MSI） | 通过（2026-12-03） |
| NSIS 安装 / 启动 / `open` 回归 | 通过（2026-12-03） |
| 升级 / 卸载 / MSI 安装 | 未测试 |
| 打包版内存复核 | 通过（单次观察：155→201 MB / 7 进程） |
| Agent Skill 全链路 | 通过（Codex 真实调用 2026-12-04，见 §9.2；契约自检 78/78） |
| UI E2E | 未测试（V1.0 范围外） |
| 版本一致性脚本 | 通过（本地 + 2026-12-04 CI） |
| CI（依赖树 / 测试 / 版本） | 通过（2026-12-04 五次已登记 Actions 运行：run #1–#4、#6；`rust` / `frontend` / `versions` 均全绿，见 §9.1；纯文档提交不逐条登记） |
