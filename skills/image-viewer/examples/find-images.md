# 工作流：按尺寸和格式筛选

用户说："在 `D:\Assets` 里找宽度至少 2000 的 PNG，包括子目录。"

## 1. 探测

```bash
image-viewer --version
```

## 2. 一条命令表达全部条件

```bash
image-viewer find "D:\Assets" --recursive --format png --min-width 2000
```

`find` 的条件是 **AND**：格式、宽、高、体积必须同时满足。

- `--format` 这里是**图片格式**，不是输出格式。多个格式用逗号：`--format png,webp`。
- 宽高是闭区间：`--min-width 2000` 表示 `>= 2000`。
- 体积单位是字节：`--min-size 1048576` 表示 1 MiB 以上。

## 3. 读结果

```json
{
  "status": "success",
  "command": "find",
  "data": {
    "root": "D:/Assets",
    "recursive": true,
    "truncated": false,
    "count": 12,
    "images": [
      {
        "path": "D:/Assets/ui/hero@2x.png",
        "relative_path": "ui/hero@2x.png",
        "format": "png",
        "width": 2560,
        "height": 1440,
        "size_bytes": 1835008,
        "mtime": "2026-04-11T03:20:00Z"
      }
    ]
  },
  "errors": [],
  "warnings": []
}
```

回答形如："`D:\Assets` 递归共 12 张 PNG 宽度 ≥ 2000，最大的 2560×1440。清单：…"

`images` 已按 `relative_path` 排好；如果要按体积或尺寸排，在拿到 JSON 之后自己排，不要为排序再扫一遍目录。

## 4. 命中为零

- `status = "success"`、`data.count = 0`、`images` 为空 → 真的没有符合条件的图。直接说没有，不要放宽条件偷偷重试。
- `status = "error"`、`data = null` → 扫描阶段就失败了（根不存在、无权限等），看 `errors[0].code`。

## 5. partial 不等于零命中

`find` 的 `partial` 可能出现在"有命中但也有坏文件"的情况：

```json
{
  "status": "partial",
  "command": "find",
  "data": { "count": 12, "...": "..." },
  "errors": [
    { "code": "DECODE_FAILED", "message": "...", "path": "D:/Assets/broken.png" }
  ],
  "warnings": []
}
```

这时 12 条命中仍然有效；报告结果，同时补一句"另有 1 个文件读取失败"。不要把 `partial` 当成"没找到"。

## 6. 截断

`data.truncated = true` 或警告里有 `SCAN_TRUNCATED`，说明扫描在 `--max-files`（默认 10000）处停了，命中数可能偏少。明确告诉用户结果不完整，需要时调高 `--max-files` 重跑。

## 7. 常见参数错误

以下会直接 `INVALID_ARGUMENT`、退出码 1，`command` 为空字符串：

- `--min-width` 大于 `--max-width`（高、体积同理）。
- `--format` 写了不支持的名字，比如 `--format bmp`。

把错误信息原样转述给用户，不要自己改成别的参数重试。

## 8. 接着做（注意限制）

`thumbnails` 和 `contact-sheet` 只接受**目录**，不接受文件清单。`find` 的结果没法直接喂给它们。

所以不要说"我筛出这 12 张，然后生成联系表"——`contact-sheet` 会把那个目录里所有支持的图片都放进去，不受 `find` 条件影响。

能做的是：

- 按子目录分别出表：用命中项的 `relative_path` 前缀分组，对每个子目录单独调用。
- 图片总数没超过 `--max-images` 时，直接对原目录调用，并在结果里说明"表里包含该目录全部 N 张，不只是筛选命中的那些"。
- 如果用户要的是"只对子集出表"，需要用户自己把子集整理到一个独立目录——那是用户的写操作，不要替用户做。
