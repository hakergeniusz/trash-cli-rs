use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use tempfile::{Builder, TempDir};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_trash")
}

fn run_trash(args: &[&str]) -> std::process::Output {
    Command::new(bin())
        .args(args)
        .output()
        .expect("failed to run trash binary")
}

fn run_trash_in(dir: &Path, args: &[&str]) -> std::process::Output {
    Command::new(bin())
        .current_dir(dir)
        .args(args)
        .output()
        .expect("failed to run trash binary")
}

fn make_tempdir() -> TempDir {
    TempDir::new().expect("failed to create temp dir")
}

fn write_file(path: &Path) {
    fs::write(path, b"test data").expect("failed to write file")
}

fn create_directory(path: &Path) {
    fs::create_dir_all(path).expect("failed to create directory")
}

fn stderr(output: &std::process::Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("stderr should be utf-8")
}

fn path_str(path: &Path) -> &str {
    path.to_str().expect("path should be utf-8")
}

/// A scratch directory outside the system temp dir, so operands are trashed.
fn make_scratchdir(prefix: &str) -> TempDir {
    let target = Path::new(env!("CARGO_MANIFEST_DIR")).join("target");
    fs::create_dir_all(&target).expect("failed to create target dir");
    Builder::new()
        .prefix(prefix)
        .tempdir_in(target)
        .expect("failed to create scratch dir")
}

/// An isolated XDG data dir, also outside the system temp dir.
fn make_xdgdir() -> TempDir {
    make_scratchdir("trash-xdg-")
}

fn run_with_input(xdg: &Path, cwd: &Path, input: &str, args: &[&str]) -> Output {
    let mut child = Command::new(bin())
        .current_dir(cwd)
        .env("XDG_DATA_HOME", canonical(xdg))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .args(args)
        .spawn()
        .expect("failed to spawn trash binary");
    child
        .stdin
        .take()
        .expect("stdin was piped")
        .write_all(input.as_bytes())
        .expect("failed to write stdin");
    child.wait_with_output().expect("failed to wait for trash")
}

