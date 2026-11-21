# Temporary-directory behavior

## Rule

By default, an operand whose path is inside the system temporary directory is
**permanently deleted** instead of being moved to the trash.

Rationale: files in `/tmp` are already disposable and are cleaned by the OS.
Moving them to the trash only consumes trash quota and leaves recoverable
copies of data the user considered temporary.

The system temp directory is discovered from `std::env::temp_dir()` (`/tmp` on
Linux); the literal `/tmp` path is also recognized on Unix. Paths are made
absolute and normalized (`.` and `..` resolved) before the check, but symlinks
are not followed, so removal always acts on the operand itself.

## Opting out

```bash
trash --trash-tmp /tmp/notes.txt
```

With `--trash-tmp`, every operand is moved to the trash, including ones under
`/tmp`. Note that trashing a file across filesystems may store it in a
per-mount trash directory such as `/tmp/.Trash-$UID` rather than under
`XDG_DATA_HOME`.

## Safety

- Removing the temp directory root itself (`/tmp`) is refused by default,
  exactly like removing `/`. Use `--no-preserve-root` to override.
- All `rm` options (`-i`, `-I`, `-f`, `-v`, `-r`, `-d`) apply to both backends.
  A prompt does not promise recoverability; it only asks for confirmation.
- Directories are removed with `remove_dir_all`; files and symlinks with
  `remove_file`. A symlink to a directory is unlinked, not followed.

## Verbose output

`-v` prints which backend was used so the behavior is visible:

```text
trashed '/home/user/notes.txt'
removed '/tmp/notes.txt'
```
