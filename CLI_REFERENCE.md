# CLI 参考

可执行文件：`image-viewer.exe`（crate `image-viewer-cli`，bin 名 `image-viewer`）。

命令形式：`image-viewer <command> [options]`。CLI 独立运行，不要求桌面应用已启动。所有 JSON 字段为 **snake_case**；桌面应用的 Tauri payload 是 camelCase，两者不要混用。

---

## 1. 全局选项

| 选项 | 作用 |
| --- | --- |
| `--quiet` | 压制诊断。与 `--verbose` 同时给出时 `--quiet` 优先 |
| `--verbose` | 把诊断（含每文件进度）写到 stderr；stdout 仍是纯 JSON |
| `--version` | 打印 `image-viewer <version>` 文本（当前 1.1.0），退出码 0 |
| `--help` | 打印帮助文本，退出码 0 |

全局选项可以放在子命令前或后，两种写法等价：

```text
image-viewer --verbose scan D:\Pictures
image-viewer scan D:\Pictures --verbose
```

默认（既不加 `--verbose` 也不加 `--quiet`）stderr 为空。

---

## 2. 退出码

| 码 | 含义 |
| --- | --- |
| 0 | 成功，可能带 warning |
| 1 | 参数或用法错误（`INVALID_ARGUMENT`） |
| 2 | 失败，没有可用结果 |
| 3 | 部分成功（`status = "partial"`，有结果也有失败项） |

`--help` / `--version` 走文本输出、退出码 0；其他参数错误输出 JSON 信封、退出码 1。

---

## 3. 输出信封

所有命令的正常结果与可恢复失败都输出同一个信封：

```json
{
  "status": "success",
  "command": "scan",
  "data": {},
  "errors": [],
  "warnings": []
}
```

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `status` | string | `success` / `partial` / `error` |
| `command` | string | 命令名；参数错误时为空字符串 `""` |
| `data` | object \| null | 命令结果；`status = "error"` 时为 `null` |
| `errors` | array | 失败项 |
| `warnings` | array | 警告项 |

`errors[]` / `warnings[]` 元素：

```json
{ "code": "DECODE_FAILED", "message": "decode failed: ...", "path": "C:/images/broken.jpg" }
```

- `code`：稳定错误码，见 §10。
- `message`：给人读的上下文，不要用于程序判断。
- `path`：文件相关时存在；不存在时该字段整个省略，不是 `null`。

stdout 只放 JSON。唯一例外是 `scan --format table`：输出 TSV 表，不输出信封。诊断只进 stderr，且仅在 `--verbose` 时。

---

## 4. 通用语义

### 4.1 路径

- 扫描类命令（`scan` / `find` / `thumbnails` / `contact-sheet`）会把输入根绝对化，输出的 `path` / `root` / `output_dir` / `output` 为绝对路径，反斜杠统一换成正斜杠。
- `relative_path` 相对扫描根，使用正斜杠；根目录本身为空字符串。
- 绝对化使用 `std::path::absolute`，**不解析符号链接**，也不使用 `canonicalize`。
- 所有命令（含 `info` / `open`）都会先把输入绝对化，输出的 `path` 为绝对路径，反斜杠统一换成正斜杠。

### 4.2 时间

`mtime` 为 RFC 3339 UTC，秒级精度，例如 `2026-12-02T10:00:00Z`。亚秒被丢弃；Unix 纪元之前的时间渲染为 `1970-01-01T00:00:00Z`；取不到时为 `null`。

### 4.3 格式判定

始终按文件内容判定格式（JPEG / PNG / GIF / WebP 的 magic）。扩展名只用于扫描时决定哪些文件进入候选。因此 `.jpg` 实为 PNG 的文件会以 `format = "png"` 返回。

### 4.4 扫描默认值

