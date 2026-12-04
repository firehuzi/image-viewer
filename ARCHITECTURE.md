# 架构

本文描述已实现的模块边界、依赖方向与数据流。实现依据是 [docs/SPEC_V1.1.md](docs/SPEC_V1.1.md)；本文只记录代码里真实存在的东西，不把计划写成现状。

---

## 1. 总览

```text
image-viewer/
├── Cargo.toml                 根 workspace：5 个核心 crate
├── crates/
│   ├── image-core/            文件头解析、格式判定、维度、资源限制、错误码、时间格式化
│   ├── image-scanner/         目录遍历、候选过滤、排序、限额、链接跳过
│   ├── thumbnail-engine/      解码 + 缩放 + 编码、缩略图缓存与 LRU
│   ├── sheet-engine/          联系表布局与合成、标签字体
│   └── cli/                   命令解析、信封输出、退出码（bin: image-viewer）
├── apps/desktop/              Tauri 2 桌面应用
│   ├── src/                   React + TypeScript 前端
│   └── src-tauri/             独立 workspace；Tauri command 适配层
├── skills/image-viewer/       Agent Skill（薄封装，只调 CLI）
├── scripts/                   冒烟夹具、性能实测、版本一致性脚本
├── docs/                      SPEC
└── tool.json                  产品线目录元数据（1.1.0 / released）
```

两个入口共享同一套核心：CLI 直接调用四个核心 crate；桌面通过 Tauri command 调用其中三个。桌面端不存在第二套扫描、元数据或缩略图实现。

---

## 2. Crate 边界

| Crate | 职责 | 依赖 | 是否写文件 |
| --- | --- | --- | --- |
| `image-core` | 从文件头识别格式与尺寸；文件大小、像素、单边限制；稳定错误码；RFC 3339 UTC 格式化 | 仅标准库 | 否 |
| `image-scanner` | 遍历目录，按扩展名选候选，按内容确认格式，跳过链接，应用 `max_files` / `max_depth`，按 `relative_path` 排序 | `image-core` | 否 |
| `thumbnail-engine` | 校验头部后在独立线程解码，按最长边等比缩放，编码为 JPEG / PNG / WebP；磁盘缓存与 LRU | `image-core`、`image`、`sha2` | 只写输出路径或缓存目录 |
| `sheet-engine` | 单张白底联系表：等宽网格、居中缩略图、可选中文字标签；无可用字体时跳过标签 | `image-core`、`thumbnail-engine`、`image`、`ab_glyph` | 只写指定输出文件 |
| `cli` | `clap` 解析、信封序列化、退出码、stdout / stderr 分离 | 上面四个 crate、`clap`、`serde`、`serde_json` | `thumbnails` / `contact-sheet` 写输出；其余不写 |
| `image-viewer-desktop`（`src-tauri`） | 8 个 Tauri command、单实例转发、剪贴板读取与 PNG 重编码、把结果转成 camelCase payload / data URL | `image-core`、`image-scanner`、`thumbnail-engine`、`tauri`、`tauri-plugin-dialog`、`tauri-plugin-single-instance`、`base64`、`image`（`png` + `bmp`）、`sha2`、`windows-sys`（仅 Windows） | 只写缩略图与剪贴板缓存 |

依赖方向是单向的：

```text
cli ──> image-scanner ──> image-core
 │            │
 ├──> thumbnail-engine ──┘
 ├──> sheet-engine ──> thumbnail-engine
 └──> image-core

desktop ──> image-core / image-scanner / thumbnail-engine
```

`image-core` 是叶子，不依赖任何其他 crate。`sheet-engine` 不反向依赖 CLI。桌面端没有依赖 `sheet-engine`——联系表在 V1.0 是 CLI 能力；如果以后桌面要加联系表，必须调用同一个 `sheet-engine::generate`，而不是在 `src-tauri` 里重写布局。

---

## 3. 依赖规则与机械保证

SPEC §3 要求 `cargo tree -p image-viewer-cli` 不出现 `tauri` 或任何 UI 依赖。实现方式是 workspace 结构，而不是口头约定：

1. 根 `Cargo.toml` 的 `members` 只有 5 个核心 crate。
2. `apps/desktop/src-tauri` 被根 workspace `exclude`。
3. `src-tauri/Cargo.toml` 末尾声明自己的空 `[workspace]`，因此它是独立 workspace。
4. 结果：根目录 `cargo test` 永远不会编译 Tauri；`image-viewer-cli` 的依赖树里不可能出现 Tauri。

