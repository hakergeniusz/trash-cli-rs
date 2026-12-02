//! Decides how each operand is removed and implements permanent deletion.
//!
//! By default a path under the system temporary directory is removed
//! permanently instead of being moved to the trash: throwing away temporary
//! data by moving it to the trash only fills the trash with files that are
//! already disposable. Pass `--trash-tmp` to opt out.

use std::env;
use std::fs;
use std::io;
use std::path::{Component, Path, PathBuf};

use crate::options::Options;

/// Which backend removes the path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    /// Move the path to the system trash.
    Trash,
    /// Unlink the path (or remove the directory tree) immediately.
    Permanent,
}

pub fn action_for(path: &Path, options: &Options) -> Action {
    if !options.trash_tmp && is_in_temp_dir(path) {
        Action::Permanent
    } else {
        Action::Trash
    }
}

/// Lexically normalize a path (resolve `.` and `..`, make it absolute).
/// Symlinks are intentionally not resolved: removal acts on the path itself.
pub fn normalize(path: &Path) -> PathBuf {
    let base = if path.is_absolute() {
        path.to_path_buf()
    } else {
        env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join(path)
    };

    let mut normalized = PathBuf::new();
    for component in base.components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    normalized
}

/// True when `path` is the temporary directory itself.
pub fn is_temp_dir_root(path: &Path) -> bool {
    let absolute = normalize(path);
    let temp = env::temp_dir();
    absolute == normalize(&temp)
        || std::fs::canonicalize(&temp)
            .map(|canonical| absolute == canonical)
            .unwrap_or(false)
        || absolute == Path::new("/tmp")
}

/// True when `path` lives inside the system temporary directory.
pub fn is_in_temp_dir(path: &Path) -> bool {
    let absolute = normalize(path);
    let temp = env::temp_dir();

    let lexical = normalize(&temp);
    if absolute.starts_with(&lexical) {
        return true;
    }
    if let Ok(canonical) = std::fs::canonicalize(&temp) {
        if absolute.starts_with(&canonical) {
            return true;
        }
    }
    #[cfg(unix)]
    {
        if absolute.starts_with(Path::new("/tmp")) {
            return true;
        }
    }
    false
}

/// A human-readable noun used in interactive prompts, like GNU rm.
pub fn describe(is_dir: bool, is_symlink: bool) -> &'static str {
    if is_symlink {
        "symbolic link"
    } else if is_dir {
        "directory"
    } else {
        "regular file"
    }
}

/// Permanently remove a path. Directories are removed recursively.
pub fn remove_permanently(path: &Path, is_dir: bool) -> io::Result<()> {
    if is_dir {
        fs::remove_dir_all(path)
    } else {
        fs::remove_file(path)
    }
}

#[cfg(test)]
mod tests {
    use super::{is_in_temp_dir, is_temp_dir_root, normalize};
    use std::env;
    use std::path::{Path, PathBuf};

    #[test]
    fn normalizes_dot_and_dotdot() {
        assert_eq!(
            normalize(Path::new("/tmp/./a/../b")),
            PathBuf::from("/tmp/b")
        );
        assert_eq!(normalize(Path::new("/tmp/../etc")), PathBuf::from("/etc"));
    }

    #[test]
    fn detects_paths_inside_temp_dir() {
        let temp = env::temp_dir();
        let child = temp.join("child").join("file.txt");
        assert!(is_in_temp_dir(&child));
        assert!(is_temp_dir_root(&temp));

        // Everything below /tmp is temporary as well, so the path outside the
        // temporary directory is taken from the root of the filesystem.
        let outside = PathBuf::from("/")
            .join("trash-cli-rs-outside")
            .join("file.txt");
        assert!(!is_in_temp_dir(&outside));
    }

    #[cfg(unix)]
    #[test]
    fn treats_the_literal_tmp_directory_as_temporary() {
        // The temporary directory may point somewhere else, but /tmp always
        // counts as temporary.
        assert!(is_in_temp_dir(Path::new("/tmp/scratch.txt")));
    }
}
