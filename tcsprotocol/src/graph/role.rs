//! Whether a device is a sensor, an actuator or both: what a window calls
//! it.
//!
//! The one statement of the rule, which tcs-cfge, tcs-sim and tcs-moc all
//! ask so that a device is called the same in each. Some types say it
//! themselves: a `gpio_in`'s lines are read and a `gpio_out`'s driven, and a
//! temperature sensor on a thermal mass is a sensor. For every other type it
//! is what the device is joined to: one whose readings leave by its
//! `world-out` senses, and one that lists names under its `moc-in`, so that
//! what the ground or a computation sends reaches it, acts. A device that
//! does both, or neither yet, is a sensor/actuator, which is what a window
//! says where it cannot tell.

use super::{Destination, Graph};

/// What a device does, as a window names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// It is read: what it says goes towards the ground.
    Sensor,
    /// It is driven: what the ground or a computation sends reaches it.
    Actuator,
    /// Both, or not yet either.
    SensorActuator,
}

impl Role {
    /// What a device of this role is called in a sentence: `sensor`.
    ///
    /// # Returns
    ///
    /// The word.
    pub fn word(self) -> &'static str {
        match self {
            Role::Sensor => "sensor",
            Role::Actuator => "actuator",
            Role::SensorActuator => "sensor/actuator",
        }
    }

    /// What a heading calls it: `Sensor`.
    ///
    /// # Returns
    ///
    /// The word, capitalised.
    pub fn heading(self) -> &'static str {
        match self {
            Role::Sensor => "Sensor",
            Role::Actuator => "Actuator",
            Role::SensorActuator => "Sensor/actuator",
        }
    }
}

/// What a device of a type is, from its type and what it is joined to.
///
/// # Arguments
///
/// * `node_type` - Its type.
/// * `sends`     - Whether anything leaves it by its `world-out`.
/// * `driven`    - Whether it lists names under its `moc-in`.
///
/// # Returns
///
/// Its role.
pub fn role(node_type: &str, sends: bool, driven: bool) -> Role {
    match node_type {
        "gpio_in" | "i2c_tmass" | "spi_tmass" => Role::Sensor,
        "gpio_out" => Role::Actuator,
        _ => match (sends, driven) {
            (true, false) => Role::Sensor,
            (false, true) => Role::Actuator,
            _ => Role::SensorActuator,
        },
    }
}

impl Graph {
    /// What a device of this configuration is: see [`role`].
    ///
    /// # Arguments
    ///
    /// * `name` - The node's name.
    ///
    /// # Returns
    ///
    /// Its role, or `None` for a node that is not a device, or none of
    /// that name.
    pub fn role_of(&self, name: &str) -> Option<Role> {
        let node = self.node(name).filter(|node| node.is_device())?;
        let sends = self.links.iter().any(|link| {
            let Destination { node, input } = link.origin();
            node == name && input.as_deref().is_none_or(|t| t == "world-out")
        });
        let driven = self
            .named
            .sinks
            .get(name)
            .is_some_and(|sinks| !sinks.moc_in.is_empty());
        Some(role(&node.node_type, sends, driven))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A type that says what it is is that; any other is what it is
    /// joined to, and both or neither is a sensor/actuator.
    #[test]
    fn a_device_is_what_its_type_or_its_links_say() {
        assert_eq!(role("gpio_in", false, true), Role::Sensor);
        assert_eq!(role("i2c_tmass", false, false), Role::Sensor);
        assert_eq!(role("gpio_out", true, false), Role::Actuator);
        assert_eq!(role("i2c", true, false), Role::Sensor);
        assert_eq!(role("network", false, true), Role::Actuator);
        assert_eq!(role("serial", true, true), Role::SensorActuator);
        assert_eq!(role("spi", false, false), Role::SensorActuator);
        assert_eq!(Role::SensorActuator.heading(), "Sensor/actuator");
    }

    /// In the thermostat example, the temperature sensors are sensors; a
    /// heater's line, driven and reporting what it was told, is both; and a
    /// computation is neither.
    #[test]
    fn the_thermostats_devices_are_named_so() {
        let graph = Graph::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../examples/thermostat/thermostat.ytcs"),
        )
        .expect("the example");
        assert_eq!(graph.role_of("temp_1"), Some(Role::Sensor));
        assert_eq!(
            graph.role_of("gpio-out-tmass1"),
            Some(Role::SensorActuator)
        );
        assert_eq!(graph.role_of("thermostat"), None);
    }
}
