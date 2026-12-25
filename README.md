<div align="center">
  <img src="docs/images/cli-icon.png" width="108" alt="交大自由行">
  <h1>交大自由行 MCP</h1>
  <p><strong>BJTU MCP（campus）</strong> · 把课表、作业和考试安排接到你常用的 AI 助手里。</p>
  <a href="https://github.com/Tak1naa/BJTU_MCP/releases/latest"><img src="https://img.shields.io/github/v/release/Tak1naa/BJTU_MCP?label=Release&color=1a73e8" alt="GitHub Release"></a>
  <a href="https://github.com/Tak1naa/BJTU_MCP/stargazers"><img src="https://img.shields.io/github/stars/Tak1naa/BJTU_MCP?logo=github" alt="Stars"></a>
  <a href="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/windows.yml"><img src="https://github.com/Tak1naa/BJTU_MCP/actions/workflows/windows.yml/badge.svg" alt="Windows x64"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-green" alt="MIT"></a>
  <p><a href="https://github.com/Tak1naa/BJTU_MCP/releases/latest">下载 Windows 便携版</a> · <a href="AGENTS.md">给 AI Agent 的部署指南</a> · <a href="CHANGELOG.md">更新日志</a></p>
</div>

## 作者说明

“周四下午没课，离下一场考试还有几天？能不能把这周的作业和复习一起排一下？”

做这个版本的初衷，就是想少翻几次教务系统，也少给 AI 手抄几遍课表。喜欢自己查的同学依然可以打开熟悉的交大自由行终端界面。平时用 Codex 的同学，接好 MCP 后直接在对话里问就行。

本项目由同学独立维护，与北京交通大学官方无隶属关系。课程调整、考试安排及毕业审核请以学校最新通知和教务系统为准。如果帮到了你，欢迎点亮 Star！

## 目录

