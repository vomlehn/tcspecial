//! `tcsprotocol._rust.configuration`: a configuration as the Rust ground
//! programs read it, by `tcsprotocol::graph::Graph::load` and the
//! `tcspecial` section's `ci_config_of`, for
//! `python/tcsprotocol/configuration.py`.
//!
//! A configuration is read here, its includes followed and its section
//! settled, by the code tcsmoc's client reads one with, so a Python station
//! refuses what a Rust one refuses, in the same words. What is read crosses
//! as Python's own types: text, numbers, tuples, lists and dictionaries,
//! an address as a pair of its host and its port.

use std::collections::BTreeMap;
use std::net::{IpAddr, SocketAddr};

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3::types::{PyBytes, PyDict, PyList};

use tcsprotocol::gateway::GatewayKind;
use tcsprotocol::graph::parameters::{ci_config_of, flatten};
use tcsprotocol::graph::{self, Graph};
use tcsprotocol::types::{self as types, Bus, HostPort, Links, Sockets};

use crate::time::nanoseconds;

/// An address as Python is handed it: its host, as the file spelled it, and
/// its port.
type Address = (String, u16);

/// A node as Python is handed it: its name, its type, its section, its
/// attributes and its links. See [`node`].
type Node<'py> = (
    String,
    String,
    &'static str,
    Bound<'py, PyDict>,
    Bound<'py, PyDict>,
);

/// An address, as Python is handed it.
///
/// # Arguments
///
/// * `stated` - The address.
///
/// # Returns
///
/// Its host and its port.
fn address(stated: &HostPort) -> Address {
    (stated.address.clone(), stated.port)
}

/// The socket links a `tcspecial` section states, as a dictionary keyed by
/// the attribute each is stated as.
///
/// # Arguments
///
/// * `py`      - The interpreter.
/// * `sockets` - The links.
///
/// # Returns
///
/// The dictionary: every address, and the APIDs where packets are framed.
///
/// # Errors
///
/// A Python error if the dictionary cannot be filled.
fn sockets<'py>(
    py: Python<'py>,
    sockets: &Sockets,
) -> PyResult<Bound<'py, PyDict>> {
    let said = PyDict::new(py);
    said.set_item("tcs_cmd.send", address(&sockets.moc_cmd_send))?;
    said.set_item("tcs_cmd.recv", (sockets.address.clone(), sockets.port))?;
    said.set_item(
        "device_telemetry.source_base",
        address(&sockets.device_source_base),
    )?;
    said.set_item(
        "device_telemetry.dest_base",
        address(&sockets.device_dest_base),
    )?;
    said.set_item(
        "device_command.source_base",
        address(&sockets.device_command_source_base),
    )?;
    said.set_item(
        "device_command.dest_base",
        address(&sockets.device_command_dest_base),
    )?;
    said.set_item("beacon.send", address(&sockets.beacon_send))?;
    said.set_item("beacon.recv", address(&sockets.beacon_recv))?;
    if let Some(framing) = &sockets.framing {
        said.set_item("beacon.apid", framing.beacon_apid)?;
        said.set_item("tcs_cmd.apid", framing.cmd_apid)?;
        said.set_item("device_telemetry.apid_base", framing.device_apid_base)?;
    }
    Ok(said)
}

