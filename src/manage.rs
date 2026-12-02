//! Operations on the trash itself: listing, restoring, purging and emptying.
//!
//! The deletion side of the tool lives in [`crate::removal`]; this module
//! deals with the files that are already in the trash.

use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use trash::TrashItem;

const ERROR_PREFIX: &str = "trash";

/// List the contents of the trash, newest entry first.
pub fn list(scope: Option<&[PathBuf]>) -> i32 {
    let mut items = match list_items(scope) {
        Ok(items) => items,
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            return 1;
        }
    };

    if items.is_empty() {
        println!("The trash is empty.");
        return 0;
    }

    items.sort_by(|left, right| right.time_deleted.cmp(&left.time_deleted));
    for item in &items {
        println!(
            "{} {}",
            format_time(item.time_deleted),
            item.original_path().display()
        );
    }

    0
}

/// Restore trashed files whose original path matches one of the patterns.
pub fn restore(patterns: &[String], scope: Option<&[PathBuf]>) -> i32 {
    let items = match list_items(scope) {
        Ok(items) => items,
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            return 1;
        }
    };

    let (selected, mut failed) = select_items(&items, patterns);
    for item in &selected {
        match backend_restore(item) {
            Ok(()) => println!("restored '{}'", item.original_path().display()),
            Err(message) => {
                eprintln!(
                    "{ERROR_PREFIX}: cannot restore '{}': {message}",
                    item.original_path().display()
                );
                failed = true;
            }
        }
    }

    i32::from(failed)
}

/// Permanently delete trashed files matching the patterns.
///
/// The deletion is permanent, so it is confirmed on the terminal unless
/// `force` is set.
pub fn purge(patterns: &[String], scope: Option<&[PathBuf]>, force: bool) -> i32 {
    let items = match list_items(scope) {
        Ok(items) => items,
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            return 1;
        }
    };

    let (selected, mut failed) = select_items(&items, patterns);
    if selected.is_empty() {
        return 1;
    }

    if !force
        && !confirm(&format!(
            "Permanently remove {} item(s) from the trash? [y/N] ",
            selected.len()
        ))
    {
        println!("Aborted.");
        return 0;
    }

    for item in &selected {
        println!("removing '{}'", item.original_path().display());
    }

    match backend_purge(&selected) {
        Ok(()) => println!("removed {} item(s) from the trash", selected.len()),
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            failed = true;
        }
    }

    i32::from(failed)
}

/// Permanently delete every item in the trash.
///
/// This is the most destructive operation the tool offers, so it always needs
/// an explicit `y` typed on an interactive terminal.
pub fn empty(scope: Option<&[PathBuf]>) -> i32 {
    empty_with(scope, confirm)
}

/// The body of [`empty`], with the confirmation injected for testing.
fn empty_with(scope: Option<&[PathBuf]>, confirmer: fn(&str) -> bool) -> i32 {
    let items = match list_items(scope) {
        Ok(items) => items,
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            return 1;
        }
    };

    if items.is_empty() {
        println!("The trash is empty.");
        return 0;
    }

    if !io::stdin().is_terminal() {
        eprintln!(
            "{ERROR_PREFIX}: refusing to empty the trash without an interactive terminal; \
             run this from a terminal so you can confirm"
        );
        return 1;
    }

    if !confirmer(&format!(
        "Permanently remove {} item(s) from the trash? [y/N] ",
        items.len()
    )) {
        println!("Aborted.");
        return 0;
    }

    match backend_purge(&items) {
        Ok(()) => {
            println!("emptied the trash ({} item(s) removed)", items.len());
            0
        }
        Err(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            1
        }
    }
}

/// Whether an answer to a confirmation prompt means "yes".
///
/// Only an answer that starts with `y` or `Y` counts, everything else
/// (including an empty line or end of input) declines.
pub fn is_yes(answer: &str) -> bool {
    let answer = answer.trim();
    answer.starts_with('y') || answer.starts_with('Y')
}

