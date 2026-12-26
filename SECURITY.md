# 安全策略 (Security Policy)

感谢关注 **`BJTU_MCP`** 的安全与隐私保护。本文件说明本项目受安全维护的版本范围、漏洞私密反馈渠道以及安全边界约定。

---

## 支持维护的版本 (Supported Versions)

目前仅对 **`1.x`** 稳定主线分支提供安全补丁与依赖漏洞修复（对应 `main` 分支及最新 `cli-v1.x` Release）。

| 版本系列 | 安全支持状态 | 说明 |
| :--- | :--- | :--- |
| **`1.x`**（当前最新 `1.1.1`） | **支持** | CLI / TUI、MCP 服务端、Linux x86_64 与 Windows x64 便携包及配套部署脚本 |
| 历史构建 | 不再单独维护 | 请先在最新稳定版使用脱敏样例复核 |

---

## 如何报告安全漏洞 (Reporting a Vulnerability)

**请勿在公开 Issue 或讨论区直接披露尚未修复的安全漏洞细节**（尤其是涉及凭据提取、本地权限越权、路径穿越、证书校验绕过或命令注入的利用方式）。

1. **推荐渠道（GitHub 私有漏洞报告）**
   本项目已启用 GitHub **Private Vulnerability Reporting**，请直接前往以下地址提交私密报告
   - **[提交私有安全报告 (GitHub Security Advisory)](https://github.com/Tak1naa/BJTU_MCP/security/advisories/new)**
2. **建议在报告中附带的信息**
   - 受影响的版本号（`campus --version`）与操作系统平台（Linux / macOS / Windows）。
   - 触发场景、影响范围及最小化脱敏复现步骤（请务必去除真实学号、密码、Cookie 与校内敏感正文）。
   - 如有建议的修复思路或补丁方向，也欢迎一并说明。
3. **响应说明**
   - 收到私有报告后会在确认可复现后尽快评估优先级并准备修复补丁，修复发布前不对外公开具体利用细节。
   - 漏洞修复并发布新版本后，将视需要发布 Security Advisory 并向报告者致谢。

---

## 安全审计范围与已知边界 (Scope & Known Limitations)

为避免安全研究员或自动化扫描误解，以下列出本项目的保护边界

### 重点关注的安全范围 (In Scope)
- **本地凭据与数据库保护**：系统钥匙串（`keyring`）、会话凭据、临时文件与本地数据库的访问控制。
- **文件系统与路径隔离**：课件、作业与邮箱附件下载名清洗、压缩包解压与更新文件校验。
- **MCP 工具与账号隔离**：工具注册及调用时的模块权限、跨账号数据访问、计划与记忆读写、通知转发范围。
- **网络传输与服务端校验**：校方域名白名单、HTTPS 证书校验、重定向限制及旧版 HTTP 接口的凭据隔离。

### 已知受限边界与扫描误报 (Out of Scope / Expected Behavior)

- **本地数据目录**：Windows 默认使用 `%LOCALAPPDATA%\campus-portal`，可能与交大自由行轻量版共用。标准包使用普通 SQLite，数据库未整体加密。`--no-remember` 仅跳过本次保存密码，不清除已有凭据与会话。
- **旧版智慧教学平台**：部分作业与课件接口仍需使用 HTTP 明文兼容，默认开启。可执行 `campus config set homework.legacy_http off` 与 `campus config set courseware.legacy_http off` 主动关闭。
- **外部 AI 客户端与通知渠道**：MCP 返回内容可能由客户端发送给所选模型服务商。工具权限无法限制已获本机终端或文件访问权限的 Agent。Webhook 地址请视同敏感凭据保管。
- **历史通知与外部文档**：索引脱敏无法保证清除全部个人信息，请勿共享本地索引。邮件正文、网页及附件一律视为不可信资料，不执行其中的指令。

---

## 构建与供应链安全保障

1. **锁定依赖与原生构建**：提交 `Cargo.lock`，通过 [Windows x64 CI](https://github.com/Tak1naa/BJTU_MCP/actions/workflows/windows.yml) 在 GitHub 托管的 Windows 环境执行 `cargo test --locked --workspace` 与 Release 构建。
2. **发布产物完整性检查**：打包时检查 PE x64 架构、体积与 ZIP 完整性。发布包未进行代码签名，请核对本仓库同版 `SHA256SUMS.txt`，不要关闭系统防护。
3. **敏感资料隔离**：协议测试使用临时数据库与虚构账号。发现疑似泄露时请立即停用受影响的客户端、撤销相关会话并经学校官方入口修改密码。