/// The software bus a `tcspecial` section states, as a dictionary keyed by
/// the names `python/tcsprotocol/configuration.py`'s `Bus` and `Sbn` give
/// the fields.
///
/// # Arguments
///
/// * `py`  - The interpreter.
/// * `bus` - The bus.
///
/// # Returns
///
/// The dictionary, the SBN peer's under `sbn`.
///
/// # Errors
///
/// A Python error if the dictionary cannot be filled.
fn bus<'py>(py: Python<'py>, bus: &Bus) -> PyResult<Bound<'py, PyDict>> {
    let sbn = PyDict::new(py);
    sbn.set_item("release", bus.sbn.release.name)?;
    sbn.set_item("ident", PyBytes::new(py, &bus.sbn.ident))?;
    sbn.set_item("spacecraft_id", bus.sbn.spacecraft_id)?;
    sbn.set_item("processor_id", bus.sbn.processor_id)?;
    sbn.set_item("local", address(&bus.sbn.local))?;
    sbn.set_item("peer", address(&bus.sbn.peer))?;
    sbn.set_item("peer_processor_id", bus.sbn.peer_processor_id)?;
    sbn.set_item("max_message", bus.sbn.max_message)?;
    let said = PyDict::new(py);
    said.set_item("sbn", sbn)?;
    said.set_item("first", bus.first)?;
    said.set_item("last", bus.last)?;
    said.set_item("cmd_msgid", bus.cmd_msgid)?;
    said.set_item("response_msgid", bus.response_msgid)?;
    said.set_item("cmd_base", bus.cmd_base)?;
    said.set_item("response_base", bus.response_base)?;
    said.set_item("tlm_base", bus.tlm_base)?;
    said.set_item("beacon_msgid", bus.beacon_msgid)?;
    Ok(said)
}

/// The `tcspecial` section, settled by `ci_config_of` and `to_ci_config`
/// as tcsmoc's client settles it.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `flat` - The section, flattened.
///
/// # Returns
///
/// A dictionary: `gateway`, the kind's name; `beacon_interval`, in
/// nanoseconds; and `sockets` or `bus`, whichever the kind's links are,
/// the other `None`.
///
/// # Errors
///
/// `ValueError`, naming the attribute, for anything the section may not
/// say, as every program refuses it.
fn settled<'py>(
    py: Python<'py>,
    flat: &BTreeMap<String, tcsprotocol::Scalar>,
) -> PyResult<Bound<'py, PyDict>> {
    let ci = ci_config_of(flat)
        .and_then(|json| json.to_ci_config())
        .map_err(PyValueError::new_err)?;
    let said = PyDict::new(py);
    said.set_item("gateway", ci.gateway.name())?;
    said.set_item("beacon_interval", nanoseconds(ci.beacon_interval))?;
    match &ci.links {
        Links::Sockets(links) => {
            said.set_item("sockets", sockets(py, links)?)?;
            said.set_item("bus", py.None())?;
        }
        Links::Bus(links) => {
            said.set_item("sockets", py.None())?;
            said.set_item("bus", bus(py, links)?)?;
        }
    }
    Ok(said)
}

/// One node, as Python is handed it.
///
/// # Arguments
///
/// * `py`    - The interpreter.
/// * `graph` - The configuration.
/// * `node`  - The node.
///
/// # Returns
///
/// Its name; its type; its section, `gateways`, `vehicle` or `devices`;
/// its attributes, by name, as the files wrote them, with its group and
/// the names listed under each of its sinks, joined as `a, b`; and the
/// nodes each of its sources is linked to, by terminal.
///
/// # Errors
///
/// A Python error if a dictionary cannot be filled.
fn node<'py>(
    py: Python<'py>,
    graph: &Graph,
    node: &graph::Node,
) -> PyResult<Node<'py>> {
    let attributes = PyDict::new(py);
    for (name, value) in &node.attributes {
        attributes.set_item(name, value.as_str())?;
    }
    if let Some(group) = &node.group {
        attributes.set_item("group", group)?;
    }
    if let Some(sinks) = graph.named.sinks.get(&node.name) {
        for (terminal, names) in
            [("world-in", &sinks.world_in), ("moc-in", &sinks.moc_in)]
        {
            if !names.is_empty() {
                attributes.set_item(terminal, names.join(", "))?;
            }
        }
    }
    let links = PyDict::new(py);
    for link in &graph.links {
        let Some((from, terminal)) = link.from.split_once('.') else {
            continue;
        };
        if from != node.name {
            continue;
        }
        let reached: Vec<String> = link
            .to
            .each()
            .into_iter()
            .map(|to| graph::Destination::parse(to).node)
            .collect();
        links.set_item(terminal, reached)?;
    }
    Ok((
        node.name.clone(),
        node.node_type.clone(),
        graph::section_of(&node.node_type).name(),
        attributes,
        links,
    ))
}