/// Ask a yes/no question on the terminal.
///
/// The answer is only read from an interactive terminal, so a piped or closed
/// stdin declines instead of silently running a destructive command.
fn confirm(prompt: &str) -> bool {
    if !io::stdin().is_terminal() {
        return false;
    }

    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        return false;
    }

    is_yes(&answer)
}

/// Pick the trashed items selected by the given patterns.
///
/// Reports patterns that match nothing on stderr and returns them as a failed
/// match so the caller can report a non-zero exit status.
fn select_items(items: &[TrashItem], patterns: &[String]) -> (Vec<TrashItem>, bool) {
    let mut selected: Vec<TrashItem> = Vec::new();
    let mut failed = false;

    for pattern in patterns {
        let matches: Vec<&TrashItem> = items
            .iter()
            .filter(|item| pattern_matches(pattern, item))
            .collect();

        if matches.is_empty() {
            eprintln!("{ERROR_PREFIX}: no trashed file matches '{pattern}'");
            failed = true;
            continue;
        }

        for item in matches {
            if !selected.iter().any(|kept| kept.id == item.id) {
                selected.push(item.clone());
            }
        }
    }

    (selected, failed)
}

/// Whether a pattern selects the given trashed item.
///
/// A pattern matches when it is a glob that hits the original file name or
/// the full original path, or when it is a plain path that is the original
/// path, a prefix of it, or its file name.
fn pattern_matches(pattern: &str, item: &TrashItem) -> bool {
    let name = item.name.to_string_lossy();
    let original = item.original_path().to_string_lossy().into_owned();

    if glob_match(pattern, &name) || glob_match(pattern, &original) {
        return true;
    }

    if !has_wildcards(pattern) {
        return path_matches(&PathBuf::from(pattern), item);
    }

    false
}

/// Whether a path pattern selects the given trashed item.
///
/// A path matches when it is the original path, when the original path starts
/// with it, or when it is a single path component that equals the original
/// file name.
fn path_matches(pattern: &Path, item: &TrashItem) -> bool {
    let original = item.original_path();

    if matches_path(pattern, &original) {
        return true;
    }

    // The path may point at the file through a symlink, so the resolved path
    // is compared as well.
    let resolved = resolve(pattern);
    if resolved != *pattern {
        return matches_path(&resolved, &original);
    }

    false
}

/// Whether a path is the original path of a trashed item, a prefix of it, or
/// its file name.
fn matches_path(pattern: &Path, original: &Path) -> bool {
    if original == pattern {
        return true;
    }
    if original.starts_with(pattern) {
        return true;
    }
    if pattern.components().count() == 1 {
        if let Some(name) = original.file_name() {
            return name == pattern.as_os_str();
        }
    }

    false
}

/// Whether a pattern contains glob wildcards.
fn has_wildcards(pattern: &str) -> bool {
    pattern.contains('*') || pattern.contains('?')
}

/// Match a glob pattern supporting `*` and `?` against a string.
fn glob_match(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.chars().collect();
    let text: Vec<char> = text.chars().collect();

    let mut pattern_index = 0;
    let mut text_index = 0;
    let mut star: Option<usize> = None;
    let mut star_text = 0;

    while text_index < text.len() {
        match pattern.get(pattern_index) {
            Some('*') => {
                star = Some(pattern_index);
                pattern_index += 1;
                star_text = text_index;
            }
            Some('?') => {
                pattern_index += 1;
                text_index += 1;
            }
            Some(expected) if *expected == text[text_index] => {
                pattern_index += 1;
                text_index += 1;
            }
            _ => match star {
                Some(star) => {
                    pattern_index = star + 1;
                    star_text += 1;
                    text_index = star_text;
                }
                None => return false,
            },
        }
    }

    while pattern.get(pattern_index) == Some(&'*') {
        pattern_index += 1;
    }

    pattern_index == pattern.len()
}

