# Temporary-directory behavior

## Rule

Paths under `TMPDIR` (default `/tmp`) and the literal `/tmp` are permanently
removed unless `--trash-tmp` is supplied. Paths are lexically normalized first,
so `.` and `..` are handled. Symlinks are not resolved for removal.

## Opting out

```sh
trash --trash-tmp /tmp/notes.txt
```

This asks GIO to move the path to trash. GIO can reject a temporary filesystem
that has no usable FreeDesktop trash.

## Safety

- The temporary-directory root and `/` are refused by default.
- `--no-preserve-root` disables that protection.
- `-i`, `-I`, `-f`, `-v`, `-r`, and `-d` apply to either backend.
- A symlink to a directory is removed as a symlink, not traversed.

## Verbose output

`-v` identifies the selected backend:

```text
trashed '/home/user/notes.txt'
removed '/tmp/notes.txt'
```
