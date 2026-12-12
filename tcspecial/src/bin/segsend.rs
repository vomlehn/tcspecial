//! segsend: what tcspecial hands each filled telemetry log segment to.
//!
//! `segsend <file>`. tcspecial runs it, from beside its own executable, once
//! for every segment a log has filled, with the segment's name -- renamed out
//! of the log by then, ending in `.segsend` -- and waits for it to finish
//! before running it on the next. See `tcspecial::segsend`.
//!
//! A mission puts its own program here, one that sends the file to the
//! ground. This one is for testing, and deletes the file: what it shows is
//! that every filled segment reaches it, and a log directory that empties as
//! the vehicle runs is the evidence.
//!
//! An argument that starts with `-` is an option, never a file to delete:
//! `--help` once deleted a file of that name. `--` ends the options, for a
//! file whose name does start with one.

use tcsos::process::ExitCode;

/// How segsend is run, for `--help` and for a command line it refuses.
const USAGE: &str = "usage: segsend [--] FILE

Deletes FILE, a filled telemetry log segment tcspecial hands it. This is
the test segsend; a mission puts its own, which sends the segment to the
ground, in its place.

  --           what follows is the file, even where it starts with -
  -h, --help   print this, and exit";

/// What the command line asks for.
enum Asked {
    /// The usage, on stdout.
    Help,
    /// The file to delete.
    Delete(std::ffi::OsString),
    /// Nothing it can do: why, to say with the usage on stderr.
    Refused(String),
}

/// Reads the command line, without touching any file.
///
/// # Arguments
///
/// * `args` - The arguments, the program's name left out.
///
/// # Returns
///
/// What they ask for.
fn asked(args: impl IntoIterator<Item = std::ffi::OsString>) -> Asked {
    let mut file = None;
    let mut options = true;
    for arg in args {
        let text = arg.to_string_lossy();
        if options && text == "--" {
            options = false;
        } else if options && (text == "-h" || text == "--help") {
            return Asked::Help;
        } else if options && text.starts_with('-') && text != "-" {
            return Asked::Refused(format!(
                "{text} is not an option segsend takes; to delete a file \
                 whose name starts with -, put -- before it"
            ));
        } else if file.is_none() {
            file = Some(arg);
        } else {
            return Asked::Refused(
                "give it one file, the filled segment to send, not more"
                    .to_string(),
            );
        }
    }
    match file {
        Some(file) => Asked::Delete(file),
        None => Asked::Refused(
            "give it one file, the filled segment to send".to_string(),
        ),
    }
}

/// Deletes the one file named on the command line, the filled segment.
///
/// # Returns
///
/// Success once the file is deleted or the usage printed; 2 for a command
/// line it refuses, and failure for a file that cannot be deleted, each
/// said on stderr.
fn main() -> ExitCode {
    match asked(tcsos::env::args_os().skip(1)) {
        Asked::Help => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Asked::Refused(why) => {
            eprintln!("segsend: {why}\n{USAGE}");
            ExitCode::from(2)
        }
        Asked::Delete(file) => match tcsos::fs::remove_file(&file) {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!(
                    "segsend: {} could not be deleted: {e}",
                    std::path::Path::new(&file).display()
                );
                ExitCode::FAILURE
            }
        },
    }
}
