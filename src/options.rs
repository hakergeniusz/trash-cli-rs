//! Command-line parsing for the rm-compatible interface.
//!
//! The goal is to accept the options a user is used to from `rm` and to give
//! them their real meaning, while the underlying action stays "move to trash"
//! (except for paths under the temporary directory, see [`crate::removal`]).
//!
//! On top of the rm-compatible mode, four management modes operate on the
//! trash itself: `--list`, `--restore`, `--remove` and `--empty`.

use std::path::PathBuf;

/// How often the user is asked for confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Interactive {
    /// Never prompt (the default).
    #[default]
    Never,
    /// Prompt once when removing recursively or more than three operands.
    Once,
    /// Prompt before every removal.
    Always,
}

/// What the tool was asked to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Mode {
    /// Move the operands to the trash, like `rm`.
    #[default]
    Remove,
    /// List the contents of the trash.
    List,
    /// Restore trashed files back to their original location.
    Restore,
    /// Permanently remove individual files from the trash.
    Purge,
    /// Permanently remove everything from the trash.
    Empty,
}

/// Top-level action requested on the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum CommandMode {
    Run,
    Help,
    Version,
}

/// Parsed options plus the operand paths.
#[derive(Debug, PartialEq, Eq)]
pub struct Options {
    /// What the tool was asked to do.
    pub mode: Mode,
    /// `-f`, `--force`: ignore missing operands and prompt never (unless a
    /// later `-i`/`-I`/`--interactive` option overrides it).
    pub force: bool,
    /// `-i`, `-I`, `--interactive[=WHEN]`.
    pub interactive: Interactive,
    /// `-r`, `-R`, `--recursive`: allow removing directory trees.
    pub recursive: bool,
    /// `-d`, `--dir`: allow removing (empty) directories.
    pub dir: bool,
    /// `-v`, `--verbose`: report each removal.
    pub verbose: bool,
    /// `-x`, `--one-file-system`: accepted for rm compatibility.
    pub one_file_system: bool,
    /// `--preserve-root` (default) vs `--no-preserve-root`.
    pub preserve_root: bool,
    /// Fork-specific: force trashing even under the temporary directory.
    pub trash_tmp: bool,
    /// Trash folders the management modes are limited to.
    ///
    /// Empty means every trash folder the user can reach.
    pub trash_dirs: Vec<PathBuf>,
    /// Paths to remove, or the patterns selecting trashed items.
    pub operands: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            mode: Mode::Remove,
            force: false,
            interactive: Interactive::Never,
            recursive: false,
            dir: false,
            verbose: false,
            one_file_system: false,
            preserve_root: true,
            trash_tmp: false,
            trash_dirs: Vec::new(),
            operands: Vec::new(),
        }
    }
}

/// Result of parsing the command line.
#[derive(Debug, PartialEq, Eq)]
pub enum ParseResult {
    Run(Options),
    Help,
    Version,
    /// The command line does not make sense.
    Error(String),
}

/// Recognized short option letters. `-P` is the macOS no-op flag and is kept
/// for alias compatibility. `-h`/`-V` are handled by [`command_mode`].
const SHORT_OPTIONS: &str = "fiIrRdvxP";

