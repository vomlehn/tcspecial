//! The memory lock, as tcspecial meets it: a lock the limit refuses is said,
//! and run without, on a desk as in flight, and `--no-memlock` asks for
//! none.
//!
//! Each run is given a limit on locked memory of 1 MiB, far less than
//! tcspecial maps, so that the lock fails here whatever limit the machine
//! running the tests has. A lock that succeeds is not tested here: it takes
//! a limit larger than this desk's.

use tcsos::process::{Command, Stdio};
use tcsos::time::{Duration, Instant};

mod common;
use common::{bound, free, port};

/// The limit on locked memory each run is given, in bytes.
const LIMIT: u64 = 1024 * 1024;

/// Writes a configuration with no nodes into `dir`.
///
/// # Arguments
///
/// * `dir` - Where it goes, with its state file.
///
/// # Returns
///
/// Its path.
///
/// # Panics
///
/// If it cannot be written.
fn configuration(dir: &std::path::Path) -> std::path::PathBuf {
    let beacons = bound();
    let at = || format!("127.0.0.1:{}", free());
    let path = dir.join("vehicle.ytcs");
    let state = dir.join("tcspecial.state").display().to_string();
    tcsos::fs::write(
        &path,
        format!(
            "tcspecial:
  gateway: radio
  interface: \"{}\"
  beacon: {{ default_interval: \"100 ms\", reset_interval: \"100 ms\", \
  recv: \"127.0.0.1:{}\", send: \"{}\" }}
  device_command: {{ dest_base: \"{}\", source_base: \"{}\" }}
  device_telemetry: {{ dest_base: \"{}\", source_base: \"{}\" }}
  state_file: \"{state}\"
  max_consolidator_inputs: \"32\"
  tcs_cmd: {{ recv: \"{}\", send: \"{}\" }}
",
            tcsprotocol::InterfaceDigest::of_this_build(),
            port(&beacons),
            at(),
            at(),
            at(),
            at(),
            at(),
            at(),
            at(),
        ),
    )
    .expect("written");
    path
}

/// The fixture simulator file that states only a mode.
///
/// # Arguments
///
/// * `mode` - The mode: `none`, `some` or `all`.
///
/// # Returns
///
/// Its path.
fn sim(mode: &str) -> String {
    format!(
        "{}/tests/simulate/{mode}-sim.yaml",
        env!("CARGO_MANIFEST_DIR")
    )
}

/// Runs tcspecial with a limit on locked memory of [`LIMIT`] until it
/// ends or `seconds` pass, when it is stopped.
///
/// # Arguments
///
/// * `mode`    - The simulation mode its simulator file states; `None` for
///               no simulator file.
/// * `args`    - Its arguments, before the configuration.
/// * `seconds` - How long it may run.
///
/// # Returns
///
/// Whether it ended by itself, its status, and what it said on its error
/// output.
///
/// # Panics
///
/// If it cannot be started.
fn run(
    mode: Option<&str>,
    args: &[&str],
    seconds: u64,
) -> (bool, Option<i32>, String) {
    let dir = tempfile::tempdir().expect("a directory");
    let log = dir.path().join("tcspecial.log");
    let path = configuration(dir.path());
    let mut command = Command::new(env!("CARGO_BIN_EXE_tcspecial"));
    command
        .args(args)
        .arg(&path)
        .env_remove("RUST_LOG")
        .env_remove("DEVICE_SIM_YAML");
    if let Some(mode) = mode {
        command.env("DEVICE_SIM_YAML", sim(mode));
    }
    command
        .stdout(Stdio::null())
        .stderr(tcsos::fs::File::create(&log).expect("a log"));
    tcsos::process::limit_locked_memory(&mut command, LIMIT);
    let mut child = command.spawn().expect("tcspecial starts");
    let deadline = Instant::now() + Duration::from_secs(seconds);
    let mut ended = None;
    while Instant::now() < deadline {
        if let Some(status) = child.try_wait().expect("it can be waited on") {
            ended = Some(status);
            break;
        }
        tcsos::thread::sleep(Duration::from_millis(50));
    }
    let by_itself = ended.is_some();
    let status = match ended {
        Some(status) => status.code(),
        None => {
            // A child this test started.
            let _ = tcsos::process::terminate(child.id());
            child.wait().expect("it ends").code()
        }
    };
    (
        by_itself,
        status,
        tcsos::fs::read_to_string(&log).unwrap_or_default(),
    )
}

/// A lock the limit refuses is said, with the limit and what to change,
/// and the vehicle runs unlocked: in flight, and on a desk too, where it
/// once stopped. Every beacon says so, in its memory flag.
#[test]
fn a_refused_lock_is_run_without() {
    for mode in [None, Some("all")] {
        let (by_itself, _, said) = run(mode, &[], 3);
        assert!(!by_itself, "{mode:?}: it runs on: {said}");
        assert!(said.contains("memory: not locked: "), "{mode:?}: {said}");
        assert!(said.contains("cannot be locked"), "{mode:?}: {said}");
        assert!(said.contains("1024 KiB"), "{mode:?}: the limit: {said}");
        assert!(said.contains("--no-memlock"), "{mode:?}: {said}");
        assert!(said.contains("LimitMEMLOCK"), "{mode:?}: {said}");
    }
}

/// `--no-memlock` asks for no lock, under any mode, and the summary says
/// so.
#[test]
fn no_memlock_asks_for_none() {
    for mode in ["all", "none"] {
        let (by_itself, _, said) = run(Some(mode), &["--no-memlock"], 3);
        assert!(!by_itself, "{mode}: it runs on: {said}");
        assert!(
            said.contains("memory: not locked, as --no-memlock asks"),
            "{mode}: {said}"
        );
        assert!(!said.contains("cannot be locked"), "{mode}: {said}");
    }
}

/// A beacons or commands thread tcspecial cannot have once its memory is
/// locked ends the child as any memory that cannot be had does, since a
/// vehicle without either cannot be reached: said, with the limit on what it
/// may lock (the supervisor then starts it again unlocked; this test stops
/// it as soon as it takes commands, which may be first). Before, the
/// beacons thread panicked in tcspecial's main thread, and the commands
/// thread died in the standard library's start-up, leaving a vehicle that
/// took no commands and said nothing.
///
/// The limit is stepped from just above what tcspecial maps as it locks,
/// so that some step falls short at each thread in turn. The configuration
/// has no nodes and no logs, so those two are the only threads it starts
/// under the lock; one any other thing cannot have leaves the vehicle
/// running without it, as `runtime::system`, `runtime::signals` and
/// `segsend` test.
#[test]
fn a_beacons_or_commands_thread_it_cannot_have_ends_the_child() {
    // What it maps as it locks, from the refusal at the 1 MiB limit.
    let (_, _, said) = run(None, &[], 2);
    let mapped: u64 = said
        .split("it has ")
        .nth(1)
        .and_then(|rest| rest.split(" KiB mapped").next())
        .and_then(|kib| kib.parse().ok())
        .unwrap_or_else(|| panic!("what it maps: {said}"));

    for step in 0..24u64 {
        let limit = (mapped + 32 * step) * 1024;
        let said = until_running(limit);
        for line in said.lines() {
            assert!(
                !line.contains("panicked at tcspecial/"),
                "limit {limit}: tcspecial panicked: {said}"
            );
        }
        // The standard library may panic in a thread it cannot start; what
        // matters is that tcspecial then says why and ends the child.
        if said.contains("panicked") || said.contains("cannot be started") {
            assert!(
                said.contains("memory ran out")
                    && said.contains("the most it may lock is"),
                "limit {limit}: a thread failed and nothing ended: {said}"
            );
        }
    }
}

/// Runs tcspecial with a limit on locked memory until it says it takes
/// commands, runs out of memory, panics in its own code or ends, and then
/// stops it.
///
/// # Arguments
///
/// * `limit` - The limit on locked memory, in bytes.
///
/// # Returns
///
/// Everything it said, on both outputs.
///
/// # Panics
///
/// If it cannot be started.
fn until_running(limit: u64) -> String {
    use std::io::{BufRead, Read};
    let dir = tempfile::tempdir().expect("a directory");
    let path = configuration(dir.path());
    let (reader, writer) = std::io::pipe().expect("a pipe");
    let mut command = Command::new(env!("CARGO_BIN_EXE_tcspecial"));
    command
        .arg(&path)
        .env_remove("RUST_LOG")
        // The flight setting, under which a child that runs short is
        // started again unlocked; a desk run stops instead.
        .env("DEVICE_SIM_YAML", sim("none"))
        .stdout(writer.try_clone().expect("the pipe again"))
        .stderr(writer);
    tcsos::process::limit_locked_memory(&mut command, limit);
    let mut child = command.spawn().expect("tcspecial starts");
    // Its ends of the pipe went with the command, so the reader sees the end
    // of what it says when it, and every child it starts, has ended.
    drop(command);
    let mut lines = std::io::BufReader::new(reader);
    let mut said = String::new();
    loop {
        let mut line = String::new();
        if lines.read_line(&mut line).expect("it can be read") == 0 {
            break;
        }
        said.push_str(&line);
        // Running, or ended for want of memory, or panicked in its own
        // code -- which without the fix the supervisor may start again and
        // again, so that the output never ends.
        if line.starts_with("commands: ")
            || line.contains("memory ran out")
            || line.contains("panicked at tcspecial/")
        {
            break;
        }
    }
    // A child this test started.
    let _ = tcsos::process::terminate(child.id());
    let _ = child.wait();
    let _ = lines.read_to_string(&mut said);
    said
}
