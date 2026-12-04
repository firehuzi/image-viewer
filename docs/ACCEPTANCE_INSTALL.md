# 安装生命周期验收清单（V1.0）

**状态：执行完成（2026-12-04；含跳过项）。** 本文件定义步骤与判定口径；实测记录写入 `TESTING.md` §5.2–§5.14，结论汇总见 §14 N1。1.0.1 修复版已完成 A/B 复测（§5.10）、交互安装的 SmartScreen / UAC / 向导补测（§5.11）、运行中卸载两轮复跑（§5.12，核心行为已观察，精确点击时刻与有效截图未采集）与多用户验证（§5.13，K3 批准分支通过，UAC 文案与取消分支已决定跳过）；跨用户卸载的 ARP 时点已于同日用管理员账户单机流程补采样（非重跑多用户）；M2/M4/M5 与 J1/J2 已实测通过，M1 按风险跳过（§5.14）。只填实际观察，未执行的项目不写"通过"。

关联记录：`TESTING.md` §5.1（已完成的 NSIS 安装与 `open` 回归）、§9.1（CI）、§9.11（已知缺口）；`HANDOFF.md` §8.2、§9.11。执行结束后按 §14 回写这两份文件。

---

## 0. 测试对象与环境（执行前先填）

以下命令默认在仓库根 `D:\Projects\MicroToolsLab\image-viewer` 执行；需要管理员的那几条会单独标注。

| 项目 | 值 |
| --- | --- |
| 测试日期 / 执行人 | |
| Windows 版本与内部版本 | |
| 当前用户是否管理员 | |
| WebView2 版本 | |
| NSIS 包路径 / SHA-256 | |
| MSI 包路径 / SHA-256 | |
| CLI `image-viewer.exe` 路径 / SHA-256 | |
| 桌面构建日期（安装包 mtime） | |

取哈希与签名状态（一行一条）：

```powershell
Get-FileHash "apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe" -Algorithm SHA256
Get-FileHash "apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.1_x64_en-US.msi" -Algorithm SHA256
Get-FileHash "target\release\image-viewer.exe" -Algorithm SHA256
Get-AuthenticodeSignature "apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe" | Format-List Status,StatusMessage,SignerCertificate
Get-AuthenticodeSignature "apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.1_x64_en-US.msi" | Format-List Status,StatusMessage,SignerCertificate
```

### 0.1 三个必须先决定的前提

1. **安装包是 2026-12-03 构建。** 此后的改动是 `info` / `open` 的路径绝对化，位于 CLI（`crates/cli`），而 `tauri.conf.json` 没有配置 `resources` / `externalBin`，安装包只含桌面主程序。也就是说：安装包日期不影响 CLI 行为；`open` 测试必须用 `target\release\image-viewer.exe`（12-04 重建），不要用 `cargo run`。如果安装目录里出现 `image-viewer.exe`，属异常，记录。
2. **测"升级"必须造第二个版本。** 当前只有 1.0.0；按 §6 临时把四处版本改成 1.0.1 并构建。做完必须改回并记录，否则 `scripts/check-versions.mjs` 与现有产物哈希全部失真。
3. **2026-12-04 起代码与安装包均为 1.0.1**（含 MSI 模板修复）。修复版已重建并复测（`TESTING.md` §5.10）；本节与各节里的 `1.0.0` 路径描述的是修复前的旧包，仅作历史记录；`1.0.1` 复测按同名 `1.0.1` 产物执行。

### 0.2 建议执行顺序

先卸载到干净状态（§7），再做全新安装（§3）；随后同版本覆盖（§5）、静默（§4）、卸载（§7）各跑一轮；再单独测 MSI（§8）与其共存（§9）；签名状态与 SmartScreen（§12）随每次安装顺手记录；升级（§6）放最后，因为它改变版本与产物；最后汇总收尾（§14）。共存按 §9 的 A、B 两轮各跑一次：A 先跑，暴露 `InstallDir` 被继承的路径；B 验证两份真正并存。预计纯操作 1.5–2 小时，不含构建与等待；共存两轮另计 40–60 分钟。

---

## 1. 记录规则

- 只记实际看到的：命令、输出、退出码、路径、截图位置。没跑就写"未执行"，跑不了写"跳过 + 原因"。
- 一行一条命令，避免多行拼接。Windows PowerShell 5.1 下不要设 `$ErrorActionPreference = "Stop"`：原生命令写 stderr 会变成 error record，`scan --verbose`、`open` 之类会误抛 `NativeCommandError`。
- 不为了通过而关 SmartScreen、Defender、UAC 或改 ACL 策略。需要管理员的项目用单独提权窗口，并记录。
- 失败先记录再分析：现象、退出码、日志路径、进程路径。不要在验收过程中顺手改代码；契约级问题按 `docs/SPEC_V1.1.md` 先改规格再改实现。
- 每次安装/卸载前后都记录：进程数、安装目录内容、ARP 条目、快捷方式、缓存目录。

进程数（一行）：

```powershell
(Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue).Count
```

进程实际路径（一行）：

```powershell
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Select-Object Id,Path
```

---

## 2. 契约基线（测试要核对的对象，不是预期结果）

以下来自代码与已发布文档，验收时逐条核对；与实测不符即为偏差。

| 契约 | 依据 |
| --- | --- |
| NSIS 为 per-user 安装，不需管理员；实测位置 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe` | `TESTING.md` §5.1；`tauri.conf.json` 无自定义 NSIS 配置 |
| 进程名 `image-viewer-desktop`，不是 `Image Viewer` | `HANDOFF.md` §6 |
| 版本 1.0.0 同时存在于根 Cargo、package.json、tauri.conf.json、src-tauri Cargo | `scripts/check-versions.mjs` |
| 安装包未签名 | 无签名配置；`SECURITY.md` / `HANDOFF.md` §8.1 |
| CLI `open` 定位顺序：`IMAGE_VIEWER_DESKTOP` → CLI 同级 → `%LOCALAPPDATA%\Image Viewer` → `%LOCALAPPDATA%\Programs\Image Viewer` → `%PROGRAMFILES%\Image Viewer` → `%PROGRAMFILES(X86)%\Image Viewer`；每个目录先 `image-viewer-desktop.exe` 后 `Image Viewer.exe` | `crates/cli/src/main.rs` `resolve_desktop_exe` |
| 找不到桌面程序：`status=error`、`errors[0].code=APP_NOT_FOUND`、退出码 2 | CLI 契约 |
| 缓存目录 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`，卸载是否保留未定义 | `HANDOFF.md` §6 |
| `--version` / `--help` 走文本输出、退出码 0，是"stdout 只放 JSON"的例外 | `CLI_REFERENCE.md` §1、§2 |
| 未配置文件关联；双击图片仍由系统默认程序打开 | `tauri.conf.json` 无 `fileAssociations` |

