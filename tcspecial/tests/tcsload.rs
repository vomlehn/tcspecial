//! tcsload, run as tcspecial runs it: its answer read back in the public
//! form, and each way it can fail reported by tcspecial in words a person
//! can act on.
//!
//! One test, so that no other thread of this binary starts a process while
//! a stand-in tcsload is being written: a program still open for writing in
//! a child that has not yet run its own program cannot be run (ETXTBSY).

use std::path::{Path, PathBuf};
use std::process::Command;

/// The shipped ping example's configuration, which has a simulator file
/// beside it.
///
/// # Returns
///
/// Its path.
fn ping() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../examples/ping/ping.ytcs")
}

/// Runs tcspecial from `dir`, where a hard link to the built one has been
/// made, so that it looks for tcsload there.
///
/// # Arguments
///
/// * `dir` - Where the link is.
///
/// # Returns
///
/// What tcspecial said on its error output, and whether it succeeded.
///
/// # Panics
///
/// Where it cannot be run.
fn tcspecial_in(dir: &Path) -> (String, bool) {
    let ran = Command::new(dir.join("tcspecial"))
        .arg("--no-memlock")
        .arg(ping())
        .env_remove("DEVICE_SIM_YAML")
        .output()
        .expect("tcspecial runs");
    (
        String::from_utf8_lossy(&ran.stderr).to_string(),
        ran.status.success(),
    )
}

/// Puts a stand-in tcsload beside the linked tcspecial.
///
/// # Arguments
///
/// * `dir`    - Where the link is.
/// * `script` - The shell script it runs.
///
/// # Panics
///
/// Where it cannot be written.
fn stand_in(dir: &Path, script: &str) {
    use std::os::unix::fs::PermissionsExt;

    let program = dir.join("tcsload");
    let _ = std::fs::remove_file(&program);
    std::fs::write(&program, format!("#!/bin/sh\n{script}\n"))
        .expect("written");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("made executable");
}

#[test]
fn tcsload_answers_and_its_failures_are_reported() {
    // The real one: its answer is in the public form, signed with the
    // checksum its files give.
    let ran = Command::new(env!("CARGO_BIN_EXE_tcsload"))
        .arg("--verify")
        .arg(ping())
        .output()
        .expect("tcsload runs");
    assert!(ran.status.success(), "{ran:?}");
    let loaded =
        tcsprotocol::loaded::of_text(&ran.stdout).expect("a readable answer");
    let tcsprotocol::loaded::Outcome::Read(read) = loaded.outcome else {
        panic!("not read: {:?}", loaded.outcome);
    };
    assert_eq!(
        read.digest,
        tcsprotocol::config_digest::digest_of_file(ping()).expect("digest")
    );
    assert!(loaded.run.is_some(), "the simulator file was read");

    // A command line it cannot follow is its own failure, status 2.
    let ran = Command::new(env!("CARGO_BIN_EXE_tcsload"))
        .arg("--frob")
        .output()
        .expect("tcsload runs");
    assert_eq!(ran.status.code(), Some(2));

    // tcspecial with no tcsload beside it, and then with stand-ins that
    // fail each way.
    let dir = tempfile::tempdir_in(env!("CARGO_TARGET_TMPDIR")).expect("dir");
    std::fs::hard_link(
        env!("CARGO_BIN_EXE_tcspecial"),
        dir.path().join("tcspecial"),
    )
    .expect("a link to tcspecial");

    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("tcsload is not there"), "{said}");
    assert!(said.contains("install tcsload beside tcspecial"), "{said}");

    stand_in(dir.path(), "kill -9 $$");
    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("ended by signal 9"), "{said}");
    assert!(said.contains("out of memory"), "{said}");

    stand_in(dir.path(), "echo 'it went wrong' >&2; exit 3");
    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("with status 3"), "{said}");
    assert!(said.contains("it said: it went wrong"), "{said}");

    stand_in(dir.path(), "echo 'not an answer'");
    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("answer is refused"), "{said}");

    stand_in(dir.path(), "echo '{\"format\":99}'");
    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("version 99"), "{said}");
    assert!(said.contains("installed together"), "{said}");

    // An answer whose configuration was changed after its checksum was
    // taken is refused. The run is made a desk's as well, under which a
    // start that fails stops tcspecial, where in flight it is started
    // again for ever: a tcspecial that took the answer anyway would then
    // stop, at segsend missing if nothing sooner, and this would fail
    // rather than wait.
    let answer = String::from_utf8(
        Command::new(env!("CARGO_BIN_EXE_tcsload"))
            .arg(ping())
            .output()
            .expect("tcsload runs")
            .stdout,
    )
    .expect("text");
    let forged = answer
        .replacen("127.0.0.30:7600", "192.0.2.1:7600", 1)
        .replacen("\"mode\":\"none\"", "\"mode\":\"all\"", 1);
    assert!(
        !forged.contains("127.0.0.30:7600"),
        "the address was changed"
    );
    assert!(forged.contains("\"mode\":\"all\""), "the mode was changed");
    let answer = dir.path().join("answer.json");
    std::fs::write(&answer, forged).expect("written");
    stand_in(dir.path(), &format!("cat '{}'", answer.display()));
    let (said, ok) = tcspecial_in(dir.path());
    assert!(!ok);
    assert!(said.contains("different builds"), "{said}");
}
