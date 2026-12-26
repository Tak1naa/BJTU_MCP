<p align="center">
  <img src="docs/images/cli-icon.png" alt="BJTU_MCP 图标" width="112" />
</p>

<h1 align="center">BJTU_MCP · 交大自由行 MCP</h1>

<p align="center"><strong>Version 1.1.2 (`campus`)</strong></p>

<p align="center">
  <em>面向北京交通大学学生的 Rust 原生校园服务终端、全屏工作台与本地 MCP 服务端 —— 课表、作业、考试、邮件与学业进度统一查询，支持 Codex 及通用 MCP 客户端接入。如对你有帮助，欢迎点亮 Star。二次分发与修改请遵守下方署名与协议要求。</em>
</p>

<p align="center">
  <a href="https://github.com/Tak1naa/BJTU_MCP/releases"><img src="https://img.shields.io/github/v/release/Tak1naa/BJTU_MCP?filter=cli-v*&label=Release&color=1a73e8" alt="GitHub Release"></a>
  <a href="https://github.com/Tak1naa/BJTU_MCP/stargazers"><img src="https://img.shields.io/github/stars/Tak1naa/BJTU_MCP?logo=github&label=Stars" alt="GitHub Stars"></a>
  <a href="./LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue?style=flat" alt="MIT License"></a>
  <a href="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/windows.yml"><img src="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/windows.yml/badge.svg" alt="Windows x64 CI"></a>
  <a href="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/linux.yml"><img src="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/linux.yml/badge.svg" alt="Linux x86_64 CI"></a>
  <br>
  <img src="https://img.shields.io/badge/Rust-2024%20Edition-dea584?logo=rust&logoColor=white" alt="Rust">
  <img src="https://img.shields.io/badge/MCP-stdio-2ea44f" alt="MCP stdio">
  <img src="https://img.shields.io/badge/Platform-Linux%20%7C%20Windows%20x64-555555" alt="Linux / Windows x64">
</p>

---

## 作者说明

