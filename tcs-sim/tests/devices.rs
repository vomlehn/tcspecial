//! `devices.md`, the tables of the parts tcs-sim simulates, held to the one
//! statement of them, `tcsprotocol::node::chip::MAKERS`.
//!
//! The document is written from the table, so that a part added there, or
//! one whose role or name changes, is a test that fails until the document
//! says so. Run with `TCS_SIM_WRITE_DEVICES=1` to write it again after such
//! a change, then `make` in `tcs-sim/` to build its page.

use std::fmt::Write as _;
use std::path::Path;

use tcsprotocol::graph::role::Role;
use tcsprotocol::node::chip::{Maker, Part, MAKERS};

/// The roles, in the order the document gives their sections, each with
/// its section's heading and what the section says first.
const SECTIONS: [(Role, &str, &str); 3] = [
    (
        Role::Sensor,
        "Sensors",
        "Parts that are only read: what each says goes towards the ground.",
    ),
    (
        Role::Actuator,
        "Actuators",
        "Parts that are only driven: what the ground or a computation sends\n\
         reaches them.",
    ),
    (
        Role::SensorActuator,
        "Sensors/actuators",
        "Parts that are both read and driven: each reports, and takes\n\
         commands.",
    ),
];

/// A part's description as a table cell: its maker's words, capitalised,
/// and for a part tcs-sim simulates register by register, that it does.
///
/// # Arguments
///
/// * `part` - The part.
///
/// # Returns
///
/// The description.
fn description(part: &Part) -> String {
    let mut chars = part.what.chars();
    let mut said: String = chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    });
    if !part.measures.is_empty() {
        said.push_str(", simulated register by register");
    }
    said
}

/// One section's table, or what it says where no part has its role.
///
/// # Arguments
///
/// * `role` - The parts' role.
///
/// # Returns
///
/// The table, in markdown, the parts in the order `MAKERS` gives them.
fn table(role: Role) -> String {
    let parts: Vec<(&Maker, &Part)> = MAKERS
        .iter()
        .flat_map(|maker| maker.parts.iter().map(move |part| (maker, part)))
        .filter(|(_, part)| part.role == role)
        .collect();
    if parts.is_empty() {
        return format!(
            "None of the parts TCS knows is only {}. A node that drives\n\
             something with no part of its own, such as a heater behind a\n\
             GPIO line, is written as its interface's type with no part.\n",
            match role {
                Role::Sensor => "a sensor",
                Role::Actuator => "an actuator",
                Role::SensorActuator => "a sensor/actuator",
            }
        );
    }
    let mut out = String::from(
        "| Name | Description | Manufacturer | Part number |\n\
         |---|---|---|---|\n",
    );
    for (maker, part) in parts {
        let _ = writeln!(
            out,
            "| {} | {} | {} (`{}`) | `{}` |",
            part.called,
            description(part),
            maker.called,
            maker.name,
            part.number
        );
    }
    out
}

/// The whole document.
///
/// # Returns
///
/// It, in markdown.
fn document() -> String {
    let mut out = String::from(
        "# The devices tcs-sim simulates\n\
         \n\
         <!-- Written by tcs-sim/tests/devices.rs from\n\
         tcsprotocol/src/node/chip/mod.rs: run the tests with\n\
         TCS_SIM_WRITE_DEVICES=1 to write it again, and do not edit it by\n\
         hand. -->\n\
         \n\
         Every part TCS knows, by what it does: a sensor is read, an actuator\n\
         is driven, and a sensor/actuator is both. A configuration names a\n\
         part by its manufacturer and part number, as the last two columns\n\
         write them, and tcs-sim simulates a node of it over the interface\n\
         its type gives -- a serial line, an I2C or SPI bus, GPIO lines. A\n\
         part simulated register by register, as its datasheet lays the\n\
         registers out, says so in its description. The parts, and these\n\
         tables, come from one list, in `tcsprotocol/src/node/chip/mod.rs`.\n\
         \n\
         What a node of a part is in a running configuration is still what\n\
         it is joined to: tcs-sim's and tcs-cfge's windows call a node a\n\
         sensor where its readings go towards the ground, and an actuator\n\
         where commands reach it.\n",
    );
    for (role, heading, says) in SECTIONS {
        let _ = write!(out, "\n## {heading}\n\n{says}\n\n{}", table(role));
    }
    out.push_str(
        "\n## See also\n\
         \n\
         - [tcs-sim](https://vomlehn.github.io/tcspecial/tcs-sim/index.html):\n  \
         the simulator these are simulated by.\n\
         - [The tcs-sim manual](https://vomlehn.github.io/tcspecial/docs/tcs-sim.html).\n\
         - [The tcs-sim design](https://vomlehn.github.io/tcspecial/docs/tcs-sim-design.html),\n  \
         whose \"Simulated Chips\" says how a part is simulated register by\n  \
         register.\n",
    );
    out
}

/// The committed document is the one the table makes.
#[test]
fn devices_md_is_the_parts_table() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("devices.md");
    let written = document();
    if std::env::var_os("TCS_SIM_WRITE_DEVICES").is_some() {
        tcsos::fs::write(&path, &written).expect("devices.md is written");
        return;
    }
    let committed = tcsos::fs::read_to_string(&path).unwrap_or_default();
    assert!(
        committed == written,
        "tcs-sim/devices.md is not what tcsprotocol/src/node/chip/mod.rs \
         says: run the tests with TCS_SIM_WRITE_DEVICES=1 to write it again, \
         then `make` in tcs-sim/ to build devices.html"
    );
}
