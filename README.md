# trash-cli-rs (fork)

[中文](./README-zh.md)

An `rm`-compatible command-line tool: it **moves files to the system trash**
instead of deleting them, so mistakes are recoverable. The one exception is the
system temporary directory (`/tmp`): paths there are **permanently deleted by
default**, because trashing temporary files just fills the trash with data that
was already disposable.

This is a fork of [belingud/trash-cli-rs](https://github.com/belingud/trash-cli-rs).
Upstream deliberately *ignores* `rm` flags; this fork gives them their real
meaning (force, interactive, verbose, recursive, directory handling, root
protection) while keeping the "trash by default" safety model.

The tool also manages the trash itself: it can list the trashed items, restore
them, remove single entries and empty the trash.

## Installation

```bash
cargo install --git https://github.com/hakergeniusz/trash-cli-rs.git
```

From source:

```bash
git clone https://github.com/hakergeniusz/trash-cli-rs.git
cd trash-cli-rs
cargo install --path .
```

## Usage

```bash
trash [OPTION]... <file>...
trash --help
trash --version
```

```bash
trash file1.txt file2.txt          # both moved to trash
trash -rf build                    # directory tree moved to trash
trash /tmp/scratch.tmp             # permanently deleted
trash --trash-tmp /tmp/scratch.tmp # trash it instead of deleting it
trash -- -rf                       # trash a file literally named "-rf"
```

```bash
trash --list                        # what is in the trash right now
trash --restore report.txt          # bring a trashed file back
trash --remove '*.log'              # permanently delete matching entries
trash --empty                       # empty the whole trash (asks y/N)
```

## Options

| Option | Meaning |
| ------ | ------- |
| `-f`, `--force` | Ignore nonexistent operands; never prompt. A later `-i`/`-I` still wins. |
| `-i` | Prompt before every removal. |
| `-I` | Prompt once when removing recursively or more than three operands. |
| `--interactive[=WHEN]` | `never`, `once` (`-I`), or `always` (`-i`). |
| `-r`, `-R`, `--recursive` | Allow removing directories and their contents. |
| `-d`, `--dir` | Allow removing empty directories. |
| `-v`, `--verbose` | Print `trashed '<path>'` or `removed '<path>'` for each operand. |
| `-x`, `--one-file-system` | Accepted for compatibility; no effect for single paths. |
| `--preserve-root` | Refuse to remove `/` or the `/tmp` root (default). |
| `--no-preserve-root` | Allow it. |
| `--trash-tmp` | **Fork option:** trash files in `/tmp` too instead of deleting them. |
| `-P` | Accepted no-op for macOS/BSD compatibility. |
| `-h`, `--help`, `-V`, `--version` | Standard information. |
| `--` | Treat all remaining arguments as literal file names. |

Unknown dashed arguments are treated as literal operands, so a typo like
`trash -W file` will not silently ignore `file`. As with `rm`, use `--` or an
explicit path for names starting with `-`.

## Trash management

Besides deleting files, the tool can manage what is already in the trash:

| Mode | Meaning |
| ---- | ------- |
| `--list` | List the trashed items with their deletion time and original path. |
| `--restore <pattern>...` | Restore the matching items to their original location. |
| `--remove <pattern>...` | Permanently delete the matching items. |
| `--empty` | Permanently delete every item in the trash. |
| `--trash-dir <dir>` | Limit the management modes to a single trash directory. |

A pattern is a path, a path prefix, a file name, or a glob with `*` and `?`.
It is matched against both the original path and the file name, so
`trash --restore report.txt` finds `~/docs/report.txt` as well as
`trash --restore '*.log'` finds every trashed log file.

Safety rules for the destructive modes:

- `--remove` asks for confirmation on the terminal before it deletes anything;
  `--force` skips the prompt.
- `--empty` always needs a `y` typed on an interactive terminal and refuses to
  run when the standard input is not a terminal, so a script cannot empty the
  trash by accident.
- Restoring never overwrites an existing file, the collision is reported
  instead.
- The management modes only ever touch the trash, never the files outside it.

Without `--trash-dir` every trash directory the user can reach is managed, which
includes the mount-local trash directories of other filesystems. Use
`--trash-dir ~/.local/share/Trash` to work on the home trash only.

Listing, restoring and purging need a trash that can be enumerated, which is
the FreeDesktop trash on Linux and the Recycle Bin on Windows. On macOS these
commands report that managing the trash is not supported.

## Behavior

The deletion backend is chosen per operand:

- **Outside the temp directory:** `trash::delete` moves the path to the
  platform trash (FreeDesktop Trash on Linux, Recycle Bin on Windows, Trash on
  macOS), so it can be restored.
- **Inside the temp directory:** `remove_file` / `remove_dir_all` unlinks the
  path immediately. Use `--trash-tmp` to override this per invocation.

Interactive prompts, force, verbose output, and root protection apply to both
backends. Full details: [docs/rm-option-compatibility.md](docs/rm-option-compatibility.md)
and [docs/tmp-behavior.md](docs/tmp-behavior.md).

## Development

```bash
cargo fmt --all --check
cargo test
```

## License

MIT
