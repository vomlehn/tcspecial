//! What the build tcs-memory belongs to was made with, for naming the
//! baselines it measures: tcs-memory is built in the same cargo run as the
//! tcspecial it measures, so what cargo tells this script is what that
//! tcspecial was built with.

use std::process::Command;

/// Hands the target, the profile, the flags and the compiler's version to
/// the crate as environment variables at compile time.
fn main() {
    let target = std::env::var("TARGET").unwrap_or_default();
    let profile = std::env::var("PROFILE").unwrap_or_default();
    // Cargo's flags for this build, separated by 0x1f: see "Environment
    // variables Cargo sets for build scripts".
    let flags = std::env::var("CARGO_ENCODED_RUSTFLAGS")
        .unwrap_or_default()
        .replace('\u{1f}', " ");
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".into());
    let version = Command::new(rustc)
        .arg("-V")
        .output()
        .ok()
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|v| v.trim().to_string())
        .unwrap_or_default();
    println!("cargo:rustc-env=TCS_MEMORY_TARGET={target}");
    println!("cargo:rustc-env=TCS_MEMORY_PROFILE={profile}");
    println!("cargo:rustc-env=TCS_MEMORY_RUSTFLAGS={flags}");
    println!("cargo:rustc-env=TCS_MEMORY_RUSTC={version}");
    println!("cargo:rerun-if-env-changed=CARGO_ENCODED_RUSTFLAGS");
    println!("cargo:rerun-if-env-changed=RUSTC");
}
