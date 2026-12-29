# trash-cli

An `rm`-compatible CLI that moves files to the FreeDesktop trash so they can be
restored. Operands under the system temporary directory are permanently removed
by default. Use `--trash-tmp` to ask GIO to trash them instead.

The CLI is implemented in Blood. The verified target is Linux x86-64; native
arm64 CI and release jobs are configured but await a successful GitHub run. It
uses the installed `gio` command for trashing. Trash management reads FreeDesktop
`.trashinfo` entries directly.

## Requirements

- Linux x86-64 (verified); arm64 pending CI verification
- Blood 0.0.26
- `gio` from GLib/GIO on `PATH`

## Build and install

```sh
blood check
blood test
blood lint
blood build -o dist/trash
install -Dm755 dist/trash "$HOME/.local/bin/trash"
```

The repository package is in `blood/`. Run the commands above from that
directory. The build output is a standalone Blood binary, but trashing files
requires the system `gio` executable.

## Usage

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

`--remove` asks before permanently deleting selected trash entries; `--force`
skips that prompt. `--empty` always requires an interactive terminal and
declines when one is unavailable. Restore refuses an existing destination.

## Options

| Option | Meaning |
| --- | --- |
| `-f`, `--force` | Ignore missing operands and never prompt for removal. A later `-i` or `-I` still selects prompting. |
| `-i` | Prompt before each operand. |
| `-I` | Prompt once for recursive removal or more than three operands. |
| `--interactive[=WHEN]` | `never`, `once`, or `always`. |
| `-r`, `-R`, `--recursive` | Allow directory trees. |
| `-d`, `--dir` | Allow empty directories. |
| `-v`, `--verbose` | Report `trashed '<path>'` or `removed '<path>'`. |
| `-x`, `--one-file-system` | Accepted for `rm` compatibility. |
| `-P` | Accepted no-op for macOS/BSD command-line compatibility. |
| `--preserve-root` | Refuse `/` and the temporary-directory root (default). |
| `--no-preserve-root` | Disable root protection. |
| `--trash-tmp` | Ask GIO to trash temporary paths instead of removing them permanently. |
| `--list` | List trash entries, newest first. |
| `--restore PATTERN...` | Restore matching entries. |
| `--remove PATTERN...` | Permanently remove matching entries. |
| `--empty` | Permanently remove all discovered entries after confirmation. |
| `--trash-dir DIR` | Restrict a management operation to one trash directory. |
| `--`, `-h`, `--help`, `-V`, `--version` | End option parsing or show help/version. |

Unknown dashed arguments remain literal operands. For a name beginning with a
dash, use `--` or an explicit path such as `./-rf`.

Patterns match an entry's original path or file name. Plain paths also match
path prefixes. `--trash-dir` can be repeated to include multiple directories.
Without it, the CLI checks the home trash and per-mount FreeDesktop trash
directories it can discover from `/proc/self/mounts`.

## Behavior and limits

- Paths outside the temporary directory are passed to `gio trash`.
- Paths inside the temporary directory are unlinked, or recursively removed
  when `-r` is present.
- Symlinks are operated on as links, not followed during recursive removal.
- `--trash-tmp` can fail when GIO has no usable trash for that filesystem.
- Command-line paths are UTF-8 strings. Non-UTF-8 Unix path names are not
  supported by this Blood implementation yet.
- Windows and macOS backends are implemented but remain unverified until their
  native CI jobs pass; see [platform differences](docs/platform-differences.md).

More detail: [rm option compatibility](docs/rm-option-compatibility.md),
[temporary paths](docs/tmp-behavior.md), and
[platform differences](docs/platform-differences.md).

## License

MIT
