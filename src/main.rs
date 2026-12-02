//! An `rm`-compatible CLI that moves files to the trash instead of deleting
//! them, except for paths under the temporary directory which are deleted
//! permanently.

mod manage;
mod options;
mod removal;

use std::env;
use std::fs;
use std::io::{self, Write};
use std::path::Path;
use std::process;
use trash::Error;

use options::{Interactive, Mode, Options, ParseResult};
use removal::{action_for, describe, is_temp_dir_root, normalize, remove_permanently, Action};

const ERROR_PREFIX: &str = "trash";
const USAGE: &str = "Usage: trash [OPTION]... <file>...";
const HELP_TEXT: &str = "\
trash-cli-rs - rm-compatible safe deletion

Move FILEs to the system trash instead of deleting them permanently.
Files under the system temporary directory are deleted permanently by default.

Usage:
  trash [OPTION]... <file>...
  trash --list
  trash --restore <pattern>...
  trash --remove <pattern>...
  trash --empty
  trash --help
  trash --version

Options:
  -f, --force           ignore nonexistent files, never prompt (a later -i/-I wins)
  -i                    prompt before every removal
  -I                    prompt once before removing recursively or more than 3 files
      --interactive[=WHEN]  prompt according to WHEN: never, once (-I), or always (-i)
  -r, -R, --recursive   remove directories and their contents recursively
  -d, --dir             remove empty directories
  -v, --verbose         explain what is being done
  -x, --one-file-system accepted for rm compatibility (no effect for single paths)
      --preserve-root   do not remove '/' or the temporary directory root (default)
      --no-preserve-root  allow removing '/' or the temporary directory root
      --trash-tmp       override the default: trash files in /tmp too
  -P                    accepted as a no-op for macOS/BSD compatibility
  -h, --help            display this help and exit
  -V, --version         output version information and exit

  --                    treat all remaining arguments as literal file names

Trash management:
      --list            list the files currently in the trash
      --restore <pattern>...  restore trashed files matching the patterns
      --remove <pattern>...   permanently delete trashed files matching the patterns
      --empty           permanently delete everything in the trash (asks y/N)
      --trash-dir <dir> limit the management modes to one trash directory

A pattern is a path, a path prefix, a file name, or a glob with '*' and '?'.
By default this tool is safe: operands outside /tmp are moved to the trash so
they can be recovered. Operands inside /tmp are removed permanently because
they are already temporary. Use --trash-tmp to trash them anyway.

To remove a file whose name starts with '-', use '--' or an explicit path:
  trash -- -rf
  trash ./-rf
";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    let options = match options::parse(&args) {
        ParseResult::Help => {
            println!("{HELP_TEXT}");
            return;
        }
        ParseResult::Version => {
            println!("{}", env!("CARGO_PKG_VERSION"));
            return;
        }
        ParseResult::Error(message) => {
            eprintln!("{ERROR_PREFIX}: {message}");
            process::exit(1);
        }
        ParseResult::Run(options) => options,
    };

    let exit_code = run(options);
    if exit_code != 0 {
        process::exit(exit_code);
    }
}

fn run(options: Options) -> i32 {
    let scope = if options.trash_dirs.is_empty() {
        None
    } else {
        Some(options.trash_dirs.as_slice())
    };

    match options.mode {
        Mode::List => {
            if !options.operands.is_empty() {
                eprintln!("{ERROR_PREFIX}: --list does not take operands");
                return 1;
            }
            manage::list(scope)
        }
        Mode::Restore => {
            if options.operands.is_empty() {
                eprintln!("{ERROR_PREFIX}: --restore requires at least one pattern");
                return 1;
            }
            manage::restore(&options.operands, scope)
        }
        Mode::Purge => {
            if options.operands.is_empty() {
                eprintln!("{ERROR_PREFIX}: --remove requires at least one pattern");
                return 1;
            }
            manage::purge(&options.operands, scope, options.force)
        }
        Mode::Empty => {
            if !options.operands.is_empty() {
                eprintln!("{ERROR_PREFIX}: --empty does not take operands");
                return 1;
            }
            manage::empty(scope)
        }
        Mode::Remove => run_remove(options),
    }
}

