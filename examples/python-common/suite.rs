//! Running a Python test suite under `cargo test`, shared by the examples
//! whose ground stations are Python: each example's `tests/python.rs`
//! takes this file in with `#[path]`.
//!
//! What the Python is built on is built first: see `bridges.rs`. Each
//! suite runs on an X display of its own, started for it and ended after
//! it: see `display.rs`.

#[path = "bridges.rs"]
mod bridges;
#[path = "display.rs"]
pub mod display;

use std::path::Path;
use std::process::Command;

/// Runs one suite of `unittest` tests, what the Python is built on built
/// first, on a display of its own, and fails with what it said.
///
/// # Arguments
///
/// * `directory` - Where the tests are, from the repository's root.
/// * `pattern`   - Which files in it are tests, as a glob.
/// * `top`       - The top of the package tree the tests import from.
///
/// # Panics
///
/// If what the Python is built on does not build, python3 cannot be run,
/// or the suite does not pass.
pub fn suite(directory: &str, pattern: &str, top: &str) {
    bridges::build();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let display = display::Display::start();
    let mut python = Command::new("python3");
    display.give(&mut python);
    let ran = python
        .current_dir(&root)
        .args([
            "-m", "unittest", "discover", "-s", directory, "-p", pattern, "-t",
            top,
        ])
        .output()
        .expect("python3 runs: the example's ground station is Python 3");
    let said = format!(
        "{}{}",
        String::from_utf8_lossy(&ran.stdout),
        String::from_utf8_lossy(&ran.stderr)
    );
    // Which display it had, or none, which skips the tests that open a
    // window: said, since that is the first question a failure asks.
    let on = display.name().unwrap_or("no display");
    assert!(ran.status.success(), "{directory} on {on}:\n{said}");
    assert!(said.contains("OK"), "{directory} on {on}:\n{said}");
}
