//! tcspecial judges each payload a real, a dummy or a simulated device before
//! it opens anything, and refuses a run whose payloads its simulation mode
//! does not allow.
//!
//! A simulated device here is a pseudo-terminal, as tcs-sim makes for a serial
//! payload; a network payload is a real device whatever answers it. Every
//! address a configuration states is a port below 1024, which a test cannot
//! bind: a run the mode refuses says so before it tries, and a run it allows
//! goes on to say its digest and then fails to bind, so nothing here holds a
//! port another test might want. A run that fails to bind, in the flight
//! setting, is one its supervisor starts again, after a delay, for ever:
//! that is stopped once the supervisor says it will start it again.

use std::io::Read;
use tcsos::fs::File;
use tcsos::process::{Command, Stdio};
use tcsos::time::{Duration, Instant};

/// Runs tcspecial as `command` says until it ends, or until its supervisor
/// says it will start it again, when it is stopped, and collects what it
/// says.
///
/// # Arguments
///
/// * `command` - tcspecial, with its arguments.
///
/// # Returns
///
/// What it wrote on stderr.
///
/// # Panics
///
/// If it cannot be run, exits successfully having been neither stopped nor
/// refused, or neither ends nor says it will start again within thirty
/// seconds.
fn stderr_of(command: &mut Command) -> String {
    let mut child = command
        .env_remove("RUST_LOG")
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .expect("tcspecial runs");
    let mut stderr = child.stderr.take().expect("its stderr");
    let said = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let filling = said.clone();
    let reader = tcsos::thread::spawn(move || {
        let mut chunk = [0u8; 4096];
        while let Ok(size) = stderr.read(&mut chunk) {
            if size == 0 {
                break;
            }
            filling
                .lock()
                .expect("what it said")
                .push_str(&String::from_utf8_lossy(&chunk[..size]));
        }
    });
    let by = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(status) = child.try_wait().expect("it can be asked") {
            assert!(!status.success(), "no run binds a port below 1024");
            break;
        }
        if said
            .lock()
            .expect("what it said")
            .contains("starting it again")
        {
            // A child this test started.
            let _ = tcsos::process::terminate(child.id());
            child.wait().expect("it stops");
            break;
        }
        if Instant::now() > by {
            let _ = child.kill();
            let _ = child.wait();
            panic!("tcspecial neither ended nor said it would start again");
        }
        tcsos::thread::sleep(Duration::from_millis(20));
    }
    reader.join().expect("its stderr is read");
    let said = said.lock().expect("what it said").clone();
    said
}