fn trashed_files(xdg: &Path) -> Vec<String> {
    let dir = xdg.join("Trash").join("files");
    if !dir.exists() {
        return Vec::new();
    }
    fs::read_dir(dir)
        .expect("failed to read trash dir")
        .map(|entry| {
            entry
                .expect("bad trash entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect()
}

fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("stdout should be utf-8")
}

#[test]
fn trashes_files_with_mixed_rm_flags() {
    let tempdir = make_tempdir();
    let file1 = tempdir.path().join("file1.txt");
    let file2 = tempdir.path().join("file2.txt");
    write_file(&file1);
    write_file(&file2);

    let output = run_trash(&["-rfxP", path_str(&file1), path_str(&file2)]);

    assert!(output.status.success());
    assert!(!file1.exists());
    assert!(!file2.exists());
}

#[test]
fn trashes_directory_with_force_and_recursive() {
    let tempdir = make_tempdir();
    let dir = tempdir.path().join("build");
    let nested = dir.join("nested.txt");
    create_directory(&dir);
    write_file(&nested);

    let output = run_trash(&["--force", "--recursive", path_str(&dir)]);

    assert!(output.status.success());
    assert!(!dir.exists());
}

#[test]
fn keeps_processing_operands_after_a_missing_path_error() {
    let tempdir = make_tempdir();
    let existing = tempdir.path().join("existing.txt");
    let missing = tempdir.path().join("missing.txt");
    write_file(&existing);

    let output = run_trash(&[path_str(&existing), path_str(&missing)]);
    let stderr = stderr(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(!existing.exists());
    assert!(stderr.contains(&format!(
        "trash: {}: No such file or directory",
        path_str(&missing)
    )));
}

#[test]
fn treats_unsupported_short_flag_as_a_literal_operand() {
    let tempdir = make_tempdir();
    let existing = tempdir.path().join("existing.txt");
    write_file(&existing);

    let output = run_trash(&["-W", path_str(&existing)]);
    let stderr = stderr(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(!existing.exists());
    assert!(stderr.contains("trash: -W: No such file or directory"));
}

#[test]
fn allows_dash_prefixed_names_after_double_dash() {
    let tempdir = make_tempdir();
    let dash_file = tempdir.path().join("-rf");
    write_file(&dash_file);

    let output = run_trash_in(tempdir.path(), &["--", "-rf"]);

    assert!(output.status.success());
    assert!(!dash_file.exists());
}

#[test]
fn allows_dash_prefixed_names_via_explicit_relative_path() {
    let tempdir = make_tempdir();
    let dash_file = tempdir.path().join("-file");
    write_file(&dash_file);

    let output = run_trash_in(tempdir.path(), &["./-file"]);

    assert!(output.status.success());
    assert!(!dash_file.exists());
}

#[test]
fn treats_unsupported_long_flag_as_a_literal_operand() {
    let tempdir = make_tempdir();
    let existing = tempdir.path().join("existing.txt");
    write_file(&existing);

    let output = run_trash(&["--interactive=maybe", path_str(&existing)]);
    let stderr = stderr(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(!existing.exists());
    assert!(stderr.contains("trash: --interactive=maybe: No such file or directory"));
}

#[test]
fn permanently_deletes_files_inside_tmp() {
    let xdg = make_xdgdir();
    let tmpdir = Builder::new()
        .prefix("trash-tmp-")
        .tempdir_in(std::env::temp_dir())
        .expect("failed to create temp dir");
    let file = tmpdir.path().join("doomed.txt");
    write_file(&file);

    let output = run_with_input(xdg.path(), tmpdir.path(), "", &[path_str(&file)]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!file.exists());
    assert!(
        trashed_files(xdg.path()).is_empty(),
        "a file in /tmp should not end up in the trash"
    );
}

#[test]
fn trashes_files_outside_tmp() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-outside-");
    let file = scratch.path().join("keepable.txt");
    write_file(&file);

    let output = run_with_input(xdg.path(), scratch.path(), "", &[path_str(&file)]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!file.exists());
    assert!(
        trashed_files(xdg.path())
            .iter()
            .any(|name| name == "keepable.txt"),
        "the file should be in the trash"
    );
}

#[test]
fn trash_tmp_flag_overrides_permanent_tmp_deletion() {
    // Keep XDG on the same filesystem as /tmp so trash-rs uses it directly.
    let xdg = Builder::new()
        .prefix("trash-xdg-tmp-")
        .tempdir_in(std::env::temp_dir())
        .expect("failed to create temp xdg dir");
    let tmpdir = Builder::new()
        .prefix("trash-tmp-opt-")
        .tempdir_in(std::env::temp_dir())
        .expect("failed to create temp dir");
    let file = tmpdir.path().join("keepable.txt");
    write_file(&file);

    let output = run_with_input(
        xdg.path(),
        tmpdir.path(),
        "",
        &["--trash-tmp", path_str(&file)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!file.exists());
    assert!(trashed_files(xdg.path())
        .iter()
        .any(|name| name == "keepable.txt"));
}

#[test]
fn verbose_reports_trashed_and_removed_separately() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-verbose-");
    let outside = scratch.path().join("outside.txt");
    write_file(&outside);
    let tmpdir = Builder::new()
        .prefix("trash-verbose-tmp-")
        .tempdir_in(std::env::temp_dir())
        .expect("failed to create temp dir");
    let inside = tmpdir.path().join("inside.txt");
    write_file(&inside);

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["-v", path_str(&outside), path_str(&inside)],
    );
    let stdout = stdout(&output);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout.contains(&format!("trashed '{}'", path_str(&outside))));
    assert!(stdout.contains(&format!("removed '{}'", path_str(&inside))));
}

#[test]
fn force_suppresses_missing_file_errors() {
    let scratch = make_scratchdir("trash-force-");
    let missing = scratch.path().join("nope.txt");

    let output = run_trash(&["-f", path_str(&missing)]);

    assert!(output.status.success());
    assert!(stderr(&output).is_empty());
}

#[test]
fn interactive_decline_keeps_the_file() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-decline-");
    let file = scratch.path().join("file.txt");
    write_file(&file);

    let output = run_with_input(xdg.path(), scratch.path(), "n\n", &["-i", path_str(&file)]);

    assert!(output.status.success());
    assert!(file.exists());
    assert!(stdout(&output).contains("remove regular file"));
}

#[test]
fn interactive_accept_removes_the_file() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-accept-");
    let file = scratch.path().join("file.txt");
    write_file(&file);

    let output = run_with_input(xdg.path(), scratch.path(), "y\n", &["-i", path_str(&file)]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!file.exists());
}

