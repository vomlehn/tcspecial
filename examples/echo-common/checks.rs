//! The checks the two echo examples' tests share: each example's
//! `tests/echo.rs` takes this file in with `#[path]`, and calls these for
//! its own programs.
//!
//! Each program checks its own echo against the file it read, and fails
//! where they differ; so a test that a program passes on the samples, and
//! fails on a sample put out of its layout, says that the echo is right and
//! that the check is not one that passes whatever it is given. The other
//! languages' programs are then held to the Rust one's echo, byte for byte.

#[path = "../python-common/bridges.rs"]
mod bridges;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// The directory the shared code and the samples are in.
///
/// # Returns
///
/// Its path.
pub fn common() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../echo-common")
}

/// The two samples, the same configuration in YAML and in XML: in a
/// directory of their own, below where the tests that fly every example
/// look, since they are files to read rather than vehicles.
///
/// # Returns
///
/// Their paths.
pub fn samples() -> [PathBuf; 2] {
    let samples = common().join("samples");
    [
        samples.join("echo-sample.ytcs"),
        samples.join("echo-sample.xtcs"),
    ]
}

/// What a program wrote and how it ended, as text, failing where it
/// failed.
///
/// # Arguments
///
/// * `what` - The program and its file, as a failure names them.
/// * `ran`  - How it ran.
///
/// # Returns
///
/// What it wrote on its standard output.
///
/// # Panics
///
/// If it did not succeed, giving what it said.
pub fn succeeded(what: &str, ran: &Output) -> String {
    assert!(
        ran.status.success(),
        "{what} failed:\n{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8(ran.stdout.clone()).expect("the echo is UTF-8")
}

/// Takes the comments out of a sample, as the samples write them: a YAML
/// comment a line of its own, and the XML's one comment lines of its own.
/// Written here rather than taken from `echo.rs`, so that what the programs
/// are held to is not worked out by the code under test.
///
/// # Arguments
///
/// * `text` - The sample's text.
///
/// # Returns
///
/// The text without its comments.
fn uncommented(text: &str) -> String {
    let mut out = String::new();
    let mut in_comment = false;
    for line in text.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if in_comment || trimmed.starts_with("<!--") {
            in_comment = !line.contains("-->");
            continue;
        }
        if !trimmed.starts_with('#') {
            out.push_str(line);
        }
    }
    out
}

/// The Rust program echoes each sample as it is written, comments left
/// out, and says the echo matches.
///
/// # Arguments
///
/// * `program` - The program.
///
/// # Returns
///
/// Each sample's echo, in the order [`samples`] gives them.
pub fn rust_echoes_the_samples(program: &str) -> Vec<String> {
    samples()
        .iter()
        .map(|sample| {
            let ran = Command::new(program)
                .arg(sample)
                .output()
                .expect("the program runs");
            let echo =
                succeeded(&format!("{program} {}", sample.display()), &ran);
            let text = tcsos::fs::read_to_string(sample).expect("the sample");
            assert_eq!(echo, uncommented(&text), "{}", sample.display());
            echo
        })
        .collect()
}

/// The program fails, saying which line, on a sample put out of the echo's
/// layout: two of a node's attributes swapped, which the reader reads the
/// same, and the echo writes in the order of their names.
///
/// # Arguments
///
/// * `program` - The program, and any arguments before the file's.
pub fn a_difference_is_reported(program: &[&str]) {
    let dir = tempfile::tempdir().expect("a directory");
    for sample in samples() {
        let text = tcsos::fs::read_to_string(&sample).expect("the sample");
        let (first, second) = if sample.extension().is_some_and(|e| e == "ytcs")
        {
            (
                "        address: \"127.0.0.28:5001\"\n",
                "        protocol: \"udp\"\n",
            )
        } else {
            (
                "                <address>127.0.0.28:5001</address>\n",
                "                <protocol>udp</protocol>\n",
            )
        };
        let swapped = text.replacen(
            &format!("{first}{second}"),
            &format!("{second}{first}"),
            1,
        );
        assert_ne!(swapped, text, "{} has the lines", sample.display());
        // Where it is in the file, comments and all.
        let line = swapped
            .lines()
            .position(|l| l == second.trim_end_matches('\n'))
            .expect("the swapped line")
            + 1;
        let file = dir.path().join(sample.file_name().expect("a name"));
        tcsos::fs::write(&file, swapped).expect("the copy is written");
        let ran = Command::new(program[0])
            .args(&program[1..])
            .arg(&file)
            .output()
            .expect("the program runs");
        let said = String::from_utf8_lossy(&ran.stderr);
        assert_eq!(ran.status.code(), Some(1), "{program:?}: {said}");
        assert!(
            said.contains(&format!("from it at line {line} of the file,")),
            "{program:?}: {said}"
        );
    }
}

