# 贡献指南 (Contributing)

感谢你对 **交大自由行（BJTU Self Service）** 的关注与支持！
本仓库主分支维护基于 Rust 构建的校园服务终端 & TUI 客户端与本地 MCP 服务端「交大自由行 MCP」（`campus`），默认启用 `full`、`keyring` 与 `media` 功能，当前提供 Linux x86_64 与 Windows x64 安装包（原 CLI / TUI 客户端详见 [BJTUselfService-Lite](https://github.com/Tak1naa/BJTUselfService-Lite)）。

---

## 一、快速环境准备（Rust CLI / MCP）

1. 安装最新稳定版 Rust 工具链（包含 `rustfmt` 与 `clippy`）
   ```sh
   rustup component add rustfmt clippy
   ```
2. Windows x64 安装 Visual Studio C++ 生成工具（勾选「使用 C++ 的桌面开发」与 Windows SDK），使用 `x86_64-pc-windows-msvc` 工具链。
3. 安装 Python 3.13（用于 Windows 绿色压缩包生成与 MCP 协议集成测试）。日常使用 `campus.exe` 无需安装 Python，选装历史通知索引的依赖详见 [integrations/memu/README.md](integrations/memu/README.md)。

---

## 二、构建与运行测试

所有 CLI 命令均在仓库根目录下执行（以下以 Windows PowerShell 为例）。

```powershell
# 1. 代码格式化与严格静态检查
cargo fmt --all -- --check
cargo clippy --locked --workspace --all-targets -- -D warnings

# 2. 工作区全部单元测试与集成测试（均基于合成数据与 wiremock，不依赖真实账号）
cargo test --locked --workspace

# 3. 本地 MCP 协议集成测试（临时 SQLite 数据库与虚构账号）
cargo build --locked -p campus-cli
python -X utf8 scripts/agent-smoke.py target/debug/campus.exe
```

### Windows x64 发布构建与体积门禁

`campus` 二进制与绿色压缩包均由 `scripts/package-windows.py` 检查体积（单项要求 **`<= 20,000,000 Bytes`**），打包前核对 PE 文件头与 x86-64 架构，打包后逐项检查 ZIP 完整性并生成 `SHA256SUMS.txt`。

```powershell
# 1. 原生 Release 构建与 Windows 绿色压缩包生成
cargo build --locked --release -p campus-cli
python -X utf8 scripts/package-windows.py target/release/campus.exe

# 2. 解压至含中文及空格的空目录，复测发布包内的 campus.exe
Expand-Archive artifacts/packages/*.zip -DestinationPath '校园 MCP'
& '.\校园 MCP\campus.exe' --version
python -X utf8 scripts/agent-smoke.py '.\校园 MCP\campus.exe'
```

发布产物位于 `artifacts/packages/`。新增配套文件须同步维护打包白名单，严禁将本机数据库、登录配置、真实邮件、模型文件及个人培养方案打入发布包。

### Linux x86_64 静态发布构建与打包

安装 Rust 稳定版、Python 3.11+、musl-tools、binutils、dpkg、rpm 与 cpio 后在仓库根目录执行。

```bash
rustup target add x86_64-unknown-linux-musl
cargo build --locked --release --target x86_64-unknown-linux-musl -p campus-cli
python3 scripts/package-linux.py target/x86_64-unknown-linux-musl/release/campus --output artifacts/linux
bash scripts/test-linux.sh artifacts/linux
```

### 工作区 Crate 划分

- **核心解析与网络请求**（`campus-core` / `campus-net`）：校内页面解析、统一身份认证、各业务接口及更新检查。
- **本地存储与数据同步**（`campus-db` / `campus-sync`）：SQLite 存储、系统钥匙串、账号会话及分模块同步。
- **业务逻辑与 MCP 协议**（`campus-service` / `campus-mcp`）：账号授权、日程冲突检测、学业核对、通知中心与 `stdio` 工具注册。
- **命令行与全屏工作台**（`campus-cli`）：CLI 参数解析、TUI 交互、本地任务调度入口与平台适配。

---

## 三、报告问题（Bug Report / 功能建议）

提交 Issue 前请先
1. 运行 `campus --version` 与 `campus sync status`（或 `campus cache info`）确认当前版本与同步状态。
2. **严禁上传任何隐私或敏感信息**：提交截图、日志或报错前，务必移除学号、姓名、密码、`Cookie`、`sessionId`、票据链接与真实成绩截图。
3. 清晰描述
   - 操作系统与终端环境（如 Windows 11 PowerShell、Ubuntu 24.04、macOS Sequoia）
   - 复现步骤与预期/实际输出
   - 是否处于校园网或学校 VPN 环境
   - 涉及 MCP 时请注明客户端版本、已开放的模块名称与出错的工具名（请勿上传完整配置文件）

---

## 四、提交 Pull Request 规范

1. **安全与隐私边界**
   - 绝不记录、打印或上传用户账号、密码、`Cookie`、`sessionId` 等凭据。
   - 不得引入静默 TLS 降级或全局禁用证书校验。任何学校域名兼容改动须先分析原因并在最小白名单内隔离。
   - 离线命令与 TUI 启动应避免不必要地阻塞或拉起无关重量级依赖。
2. **依赖与体积**：新增任何第三方依赖前，请先评估 Windows 二进制体积影响，并通过 `scripts/package-windows.py` 确认未超出体积门禁。
3. **测试与提交**
   - 新增解析或行为变更须附带可离线复现的单元测试或集成测试（位于 `crates/*/tests/` 或模块内 `#[cfg(test)]`）。
   - 新增 MCP 工具须同时检查权限过滤、跨账号隔离、参数校验与错误返回，并同步维护 `scripts/agent-smoke.py` 及配套 Skill。
   - 确保 GitHub Actions 工作流 `.github/workflows/windows.yml` 中的所有检查全部通过。