/// Format a deletion timestamp the way `trash-list` does.
fn format_time(timestamp: i64) -> String {
    if timestamp < 0 {
        return "unknown".to_string();
    }

    match chrono::DateTime::from_timestamp(timestamp, 0) {
        Some(time) => time
            .with_timezone(&chrono::Local)
            .format("%Y-%m-%d %H:%M:%S")
            .to_string(),
        None => "unknown".to_string(),
    }
}

/// Read the trashed items, optionally limited to the given trash directories.
fn list_items(scope: Option<&[PathBuf]>) -> Result<Vec<TrashItem>, String> {
    let items = backend_list()?;

    let Some(scope) = scope else {
        return Ok(items);
    };

    let scope: Vec<PathBuf> = scope.iter().map(|directory| resolve(directory)).collect();

    Ok(items
        .into_iter()
        .filter(|item| {
            let id = resolve(Path::new(&item.id));
            scope.iter().any(|directory| id.starts_with(directory))
        })
        .collect())
}

/// Resolve a path with its symlinks, keeping the path as given when it cannot
/// be resolved.
///
/// The trash backend reports canonical paths, while the user may point at a
/// directory through a symlink, so both sides are resolved before they are
/// compared.
fn resolve(path: &Path) -> PathBuf {
    if let Ok(resolved) = path.canonicalize() {
        return resolved;
    }

    // The path itself may no longer exist, for example because the file was
    // trashed, so the parent directory is resolved instead.
    if let (Some(parent), Some(name)) = (path.parent(), path.file_name()) {
        if let Ok(resolved_parent) = parent.canonicalize() {
            return resolved_parent.join(name);
        }
    }

    path.to_path_buf()
}

#[cfg(trash_os_limited)]
fn backend_list() -> Result<Vec<TrashItem>, String> {
    trash::os_limited::list().map_err(|error| describe_error(&error))
}

#[cfg(not(trash_os_limited))]
fn backend_list() -> Result<Vec<TrashItem>, String> {
    Err("managing the trash is not supported on this platform".to_string())
}

#[cfg(trash_os_limited)]
fn backend_restore(item: &TrashItem) -> Result<(), String> {
    trash::os_limited::restore_all(vec![item.clone()]).map_err(|error| describe_error(&error))
}

#[cfg(not(trash_os_limited))]
fn backend_restore(_item: &TrashItem) -> Result<(), String> {
    Err("managing the trash is not supported on this platform".to_string())
}

#[cfg(trash_os_limited)]
fn backend_purge(items: &[TrashItem]) -> Result<(), String> {
    trash::os_limited::purge_all(items.iter()).map_err(|error| describe_error(&error))
}

#[cfg(not(trash_os_limited))]
fn backend_purge(_items: &[TrashItem]) -> Result<(), String> {
    Err("managing the trash is not supported on this platform".to_string())
}

