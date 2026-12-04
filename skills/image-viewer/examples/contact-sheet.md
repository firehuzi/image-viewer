# 工作流：生成联系表

用户说："把 `D:\Shots\2026-05` 做成一张联系表，带文件名。"

## 1. 探测

```bash
image-viewer --version
```

## 2. 先数一下，避免撞上限

```bash
image-viewer scan "D:\Shots\2026-05"
```

看 `data.count`。联系表默认只收 100 张，硬上限 400 张：

- `count <= 100`：默认参数就够。
- `100 < count <= 400`：把 `--max-images` 设成 `count`（必须显式加）。
- `count > 400`：一张表做不下。V1.0 没有分页，也不自动分批。只能按子目录分别出表，或请用户换一个更小的目录；不要谎称"会自动分页"。

如果 `scan` 返回 `status = "partial"`，联系表里也会跳过这些坏文件，`images_included` 会小于 `count`。

## 3. 生成

```bash
image-viewer contact-sheet "D:\Shots\2026-05" --output "D:\Shots\2026-05-sheet.jpg" --label --max-images 137
```

参数要点：

- `--output` 必须以 `.jpg` / `.png` / `.webp` 结尾，否则直接 `INVALID_ARGUMENT`（退出码 1）。
- `--label` 会在每格下面写文件名，超过 24 个字符会截断。
- `--columns` 不填就自动（`ceil(√n)`，钳制在 2–8）。
- `--recursive` 只在用户要求包含子目录时加。
- 输出文件是**新文件**，不会碰到任何原图；但不要把它命名成和原图同名同目录，否则 `OUTPUT_CONFLICT`。

用户没指定输出位置时，选一个明确的地方（比如临时目录或工作目录），并在回复里写清完整路径。

## 4. 读结果

```json
{
  "status": "success",
  "command": "contact-sheet",
  "data": {
    "output": "D:/Shots/2026-05-sheet.jpg",
    "images_included": 135
  },
  "errors": [],
  "warnings": []
}
```

回答形如："联系表已生成：`D:\Shots\2026-05-sheet.jpg`，包含 135 张。"不要描述表里的画面内容——你没看过。

## 5. partial

```json
{
  "status": "partial",
  "command": "contact-sheet",
  "data": { "output": "D:/Shots/2026-05-sheet.jpg", "images_included": 133 },
  "errors": [
    { "code": "DECODE_FAILED", "message": "...", "path": "D:/Shots/2026-05/broken.jpg" }
  ],
  "warnings": []
}
```

表仍然有效。报告"已生成，含 133 张；另有 2 张读取失败被跳过"，并列出失败文件的路径。

## 6. 常见失败

| 现象 | 错误码 | 处理 |
| --- | --- | --- |
| 目录图片数超过 `--max-images` | `CONTACT_SHEET_TOO_LARGE`（退出码 2） | 用第 2 步的 `count` 重设 `--max-images`（不超过 400），或按子目录拆开 |
| 输出路径是输入目录、或等于某张原图 | `OUTPUT_CONFLICT`（退出码 2） | 换一个输出文件名 |
| 目录里没有任何可读图片 | `DECODE_FAILED`（退出码 2） | 如实报告，不要用空目录重试 |
| 加了 `--label` 但没找到字体 | 警告 `LABEL_FONT_MISSING` | 表照常生成，只是没有标签；据实说明 |

## 7. 不要做的事

- 不要为了"凑一张表"而把图片复制、移动到新目录——那是你替用户改文件，越界了。
- 不要在 `count > 400` 时偷偷只取前 400 张，悄悄截断结果。
- 不要声称看过联系表内容或点评画面。