#[test]
fn interactive_once_prompts_for_many_files() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-once-");
    let mut paths = Vec::new();
    for index in 0..4 {
        let file = scratch.path().join(format!("file{index}.txt"));
        write_file(&file);
        paths.push(file);
    }
    let args: Vec<&str> = paths.iter().map(|path| path_str(path)).collect();
    let mut argv = vec!["-I"];
    argv.extend(args);

    let output = run_with_input(xdg.path(), scratch.path(), "n\n", &argv);

    assert!(output.status.success());
    assert!(stdout(&output).contains("remove 4 arguments?"));
    assert!(paths.iter().all(|path| path.exists()));
}

#[test]
fn directory_requires_recursive_or_dir() {
    let scratch = make_scratchdir("trash-dir-");
    let dir = scratch.path().join("subdir");
    create_directory(&dir);
    write_file(&dir.join("ignored.txt"));

    let output = run_trash(&[path_str(&dir)]);
    let stderr = stderr(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(dir.exists());
    assert!(stderr.contains(&format!("trash: {}: Is a directory", path_str(&dir))));
}

#[test]
fn dir_removes_an_empty_directory() {
    let xdg = make_xdgdir();
    let scratch = make_scratchdir("trash-emptydir-");
    let dir = scratch.path().join("empty");
    create_directory(&dir);

    let output = run_with_input(xdg.path(), scratch.path(), "", &["-d", path_str(&dir)]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!dir.exists());
}

#[test]
fn recursive_removes_a_directory_tree() {
    let scratch = make_scratchdir("trash-tree-");
    let dir = scratch.path().join("tree");
    create_directory(&dir);
    write_file(&dir.join("nested.txt"));

    let output = run_trash(&["-r", path_str(&dir)]);

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!dir.exists());
}

#[test]
fn refuses_to_remove_the_temp_directory_root() {
    let output = run_trash(&["-r", path_str(&std::env::temp_dir())]);
    let stderr = stderr(&output);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr.contains("refusing to remove the temporary directory"));
}

/// Run the binary against an isolated XDG data home so the real trash is never
/// touched, and return the trash directory it uses.
fn isolated_trash() -> (TempDir, PathBuf) {
    let xdg = make_xdgdir();
    let trash = canonical(xdg.path()).join("Trash");
    (xdg, trash)
}

/// Resolve a path, so a symlinked build directory does not put the trash on
/// another filesystem than the files it should hold.
fn canonical(path: &Path) -> PathBuf {
    path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
}

/// Trash a file into the isolated XDG data home.
fn trash_into(xdg: &Path, path: &Path) -> Output {
    run_with_input(xdg, path.parent().unwrap(), "", &[path_str(path)])
}

/// Quote an argument for the shell that `script` uses.
#[cfg(unix)]
fn shell_quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}

/// Run the binary on a pseudo terminal, so the interactive confirmation can be
/// answered.
#[cfg(unix)]
fn run_on_terminal(xdg: &Path, cwd: &Path, input: &str, args: &[&str]) -> Output {
    let mut command_line = shell_quote(bin());
    for arg in args {
        command_line.push(' ');
        command_line.push_str(&shell_quote(arg));
    }

    let mut child = Command::new("script")
        .arg("-qec")
        .arg(&command_line)
        .arg("/dev/null")
        .current_dir(cwd)
        .env("XDG_DATA_HOME", canonical(xdg))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("failed to spawn trash binary on a terminal");
    child
        .stdin
        .take()
        .expect("stdin was piped")
        .write_all(input.as_bytes())
        .expect("failed to write stdin");
    child.wait_with_output().expect("failed to wait for trash")
}

#[test]
fn lists_the_contents_of_the_trash() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-list-");
    let file = scratch.path().join("listed.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());
    assert!(trash.join("files").join("listed.txt").exists());

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--list", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("listed.txt"));
}

#[test]
fn list_reports_an_empty_trash() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-list-empty-");

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--list", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("The trash is empty."));
}