验证命令（PowerShell，也可手跑）：

```powershell
cargo tree -p image-viewer-cli | Select-String tauri
```

预期输出为空。`.github/workflows/ci.yml` 的 `rust` 任务在每次 push / PR 上执行同一检查（`-match 'tauri'` 命中即失败）；2026-12-04 的首次 GitHub Actions 运行已实际通过。

`src-tauri` 到仓库根是三级目录，path 依赖必须写成 `../../../crates/...`；写成 `../../crates/...` 会落到 `apps/crates`。

---

## 4. 数据流

### 4.1 CLI

```text
argv
  → clap 解析（--help / --version 走文本、退出 0）
  → DecodeLimits::from_env()（读 IMAGE_VIEWER_*，钳制到硬上限）
  → scan(root, options)
       → std::path::absolute
       → symlink_metadata 检查根：链接拒绝、非目录报错
       → 逐目录读取，跳过链接，扩展名筛候选
       → read_header(path, limits)
            → 元数据大小检查
            → 读取前 16 字节判 magic
            → 按格式解析头部尺寸
            → 单边 / 像素检查
       → 成功项进 images，失败项进 errors
       → 按 relative_path 字节序排序
  → 命令特定的后处理（find 过滤、thumbnails 生成、contact-sheet 合成）
  → 序列化 Envelope { status, command, data, errors, warnings }
  → stdout
  → 退出码由 status 映射：success=0 / partial=3 / error=2
```

参数或用法错误由 `usage_error` 输出信封，此时 `command` 为空字符串、`errors[0].code = "INVALID_ARGUMENT"`、退出码 1。`--help` / `--version` 是唯一不走 JSON 的正常路径。

`--verbose` 通过全局 `AtomicBool` 控制 `diag!` 输出到 stderr；`--quiet` 与 `--verbose` 同时给出时 `--quiet` 优先（`verbose && !quiet`）。默认 stderr 为空。

### 4.2 桌面

```text
React 组件
  → src/api.ts（invoke）
  → Tauri command（async）
  → tauri::async_runtime::spawn_blocking
  → 共享 crate 的同步函数
       browse      → image_scanner::scan(recursive=false) + 单层子目录枚举
       image_info  → image_core::read_info
       thumbnail   → ThumbnailCache::get_or_generate
       preview     → read_info 校验 + 读取原始字节
       clear_cache → ThumbnailCache::clear + 剪贴板缓存清理
       app_version → CARGO_PKG_VERSION
       take_pending_open → 单实例交接口
       open_clipboard_image → clipboard::open_clipboard_image（Win32 读取 + 头部限流 + PNG 重编码 + 缓存）
  → camelCase 序列化（#[serde(rename_all = "camelCase")]）
  → 前端 src/types.ts 对应
```

Tauri 2 的同步 command 会占用主线程，所以耗时命令（`browse` / `image_info` / `thumbnail` / `preview` / `clear_cache` / `open_clipboard_image`）都是 `async` + `spawn_blocking`：扫描、剪贴板读取与解码在阻塞线程池执行，WebView 保持响应。`app_version` 与 `take_pending_open` 只做轻量读取，保持同步。

`browse` 的命令体先调用 `scan(recursive=false)`，再单独 `read_dir` 一次当前根目录，只收集直接子目录（跳过链接），按名称小写排序。它返回 `directories`，这是桌面"单层进出"的数据来源；`scan` 本身不提供目录列表。

缩略图以 `data:{mime};base64,...` 返回。前端按设备像素比把 CSS 尺寸换算成请求尺寸，并钳制到 64–1024；格式固定 `webp`。

### 4.3 `open` 与单实例

```text
CLI open <file>
  → read_info 校验（FILE_NOT_FOUND / UNSUPPORTED_FORMAT / 链接拒绝 → 退出 2）
  → resolve_desktop_exe()
       1. IMAGE_VIEWER_DESKTOP（设置了但文件不存在 → 直接 APP_NOT_FOUND，不回退）
       2. CLI 同级 image-viewer-desktop.exe
       3. %LOCALAPPDATA%\Image Viewer\（实际 NSIS 安装位置）
       4. %LOCALAPPDATA%\Programs\Image Viewer\
       5. %PROGRAMFILES% / %PROGRAMFILES(X86)%\Image Viewer\
       每个安装目录依次找 image-viewer-desktop.exe、Image Viewer.exe
  → 先把图片路径 `std::path::absolute`，再以该绝对路径为参数 spawn 桌面 exe
```