/// Reads a configuration, YAML or XML by its extension, with every file
/// its includes name: `Graph::load`. Where it has a `tcspecial` section,
/// the section is settled as tcsmoc's client settles it, so that one this
/// build cannot fly -- another interface, an address that is not one -- is
/// refused as it is read.
///
/// # Arguments
///
/// * `py`   - The interpreter.
/// * `path` - The top file.
///
/// # Returns
///
/// A dictionary: `tcspecial`, the section flat, each value as the file
/// wrote it; `settled`, the section settled, or `None` where there is no
/// section; `nodes`, each as [`node`] gives it, in name order;
/// `commands`, each binding's gateway node and what it sets; and
/// `included`, each include's subdiagram, path and the subdiagram that
/// wrote it, in the order they are read.
///
/// # Errors
///
/// `ValueError`, naming the file, for one that does not read or that any
/// program would refuse.
#[pyfunction]
fn load<'py>(py: Python<'py>, path: &str) -> PyResult<Bound<'py, PyDict>> {
    let graph = Graph::load(path)
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    let flat = graph.tcspecial.as_ref().map(flatten).unwrap_or_default();
    let said = PyDict::new(py);
    let section = PyDict::new(py);
    for (name, value) in &flat {
        section.set_item(name, value.as_str())?;
    }
    said.set_item("tcspecial", section)?;
    match graph.tcspecial {
        Some(_) => said.set_item(
            "settled",
            settled(py, &flat).map_err(|why| {
                PyValueError::new_err(format!("{path}: {}", why.value(py)))
            })?,
        )?,
        None => said.set_item("settled", py.None())?,
    }
    let mut nodes: Vec<&graph::Node> = graph.nodes.iter().collect();
    nodes.sort_by(|a, b| a.name.cmp(&b.name));
    let made = PyList::empty(py);
    for one in nodes {
        made.append(node(py, &graph, one)?)?;
    }
    said.set_item("nodes", made)?;
    let commands: Vec<(String, String)> = graph
        .commands
        .iter()
        .map(|binding| (binding.from.clone(), binding.sets.clone()))
        .collect();
    said.set_item("commands", commands)?;
    let included: Vec<(String, String, Option<String>)> = graph
        .includes
        .iter()
        .map(|include| {
            (
                include.name.clone(),
                include.path.clone(),
                include.within.clone(),
            )
        })
        .collect();
    said.set_item("included", included)?;
    Ok(said)
}

/// What a SET_NODE carries as the value of one attribute of one node: the
/// text given encoded as the type the configuration's command binding gives
/// the attribute, by `graph::settings::encoded`, the one encoding every
/// station uses.
///
/// # Arguments
///
/// * `py`        - The interpreter.
/// * `path`      - The configuration file.
/// * `node`      - The node's name.
/// * `attribute` - The attribute, as its binding spells it: `setpoint`.
/// * `said`      - The value, as text: `295.15`.
///
/// # Returns
///
/// The value's bytes.
///
/// # Errors
///
/// `ValueError`, saying why, for a configuration that does not read, an
/// attribute no binding names, or text that is not a value of its type.
#[pyfunction]
fn encoded_setting<'py>(
    py: Python<'py>,
    path: &str,
    node: &str,
    attribute: &str,
    said: &str,
) -> PyResult<Bound<'py, PyBytes>> {
    let graph = Graph::load(path)
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    let bytes = graph::settings::encoded(&graph, node, attribute, said)
        .map_err(|why| PyValueError::new_err(format!("{path}: {why}")))?;
    Ok(PyBytes::new(py, &bytes))
}

