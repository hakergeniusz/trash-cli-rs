# Platform Differences

The Blood replacement has been locally verified on Linux x86-64. Native arm64
CI and release jobs are configured, but remain unverified until GitHub reports
a successful run.

## Linux

The CLI calls `gio trash` for recoverable removal. GIO selects the FreeDesktop
trash location and handles mount-specific placement. The `gio` executable must
be installed and available on `PATH`.

Management modes read `.trashinfo` records. By default, the CLI checks
`XDG_DATA_HOME/Trash` (or `$HOME/.local/share/Trash`) and user-specific
`.Trash-$UID` and `.Trash/$UID` directories at mount points listed in
`/proc/self/mounts`. `--trash-dir` limits a management operation to the
specified directory or directories.

If `/proc/self/mounts` cannot be read, automatic discovery falls back to the
home trash. Invalid UTF-8 paths are not supported by this implementation.

## Other platforms

Windows has a Blood backend for Recycle Bin removal, listing, restore, and
permanent removal. It uses PowerShell and the Windows Shell Recycle Bin API;
`--empty` applies the same permanent-delete operation to every listed item
after the normal interactive confirmation. The Windows GitHub Actions job
includes file and directory trash/list/restore/remove smoke coverage, but has
not yet run successfully, so Windows is not yet a verified supported platform.

macOS uses Foundation's native FileManager trash operation through the system
JavaScript for Automation bridge. The CLI records original and resulting paths
in its per-user Application Support directory so its list, restore, remove, and
empty modes can manage its own trashed items. The macOS arm64 workflow includes
native list/restore/empty smoke coverage, but has not yet run successfully, so
macOS is not yet a verified supported platform.

## Verification

The workflow builds and tests on native Linux x86-64 and arm64 runners. The
package uses the same GIO trash backend and FreeDesktop metadata management on
both architectures. Do not describe arm64 as verified until its CI job is
green, or Windows/macOS as supported until their CI jobs are green.
