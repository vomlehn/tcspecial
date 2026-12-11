//! The C library the tests of C and C++ programs link with, built for the
//! test that asks.

use std::path::PathBuf;
use std::process::Command;

/// The path cargo says it built a file at, from what `cargo build
/// --message-format=json` wrote: the quoted path among its artifacts that
/// ends in the file's name.
///
/// Asked of cargo rather than worked out from where the test is, which is
/// a guess about cargo's layout: cargo 1.100 moved the tests out of the
/// directory the static library is in, and the guess named a directory the
/// library was never in.
///
/// # Arguments
///
/// * `json` - What cargo wrote.
/// * `file` - The file's name, such as `libtcsmoc_c.a`.
///
/// # Returns
///
/// Its path; none where cargo reported no such file.
fn reported(json: &str, file: &str) -> Option<PathBuf> {
    let end = format!("/{file}\"");
    json.match_indices(&end).find_map(|(at, _)| {
        let start = json[..at].rfind('"')? + 1;
        Some(PathBuf::from(&json[start..at + end.len() - 1]))
    })
}

/// Builds `libtcsmoc_c.a` from the source as it is now, and says where it
/// is.
///
/// `cargo test` builds tcsmoc-c for its tests as an rlib, and leaves the
/// static library as the last `cargo build` left it, so a test that linked
/// whatever was there could pass against a library older than the change
/// it was meant to test. Built here, with the cargo and the profile the
/// test runs with, it is this source's; and found where cargo says it put
/// it. The profile is release where the test was built without debug
/// assertions, which only the release profile leaves out.
///
/// # Returns
///
/// The library's path.
///
/// # Panics
///
/// If cargo cannot be run, the library does not build, or cargo reports
/// no library, or none where it said.
pub fn tcsmoc_c_library() -> PathBuf {
    let mut build = Command::new(env!("CARGO"));
    build.args([
        "build",
        "--quiet",
        "-p",
        "tcsmoc-c",
        "--lib",
        "--message-format=json",
    ]);
    if !cfg!(debug_assertions) {
        build.arg("--release");
    }
    let built = build.output().expect("cargo runs");
    assert!(
        built.status.success(),
        "tcsmoc-c does not build:\n{}",
        String::from_utf8_lossy(&built.stderr)
    );
    let library =
        reported(&String::from_utf8_lossy(&built.stdout), "libtcsmoc_c.a")
            .expect("cargo says where it put libtcsmoc_c.a");
    assert!(
        tcsos::fs::is_file(&library),
        "{} is not where cargo said it put it",
        library.display()
    );
    library
}
