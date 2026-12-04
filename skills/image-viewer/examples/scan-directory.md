# 工作流：列出一个目录里的图片

用户说："看看 `D:\Photos\2026` 里有什么图。"

## 1. 探测

```bash
image-viewer --version
```

输出 `image-viewer 1.0.0`、退出码 0 → 继续。否则报告未安装并停止。

## 2. 扫描单层

```bash
image-viewer scan "D:\Photos\2026"
```

返回（示意）：

```json
{
  "status": "success",
  "command": "scan",
  "data": {
    "root": "D:/Photos/2026",
    "recursive": false,
    "truncated": false,
    "count": 37,
    "images": [
      {
        "path": "D:/Photos/2026/IMG_0001.jpg",
        "relative_path": "IMG_0001.jpg",
        "format": "jpeg",
        "width": 4032,
        "height": 3024,
        "size_bytes": 5242880,
        "mtime": "2026-05-01T09:12:00Z"
      }
    ]
  },
  "errors": [],
  "warnings": []
}
```

## 3. 汇总

从 `data.images` 统计，不要重新扫描：

- 总数：`data.count`
- 格式分布：按 `format` 分组计数
- 尺寸范围：`width` / `height` 的最小最大值
- 体积：`size_bytes` 求和与最大值

给用户的回答形如："`D:\Photos\2026` 单层有 37 张：JPEG 35、PNG 2；最小 800×600，最大 4032×3024；合计约 180 MB。修改时间从 2026-05-01 到 2026-05-03。"

（上面的数字只是格式示意，实际以命令输出为准。）

## 4. 要看子目录怎么办

`scan` **不返回子目录清单**，只返回图片。所以：

- 用户说"包括子目录" → 加 `--recursive` 重跑。`relative_path` 会带上子目录前缀，可以据此分组。
- 用户只想知道某几个子目录 → 让用户给出目录名，分别 `scan`，不要猜。

```bash
image-viewer scan "D:\Photos\2026" --recursive
```

## 5. 处理 partial 与截断

如果 `status` 是 `partial`：

```json
{
  "status": "partial",
  "command": "scan",
  "data": { "count": 36, "...": "..." },
  "errors": [
    { "code": "DECODE_FAILED", "message": "...", "path": "D:/Photos/2026/broken.jpg" }
  ],
  "warnings": []
}
```

- 结果照常用，但要告诉用户"36 张可用，1 张读取失败（`DECODE_FAILED`：D:/Photos/2026/broken.jpg）"。
- 不要把 `partial` 说成失败，也不要悄悄丢掉那 36 张。

如果 `data.truncated` 是 `true` 或 `warnings[]` 里有 `SCAN_TRUNCATED`：

- 说明结果被 `--max-files`（默认 10000）或 `--max-depth`（默认 8）截断了，不完整。
- 明确告诉用户"结果被截断"，需要完整列表时再调高上限重跑，不要默认结果就是全部。

如果目录本身就不存在或不是目录，`status = "error"`、`data = null`、退出码 2，错误码是 `FILE_NOT_FOUND` 或 `PATH_NOT_DIRECTORY`。直接转述，不要换个目录重试。

## 6. 不要做的事

- 不要为了"看得更全"而对 `D:\` 或用户主目录跑 `scan`。
- 不要因为文件名像某种内容就下结论——这里只有元数据。
