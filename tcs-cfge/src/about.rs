//! What the schemas say each setting and parameter is.
//!
//! A node's attributes are described in the description tree, which is
//! about node types. The `tcspecial` section's parameters, a simulated
//! device's settings, a simulated device group's and a physical component's
//! are not node types, and are described where their shape is stated: the
//! JSON Schemas in tcsprotocol/schema, each property's `description`. The
//! editor shows those words rather than words of its own, so that what a
//! field is said to be is said once, beside what it may hold, and an editor
//! that opens a file by hand shows the same words.
//!
//! The schemas are compiled in, as the files the source tree holds, and read
//! once, the first time a description is asked for.

use serde_json::Value;
use std::sync::OnceLock;

/// The configuration's JSON Schema, as the source tree holds it.
const CONFIG: &str =
    include_str!("../../tcsprotocol/schema/tcspecial.schema.json");

/// The simulator file's JSON Schema, as the source tree holds it.
const SIM: &str =
    include_str!("../../tcsprotocol/schema/tcspecial-sim.schema.json");

/// Reads a compiled-in schema once.
///
/// # Arguments
///
/// * `cell` - Where it is kept once read.
/// * `text` - The schema.
///
/// # Returns
///
/// The schema, read.
///
/// # Panics
///
/// If the schema is not JSON, which the tests in tcsprotocol and in
/// tests/schema.rs would have said first.
fn read<'a>(cell: &'a OnceLock<Value>, text: &str) -> &'a Value {
    cell.get_or_init(|| {
        serde_json::from_str(text).expect("tcsprotocol's schema is JSON")
    })
}

/// The configuration's schema, read.
///
/// # Returns
///
/// The schema.
fn config() -> &'static Value {
    static CELL: OnceLock<Value> = OnceLock::new();
    read(&CELL, CONFIG)
}

/// The simulator file's schema, read.
///
/// # Returns
///
/// The schema.
fn sim() -> &'static Value {
    static CELL: OnceLock<Value> = OnceLock::new();
    read(&CELL, SIM)
}

/// Finds a property of an object's schema, looking through `allOf`, `anyOf`
/// and `oneOf`, which is where a schema that is several shapes at once
/// keeps some of them.
///
/// # Arguments
///
/// * `object` - The object's schema.
/// * `name`   - The property.
///
/// # Returns
///
/// The property's schema, or `None` where the object has no such property.
fn property<'a>(object: &'a Value, name: &str) -> Option<&'a Value> {
    if let Some(found) = object.get("properties").and_then(|p| p.get(name)) {
        return Some(found);
    }
    ["allOf", "anyOf", "oneOf"]
        .iter()
        .filter_map(|key| object.get(key).and_then(Value::as_array))
        .flatten()
        .find_map(|part| property(part, name))
}

/// The description of a property of an object's schema.
///
/// # Arguments
///
/// * `object` - The object's schema.
/// * `name`   - The property.
///
/// # Returns
///
/// Its description, or `None` where it has none.
fn described(object: &'static Value, name: &str) -> Option<&'static str> {
    property(object, name)?.get("description")?.as_str()
}

/// What a parameter of the `tcspecial` section is, as the configuration's
/// schema says.
///
/// # Arguments
///
/// * `path` - The parameter, as the editor names it: `state_file`, or a
///            nested one with dots, `beacon.default_interval`.
///
/// # Returns
///
/// The description, or `None` where the schema gives none.
pub fn parameter(path: &str) -> Option<&'static str> {
    let mut object = property(config(), "tcspecial")?;
    let mut parts = path.split('.').peekable();
    while let Some(part) = parts.next() {
        if parts.peek().is_none() {
            return described(object, part);
        }
        object = property(object, part)?;
    }
    None
}

/// What a simulated device's setting is, as the simulator file's schema
/// says.
///
/// # Arguments
///
/// * `name` - The setting.
///
/// # Returns
///
/// The description, or `None` where the schema gives none.
pub fn device_setting(name: &str) -> Option<&'static str> {
    described(sim().get("$defs")?.get("simulatedDevice")?, name)
}

/// What a simulated device group's setting is, as the simulator file's
/// schema says.
///
/// # Arguments
///
/// * `name` - The setting.
///
/// # Returns
///
/// The description, or `None` where the schema gives none.
pub fn group_setting(name: &str) -> Option<&'static str> {
    let groups = property(sim(), "simulated_device_groups")?;
    described(groups.get("items")?, name)
}

/// What a physical component's setting is, as the simulator file's schema
/// says.
///
/// # Arguments
///
/// * `kind` - The component's type, such as `heater`.
/// * `name` - The setting.
///
/// # Returns
///
/// The description, or `None` where the schema gives none.
pub fn component_setting(kind: &str, name: &str) -> Option<&'static str> {
    described(sim().get("$defs")?.get(kind)?, name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every field the editor shows that is not a node's attribute has a
    /// description: each of the `tcspecial` section's parameters, each
    /// simulated device's and group's setting, and each physical component's.
    /// A field without one shows no tip and nothing at the foot of its
    /// window, and the place to put it right is the schema.
    #[test]
    fn every_field_the_schemas_describe_has_a_description() {
        let mut missing = Vec::new();
        for (path, _) in tcsprotocol::graph::parameters::ATTRIBUTES {
            if parameter(path).is_none() {
                missing.push(format!("tcspecial.{path}"));
            }
        }
        for name in crate::sim::Simulator::fields(true) {
            if device_setting(name).is_none() {
                missing.push(format!("simulated device: {name}"));
            }
        }
        for name in crate::sim::Simulator::fields(false) {
            if group_setting(name).is_none() {
                missing.push(format!("simulated device group: {name}"));
            }
        }
        for kind in tcsprotocol::node::physical::TYPES {
            for name in tcsprotocol::node::physical::settings_of(kind)
                .unwrap_or_default()
            {
                if component_setting(kind, name).is_none() {
                    missing.push(format!("{kind}: {name}"));
                }
            }
        }
        assert!(
            missing.is_empty(),
            "no description in tcsprotocol/schema for: {missing:#?}"
        );
    }

    /// A nested parameter is found through its object, and one that is not
    /// there is not made up.
    #[test]
    fn a_parameter_is_found_by_its_path() {
        assert!(parameter("beacon.default_interval")
            .is_some_and(|said| said.contains("beacon")));
        assert_eq!(parameter("beacon.nothing"), None);
        assert_eq!(parameter("nothing.at.all"), None);
    }
}
