# rm Option Compatibility

The Blood CLI implements the options listed here for the Linux build. The
default action is recoverable removal outside the temporary directory and
permanent removal inside it. See [tmp-behavior.md](tmp-behavior.md).

## Parsing

- Arguments before `--` are checked for recognized options.
- Arguments after `--` are literal operands.
- Known short options can be clustered, for example `-rfv`.
- An unrecognized dashed token is kept as a literal operand.
- `-f`, `-i`, `-I`, and `--interactive=WHEN` use last-option-wins prompting.
  `-f` also ignores missing operands.

## Options

| Option | Behavior |
| --- | --- |
| `-f`, `--force` | Ignore missing paths and skip prompts unless a later prompt option overrides it. |
| `-i` | Prompt before each operand. |
| `-I` | Prompt once for recursive removal or more than three operands. |
| `--interactive`, `--interactive=always` | Same as `-i`. |
| `--interactive=once` | Same as `-I`. |
| `--interactive=never` | Disable prompts without ignoring missing operands. |
| `-r`, `-R`, `--recursive` | Allow directory trees. |
| `-d`, `--dir` | Allow empty directories only. |
| `-v`, `--verbose` | Print which removal backend was used. |
| `-x`, `--one-file-system` | Accepted; no extra traversal policy is applied. |
| `-P` | Accepted no-op. |
| `--preserve-root`, `--preserve-root=all` | Refuse `/` and the temporary-directory root. |
| `--no-preserve-root` | Disable root protection. |
| `--trash-tmp` | Ask GIO to trash paths under the temporary directory. |
| `--list` | List discovered trash entries, newest first. |
| `--restore PATTERN...` | Restore matching entries without intentionally replacing an existing path. |
| `--remove PATTERN...` | Permanently remove matching entries; prompts on a terminal unless forced. |
| `--empty` | Permanently remove discovered entries after terminal confirmation. |
| `--trash-dir DIR` | Restrict management to the specified trash directory. |

Without `-r`, `-R`, or `-d`, a directory operand fails with `Is a directory`.
An empty-directory operation fails if the directory has entries. Errors are
reported with the `trash:` prefix, and processing continues with later
operands.

## Patterns

Management patterns support `*` and `?` and are compared with the original path
and item name. A pattern without wildcards can also match an original path
prefix.

## Known compatibility limits

- Non-UTF-8 Unix paths are not supported by this Blood version.
- `gio trash` determines whether a filesystem has a usable trash location.
- Restore checks for a destination collision before renaming; this is not an
  atomic no-replace operation.
- Windows and macOS are not supported.