- `--max-files` 默认 10000，只统计成功解析的图片；失败文件不占名额。
- `--max-depth` 默认 8，仅递归时生效。
- 符号链接与 Windows junction 跳过，累计 `skipped_links`，并在 `warnings[]` 中给一条 `LINK_SKIPPED`（数量写在 message 里）。判定依赖 `FileType::is_symlink()`；本 rustc 下 junction 也返回 true。其他 reparse point 类型（例如云端占位文件）未逐一验证，可能被当作普通文件读取。
- 结果按 `relative_path` 的字节序排序。
- 触顶时 `data.truncated = true`，附 `SCAN_TRUNCATED` 警告，不报错。
- 注意：`thumbnails` 与 `contact-sheet` 内部同样使用 10000 / 8 的默认值，但**没有暴露** `--max-files` / `--max-depth` 参数。

### 4.5 状态判定

| 命令 | success | partial | error |
| --- | --- | --- | --- |
| `scan` | `errors` 为空 | 有错误项，但至少有一张图 | 有错误项且没有任何图（`data = null`） |
| `find` | 扫描无错误 | 有扫描错误，但至少一条命中 | 有扫描错误且零命中（`data = null`） |
| `info` | 读到文件头 | — | 任何失败（`data = null`） |
| `thumbnails` | 无失败 | 至少成功一张，也有失败 | 有失败且一张都没成功（`data = null`） |
| `contact-sheet` | 无失败 | 出表但至少一张失败 | 没有可读图片或合成失败（`data = null`） |
| `open` | 已启动桌面应用 | — | 校验或定位失败（`data = null`） |

`find` 的 `partial` 可能在**有命中**时出现，不要把它当成"没结果"。

---

## 5. scan

```text
image-viewer scan <path> [--recursive] [--format json|table] [--max-files N] [--max-depth N] [--extensions jpg,png,...]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `<path>` | 必填 | 扫描根目录；可为相对路径 |
| `--recursive` | 关 | 递归子目录；不加只扫单层 |
| `--format` | `json` | 输出格式。`table` 是给人看的 TSV，字段不稳定，Agent 不要用 |
| `--max-files` | 10000 | 成功解析的图片上限 |
| `--max-depth` | 8 | 递归深度上限 |
| `--extensions` | `jpg,jpeg,png,webp,gif` | 逗号分隔；先按扩展名筛候选，真实格式仍由内容判定 |

行为要点：

- 根不存在 → `FILE_NOT_FOUND`，退出 2。
- 根是文件 → `PATH_NOT_DIRECTORY`，退出 2。
- 根是链接 → `INVALID_ARGUMENT`，退出 2。
- 目录读不了、文件头坏了、内容不是受支持格式 → 进 `errors[]`（`PERMISSION_DENIED` / `DECODE_FAILED` / `UNSUPPORTED_FORMAT`）。
- `--extensions` 会去掉前导点并转小写；全部为空 → `INVALID_ARGUMENT`，退出 1。

`data`：

```json
{
  "root": "D:/images",
  "recursive": true,
  "truncated": false,
  "count": 2,
  "images": [
    {
      "path": "D:/images/photo001.jpg",
      "relative_path": "photo001.jpg",
      "format": "jpeg",
      "width": 1920,
      "height": 1080,
      "size_bytes": 384000,
      "mtime": "2026-12-02T10:00:00Z"
    }
  ]
}
```

`--format table` 输出：

```text
PATH	FORMAT	WIDTH	HEIGHT	SIZE_BYTES
D:/images/photo001.jpg	jpeg	1920	1080	384000
```

table 模式的限制：只打印图片行，**不打印 errors / warnings**；如果扫描整体失败（`status = "error"`），stdout 为空，只能靠退出码判断。需要错误详情时用默认 JSON。

---

## 6. info

```text
image-viewer info <file>
```

只读文件头，不解码全图，不解析 EXIF。`animated` 只有 GIF（帧计数）与 WebP（VP8X 动画标志）会为 `true`；PNG / JPEG 恒为 `false`。符号链接与 Windows junction 被拒绝（`INVALID_ARGUMENT`，依赖 `is_symlink()` 判定）；其他 reparse point 类型未逐一验证。

文件不存在 → `FILE_NOT_FOUND`，退出 2；内容不是受支持格式 → `UNSUPPORTED_FORMAT`，退出 2；头部声明尺寸超限 → `IMAGE_TOO_LARGE` / `FILE_TOO_LARGE`。

`data`：

```json
{
  "path": "D:/images/photo001.jpg",
  "format": "jpeg",
  "mime": "image/jpeg",
  "width": 1920,
  "height": 1080,
  "size_bytes": 384000,
  "mtime": "2026-12-02T10:00:00Z",
  "animated": false
}
```

`format` ∈ `jpeg` / `png` / `webp` / `gif`。`mime` 为对应类型。`path` 为绝对路径（先 `std::path::absolute`，不解析符号链接）。

---

## 7. find

```text
image-viewer find <path> [--recursive]
  [--format png,jpeg] 
  [--min-width N] [--max-width N]
  [--min-height N] [--max-height N]
  [--min-size BYTES] [--max-size BYTES]
  [--max-files N] [--max-depth N] [--extensions ...]