/// The rm-compatible mode: move every operand to the trash.
fn run_remove(options: Options) -> i32 {
    if options.operands.is_empty() {
        eprintln!("{USAGE}");
        return 1;
    }

    // -I: one confirmation for the whole command, not one per operand.
    if options.interactive == Interactive::Once && (options.recursive || options.operands.len() > 3)
    {
        let count = options.operands.len();
        let prompt = format!(
            "{ERROR_PREFIX}: remove {} argument{}? ",
            count,
            if count == 1 { "" } else { "s" }
        );
        if !confirm(&prompt) {
            return 0;
        }
    }

    let mut has_error = false;

    for operand in &options.operands {
        match remove_one(Path::new(operand), &options) {
            Ok(()) => {}
            Err(message) => {
                eprintln!("{ERROR_PREFIX}: {operand}: {message}");
                has_error = true;
            }
        }
    }

    i32::from(has_error)
}

/// Handle a single operand. `Ok` means removed, skipped or declined; `Err`
/// carries the message shown after `trash: <operand>:`.
fn remove_one(path: &Path, options: &Options) -> Result<(), String> {
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(err) if err.kind() == io::ErrorKind::NotFound && options.force => return Ok(()),
        Err(err) if err.kind() == io::ErrorKind::NotFound => {
            return Err("No such file or directory".to_string())
        }
        Err(err) => return Err(err.to_string()),
    };

    let is_dir = metadata.file_type().is_dir();
    let is_symlink = metadata.file_type().is_symlink();

    if options.preserve_root {
        if normalize(path).parent().is_none() {
            return Err("refusing to remove the root directory".to_string());
        }
        if is_temp_dir_root(path) {
            return Err("refusing to remove the temporary directory".to_string());
        }
    }

    if is_dir && !options.recursive && !options.dir {
        return Err("Is a directory".to_string());
    }
    if is_dir && options.dir && !options.recursive {
        let has_entries = fs::read_dir(path)
            .map_err(|err| err.to_string())?
            .next()
            .is_some();
        if has_entries {
            return Err("Directory not empty".to_string());
        }
    }

    if options.interactive == Interactive::Always {
        let prompt = format!(
            "{ERROR_PREFIX}: remove {} '{}'? ",
            describe(is_dir, is_symlink),
            path.display()
        );
        if !confirm(&prompt) {
            return Ok(());
        }
    }

    let action = action_for(path, options);
    match action {
        Action::Trash => trash::delete(path).map_err(|err| format_error(&err))?,
        Action::Permanent => remove_permanently(path, is_dir).map_err(|err| err.to_string())?,
    }

    if options.verbose {
        match action {
            Action::Trash => println!("trashed '{}'", path.display()),
            Action::Permanent => println!("removed '{}'", path.display()),
        }
    }

    Ok(())
}

/// GNU rm-style confirmation: only answers starting with `y` or `Y` accept.
fn confirm(prompt: &str) -> bool {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut answer = String::new();
    if io::stdin().read_line(&mut answer).is_err() {
        return false;
    }
    manage::is_yes(&answer)
}

fn format_error(err: &Error) -> String {
    match err {
        Error::CouldNotAccess { target: _ } => "No such file or directory".to_string(),
        Error::CanonicalizePath { original: _ } => "No such file or directory".to_string(),
        Error::Unknown { description } => description.clone(),
        Error::Os { description, .. } => description.clone(),
        #[cfg(all(
            unix,
            not(target_os = "macos"),
            not(target_os = "ios"),
            not(target_os = "android")
        ))]
        Error::FileSystem { path: _, source } => source.to_string(),
        Error::TargetedRoot => "cannot remove root directory".to_string(),
        Error::ConvertOsString { original } => format!("invalid path: {:?}", original),
        Error::RestoreCollision { .. } => "restore collision".to_string(),
        Error::RestoreTwins { .. } => "restore twins".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::{confirm, run};
    use crate::options::Options;

    #[test]
    fn empty_operands_is_a_usage_error() {
        assert_eq!(run(Options::default()), 1);
    }

    #[test]
    fn confirm_accepts_only_y_prefix() {
        // With an empty/closed stdin, confirm must decline rather than hang.
        assert!(!confirm("prompt? "));
    }
}
