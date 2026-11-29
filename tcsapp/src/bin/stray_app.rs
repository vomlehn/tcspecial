//! An app that misuses the standard streams, for tcsapp's own tests: see
//! `tests/std_streams.rs`. Not one of the five the app node types are tested
//! with, and not installed.
//!
//! An `app_device_veh` that, once it holds its interfaces, prints to stdout
//! and stderr and reads stdin, which is what a careless app does. It then
//! says, as gateway data, how many bytes stdin gave, and echoes device data as
//! gateway data -- until a packet says `panic`, when it panics.

use std::io::Read;
use tcsos::process::ExitCode;

use tcsapp::app::{complain, AppDeviceVeh};

/// Prints, reads stdin, reports what it read, then echoes until told to
/// panic.
///
/// # Returns
///
/// Success when the interface ends, failure when the interfaces are not this
/// kind's or a packet cannot be read or written.
fn main() -> ExitCode {
    let mut app = match AppDeviceVeh::inherited() {
        Ok(app) => app,
        Err(why) => {
            complain(&format!("stray_app: {why}"));
            return ExitCode::FAILURE;
        }
    };
    println!("stray text on stdout");
    eprintln!("stray text on stderr");
    let mut stdin = Vec::new();
    let read = std::io::stdin().read_to_end(&mut stdin);
    let report = format!("stdin gave {:?}", read.map(|_| stdin.len()).ok());
    if app.device.write_gateway(report.as_bytes()).is_err() {
        return ExitCode::FAILURE;
    }
    loop {
        match app.device.read_device() {
            Ok(Some(data)) if data == b"panic" => panic!("asked to panic"),
            Ok(Some(data)) => {
                if app.device.write_gateway(&data).is_err() {
                    return ExitCode::FAILURE;
                }
            }
            Ok(None) => return ExitCode::SUCCESS,
            Err(_) => return ExitCode::FAILURE,
        }
    }
}