#[test]
fn list_rejects_operands() {
    let output = run_trash(&["--list", "file.txt"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--list does not take operands"));
}

#[test]
fn restores_a_trashed_file_to_its_original_path() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-restore-");
    let file = scratch.path().join("restored.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());
    assert!(!file.exists());

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &[
            "--restore",
            path_str(&file),
            "--trash-dir",
            path_str(&trash),
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        file.exists(),
        "the file should be back at its original path"
    );
    assert!(!trash.join("files").join("restored.txt").exists());
}

#[test]
fn restores_every_file_matching_a_glob() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-restore-glob-");
    let first = scratch.path().join("first.log");
    let second = scratch.path().join("second.log");
    let other = scratch.path().join("other.txt");
    write_file(&first);
    write_file(&second);
    write_file(&other);

    assert!(trash_into(xdg.path(), &first).status.success());
    assert!(trash_into(xdg.path(), &second).status.success());
    assert!(trash_into(xdg.path(), &other).status.success());

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--restore", "*.log", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(first.exists());
    assert!(second.exists());
    assert!(!other.exists(), "the other file should stay in the trash");
}

#[test]
fn restore_reports_a_pattern_that_matches_nothing() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-restore-miss-");

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--restore", "missing.txt", "--trash-dir", path_str(&trash)],
    );

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("no trashed file matches 'missing.txt'"));
}

#[test]
fn restore_requires_a_pattern() {
    let output = run_trash(&["--restore"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--restore requires at least one pattern"));
}

#[test]
fn remove_deletes_a_single_file_from_the_trash() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-remove-");
    let file = scratch.path().join("doomed.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    // The removal is permanent, so it is confirmed on the terminal. There is
    // no terminal here, so --force is used to skip the prompt.
    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &[
            "--force",
            "--remove",
            "doomed.txt",
            "--trash-dir",
            path_str(&trash),
        ],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(!trash.join("files").join("doomed.txt").exists());
    assert!(!trash.join("info").join("doomed.txt.trashinfo").exists());
}

#[test]
fn remove_declines_without_a_terminal() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-remove-decline-");
    let file = scratch.path().join("kept.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "y\n",
        &["--remove", "kept.txt", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(
        trash.join("files").join("kept.txt").exists(),
        "the file should still be in the trash"
    );
    assert!(stdout(&output).contains("Aborted."));
}

#[test]
fn remove_requires_a_pattern() {
    let output = run_trash(&["--remove"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--remove requires at least one pattern"));
}

#[test]
fn empty_refuses_to_run_without_a_terminal() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-empty-notty-");
    let file = scratch.path().join("safe.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "y\n",
        &["--empty", "--trash-dir", path_str(&trash)],
    );

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("refusing to empty the trash"));
    assert!(
        trash.join("files").join("safe.txt").exists(),
        "the file should still be in the trash"
    );
}

#[cfg(unix)]
#[test]
fn empty_empties_the_trash_after_a_yes_on_the_terminal() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-empty-");
    let file = scratch.path().join("gone.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    // The answer is typed on a pseudo terminal, because the tool refuses to
    // empty the trash when the standard input is not interactive.
    let output = run_on_terminal(
        xdg.path(),
        scratch.path(),
        "y\n",
        &["--empty", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("emptied the trash"));
    assert!(!trash.join("files").join("gone.txt").exists());
}

#[cfg(unix)]
#[test]
fn empty_keeps_the_trash_after_a_no_on_the_terminal() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-empty-no-");
    let file = scratch.path().join("kept.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    let output = run_on_terminal(
        xdg.path(),
        scratch.path(),
        "n\n",
        &["--empty", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("Aborted."));
    assert!(
        trash.join("files").join("kept.txt").exists(),
        "the file should still be in the trash"
    );
}

#[test]
fn empty_rejects_operands() {
    let output = run_trash(&["--empty", "file.txt"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--empty does not take operands"));
}

#[test]
fn trash_dir_limits_the_management_modes() {
    let (xdg, trash) = isolated_trash();
    let scratch = make_scratchdir("trash-dir-");
    let file = scratch.path().join("scoped.txt");
    write_file(&file);

    assert!(trash_into(xdg.path(), &file).status.success());

    // A different trash directory must not see the file.
    let other = scratch.path().join("other-trash");
    create_directory(&other);

    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--list", "--trash-dir", path_str(&other)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("The trash is empty."));

    // The real trash directory does see it.
    let output = run_with_input(
        xdg.path(),
        scratch.path(),
        "",
        &["--list", "--trash-dir", path_str(&trash)],
    );

    assert!(output.status.success(), "{}", stderr(&output));
    assert!(stdout(&output).contains("scoped.txt"));
}

#[test]
fn conflicting_management_modes_are_rejected() {
    let output = run_trash(&["--list", "--empty"]);

    assert_eq!(output.status.code(), Some(1));
    assert!(stderr(&output).contains("--list cannot be combined with --empty"));
}