/// The Python program echoes each sample as the Rust one does.
///
/// # Arguments
///
/// * `example` - The example: `echo-callbacks` or `echo-tree`.
/// * `echoes`  - The Rust program's echo of each sample.
pub fn python_echoes_the_same(example: &str, echoes: &[String]) {
    // libtcsmoc-c, which the Python reads through, built as it is now.
    bridges::build();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let main = root.join("examples").join(example).join("python/main.py");
    let path = format!(
        "{}:{}",
        root.join("python").display(),
        common().join("python").display()
    );
    let program = python(&main, &path);
    let program: Vec<&str> = program.iter().map(String::as_str).collect();
    for (sample, echo) in samples().iter().zip(echoes) {
        let ran = Command::new(program[0])
            .args(&program[1..])
            .arg(sample)
            .output()
            .expect("python3 runs");
        let said = succeeded(
            &format!("{} {}", main.display(), sample.display()),
            &ran,
        );
        assert_eq!(&said, echo, "{}", sample.display());
    }
    a_difference_is_reported(&program);
}

/// The command line that runs a Python program with a search path.
///
/// `env` sets the path, so that the command is one a test can hand on as
/// it stands.
///
/// # Arguments
///
/// * `main` - The program.
/// * `path` - The search path.
///
/// # Returns
///
/// The command and its arguments, before the file's.
fn python(main: &Path, path: &str) -> Vec<String> {
    vec![
        "env".to_string(),
        format!("PYTHONPATH={path}"),
        "python3".to_string(),
        main.display().to_string(),
    ]
}

/// Builds one of an example's C and C++ programs, against `tcsmoc-c.h` and
/// the library, with every warning an error.
///
/// # Arguments
///
/// * `compiler` - `gcc`, or `g++`, which builds every source as C++.
/// * `standard` - The language standard: `-std=c11` or `-std=c++17`.
/// * `main`     - The program's own source.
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
    main: &Path,
    library: &Path,
    out: &Path,
) -> Option<PathBuf> {
    let c = common().join("c");
    let mut command = Command::new(compiler);
    command.args([standard, "-Wall", "-Wextra", "-Werror", "-pedantic"]);
    if compiler == "g++" {
        command.args(["-x", "c++"]);
    }
    let ran = command
        .arg(main)
        .arg(c.join("echo.c"))
        .args(["-x", "none"])
        .arg("-I")
        .arg(&c)
        .arg("-I")
        .arg(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../tcsmoc-c/include"),
        )
        .arg(library)
        .args(["-lpthread", "-ldl", "-lm", "-o"])
        .arg(out)
        .output();
    let ran = match ran {
        Ok(ran) => ran,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "there is no {compiler}, so {} is not built",
                main.display()
            );
            return None;
        }
        Err(e) => panic!("{compiler} could not be run: {e}"),
    };
    assert!(
        ran.status.success(),
        "{compiler} {}:\n{}",
        main.display(),
        String::from_utf8_lossy(&ran.stderr)
    );
    Some(out.to_path_buf())
}

/// An example's C program, built as C and as C++, and its C++ program each
/// echo both samples as the Rust one does, and each one's check catches a
/// difference.
///
/// # Arguments
///
/// * `example` - The example's name: `echo-tree`.
/// * `echoes`  - The Rust program's echo of each sample.
///
/// # Panics
///
/// If a program cannot be built, or its echo differs, or its check passes
/// a sample out of the echo's layout.
pub fn c_and_cpp_echo_the_same(example: &str, echoes: &[String]) {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let library = tcs_testing::tcsmoc_c_library();
    let dir = tempfile::tempdir().expect("a directory");
    let builds = [
        ("gcc", "-std=c11", "c/main.c", "c"),
        ("g++", "-std=c++17", "c/main.c", "c-as-c++"),
        ("g++", "-std=c++17", "c++/main.cpp", "c++"),
    ];
    for (compiler, standard, main, name) in builds {
        let out = dir.path().join(format!("{example}-{name}"));
        let Some(program) =
            compiled(compiler, standard, &here.join(main), &library, &out)
        else {
            continue;
        };
        let program = program.to_str().expect("a UTF-8 path");
        for (sample, echo) in samples().iter().zip(echoes) {
            let ran = Command::new(program)
                .arg(sample)
                .output()
                .expect("the program runs");
            let what = format!("{example}-{name}: {}", sample.display());
            assert_eq!(&succeeded(&what, &ran), echo, "{what}");
        }
        a_difference_is_reported(&[program]);
    }
}