本项目是北京交通大学校园自助服务客户端 [BJTUselfService-Lite · 交大自由行轻量版](https://github.com/Tak1naa/BJTUselfService-Lite) 的 **Rust 原生 MCP 扩展分支**（`BJTU_MCP`），面向需要高效查课、追作业、收邮件、核对学分及使用 AI Agent 自动编排个人日程的同学，保留原有 CLI 命令行与全屏 TUI 工作台，新增 **本地 MCP 服务端、个人计划与记忆管理、定时提醒及学业核对**。

主分支 `main` 统一维护 Rust 工作区，命令行名保持简短的 `campus`。Linux / Windows x64 便携版默认编入完整 MCP 功能，直接运行 `campus.exe` 进入全屏工作台，使用 `campus.exe mcp` 由 Codex 等客户端通过标准输入输出（`stdio`）拉起服务，**无需单独部署数据库、开放网络端口或配置大模型 API Key**。

本项目为非营利开源软件，统一身份认证、SM2 密码加密与本地缓存均**在用户本地设备完成**。接入外部 AI 客户端后，获准查询的内容可能随对话发送至用户所选的模型服务商。请按实际使用需求开放权限，切勿将 MIS 密码、验证码及会话票据交给 AI Agent。

---

## 目录

- [作者说明](#作者说明)
- [这是什么](#这是什么)
- [版权、许可证与署名要求](#版权许可证与署名要求)
- [支持平台与安装包形态](#支持平台与安装包形态)
- [普通用户安装教程](#普通用户安装教程)
- [界面预览与工作台快捷键](#界面预览与工作台快捷键)
- [日常高频命令](#日常高频命令)
- [工作原理与架构隔离](#工作原理与架构隔离)
- [安全、隐私与合规声明](#安全隐私与合规声明)
- [从源码构建与本地检查](#从源码构建与本地检查)
- [致谢](#致谢)

---

## 这是什么

**BJTU_MCP (`campus`)** 是一套基于 Rust + bundled SQLite + `rustls` + `rmcp` 构建的校园服务终端与本地 MCP 服务端。沿用交大自由行轻量版「离线读取 / 联网同步」分离的设计，`campus agent refresh` 按账号及授权范围同步校内数据，`campus mcp` 直接读取本地缓存，日常对话查询无需反复登录教务系统。

| 模块 / 能力 | 说明 |
| --- | --- |
| **全屏工作台 (TUI)** | 保留课表、作业、成绩、考试、教室、邮箱、学年历、课件、同步与物理在线 10 个功能标签页，按 `r` 后台刷新、`F9` 查看本地通知 |
| **本地 MCP 服务端 (`stdio`)** | 支持 Codex 及通用 MCP 客户端，按当前绑定账号与授权模块动态提供可用工具，默认开放课表、考试、作业及同步状态查询 |
| **课表、考试与空教室联查** | 按学期、教学周、星期、楼号与连续节次筛选空教室，结合已同步的课程、考试和本地计划核对空闲时段 |
| **作业列表与校内邮箱 (Coremail)** | 查询作业截止时间、提交状态及校内邮件标题摘要，邮件正文、附件下载与作业提交仍由用户在 CLI / TUI 端手动操作 |
| **个人日程编排与冲突检测** | 支持计划预览、版本校验、锁定时段与撤销最近一次调整，结合实际耗时反馈辅助 AI Agent 重新安排复习与作业 |
| **成绩试算与培养方案核对** | 按本人入学年级、专业方向及指定方案版本核对课程号与学分，资料不全时优先索取当届正式培养方案及最新成绩单 |
| **本地记忆与历史通知检索** | 支持个人偏好写入、过期与删除，可选接入 [memu 历史通知向量索引](integrations/memu/README.md)，历史邮件仅作往年通知检索参考 |
| **通知中心与桌面提醒** | 支持 Windows 桌面通知、免打扰时段与独立授权的 HTTPS Webhook，配合 Windows 任务计划程序执行定时同步与提醒 |

---

## 版权、许可证与署名要求

本项目依据 [MIT License](./LICENSE) 开源（保留原始版权 `Copyright (c) 2024 BJTUselfService`，并包含重构版权 `Copyright (c) 2026 Tak1naa`）。

- **允许自由使用、学习、修改与衍生**，前提是在所有副本或实质性衍生作品中完整保留 `LICENSE` 声明与版权信息。
- **二次开发或分发请明确标明出处**，保留上游项目 [Tak1naa/BJTUselfService-Lite](https://github.com/Tak1naa/BJTUselfService-Lite) 与本仓库 [Tak1naa/BJTU_MCP](https://github.com/Tak1naa/BJTU_MCP) 的署名说明。

---

## 支持平台与安装包形态

Windows x64 二进制由 GitHub Actions 原生构建，Linux x86_64 采用 musl 静态链接。发布包附带 **`SHA256SUMS.txt`** 校验文件。

| 平台 | 发布文件示例（`1.1.2`） | 压缩 / 安装说明 | 二进制特性 |
| --- | --- | --- | --- |
| **Windows 10 / 11 (x64)** | `bjtu-mcp-1.1.2-windows-x64.zip` | 绿色压缩包，内含 `campus.exe`、专属图标、PowerShell 启动脚本、Codex 配置示例与配套 Skill | 原生 x86-64 PE，CLI / TUI / MCP 单文件集成 |
| **Linux (Debian / Ubuntu)** | `bjtu-mcp_1.1.2_amd64.deb` | 系统安装包，含 Shell 补全及 man 手册 | x86_64 musl 静态链接 |
| **Linux (Fedora / RHEL)** | `bjtu-mcp-1.1.2-1.x86_64.rpm` | 系统安装包，含 Shell 补全及 man 手册 | x86_64 musl 静态链接 |
| **通用 Linux / WSL** | `bjtu-mcp-1.1.2-linux-x86_64.tar.gz` | 解压即用，附 Codex 配置示例与配套 Skill | x86_64 musl 静态链接 |

---

## 普通用户安装教程

前往 **[Releases 下载页面](https://github.com/Tak1naa/BJTU_MCP/releases)** 下载对应版本的安装包，并结合同目录的 `SHA256SUMS.txt` 核验完整性。使用 Codex 等 AI Agent 辅助安装的同学可直接参阅 **[AI Agent 部署指南 (`AGENTS.md`)](AGENTS.md)**。

### 1. Windows 10 / 11

1. 下载 **`bjtu-mcp-1.1.2-windows-x64.zip`** 与 **`SHA256SUMS.txt`**，在下载目录打开 PowerShell，运行 `Get-FileHash .\bjtu-mcp-1.1.2-windows-x64.zip -Algorithm SHA256`，核对哈希值一致后解压至固定文件夹（例如 `D:\Apps\BJTU_MCP`）。
2. **直接双击 `campus.exe`** 进入交互式登录向导，按提示输入学号与 MIS 密码（密码输入时不显示字符属正常保护），登录后可创建桌面快捷方式并自动同步全部页面数据。仅需按模块同步的同学请跳过双击登录，直接按下节操作。
3. 若启动时提示缺少 `VCRUNTIME140.dll`，请安装 [Microsoft Visual C++ x64 运行库](https://aka.ms/vs/17/release/vc_redist.x64.exe)。

### 2. 本人登录

在解压目录打开 PowerShell，依次执行以下命令。前两条用于关闭旧版智慧教学平台作业与课件的 HTTP 明文兼容。已安装轻量版的同学请注意，两个版本默认共用 `%LOCALAPPDATA%\campus-portal` 下的配置与缓存，修改前请先备份。

```powershell
.\campus.exe -q config set homework.legacy_http off
.\campus.exe -q config set courseware.legacy_http off
$env:CAMPUS_AGENT_ACCOUNT = Read-Host '请输入本人学号'
.\campus.exe --json auth login --user $env:CAMPUS_AGENT_ACCOUNT --no-remember --no-shortcut
```

密码和验证码请在本人电脑上输入，密码不回显是正常现象。`--json` 用于跳过首次全量同步。`--no-remember` 仅控制本次新增保存，已有密码和登录会话不会因此清除。请勿把登录输出发给 AI。

### 3. 初始化本地数据库与接入 Codex

登录成功后，在同一 PowerShell 会话下依次执行初始化与按权限同步命令。

```powershell
.\campus.exe agent init
.\campus.exe agent refresh
```

检查每项同步结果。默认只授权课表、校历、考试、作业和状态。将以下片段合并到 `%USERPROFILE%\.codex\config.toml`，路径换成实际位置。同名配置只保留一份。

```toml
[mcp_servers.campus]
command = 'D:\Apps\BJTU_MCP\campus.exe'
args = ["mcp"]
env_vars = ["CAMPUS_AGENT_ACCOUNT", "CAMPUS_AGENT_ALLOW", "CAMPUS_COHORT", "CAMPUS_PROGRAM_IDS", "CAMPUS_SLEEP"]
```

命令行版可直接在当前 PowerShell 会话中运行 `codex`。桌面版需在 Windows「用户环境变量」中设置 `CAMPUS_AGENT_ACCOUNT` 为本人学号，再完全退出并重启客户端。其他 stdio 客户端同样填写程序绝对路径、参数 `mcp` 和账号环境变量。

首次接入后在客户端调用 `sync_status` 核对各模块同步时间。配套 Skill、账号绑定、分级授权与卸载回滚步骤详见 **[AI Agent 部署指南](AGENTS.md)**，定时同步及早晚简报详见 **[自动化配置示例](integrations/codex/automations.md)**。

### 4. Linux / WSL（x86_64）

前往 [Releases](https://github.com/Tak1naa/BJTU_MCP/releases/latest) 下载对应安装包与 `SHA256SUMS.txt`，在下载目录执行 `sha256sum -c SHA256SUMS.txt --ignore-missing`，确认所选文件显示 OK 后按发行版任选一种安装方式。

```bash
# Ubuntu / Debian / Linux Mint
sudo apt install ./bjtu-mcp_1.1.2_amd64.deb

# Fedora / RHEL 系列
sudo dnf install ./bjtu-mcp-1.1.2-1.x86_64.rpm

# 通用 Linux / WSL（无需 root 权限）
mkdir -p "$HOME/.local/opt/bjtu-mcp"
tar -xzf bjtu-mcp-1.1.2-linux-x86_64.tar.gz -C "$HOME/.local/opt/bjtu-mcp"
"$HOME/.local/opt/bjtu-mcp/campus" --version
```

系统包安装至 `/usr/bin/campus`，与轻量版 `campus-bjtu` 占用同一路径。已安装轻量版且需并存的同学请选用通用压缩包并指定程序绝对路径。两个版本默认共用 `~/.local/share/campus-portal` 与 `~/.config/campus-portal`，修改前请备份。

```bash
# 在本人交互式 Bash 终端执行。便携版请改用下方注释中的路径
exe=/usr/bin/campus
# exe="$HOME/.local/opt/bjtu-mcp/campus"
"$exe" -q config set homework.legacy_http off
"$exe" -q config set courseware.legacy_http off
read -rp '本人学号: ' CAMPUS_AGENT_ACCOUNT
export CAMPUS_AGENT_ACCOUNT
"$exe" --json auth login --user "$CAMPUS_AGENT_ACCOUNT" --no-remember --no-shortcut
"$exe" agent init
"$exe" agent refresh
```

将 [Linux 配置示例](integrations/codex/config.linux.toml) 合并至 `~/.codex/config.toml`，按实际安装位置填写 `command` 绝对路径（不使用 `~`），从同一终端启动 Codex。桌面提醒需图形会话与 `notify-send`，登录会话保存默认依赖系统密钥服务。WSL 或纯 SSH 环境请先核对密钥服务可用性。

---

## 界面预览与工作台快捷键

<p align="center">
  <img src="docs/images/cli-terminal-preview.png" alt="BJTUselfService-Lite 作业与课表终端预览截图" width="88%" />
</p>

直接运行 `campus`（或离线模式 `campus tui --offline`）进入全屏工作台，共 10 个核心标签页（`1` 课表 / `2` 作业 / `3` 成绩 / `4` 考试 / `5` 教室 / `6` 邮箱 / `7` 学年历 / `8` 课件 / `9` 同步 / `0` 物理在线）

| 按键 | 作用 |
| --- | --- |
| `1`-`0` / `Tab` / `<-` `->` | 切换 10 个功能标签页（课表、作业、成绩、考试、教室、邮箱、学年历、课件、同步、物理在线） |
| `↑` `↓` / `j` `k` / `Enter` | 上下选择条目，按 `Enter` 查看完整详情弹窗（弹窗内支持 `j`/`k`/`Home`/`End` 滚动与 `d` 直接下载，`Esc` 关闭） |
| `l` | 交互式登录 / 切换账号（在「物理在线」页按 `l` 直接登录物理在线独立账号，其它页登录 MIS 并自动全量同步） |
| `r` | 后台刷新当前标签页（在「同步」页按 `r` 同步全部页面） |
| `d` | 下载当前选中项附件或课件（作业、物理在线、邮箱与课件统一默认保存至系统「下载」文件夹） |
| `u` | 在「作业」页交互式上传提交作业（支持直接拖入多个文件与填写说明，按平台规则覆盖提交） |
| `U` | 检查并从 GitHub Releases 拉取后续版本更新 |
| `v` / `p` `a` / `b` `B` / `+` `-` / `[` `]` | 课表切换周网格（`v`）、教室切换学活琴房（`p`）/全部场地（`a`）、换楼（`b`/`B`）、切周次或日期（`+`/`=`/`-`）、窄屏横向滚动（`[`/`]`） |
| `/` / `Esc` | `/` 当前页面实时过滤。`Esc` 依次清空筛选或退出子视图，不误退主界面 |
| `F9` | 查看当前 MCP 绑定账号的本地通知中心（需初始化并开放 `notify` 权限） |
| `q` / `Ctrl+C` | 退出工作台 |

---

## 日常高频命令

在 `campus.exe` 所在目录打开 PowerShell，完整子命令参数可通过 `.\campus.exe --help` 查看。

```powershell
# 1. 离线查询（直接读取本地缓存）
.\campus.exe schedule today --offline
.\campus.exe schedule week --grid --offline
.\campus.exe homework --offline
.\campus.exe mail --offline
.\campus.exe grades gpa --offline

# 2. 本地助理初始化与按权限同步（需设置 CAMPUS_AGENT_ACCOUNT）
.\campus.exe agent init
.\campus.exe agent refresh

# 3. 查看本地通知与执行单次提醒检查（需 notify 权限，桌面发送另需 desktop）
.\campus.exe agent inbox
.\campus.exe agent tick

# 4. 启动 MCP 服务端（由客户端接管标准输入输出）
.\campus.exe mcp
```

---

## 工作原理与架构隔离

```mermaid
flowchart LR
  BJTU["校内服务接口"] -->|按权限同步| Sync["campus agent refresh"]
  Sync --> DB[("本地 SQLite")]
  DB --> Service["campus-service 账号与权限校验"]
  Service --> MCP["campus mcp"]
  MCP <-->|stdio| Client["Codex / 通用 MCP 客户端"]
  Service --> Tick["campus agent tick"]
  Tick --> Desktop["Windows 桌面通知"]
```

- **账号与模块隔离**：`CAMPUS_AGENT_ACCOUNT` 指定本机已登录学号，`CAMPUS_AGENT_ALLOW` 默认值为 `schedule,exams,homework,status`，显式设置时整表替换。计划、记忆、邮件、成绩与通知等功能均须单独授权。
- **本地读写与校内操作隔离**：MCP 端仅查询校内同步数据，计划、偏好与提醒写入本机数据库。作业提交、物理在线上传等操作保留在原 CLI / TUI 端，未开放为 MCP 工具。
- **学业数据与历史资料隔离**：学业核对优先调用 `academic_status`，仅使用本人确认的当届正式培养方案及有效成绩。历年方案、历史邮件与对话记录不得用于推断当前培养要求或毕业进度。

---

## 安全、隐私与合规声明

1. **非官方独立客户端声明**：本项目为面向北京交通大学校内服务接口构建的开源工具，与北京交通大学官方或任何第三方服务商无隶属、授权或背书关系。
2. **本地缓存与最小授权**：标准便携版使用普通 SQLite，数据库未整体加密。请妥善保管本地数据目录，按需开放客户端及通知渠道权限，切勿公开上传数据库、登录输出与真实邮件。
3. **合法合规使用约定**：仅限本人合法持有的校园账号使用。请勿用于未授权访问、高频压测校方服务器或其他违反校园管理规定的用途。涉及隐私泄露或安全漏洞请按 [安全策略](SECURITY.md) 私密反馈。

---

## 从源码构建与本地检查

Rust 工作区位于仓库根目录（需稳定版 Rust 工具链、MSVC C++ 生成工具与 Windows SDK，打包脚本使用 Python 3.13）。

```powershell
# 1. 代码格式、Clippy 与全部工作区单测 / 集成测试
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace

# 2. Windows x64 发布构建与便携包生成
cargo build --locked --release -p campus-cli
python -X utf8 scripts/package-windows.py target/release/campus.exe
```

完整构建步骤、MCP 协议测试与提交规范请参阅 **[贡献指南 (`CONTRIBUTING.md`)](CONTRIBUTING.md)**，版本变更详见 **[更新日志 (`CHANGELOG.md`)](CHANGELOG.md)**。

---

## 致谢

本项目源自北京交通大学校园自助服务开源社区长期以来的探索与接口积累，谨向 [HFDLYS/BJTUselfService](https://github.com/HFDLYS/BJTUselfService)、[BJTUselfServiceAIO](https://github.com/optsimauth/BJTUselfServiceAIO) 与 [BJTUselfService-KMP-Refreshed](https://github.com/JasonZhang1225/BJTUselfService-KMP-Refreshed) 各位先驱与贡献者致谢。原 Kotlin Multiplatform 历史代码已冻结保存在轻量版仓库只读标签 [`archive/kmp-upstream`](https://github.com/Tak1naa/BJTUselfService-Lite/tree/archive/kmp-upstream)。
