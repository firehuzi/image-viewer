# CLI 参考

命令形式：`image-viewer <command> [options]`。CLI 独立运行，不需要桌面应用在跑。

## 全局选项

| 选项 | 作用 |
| --- | --- |
| `--quiet` | 压制诊断输出。与 `--verbose` 同时给时 `--quiet` 优先 |
| `--verbose` | 把诊断（含每文件进度）写到 stderr；stdout 仍是纯 JSON |
| `--version` | 打印 `image-viewer <版本>` 文本，退出码 0 |
| `--help` | 打印帮助文本，退出码 0 |

全局选项可以放在子命令前或后：`image-viewer --verbose scan ...` 与 `image-viewer scan ... --verbose` 等价。

默认（不加 `--verbose` / `--quiet`）stderr 为空。

## 退出码

| 码 | 含义 |
| --- | --- |
| 0 | 成功，可能带 warning |
| 1 | 参数或用法错误（`INVALID_ARGUMENT`） |
| 2 | 失败，没有可用结果 |
| 3 | 部分成功（`status = "partial"`） |

`--help` / `--version` 走文本输出、退出码 0；参数错误输出 JSON 信封、退出码 1。

## scan

```bash
image-viewer scan <path> [--recursive] [--format json|table] [--max-files N] [--max-depth N] [--extensions jpg,png,...]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `<path>` | 必填 | 扫描根目录 |
| `--recursive` | 关 | 递归子目录；不加只扫单层 |
| `--format` | `json` | 输出格式。`table` 是给人看的 TSV，字段不稳定，Agent 不要用 |
| `--max-files` | 10000 | 上限只统计成功解析的图片，失败文件不占名额 |
| `--max-depth` | 8 | 仅递归时有意义；超限置 `truncated=true` |
| `--extensions` | `jpg,jpeg,png,webp,gif` | 逗号分隔；先按扩展名筛候选，真实格式仍由文件内容判定 |

行为要点：

- 符号链接、junction、重解析点一律跳过，并在 `warnings[]` 里给 `LINK_SKIPPED`（不删不报错）。
- 结果按 `relative_path` 的字节序排序。
- `data.images[].path` 是绝对路径、正斜杠；`relative_path` 相对扫描根，根目录自身为空字符串。
- 目录读不了 / 文件头坏了进 `errors[]`（`PERMISSION_DENIED` / `DECODE_FAILED` / `UNSUPPORTED_FORMAT`）。

`data` 结构见 `json-schema.md#scan--find`。

## info

```bash
image-viewer info <file>
```

只读文件头，不解码全图，不解析 EXIF。`animated` 只有 GIF（帧计数）和 WebP（VP8X 标志）会为 `true`；PNG/JPEG 恒为 `false`。

文件不存在 → `FILE_NOT_FOUND`，退出码 2；内容不是受支持格式 → `UNSUPPORTED_FORMAT`，退出码 2。

## find

```bash
image-viewer find <path> \
  [--recursive] \
  [--format png,jpeg] \
  [--min-width N] [--max-width N] \
  [--min-height N] [--max-height N] \
  [--min-size BYTES] [--max-size BYTES] \
  [--max-files N] [--max-depth N] [--extensions ...]
```

- 所有条件之间是 **AND**：全部满足才留下。
- `--format` 是**图片格式**（`jpeg` / `png` / `webp` / `gif`，接受 `jpg`），可逗号分隔多个；不是输出格式。`find` 没有 table 输出。
- 宽、高、体积都是闭区间（`>=` / `<=`）。
- `--min-width` 大于 `--max-width`（高、体积同理）→ `INVALID_ARGUMENT`，退出码 1。
- 扫描仍然受 `--max-files` / `--max-depth` 限制；`data.count` 是**命中数**，不是扫描数。

## thumbnails

