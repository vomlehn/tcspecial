//! echo-callbacks' programs, in Rust, C, C++ and Python, each echo both
//! samples as they are written, the same byte for byte, and each fails,
//! saying where, on a sample out of the echo's layout. See
//! `../echo-common/checks.rs`.

#[path = "../../echo-common/checks.rs"]
mod checks;

use std::path::{Path, PathBuf};
use std::process::Command;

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

/// Builds the C program, as C or as C++, against `tcsmoc-c.h` and the
/// library, with every warning an error.
///
/// # Arguments
///
/// * `compiler` - `gcc` or `g++`.
/// * `standard` - The language standard: `-std=c11` or `-std=c++17`.
/// * `library`  - The `libtcsmoc_c.a` to link with.
/// * `out`      - Where the program is written.
///
/// # Returns
///
/// The program; none where there is no such compiler, which is said.
///
/// # Panics
///
/// If the compiler cannot be run, or refuses the program.
fn compiled(
    compiler: &str,
    standard: &str,
    library: &Path,
    out: &Path,
) -> Option<PathBuf> {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let common = checks::common().join("c");
    let mut command = Command::new(compiler);
    command.args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic"]);
    if compiler == "g++" {
        command.args(["-x", "c++"]);
    }
    let ran = command
        .arg(here.join("c/main.c"))
        .arg(common.join("echo.c"))
        .args(["-x", "none"])
        .arg("-I")
        .arg(&common)
        .arg("-I")
        .arg(here.join("../../tcsmoc-c/include"))
        .arg(library)
        .args(["-lpthread", "-ldl", "-lm", "-o"])
        .arg(out)
        .output();
    let ran = match ran {
        Ok(ran) => ran,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!("there is no {compiler}, so the C program is not built");
            return None;
        }
        Err(e) => panic!("{compiler} could not be run: {e}"),
    };
    assert!(
        ran.status.success(),
        "{compiler} c/main.c:\n{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    Some(out.to_path_buf())
}

/// The C program, built as C and as C++, echoes both samples as the Rust
/// one does, and its check catches a difference.
#[test]
fn the_c_and_cpp_programs_echo_the_same() {
    let echoes =
        checks::rust_echoes_the_samples(env!("CARGO_BIN_EXE_echo-callbacks"));
    let library = tcs_testing::tcsmoc_c_library();
    let dir = tempfile::tempdir().expect("a directory");
    for (compiler, standard) in [("gcc", "-std=c11"), ("g++", "-std=c++17")] {
        let out = dir.path().join(format!("echo-callbacks-{compiler}"));
        let Some(program) = compiled(compiler, standard, &library, &out) else {
            continue;
        };
        let program = program.to_str().expect("a UTF-8 path");
        for (sample, echo) in checks::samples().iter().zip(&echoes) {
            let ran = Command::new(program)
                .arg(sample)
                .output()
                .expect("the program runs");
            let what = format!("{compiler}: {}", sample.display());
            assert_eq!(&checks::succeeded(&what, &ran), echo, "{what}");
        }
        checks::a_difference_is_reported(&[program]);
    }
}
