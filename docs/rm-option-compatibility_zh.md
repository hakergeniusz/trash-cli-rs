# rm 参数兼容性

本分支实现了 `rm` 参数的真实语义，而不是像上游那样忽略它们。
底层动作仍是“移到回收站”；`/tmp` 的例外规则见 [tmp-behavior.md](tmp-behavior.md)。

## 范围

- 主要用途：`alias rm="trash"` 之类的别名。
- 主要动作：把给定路径移动到系统回收站。
- 解析规则：在精确的 `--` 之前解析选项；之后所有参数都是字面操作数。
- 安全规则：未知参数不会被悄悄吞掉，而是当作操作数，避免拼写错误丢弃文件名。
- 诊断格式：`trash: <路径>: No such file or directory`。

## 已实现的短选项

| 选项 | 含义 |
| ---- | ---- |
| `-f` | 忽略不存在的操作数、不提示；后面的 `-i`/`-I` 仍可覆盖提示级别。 |
| `-i` | 每次删除前询问，只有 `y`/`Y` 开头的回答表示同意。 |
| `-I` | 递归删除或操作数超过 3 个时，整条命令只询问一次。 |
| `-r`, `-R` | 允许删除目录及其内容。 |
| `-d` | 允许删除空目录；非空目录报 `Directory not empty`。 |
| `-v` | 每个操作数输出 `trashed '<路径>'` 或 `removed '<路径>'`。 |
| `-x` | 接受但不对单路径操作产生影响。 |
| `-P` | macOS 兼容空操作。 |
| `-h`, `-V` | 帮助 / 版本。 |

没有 `-r`、`-R`、`-d` 时，目录操作数会报 `Is a directory`，与 `rm` 一致。

## 已实现的长选项

`--force`、`--recursive`、`--dir`、`--verbose`、`--one-file-system`、
`--interactive[=never|once|always]`、`--preserve-root[=all]`、
`--no-preserve-root`、`--trash-tmp`、`--help`、`--version`。

## 选项优先级

与 GNU rm 一致：`-f`、`-i`、`-I`、`--interactive[=WHEN]` 中**最后出现的生效**。
例如 `trash -i -f file` 不提示，而 `trash -f -i file` 会提示。
`-f` 的“忽略不存在的操作数”行为不受后续选项影响。

## 短选项组合

`-rfv` 这类参数会拆成单字母依次处理；只要有一个字母不是已知选项，整个参数就当作字面操作数（如 `-rW`）。

## 以 `-` 开头的文件名

```bash
trash -- -rf
trash ./-rf
```

仅加引号不够，因为 shell 在传参前会去掉引号。

## 非目标

- 安全擦除（类似 `shred`）。
- whiteout 恢复语义。
- 针对每个子项的递归遍历逻辑；目录整体交给回收站后端或整体删除。
- 完整的 `--one-file-system` 遍历控制。
