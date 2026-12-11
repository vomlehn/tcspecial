//! echo-tree's programs, in Rust and in Python, each echo both samples as
//! they are written, the same byte for byte, and each fails, saying where,
//! on a sample out of the echo's layout. See `../echo-common/checks.rs`.

#[path = "../../echo-common/checks.rs"]
mod checks;

/// The Rust program echoes both samples, and its check catches a
/// difference.
#[test]
fn the_rust_program_echoes_the_samples() {
    checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-tree"));
    checks::a_difference_is_reported(&[env!("CARGO_BIN_EXE_echo-tree")]);
}

/// The Python program echoes both samples as the Rust one does, and its
/// check catches a difference.
#[test]
fn the_python_program_echoes_the_same() {
    let echoes =
        checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-tree"));
    checks::python_echoes_the_same("echo-tree", &echoes);
}
