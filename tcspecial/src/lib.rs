//! The TCSpecial Flight Executive (tcspecial): spacecraft command interpreter
//! and data handler manager
//!
//! The Flight Executive is flight software: it runs on the spacecraft and
//! manages communication between ground operations and devices.

pub mod beacon_send;
/// Finding a program tcspecial runs, beside its own executable.
pub mod beside;
// What the binary is: see command_line::main.
pub mod command_line;
pub mod config;
pub mod endpoint;
pub mod exclusive;
// The checks that no test code is flying, before the first beacon.
pub mod flight_checks;
pub mod node;
pub mod runtime;
pub mod segsend;
pub mod state;
pub mod telemetry_log;
// The visual window, which never flies: see the `visual` feature.
#[cfg(feature = "visual")]
pub mod visual;

pub use beacon_send::*;
pub use config::*;
pub use endpoint::*;
#[cfg(feature = "device-file")]
pub use node::device::device_file::*;
#[cfg(feature = "i2c")]
pub use node::device::i2c::*;
#[cfg(feature = "raw")]
pub use node::device::network::raw::*;
pub use node::device::network::tcp::*;
pub use node::device::network::udp::*;
#[cfg(target_os = "linux")]
pub use node::device::network::unix::*;
pub use node::device::network::*;
#[cfg(feature = "serial")]
pub use node::device::serial::*;
#[cfg(feature = "spi")]
pub use node::device::spi::*;
pub use telemetry_log::*;

/// Starts something, waiting out a program that is still being written.
///
/// `Text file busy` -- `os error 26` -- is what `exec` answers while anything
/// holds the program open for writing, and in a test binary that includes this
/// process itself: a test in another thread writes a simulated program, and a
/// third thread forks between its own fork and its exec, so the fork inherits
/// the open descriptor and the program cannot be run until it is closed. The
/// descriptor goes as soon as that exec happens, so the condition lasts
/// microseconds and has nothing to do with what is being tested.
///
/// Only for the tests, and only around starting a program from a file a test
/// has just written. Nothing in flight does that: a mission's app is installed
/// before the vehicle is powered, and `Text file busy` there would be a real
/// fault worth reporting rather than waiting out.
///
/// # Arguments
///
/// * `start` - What starts the program, tried again after 5 ms each time it
///             fails with `os error 26`, up to 200 times and once more.
///
/// # Returns
///
/// What `start` returned the first time it did not fail as busy, or on the
/// last try.
///
/// # Errors
///
/// Whatever `start` failed with, busy included if it was still busy on the
/// last try.
#[cfg(test)]
pub(crate) fn when_not_busy<T>(
    mut start: impl FnMut() -> Result<T, String>,
) -> Result<T, String> {
    for _ in 0..200 {
        match start() {
            Err(why) if why.contains("os error 26") => {
                tcsos::thread::sleep(tcsos::time::Duration::from_millis(5));
            }
            said => return said,
        }
    }
    start()
}
