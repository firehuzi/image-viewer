# JSON 输出结构

CLI 的 JSON 字段一律 **snake_case**。桌面应用的 Tauri payload 是 camelCase，两者不要混用；判断 CLI 结果只看本文。

## 信封

所有命令的成功与可恢复失败都输出同一个信封：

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
| `errors` | array | 失败项，元素见下 |
| `warnings` | array | 警告项，元素见下 |

### errors[] / warnings[] 元素

```json
{ "code": "DECODE_FAILED", "message": "decode failed: ...", "path": "C:/images/broken.jpg" }
```

- `code`：稳定错误码，见文末表。
- `message`：给人读的上下文，不要用于程序判断。
- `path`：仅在文件相关错误中存在；不存在时该字段整个省略，不是 `null`。

## scan / find

两个命令的 `data` 结构相同：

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

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `root` | string | 扫描根的绝对路径，正斜杠 |
| `recursive` | bool | 本次是否递归 |
| `truncated` | bool | 是否因 `--max-files` / `--max-depth` 截断 |
| `count` | number | `images` 的条数；`find` 里是**命中数** |
| `images[].path` | string | 绝对路径，正斜杠 |
| `images[].relative_path` | string | 相对扫描根；根目录自身为空字符串 |
| `images[].format` | string | `jpeg` / `png` / `webp` / `gif`，由文件内容判定 |
| `images[].width` / `height` | number | 像素，来自文件头 |
| `images[].size_bytes` | number | 文件字节数 |
| `images[].mtime` | string \| null | RFC 3339 UTC，如 `2026-12-02T10:00:00Z`；取不到时为 `null` |

`data` 为 `null` 的条件：扫描本身失败（根不存在、不是目录、根是链接），或 `status = "error"`。

## info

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

| 字段 | 类型 | 语义 |
| --- | --- | --- |
| `format` | string | `jpeg` / `png` / `webp` / `gif` |
| `mime` | string | 对应 MIME 类型 |
| `animated` | bool | 仅 GIF（帧数 > 1）与 WebP（VP8X 动画标志）可能为 `true`；PNG/JPEG 恒为 `false` |

`info` 只读文件头，不含 EXIF、拍摄时间、GPS、相机信息。

## thumbnails

```json
{
  "output_dir": "D:/thumbs",
  "generated": 118,
  "failed": 2
}
```

`output_dir` 是绝对路径；`generated + failed` 等于扫描到的图片数。

## contact-sheet

```json
{
  "output": "D:/sheet.jpg",
  "images_included": 96
}
```

`images_included` 是真正进入联系表的张数，可能小于扫描到的图片数（失败项被跳过）。

## open

```json
{ "path": "D:/images/photo001.jpg" }
```

## status 判定规则

| 命令 | success | partial | error |
| --- | --- | --- | --- |
| `scan` | `errors` 为空 | 有错误项，但至少有一张图 | 有错误项且没有任何图（`data = null`） |
| `find` | 扫描无错误 | 有扫描错误，但至少一条命中 | 有扫描错误且零命中（`data = null`） |
| `info` | 读到文件头 | — | 任何失败 |
| `thumbnails` | 无失败 | 至少成功一张，也有失败 | 有失败且一张都没成功（`data = null`） |
| `contact-sheet` | 无失败 | 至少一张进表，也有失败 | 没有可读图片或输出失败（`data = null`） |
| `open` | 已启动应用 | — | 校验或定位失败（`data = null`） |

注意：`find` 的 `partial` 可能在**有命中**时出现。不要把 `partial` 当成"没结果"。

## 退出码对应

| status | 退出码 |
| --- | --- |
| `success` | 0 |
| `partial` | 3 |
| `error` | 2 |
| 参数错误（信封里 `command` 为 `""`、`errors[0].code = INVALID_ARGUMENT`） | 1 |

## 错误码

| code | 含义 | 常见位置 |
| --- | --- | --- |
| `INVALID_ARGUMENT` | 参数缺失或非法 | 信封顶层，退出码 1 |
| `FILE_NOT_FOUND` | 文件不存在 | `info` / `scan` / `open` |
| `PATH_NOT_DIRECTORY` | 期望目录但给了文件 | `scan` / `find` / `thumbnails` / `contact-sheet` |
| `PERMISSION_DENIED` | 无读取权限 | 扫描 or 单文件 |
| `UNSUPPORTED_FORMAT` | 扩展名或内容不受支持 | 单文件 |
| `DECODE_FAILED` | 文件损坏、截断，或联系表无可用图片 | 单文件 |
| `IMAGE_TOO_LARGE` | 超过像素或单边上限 | 单文件 |
| `DECODE_TIMEOUT` | 单文件解码超时 | 单文件 |
| `FILE_TOO_LARGE` | 超过文件字节上限 | 单文件 |
| `OUTPUT_CONFLICT` | 输出与输入重叠或不可写 | `thumbnails` / `contact-sheet` |
| `CONTACT_SHEET_TOO_LARGE` | 图片数超过 `--max-images` | `contact-sheet`，退出码 2 |
| `APP_NOT_FOUND` | 找不到桌面应用 | `open`，退出码 2 |
| `IO_ERROR` | 其他文件系统错误 | 任意 |
| `INTERNAL_ERROR` | 未预期错误 | 任意 |

单文件错误出现在 `errors[]` 里时，整体退出码通常是 3（partial），不是 2。

## 警告码

| code | 含义 |
| --- | --- |
| `SCAN_TRUNCATED` | 触及 `--max-files` 或 `--max-depth`，结果不完整 |
| `LINK_SKIPPED` | 跳过了符号链接 / junction / 重解析点，数量写在 message 里 |
| `LABEL_FONT_MISSING` | 联系表要求标签但没找到可用字体，标签被跳过 |

## 一个 partial 的完整例子

```json
{
  "status": "partial",
  "command": "scan",
  "data": {
    "root": "C:/Users/me/AppData/Local/Temp/image-viewer-smoke",
    "recursive": false,
    "truncated": false,
    "count": 9,
    "images": []
  },
  "errors": [
    {
      "code": "DECODE_FAILED",
      "message": "decode failed: ...",
      "path": "C:/Users/me/AppData/Local/Temp/image-viewer-smoke/broken.jpg"
    }
  ],
  "warnings": []
}
```

（`images` 这里省略了内容，实际会列出成功项。）
