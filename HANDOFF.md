# 交接文件 — Image Viewer（1.1.0 已构建并冒烟；待提交与发布）

**日期：** 2026-12-05
**项目路径：** `D:\Projects\MicroToolsLab\image-viewer`
**产品线：** Micro Tools Lab（刃研社旗下）
**版本：** 1.1.0（代码、两个 `Cargo.lock` 与安装包已构建并冒烟；尚未提交、打标签或发布。1.0.1 为上一个已发布版本）
**唯一实现依据：** `docs/SPEC_V1.1.md`
**当前文档：** `README.md`、`ARCHITECTURE.md`、`CLI_REFERENCE.md`、`SECURITY.md`、`TESTING.md`、`REPORT_V1.0.md`、`RELEASE_NOTES_v1.1.0.md`

> `HANDOFF_GIT_CI.md` 是历史任务书，已过期，不要当现状读。

## 当前交接点（先读这五条）

1. **1.1.0 已构建并通过安装冒烟，尚未提交或发布。** 四处声明、两个 `Cargo.lock`、`package-lock.json`、`App.tsx` 版本占位、`tool.json`（1.1.0 / released）与 Skill 示例均为 1.1.0；`check-versions` 通过。NSIS、MSI、桌面主程序、CLI 与 Skill ZIP 已生成，`SHA256SUMS.txt` 5 条；大小、哈希和 MSI ProductCode 见 `TESTING.md` §2.1。Release 尚未创建。
2. **共存修复已构建，并在 1.0.1 上通过 A/B 复测。** 先 NSIS 后 MSI 时 `INSTALLDIR=C:\Program Files\Image Viewer\`、卸载 NSIS 后 MSI 主程序哈希不变、`open` 走 `PROGRAMFILES`；先 MSI 后 NSIS 时两份真并存、交叉卸载无连带删除（`TESTING.md` §5.10）。
3. **1.1.0 全套测试与构建通过**：`cargo test` 93/93、Vitest 54/54、`src-tauri` lib 12/12、TypeScript/Vite build、`cargo build --release`、`npm run tauri build`、`verify-skill.ps1` 78/78 全部通过；CLI 自报 `image-viewer 1.1.0`。1.1.0 的 5 条哈希与产物一致。
4. **1.1.0 安装冒烟完成后已清场**：NSIS `/S` 安装退出码 0，安装版主程序 ProductVersion 与 HKCU ARP 均为 1.1.0；旋转显示 `↻ 90°`，剪贴板图片粘贴为 `640×480`。卸载 `/S` 退出码 0，`%LOCALAPPDATA%\Image Viewer`、`%LOCALAPPDATA%\Programs\Image Viewer` 与 `C:\Program Files\Image Viewer` 均不存在，ARP 0 条，应用进程 0。NSIS 留下的默认路径键已手工删除，`HKCU\Software\Micro Tools Lab\Image Viewer` 与父键均不存在；剪贴板测试缓存已删除。跨版本 1.0.1 → 1.1.0 升级未重跑。
5. **1.0.1 已公开发布，`v1.0.1` 标签指向 `afa7ae9`。** Release 含 5 个资产，已从匿名下载地址重新下载并核对大小与 SHA-256；发布提交的分支/标签运行 #16、#17 与纯文档提交 `948c1d3` 的 run #18 三个 job 全绿。预览旋转代码提交 `53674e1` 的 run #26 三个 job 全绿。实际 HEAD 以 `git log -1` 为准；CI 口径见 `TESTING.md` §9.1。
6. **旋转与剪贴板功能均已完成验收，合并随 1.1.0 发布。** M1 旋转提交 `53674e1`，CI run #26 三个 job 全绿并登记在 `6fa9dab`。剪贴板已提交 `a05fb02`，CI run #28 三个 job 全绿：Rust `cargo test --lib` 12/12、Vitest 54/54、TypeScript/Vite build 均通过；SPEC §3.5 手工 8 条已执行，Snipping Tool 与浏览器“复制图片”、透明 alpha、空剪贴板、超限拒绝、Esc/滚动恢复、剪贴板不变、隔离缓存清理与输入框文本粘贴已记录在 `TESTING.md` §5.16。记录提交 `edb7323` 后 HEAD=origin/main。版本决策：**不拆 1.1.0 / 1.2.0，一次发布、一次安装冒烟**；冒烟已完成（2026-12-05）。

**发布状态（2026-12-04）：** GitHub 仓库已转为公开；[`v1.0.1` Release](https://github.com/firehuzi/image-viewer/releases/tag/v1.0.1) 已发布，包含 NSIS、MSI、独立 CLI、Skill ZIP 与 `SHA256SUMS.txt` 五个资产。Release 准备提交 `4831fd1` 的 CI run #14 三个 job 全绿；最终标签目标 `afa7ae9` 的分支/标签运行 #16、#17 也全绿。

---

## 0. 一句话

Windows 桌面图片浏览器 + 独立 CLI + Agent Skill，Tauri 2 + Rust，桌面与 CLI 共用一个核心。承诺：不修改、不移动、不上传原图；桌面与 CLI 对同一文件返回完全一致的格式与尺寸。

V1.0 已可用并完成交付；`open` 冷启动与单实例转发已回归；git / GitHub / CI 已完成；Agent Skill 已有契约自检（78/78）与一次真实 Codex 调用。

2026-12-04 的**安装生命周期验收**（清单：`docs/ACCEPTANCE_INSTALL.md`）已完成核心部分：NSIS 的卸载、全新安装、同版本维护安装、静默安装/卸载、SmartScreen / UAC / 向导观察（`TESTING.md` §5.2–§5.5、§5.11）；MSI 安装、卸载、修复与升级（§5.6）；修复前 1.0.0 的共存 A、B 两轮（§5.8–§5.9）。共存问题按 SPEC §2.1 改自定义 WiX 模板切断 NSIS 目录继承后，**1.0.1 已重建并复跑 A/B 通过**（§5.10）：先 NSIS 后 MSI 时 MSI 稳定装到 `C:\Program Files\Image Viewer\`，卸载 NSIS 不改 MSI 主程序哈希，`open` 改走 `PROGRAMFILES`；先 MSI 后 NSIS 时交叉卸载无连带删除。全套测试在 1.0.1 上重跑（93/93、44/44、3/3、78/78），产物哈希见 `SHA256SUMS.txt`。SmartScreen / UAC / 向导补测时首次双击有 SmartScreen、无 UAC、默认 per-user 路径与完成页启动正常，同哈希第二次无 SmartScreen（§5.11）。运行中卸载两轮复跑（§5.12）：没有单独的“应用正在运行”警告，确认页/进度页文案与按钮已读取，第一轮应用进程在卸载事务中从 1 变为 0、卸载器退出码 0；最终目录、ARP、快捷方式与应用进程清理，`open` → `APP_NOT_FOUND`/2；精确点击时刻和有效截图未采集。多用户验证中标准用户与中文用户名 NSIS、标准用户 MSI 批准分支均通过（§5.13）；K3 的 UAC 文案与取消分支已决定不再补测（交互证据记为跳过）。M2/M4/M5 与 J1/J2 已实测通过，M1 因风险跳过（§5.14）：中文+空格包路径、完全离线安装与进程启动、向导取消无残留、三种启动单实例，以及不注册文件关联均已验证。`/D` 已决定跳过（清单 §C3）。代码签名暂缓（成本，见 §8.1），发布以 `SHA256SUMS.txt` 提供完整性校验。

---

## 1. 当前状态

- **交接基线：** `v1.0.1` 标签指向 `afa7ae9 Align v1.0.1 release assets and skill version`，仓库已转为公开（`https://github.com/firehuzi/image-viewer`）；其后 `948c1d3`（路径记录约定）、`a7c8ec9`（多用户验证与发布 CI 记录）、`8900bb3`（对齐 CI 登记汇总）、`4572041`（披露界面语言支持）、`bf2994d`（F5/K3 记录）、`70087c9`（K3 跳过与 ARP 时点）、`53674e1`（SPEC_V1.2 和预览旋转实现）、`6fa9dab`（记录 run #26）、`a05fb02`（从剪贴板打开实现）与 `edb7323`（记录 run #28）为后续提交，具体 HEAD 以 `git log -1` 为准；1.1.0 发布准备的版本、锁文件、产物与文档改动尚未提交。
- **提交链：** `c2e6d36`（首次，141 文件）→ `8549614` → `d530a0a` → `be573e0` → `5c159f5`（冻结 CI 逐条登记）→ `27dcc2d`（Skill 契约自检）→ `5bae8c6`（真实调用记录）→ `4178eb1`（1.0.1 构建、WiX 模板、`SHA256SUMS.txt` 与文档）→ `efdbd0b`（记录 run #8）→ `5fadc2a`（记录 efdbd0b）→ `dfc69e4`（安装验收文档、运行中卸载记录与 `.gitattributes`）→ `c24b2f8`（记录 run #11）→ `b5345dc`（刷新交接基线）→ `4831fd1`（Release 准备）→ `afa7ae9`（对齐 Release 资产名与 Skill 版本，打 `v1.0.1`）→ `948c1d3`（路径记录约定）→ `a7c8ec9`（多用户验证与发布 CI 记录）→ `8900bb3`（对齐 CI 登记汇总）→ `4572041`（披露界面语言支持）→ `bf2994d`（F5/K3 记录）→ `70087c9`（K3 跳过与 ARP 时点）→ `53674e1`（SPEC_V1.2 和预览旋转实现）→ `6fa9dab`（记录 run #26）→ `a05fb02`（从剪贴板打开实现）→ `edb7323`（记录 run #28）。
- **`4178eb1` 的内容：**
  - 文档：`HANDOFF.md`、`TESTING.md`、`README.md`、`REPORT_V1.0.md`、`SECURITY.md`、`ARCHITECTURE.md`、`CLI_REFERENCE.md`、`docs/ACCEPTANCE_INSTALL.md`、`docs/SPEC_V1.1.md`（§2.1）。
  - 新增：`scripts/release-hashes.ps1`、`apps/desktop/src-tauri/wix/main.wxs`、`SHA256SUMS.txt`。
  - 代码/配置：四处版本 1.0.1、两个 `Cargo.lock`、`tauri.conf.json` 的 `wix.template`、`crates/cli/tests/cli.rs`、`apps/desktop/src/App.tsx`、`scripts/verify-skill.ps1`、`tool.json`（1.0.1 / released）。
