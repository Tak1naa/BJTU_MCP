# 可选组件 · 历史校园通知

仅在有权使用 [memu](https://memu.bjtu.top/) 资料并获得本人明确授权后启用。安装包不含邮件、口令、模型或索引。仅查询课表和考试无需安装此组件。

Windows 需 Python 3.13（含 py 启动器）和 curl.exe。在本目录打开 PowerShell。第一步下载依赖和校验过的模型，第二步由本人交互输入站点口令，下载历史资料并在本机生成向量。请遵守站点使用约定，避免重复下载。

```powershell
.\setup.ps1
$base = if ($env:XDG_DATA_HOME) { $env:XDG_DATA_HOME } else { $env:LOCALAPPDATA }
& "$base\campus-portal\memu\.venv\Scripts\python.exe" -X utf8 .\load.py
```

索引位于 `campus-portal\memu\history.sqlite3`，脱敏无法保证清除所有个人信息。不要共享该目录。将 `memu` 追加到原权限列表后重启客户端，再调用 `memu_search`。回答请附发信日期。不要用历史邮件判断当前政策、个人成绩或截止日期。停用时撤回该权限。
