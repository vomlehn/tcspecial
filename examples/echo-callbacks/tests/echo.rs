//! echo-callbacks' programs, in Rust, C, C++ and Python, each echo both
//! samples as they are written, the same byte for byte, and each fails,
//! saying where, on a sample out of the echo's layout. See
//! `../echo-common/checks.rs`.

#[path = "../../echo-common/checks.rs"]
mod checks;

/// The Rust program echoes both samples, and its check catches a
/// difference.
#[test]
fn the_rust_program_echoes_the_samples() {
    checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-callbacks"));
    checks::a_difference_is_reported(&[env!("CARGO_BIN_EXE_echo-callbacks")]);
}

/// The Python program echoes both samples as the Rust one does, and its
/// check catches a difference.
#[test]
fn the_python_program_echoes_the_same() {
    let echoes =
        checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-callbacks"));
    checks::python_echoes_the_same("echo-callbacks", &echoes);
}

/// The C program, built as C and as C++, and the C++ program echo both
/// samples as the Rust one does, and each one's check catches a
/// difference.
#[test]
fn the_c_and_cpp_programs_echo_the_same() {
    let echoes =
        checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-callbacks"));
    checks::c_and_cpp_echo_the_same("echo-callbacks", &echoes);
}
