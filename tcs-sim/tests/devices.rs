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
/// its section's heading, what the section says first, and its table's
/// title.
const SECTIONS: [(Role, &str, &str, &str); 3] = [
    (
        Role::Sensor,
        "Sensors",
        "Parts that are only read: what each says goes towards the ground.",
        "The sensors TCS knows",
    ),
    (
        Role::Actuator,
        "Actuators",
        "Parts that are only driven: what the ground or a computation sends\n\
         reaches them.",
        "The actuators TCS knows",
    ),
    (
        Role::SensorActuator,
        "Sensors/actuators",
        "Parts that are both read and driven: each reports, and takes\n\
         commands.",
        "The sensors/actuators TCS knows",
    ),
];

/// A part's description as a table cell: its maker's words, capitalised.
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
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(chars).collect()
    })
}

/// Whether tcs-sim has a simulated device of a part: a model of the part
/// itself at an endpoint of tcs-sim's own, a pseudo-terminal or a socket.
/// None yet: every part's node is reached at such an endpoint, but as its
/// interface -- bytes on a serial line, datagrams -- and not as the part.
///
/// # Arguments
///
/// * `part` - The part.
///
/// # Returns
///
/// Whether it has one.
fn simulated(_part: &Part) -> bool {
    false
}

/// Whether tcs-sim has a dummy device of a part: a model of the part
/// itself, its registers and how its readings follow from the physical
/// model, served through one of the kernel's dummy devices -- for a part
/// on I2C, the i2c-stub. A part tcs-sim models as a chip says what it
/// measures: see `tcsprotocol::node::chip::Part::measures`.
///
/// # Arguments
///
/// * `part` - The part.
///
/// # Returns
///
/// Whether it has one.
fn dummy(part: &Part) -> bool {
    !part.measures.is_empty()
}

/// A yes or a no, as a table cell says it.
///
/// # Arguments
///
/// * `yes` - Which.
///
/// # Returns
///
/// `yes` or `no`.
fn said(yes: bool) -> &'static str {
    if yes {
        "yes"
    } else {
        "no"
    }
}

/// One section's table, or what it says where no part has its role.
///
/// # Arguments
///
/// * `role`  - The parts' role.
/// * `title` - The table's title, written after it as pandoc's caption.
///
/// # Returns
///
/// The table, in markdown, the parts in the order `MAKERS` gives them.
fn table(role: Role, title: &str) -> String {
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
        "| Name | Description | Manufacturer | Part number | Simulated device \
         | Dummy device |\n\
         |---|---|---|---|---|---|\n",
    );
    for (maker, part) in parts {
        let _ = writeln!(
            out,
            "| {} | {} | {} (`{}`) | `{}` | {} | {} |",
            part.called,
            description(part),
            maker.called,
            maker.name,
            part.number,
            said(simulated(part)),
            said(dummy(part))
        );
    }
    let _ = writeln!(out, "\nTable: {title}");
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
         part by its manufacturer and part number, as those columns write\n\
         them, and tcs-sim simulates a node of it over the interface\n\
         its type gives -- a serial line, an I2C or SPI bus, GPIO lines. The\n\
         parts, and these tables, come from one list, in\n\
         `tcsprotocol/src/node/chip/mod.rs`.\n\
         \n\
         ## What the last two columns say\n\
         \n\
         tcs-sim always stands in for a node's device at the far end of its\n\
         interface, so that tcspecial reaches something; what that something\n\
         can be is a part of its own only where tcs-sim has a model of the\n\
         part -- its registers or commands, as its datasheet lays them out,\n\
         and how its readings follow from the physical model it measures, so\n\
         that it answers as the part would. The last two columns say where\n\
         such a model is, by where tcspecial finds it:\n\
         \n\
         - **Simulated device**: the model at an endpoint of tcs-sim's own, a\n\
         \x20 pseudo-terminal where a serial line would be or a socket where a\n\
         \x20 network would be. tcspecial tells one from what it finds at the\n\
         \x20 endpoint, and allows it only in a run whose simulator file says\n\
         \x20 `simulate: some` or `all`.\n\
         - **Dummy device**: the model served through one of the kernel's\n\
         \x20 dummy devices -- the i2c-stub for a part on I2C, gpio-sim, vcan,\n\
         \x20 iio_dummy -- which tcspecial reaches as it would the hardware,\n\
         \x20 and which it also allows only in a run that simulates.\n\
         \n\
         A part with neither is still simulated as its interface, bytes or\n\
         lines that follow the simulator file, but not as itself.\n\
         \n\
         What a node of a part is in a running configuration is still what\n\
         it is joined to: tcs-sim's and tcs-cfge's windows call a node a\n\
         sensor where its readings go towards the ground, and an actuator\n\
         where commands reach it.\n",
    );
    for (role, heading, says, title) in SECTIONS {
        let _ =
            write!(out, "\n## {heading}\n\n{says}\n\n{}", table(role, title));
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