- [这是什么？](#这是什么)
- [普通用户安装教程](#普通用户安装教程)
- [日常高频命令](#日常高频命令)
- [常见问题](#常见问题)
- [参与开发](#参与开发)

## 这是什么？

基于 [交大自由行轻量版](https://github.com/Tak1naa/BJTUselfService-Lite) 的独立版本。一个 `campus.exe` 包含命令行、全屏工作台和本地 MCP 服务。你选择的 AI 客户端负责理解问题和安排计划，程序本身无需填写大模型 API Key。

| 想做的事 | 可以这样问 | 需要的权限 |
| :--- | :--- | :--- |
| 看课表和考试 | 明天下午有课吗？下次考试在哪儿？ | 默认开放 |
| 查作业 | 列出最近要交的作业，标出没有核实的状态。 | 默认开放 |
| 排复习计划 | 晚上十一点前结束，先把和课表冲突的时段排除。 | 另开 `planner` |
| 记住偏好 | 记住我周三晚上要去社团，月底失效。 | 另开 `memory` |
| 核对学分 | 按我这一届的正式方案查还缺哪些必修课。 | 另开 `academic,grades`，需绑定方案 |
| 查历史通知 | 过去几年四六级报名通知一般什么时候发？ | 另开 `memu` 并自建本地索引 |

MCP 读取本地缓存，授权后可写入本机计划、记忆和提醒。它没有提交作业、发邮件或改选课的工具。手动 CLI 和工作台保留了上游的其他操作，请独立核对。客户端可能把查询结果发给模型服务商，请按需授权。

## 普通用户安装教程

### 一、下载与解压

前往 [Releases](https://github.com/Tak1naa/BJTU_MCP/releases/latest)，下载 `bjtu-mcp-1.1.0-windows-x64.zip` 和 `SHA256SUMS.txt`。选择 Windows 10 / 11 的 x64 电脑，使用 PowerShell 在下载目录核对哈希。

```powershell
Get-FileHash .\bjtu-mcp-1.1.0-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

两行中的 64 位哈希应当一致，大小写不限。解压到自己的固定目录，例如 `D:\Apps\BJTU_MCP`。无需管理员权限、Rust 或 Python。只想使用工作台的同学可以双击 `campus.exe`，首次登录向导可能保存密码并全量同步。希望限制同步范围请按下面的步骤操作。

### 二、本人登录

在解压目录打开 PowerShell。下面两条配置会关闭旧版作业和课件的明文 HTTP 兼容，部分老接口可能无法使用。已安装 Lite 的同学请注意，两个版本默认共用 `%LOCALAPPDATA%\campus-portal` 下的配置与数据。修改前请先备份。

```powershell
.\campus.exe -q config set homework.legacy_http off
.\campus.exe -q config set courseware.legacy_http off
$env:CAMPUS_AGENT_ACCOUNT = Read-Host '请输入本人学号'
.\campus.exe --json auth login --user $env:CAMPUS_AGENT_ACCOUNT --no-remember --no-shortcut
```

密码和验证码请在本人电脑上输入，密码不回显是正常现象。`--json` 用于跳过首次全量同步。`--no-remember` 仅控制本次新增保存，已有密码和登录会话不会因此清除。请勿把登录输出发给 AI。

### 三、初始化与接入 Codex

登录成功后，在同一个窗口依次运行。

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

在这个 PowerShell 窗口启动 `codex`。用桌面版时，请在 Windows 的“用户环境变量”里设置 `CAMPUS_AGENT_ACCOUNT` 为本人学号，再完全退出并重启客户端。其他 stdio 客户端同样填写程序绝对路径、参数 `mcp` 和账号环境变量。

可以先问“请调用 campus 的 sync_status，告诉我哪些数据需要更新”。想让助手帮你操作，请把 [部署指南](AGENTS.md) 交给它。推荐同时安装 [campus-assistant](integrations/codex/campus-assistant/SKILL.md)，让助手知道缺少培养方案时该先向你索要哪些材料。

## 日常高频命令

| PowerShell 命令 | 用途 |
| :--- | :--- |
| `.\campus.exe tui` | 打开全屏工作台 |
| `.\campus.exe --offline schedule week --grid` | 离线查看本周课表 |
| `.\campus.exe agent refresh` | 按当前权限更新本地缓存 |
| `.\campus.exe agent inbox` | 查看通知中心，需 `notify` |
| `.\campus.exe agent tick` | 执行一次提醒规则，桌面发送另需 `desktop` |
| `.\campus.exe --help` | 查看完整命令 |

## 常见问题

**窗口没有输出，是卡住了吗？** `campus.exe mcp` 会等待客户端发送协议请求。日常使用由客户端启动它，无需自己开一个服务窗口。

**为什么查不到今天的作业？** 检查登录是否过期、同步时间和各项错误。旧平台可能只提供 HTTP，无法确认时请直接到教学平台核对。空缓存不能证明没有作业。

**关掉电脑还会提醒吗？** 本地任务需要设备开机。桌面通知还需要当前用户已登录且系统允许显示通知。安装包不会自动注册后台任务，详见[自动化示例](integrations/codex/automations.md)。

**每年培养方案不同怎么办？** 先核对本人入学年级、专业方向与修订版。缺少当届正式方案时请提供教务详情链接或原件。历史邮件和往年方案只能作背景资料，不用于计算本人毕业进度。

## 参与开发

欢迎阅读[贡献指南](CONTRIBUTING.md)并提交脱敏的复现步骤。涉及账号或数据泄露请按[安全策略](SECURITY.md)私下反馈。

## 版权、许可证与署名

本项目采用 [MIT License](LICENSE)。感谢 [BJTUselfService](https://github.com/HFDLYS/BJTUselfService)、[BJTUselfServiceAIO](https://github.com/optsimauth/BJTUselfServiceAIO)、[BJTUselfService-KMP-Refreshed](https://github.com/JasonZhang1225/BJTUselfService-KMP-Refreshed) 和 [BJTUselfService-Lite](https://github.com/Tak1naa/BJTUselfService-Lite) 的作者与贡献者。二次分发请保留版权声明及许可文本，也欢迎注明项目出处。