```bash
image-viewer thumbnails <path> --output <dir> [--size N] [--format jpg|png|webp] [--recursive] [--no-cache]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `--output` | 必填 | 输出目录；不存在会自动创建 |
| `--size` | 256 | 最长边像素，范围 64–1024，超范围 → `INVALID_ARGUMENT` |
| `--format` | `webp` | `jpg` / `png` / `webp` |
| `--recursive` | 关 | 是否含子目录 |
| `--no-cache` | 关 | 不读不写共享缓存，逐张直接渲染 |

行为：

- 保持宽高比，最长边等于 `--size`。
- 输出文件名 = 原文件名主干 + `.<size>.<ext>`；重名追加 `-1`、`-2`。
- 输出目录不能等于输入目录（`OUTPUT_CONFLICT`，退出码 2）。
- 默认走共享缓存（`%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`，可用 `IMAGE_VIEWER_CACHE_DIR` 覆盖）；命中则复制缓存文件。
- 单张失败不中断，进 `errors[]`，结果 `status = "partial"`。

`data`：`{ output_dir, generated, failed }`。

## contact-sheet

```bash
image-viewer contact-sheet <path> --output <file> [--columns N] [--thumb-size N] [--label] [--recursive] [--max-images N]
```

| 参数 | 默认 | 说明 |
| --- | --- | --- |
| `--output` | 必填 | 单个输出图；**必须**以 `.jpg` / `.png` / `.webp` 结尾，否则 `INVALID_ARGUMENT` |
| `--columns` | 自动 | 2–8；自动时取 `ceil(√n)` 再钳制到 2–8 |
| `--thumb-size` | 256 | 64–1024 |
| `--label` | 关 | 每格下方画文件名，截断到 24 个字符 |
| `--recursive` | 关 | 是否含子目录 |
| `--max-images` | 100 | 1–400；目录图片数超过它就报错，不会自动分批 |

行为：

- 白底、等宽网格，图片按输入总数布局；中途失败会留空格，不紧凑重排。
- 目录里图片数超过 `--max-images` → `CONTACT_SHEET_TOO_LARGE`，退出码 2。先用 `find` 缩小范围或分目录调用；V1.0 没有分页。
- 输出路径等于输入目录、或等于某张原图 → `OUTPUT_CONFLICT`，退出码 2。
- 没有任何可读图片 → `DECODE_FAILED`，退出码 2。
- 部分图片解码失败 → 仍出表，`status = "partial"`。
- 标签依赖系统字体；找不到字体时不出标签，给 `LABEL_FONT_MISSING` 警告。

`data`：`{ output, images_included }`。

## open

```bash
image-viewer open <file>
```

先 `read_info` 校验（文件缺失 → `FILE_NOT_FOUND`；内容不支持 → `UNSUPPORTED_FORMAT`），再定位桌面可执行文件并带绝对路径启动。单实例逻辑在桌面侧：应用已在运行时，第二实例把路径转交并退出。

定位顺序：

1. `IMAGE_VIEWER_DESKTOP` 环境变量。设置了但指向不存在的文件 → 直接 `APP_NOT_FOUND`，不静默回退。
2. CLI 同级的 `image-viewer-desktop.exe`。
3. `%LOCALAPPDATA%\Programs\Image Viewer\Image Viewer.exe`
4. `%LOCALAPPDATA%\Image Viewer\Image Viewer.exe`
5. `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%` 下的 `Image Viewer\Image Viewer.exe`

全部找不到 → `APP_NOT_FOUND`，退出码 2。

注意：开发构建的 exe 依赖 Vite dev server，冷启动会白屏；打包后没有这个问题。Agent 不要主动调用 `open`，除非用户明确要求。

`data`：`{ path }`。

## 环境变量

| 变量 | 影响 |
| --- | --- |
| `IMAGE_VIEWER_MAX_FILE_BYTES` | 单文件字节上限，默认 256 MiB，硬上限 1 GiB |
| `IMAGE_VIEWER_MAX_PIXELS` | 像素总数上限，默认 100 MP，硬上限 400 MP |
| `IMAGE_VIEWER_MAX_SIDE` | 单边像素上限，默认 30000，硬上限 65535 |
| `IMAGE_VIEWER_DECODE_TIMEOUT_MS` | 单文件解码超时，默认 5000，硬上限 30000 |
| `IMAGE_VIEWER_CACHE_DIR` | 缩略图缓存目录覆盖 |
| `IMAGE_VIEWER_DESKTOP` | 桌面可执行文件路径覆盖（`open` 用） |

所有上限值都会先钳制到硬上限，环境变量不能突破它。

## 缓存

- 位置：`%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`。
- 键：`sha256(绝对路径 + mtime 纳秒 + 大小 + 目标尺寸 + 输出格式)`。
- 容量默认 1 GiB，超出按最后访问时间淘汰（LRU）。
- 只在生成成功后写入；失败、超时、超限的文件不会进缓存。
- 需要干净输出时用 `--no-cache`。
