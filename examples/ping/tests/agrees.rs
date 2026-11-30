//! What the Python reads out of the configuration is what the Rust reads.
//!
//! The ground station is Python and reads the XML spelling, the standard
//! library having no YAML; the vehicle and every Rust ground program read
//! through `tcsprotocol`. Where the beacons are and how often they come,
//! where a ping goes up and where its answer comes down are worked out on both
//! sides, so this holds the Python's answers for `ping.xtcs` to the Rust's for
//! `ping.ytcs` -- which is also the two spellings being held to one another.
//! The ping node is in the file both ping examples include, `ping-common/ping`,
//! so the two readers are held to following an include alike: the ids the ports
//! are counted from, and the digest, which takes in the include's name.

use std::path::{Path, PathBuf};
use std::process::Command;

use tcsprotocol::config_digest::digest_of_file;
use tcsprotocol::graph::parameters::{beacon_interval_of, beacon_of};
use tcsprotocol::graph::reach::reach_of;
use tcsprotocol::graph::telemetry::{self, Via};
use tcsprotocol::graph::Graph;
use tcsprotocol::EndpointConfig;

// What the Python is built on, built before it is run.
#[path = "../../python-common/bridges.rs"]
mod bridges;

fn here() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).to_path_buf()
}

/// What `ping_gateway.py --describe` says, as `name value` pairs.
///
/// # Returns
///
/// Each line's name and value, in the order printed.
///
/// # Panics
///
/// python3 cannot be run, the program fails, or a line is not a name and a
/// value.
fn described() -> Vec<(String, String)> {
    bridges::build();
    let ran = Command::new("python3")
        .arg(here().join("ping_gateway.py"))
        .arg("--describe")
        .arg(here().join("ping.xtcs"))
        .output()
        .expect("python3 runs");
    assert!(
        ran.status.success(),
        "{}",
        String::from_utf8_lossy(&ran.stderr)
    );
    String::from_utf8(ran.stdout)
        .expect("text")
        .lines()
        .map(|line| {
            let (name, value) =
                line.split_once(' ').expect("a name and a value");
            (name.to_string(), value.to_string())
        })
        .collect()
}

/// The Rust's answers to the same questions, from the YAML spelling.
///
/// # Returns
///
/// The beacon link, its interval in nanoseconds, the uplink, the downlink
/// and the digest, as `ping_gateway.py --describe` names them.
///
/// # Panics
///
/// The example's configuration does not read or lacks any of these.
fn worked_out() -> Vec<(String, String)> {
    let path = here().join("ping.ytcs");
    let graph = Graph::load(&path).expect("the example reads");
    assert_eq!(
        graph
            .included()
            .into_iter()
            .map(|include| include.path)
            .collect::<Vec<_>>(),
        ["../ping-common/ping"],
        "what it includes"
    );

    let link = beacon_of(&graph)
        .expect("its section reads")
        .expect("it has one");

    // In nanoseconds, as the Python keeps it.
    let interval = beacon_interval_of(&graph)
        .expect("its section reads")
        .expect("it has one")
        .as_nanos();

    let gateway = graph
        .nodes
        .iter()
        .find(|node| node.name == "gateway")
        .expect("a gateway node");
    let uplink = match reach_of(gateway).expect("it is reached").endpoint {
        EndpointConfig::Network(network) => {
            format!("{}:{}", network.address, network.port)
        }
        other => panic!("a gateway node is a socket: {other:?}"),
    };

    let downlink = telemetry::of(&graph)
        .expect("its links to the ground work out")
        .into_iter()
        .find(|link| {
            link.source == "ping"
                && link.via == Via::Gateway("gateway".to_string())
        })
        .map(|link| {
            let ground = link.ground().expect("a link over UDP");
            format!("{}:{}", ground.address, ground.port)
        })
        .expect("ping sends to the gateway node");

    vec![
        ("beacon.send".to_string(), link.send.to_string()),
        ("beacon.recv".to_string(), link.recv.to_string()),
        ("beacon.default_interval".to_string(), interval.to_string()),
        ("uplink".to_string(), uplink),
        ("downlink".to_string(), downlink),
        (
            "digest".to_string(),
            digest_of_file(&path).expect("it digests").to_string(),
        ),
    ]
}

#[test]
fn the_python_reads_the_configuration_as_the_rust_does() {
    let python = described();
    let rust = worked_out();

    for (name, theirs) in &rust {
        let ours = python
            .iter()
            .find(|(said, _)| said == name)
            .map(|(_, value)| value)
            .unwrap_or_else(|| {
                panic!("the Python says nothing of {name}: {python:?}")
            });
        // The digest is tcs-verify's, which the Python asks for and does not
        // work out: a build that has not made tcs-verify yet leaves it to say
        // so, and there is then nothing of the Python's to compare.
        if name == "digest" && ours == "None" {
            eprintln!(
                "tcs-verify is not built, so the Python had no digest to \
                 compare"
            );
            continue;
        }
        assert_eq!(ours, theirs, "{name}: the Python and the Rust disagree");
    }
}