pub fn parse(args: &[String]) -> ParseResult {
    match command_mode(args) {
        CommandMode::Help => return ParseResult::Help,
        CommandMode::Version => return ParseResult::Version,
        CommandMode::Run => {}
    }

    let mut options = Options::default();
    let mut parse_flags = true;
    let mut force_seen = false;
    let mut interactive_choice: Option<Interactive> = None;
    let mut mode: Option<Mode> = None;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];

        if parse_flags {
            if arg == "--" {
                parse_flags = false;
                index += 1;
                continue;
            }

            if let Some(long) = arg.strip_prefix("--") {
                match long {
                    "force" => {
                        force_seen = true;
                        interactive_choice = Some(Interactive::Never);
                    }
                    "recursive" => options.recursive = true,
                    "dir" => options.dir = true,
                    "verbose" => options.verbose = true,
                    "one-file-system" => options.one_file_system = true,
                    "preserve-root" | "preserve-root=all" => options.preserve_root = true,
                    "no-preserve-root" => options.preserve_root = false,
                    "trash-tmp" => options.trash_tmp = true,
                    "interactive" | "interactive=always" => {
                        interactive_choice = Some(Interactive::Always)
                    }
                    "interactive=once" => interactive_choice = Some(Interactive::Once),
                    "interactive=never" => interactive_choice = Some(Interactive::Never),
                    "list" => match set_mode(&mut mode, Mode::List) {
                        Ok(()) => {}
                        Err(message) => return ParseResult::Error(message),
                    },
                    "restore" => match set_mode(&mut mode, Mode::Restore) {
                        Ok(()) => {}
                        Err(message) => return ParseResult::Error(message),
                    },
                    "remove" => match set_mode(&mut mode, Mode::Purge) {
                        Ok(()) => {}
                        Err(message) => return ParseResult::Error(message),
                    },
                    "empty" => match set_mode(&mut mode, Mode::Empty) {
                        Ok(()) => {}
                        Err(message) => return ParseResult::Error(message),
                    },
                    "trash-dir" => {
                        index += 1;
                        match args.get(index) {
                            Some(value) => options.trash_dirs.push(PathBuf::from(value)),
                            None => {
                                return ParseResult::Error(
                                    "--trash-dir requires a directory".to_string(),
                                )
                            }
                        }
                    }
                    _ => {
                        // A "--trash-dir=DIR" spelling is accepted as well.
                        if let Some(value) = long.strip_prefix("trash-dir=") {
                            options.trash_dirs.push(PathBuf::from(value));
                        } else {
                            // Unknown dashed arguments are deliberately kept as literal
                            // operands. This is the safety contract inherited upstream.
                            options.operands.push(arg.clone());
                        }
                    }
                }
                index += 1;
                continue;
            }

            if is_short_cluster(arg) {
                for flag in arg[1..].chars() {
                    match flag {
                        'f' => {
                            force_seen = true;
                            interactive_choice = Some(Interactive::Never);
                        }
                        'i' => interactive_choice = Some(Interactive::Always),
                        'I' => interactive_choice = Some(Interactive::Once),
                        'r' | 'R' => options.recursive = true,
                        'd' => options.dir = true,
                        'v' => options.verbose = true,
                        'x' => options.one_file_system = true,
                        'P' => {} // documented no-op
                        _ => unreachable!("is_short_cluster only accepts known flags"),
                    }
                }
                index += 1;
                continue;
            }
        }

        options.operands.push(arg.clone());
        index += 1;
    }

    options.force = force_seen;
    options.interactive = interactive_choice.unwrap_or(Interactive::Never);
    options.mode = mode.unwrap_or(Mode::Remove);

    ParseResult::Run(options)
}

/// Record the requested mode, rejecting conflicting combinations.
fn set_mode(mode: &mut Option<Mode>, requested: Mode) -> Result<(), String> {
    match mode {
        None => {
            *mode = Some(requested);
            Ok(())
        }
        Some(current) if *current == requested => Ok(()),
        Some(current) => Err(format!(
            "{} cannot be combined with {}",
            mode_name(*current),
            mode_name(requested)
        )),
    }
}

/// The command-line spelling of a mode, used in error messages.
fn mode_name(mode: Mode) -> &'static str {
    match mode {
        Mode::Remove => "the default mode",
        Mode::List => "--list",
        Mode::Restore => "--restore",
        Mode::Purge => "--remove",
        Mode::Empty => "--empty",
    }
}

/// `-h`/`--help` and `-V`/`--version` win wherever they appear before `--`,
/// matching the behavior of the original tool.
pub fn command_mode(args: &[String]) -> CommandMode {
    for arg in args {
        match arg.as_str() {
            "--" => break,
            "-h" | "--help" => return CommandMode::Help,
            "-V" | "--version" => return CommandMode::Version,
            _ => {}
        }
    }
    CommandMode::Run
}

fn is_short_cluster(arg: &str) -> bool {
    let Some(flags) = arg.strip_prefix('-') else {
        return false;
    };
    if flags.is_empty() || flags.starts_with('-') {
        return false;
    }
    flags.chars().all(|flag| SHORT_OPTIONS.contains(flag))
}

#[cfg(test)]
mod tests {
    use super::{command_mode, parse, CommandMode, Interactive, Mode, ParseResult};
    use std::path::PathBuf;

    fn args(values: &[&str]) -> Vec<String> {
        values.iter().map(|value| value.to_string()).collect()
    }

    #[test]
    fn detects_help_and_version_before_operands() {
        assert_eq!(command_mode(&args(&["--help"])), CommandMode::Help);
        assert_eq!(command_mode(&args(&["-V"])), CommandMode::Version);
        assert_eq!(command_mode(&args(&["--", "--help"])), CommandMode::Run);
    }