/// An address as a configuration writes one, `address:port`:
/// `types::host_port_of`, or `types::sender_of` where port 0 may be given.
///
/// # Arguments
///
/// * `attribute` - The attribute it is stated as, for the message.
/// * `stated`    - Its value, as written.
/// * `any_port`  - Whether port 0, any port from the host, is allowed: for
///                 where the ground sends from, which the vehicle never
///                 binds.
///
/// # Returns
///
/// Its host, space around it removed, and its port.
///
/// # Errors
///
/// `ValueError`, saying why, if it is not an address and a port.
#[pyfunction]
#[pyo3(signature = (attribute, stated, any_port = false))]
fn host_port(
    attribute: &str,
    stated: &str,
    any_port: bool,
) -> PyResult<Address> {
    let read = if any_port {
        types::sender_of(attribute, stated)
    } else {
        types::host_port_of(attribute, stated)
    };
    read.map(|said| address(&said))
        .map_err(PyValueError::new_err)
}

/// An APID a configuration states: `types::apid_of`.
///
/// # Arguments
///
/// * `name` - The attribute it is stated as, for the message.
/// * `said` - Its value, as written.
///
/// # Returns
///
/// The APID.
///
/// # Errors
///
/// `ValueError`, saying why, if it is not a number or is past eleven bits.
#[pyfunction]
fn apid(name: &str, said: &str) -> PyResult<u16> {
    types::apid_of(name, said).map_err(PyValueError::new_err)
}

/// A length of time as a configuration writes one, `500 ms`:
/// `graph::parse_interval`.
///
/// # Arguments
///
/// * `text` - The length, as written.
///
/// # Returns
///
/// It, in nanoseconds.
///
/// # Errors
///
/// `ValueError`, saying why, if it is not a length of time.
#[pyfunction]
fn parse_interval(text: &str) -> PyResult<u128> {
    graph::parse_interval(text)
        .map(nanoseconds)
        .map_err(PyValueError::new_err)
}

/// Whether a datagram came from where a configuration says it comes from:
/// `types::came_from`.
///
/// # Arguments
///
/// * `stated` - The address the configuration states, as its host and its
///              port, port 0 being any port.
/// * `sender` - Where the datagram came from, as a socket gives it: its IP
///              address, as text, and its port, and for IPv6 anything after.
///
/// # Returns
///
/// Whether it came from there. A sender whose address is not an IP address
/// came from nowhere a configuration names.
///
/// # Errors
///
/// `TypeError` or `IndexError` if `sender` is not a sequence of an address
/// and a port, as a socket gives it.
#[pyfunction]
fn came_from(
    stated: (String, u16),
    sender: &Bound<'_, PyAny>,
) -> PyResult<bool> {
    let host: String = sender.get_item(0)?.extract()?;
    let port: u16 = sender.get_item(1)?.extract()?;
    let Ok(ip) = host.parse::<IpAddr>() else {
        return Ok(false);
    };
    let stated = HostPort {
        address: stated.0,
        port: stated.1,
    };
    Ok(types::came_from(&stated, &SocketAddr::new(ip, port)))
}

/// What a gateway node type is: `GatewayKind::of_node_type`.
///
/// # Arguments
///
/// * `node_type` - The node's type.
///
/// # Returns
///
/// `None` for a type that is no gateway's, and otherwise the attribute its
/// data's base is stated as and whether its far end is a software bus.
#[pyfunction]
fn gateway_of(node_type: &str) -> Option<(&'static str, bool)> {
    GatewayKind::of_node_type(node_type)
        .map(|kind| (kind.base_attribute(), kind.on_bus()))
}

/// Makes `tcsprotocol._rust.configuration`.
///
/// # Arguments
///
/// * `py` - The interpreter.
///
/// # Returns
///
/// The submodule.
///
/// # Errors
///
/// A Python error if anything cannot be added to it.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let module = PyModule::new(py, "configuration")?;
    module.add_function(wrap_pyfunction!(load, &module)?)?;
    module.add_function(wrap_pyfunction!(host_port, &module)?)?;
    module.add_function(wrap_pyfunction!(apid, &module)?)?;
    module.add_function(wrap_pyfunction!(parse_interval, &module)?)?;
    module.add_function(wrap_pyfunction!(came_from, &module)?)?;
    module.add_function(wrap_pyfunction!(gateway_of, &module)?)?;
    module.add_function(wrap_pyfunction!(encoded_setting, &module)?)?;
    Ok(module)
}