```

- 所有条件之间是 **AND**：全部满足才留下。
- `--format` 是**图片格式**，不是输出格式。接受 `jpg` / `jpeg` / `png` / `webp` / `gif`，可逗号分隔多个；出现未知格式 → `INVALID_ARGUMENT`，退出 1。
- 宽、高、体积都是闭区间（`>=` / `<=`）。
- `--min-width` 大于 `--max-width`（高、体积同理）→ `INVALID_ARGUMENT`，退出 1。
- 扫描仍受 `--max-files` / `--max-depth` 限制；`data.count` 是**命中数**，不是扫描数。
- `find` 没有 table 输出，始终是 JSON。

`data` 结构与 `scan` 相同（`root` / `recursive` / `truncated` / `count` / `images`）。

---

## 8. thumbnails

```text
image-viewer thumbnails <path> --output <dir> [--size N] [--format jpg|png|webp] [--recursive] [--no-cache]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `<path>` | 必填 | 输入目录 |
| `--output` | 必填 | 输出目录；不存在会自动创建 |
| `--size` | 256 | 最长边像素，范围 64–1024；越界 → `INVALID_ARGUMENT`，退出 1 |
| `--format` | `webp` | `jpg` / `png` / `webp` |
| `--recursive` | 关 | 是否含子目录 |
| `--no-cache` | 关 | 不读不写共享缓存，逐张直接渲染 |

行为：

- 保持宽高比，最长边等于 `--size`。
- 输出文件名 = 原文件名主干 + `.<size>.<ext>`，例如 `photo.256.webp`。
- 重名时追加 `-1`、`-2`，例如 `photo-1.256.webp`。**目标目录里已存在同名文件也会触发追加，不覆盖已有文件**；因此对同一输出目录重复运行会累积副本。
- 输出目录不能等于输入目录 → `OUTPUT_CONFLICT`，退出 2。
- 默认走共享缓存：命中时复制缓存文件到输出目录，未命中时生成并写缓存。
- 单张失败不中断，进 `errors[]`；整体 `status = "partial"`。
- 扫描阶段的错误也会进入 `errors[]`。因此 `generated + failed` 等于「成功解析的图片数 + 扫描错误数」，不一定等于目录里的文件数。

`data`：

```json
{
  "output_dir": "D:/thumbs",
  "generated": 118,
  "failed": 2
}
```

---

## 9. contact-sheet