---

## 3. 全新 NSIS 安装（B）

前置：§7 已执行，机器上没有 Image Viewer 安装、没有运行实例。

### B1 安装包身份

步骤：§0 的哈希与签名命令。

判定：哈希与 `TESTING.md` §2.1 一致；签名为 `NotSigned`。不一致即停止，先查构建来源。

记录：

| 项 | 实际 |
| --- | --- |
| NSIS 哈希 | `11b547373d3dbb6aba7622c7fd074ce9fa39d051801836b5405d00a273fc74cd`（2026-12-04，与 `TESTING.md` §2.1 一致） |
| 签名状态 | `NotSigned`（无签名证书） |

### B2 交互安装与 SmartScreen

步骤：在资源管理器双击 `Image Viewer_1.0.1_x64-setup.exe`。

判定：per-user 安装不应弹 UAC；未签名包可能弹 SmartScreen，记录提示原文、是否可"更多信息 → 仍要运行"、同哈希第二次是否还弹。

记录：

| 项 | 实际 |
| --- | --- |
| 是否弹 UAC | 否（1.0.1，2026-12-04） |
| 是否弹 SmartScreen / 原文 | 首次双击有；执行人选择继续运行。提示原文未记录 |
| 第二次运行是否还弹 | 否（同一个、哈希未变的 1.0.1 安装包） |
| 安装耗时 | 未记录 |

### B3 安装向导

判定：默认安装位置为 `%LOCALAPPDATA%\Image Viewer`；记录向导是否允许改目录、结束页是否提供"立即启动"、是否有语言选择。

记录（1.0.1，2026-12-04）：默认路径 `C:\Users\xheih\AppData\Local\Image Viewer`；向导允许修改目录；完成页提供立即启动选项，应用已启动。语言选择与向导页数未记录。

### B4 安装产物

```powershell
Get-ChildItem "$env:LOCALAPPDATA\Image Viewer" | Select-Object Name,Length,LastWriteTime
(Get-Item "$env:LOCALAPPDATA\Image Viewer\image-viewer-desktop.exe").VersionInfo | Format-List ProductVersion,FileVersion,ProductName,CompanyName,LegalCopyright
```

判定：主程序存在且文件名与基线一致；`ProductVersion` = 当前被测版本（本轮 1.0.1）；存在卸载程序（记录实际文件名，常见为 `uninstall.exe`）；不应出现 CLI 或其他 crate 的 exe。

已核对事实（1.0.1，2026-12-04）：本机目录只有两个文件，`image-viewer-desktop.exe` 11,162,112 B、`ProductVersion` / `FileVersion` 均为 `1.0.1`，以及 `uninstall.exe` 80,934 B；无 CLI。重装后若出现第三个文件，属异常，记录。

记录：目录清单与关键字段见上。

### B5 卸载登记（ARP）

```powershell
Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Image Viewer*' } | Select-Object DisplayName,DisplayVersion,Publisher,InstallLocation,UninstallString,PSChildName | Format-List
Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Image Viewer*' } | Select-Object DisplayName,DisplayVersion,Publisher,InstallLocation,UninstallString,PSChildName | Format-List
```

判定：HKCU 恰好一条；字段齐全，`DisplayVersion` = 当前被测版本、`Publisher` = `Micro Tools Lab`、`InstallLocation` 与实际一致；HKLM 无条目。记录 `PSChildName`（键名）与 `UninstallString`。

记录（1.0.1，2026-12-04）：HKCU 一条，`PSChildName = Image Viewer`、`DisplayVersion = 1.0.1`、`Publisher = Micro Tools Lab`、`InstallLocation = "C:\Users\xheih\AppData\Local\Image Viewer"`、`UninstallString = "C:\Users\xheih\AppData\Local\Image Viewer\uninstall.exe"`；HKLM 无条目。

### B6 快捷方式

```powershell
Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter '*.lnk' -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*Image Viewer*' } | Select-Object FullName
Get-ChildItem "$env:USERPROFILE\Desktop","$env:PUBLIC\Desktop" -Filter '*.lnk' -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*Image Viewer*' } | Select-Object FullName
```

存在时取目标与工作目录（把 `<lnk>` 换成实际路径，一行）：

```powershell
$s = (New-Object -ComObject WScript.Shell).CreateShortcut('<lnk>'); $s.TargetPath; $s.WorkingDirectory; $s.Arguments
```

判定：开始菜单快捷方式是否存在并指向 `image-viewer-desktop.exe`；桌面快捷方式是否存在按实际记录。快捷方式不存在不自动算失败，但要作为行为事实记下并在 §14 决定是否写进文档。

记录（1.0.1，2026-12-04）：桌面 `C:\Users\xheih\Desktop\Image Viewer.lnk` 与当前用户开始菜单 `C:\Users\xheih\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\Image Viewer.lnk` 均存在；两者目标均为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`，工作目录正确，无参数。

### B7 启动

步骤：分别从开始菜单快捷方式、直接双击 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe` 启动。

判定：窗口标题 `Image Viewer`；进程数 1；进程路径为 `%LOCALAPPDATA%` 副本；无控制台窗口；关闭后进程归零。

### B8 版本自述

```powershell
& "target\release\image-viewer.exe" --version
& "target\release\image-viewer.exe" --version | Out-Null; $LASTEXITCODE
```

