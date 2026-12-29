# trash-cli

[English](./README.md)

一个兼容 `rm` 常用选项的命令行工具。普通文件会移入 FreeDesktop 回收站，
临时目录中的文件默认永久删除。可用 `--trash-tmp` 请求将临时文件也移入回收站。

本版本使用 Blood 编写，已验证平台为 Linux x86-64；arm64 原生 CI 和发布任务已配置，
但尚未获得 GitHub 成功运行结果。程序通过系统中的 `gio` 命令移入回收站。

## 需求

- Linux x86-64（已验证）；arm64 等待 CI 验证
- Blood 0.0.26
- `PATH` 中可用的 GLib/GIO `gio` 命令

## 构建和安装

在仓库的 `blood/` 目录运行：

```sh
blood check
blood test
blood lint
blood build -o dist/trash
install -Dm755 dist/trash "$HOME/.local/bin/trash"
```

生成的 Blood 程序仍需系统提供 `gio` 才能移入回收站。

## 用法

```sh
trash file1.txt file2.txt
trash -rf build
trash /tmp/scratch.tmp
trash --trash-tmp /tmp/keepable.tmp
trash -- --rf

trash --list
trash --restore report.txt
trash --remove '*.log'
trash --empty
```

`--remove` 永久删除条目前会询问；`--force` 跳过询问。`--empty` 需要交互式终端，
没有终端时会取消。还原时不会覆盖已有目标。

## 主要选项

| 选项 | 含义 |
| --- | --- |
| `-f`, `--force` | 忽略不存在的操作数，并关闭删除提示；后续 `-i` 或 `-I` 仍可开启提示。 |
| `-i` | 每个操作数都提示一次。 |
| `-I` | 递归删除或操作数超过三个时只提示一次。 |
| `--interactive[=WHEN]` | `never`、`once` 或 `always`。 |
| `-r`, `-R`, `--recursive` | 允许删除目录树。 |
| `-d`, `--dir` | 允许删除空目录。 |
| `-v`, `--verbose` | 输出 `trashed '<路径>'` 或 `removed '<路径>'`。 |
| `-x`, `--one-file-system` | 为兼容 `rm` 而接受。 |
| `-P` | 为 macOS/BSD 命令行兼容而接受的空操作。 |
| `--preserve-root` | 默认拒绝删除 `/` 和临时目录根目录。 |
| `--no-preserve-root` | 关闭根目录保护。 |
| `--trash-tmp` | 请求 GIO 将临时路径移入回收站。 |
| `--list` | 按时间从新到旧列出回收站条目。 |
| `--restore PATTERN...` | 还原匹配条目。 |
| `--remove PATTERN...` | 永久删除匹配条目。 |
| `--empty` | 确认后永久删除已发现的全部条目。 |
| `--trash-dir DIR` | 将管理操作限制在指定回收站目录。 |
| `--`、`-h`、`--help`、`-V`、`--version` | 停止解析选项或显示帮助/版本。 |

未知的短横线参数会保留为文件名。处理以 `-` 开头的文件名时，请使用 `--` 或
`./-rf` 这样的显式路径。

匹配模式会检查原始路径和文件名；普通路径也可匹配路径前缀。未指定
`--trash-dir` 时，会检查主目录回收站及从 `/proc/self/mounts` 发现的挂载点回收站。

## 行为和限制

- 临时目录之外的路径交给 `gio trash`。
- 临时目录内的路径会被解除链接；带 `-r` 时递归删除目录。
- 递归删除会操作符号链接本身，不会沿链接进入目标目录。
- 如果 GIO 无法为文件系统找到可用回收站，`--trash-tmp` 会失败。
- 目前只支持 UTF-8 路径；尚不支持 Unix 非 UTF-8 文件名。
- Windows 和 macOS 后端已实现，但在各自的原生 CI 成功前仍未验证；
  详见[平台差异](docs/platform-differences.md)。

更多说明见 [rm 选项兼容性](docs/rm-option-compatibility.md)、
[临时目录行为](docs/tmp-behavior.md) 和
[平台差异](docs/platform-differences.md)。

## 许可证

MIT