```text
image-viewer contact-sheet <path> --output <file> [--columns N] [--thumb-size N] [--label] [--recursive] [--max-images N]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `<path>` | 必填 | 输入**目录**（不接受文件清单） |
| `--output` | 必填 | 单个输出图；扩展名 `.jpg` / `.jpeg` / `.png` / `.webp`，否则 `INVALID_ARGUMENT` |
| `--columns` | 自动 | 2–8；自动时取 `ceil(√n)` 再钳制到 2–8 |
| `--thumb-size` | 256 | 64–1024 |
| `--label` | 关 | 每格下方画文件名，截断到 24 个字符 |
| `--recursive` | 关 | 是否含子目录 |
| `--max-images` | 100 | 1–400；目录图片数超过它就报错，不自动分批 |

行为：

- 白底、等宽网格，16 px 边距与间距；图片居中放入单元格。
- 按输入总数布局；中途失败会留空格，不紧凑重排。
- 目录里成功解析的图片数超过 `--max-images` → `CONTACT_SHEET_TOO_LARGE`，退出 2。V1.0 没有分页。
- 输出路径等于输入目录、或等于某张原图 → `OUTPUT_CONFLICT`，退出 2。
- 没有任何可读图片 → `DECODE_FAILED`，退出 2。
- 部分图片解码失败 → 仍出表，`status = "partial"`，失败项进 `errors[]`。
- 标签字体链：`msyh.ttc` → `msyhbd.ttc` → `segoeui.ttf` → `arial.ttf`。找不到可用字体时照常出表，附 `LABEL_FONT_MISSING` 警告。
- **只接受目录。** `find` 的 JSON 结果不能直接作为输入；需要缩小范围时，只能按目录组织或由调用方另行筛选。

`data`：

```json
{
  "output": "D:/sheet.jpg",
  "images_included": 96
}
```

`images_included` 是真正进入联系表的张数，可能小于成功解析的图片数（解码失败项被跳过）。

---

## 10. open

```text
image-viewer open <file>
```

先 `read_info` 校验（文件缺失 → `FILE_NOT_FOUND`；内容不支持 → `UNSUPPORTED_FORMAT`；链接 → `INVALID_ARGUMENT`），再定位桌面可执行文件并带路径启动。

定位顺序：

1. `IMAGE_VIEWER_DESKTOP`。设置了但指向不存在的文件 → 直接 `APP_NOT_FOUND`，不静默回退。
2. CLI 同级的 `image-viewer-desktop.exe`。
3. `%LOCALAPPDATA%\Image Viewer\`：先找 `image-viewer-desktop.exe`，再找 `Image Viewer.exe`。
4. `%LOCALAPPDATA%\Programs\Image Viewer\`：同样两种文件名。
5. `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%\Image Viewer\`：同样两种文件名。

本地实测的 NSIS 安装结果是 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。全部找不到 → `APP_NOT_FOUND`，退出 2。

单实例逻辑全在桌面侧：应用已在运行时，第二个实例把路径转交给首实例、窗口置前，然后自行退出。CLI 只负责启动进程。

开发构建的 exe 依赖 Vite dev server（端口 5173），冷启动可能白屏；打包版没有这个问题。

`data`：

```json
{ "path": "D:/images/photo001.jpg" }
```

**桌面独有能力（1.1.0）：** 预览旋转与从剪贴板打开只在桌面应用里提供，CLI 没有对应命令，JSON 封装、字段与退出码也未变化。需要这两项能力时按上面的定位顺序启动桌面版；不要为它们扩展 CLI 参数或 Skill 指令。

---

## 11. 实现细节与已知偏差

这些是源码的实际行为，调用方需要知道：

1. **table 模式吞掉诊断。** `scan --format table` 不打印 `errors` / `warnings`；整体失败时 stdout 为空。
2. **`thumbnails` 不做幂等覆盖。** 同一输出目录重复运行会生成 `-1` 后缀副本，而不是覆盖旧文件。
3. **`contact-sheet` 只吃目录。** `find` 的结果无法直接喂给它；V1.0 也不支持文件清单或分页。
4. **内部扫描限额不可调。** `thumbnails` / `contact-sheet` 使用默认 `max-files=10000` / `max-depth=8`，没有对应参数；超限时先截断（可能有 `SCAN_TRUNCATED` 警告），联系表随后可能因图片数超过 `--max-images` 而报错。
5. **`contact-sheet` 的扩展名校验接受 `.jpeg`，但错误提示只写 `.jpg, .png or .webp`。**
6. **`find --format` 与 `scan --format` 同名不同义。** 前者筛图片格式，后者选输出格式。
7. **剪贴板与旋转不在 CLI。** 两项能力由桌面命令 `open_clipboard_image` 与前端实现；CLI 无法触发，也不读写剪贴板缓存以外的任何新位置。

---

## 12. 环境变量

| 变量 | 影响 | 默认 | 硬上限 |
| --- | --- | --- | --- |
| `IMAGE_VIEWER_MAX_FILE_BYTES` | 单文件字节上限 | 256 MiB | 1 GiB |
| `IMAGE_VIEWER_MAX_PIXELS` | 像素总数上限 | 100 MP | 400 MP |
| `IMAGE_VIEWER_MAX_SIDE` | 单边像素上限 | 30000 | 65535 |
| `IMAGE_VIEWER_DECODE_TIMEOUT_MS` | 单文件解码超时 | 5000 ms | 30000 ms |
| `IMAGE_VIEWER_CACHE_DIR` | 缩略图缓存目录覆盖 | 见 §13 | — |
| `IMAGE_VIEWER_DESKTOP` | 桌面可执行文件路径覆盖（`open`） | 无 | — |

所有数值先解析、再钳制到硬上限；环境变量不能突破硬上限。解析失败时回落到默认值。**显式设为 0 会被当作 0 使用**，不是"恢复默认"：`IMAGE_VIEWER_MAX_FILE_BYTES=0` 会让所有非空文件触发 `FILE_TOO_LARGE`，像素/单边同理。唯一例外是 `IMAGE_VIEWER_DECODE_TIMEOUT_MS=0`，它回落到默认 5000 ms。

---

## 13. 缓存

- 位置：`%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`；`IMAGE_VIEWER_CACHE_DIR` 可覆盖；`LOCALAPPDATA` 不可用时退到临时目录。
- 键：`sha256(绝对路径 + mtime 纳秒 + 文件大小 + 目标尺寸 + 输出格式)`，文件名 `<key>.<ext>`。
- 容量默认 1 GiB；按缓存文件的修改时间做 LRU 淘汰；刚写入的条目不淘汰。
- 只在成功生成后写入；失败、超时、超限的文件不会进缓存。
- 命中时会重新读原图头部并校验缓存文件；损坏条目删除后重建。
- CLI `thumbnails` 默认使用共享缓存；`--no-cache` 不读不写。

---

## 14. JSON Schema

以下 schema 描述 CLI 的 JSON 输出（draft 2020-12）。`data` 的具体形状由 `command` 决定；`status = "error"` 时 `data` 为 `null`。

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "$id": "https://microtoolslab.example/image-viewer/cli.schema.json",
  "$defs": {
    "problem": {
      "type": "object",
      "required": ["code", "message"],
      "properties": {
        "code": { "type": "string" },
        "message": { "type": "string" },
        "path": { "type": "string" }
      },
      "additionalProperties": false
    },
    "image": {
      "type": "object",
      "required": [
        "path", "relative_path", "format", "width", "height",
        "size_bytes", "mtime"
      ],
      "properties": {
        "path": { "type": "string" },
        "relative_path": { "type": "string" },
        "format": { "enum": ["jpeg", "png", "webp", "gif"] },
        "width": { "type": "integer", "minimum": 0 },
        "height": { "type": "integer", "minimum": 0 },
        "size_bytes": { "type": "integer", "minimum": 0 },
        "mtime": { "type": ["string", "null"] }
      },
      "additionalProperties": false
    },
    "scanData": {
      "type": "object",
      "required": ["root", "recursive", "truncated", "count", "images"],
      "properties": {
        "root": { "type": "string" },
        "recursive": { "type": "boolean" },
        "truncated": { "type": "boolean" },
        "count": { "type": "integer", "minimum": 0 },
        "images": { "type": "array", "items": { "$ref": "#/$defs/image" } }
      },
      "additionalProperties": false
    },
    "infoData": {
      "type": "object",
      "required": [
        "path", "format", "mime", "width", "height",
        "size_bytes", "mtime", "animated"
      ],
      "properties": {
        "path": { "type": "string" },
        "format": { "enum": ["jpeg", "png", "webp", "gif"] },
        "mime": { "type": "string" },
        "width": { "type": "integer", "minimum": 0 },
        "height": { "type": "integer", "minimum": 0 },
        "size_bytes": { "type": "integer", "minimum": 0 },
        "mtime": { "type": ["string", "null"] },
        "animated": { "type": "boolean" }
      },
      "additionalProperties": false
    },
    "thumbnailsData": {
      "type": "object",
      "required": ["output_dir", "generated", "failed"],
      "properties": {
        "output_dir": { "type": "string" },
        "generated": { "type": "integer", "minimum": 0 },
        "failed": { "type": "integer", "minimum": 0 }
      },
      "additionalProperties": false
    },
    "contactSheetData": {
      "type": "object",
      "required": ["output", "images_included"],
      "properties": {
        "output": { "type": "string" },
        "images_included": { "type": "integer", "minimum": 0 }
      },
      "additionalProperties": false
    },
    "openData": {
      "type": "object",
      "required": ["path"],
      "properties": {
        "path": { "type": "string" }
      },
      "additionalProperties": false
    }
  },
  "type": "object",
  "required": ["status", "command", "data", "errors", "warnings"],
  "properties": {
    "status": { "enum": ["success", "partial", "error"] },
    "command": {
      "enum": ["scan", "info", "find", "thumbnails", "contact-sheet", "open", ""]
    },
    "data": {
      "oneOf": [
        { "type": "null" },
        { "$ref": "#/$defs/scanData" },
        { "$ref": "#/$defs/infoData" },
        { "$ref": "#/$defs/thumbnailsData" },
        { "$ref": "#/$defs/contactSheetData" },
        { "$ref": "#/$defs/openData" }
      ]
    },
    "errors": { "type": "array", "items": { "$ref": "#/$defs/problem" } },
    "warnings": { "type": "array", "items": { "$ref": "#/$defs/problem" } }
  },
  "additionalProperties": false
}
```