判定：CLI 与安装版 `ProductVersion` 均为 1.0.0；`--version` 的 stdout 是 `image-viewer 1.0.0` 文本（文本例外，不是 JSON），退出码 0。

### B9 `open` 冷启动与单实例

```powershell
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Stop-Process
Remove-Item Env:IMAGE_VIEWER_DESKTOP -ErrorAction SilentlyContinue
& "target\release\image-viewer.exe" open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
(Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue).Count
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Select-Object Id,Path
& "target\release\image-viewer.exe" open "$env:TEMP\image-viewer-smoke\jpg-00.jpg"
(Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue).Count
```

判定：两次均 `status=success`；第一次 0→1；第二次仍为 1，窗口置前并切图；进程路径为 `%LOCALAPPDATA%` 副本。夹具不存在时先跑 `scripts\make-smoke-fixtures.ps1`。

### B10 缓存目录

```powershell
Get-ChildItem "$env:LOCALAPPDATA\Micro Tools Lab\Image Viewer\cache\thumbs" -ErrorAction SilentlyContinue | Measure-Object
```

判定：首次浏览/缩略图后目录出现且有文件；记录数量与大小。安装本身是否创建该目录，按实际记录。

### B11 结论

| 项 | 实际 | 结论 |
| --- | --- | --- |
| per-user 无提权 | | |
| 路径与进程名 | | |
| 版本一致 | | |
| `open` 契约 | | |
| 快捷方式 / ARP | | |

---

## 4. 静默安装与静默卸载（C）

### C1 静默安装

```powershell
$p = Start-Process -FilePath "D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

判定：退出码 0；产物、ARP、快捷方式与 §3 一致（逐项对比，不要只看退出码）。NSIS 静默安装没有构建日志，记录耗时作为替代。

### C2 应用运行中静默安装

先启动应用，再执行 C1。

判定：安装器是否自动结束进程、是否静默失败、安装后实例数。记录实际行为；不预设。

### C3 `/D` 自定义目录（记录项，已决定跳过）

**决定（2026-12-04）：跳过，不执行。** 理由：自定义安装目录不是产品契约，安装器默认 per-user 到 `%LOCALAPPDATA%\Image Viewer`。向导页存在改目录入口，但该入口不在契约内，不承诺、不验证；`/D` 只在命令行且作为最后一个参数时生效，Tauri 模板又同时用 `$INSTDIR` 写 ARP、快捷方式与卸载器。静默 `/S` 与交互安装已覆盖默认安装位置行为；若日后要支持自定义目录，先在 `docs/SPEC_V1.1.md` 写契约再测。

原步骤保留备查：

```powershell
$p = Start-Process -FilePath "D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe" -ArgumentList '/S','/D=C:\Temp\ImageViewerTest' -Wait -PassThru; $p.ExitCode
```

判定：Tauri 的 per-user 模板可能忽略 `/D`。按实际记录安装位置，不作为通过/不通过依据；用完先卸载再继续。

### C4 静默卸载

```powershell
Get-ChildItem "$env:LOCALAPPDATA\Image Viewer" | Select-Object Name
$p = Start-Process -FilePath "$env:LOCALAPPDATA\Image Viewer\uninstall.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

卸载程序文件名以 §B4 实际为准；不是 `uninstall.exe` 就替换第一行路径。判定：退出码 0；与服务条款一致的清理结果（对照 §7 记录）。

---

## 5. 同版本覆盖安装（D）

前置：1.0.0 已安装（§3 完成）。

步骤：再运行同一个 setup，交互模式。

判定：ARP 仍恰好一条；`DisplayVersion` 仍 1.0.0；安装目录文件列表无重复副本、无 `-1` 后缀；旧 exe 被替换（mtime 变化）；应用运行中安装时的行为（提示 / 自动关闭 / 失败）记录；安装后 `open` 仍冷启动 0→1。

记录：

| 项 | 实际 |
| --- | --- |
| 运行中安装的行为 | |
| ARP 条目数 / 版本 | |
| 目录是否残留旧文件 | |
| 安装后 `open` | |

---

## 6. 升级安装（E，需要造 1.0.1）

前置：§5 完成，机器为 1.0.0，工作区干净（`git status`）。

### E1 改版本

改四处：根 `Cargo.toml` 的 `workspace.package.version`、`apps\desktop\package.json` 的 `version`、`apps\desktop\src-tauri\tauri.conf.json` 的 `version`、`apps\desktop\src-tauri\Cargo.toml` 的 `version`。然后：

```powershell
node scripts\check-versions.mjs
```

判定：输出 `OK: 4 declarations agree on 1.0.1.`；否则不要构建。

### E2 构建 1.0.1

```powershell
cd apps\desktop
npm run tauri build
```

判定：NSIS 与 MSI 均生成，文件名含 `1.0.1`；记录耗时。

### E3 覆盖安装

应用先启动，再双击 1.0.1 的 setup。

判定：记录是否自动关闭旧进程、是否提示"先卸载"、是否要求重启；安装目录文件是否被替换。

### E4 升级后核对

```powershell
(Get-Item "$env:LOCALAPPDATA\Image Viewer\image-viewer-desktop.exe").VersionInfo.ProductVersion
Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Image Viewer*' } | Select-Object DisplayName,DisplayVersion,InstallLocation,PSChildName
Get-ChildItem "$env:LOCALAPPDATA\Micro Tools Lab\Image Viewer\cache\thumbs" -ErrorAction SilentlyContinue | Measure-Object
& "target\release\image-viewer.exe" open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
```

判定：版本 1.0.1；ARP 仍一条且 1.0.1；缓存保留（数量与升级前一致或只增不减）；`open` 正常且进程路径指向安装目录；旧版本文件不残留。

### E5 降级（可选）

装回 1.0.0 的 setup，记录是否被允许、版本是否回退、ARP 状态。不作为通过条件。

### E6 还原与记录

四处版本改回 1.0.0，重跑 `node scripts\check-versions.mjs`，`git status` 只应剩文档改动。是否重新构建 1.0.0 包以恢复产物（会改变构建时间，但不应改变哈希除非工具链变化）记录为决定，不默认执行。

