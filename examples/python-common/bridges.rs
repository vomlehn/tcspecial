//! Building what the Python ground packages are built on, for the tests
//! that run them: libtcsmoc-c, which they read a configuration's links
//! through, and tcsmoc-python's extension module, `tcsprotocol._rust`,
//! which says what a beacon and a ping are. Each test that runs Python
//! takes this file in with `#[path]`.
//!
//! `cargo test` does not build a cdylib for a test, so a fresh checkout
//! would have neither, and a checkout built before could have one older
//! than the source: each test builds both first, as they are now, where
//! the Python looks for them, as `tcspecial/tests/consolidator.rs` builds
//! its static library.

use std::path::Path;
use std::process::Command;
use std::sync::Once;

/// Builds libtcsmoc-c and tcsmoc-python from the source as it is now, in
/// the profile this test was built in, once in this test's process.
///
/// # Panics
///
/// If cargo cannot be run or either does not build.
pub fn build() {
    static BUILT: Once = Once::new();
    BUILT.call_once(|| {
        let test = std::env::current_exe().expect("where this test is");
        let profile = test
            .parent()
            .and_then(Path::parent)
            .and_then(Path::file_name)
            .and_then(|name| name.to_str())
            .expect("the target directory's profile");
        let mut build = Command::new(env!("CARGO"));
        build.args([
            "build",
            "--quiet",
            "-p",
            "tcsmoc-c",
            "-p",
            "tcsmoc-python",
            "--lib",
        ]);
        if profile == "release" {
            build.arg("--release");
        }
        let built = build.output().expect("cargo runs");
        assert!(
            built.status.success(),
            "tcsmoc-c or tcsmoc-python does not build:\n{}",
            String::from_utf8_lossy(&built.stderr)
        );
    });
}
