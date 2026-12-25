# 贡献指南 (Contributing)

感谢你对 **交大自由行 MCP** 的关注与支持！哪怕只是补充一条 Windows 安装时遇到的提示，也可能帮到下一位同学。

## 一、快速环境准备

请安装稳定版 Rust、MSVC C++ 生成工具、Windows SDK 和 Python 3.13。仓库根目录就是 Cargo 工作区，默认包含 MCP 功能。

```powershell
rustup component add rustfmt clippy
cargo build --locked -p campus-cli
.\target\debug\campus.exe --version
```

## 二、从哪里改起？

| 目录 | 负责内容 |
| :--- | :--- |
| `crates/campus-core`、`campus-net` | 数据解析与校园接口 |
| `crates/campus-db`、`campus-sync` | 本地存储与同步 |
| `crates/campus-service`、`campus-mcp` | 权限、计划、学业规则与工具协议 |
| `crates/campus-cli` | 命令行、工作台和桌面提醒 |
| `integrations`、`packaging/windows` | 客户端示例、可选组件与便携包资源 |

新增工具请同时检查权限白名单、参数校验、账号隔离、返回内容和技能说明。测试页面请用虚构数据重建。不要复制真实网页、成绩单、邮件、会话字段或培养方案。

## 三、提交前自测

```powershell
cargo fmt --all --check
cargo clippy --locked --workspace --all-targets -- -D warnings
cargo test --locked --workspace
cargo build --locked --release -p campus-cli
python -X utf8 scripts/package-windows.py target/release/campus.exe
Expand-Archive artifacts/packages/*.zip -DestinationPath '校园 MCP'
python -X utf8 scripts/agent-smoke.py '.\校园 MCP\campus.exe'
```

请在空目录解压。协议测试用临时数据库和虚构账号，无需学校密码。发布时请核对 ZIP 清单、版本号和 SHA256SUMS.txt，标签格式为 `cli-v主版本.次版本.修订号`。

## 四、提交 Pull Request

从 main 新建分支，每次集中解决一个问题。请说明原有表现、改动理由、验证命令和未覆盖的平台。界面修改可附脱敏截图。涉及安全漏洞时，请改走[私密反馈渠道](SECURITY.md)。