---

## 7. 卸载（F）

### F1 交互卸载

步骤一：设置 → 应用 → 已安装的应用 → Image Viewer → 卸载。
步骤二：或直接运行 §B4 记录的卸载程序。

判定：per-user 卸载不要求提权；记录是否询问"保留缓存/数据"；记录耗时与结束提示。

### F2 卸载结果

```powershell
Test-Path "$env:LOCALAPPDATA\Image Viewer"
Get-ChildItem "$env:LOCALAPPDATA\Image Viewer" -ErrorAction SilentlyContinue
Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Image Viewer*' } | Select-Object DisplayName,PSChildName
Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs" -Recurse -Filter '*.lnk' -ErrorAction SilentlyContinue | Where-Object { $_.Name -like '*Image Viewer*' } | Select-Object FullName
```

判定：安装目录删除（或记录残留文件）；ARP 条目消失；快捷方式删除；开始菜单程序组不留空目录。逐项记录实际。

### F3 残留

```powershell
Get-ChildItem "$env:LOCALAPPDATA\Micro Tools Lab" -Recurse -ErrorAction SilentlyContinue | Measure-Object
```

判定：缓存目录是否保留。V1.0 没有承诺，按实际记录，并在 §14 决定是否在文档中写明"卸载保留缓存"。

### F4 CLI 侧

```powershell
& "target\release\image-viewer.exe" --version
& "target\release\image-viewer.exe" open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
$LASTEXITCODE
```

判定：CLI 自身不受影响；`open` 返回 `status=error`、`errors[0].code=APP_NOT_FOUND`、退出码 2；stderr 默认仍为空。

### F5 卸载中应用在运行

先启动应用再卸载。

判定：是否阻止卸载、是否自动关闭、是否留下半删目录。记录实际。

记录（1.0.1，2026-12-04）：两轮复跑。没有出现单独的“应用正在运行”警告，卸载器直接显示普通确认页；控件文字包含 `Uninstall Image Viewer`、`Remove Image Viewer from your computer.`、`C:\Users\xheih\AppData\Local\Image Viewer\`、`Delete the application data`，按钮为 `Uninstall`、`Cancel`。执行路径随后进入 `Uninstalling` 进度页。第一轮进程日志记录应用从 1 变 0、转换间隔约 0.217 s，卸载器退出码 0；卸载后安装目录、ARP、快捷方式清理，应用进程 0，无半删目录，`open` → `APP_NOT_FOUND`、退出码 2。缓存保留 6,080 文件 / 28,957,450 B；第一轮后 HKCU 键仍存在（该轮勾选状态未记录），第二轮勾选 `Delete the application data` 后键与父键被删除，与模板仅勾选时才清键的行为一致。精确点击时刻和有效对话框截图未采集，截图文件实际保存了聊天屏幕；结论记为部分通过，证据见 `TESTING.md` §5.12。

### F6 卸载后重装

重跑 §3 的 B4–B9（不必全量），确认机器可回到可用状态。判定与 §3 相同。

---

## 8. MSI 安装（G，需管理员）

前置：NSIS 已卸载（否则分不清 `open` 用的是哪份）。全程在提权的 PowerShell 中进行，并记录。

### G1 静默安装

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/i','"D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi"','/qn','/l*v',"$env:TEMP\iv-msi-install.log") -Wait -PassThru; $p.ExitCode
```

判定：退出码 0；日志无 `Return value 3`。失败时保留日志路径。

### G2 安装位置与文件名

```powershell
Get-ChildItem "C:\Program Files" -Filter 'Image Viewer*' -ErrorAction SilentlyContinue | Select-Object FullName
Get-ChildItem "C:\Program Files\Image Viewer" -ErrorAction SilentlyContinue | Select-Object Name,Length
```

判定：记录实际安装目录（预期 `C:\Program Files\Image Viewer`，以实际为准）；记录主程序文件名（MSI 可能命名为 `Image Viewer.exe`；`resolve_desktop_exe` 两个名字都查，所以这不是缺陷，但要记录）。

### G3 ARP 与 ProductCode

```powershell
Get-ChildItem 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall' | Get-ItemProperty -ErrorAction SilentlyContinue | Where-Object { $_.DisplayName -like '*Image Viewer*' } | Select-Object DisplayName,DisplayVersion,Publisher,InstallLocation,PSChildName | Format-List
```

判定：恰好一条；记录 `PSChildName`（ProductCode GUID）、`InstallLocation`、`DisplayVersion` = 1.0.0；HKCU 无重复条目。

### G4 快捷方式

步骤同 §B6。

判定：记录 MSI（WiX）生成的快捷方式与 NSIS 是否一致；不一致属发布行为差异，记录。

### G5 启动与版本

```powershell
(Get-Item "C:\Program Files\Image Viewer\image-viewer-desktop.exe").VersionInfo.ProductVersion
```

文件名以 G2 实际为准。判定：窗口正常；进程路径在 `C:\Program Files`；`ProductVersion` = 1.0.0。

### G6 `open` 定位

```powershell
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Stop-Process
Remove-Item Env:IMAGE_VIEWER_DESKTOP -ErrorAction SilentlyContinue
& "target\release\image-viewer.exe" open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Select-Object Id,Path
```

判定：`status=success`；进程路径在 `C:\Program Files`（因为 `%LOCALAPPDATA%` 已无副本）；单实例转发仍成立。

### G7 ACL 与可写性

```powershell
icacls "C:\Program Files\Image Viewer"
New-Item "C:\Program Files\Image Viewer\acl-probe.txt" -ErrorAction SilentlyContinue
Test-Path "C:\Program Files\Image Viewer\acl-probe.txt"
```

判定：记录 ACL 主体；普通用户写探测应为不可写（`Test-Path` 为 `False` 或出现拒绝访问）。若可写，属严重偏差，记录并停止后续。

### G8 缓存位置

判定：MSI 版缓存仍应在 per-user 的 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`；经管理员的 SYSTEM 进程写入会落到别处，用户态启动应正常。记录实际。

### G9 MSI 卸载

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/x','{ProductCode}','/qn','/l*v',"$env:TEMP\iv-msi-uninstall.log") -Wait -PassThru; $p.ExitCode
```

