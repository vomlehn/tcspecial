//! The Python's own tests, run where the Rust's are.
//!
//! Three suites: the libraries' in `python/tests`, which say each Rust test of
//! `tcsmoc::beacon`, `tcs-ui` and the ping format again, with the same
//! figures; this example's, beside `ping_gateway.py`; and what it shares with
//! ping-yamcs, the ping link and the window, in `examples/ping-common`. Run
//! under `cargo test` so that a change to the Rust that the Python has not
//! followed fails where the Rust change is being tested.

#[path = "../../python-common/suite.rs"]
mod suite;

use suite::suite;

#[test]
fn the_python_libraries_pass_their_tests() {
    suite("python/tests", "test_*.py", "python");
}

#[test]
fn tcs_uis_python_passes_its_tests() {
    suite("tcs-ui/python/tests", "test_*.py", "tcs-ui/python");
}

#[test]
fn the_ping_examples_python_passes_its_tests() {
    suite("examples/ping", "test_*.py", "examples/ping");
}

#[test]
fn what_the_ping_examples_share_passes_its_tests() {
    suite("examples/ping-common", "test_*.py", "examples/ping-common");
}

/// Whether a program can open a display.
///
/// # Arguments
///
/// * `name` - The display, as `DISPLAY` gives it.
///
/// # Returns
///
/// Whether xdpyinfo could connect to it.
fn opens(name: &str) -> bool {
    std::process::Command::new("xdpyinfo")
        .env_remove("WAYLAND_DISPLAY")
        .env("DISPLAY", name)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .is_ok_and(|ended| ended.success())
}

#[test]
fn a_suite_has_a_display_of_its_own_that_ends_with_it() {
    let display = suite::display::Display::start();
    let Some(name) = display.name().map(str::to_owned) else {
        eprintln!("no Xephyr, or no display to open its window on: skipped");
        return;
    };
    assert_ne!(
        Some(name.as_str()),
        std::env::var("DISPLAY").ok().as_deref()
    );
    assert!(opens(&name), "{name} takes connections once it is named");
    let other = suite::display::Display::start();
    assert_ne!(other.name(), Some(name.as_str()), "each has its own");
    drop(display);
    assert!(!opens(&name), "{name} is gone once its suite is done");
}