单实例逻辑在桌面侧。`tauri-plugin-single-instance` **必须第一个注册**：第二实例拿到 argv，把第一个存在的文件路径写入 `PendingOpen`、`emit("open-path", path)`、取消最小化并聚焦主窗口，然后退出。

首实例启动时由 `file_arg_from` 先解析 argv；前端启动后调用一次 `take_pending_open` 取走路径，同时监听 `open-path` 事件。拿到路径后前端切到该文件所在目录、清空筛选、选中并进入预览。路径比较做了大小写折叠，因为 Windows 路径大小写不敏感。

`resolve_desktop_exe` 的候选路径是按 NSIS 常见布局写的假设，**打包后必须实测修正**。

---

## 5. 关键机制

### 5.1 格式判定

始终按内容判定：JPEG `FF D8 FF`、PNG 签名、GIF87a/89a、RIFF+WEBP。扩展名只用于扫描时筛选候选。因此 `.jpg` 实为 PNG 的文件会以 `png` 返回。

### 5.2 扫描语义

- 根路径先 `std::path::absolute`，不解析符号链接。
- 根是链接 → `INVALID_ARGUMENT`；根不是目录 → `PATH_NOT_DIRECTORY`。
- 目录项是符号链接或 junction → 跳过，累计 `skipped_links`，CLI 附 `LINK_SKIPPED` 警告（判定用 `is_symlink()`；其他 reparse point 类型未验证）。
- `max_files` 只统计成功解析的图片；失败文件不占名额。
- 递归时 `depth + 1 > max_depth` 只置 `truncated`，不报错；`max_files` 触顶同样置 `truncated` 并给 `SCAN_TRUNCATED` 警告。
- 结果按 `relative_path` 的字节序（Rust `String` 比较）排序。

### 5.3 限制执行顺序

`read_header` 的顺序固定为：符号链接拒绝 → 常规文件检查 → 文件大小限制 → magic 判定 → 头部尺寸解析 → 单边限制 → 像素总数限制。头部声明超限的文件不会进入 `image` 解码器。

缩略图渲染再叠一层：`render` 先 `read_header`，再在独立线程解码，主线程 `recv_timeout`。超时只丢弃结果并返回 `DECODE_TIMEOUT`，不写缓存。注意 Rust 线程无法强制终止：超时后后台线程仍会运行到结束，只是结果被丢弃。这一限制在 [SECURITY.md](SECURITY.md) 中有说明。

### 5.4 缩略图与缓存