`{ProductCode}` 换成 G3 记录的 `PSChildName`。判定：退出码 0；目录、ARP、快捷方式清理情况；缓存残留同 §F3。

### G10 修复（可选）

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/fvomus','{ProductCode}','/qn','/l*v',"$env:TEMP\iv-msi-repair.log") -Wait -PassThru; $p.ExitCode
```

判定：退出码 0，程序仍可启动；记录修复是否重建文件。

### G11 MSI 升级（可选，需 1.0.1 MSI）

在 §6 构建 1.0.1 后，用 `/i` 安装 1.0.1 MSI 覆盖 1.0.0 MSI。判定：ARP 仍一条、版本 1.0.1、无两份并存；否则记录为缺陷。需要时测 `REINSTALLMODE=vomus` 与降级是否被阻止。

---

## 9. NSIS 与 MSI 共存（I，记录项）

前置：§3 与 §8 已各自验证。共存不是承诺功能，只记录行为；结论用"已记录 / 存在风险"，不用"通过"去暗示这是一项承诺。

下面的步骤与命令记录的是 **1.0.0（修复前）** 的 A/B 两轮，包路径与哈希见 `TESTING.md` §5.7、§5.8–§5.9。1.0.1 修复版已用同结构复跑 A/B，结果与判定见 `TESTING.md` §5.10 与本节 I4 第 5 条。

### I0 清场与记录基线

先确认机器上没有安装，并记录注册表键——它是本轮的关键变量：

```powershell
Test-Path "C:\Program Files\Image Viewer"
Test-Path "$env:LOCALAPPDATA\Image Viewer"
Test-Path "$env:LOCALAPPDATA\Programs\Image Viewer"
Test-Path "HKCU:\Software\Micro Tools Lab\Image Viewer"
```

若 `HKCU` 键存在，**记录下来再删除**（这是清场，不是修产品）：

```powershell
Remove-Item "HKCU:\Software\Micro Tools Lab\Image Viewer" -Recurse -Force
```

每轮开始、每次安装/卸载后都记录：进程数、两个目录的 `Test-Path`、ARP 条目及 `InstallLocation`、`HKCU` 键的 `InstallDir`、快捷方式、`open` 的进程路径、退出码、日志路径（`%TEMP%\iv-coexist-a.log` / `-b.log`）。

### I1 顺序 A：NSIS 保持安装 → 装 MSI（先命中共存）

这是清单原来的顺序，也是风险最高的一轮：NSIS 安装后 `HKCU\...\InstallDir` 指向 `%LOCALAPPDATA%\Image Viewer`，MSI 的 `AppSearch` 会读到它。

1. 静默装 NSIS，退出码应为 0：

```powershell
$p = Start-Process -FilePath "apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.0_x64-setup.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

2. 记录目录、HKCU ARP、`InstallDir`、快捷方式；确认 `C:\Program Files\Image Viewer` 不存在。

3. 管理员窗口装 MSI：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/i',"apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi",'/qn','/l*v',"$env:TEMP\iv-coexist-a.log") -Wait -PassThru; $p.ExitCode
```

4. 从日志取 `ALLUSERS` 与 `INSTALLDIR`：

```powershell
Select-String -Path "$env:TEMP\iv-coexist-a.log" -Pattern 'ALLUSERS|INSTALLDIR' | Select-Object -First 20
```

5. 记录：两个目录各有哪些文件（特别注意 NSIS 目录里是否多出 MSI 的 `Uninstall Image Viewer.lnk`）、ARP 是否两条（HKCU + HKLM）及其 `InstallLocation`、桌面与开始菜单快捷方式各有几份。

6. `open` 优先级（见 I3），然后关掉进程。

7. 卸载 NSIS，保留 MSI：

```powershell
$p = Start-Process -FilePath "$env:LOCALAPPDATA\Image Viewer\uninstall.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
```

8. 记录：目录是否被整个删除（若 MSI 也装在同一目录，它的文件会一并消失）、HKLM 条目是否还在、`open` 此时返回什么、`HKCU` 键是否残留。

9. 若第 8 步出现"MSI 仍登记但文件已删"，执行修复并记录结果——这决定是否需要改规格：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/fvomus','{EFA67D1C-2146-427B-9330-3FB625233BAB}','/qn','/l*v',"$env:TEMP\iv-coexist-repair.log") -Wait -PassThru; $p.ExitCode
```

**预期（待实测，不作为通过依据）：** `INSTALLDIR` 被 `AppSearch` 覆盖为 `%LOCALAPPDATA%\Image Viewer`，MSI 与 NSIS 写进同一目录；ARP 两条；卸载 NSIS 删掉共用的主程序，MSI 登记仍在但文件缺失。依据 `TESTING.md` §5.6 的 `AppSearch` 日志与决定性实验。

**本轮不做的事：** 不为了"让两份分开"而先删键。A 轮要测的就是这条继承路径。

**实测（2026-12-04）：** 见 `TESTING.md` §5.8。与预期一处差异——NSIS 卸载没有清空目录，只删掉自己的文件（含与 MSI 共用的主程序），留下 MSI 的 `Uninstall Image Viewer.lnk`；主程序缺失，`open` → `APP_NOT_FOUND`，`/fvomus` 可补回。

