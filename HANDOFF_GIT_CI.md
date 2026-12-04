# 交接 — 把 Image Viewer 推到 GitHub 并跑通 CI

**交接日期：** 2026-12-04
**项目：** `D:\Projects\MicroToolsLab\image-viewer`
**接手方：** Codex（在 Windows 宿主机操作）
**目标：** 建远端仓库、首次推送、让 CI 真实跑通，并按实际结果更新文档与 `tool.json`。

**执行状态（2026-12-04）：已完成。** 私有仓库已建立并推送 `main`；首次 GitHub Actions 的 `rust` / `frontend` / `versions` 三个 job 全部成功（[run #1](https://github.com/firehuzi/image-viewer/actions/runs/47279680041)），相关文档与 `tool.json.repo` 已按实际结果更新。文档提交后的第二次运行同样全绿（[run #2](https://github.com/firehuzi/image-viewer/actions/runs/47280183991)）。

---

## 1. 接手时状态（历史快照，已核实）

- 本地 git 已初始化，分支 `main`，工作区干净。
- 唯一的提交：`c2e6d36 "Image Viewer 1.0.0"`，141 个文件。
- `origin` 已配置为 `https://github.com/firehuzi/image-viewer.git`，**不要重复 `git remote add`**，会报 `already exists`；要改地址用 `git remote set-url origin <url>`。
- 推送失败：`Repository not found`。匿名请求 `https://api.github.com/repos/firehuzi/image-viewer` 返回 404，说明远端仓库**大概率还没建**（私有仓库匿名访问也会 404，不能完全排除）。
- 机器上没有 `gh`。`winget install --id GitHub.cli -e` 因 msstore 源连不上失败；若要用 `gh`，加 `--source winget`。
- 仓库里已提交 `node_modules` / `target` / `dist` 均未进版本库（`.gitignore` 生效）。

### 本会话之前已完成、不要回退

- `info` / `open` 路径绝对化已修；2026-12-04 宿主机 `cargo test` **93/93 通过**（新增 3 个用例）。
- `LICENSE`（MIT，Copyright (c) 2026 刃研社）。
- `tool.json`：`version 1.0.0`、`status released`、`entry.desktop image-viewer-desktop.exe`；接手时 `repo` 为空字符串，现已填入真实仓库 URL。
- `scripts/check-versions.mjs`：校验四处版本一致；本地跑通，故意制造不一致时退出 1。
- `.github/workflows/ci.yml`：三个 job（`rust` / `frontend` / `versions`）；接手时从未在 GitHub 上运行过，现已完成首次成功运行。
- 接手时文档里所有“CI 未触发”“仓库未建”的措辞都准确；接手后已按文首记录的实际结果更新。

---

## 2. 要做的事

### 2.1 建远端仓库并推送

1. 用 `firehuzi` 账号在 https://github.com/new 建空仓库：
   - 名称 `image-viewer`
   - Private 或 Public 均可，与 `tool.json.repo` 保持一致
   - **不要**勾 README、.gitignore、license
2. 推送（在项目根目录）：

```powershell
cd D:\Projects\MicroToolsLab\image-viewer
git push -u origin main
```

HTTPS 首次推送会弹 GitHub 登录，用 `firehuzi`。如果这台机器凭据管理器缓存了别的账号，清掉 Windows 凭据里的 `git:https://github.com` 再试。

> 若坚持用 `gh`：先 `winget install --id GitHub.cli -e --source winget`，重开终端，`gh auth login`，然后 `gh repo create firehuzi/image-viewer --private`（remote 已存在，不要加 `--remote`），再 `git push -u origin main`。

### 2.2 观察首次 CI

推送后去 `https://github.com/firehuzi/image-viewer/actions` 看三个 job：

| job | runner | 预期 | 首次运行的高风险点 |
| --- | --- | --- | --- |
| `rust` | windows-latest | `cargo test` 93 通过；`cargo tree -p image-viewer-cli` 无 tauri | 首次编译 Tauri 无关，只编 workspace；cargo 缓存为空，耗时较长 |
| `frontend` | ubuntu-latest | `npm ci`、Vitest 44、`tsc --noEmit && vite build` | `package-lock.json` 在 Windows 生成，Linux 下可选依赖（esbuild / rollup / `@tauri-apps/cli`）可能缺；有报错先看日志，不要先改代码 |
| `versions` | ubuntu-latest | 四处版本 `1.0.0`，输出 `OK: 4 declarations agree on 1.0.0.` | 低 |

**规则：CI 失败时以日志为准修 workflow 或依赖锁定，不要为了变绿删测试、跳过检查或把检查改成永远通过。** 如果 `frontend` 因平台可选依赖失败，优先 `npm install` 重新生成 lockfile（或补 `optionalDependencies`）再提交；把改了什么写进提交信息。

### 2.3 CI 通过后更新文档与元数据

只改这些已经写成“未触发 / 未运行”的地方，改成实际结果（附 Actions run 链接或 job 名称）：

- `tool.json`：`"repo": "https://github.com/firehuzi/image-viewer"`。
- `TESTING.md`：
  - §9 第 6、7 条（依赖树 CI、版本脚本 CI）；
  - §10 表格最后一行 `CI（依赖树 / 测试 / 版本）`。
- `REPORT_V1.0.md`：
  - §0 结论摘要里的“git / GitHub 仓库未建，CI 文件已写但从未运行”；
  - §11「部分完成」里的 `CI：...从未运行`；
  - §12 建议第 1 条（推送后确认 CI 跑通）。
- `HANDOFF.md`：
  - §7.1「仍待用户处理」里的 git / GitHub / CI 三条；
  - §8 第 15、18 条；
  - §11 第 4 条。
- `ARCHITECTURE.md`（依赖树检查那一段）、`SECURITY.md`（§11 末条）、`README.md`（版本一致性那段）里各有一句“CI 未实际运行”，按结果改。

然后：

```powershell
node scripts/check-versions.mjs
git add -A
git commit -m "Record first CI run and fill tool.json repo"
git push
```

第二次推送会再触发一次 CI，确认仍为绿色。

---

## 3. 绝对不要做的事

- 不要把没跑过的检查写成通过；本次交接的核心就是“CI 至今未运行”。
- 不要改 `cargo test` 的 93 这个基线，除非测试本身变了并实际重跑。
- 不要动版本号（1.0.0）。
- 不要改 `info` / `open` 的路径逻辑——已修复并验证。
- 不要 `git add -f` 把 `target`、`node_modules`、`dist` 加进来。
- 不要删除 `HANDOFF.md`、`HANDOFF_GIT_CI.md`、`docs/SPEC_V1.1.md`。
- 不要在 Windows 工作区里跑 `cargo test` 后把 `target` 目录提交。

---

## 4. 验收标准

1. `git push -u origin main` 成功，远端 `main` 指向 `c2e6d36`（或更新提交）。
2. GitHub Actions 三个 job 全绿，且是真实运行记录，不是本地模拟。
3. `tool.json.repo` 已填，且与真实仓库 URL 一致。
4. 上述文档里的“未运行 / 未触发”全部替换为实际结果；没有新的未验证断言。
5. `node scripts/check-versions.mjs` 退出码 0。
6. 最终 `git status` 干净。

---

## 5. 需要知道的事实

- 测试基线：Rust 93（2026-12-04 宿主机实测）；Vitest 44、parity 3 是 2026-12-03 记录，此次未重跑。
- 打包产物仍是 2026-12-03 构建，路径修复后**未重新 `cargo build --release`**；README / REPORT / TESTING §2.1 里的 CLI exe 大小与哈希是旧值，不要在本次交接中假装它们是最新。
- 代码签名尚未配置，不在本次范围。
- 仓库根目录的 `HANDOFF.md` 是项目总交接；本文件只覆盖 git / GitHub / CI 这一段。
