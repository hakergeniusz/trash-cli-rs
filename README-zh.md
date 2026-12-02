# trash-cli-rs（分支）

[English](./README.md)

一个与 `rm` 命令行兼容的工具：默认将文件**移动到系统回收站**，以便误删后可恢复。
唯一的例外是系统临时目录（`/tmp`）：其中的文件默认**永久删除**，因为把临时文件放进回收站只会白白占用回收站空间。

本项目是 [belingud/trash-cli-rs](https://github.com/belingud/trash-cli-rs) 的分支。
上游刻意**忽略** `rm` 参数；本分支实现了这些参数的真实语义（强制、交互、详细、递归、目录处理、根目录保护），同时保留“默认移到回收站”的安全模型。

本工具还可以管理回收站本身：列出回收站中的文件、还原、单独删除以及清空回收站。

## 安装

```bash
cargo install --git https://github.com/hakergeniusz/trash-cli-rs.git
```

从源代码安装：

```bash
git clone https://github.com/hakergeniusz/trash-cli-rs.git
cd trash-cli-rs
cargo install --path .
```

## 用法

```bash
trash [选项]... <文件>...
trash --help
trash --version
```

```bash
trash file1.txt file2.txt          # 两个文件都移入回收站
trash -rf build                    # 整个目录树移入回收站
trash /tmp/scratch.tmp             # 永久删除
trash --trash-tmp /tmp/scratch.tmp # 改为移入回收站
trash -- -rf                       # 删除名为 "-rf" 的文件
```

```bash
trash --list                        # 查看回收站里有什么
trash --restore report.txt          # 把误删的文件还原回来
trash --remove '*.log'              # 永久删除匹配的条目
trash --empty                       # 清空回收站（需要输入 y 确认）
```

## 主要选项

| 选项 | 含义 |
| ---- | ---- |
| `-f`, `--force` | 忽略不存在的操作数、不提示；后面的 `-i`/`-I` 仍然优先。 |
| `-i` | 每次删除前询问。 |
| `-I` | 递归删除或操作数超过 3 个时只询问一次。 |
| `--interactive[=WHEN]` | `never`、`once`（`-I`）、`always`（`-i`）。 |
| `-r`, `-R`, `--recursive` | 允许递归删除目录。 |
| `-d`, `--dir` | 允许删除空目录。 |
| `-v`, `--verbose` | 输出 `trashed '<路径>'` 或 `removed '<路径>'`。 |
| `--preserve-root` | 拒绝删除 `/` 或 `/tmp` 根目录（默认）。 |
| `--no-preserve-root` | 允许删除。 |
| `--trash-tmp` | **本分支选项：** `/tmp` 中的文件也移入回收站。 |
| `--` | 其后的参数一律视为字面文件名。 |

未知的参数（如 `-W`）会被当作字面操作数，因此拼写错误不会悄悄丢弃真正的文件名。
与 `rm` 一样，名称以 `-` 开头的文件请使用 `--` 或显式路径。

## 回收站管理

除了删除文件，本工具还可以管理回收站中已有的内容：

| 模式 | 含义 |
| ---- | ---- |
| `--list` | 列出回收站中的条目，包含删除时间和原始路径。 |
| `--restore <匹配模式>...` | 把匹配的条目还原到原始位置。 |
| `--remove <匹配模式>...` | 永久删除匹配的条目。 |
| `--empty` | 永久删除回收站中的全部内容。 |
| `--trash-dir <目录>` | 只管理指定的回收站目录。 |

匹配模式可以是路径、路径前缀、文件名，或带 `*`、`?` 的通配符。
模式会同时与原始路径和文件名比对，因此 `trash --restore report.txt` 能找到
`~/docs/report.txt`，而 `trash --restore '*.log'` 能找到所有被删的日志文件。

破坏性操作的安全规则：

- `--remove` 删除前会在终端上询问确认；`--force` 可跳过询问。
- `--empty` 必须在交互式终端上输入 `y` 才会执行，标准输入不是终端时直接拒绝，
  因此脚本不会意外清空回收站。
- 还原时不会覆盖已存在的文件，遇到同名文件只会报告冲突。
- 管理模式只操作回收站本身，不会碰回收站之外的文件。

不加 `--trash-dir` 时会管理当前用户能访问的所有回收站目录，包括其他文件系统上的
挂载点本地回收站。若只想操作主回收站，请使用
`--trash-dir ~/.local/share/Trash`。

列出、还原和清除需要能够枚举回收站，Linux 上是 FreeDesktop 回收站，Windows 上是
回收站（Recycle Bin）。在 macOS 上这些命令会提示不支持管理回收站。

## 行为

每个操作数按以下规则选择后端：

- **临时目录之外：** 使用 `trash::delete` 移入平台回收站，可恢复。
- **临时目录之内：** 使用 `remove_file` / `remove_dir_all` 立即删除。

交互提示、强制、详细输出和根目录保护对两种后端都生效。详见
[docs/rm-option-compatibility.md](docs/rm-option-compatibility.md) 与
[docs/tmp-behavior.md](docs/tmp-behavior.md)。

## 许可证

MIT
