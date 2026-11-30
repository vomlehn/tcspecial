//! Running a Python test suite under `cargo test`, shared by the examples
//! whose ground stations are Python: each example's `tests/python.rs`
//! takes this file in with `#[path]`.
//!
//! What the Python is built on is built first: see `bridges.rs`.

#[path = "bridges.rs"]
mod bridges;

use std::path::Path;
use std::process::Command;

/// Runs one suite of `unittest` tests, what the Python is built on built
/// first, and fails with what it said.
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
    let ran = Command::new("python3")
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
    assert!(ran.status.success(), "{directory}:\n{said}");
    assert!(said.contains("OK"), "{directory}:\n{said}");
}