**修复后复测（已完成，2026-12-04）：** 上面的 A 轮记录描述的是**修复前**的包。2026-12-04 已按 SPEC §2.1 改用自定义 WiX 模板，MSI 不再读取 NSIS 写入的默认值。1.0.1 复测结果：先装 NSIS 再装 MSI 时 `INSTALLDIR = C:\Program Files\Image Viewer\`，两个目录各自独立；卸载 NSIS 退出码 0、MSI 主程序哈希 `D10CED4E…` 前后一致、`open` 改走 `PROGRAMFILES`。详见 `TESTING.md` §5.10。

### I2 顺序 B：MSI → NSIS（两份真并存）

1. 清场。A 轮结束时 MSI 1.0.0 仍登记并装在 `%LOCALAPPDATA%\Image Viewer`：管理员执行 `/x {EFA67D1C-2146-427B-9330-3FB625233BAB} /qn`，确认目录与 HKLM 条目消失；删 `HKCU\Software\Micro Tools Lab\Image Viewer`；按 I0 的四条 `Test-Path` 全部为 `False` 后再开始。
2. 管理员装 MSI（命令同 I1 第 3 步，日志 `iv-coexist-b.log`），记录三件套：`ALLUSERS=1`、`INSTALLDIR = C:\Program Files\Image Viewer\`、HKLM 一条。
3. 静默装 NSIS（命令同 I1 第 1 步），记录：`%LOCALAPPDATA%\Image Viewer` 出现、HKCU ARP 一条、`InstallDir` 指向该目录。
4. 记录同时存在时的完整状态：两个目录各两文件、ARP 两条且 `InstallLocation` 各不相同、用户桌面 + 公共桌面各一个快捷方式、开始菜单两处各一个。
5. `open` 优先级（见 I3）。
6. 卸载 NSIS（`uninstall.exe /S`）：记录 `C:\Program Files` 副本与 HKLM 条目是否完好、`open` 是否改走 `PROGRAMFILES` 分支、`HKCU` 键是否残留 `InstallDir`（按 A 轮结果，预期残留且指向已删除的用户目录）。
7. 重装 NSIS，再卸载 MSI（`/x`，ProductCode `{EFA67D1C-2146-427B-9330-3FB625233BAB}`）：记录 NSIS 副本是否完好、`open` 是否走回 `LOCALAPPDATA`、ARP 是否只剩 HKCU 一条。
8. 可选记录项：第 6 步留下的残键指向已删除目录。此时对已装在 `C:\Program Files` 的 MSI 执行一次维护安装，观察 `INSTALLDIR` 是否被残键改写（日志 `iv-coexist-b2.log`）：

```powershell
$p = Start-Process msiexec.exe -ArgumentList @('/i',"apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.0.0_x64_en-US.msi",'/qn','/l*v',"$env:TEMP\iv-coexist-b2.log") -Wait -PassThru; $p.ExitCode
```

判定：记录 `INSTALLDIR` 与实际文件位置；若被改写到用户目录，属同一继承机制的第二个入口，写入 `TESTING.md` §9 第 13 条，不判失败。

9. 收尾：卸 NSIS，删 `HKCU` 键，确认两个目录都不存在；缓存目录不删，记录文件数与大小。

**预期（待实测）：** 两份真正并存；`open` 先命中 `%LOCALAPPDATA%`；卸载一份不影响另一份，ARP 相应减少。

**实测（2026-12-04）：** 见 `TESTING.md` §5.9。两份真并存，ARP / 快捷方式两套，`open` 先命中用户目录、卸载 NSIS 后走 Program Files，双向交叉卸载无连带删除。第 8 步（残键下维护安装）：日志 `Adding INSTALLDIR` 为用户目录后被现有安装覆盖为 Program Files，未被改写。

**1.0.1 复测（2026-12-04）：** 先 MSI 后 NSIS 仍两份真并存；卸载 NSIS 后 MSI 主程序哈希不变、`open` 走 `PROGRAMFILES`；重装 NSIS 后卸载 MSI，NSIS 两文件完好、ARP 只剩 HKCU 一条。第 8 步可选"残键下维护安装"一次因 UAC 取消未执行，不影响核心判定（`TESTING.md` §5.10）。

### I3 `open` 优先级（每轮各测一次）

单实例会把第二次 `open` 转发给已有进程，**测优先级前必须先停进程、并清掉 `IMAGE_VIEWER_DESKTOP`**：

```powershell
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Stop-Process
Remove-Item Env:IMAGE_VIEWER_DESKTOP -ErrorAction SilentlyContinue
.\target\release\image-viewer.exe open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
Get-Process -Name image-viewer-desktop -ErrorAction SilentlyContinue | Select-Object Id,Path
```

判定：启动路径必须等于 `resolve_desktop_exe` 的顺序在"当前实际存在的副本"上的结果——`%LOCALAPPDATA%` 优先于 `%PROGRAMFILES%`。不一致即偏差，记录 JSON 与进程路径，不改代码。

### I4 判定口径

共存没有"正确布局"可判，按四条硬性条件记录：

1. 每次安装/卸载的退出码都在案；非 0 且不属于环境限制（非管理员 `/qn` 返回 1603）即判不通过。
2. 卸载一份后，另一份的登记与文件要么完好，要么其损坏被完整记录。**记录不等于通过**：若 README 或包描述暗示"两包互不影响"，而实测出现连带删除，结论写"文档与实现不一致，待改文档/规格"，不写"通过"。
3. `open` 的启动路径必须与 I3 的代码顺序一致。
4. 所有消失的文件都必须能对应到某次卸载或修复动作；出现无法解释的缺失即判不通过。
5. **修复版追加：** 先 NSIS 后 MSI 时，MSI 的 `INSTALLDIR` 必须为 `C:\Program Files\Image Viewer\`；否则说明 MSI 仍在继承 NSIS 目录，修复未生效。

已知机制造成的后果（MSI 继承 `InstallDir` 落到用户目录、两包同目录互相覆盖）在 1.0.0 上属**记录项**，已写入 `TESTING.md` §9 与 `HANDOFF.md` §9。修复方向当时有两条：NSIS 卸载清理 `HKCU\Software\Micro Tools Lab\Image Viewer`，或 MSI 不采用外部 `InstallDir`；已选择后者，用自定义 WiX 模板删除 NSIS 默认值搜索，并在 1.0.1 上复测通过（第 5 条）。

预计两轮共 40–60 分钟，不含管理员窗口切换。

---

## 10. 启动方式与文件关联（J）

### J1 三种启动方式

快捷方式、直接 exe、CLI `open` 各启动一次（每次先退出应用）。

判定：单实例行为一致：第二次启动不产生第二个进程，窗口置前；`open` 额外切换到目标图。

记录（1.0.1，2026-12-04）：桌面快捷方式、直接 exe、CLI 三种启动后的进程数均为 1。CLI 对实际图片 `%TEMP%\image-viewer-smoke\中文 名称 (1).png` 返回 `status=success`、退出码 0，应用实际选中并预览该文件。执行包原命令传的是目录，CLI 正确返回 `INVALID_ARGUMENT`，随后改用图片文件通过。

### J2 文件关联

```powershell
cmd /c assoc .jpg
cmd /c ftype | Select-String -Pattern 'Image Viewer'
Get-ChildItem 'HKCU:\Software\Classes' -ErrorAction SilentlyContinue | Where-Object { $_.PSChildName -like '*Image Viewer*' } | Select-Object PSChildName
```

判定：安装未注册 `Image Viewer` 的文件关联；`.jpg` 仍指向系统默认程序；双击图片不启动本应用。若被注册，属偏差，记录。

记录（1.0.1，2026-12-04）：`assoc .jpg` 返回 `.jpg=jpegfile`；`ftype` 无 `Image Viewer`；HKCU/HKLM 的 `Software\Classes` 均无 `Image Viewer` 项。资源管理器双击测试图片后由既有默认程序 `WPS图片` 打开，Image Viewer 进程数保持 1。

### J3 任务栏固定（可选）

固定后从固定项启动两次。

判定：仍为单实例；记录即可。

---

## 11. 权限与 ACL（K）

### K1 NSIS 目录

```powershell
icacls "$env:LOCALAPPDATA\Image Viewer"
New-Item "$env:LOCALAPPDATA\Image Viewer\acl-probe.txt" -Force
Test-Path "$env:LOCALAPPDATA\Image Viewer\acl-probe.txt"
```

判定：当前用户可写（per-user 安装的固有属性）。记录 owner 与继承；结论写入 `SECURITY.md` 是否需要说明"per-user 安装目录对当前用户可写"。

### K2 MSI 目录

同 §G7，预期不可写。

### K3 非管理员安装 MSI

普通 PowerShell 运行 G1。

判定：记录是否触发 UAC、提权方式、安装结果与退出码；标准用户提供管理员凭据后安装成功属正常，不以"预期被拒绝"代替实际。未提供凭据或取消时不应安装。

记录（2026-12-04，1.0.1）：`ivtest` 已确认启用且不是 Administrators 组成员；以该用户令牌执行 `whoami` 得到 `XHEIHEIHEI\ivtest`。误用 Release 规范化文件名的本地不存在路径时 `msiexec` 返回 1619，未出现 `consent.exe`，该结果按路径错误记录，不当作 UAC 取消。改用本地正确 MSI 后观察到 `consent.exe`，退出码 0、耗时 18.05 s，装到 `C:\Program Files\Image Viewer`，主程序 1.0.1；HKLM ARP 1 条、ProductCode `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`、`InstallLocation=C:\Program Files\Image Viewer`；公共桌面与公共开始菜单快捷方式存在；从 `ivtest` 执行 `open` 退出码 0，进程路径为 Program Files；该用户已有 NSIS 用户副本时 MSI 仍未被带偏。该轮启动方式未记录，真实登录与 `CreateProcessWithLogonW` + `LoadUserProfile` 两种路径未能确认；安全桌面 UAC 文案与“取消后未安装”分支未捕获/未执行。后续计划过第二轮（真实登录标准用户、MSI 复制到 `C:\Users\Public`、手机拍安全桌面、先跑取消分支），2026-12-04 在启动 `msiexec` 前决定停止：该轮未创建标准用户、未安装 MSI，机器仍为未安装状态。结论：批准分支、功能与目录隔离已实测通过；UAC 文案与取消分支不再补测，交互证据记为跳过（`TESTING.md` §5.13）。

### K4 目录被占用

应用运行中尝试安装/卸载，或在资源管理器里打开安装目录再卸载。

判定：记录安装器行为（提示关闭、自动关闭、失败）。

---

## 12. 签名与 SmartScreen（L）

**2026-12-04 决定：暂缓签名（证书成本）。** L1–L3 不执行；发布流程改为用 `scripts\release-hashes.ps1` 生成 `SHA256SUMS.txt` 作为完整性校验。L2 的 SmartScreen 提示仍可在未签名状态下观察（记录项，非通过条件）。

### L1 当前签名状态

§0 命令。

判定：两个安装包与安装后 exe 均为 `NotSigned`，无时间戳。记录，不判"失败"——签名的前置是证书。

### L2 SmartScreen 实测

每次全新安装时记录：是否弹出、界面文案、需要的点击路径、同哈希第二次是否仍弹、是否有"仍要运行"。

判定：如实记录。未签名包出现提示属预期；不把"能装"写成"签名没有问题"。

### L3 签名后的复测（有证书再做）

重打包 → 用证书签名（SHA-256 + 时间戳）→ 复测 L2 → 记录 signer subject、指纹、时间戳与哈希。签名结果必须在宿主机实测，不能只看配置。

### L4 Defender 扫描（记录项）

```powershell
Start-MpScan -ScanType CustomScan -ScanPath "D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle"
```

判定：记录是否报毒与耗时；不关闭实时保护。

---

## 13. 异常与边界（M）

| 项 | 步骤 | 判定 |
| --- | --- | --- |
| M1 磁盘空间不足 | 可跳过 | 记录跳过原因 |
| M2 路径含空格/中文 | 当前安装包路径已含空格，天然覆盖 | 安装成功；路径按原样保留 |
| M3 用户名含中文 | 需建临时标准用户 | 已测（§5.13）：中文用户名 `测试用户` 下 NSIS per-user 安装、快捷方式与 `open` 正常 |
| M4 断网安装 | 断开网络，在 Win11（自带 WebView2）上全新安装 | 记录是否成功、安装器是否尝试联网 |
| M5 安装中途取消 | 向导第二步取消；再重装 | 记录残留（目录、ARP）与重装是否正常 |

实测（2026-12-04，1.0.1，详见 `TESTING.md` §5.14）：

- **M1：跳过。** 人为占满系统盘风险高于收益；安装器不预检空间，包体约 3.8 MB。
- **M2：通过。** 包路径 `C:\Users\Public\安装 测试` 同时含中文和空格；NSIS/MSI 安装与卸载退出码均为 0，版本 1.0.1，安装目标仍分别为用户目录和 Program Files。
- **M4：通过。** WLAN/WSL 禁用、Tailscale 停止后外网探测超时；NSIS 安装退出码 0、耗时 1.02 s，应用进程在 0.29 s 内出现；窗口可交互时间未测量，随后网络与 Tailscale 恢复。
- **M5：通过。** 第二页 `Choose Install Location` 上点击 `Cancel` 后，目录、ARP、应用键和进程均无残留；随后重装退出码 0。

---

## 14. 汇总与收尾（N）

### N1 汇总表

| 编号 | 项目 | 结论（通过/部分通过/不通过/未执行/跳过） | 备注 |
| --- | --- | --- | --- |
| B | 全新 NSIS 安装 | 通过 | `TESTING.md` §5.3 |
| C | 静默安装/卸载 | 通过 | `TESTING.md` §5.5 |
| C3 | `/D` 自定义目录 | 跳过 | 非产品契约，安装器默认 per-user；理由见 §C3 |
| D | 同版本覆盖 | 通过 | `TESTING.md` §5.4 |
| E | 升级（1.0.1） | 通过 | 1.0.1 覆盖 1.0.0：ARP 一条、版本 1.0.1、无并存；随后卸载 1.0.1 清理干净（`TESTING.md` §5.6 升级段） |
| F | 卸载 | 通过 | NSIS 交互/静默 §5.2、§5.5；MSI §5.6 |
| F5 | 卸载时应用在运行 | 部分通过 | 两轮复跑；无单独运行中警告，确认页/进度页文案与按钮已读取，第一轮进程 1→0、卸载器退出码 0，卸载后无半删目录（§5.12）；精确点击时刻与有效截图未采集 |
| G | MSI 安装/卸载/修复 | 通过 | 安装、卸载、修复均实测（§5.6）；修复含缺失文件补回实验 |
| I | NSIS 与 MSI 共存 | 通过（1.0.1，2026-12-04） | 修复前 1.0.0：A 轮 MSI 继承 `InstallDir`、卸载 NSIS 连带删主程序（§5.8）；B 轮真并存（§5.9）。1.0.1 复测：A 轮 `INSTALLDIR=C:\Program Files\Image Viewer\`、卸载 NSIS 主程序哈希不变、`open` 走 Program Files；B 轮交叉卸载无连带删除；清场干净（§5.10）。B 轮可选维护安装因 UAC 取消未执行。卸载 NSIS 后、卸载 MSI 前的 HKLM ARP 已于 2026-12-04 用管理员账户单机补采样：登记仍在、`InstallLocation` 指向 Program Files（§5.13） |
| J | 启动方式与关联 | 通过 | `TESTING.md` §5.14：快捷方式/直接 exe/CLI 进程数 1/1/1，`open` 切图成功；`.jpg=jpegfile`，无 Image Viewer Classes，双击由 WPS 图片打开 |
| K | 权限与 ACL | 部分通过 | MSI 安装目录标准用户只读已测（§5.6）；K3 见下一行；其余未测 |
| K3 | 非管理员安装 MSI | 跳过 | 批准分支已实测：标准用户 `ivtest` 启动 MSI 装到 Program Files、HKLM ARP 1 条、未被 NSIS 用户副本带偏（§5.13）；UAC 文案与取消分支按 2026-12-04 决定不再补测 |
| L | 签名与 SmartScreen | 部分通过 | 1.0.1 包为 `NotSigned`；首次双击有 SmartScreen，选择继续后可安装，同哈希第二次不再提示（§B2）。证书成本导致签名暂缓，发布改用 SHA-256 清单 |
| M | 异常与边界 | 通过（M1 跳过） | M2/M4/M5 于 §5.14 实测通过；M3 于 §5.13 通过；M1 因人为占满系统盘风险跳过 |
| M1 | 磁盘空间不足 | 跳过 | 风险高于收益；安装器不预检空间，包体约 3.8 MB（§5.14） |
| M2 | 包路径含中文/空格 | 通过 | NSIS/MSI 安装与卸载退出码均 0，版本 1.0.1，安装目标正确（§5.14） |
| M3 | 用户名含中文 | 通过 | `测试用户` 下 NSIS per-user 安装、快捷方式与 `open` 正常（§5.13） |
| M4 | 断网安装 | 通过 | 完全离线状态安装退出码 0，应用进程在 0.29 s 内出现（窗口可交互时间未测量）；网络与 Tailscale 已恢复（§5.14） |
| M5 | 安装中途取消 | 通过 | Cancel 后无目录/ARP/键/进程残留，重装退出码 0（§5.14） |

### N2 回写文档

- `TESTING.md` §5.1 / §5.11–§5.14：未测列表、SmartScreen / UAC / 向导、运行中卸载、M/J 结论已按实际回写（其余详见 §5.2–§5.10）。
- `TESTING.md` §9 第 1 条与 §10 汇总表：同步。
- `HANDOFF.md` §8.2、§9.11：同步；不通过项进入已知缺口，写明现象与复现步骤。
- 若发现契约级偏差（ARP 字段、版本字段、`APP_NOT_FOUND` 行为、缓存残留策略），先改 `docs/SPEC_V1.1.md`，再改代码/文档。

### N3 清理

- 卸载测试安装；删除 `%TEMP%` 下的日志与夹具（或归档到指定目录并在汇总表写路径）。
- 确认四处版本为 1.0.1，`node scripts\check-versions.mjs` 通过。
- `git status` 只应剩文档与清单改动；不把测试产生的二进制或日志提交。

### N4 完成标准

本清单"完成"指：每个编号都有明确结论（通过 / 部分通过 / 不通过 / 未执行并写明原因）；用"部分通过"时必须分别列出已证与未证的部分。`TESTING.md` 与 `HANDOFF.md` 已回写，版本号已还原。只要还有一格是空的，就不能说安装生命周期已验证。