- 最长边等于请求尺寸，等比缩放；结果至少 1 px。
- 缓存键 = `sha256(绝对路径 + mtime 纳秒 + 文件大小 + 目标尺寸 + 输出格式)`，文件名为 `<key>.<ext>`。
- 缓存目录默认 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`；`IMAGE_VIEWER_CACHE_DIR` 覆盖。
- 先写临时文件再 `rename`，避免半成品；只有成功编码才进入 `store`。
- 命中时重新读头部校验缓存文件；损坏条目删除并重建。原图头部也会重新校验，所以超限原图不会从缓存被"绕过"。
- 容量默认 1 GiB；按缓存文件的修改时间做 LRU 淘汰，刚写入的条目不淘汰。
- CLI `thumbnails` 默认复制缓存文件到输出目录；`--no-cache` 完全绕过缓存，直接渲染并写输出。

### 5.5 联系表

- 白底，`PADDING=16`、`GAP=16`；单元格宽 `thumb_size`，高 `thumb_size + 标签高度`。
- 列数默认 `ceil(sqrt(n))`，钳制到 2–8。
- 按输入总数布局；失败项跳过并留下空位，不紧凑重排。
- 标签截断到 24 个字符（不追加省略号），字体链 `msyh.ttc` → `msyhbd.ttc` → `segoeui.ttf` → `arial.ttf`；找不到可用字体时照常出表，返回 `labels_rendered=false`，CLI 附 `LABEL_FONT_MISSING` 警告。
- `max_images` 默认 100，硬上限 400；超过返回 `CONTACT_SHEET_TOO_LARGE`，退出 2，不自动分批。

### 5.6 桌面前端

`src/lib/` 是纯逻辑，不依赖 React 或 Tauri，可直接单测：

| 模块 | 职责 | Vitest |
| --- | --- | --- |
| `virtualize.ts` | 列数、行高、内容高度、可见行范围、行到索引的映射、列块居中 | 15 |
| `sortFilter.ts` | 5 种排序 + 升降序；格式 / 最小宽高 / 大小区间筛选 | 13 |
| `zoom.ts` | 10%–800% 钳制、适应窗口、以鼠标为锚点的缩放、步进；视角旋转的角度归一化、增量旋转、旋转后尺寸与按包围盒适应 | 19 |
| `infoFields.ts` | 信息面板字段映射与字节格式化 | 7 |

网格只挂载视口内加 2 行 overscan 的单元格；`Thumbnail` 只在挂载时请求缩略图。内存中的 data URL store 上限 400 条，并有 inflight 去重。预览用全量原始字节的 data URL；这是已知的 IPC 重量级方案，暂未改为 asset 协议。

---

## 6. 版本单一来源

workspace `Cargo.toml` 的 `workspace.package.version`（当前 `1.1.0`）同时写入：

- `apps/desktop/package.json` 的 `version`
- `apps/desktop/src-tauri/tauri.conf.json` 的 `version`
- `src-tauri/Cargo.toml` 的 `version`

CLI 的 `--version` 由 `clap` 从 crate 版本生成；桌面 `app_version` 返回 `env!("CARGO_PKG_VERSION")`，前端启动后显示在工具栏。CLI 测试断言 `--version` 包含 `image-viewer` 与 `env!("CARGO_PKG_VERSION")`（不再硬编码版本号，升版不会漏改测试）。四处声明的一致性由 `scripts/check-versions.mjs` 校验（`node scripts/check-versions.mjs`，CI 的 `versions` 任务调用）。

---

## 7. 已知设计取舍

- **桌面不使用 `sheet-engine`。** 联系表是 CLI 独有能力；桌面没有第二套实现，但也没有复用该 crate。
- **预览走 data URL。** 在解码限制内可接受，大图 IPC 偏重；未采用 Tauri asset 协议。
- **超时不能杀死线程。** `recv_timeout` 只保证不返回、不缓存超时结果；后台线程会继续运行到结束。
- **路径比较用 `std::path::absolute`，不用 `canonicalize`。** 因此大小写、短名（8.3）与 verbatim 前缀的差异未在打包环境验证；输出冲突检查也是按绝对化后的路径比较。
- **联系表按输入总数布局。** 失败项留空，不重排；V1.0 明确不做分页。
- **扫描与 `info` 只读头部。** `animated` 仅对 GIF（帧计数）与 WebP（VP8X 标志）检测；PNG/JPEG 恒为 `false`；不做 EXIF，也不按 EXIF 方向自动转向。预览旋转只是前端 transform，不进入元数据。
- **剪贴板直连 Win32，不用封装 crate。** `CF_PNG` → `CF_DIBV5` → `CF_DIB` 的取值顺序与"解码前先看头部"需要显式控制；`windows-sys` 已在依赖树中。DIB 补 14 字节 `BITMAPFILEHEADER` 后交给 `image` 的 BMP 解码器。
- **依赖树检查已由 CI 验证。** `.github/workflows/ci.yml` 在 push / PR 时跑 `cargo tree -p image-viewer-cli` 并拒绝出现 tauri；2026-12-04 首次运行成功，日志明确输出无 tauri。

---

## 8. 测试映射

| 层 | 位置 | 数量 |
| --- | --- | --- |
| `image-core` | `src/time.rs` 4 + `tests/header.rs` 18 + `tests/info.rs` 4 | 26 |
| `image-scanner` | `tests/scan.rs` | 13 |
| `thumbnail-engine` | `tests/thumbnail.rs` | 12 |
| `sheet-engine` | `tests/sheet.rs` | 6 |
| `cli` | `tests/cli.rs`（黑盒） | 36 |
| 桌面前端 | `src/lib/*.test.ts` | 54（`zoom.ts` 19） |
| 桌面 / 核心一致性 | `src-tauri/src/lib.rs` 的 `parity_tests` | 3 |
| 桌面剪贴板 | `src-tauri/src/clipboard.rs` 内联测试 | 9 |

总计 Rust 93 + 前端 54 + `src-tauri` lib 12（parity 3 + 剪贴板 9）。`src-tauri` 的 parity 测试直接调用阻塞命令体，再跑同一夹具的 `image_scanner::scan` / `image_core::read_info`，逐字段比较。详细用例与实测结果见 [TESTING.md](TESTING.md)。