/// Writes a test's configuration: the given payloads, and every address a port
/// below 1024.
///
/// # Arguments
///
/// * `dir`      - The directory to write it in; its log and state file are
///                named there too.
/// * `payloads` - The configuration's `payloads` section, without its key.
///
/// # Returns
///
/// The configuration file's path.
///
/// # Panics
///
/// If the file cannot be written.
fn configuration(dir: &std::path::Path, payloads: &str) -> std::path::PathBuf {
    let path = dir.join("vehicle.ytcs");
    let missing = dir.join("telemetry");
    let state = dir.join("tcspecial.state").display().to_string();
    tcsos::fs::write(
        &path,
        format!(
            "tcspecial:
  gateway: radio
  interface: \"b03f49878bcc9c45e7b854c7da1bce47\"
  beacon: {{ default_interval: \"5 s\", reset_interval: \"1 s\", recv: \
            \"127.0.0.1:1\", send: \"127.0.0.1:2\" }}
  log: {{ directory: \"{}\", segment_size: \"65536\" }}
  payload_command: {{ dest_base: \"127.0.0.1:3\", source_base: \
            \"127.0.0.1:4\" }}
  payload_telemetry: {{ dest_base: \"127.0.0.1:5\", source_base: \
            \"127.0.0.1:6\" }}
  state_file: \"{state}\"
  max_consolidator_inputs: \"32\"
  tcs_cmd: {{ recv: \"127.0.0.1:7\", send: \"127.0.0.1:8\" }}
payloads:
{payloads}",
            missing.display()
        ),
    )
    .expect("written");
    path
}

/// Opens a pseudo-terminal, which is what tcs-sim makes for a serial payload.
///
/// # Returns
///
/// The master, which keeps the terminal open while it is held, and the slave's
/// path.
///
/// # Panics
///
/// If no pseudo-terminal can be had.
fn pseudo_terminal() -> (File, String) {
    tcsos::linux::pty::open().expect("a pseudo-terminal")
}

/// The payloads section of a serial payload on a pseudo-terminal.
///
/// # Arguments
///
/// * `slave` - The pseudo-terminal's slave.
///
/// # Returns
///
/// The section.
fn on_a_terminal(slave: &str) -> String {
    format!(
        "  - type serial:
      - manufacturer unknown:
          - part unk-1:
              - payload: sensor
                path: \"{slave}\"
                byte_length: \"8\"
                datarate: \"9600\"
                max_length: \"64\"
                read_timeout: \"none\"
                stop_bits: \"1\"
"
    )
}

/// A network payload on this host.
const ON_THE_NETWORK: &str = "  - type network:
      - payload: sensor
        address: \"127.0.0.1:9\"
        protocol: \"udp\"
";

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

/// Runs tcspecial, which must fail, on a fresh configuration.
///
/// # Arguments
///
/// * `mode`     - The simulation mode its simulator file states; `None`
///                for no simulator file.
/// * `payloads` - The configuration's `payloads` section.
///
/// # Returns
///
/// What tcspecial wrote on stderr.
///
/// # Panics
///
/// If tcspecial cannot be run, or as [`stderr_of`] panics.
fn run(mode: Option<&str>, payloads: &str) -> String {
    let dir = tempfile::tempdir().expect("a directory");
    let path = configuration(dir.path(), payloads);
    let mut command = Command::new(env!("CARGO_BIN_EXE_tcspecial"));
    match mode {
        Some(mode) => command.env("PAYLOAD_SIM_YAML", sim(mode)),
        None => command.env_remove("PAYLOAD_SIM_YAML"),
    };
    stderr_of(
        command
            // This desk cannot lock tcspecial's memory: see the manual's
            // "Locking memory".
            .arg("--no-memlock")
            .arg(&path),
    )
}

/// Unstated, the mode is the flight setting, and a simulated device is
/// refused saying which mode a test run wants -- before the log is looked
/// at.
#[test]
fn a_simulated_device_is_refused_in_the_flight_setting() {
    let (_master, slave) = pseudo_terminal();
    for mode in [None, Some("none")] {
        let said = run(mode, &on_a_terminal(&slave));
        assert!(said.contains("simulation mode: none"), "{said}");
        assert!(
            said.contains(&format!(
                "sensor: a simulated device: {slave} resolves to a \
                 pseudo-terminal"
            )),
            "{said}"
        );
        assert!(
            said.contains(
                "a simulated device, and simulate: none, the flight \
                 setting, allows only real devices"
            ),
            "{said}"
        );
        assert!(!said.contains("tcspecial v"), "{said}");
    }
}

/// Allowed, the run goes on past the judgement to say its digest.
#[test]
fn a_simulated_device_is_allowed_where_the_mode_allows_it() {
    let (_master, slave) = pseudo_terminal();
    let said = run(Some("all"), &on_a_terminal(&slave));
    assert!(said.contains("simulation mode: all"), "{said}");
    assert!(!said.contains("allows"), "{said}");
    assert!(said.contains("tcspecial v"), "{said}");

    // One simulated device and nothing else is not `some`.
    let said = run(Some("some"), &on_a_terminal(&slave));
    assert!(said.contains("state simulate: all"), "{said}");
}

/// A network payload is a real device, whatever answers at its far end, so the
/// mode does not count it: neither the flight setting nor a run with simulated
/// devices refuses it.
#[test]
fn a_network_payload_is_a_real_device_under_every_mode() {
    for mode in ["none", "all"] {
        let said = run(Some(mode), ON_THE_NETWORK);
        assert!(!said.contains("allows"), "{said}");
        assert!(!said.contains("simulated device"), "{said}");
        assert!(said.contains("tcspecial v"), "{said}");
    }

    // With nothing counted there is no payload to simulate, which `some` wants
    // one of.
    let said = run(Some("some"), ON_THE_NETWORK);
    assert!(said.contains("has no payloads"), "{said}");
}

/// A payload of a type the operating system has no dummy device for, with a
/// sim_address, is judged where it will be reached: at its sim_address in a run
/// that simulates, and as the device it is under the flight setting.
#[test]
fn a_sim_address_is_where_a_simulated_channel_is_reached() {
    let dir = tempfile::tempdir().expect("a directory");
    let path = dir.path().join("vehicle.ytcs");
    let state = dir.path().join("tcspecial.state").display().to_string();
    tcsos::fs::write(
        &path,
        format!(
            "tcspecial:
  gateway: radio
  interface: \"b03f49878bcc9c45e7b854c7da1bce47\"
  beacon: {{ default_interval: \"5 s\", reset_interval: \"1 s\", recv: \
            \"127.0.0.1:1\", send: \"127.0.0.1:2\" }}
  payload_command: {{ dest_base: \"127.0.0.1:3\", source_base: \
            \"127.0.0.1:4\" }}
  payload_telemetry: {{ dest_base: \"127.0.0.1:5\", source_base: \
            \"127.0.0.1:6\" }}
  state_file: \"{state}\"
  max_consolidator_inputs: \"32\"
  tcs_cmd: {{ recv: \"127.0.0.1:7\", send: \"127.0.0.1:8\" }}
payloads:
  - type rpmsg:
      - manufacturer unknown:
          - part unk-3:
              - payload: channel
                path: \"/nonexistent/rpmsg0\"
                service: \"payload-telemetry\"
                sim_address: \"127.0.0.1:9\"
"
        ),
    )
    .expect("written");
    let said = |mode: &str| {
        stderr_of(
            Command::new(env!("CARGO_BIN_EXE_tcspecial"))
                .env("PAYLOAD_SIM_YAML", sim(mode))
                .arg("--no-memlock")
                .arg(&path),
        )
    };

    let all = said("all");
    assert!(
        all.contains(
            "channel: a simulated device: 127.0.0.1 is a loopback address"
        ),
        "{all}"
    );
    let none = said("none");
    assert!(
        none.contains(
            "channel: taken for hardware, as what could not be told: \
                       nothing is at /nonexistent/rpmsg0"
        ),
        "{none}"
    );
}