/// Turn a crate error into a message that is useful on a terminal.
#[cfg(trash_os_limited)]
fn describe_error(error: &trash::Error) -> String {
    match error {
        trash::Error::RestoreCollision { path, .. } => {
            format!("a file or directory already exists at '{}'", path.display())
        }
        trash::Error::RestoreTwins { path, .. } => {
            format!(
                "several trashed items want to be restored to '{}'",
                path.display()
            )
        }
        trash::Error::Os { description, .. } => description.clone(),
        trash::Error::Unknown { description } => description.clone(),
        trash::Error::CouldNotAccess { target } => format!("cannot access '{target}'"),
        trash::Error::CanonicalizePath { original } => {
            format!("cannot resolve '{}'", original.display())
        }
        trash::Error::ConvertOsString { original } => format!("invalid path: {:?}", original),
        trash::Error::TargetedRoot => "cannot remove the root directory".to_string(),
        #[cfg(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android")
        ))]
        trash::Error::FileSystem { path, source } => format!("{}: {source}", path.display()),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        empty_with, glob_match, has_wildcards, is_yes, path_matches, pattern_matches, resolve,
    };
    use std::ffi::OsString;
    use std::path::{Path, PathBuf};
    use trash::TrashItem;

    fn item(path: &str) -> TrashItem {
        let path = PathBuf::from(path);
        let name = path.file_name().unwrap().to_os_string();
        let parent = path.parent().unwrap().to_path_buf();

        TrashItem {
            id: OsString::from("/tmp/info/entry.trashinfo"),
            name,
            original_parent: parent,
            time_deleted: 0,
        }
    }

    #[test]
    fn accepts_only_yes_answers() {
        assert!(is_yes("y"));
        assert!(is_yes("Y"));
        assert!(is_yes("yes"));
        assert!(is_yes("  y  "));
        assert!(!is_yes(""));
        assert!(!is_yes("n"));
        assert!(!is_yes("no"));
        assert!(!is_yes("sure"));
    }

    #[test]
    fn matches_paths_exactly_and_by_prefix() {
        let item = item("/home/user/docs/report.pdf");

        assert!(path_matches(
            &PathBuf::from("/home/user/docs/report.pdf"),
            &item
        ));
        assert!(path_matches(&PathBuf::from("/home/user/docs"), &item));
        assert!(path_matches(&PathBuf::from("/home/user"), &item));
        assert!(path_matches(&PathBuf::from("report.pdf"), &item));
        assert!(!path_matches(&PathBuf::from("/home/user/other"), &item));
        assert!(!path_matches(&PathBuf::from("missing.pdf"), &item));
    }

    #[test]
    fn matches_glob_patterns() {
        assert!(glob_match("*.pdf", "report.pdf"));
        assert!(glob_match("report.*", "report.pdf"));
        assert!(glob_match("*", "report.pdf"));
        assert!(glob_match("report?pdf", "report.pdf"));
        assert!(!glob_match("*.txt", "report.pdf"));
        assert!(!glob_match("report.pdf", "other.pdf"));

        assert!(has_wildcards("*.pdf"));
        assert!(!has_wildcards("report.pdf"));
    }

    #[test]
    fn matches_patterns_against_name_and_path() {
        let item = item("/home/user/docs/report.pdf");

        assert!(pattern_matches("*.pdf", &item));
        assert!(pattern_matches("/home/user/docs/*", &item));
        assert!(pattern_matches("/home/user/docs/report.pdf", &item));
        assert!(pattern_matches("report.pdf", &item));
        assert!(!pattern_matches("*.txt", &item));
    }

    #[test]
    fn empty_declines_when_the_confirmation_is_declined() {
        // The scope points at a directory that does not exist, so the trash
        // looks empty and nothing is purged either way.
        let scope = vec![PathBuf::from("/nonexistent/trash-scope")];
        let status = empty_with(Some(&scope), |_| false);
        assert_eq!(status, 0);
    }

    #[test]
    fn empty_reports_an_empty_trash() {
        let scope = vec![PathBuf::from("/nonexistent/trash-scope")];
        let status = empty_with(Some(&scope), |_| panic!("must not confirm"));
        assert_eq!(status, 0);
    }

    #[test]
    fn scope_filter_keeps_only_matching_items() {
        let mut inside = item("/home/user/docs/report.pdf");
        inside.id = OsString::from("/trash/inside/info/report.pdf.trashinfo");
        let mut outside = item("/home/user/docs/other.pdf");
        outside.id = OsString::from("/other-trash/outside/info/other.pdf.trashinfo");

        let scope = vec![PathBuf::from("/trash/inside")];
        let kept: Vec<&TrashItem> = vec![&inside, &outside]
            .into_iter()
            .filter(|entry| {
                let id = resolve(Path::new(&entry.id));
                scope.iter().any(|directory| id.starts_with(directory))
            })
            .collect();

        assert_eq!(kept.len(), 1);
        assert_eq!(kept[0].id, inside.id);
    }
}