- **CI 规则：** 纯文档提交触发的新运行不逐条登记（例如 run #5、#7、#9–#10、#12–#15、#18、#21）；含代码、脚本或影响 checkout / CI 的仓库配置（如 `.gitattributes`、workflow、构建配置）的提交按实际结果登记；`vX.Y.Z` 发布标签指向的提交即使只改文档也登记其分支与标签运行。最后登记的是 run #28（`a05fb02`，从剪贴板打开实现）。登记表见 `TESTING.md` §9.1。

| 运行 | 提交 | 结果 |
| --- | --- | --- |
| [run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041) | `c2e6d36` | rust / frontend / versions 全绿 |
| [run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991) | `8549614` | 全绿 |
| [run #3](https://github.com/firehuzi/image-viewer/actions/runs/47280887301) | `d530a0a` | 全绿 |
| [run #4](https://github.com/firehuzi/image-viewer/actions/runs/47282035215) | `be573e0` | 全绿 |
| [run #6](https://github.com/firehuzi/image-viewer/actions/runs/47285717727) | `27dcc2d` | 全绿 |
| [run #8](https://github.com/firehuzi/image-viewer/actions/runs/47310637717) | `4178eb1` | 全绿 |
| [run #26](https://github.com/firehuzi/image-viewer/actions/runs/47363123116) | `53674e1` | 全绿 |
| [run #28](https://github.com/firehuzi/image-viewer/actions/runs/47374660670) | `a05fb02` | 全绿 |

---

## 2. 进度

| 阶段 | 状态 | 说明 |
| --- | --- | --- |
| 0 仓库审计 | 完成 | — |
| 1 Shared Core | 完成 | 4 个核心 crate；Rust 93 测试（含 CLI） |
| 2 CLI | 完成 | 六命令；信封/退出码/缓存/`open` |
| 3 Desktop | 完成 | 54 Vitest（含旋转 19）；剪贴板 Rust 单元测试 12/12；手工冒烟 9/9；`npm run build` 通过 |
| 4 Agent Skill | 完成 | 7 文件 816 行；契约自检 78/78；Codex 真实调用（`TESTING.md` §9.2） |
| 5 集成证明 | 完成 | parity 3/3；`cargo tree` 无 tauri |
| 6 QA / 性能 | 完成 | 性能实测、只读抽样、权限手检 |
| 7 交付 | 完成（签名除外） | 打包、NSIS 安装、`open` 回归、文档/报告、git、GitHub、CI、Skill 验证；剩余见 §8 |
| 8 1.0.1 共存修复 | 完成（复测通过） | 自定义 WiX 模板已构建；1.0.1 A/B 复测：先 NSIS 后 MSI 的 `INSTALLDIR` 为 `C:\Program Files\Image Viewer\`，卸载 NSIS 不动 MSI 主程序（`TESTING.md` §5.10） |
| 9 SPEC_V1.2 功能线 | 完成（1.1.0 待发布） | M1 预览旋转已提交并验收（§5.15）；M2 从剪贴板打开已提交 `a05fb02`，Rust 12/12、Vitest 54/54、build、手工 8 项与 CI run #28 全部通过（§5.16）；两功能合并为 1.1.0，安装包、哈希与冒烟已完成（`TESTING.md` §2.2） |

### 安装生命周期验收（2026-12-04，F5 部分通过；K3 交互证据、M1、`/D` 跳过）

清单与步骤：`docs/ACCEPTANCE_INSTALL.md`；实测记录：`TESTING.md` §5.2–§5.14。

| 项 | 状态 | 结果摘要 |
| --- | --- | --- |
| NSIS 交互卸载 | 完成 | 目录/ARP/快捷方式清理；缓存保留 6,044 文件 / 26.4 MB；`open` → `APP_NOT_FOUND`、退出码 2（§5.2） |
| NSIS 全新安装 | 完成 | per-user；ARP 一条；开始菜单 + 桌面快捷方式；`open` 冷启动与单实例通过（§5.3） |
| 同版本维护安装 | 完成 | 运行中提示 "Image Viewer is running!"；取消即中止；关闭应用后完成（§5.4） |
| 静默安装 / 卸载 | 完成 | `/S` 退出码 0；卸载后目录与 ARP 清理；运行中静默安装会直接结束应用（§5.5） |
| MSI 安装 | 完成 | 干净键后 per-machine 至 `C:\Program Files\Image Viewer`；`ALLUSERS=1`；`open` 走 `PROGRAMFILES` 分支；标准用户只读 ACL（§5.6） |
| MSI 卸载 | 完成 | 退出码 0；目录、HKLM/HKCU ARP、HKCU 父子键、快捷方式清理；缓存保留 6,065 文件 / 27.5 MB；`open` → `APP_NOT_FOUND`、退出码 2（§5.6） |
| MSI 修复 | 完成 | 重装后 `/fvomus` 退出码 0；目录/ARP 不变；主程序未重写（`o` 模式同版本不重装）；改名后重跑可补回主程序；`open` 正常（§5.6） |
| MSI 升级 | 完成 | 1.0.1 覆盖安装：退出码 0；ARP 一条、版本 1.0.1；新 ProductCode `{28BFC220-80A5-43E2-8513-869C7817D6B4}`，旧条目消失；无两份并存；`open` 正常；卸载 1.0.1 后清理干净（§5.6） |
| NSIS 与 MSI 共存 | 1.0.1 A/B 复测通过 | 修复前 1.0.0 两轮：A 轮 MSI 被继承进用户目录、卸载 NSIS 删主程序（§5.8）；B 轮真并存（§5.9）。修复版 1.0.1：先 NSIS 后 MSI 时 `INSTALLDIR=C:\Program Files\Image Viewer\`，卸载 NSIS 后主程序哈希不变、`open` 走 `PROGRAMFILES`；先 MSI 后 NSIS 交叉卸载无连带删除；清场干净（§5.10）。B 轮可选"残键下维护安装"因 UAC 取消未执行 |
| 应用运行中卸载 | 部分通过 | 两轮复跑，无单独运行中警告；确认页/进度页文案与按钮已读取；第一轮应用进程 1→0（采样间隔 0.217 s）、卸载器退出码 0；最终目录/ARP/快捷方式清理、进程 0、无半删目录，`open` → `APP_NOT_FOUND`、退出码 2（§5.12）。精确点击时刻与有效截图未采集 |
| SmartScreen / UAC / 向导页观察 | 完成 | 首次有 SmartScreen、无 UAC；默认 per-user 路径、可改目录、完成页可启动；同哈希第二次无 SmartScreen（§5.11） |
| 多用户验证 | 通过（NSIS 与 M3）；K3 交互证据跳过 | `ivtest` 与 `测试用户` 下 NSIS per-user 安装、快捷方式、`open` 正常；标准用户启动 MSI 装到 Program Files、未被用户副本带偏（K3 批准分支）；UAC 文案与取消分支按 2026-12-04 决定不再补测（§5.13）；卸 NSIS 后 MSI 的 HKLM 登记已补采样 |
| 异常边界与启动/关联 | M2/M3/M4/M5、J1/J2 通过；M1 跳过 | 中文+空格包路径、完全离线安装与进程启动、向导取消、三种启动单实例均通过；安装器未注册文件关联，双击图片由 WPS 图片打开（§5.13–§5.14） |
| `/D` 自定义目录 | 跳过 | 非产品契约；安装器默认 per-user 至 `%LOCALAPPDATA%\Image Viewer`，不承诺自定义目录；理由见清单 §C3 |

**关键发现：** NSIS 安装时会把 `$INSTDIR` 写进 `HKCU\Software\Micro Tools Lab\Image Viewer` 的**默认值**（卸载时只有勾选"删除应用数据"才清）；MSI 的 WiX 模板按序搜索 NSIS 默认值与 MSI 的 `InstallDir`，最后命中者生效。先 NSIS 后 MSI 会导致"机器级登记 + 用户目录文件"，卸载 NSIS 还会删掉共用的主程序。详见 §9 第 15 条与 `TESTING.md` §5.6、§5.8。已按 SPEC §2.1 用自定义模板切断这条继承，1.0.1 A/B 复测确认修复生效（`TESTING.md` §5.10）。

**下一步（接手即做）：** 提交 1.1.0 版本、锁文件、安装包哈希与文档改动；推送后登记含代码/版本变更的 CI 运行，再打 `v1.1.0` 标签并创建 Release，上传 NSIS、MSI、CLI、Skill ZIP 与 `SHA256SUMS.txt`。**Release 创建前不要宣称 1.1.0 已发布，也不要更新已有 v1.0.1 Release。** 安装验收的安装、卸载、共存、多用户、异常边界与启动/关联项已收口；本轮只做 1.1.0 全新安装冒烟，没有重跑 1.0.1 → 1.1.0 跨版本升级。F5 核心行为、SmartScreen / UAC / 向导页观察与多用户主路径均已完成（§5.11–§5.14）；`/D`、K3 交互证据与 M1 已决定跳过，不要重开。发布校验脚本本轮已生成 5 条哈希。

### 最近改动（按时间）

1. `resolve_desktop_exe` 按实际安装结果修正：每个候选目录依次找 `image-viewer-desktop.exe` 与 `Image Viewer.exe`；顺序 CLI 同级 → `%LOCALAPPDATA%\Image Viewer` → `%LOCALAPPDATA%\Programs\Image Viewer` → `%PROGRAMFILES%` / `%PROGRAMFILES(X86)%`。原因：NSIS 实际安装为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`。
2. `info` / `open` 路径绝对化：`run_info` / `run_open` 先 `std::path::absolute`，错误项 `path` 也绝对；新增 3 个 CLI 用例。宿主机 `cargo test` 93/93。
3. 交付卫生：`LICENSE`（MIT）、`tool.json`（当时 1.0.0 / released，后随 1.0.1 升版，`repo` 已填）、`scripts/check-versions.mjs`、`.github/workflows/ci.yml`。
4. Skill 验证：新增 `scripts/verify-skill.ps1`（六命令契约自检）；2026-12-04 宿主机 `ALL PASS (78/78)`；同日 Codex 真实调用通过。
5. 安装生命周期验收：NSIS 卸载 / 重装 / 维护 / 静默、MSI 安装 / 卸载 / 修复 / 升级（1.0.1 覆盖）、共存 A/B 两轮全部实测，记录在 `TESTING.md` §5.2–§5.9；发现 NSIS 卸载残留注册表键会污染 MSI 的 `INSTALLDIR`（§9 第 15 条），共存 A 轮确认两包共用目录、卸载 NSIS 会删掉 MSI 主程序，B 轮确认干净环境下真并存且该继承只影响全新安装。
6. 签名决策与发布校验：2026-12-04 决定暂缓签名（成本，§8.1）；新增 `scripts/release-hashes.ps1` 生成 `SHA256SUMS.txt`。首次运行失败：PS 5.1 的 `Join-Path` 对盘符开头的 `-Output` 只做字符串拼接，`Set-Content` 把它当备用数据流，文件未写出；改为先判 `IsPathRooted` 后复跑通过，退出码 0、3 条哈希（`TESTING.md` §5.7）。
7. 共存 A、B 两轮：2026-12-04 实测。A 轮（先 NSIS 后 MSI）：MSI 继承 NSIS 的 `InstallDir` 装进同一用户目录；卸载 NSIS 会删除共用的主程序，HKLM 登记与 `InstallLocation` 残留，`open` → `APP_NOT_FOUND`；`/fvomus` 可在该目录补回（`TESTING.md` §5.8）。B 轮（先 MSI 后 NSIS）：两份真并存，ARP / 快捷方式两套，`open` 先命中用户目录、卸载 NSIS 后走 Program Files，双向交叉卸载无连带删除；残键只影响全新安装（§5.9）。清单 §9 已拆成 A/B 两轮。
8. 共存修复（2026-12-04，仅改配置）：核对 Tauri CLI 2.13.0 的 NSIS/WiX 模板，确认 NSIS 写默认值、WiX 按序继承。新增 `apps/desktop/src-tauri/wix/main.wxs`（复制 2.13.0 模板，删除 NSIS 默认值那一条 `RegistrySearch`，保留 MSI 自身 `InstallDir` 搜索），`tauri.conf.json` 增加 `bundle.windows.wix.template`；SPEC 新增 §2.1 契约。随后在 1.0.1 上构建并复跑 A/B（见第 10 条）。
9. 版本升 1.0.1：根 `Cargo.toml`、`apps/desktop/package.json`、`src-tauri/tauri.conf.json`、`src-tauri/Cargo.toml` 四处同时改为 1.0.1，沙箱内 `node scripts/check-versions.mjs` 输出 `OK: 4 declarations agree on 1.0.1.`；同时改了 `package-lock.json` 两处 version、`App.tsx` 的版本占位、`release-hashes.ps1` 注释示例。为了让升版不再挂测试与自检：`crates/cli/tests/cli.rs` 的版本断言改为 `env!("CARGO_PKG_VERSION")`，`scripts/verify-skill.ps1` 的期望版本改从 `tauri.conf.json` 读取（不再依赖 `tool.json`）。`tool.json` 先留 1.0.0 / released，复测通过后已改为 1.0.1 / released；两个 `Cargo.lock` 随构建回写为 1.0.1。
10. **1.0.1 构建与 A/B 复测（2026-12-04，宿主机）：** `npm run tauri build` 首次成功，NSIS 2,552,728 B / MSI 3,776,512 B；CLI `cargo build --release` 2,354,688 B。`cargo test` 93/93、`npm run test` 44/44、parity 3/3、`verify-skill.ps1` 78/78、`check-versions` 四处一致；`release-hashes.ps1` 生成四条哈希的 `SHA256SUMS.txt`。A 轮：先 NSIS 后 MSI，`INSTALLDIR=C:\Program Files\Image Viewer\`、新 ProductCode `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`、ARP 2 条，卸载 NSIS 退出码 0、`%LOCALAPPDATA%\Image Viewer` 消失、主程序哈希 `D10CED4E…` 前后一致、`open` 改走 Program Files。B 轮：先 MSI 后 NSIS 真并存，交叉卸载无连带删除。清场后目录/ARP/键/进程全空，缓存 6,065 文件 / 28,795,606 B，`open` → `APP_NOT_FOUND` 退出码 2。B 轮可选维护安装在 UAC 取消后未执行。详见 `TESTING.md` §5.10。
11. **预览视图旋转已实现并完成验收（2026-12-04，未发布）：** `zoom.ts` 新增角度归一化、按增量旋转、换轴尺寸、按旋转包围盒 fit、保持缩放且清空平移的变换与角度标记；`Preview.tsx` 增加按钮、`Ctrl+[` / `Ctrl+]` / `R`、切图归零和视图旋转，信息面板保持文件事实。宿主机 Vitest 54/54、`tsc --noEmit` 与 Vite build 通过；Windows 手工验证 90° 适应/原始尺寸、四次归零、切图复位、原图 SHA-256 与 mtime 不变、网格快捷键无副作用（`TESTING.md` §5.15）。提交 `53674e1`，CI run #26 全绿并登记在 `6fa9dab`。版本号与 README 的 V1.0 范围声明按计划暂不改。
12. **从剪贴板打开已完成验收并提交（2026-12-05，未发布）：** 新增 `src-tauri/src/clipboard.rs`（Win32 `CF_PNG` → `CF_DIBV5` → `CF_DIB`，头部限流、PNG 重编码、SHA-256 去重、20 个 / 512 MiB 保留、清空）；`lib.rs` 增加 `open_clipboard_image` 并让 `clear_cache` 一并清剪贴板缓存；前端工具栏按钮、`Ctrl+V`（可编辑控件不拦截）、单项相册预览与错误提示。全屏预览覆盖右侧信息面板，因此标题行显示名称/尺寸、副标题显示路径/字节数，SPEC 已按该结构定稿；文件名时间戳明确为 UTC。宿主机 `cargo fmt --check`、`cargo test --lib` 12/12、Vitest 54/54、TypeScript/Vite build 均通过；手工验收覆盖 Snipping Tool 与浏览器复制、透明 alpha、空剪贴板、超限拒绝、Esc/筛选/选中/滚动恢复、剪贴板不变、隔离缓存清理与输入框文本粘贴。提交 `a05fb02`，CI run #28 全绿。详见 `TESTING.md` §5.16。

---

## 3. 环境（实测）

- `rustc 1.100.1` / `cargo 1.100.1`，host `x86_64-pc-windows-msvc`；VS 2022 Build Tools 位于 `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools`。
- `node v24.15.0` / `npm 11.12.1`；WebView2 随 Win11；Ryzen 9 8945HX / 32 逻辑处理器。
- cargo 镜像使用 `rsproxy-sparse`；首次拉 Tauri 依赖偶发超时，重试可恢复。
- 已解析版本：`tauri 2.13.0`、`tauri-plugin-dialog 2.9.0`、`tauri-plugin-single-instance 2.5.5`、`tauri-build 2.8.0`、`image 0.25.10`；前端 Vite 5.4.21 / TS 5.9.3 / Vitest 2.1.9 / React 18.3.1 / `@tauri-apps/api` 2.13.0；`@tauri-apps/cli` 2.13.0（`wix/main.wxs` 按此版本的模板复制，升级 CLI 时需重新 diff）。2026-12-05 剪贴板实现新增并验证：`src-tauri` 直接依赖 `image 0.25`（`png` + `bmp` 特性，与 `thumbnail-engine` 同版统一）与仅 Windows 的 `windows-sys 0.61.2`（已写入 `Cargo.lock`）。
- **已安装的 Skill 与 CLI（用于真实 Agent 调用）：**
  - Skill：`C:\Users\xheih\.codex\skills\image-viewer`
  - CLI：`C:\Users\xheih\.cargo\bin\image-viewer.exe`（在 PATH 上，命令名 `image-viewer`）

**Claude 侧能力：** Linux shell 可用，有 `node`（可跑 `scripts/check-versions.mjs` 与 `node node_modules/typescript/bin/tsc --noEmit`）；**没有 cargo / PowerShell**；`apps\desktop\node_modules` 是 win32 原生包，`vite` / `vitest` / `tauri` 跑不了；安装包不能运行。`cargo`、`npm run build/test`、`tauri build`、安装包、PowerShell 脚本必须由用户在宿主机执行。不要声称跑过没跑过的命令。

---

## 4. 代码结构与测试命令

```text
image-viewer/
├── Cargo.toml                  workspace 1.1.0; exclude = ["apps/desktop/src-tauri"]
├── crates/
│   ├── image-core/             26 tests（time 4 + header 18 + info 4）
│   ├── image-scanner/          13 tests（含 Windows junction）
│   ├── thumbnail-engine/       12 tests
│   ├── sheet-engine/            6 tests
│   └── cli/                    36 black-box tests
├── apps/desktop/               Tauri 2 + React/TS + Vite；src/lib 5 个 *.test.ts（54 用例）
│   └── src-tauri/              独立 workspace；lib.rs 末 parity_tests（3 个）+ clipboard.rs（9 个，宿主机 12/12）
│       └── wix/main.wxs        自定义 WiX 模板：不继承 NSIS 目录（SPEC §2.1）
├── scripts/
│   ├── make-smoke-fixtures.ps1 冒烟夹具
│   ├── bench-phase6.ps1        性能实测
│   ├── check-versions.mjs      四处版本一致性校验
│   ├── release-hashes.ps1      生成 SHA256SUMS.txt（发布校验，替代签名）
│   └── verify-skill.ps1        Skill 契约自检（78 项）
├── .github/workflows/ci.yml    CI：cargo test / 依赖树 / 前端 / 版本
├── LICENSE                     MIT
├── skills/image-viewer/        SKILL.md + references×3 + examples×3（7 文件 816 行）
├── docs/SPEC_V1.1.md           唯一实现依据
├── README.md / ARCHITECTURE.md / CLI_REFERENCE.md / SECURITY.md / TESTING.md
├── REPORT_V1.0.md              交付报告（四分法）
└── HANDOFF.md                  本文件
```

命令（一行一条，PowerShell）：

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri
node scripts\check-versions.mjs
powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1
powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1
```

```powershell
cd apps\desktop
npm install
npm run test
npm run build
```

```powershell
cd apps\desktop\src-tauri
cargo test --lib
```

注意：根 `cargo test` 永远不会编译 Tauri；`src-tauri` 是独立 workspace 且在根 workspace 被 `exclude`。这是"CLI 树里无 tauri"的机械保证。

---

## 5. 当前基线

| 套件 | 结果 | 备注 |
| --- | --- | --- |
| `cargo test` | 93 通过 | 2026-12-05 1.1.0 构建后宿主机；含 3 个路径用例 |
| Vitest | 54 通过 | 2026-12-05 宿主机构建剪贴板后复跑；含旋转 19 |
| parity + clipboard `cargo test --lib` | 12 通过 | 2026-12-05 宿主机；3 个 parity + 9 个 clipboard |
| `npm run build` | 通过 | `tsc --noEmit && vite build` |
| 手工冒烟 | 9/9 | 目测，非 E2E |
| 打包 | NSIS + MSI | 2026-12-05 1.1.0（2,683,529 / 4,026,368 B）；CLI 2,354,688 B；Skill ZIP 18,073 B |
| NSIS 安装 / 启动 | 通过 | per-user；2026-12-05 1.1.0 全新安装冒烟通过；更早的 1.0.0 / 1.0.1 安装记录见 `TESTING.md` §5.3、§5.10 |
| `open` 冷启动 / 单实例转发 | 通过 | 0→1；再次调用进程数保持 1，窗口置前并切图；1.0.1 A/B 中优先级正确 |
| NSIS 卸载（交互） | 通过 | 2026-12-04：目录 / ARP / 快捷方式清理；缓存保留；`open` → `APP_NOT_FOUND`、退出码 2（`TESTING.md` §5.2） |
| 同版本维护安装 | 已测 | 运行中会提示并拒绝继续；关闭应用后完成，ARP 一条、无重复、`open` 正常（`TESTING.md` §5.4） |
| NSIS 静默安装 / 卸载 | 通过 | 退出码均 0；静默卸载后目录删除、HKCU/HKLM 均无条目；运行中静默安装会直接结束应用（`TESTING.md` §5.5） |
| MSI 安装（per-machine） | 通过 | 删除 NSIS 残留键后装到 `C:\Program Files\Image Viewer`；`ALLUSERS=1`；HKLM 一条；`open` 走 PROGRAMFILES 分支；用户只读 ACL（`TESTING.md` §5.6） |
| MSI 卸载 | 通过 | 2026-12-04：退出码 0；目录、ARP、HKCU 父子键、快捷方式清理；缓存保留；`open` → `APP_NOT_FOUND`、退出码 2、进程数 0（§5.6） |
| MSI 修复 | 通过 | 2026-12-04：重装后 `/fvomus` 退出码 0；目录 / ARP 不变；主程序 mtime 未变；改名后重跑可补回主程序（§5.6 补回实验） |
| MSI 升级（1.0.0→1.0.1） | 通过 | 2026-12-04：1.0.1 覆盖安装退出码 0；ARP 一条 1.0.1；旧 ProductCode 消失；无并存（§5.6） |
| 发布校验脚本 | 通过 | 2026-12-05 在 1.1.0 上运行，退出码 0、五条哈希，`SHA256SUMS.txt` 与产物一致；历史修复记录见 `TESTING.md` §5.7 |
| NSIS+MSI 共存 A 轮（修复前 1.0.0） | 已记录（风险） | MSI 继承 `InstallDir` 与 NSIS 同目录；卸载 NSIS 删掉共用主程序，HKLM 登记残留，`open` → `APP_NOT_FOUND`（`TESTING.md` §5.8） |
| NSIS+MSI 共存 B 轮（修复前 1.0.0） | 已记录 | 先 MSI 后 NSIS 两份真并存；ARP / 快捷方式两套；交叉卸载无连带删除（`TESTING.md` §5.9） |
| 共存修复复测（1.0.1 A/B） | **通过** | A 轮：先 NSIS 后 MSI，`INSTALLDIR=C:\Program Files\Image Viewer\`，卸载 NSIS 后 MSI 主程序哈希 `D10CED4E…` 不变、`open` 走 PROGRAMFILES；B 轮：交叉卸载无连带删除；清场干净（`TESTING.md` §5.10） |
| 版本 | 1.1.0（代码与产物） | 四处声明 + 两个 `Cargo.lock` + `package-lock` + `tool.json` 均为 1.1.0，`check-versions` 通过；产物已构建并冒烟 |
| Skill 契约自检 | 78/78 | 2026-12-05 宿主机，1.1.0 CLI，`scripts/verify-skill.ps1` |
| Skill 真实调用 | 通过 | Codex，2026-12-04；145 张 → 表内 144，原目录 149 文件未变（`TESTING.md` §9.2） |
| CI（GitHub Actions） | 通过 | run #1–#4、#6、#8、#11、#16、#17、#26、#28 均全绿，见 `TESTING.md` §9.1 |

打包产物（2026-12-05 的 1.1.0 构建，完整哈希见 `TESTING.md` §2.1 与 `SHA256SUMS.txt`）：

```text
apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.1.0_x64-setup.exe   2,683,529 B
apps\desktop\src-tauri\target\release\bundle\msi\Image Viewer_1.1.0_x64_en-US.msi    4,026,368 B
apps\desktop\src-tauri\target\release\image-viewer-desktop.exe                       11,735,040 B
target\release\image-viewer.exe                                                      2,354,688 B
image-viewer-skill-1.1.0.zip                                                         18,073 B
SHA256SUMS.txt                                                                       624 B
```

当前（2026-12-05 1.1.0 冒烟后清场）机器处于未安装状态：`%LOCALAPPDATA%\Image Viewer`、`%LOCALAPPDATA%\Programs\Image Viewer` 与 `C:\Program Files\Image Viewer` 均不存在，ARP 0 条，Image Viewer 快捷方式 0，进程 0。`HKCU\Software\Micro Tools Lab\Image Viewer` 与父键均不存在；剪贴板测试缓存已删除。正常安装后的路径：NSIS 为 `%LOCALAPPDATA%\Image Viewer\image-viewer-desktop.exe`，MSI 为 `C:\Program Files\Image Viewer\image-viewer-desktop.exe`。

**注意：** 1.1.0 MSI ProductCode 为 `{3A52C030-66B0-4126-969B-1C1A8E870B0F}`。1.0.1 修复版为 `{32ECDA96-C6AA-4C60-B77F-AB2F4114BCF1}`；更早的升级测试 MSI 为 `{28BFC220-…}`，不能混用。SHA-256 见 `TESTING.md` §2.1。

性能（release，3 次取最小）：

```text
scan 100 / 1000 / 5000      15.2 / 61.2 / 258.2 ms
thumbnails 100 no-cache     235.3 ms
thumbnails 100 cache miss   342.0 ms
thumbnails 100 cache hit     74.8 ms
contact-sheet 100           284.0 ms
```

内存：dev 构建 155 → 700 MB（未定位）；打包版单次复核 155 → 201 MB、7 进程，未复现 700 MB。只读校验：性能脚本前后抽样 3 个原图，SHA-256 与 mtime 未变。

---

## 6. 已实现契约（不要回退）

### CLI

- 信封固定：`{status, command, data, errors, warnings}`；`status` ∈ success/partial/error；错误/警告元素 `{code, message, path?}`，无 path 时字段省略。
- 退出码：0 成功、1 参数错误（`INVALID_ARGUMENT`，`command` 为空串）、2 失败无结果、3 部分成功。
- stdout 只放 JSON（`scan --format table` 除外）；默认 stderr 为空；`--verbose` 写 stderr，`--quiet` 优先。
- `scan --format` 是输出格式；`find --format` 是图片格式，同名不同义。

### 路径与扫描

- 扫描类命令输出绝对路径 + 正斜杠；`relative_path` 相对扫描根，根自身为空字符串。
- `std::path::absolute`，不解析符号链接。
- 先按扩展名筛候选，再由内容判定格式。
- 跳过符号链接与 junction，计入 `skipped_links`，附 `LINK_SKIPPED`；其他 reparse point 类型未验证。
- `max_files` 只统计成功解析的图片；触顶/超深置 `truncated = true` + `SCAN_TRUNCATED`。
- 结果按 `relative_path` 字节序排序。

### 解码安全与缓存

- 默认 256 MiB / 100 MP / 单边 30000 px / 5 s；硬上限 1 GiB / 400 MP / 65535 px / 30 s。
- 环境变量：`IMAGE_VIEWER_MAX_FILE_BYTES` / `MAX_PIXELS` / `MAX_SIDE` / `DECODE_TIMEOUT_MS`，一律钳制到硬上限。
- 先看元数据大小，再读头部判尺寸，超限不进解码器；缩略图在独立线程 + `recv_timeout`，超时结果丢弃、不写缓存；线程本身无法强制终止。
- 缓存目录默认 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs`；`IMAGE_VIEWER_CACHE_DIR` 可覆盖。剪贴板缓存为同级 `cache\clipboard`（覆盖时为其下 `clipboard`），`clear_cache` 两处一起清。
- 缓存键 `sha256(绝对路径 + mtime 纳秒 + 大小 + 目标尺寸 + 输出格式)`；成功才写；LRU 按缓存文件 mtime 淘汰，刚写入项不淘汰。
- `thumbnails` 默认走共享缓存；`--no-cache` 不读不写。

### 桌面

- 命令：`browse`、`image_info`、`thumbnail`、`preview`、`open_clipboard_image`、`clear_cache`、`app_version`、`take_pending_open`。
- 耗时命令 async + `spawn_blocking`；payload 全 camelCase，与 `src/types.ts` 对应；CLI JSON 是 snake_case。
- `tauri-plugin-single-instance` **必须第一个注册**。
- `src-tauri` 到仓库根是三级：`../../../crates/...`。
- 前端：虚拟网格只挂视口 + 2 行 overscan；内存缩略图 store 上限 400；三档尺寸；5 种排序 + 升降序；格式/最小宽高/大小筛选；预览 10%–800% 鼠标锚点缩放。
- NSIS 安装后的进程名是 `image-viewer-desktop`，不是 `Image Viewer`。

### Skill

- 只是 CLI 的薄封装；第一条命令固定 `image-viewer --version`，失败即报告未安装，不猜路径。
- 始终按 JSON 解析 stdout；`partial` 不丢弃结果；`truncated` 必须如实说明；不调用 `open`（除非用户明确要求）；不移动/修改原图；不描述画面内容。
- 契约自检见 `scripts/verify-skill.ps1`；真实调用记录见 `TESTING.md` §9.2。

---

## 7. 文档与验证入口

| 文件 | 用途 |
| --- | --- |
| `README.md` | 产品、安装、构建、发布、Skill、隐私、状态 |
| `ARCHITECTURE.md` | 模块边界、依赖方向、数据流、设计取舍 |
| `CLI_REFERENCE.md` | 参数、JSON Schema、错误码、退出码、环境变量、已知偏差 |
| `SECURITY.md` | 只读、路径与链接、解码限制、缓存、桌面攻击面 |
| `TESTING.md` | 测试环境、用例、实测、手工清单、CI 记录、Skill 真实调用（§9.2） |
| `REPORT_V1.0.md` | 交付报告：交付物、依赖、测试、性能、安装包、四分法 |
| `docs/SPEC_V1.1.md` | 产品规格与任务书（契约冲突时先改 SPEC 再改代码） |
| `docs/SPEC_V1.2.md` | 后续功能线决策：预览旋转与从剪贴板打开 |
| `docs/ACCEPTANCE_INSTALL.md` | 安装生命周期验收清单（执行完成，含跳过项；步骤、判定口径、汇总表；实测见 `TESTING.md` §5.2–§5.14） |

测试夹具：

- 冒烟：`powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1`，默认 `%TEMP%\image-viewer-smoke`。
- 性能：`powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force`，默认 `%TEMP%\image-viewer-bench\set-100/1000/5000`。
- Skill 自检：`powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1`；临时生成夹具，默认跑完删除，`-KeepFixtures` 保留。

---

## 8. 剩余工作（按建议优先级）

### 8.1 代码签名（暂缓，成本决定；2026-12-04）

- **决定：V1.0 不购买证书，安装包保持未签名。** Windows SmartScreen 可能对首次下载提示"未知发布者"；EV 证书自 2024 年起也不再自动跳过 SmartScreen，付费不等于无提示。
- **替代方案：** 每次发布用 `scripts\release-hashes.ps1` 生成 `SHA256SUMS.txt`（SHA-256 清单）；README 写明未签名与校验方法。
- **若日后要签名：** 最便宜的可行路径是国内云签 OV（约 800 元/年量级，需主体资质；价格以购买时为准）；Azure Artifact Signing（$9.99/月）要求美/加/欧/英组织或美/加个人，本机主体不适用。有证书后改 `tauri.conf.json` 的 Windows 签名配置并重打包；签名结果必须在宿主机验证，不能只看配置。
- 没有证书时不要动 CI 的签名步骤，避免写出未验证的发布流程。

### 8.2 安装生命周期（1.0.1 复测通过）

- **已完成：** NSIS 卸载、全新安装、同版本维护安装、静默安装/卸载、SmartScreen / UAC / 向导观察、运行中卸载结果、多用户验证（标准用户与中文用户名）、MSI 安装 / 卸载 / 修复 / 升级、修复前 1.0.0 的共存 A、B 两轮，以及 M2/M4/M5、J1/J2（`TESTING.md` §5.2–§5.9、§5.11–§5.14）；1.0.1 修复版已重建并复跑 A/B 通过（§5.10）。M1、`/D` 与 K3 交互证据为明确跳过项。
- **接着做（1.0.1 包，宿主机执行）：**
  1. **L2 SmartScreen / UAC / 向导页观察（已完成，保留复现命令）。** 1.0.1 结果见 `TESTING.md` §5.11：首次双击有 SmartScreen、无 UAC、默认 per-user 路径、完成页可立即启动，同哈希第二次无 SmartScreen。SmartScreen 只对带 MOTW 的文件触发；如需复现，先给副本打标记再启动（一行一条）：

     ```powershell
     $src = "D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe"
     Copy-Item $src "$env:TEMP\iv-smartscreen-setup.exe" -Force
     Set-Content -Path "$env:TEMP\iv-smartscreen-setup.exe" -Stream 'Zone.Identifier' -Value "[ZoneTransfer]`nZoneId=3" -Encoding ASCII
     Start-Process "$env:TEMP\iv-smartscreen-setup.exe"
     ```

     记录：SmartScreen 是否出现、原文案与按钮；NSIS 是否弹 UAC（per-user 预期不弹）；向导页顺序、有无安装目录页与 per-user/per-machine 选项。MSI 的 UAC 发布者文字可另开一次 `/i` 观察后取消。未出现 SmartScreen 就如实写"未出现 + 可能原因"，不写通过。

  2. **F5 应用运行中卸载（核心行为已观察；保留复现步骤）。** 结果见 `TESTING.md` §5.12：无单独运行中警告，确认页/进度页文案与按钮、第一轮进程 1→0、卸载器退出码和最终清理均已记录；只缺精确点击时刻与有效截图。复现步骤：

     ```powershell
     $p = Start-Process "D:\Projects\MicroToolsLab\image-viewer\apps\desktop\src-tauri\target\release\bundle\nsis\Image Viewer_1.0.1_x64-setup.exe" -ArgumentList '/S' -Wait -PassThru; $p.ExitCode
     Start-Process "$env:LOCALAPPDATA\Image Viewer\image-viewer-desktop.exe"
     (Get-Process image-viewer-desktop -ErrorAction SilentlyContinue).Count
     $u = Start-Process "$env:LOCALAPPDATA\Image Viewer\uninstall.exe" -Wait -PassThru; $u.ExitCode
     ```

     记录：是否提示应用在运行、原文案、按钮及点击项，进程在确认前还是确认后消失；卸载后进程数、目录、ARP、快捷方式、`HKCU` 键、缓存与 `open` 结果。卸载器中止时，关掉应用再跑一次收尾。

  3. **多用户验证（已完成）。** 结果见 `TESTING.md` §5.13：标准用户 `ivtest` 与中文用户名 `测试用户` 下 NSIS per-user 安装、快捷方式与 `open` 正常；标准用户启动 MSI 装到 `C:\Program Files\Image Viewer`，未被 NSIS 用户副本带偏。K3 的 UAC 文案与取消分支按 2026-12-04 决定不再补测（交互证据记为跳过）；跨用户卸载时点的 HKLM ARP 已于同日用管理员账户单机流程补采样（`TESTING.md` §5.13），多用户流程本身未重跑。两个临时账户及对应配置文件已清理。

  4. **回写：** 结果写进 `TESTING.md` §5.12–§5.13、§10 与 `docs/ACCEPTANCE_INSTALL.md` N1、本文档。

- **已决定跳过：** `/D` 自定义目录（非产品契约，清单 §C3）。B 轮可选的"残键下维护安装"因 UAC 取消未执行。
- **顺序没有定论时：** 先按清单 §0.2；机器当前状态以 `TESTING.md` §5.6 和 `Test-Path` 为准，不要假设上一轮停在哪。
- 结果逐条填"实际"，不把"预期"写成"通过"；完成后按清单 §14 回写 `TESTING.md`、本文档与 §9 已知缺口。

### 8.3 其他未测试项

- 权限拒绝自动化；桌面无权限目录。
- WebView2 heap snapshot；打包版内存重复测量。
- 其他 reparse point 类型（OneDrive 等云端占位文件）。
- 跨设备 / 冷缓存性能。
- `csp = null` 的安全加固评估。
- 桌面 UI 自动化 E2E（V1.0 明确不在范围）。
- macOS（未实现）。
- Skill 的 `find` / `thumbnails` 与异常路径尚无真实 Agent 调用记录（scan / contact-sheet 已覆盖）。

### 8.4 待决定的产品问题（2026-12-04）

- **界面语言与安装器语言不一致（已披露，2026-12-04）。** 桌面 UI 全部中文硬编码，没有 i18n，不跟随系统语言；NSIS 未配置 `languages`（Tauri 默认 `["English"]`），MSI 为 `en-US`；CLI 的帮助与错误消息是英文。中文用户的实际体验是"英文向导 + 中文界面 + 英文 CLI"。已写入 README「安装」、`RELEASE_NOTES_v1.0.1.md`「已知限制」与 GitHub Release 正文。安装器中文化留待后续版本（候选 1.2.0；NSIS `languages: ["SimpChinese","English"]`，MSI `language: ["zh-CN","en-US"]` 会多出一个 `_zh-CN.msi`，需要重构建、重跑安装观察、重记哈希、发新版本）；UI 双语先不做，除非出现明确的英文用户。
- **截图功能已决定不加（2026-12-04）。** 理由：会把"只读浏览器"变成"生产图片的工具"，与 Win+Shift+S 等成熟工具差异化弱，像素正确性无法在 CI 验证，屏幕捕获 API 还会加重未签名包的信任问题。备选是"从剪贴板打开图片"（只读、无新权限），或另立一条 Micro Tools Lab 工具。下一版重新提出前，先回应这三条。
- **功能线 SPEC 已定稿（2026-12-04，`docs/SPEC_V1.2.md`）。** 两个功能：预览视图旋转（建议随 1.1.0）与从剪贴板打开（建议随 1.2.0）。拍板结论：不做"另存旋转副本"、旋转快捷键用 `Ctrl+[` / `Ctrl+]`（`R` 复位）、剪贴板不支持 `CF_HDROP`、粘贴后直接进预览、缓存配额 20 个 / 512 MiB。实现顺序为先旋转（纯前端 + Vitest）后剪贴板（Rust 命令 + 可能新增依赖）；CLI、JSON 与 Skill 均不变。两份草稿已并入该文件并删除。**进度（2026-12-05）：** 旋转已实现、提交并验收（§5.15）；剪贴板已实现 `open_clipboard_image` 与前端单项相册，自动化及 §3.5 手工验收通过，提交 `a05fb02`（`TESTING.md` §5.16）。版本决策：两功能合并随 **1.1.0** 发布，一次构建、一次安装冒烟；版本声明与文档已回写（§2.2）。依赖选择：`windows-sys` 直连 Win32（不加剪贴板封装 crate），`image` 增加 `bmp` 特性。
- **发布说明语言声明已补（2026-12-04）。** README「安装」、`RELEASE_NOTES_v1.0.1.md`「已知限制」与 GitHub Release 正文已写明"界面中文、安装器与 CLI 英文"。Release notes 已说明 GitHub 会把资产名空格规范成点号。

---

## 9. 已知偏差 / 风险（不要当成已完成）

1. **`scan --format table` 吞诊断**：不打印 errors / warnings；整体失败时 stdout 为空。
2. **`thumbnails` 不幂等**：同一输出目录重复运行不覆盖，会累积 `-1`、`-2` 副本。
3. **`contact-sheet` 只接受目录**：`find` 的 JSON 不能直接喂给它；V1.0 无分页。
4. **内部扫描限额不可调**：`thumbnails` / `contact-sheet` 固定 `max-files=10000` / `max-depth=8`，无参数。
5. **`contact-sheet` 扩展名校验接受 `.jpeg`**，但错误提示只写 `.jpg, .png or .webp`。
6. **其他 reparse point 类型未验证**；目前依赖 `is_symlink()`，junction 有测试，OneDrive 等未测。
7. **解码超时不能杀死后台线程**；只保证不返回、不缓存超时结果。
8. **路径冲突检查不解析链接、不统一大小写/短名**；相关差异未在打包环境验证。
9. **预览用全量字节 data URL**，大图 IPC 偏重；未改 asset 协议。
10. **打包版内存只有单次目测**（155 → 201 MB / 7 进程），无 heap snapshot；dev 的 700 MB 峰值未定位。
11. **安装包未签名（暂缓，§8.1）；共存问题在 1.0.1 上已修复并复测。** NSIS 卸载、重装、维护安装、静默安装/卸载已测（`TESTING.md` §5.2–§5.5）；MSI 安装、卸载、修复、升级已测（§5.6，另见第 15 条）；修复前 1.0.0 的共存 A 轮（§5.8）曾记录共用目录与连带删除，B 轮（§5.9）记录干净环境下的真并存；1.0.1 复测（§5.10）中 A/B 均通过。卸载时应用在运行的两轮结果见 §5.12：无单独运行中警告、确认页/进度页文案与按钮、进程 1→0、卸载器退出码和清场结果均已记录，精确点击时刻与有效截图未采集；升级 1.0.0 → 1.0.1 覆盖通过。多用户验证见 §5.13：标准用户与中文用户名下 NSIS per-user 正常，标准用户启动 MSI 仍装到 Program Files；K3 的 UAC 文案与取消分支按 2026-12-04 决定不再补测，交互证据记为跳过。M2/M4/M5 与 J1/J2 见 §5.14：中文+空格路径、完全离线安装、取消向导、三种启动和不注册文件关联均通过；M1 跳过。
12. **`csp = null`**：当前不加载远程内容，但没有额外纵深防御，未做安全评估。
13. **`tauri-plugin-fs` 出现在构建日志**，是 dialog 的传递依赖；未 `init()`，capabilities 无 `fs:*` 权限。
14. **当前产物为 1.0.1（2026-12-04 重建）。** `tauri.conf.json` 没有 `resources` / `externalBin`，安装包只含桌面主程序，CLI 是独立分发。桌面 exe、CLI exe 与两个安装包的哈希已按 1.0.1 构建重记，见 `TESTING.md` §2.1 与 `SHA256SUMS.txt`。2026-12-03 的 1.0.0 包仍留在 bundle 目录，只作历史记录。
15. **NSIS 卸载残留 `HKCU\Software\Micro Tools Lab\Image Viewer`，MSI 会继承其 `InstallDir`。** 2026-12-04 实测（`TESTING.md` §5.6）：静默卸载后该键仍在；随后 MSI 在 `ALLUSERS=1` 下仍把 `INSTALLDIR` 设为残留的用户目录，导致机器级登记 + 用户目录文件；删除该键后 MSI 正常装到 `C:\Program Files\Image Viewer`。修复方向：NSIS 卸载清理该键，或 MSI 不再采用外部 `InstallDir`（改行为前先改 SPEC）。2026-12-04 干净键重装 MSI 后再卸载，该键与父键均不存在（§5.6），即 MSI 卸载会清掉自己写入的值；NSIS 侧的残留问题不变。共存 A 轮（§5.8）把这条扩展到运行期：NSIS 安装期间写入的键已足以让 MSI 装进用户目录，两包共用一份主程序；卸载 NSIS 时其卸载器删除共用主程序，MSI 的 HKLM 登记与 `InstallLocation` 仍指向空目录，`open` 返回 `APP_NOT_FOUND`，`/fvomus` 可在该用户目录补回。共存 B 轮（§5.9）补充边界：该继承只发生在 MSI **尚未安装**时；对已装的 MSI 做维护安装不会被迁走；NSIS 卸载后键是否残留取决于键中剩余值（B 收尾时键被整个删除）。修复（2026-12-04）：自定义 WiX 模板删除 NSIS 默认值搜索，保留 MSI 自身 `InstallDir` 搜索；已在 1.0.1 上构建并复测通过——先 NSIS 后 MSI 时 MSI 仍装到 Program Files，卸载 NSIS 不改 MSI 主程序（`TESTING.md` §5.10）。1.0.1 运行中卸载两轮复跑（§5.12）：第一轮后键仍在，剩默认值 `%LOCALAPPDATA%\Image Viewer` 与 `Installer Language=1033`（该轮是否勾选未记录）；第二轮勾选了 `Delete the application data`，键与父键被删除，与模板仅在勾选时才 `DeleteRegKey` 的行为一致。未勾选时的残留行为未再单独采样；自定义模板已使后续 MSI 安装不读取该默认值。多用户场景（§5.13）：标准用户 `ivtest` 卸载自己的 NSIS 不影响 Program Files 的 MSI 主程序，`open` 切换到 Program Files；该用户的键同样在卸载后保留；"卸载 NSIS 后、卸载 MSI 前"的 HKLM ARP 已于 2026-12-04 在管理员账户下单机补采样：卸 NSIS 后 MSI 的 HKLM 条目仍在，`InstallLocation=C:\Program Files\Image Viewer\`（`TESTING.md` §5.13）。
16. **静默安装会直接结束运行中的实例。** 2026-12-04 实测（`TESTING.md` §5.5）：应用运行时执行 `setup.exe /S`，退出码 0，进程被结束且无提示；交互安装则弹 "Image Viewer is running!" 等待确认。发布说明或脚本使用时应写明。
17. **卸载保留缓存。** NSIS 卸载后 `%LOCALAPPDATA%\Micro Tools Lab\Image Viewer\cache\thumbs` 保留 6,044 文件 / 26.4 MB；MSI 卸载后为 6,065 文件 / 27.5 MB（§5.6，差额推测来自安装后两次 `open`，未逐文件核对）。两种安装包都不清缓存；是否应清没有契约规定，README / SECURITY 未写明清理方式（目前只有桌面 `clear_cache` 或手工删除）。

---

## 10. 常用验收命令

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
cargo test
cargo build --release
cargo tree -p image-viewer-cli | Select-String tauri
node scripts\check-versions.mjs
powershell -ExecutionPolicy Bypass -File scripts\verify-skill.ps1
powershell -ExecutionPolicy Bypass -File scripts\release-hashes.ps1

powershell -ExecutionPolicy Bypass -File scripts\make-smoke-fixtures.ps1
powershell -ExecutionPolicy Bypass -File scripts\bench-phase6.ps1 -Force

.\target\release\image-viewer.exe scan "$env:TEMP\image-viewer-smoke"
.\target\release\image-viewer.exe thumbnails "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\iv-thumbs" --size 128 --no-cache
.\target\release\image-viewer.exe contact-sheet "$env:TEMP\image-viewer-smoke" --output "$env:TEMP\sheet.jpg" --max-images 200
```

```powershell
cd apps\desktop
npm run test
npm run build
npm run tauri dev
npm run tauri build
```

`open` 回归（先关掉运行中的应用）：

```powershell
Get-Process -Name "image-viewer-desktop" -ErrorAction SilentlyContinue | Stop-Process
Remove-Item Env:IMAGE_VIEWER_DESKTOP -ErrorAction SilentlyContinue
.\target\release\image-viewer.exe open "$env:TEMP\image-viewer-smoke\png-05-1920x1080.png"
(Get-Process -Name "image-viewer-desktop" -ErrorAction SilentlyContinue).Count
```

预期：JSON `status=success`，进程数 0→1；再次 `open` 另一张图，进程数仍为 1，窗口置前并切图。

---

## 11. 沟通偏好

- 中文、直接、具体；技术背景强，不需要铺垫。
- 反感"半成品"与"形式干净但内容悄悄改错"；未编译/未测试的必须明说。
- 性能与体积必须实测；不接受虚构数字。
- 不做装饰性动效与皮肤。
- 粘贴命令容易多行拼接出错，给命令时一行一条。
- 不要把"文件已写"说成"功能已验证"；不要用"应该没问题"代替测试。
- 写测试记录时用 `%USERPROFILE%` / `%LOCALAPPDATA%` 表达本机路径，不写死用户名；已公开的历史记录保留原样，不重写（2026-12-04 决定）。

---

## 12. 新会话开场

1. 读本文件；读 `docs/SPEC_V1.1.md`（至少 §0、§4、§6、§8、§9、§15、§16、§17）、`docs/SPEC_V1.2.md` 与 `docs/ACCEPTANCE_INSTALL.md`；安装验收的实测细节在 `TESTING.md` §5.2–§5.14，旋转验收在 §5.15，剪贴板验收在 §5.16。
2. 先跑 `git status`：`v1.0.1` 标签指向 `afa7ae9`（1.0.1 公开发布提交）；其后 `53674e1` 为 SPEC_V1.2 与预览旋转代码提交、`6fa9dab` 为 CI run #26 登记、`a05fb02` 为从剪贴板打开实现、`edb7323` 为 run #28 登记；1.1.0 发布准备的版本与文档改动在其后，实际 HEAD 以 `git log -1` 为准。CI run #16、#17、#26、#28 三个 job 全绿；登记表保留 #16、#17、#26、#28，见 `TESTING.md` §9.1。发布准备前工作区干净；若尚未提交，工作区应只有 1.1.0 相关改动。
3. 基线：`cargo test` 93、`npm run test` 54（含旋转 19）、`cd src-tauri && cargo test --lib` 12（3 parity + 9 clipboard）、`verify-skill.ps1` 78/78；以上均为宿主机实测。CI run #1–#4、#6、#8、#11、#16、#17、#26、#28 全绿；Skill 真实 Codex 调用通过（`TESTING.md` §9.2）。
4. 机器状态（2026-12-05 1.1.0 冒烟后）：**未安装。** 三处安装目录均不存在，ARP 0 条，Image Viewer 快捷方式 0，进程 0；`HKCU\Software\Micro Tools Lab\Image Viewer` 与父键不存在；剪贴板测试缓存已删除。开工前仍先 `Test-Path` 三处目录与键确认。产物：NSIS / MSI / 桌面 exe / CLI / Skill ZIP 均为 1.1.0，哈希见 `TESTING.md` §2.1 与当前 `SHA256SUMS.txt`；1.0.0 / 1.0.1 旧包仍在 bundle 目录但仅作历史。
5. 1.1.0 全量测试、构建、5 条哈希和 NSIS 安装冒烟均已完成，应用已卸载清场。F5 已两轮复跑，核心行为、交互文字与结果在 §5.12；只需时补捕精确点击时刻/有效截图。多用户主路径已完成（§5.13），K3 的 UAC 文案与取消分支已决定不再补测（交互证据记为跳过）。SmartScreen / UAC / 向导已测（§5.11）；M2/M4/M5 与 J1/J2 已测，M1 跳过（§5.14）；`/D` 已决定跳过（清单 §C3）。共存修复已在 1.0.1 上复测通过（§5.10），1.1.0 安装器未改，本轮只做全新安装冒烟，未重跑跨版本升级。截图功能已决定不加（§8.4）。代码签名已决定暂缓（成本，§8.1）。功能线：旋转和剪贴板均已提交并通过验收（§5.15–§5.16），已包含在 1.1.0 构建中；Release 创建前不要宣称已发布。
6. 改 `src-tauri` 的 path 依赖时记住相对 `src-tauri` 是 `../../../crates/...`；单实例插件必须第一个注册。
7. 用户负责在 Windows 上跑 cargo / npm / 安装包 / PowerShell；Claude 负责读写文件、分析输出、沙箱内跑 `tsc` 与静态检查。不要声称跑过没跑过的命令。
8. 沙箱跑 `git status` 会在 `.git/index.lock` 留锁且 `rm` 被拒；先 `allow_cowork_file_delete`，再删锁，否则宿主机 git 会被锁住。
9. Windows PowerShell 5.1 把原生命令的 stderr 当 error record；脚本若有 `$ErrorActionPreference = "Stop"`，调用原生 exe 前要临时切 `Continue`，否则 `scan --verbose` 这类写 stderr 的命令会抛 `NativeCommandError`（`verify-skill.ps1` 已这样处理）。
10. 当前沙箱没有 pwsh，也没有 tree-sitter-powershell（2026-12-04 实测），PowerShell 脚本只能由宿主机运行，不要声称在沙箱做过语法解析；`System.Drawing` 不能解 WebP，缩略图尺寸要用 CLI `info` 验证。
11. 实现中发现契约问题，先改任务书再改代码；不要重写任务书，不要先做 UI 装饰。
