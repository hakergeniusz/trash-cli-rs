# rm Option Compatibility

This fork implements `rm` option semantics instead of ignoring them. The
underlying action is still "move to trash" for paths outside the temp
directory; see [tmp-behavior.md](tmp-behavior.md) for the /tmp rule.

## Scope

- Primary use case: aliases such as `alias rm="trash"`.
- Primary action: move the given paths to the system trash.
- Parsing rule: options are parsed before an exact `--`; afterwards every
  argument is a literal operand.
- Safety rule: unknown dashed arguments are not silently swallowed; they are
  treated as operands, so a typo cannot discard a real file name.
- Diagnostics rule: errors use `trash`-prefixed wording such as
  `trash: <path>: No such file or directory`.

## Implemented short options

| Option | rm meaning | Behavior here |
| ------ | ---------- | ------------- |
| `-f` | Force; ignore missing operands, never prompt | Missing operands are skipped silently; sets prompting to "never" unless a later prompt option overrides it. |
| `-i` | Prompt before every removal | Prints `trash: remove <kind> '<path>'? `; only `y`/`Y` answers accept. |
| `-I` | Prompt once for recursive removals or >3 operands | Single confirmation for the whole command; declining removes nothing. |
| `-r`, `-R` | Recursive removal | Directories and their contents may be removed (trashed or deleted). |
| `-d` | Remove empty directories | An empty directory may be removed; a non-empty one yields `Directory not empty`. |
| `-v` | Verbose | Prints `trashed '<path>'` or `removed '<path>'` per operand. |
| `-x` | Do not cross mount points (BSD) | Accepted; no effect on single-path operations. |
| `-P` | Backward-compatible no-op (macOS) | Accepted no-op. |
| `-h`, `-V` | Help, version | Show help / version. |

Without `-r`, `-R`, or `-d`, a directory operand fails with `Is a directory`,
matching `rm`.

## Implemented long options

| Option | Behavior here |
| ------ | ------------- |
| `--force` | Same as `-f`. |
| `--recursive` | Same as `-r`. |
| `--dir` | Same as `-d`. |
| `--verbose` | Same as `-v`. |
| `--one-file-system` | Same as `-x`; accepted with no effect for single paths. |
| `--interactive` | Same as `-i`. |
| `--interactive=always` | Same as `-i`. |
| `--interactive=once` | Same as `-I`. |
| `--interactive=never` | Never prompt; unlike `-f`, missing operands still error. |
| `--preserve-root` | Refuse to remove `/` or the temp directory root (default). |
| `--preserve-root=all` | Same as `--preserve-root`. |
| `--no-preserve-root` | Allow removing `/` or the temp directory root. |
| `--trash-tmp` | Fork-specific: trash /tmp paths instead of deleting them. |
| `--help`, `--version` | Show help / version. |

## Option precedence

`-f`, `-i`, `-I`, and `--interactive[=WHEN]` behave like GNU rm: **the last one
specified wins**. For example, `trash -i -f file` is silent, while
`trash -f -i file` prompts. `-f` always sets the "ignore missing operands"
behavior regardless of what follows.

## Short-option clusters

A token like `-rfv` is split into its letters. If every letter is a known short
option, all of them are applied. If any letter is unknown, the whole token is
treated as a literal operand (e.g. `-rW`).

## Leading-dash filenames

```bash
trash -- -rf
trash ./-rf
```

Quoting is not enough: the shell removes quotes before constructing `argv`.

## Non-goals

- Secure overwrite / shredding (`shred`-style behavior).
- Whiteout undelete behavior.
- Per-entry recursive walking with separate logic for each nested path; a
  directory is handed to the trash backend or removed as a tree.
- Full `--one-file-system` traversal control.