    #[test]
    fn parses_force_recursive_and_verbose_clusters() {
        let result = parse(&args(&["-rfv", "dir", "-P"]));
        let ParseResult::Run(options) = result else {
            panic!("expected run");
        };
        assert!(options.force);
        assert!(options.recursive);
        assert!(options.verbose);
        assert_eq!(options.operands, vec!["dir"]);
    }

    #[test]
    fn last_of_force_interactive_and_once_wins() {
        // Matches GNU rm: -i -f is silent, -f -i prompts.
        let ParseResult::Run(options) = parse(&args(&["-if", "x"])) else {
            panic!("expected run");
        };
        assert!(options.force);
        assert_eq!(options.interactive, Interactive::Never);

        let ParseResult::Run(options) = parse(&args(&["-fi", "x"])) else {
            panic!("expected run");
        };
        assert!(options.force);
        assert_eq!(options.interactive, Interactive::Always);
    }

    #[test]
    fn last_interactive_choice_wins() {
        let ParseResult::Run(options) = parse(&args(&["-I", "-i", "x"])) else {
            panic!("expected run");
        };
        assert_eq!(options.interactive, Interactive::Always);

        let ParseResult::Run(options) = parse(&args(&["-i", "-I", "x"])) else {
            panic!("expected run");
        };
        assert_eq!(options.interactive, Interactive::Once);
    }

    #[test]
    fn parses_interactive_long_forms() {
        let ParseResult::Run(options) = parse(&args(&["--interactive=once", "x"])) else {
            panic!("expected run");
        };
        assert_eq!(options.interactive, Interactive::Once);

        let ParseResult::Run(options) = parse(&args(&["--interactive", "x"])) else {
            panic!("expected run");
        };
        assert_eq!(options.interactive, Interactive::Always);
    }

    #[test]
    fn keeps_unknown_dashed_args_as_operands() {
        let ParseResult::Run(options) = parse(&args(&["--bogus", "-W", "file"])) else {
            panic!("expected run");
        };
        assert_eq!(options.operands, vec!["--bogus", "-W", "file"]);
    }

    #[test]
    fn treats_args_after_double_dash_as_literal_operands() {
        let ParseResult::Run(options) = parse(&args(&["--", "-rf", "--force"])) else {
            panic!("expected run");
        };
        assert_eq!(options.operands, vec!["-rf", "--force"]);
    }

    #[test]
    fn parses_root_and_tmp_options() {
        let ParseResult::Run(options) = parse(&args(&["--no-preserve-root", "--trash-tmp", "x"]))
        else {
            panic!("expected run");
        };
        assert!(!options.preserve_root);
        assert!(options.trash_tmp);
    }

    #[test]
    fn parses_management_modes() {
        for (flag, expected) in [
            ("--list", Mode::List),
            ("--restore", Mode::Restore),
            ("--remove", Mode::Purge),
            ("--empty", Mode::Empty),
        ] {
            let ParseResult::Run(options) = parse(&args(&[flag, "x"])) else {
                panic!("expected run");
            };
            assert_eq!(options.mode, expected);
            assert_eq!(options.operands, vec!["x"]);
        }
    }

    #[test]
    fn defaults_to_the_remove_mode() {
        let ParseResult::Run(options) = parse(&args(&["file"])) else {
            panic!("expected run");
        };
        assert_eq!(options.mode, Mode::Remove);
    }

    #[test]
    fn rejects_conflicting_management_modes() {
        assert!(matches!(
            parse(&args(&["--list", "--empty"])),
            ParseResult::Error(_)
        ));
        assert!(matches!(
            parse(&args(&["--restore", "--remove"])),
            ParseResult::Error(_)
        ));
    }

    #[test]
    fn allows_the_same_mode_twice() {
        let ParseResult::Run(options) = parse(&args(&["--list", "--list"])) else {
            panic!("expected run");
        };
        assert_eq!(options.mode, Mode::List);
    }

    #[test]
    fn parses_trash_dir_in_both_spellings() {
        let ParseResult::Run(options) = parse(&args(&["--trash-dir", "/tmp/trash"])) else {
            panic!("expected run");
        };
        assert_eq!(options.trash_dirs, vec![PathBuf::from("/tmp/trash")]);

        let ParseResult::Run(options) = parse(&args(&["--trash-dir=/tmp/other"])) else {
            panic!("expected run");
        };
        assert_eq!(options.trash_dirs, vec![PathBuf::from("/tmp/other")]);
    }

    #[test]
    fn rejects_trash_dir_without_a_value() {
        assert!(matches!(
            parse(&args(&["--trash-dir"])),
            ParseResult::Error(_)
        ));
    }
}
