//! The test segsend reads an argument that starts with `-` as an option,
//! never as a file to delete: `segsend --help` once deleted a file called
//! `--help`.

use tcsos::process::Command;

/// Whether a file is there.
///
/// # Arguments
///
/// * `path` - The file.
///
/// # Returns
///
/// True where it is.
///
/// # Panics
///
/// If it cannot be looked for.
fn there(path: &std::path::Path) -> bool {
    tcsos::fs::exists(path).expect("looked for")
}

/// Runs segsend in `dir` with `args`.
///
/// # Arguments
///
/// * `dir`  - Where it runs, holding the files it might delete.
/// * `args` - Its arguments.
///
/// # Returns
///
/// Its status code, and what it said on stdout and on stderr.
///
/// # Panics
///
/// If it cannot be run.
fn segsend(dir: &std::path::Path, args: &[&str]) -> (i32, String, String) {
    let ran = Command::new(env!("CARGO_BIN_EXE_segsend"))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("segsend runs");
    (
        ran.status.code().expect("it exits"),
        String::from_utf8_lossy(&ran.stdout).into_owned(),
        String::from_utf8_lossy(&ran.stderr).into_owned(),
    )
}

/// `--help` and `-h` print how it is run and delete nothing, even a file
/// of that name.
#[test]
fn help_is_help_and_deletes_nothing() {
    let dir = tempfile::tempdir().expect("a directory");
    for flag in ["--help", "-h"] {
        let file = dir.path().join(flag);
        tcsos::fs::write(&file, "kept").expect("written");
        let (code, out, _) = segsend(dir.path(), &[flag]);
        assert_eq!(code, 0, "{flag}");
        assert!(out.contains("usage: segsend"), "{flag}: {out}");
        assert!(there(&file), "{flag}: the file named {flag} was deleted");
    }
}

/// An option it does not take is refused by name, and deletes nothing;
/// after `--` the same name is a file, and is deleted.
#[test]
fn an_unknown_option_is_refused_and_dash_dash_ends_options() {
    let dir = tempfile::tempdir().expect("a directory");
    let file = dir.path().join("--version");
    tcsos::fs::write(&file, "kept").expect("written");

    let (code, _, err) = segsend(dir.path(), &["--version"]);
    assert_eq!(code, 2);
    assert!(
        err.contains("--version is not an option segsend takes"),
        "{err}"
    );
    assert!(there(&file), "a refused option deleted a file");

    let (code, _, err) = segsend(dir.path(), &["--", "--version"]);
    assert_eq!(code, 0, "{err}");
    assert!(!there(&file), "after --, the file should be deleted");
}

/// A segment as tcspecial hands it -- one path -- is deleted; none, or
/// two, are refused.
#[test]
fn one_segment_is_deleted_and_other_counts_refused() {
    let dir = tempfile::tempdir().expect("a directory");
    let segment = dir.path().join("log-0001.segsend");
    tcsos::fs::write(&segment, "filled").expect("written");
    let named = segment.display().to_string();

    let (code, _, _) = segsend(dir.path(), &[]);
    assert_eq!(code, 2);
    let (code, _, _) = segsend(dir.path(), &[&named, &named]);
    assert_eq!(code, 2);
    assert!(there(&segment), "two names refused, nothing deleted");

    let (code, _, err) = segsend(dir.path(), &[&named]);
    assert_eq!(code, 0, "{err}");
    assert!(!there(&segment));
}