---

## 15. 错误码与警告码

### 错误码

| code | 含义 | 常见位置 |
| --- | --- | --- |
| `INVALID_ARGUMENT` | 参数缺失或非法 | 信封顶层，退出 1 |
| `FILE_NOT_FOUND` | 文件或目录不存在 | `scan` / `info` / `open` |
| `PATH_NOT_DIRECTORY` | 期望目录但给了文件 | `scan` / `find` / `thumbnails` / `contact-sheet` |
| `PERMISSION_DENIED` | 无读取权限 | 扫描或单文件 |
| `UNSUPPORTED_FORMAT` | 扩展名或内容不受支持 | 单文件 |
| `DECODE_FAILED` | 文件损坏、截断，或联系表无可用图片 | 单文件 |
| `IMAGE_TOO_LARGE` | 超过像素或单边上限 | 单文件 |
| `DECODE_TIMEOUT` | 单文件解码超时 | 缩略图 / 联系表 |
| `FILE_TOO_LARGE` | 超过文件字节上限 | 单文件 |
| `OUTPUT_CONFLICT` | 输出与输入重叠或不可写 | `thumbnails` / `contact-sheet` |
| `CONTACT_SHEET_TOO_LARGE` | 图片数超过 `--max-images` | `contact-sheet`，退出 2 |
| `APP_NOT_FOUND` | 找不到桌面应用 | `open`，退出 2 |
| `IO_ERROR` | 其他文件系统错误 | 任意 |
| `INTERNAL_ERROR` | 未预期错误 | 任意 |

单文件错误出现在 `errors[]` 里时，整体退出码通常是 3（partial），不是 2。

### 警告码

| code | 含义 |
| --- | --- |
| `SCAN_TRUNCATED` | 触及 `--max-files` 或 `--max-depth`，结果不完整 |
| `LINK_SKIPPED` | 跳过了符号链接 / junction（message 原文写作 reparse point），数量写在 message 里 |
| `LABEL_FONT_MISSING` | 联系表要求标签但没找到可用字体，标签被跳过 |
