//! How a physical model writes its components: grouped by type.
//!
//! The `components` of the world's `physical` are a list of entries, one for
//! each type, and a component says its name and its figures but not its
//! type, which is the entry's:
//!
//! ```yaml
//! world:
//!   physical:
//!     components:
//!       - type heater:
//!           - component: heater_1
//!             power: "60 W"
//!             voltage: "28 V"
//!       - type thermal_mass:
//!           - component: zone
//!             time_constant: "50 s"
//! ```
//!
//! As a configuration groups its nodes -- see [`crate::graph::grouped`] --
//! and for the same reason: a type is said once for every component of it.
//! The order of the entries, and of the components of one, means nothing:
//! the components are held in name order whatever order they are written in,
//! which is the order the world is made and run in. See [`super::Model`].
//!
//! The reading of that shape is the simulator file's reader's -- see
//! [`crate::sim_handler::yaml`] -- and what is here is what it asks of the
//! model: whether a type is one, and a component of a type read from what
//! it says. A model written before its components were grouped is refused
//! before it is read, by its line and with the shape it has now: see
//! [`crate::sim_reshaped`].

use super::{
    bar_graph, battery, body, bus, constant, engine, heater, indicator_light,
    joystick_3_4, lander, load, selector_switch, slider, solar_array,
    structure, sun, surface, thermal_link, thermal_mass, toggle_switch,
    Component, Moved, TYPES,
};
use crate::Scalar;

/// Says what is wrong with a type an entry names, if anything.
///
/// # Arguments
///
/// * `key` - The entry's key: `type`, one space and the type.
///
/// # Returns
///
/// The type.
///
/// # Errors
///
/// A message for a key that is not the word `type`, one space and one of the
/// [`TYPES`] -- or `thermal_zone`, which is read to be refused, saying what
/// it is called now.
pub(crate) fn type_in_key(key: &str) -> Result<String, String> {
    let Some(named) = key.strip_prefix("type ") else {
        return Err(format!(
            "\"{key}\" is not a type: each entry of physical components is the word type, \
             a space and the type its components are, as `- type heater:`"
        ));
    };
    if named.starts_with(char::is_whitespace) || named.trim().is_empty() {
        return Err(format!(
            "\"{key}\" is not `type`, one space and a type: write it as `type \
             {}`",
            named.trim()
        ));
    }
    if !TYPES.contains(&named) && named != "thermal_zone" {
        return Err(format!(
            "{named} is not a type of physical component, which are {}",
            TYPES.join(", ")
        ));
    }
    Ok(named.to_string())
}

/// Reads a component of a type from what its entry says, by its type's own
/// reader, which refuses a word the type does not take.
///
/// # Arguments
///
/// * `kind`     - The type, as [`type_in_key`] gave it.
/// * `settings` - What the entry says, its name under `component`.
///
/// # Returns
///
/// The component.
///
/// # Errors
///
/// What the type's reader refuses, and a type there is none of.
pub(crate) fn component_of(
    kind: &str,
    settings: Vec<(String, Scalar)>,
) -> Result<Component, String> {
    use crate::sim_handler::settings_into as read;
    Ok(match kind {
        "heater" => Component::Heater(read::<heater::Heater>(settings)?),
        "thermal_mass" => {
            Component::ThermalMass(read::<thermal_mass::ThermalMass>(settings)?)
        }
        "sun" => Component::Sun(read::<sun::Sun>(settings)?),
        "solar_array" => {
            Component::SolarArray(read::<solar_array::SolarArray>(settings)?)
        }
        "load" => Component::Load(read::<load::Load>(settings)?),
        "bus" => Component::Bus(read::<bus::Bus>(settings)?),
        "battery" => Component::Battery(read::<battery::Battery>(settings)?),
        "engine" => Component::Engine(read::<engine::Engine>(settings)?),
        "body" => Component::Body(read::<body::Body>(settings)?),
        "lander" => Component::Lander(read::<lander::Lander>(settings)?),
        "joystick_3_4" => {
            Component::Joystick34(read::<joystick_3_4::Joystick34>(settings)?)
        }
        "thermal_link" => {
            Component::ThermalLink(read::<thermal_link::ThermalLink>(settings)?)
        }
        "surface" => Component::Surface(read::<surface::Surface>(settings)?),
        "structure" => {
            Component::Structure(read::<structure::Structure>(settings)?)
        }
        "toggle_switch" => Component::ToggleSwitch(read::<
            toggle_switch::ToggleSwitch,
        >(settings)?),
        "selector_switch" => Component::SelectorSwitch(read::<
            selector_switch::SelectorSwitch,
        >(settings)?),
        "constant" => {
            Component::Constant(read::<constant::Constant>(settings)?)
        }
        "slider" => Component::Slider(read::<slider::Slider>(settings)?),
        "indicator_light" => Component::IndicatorLight(read::<
            indicator_light::IndicatorLight,
        >(settings)?),
        "bar_graph" => {
            Component::BarGraph(read::<bar_graph::BarGraph>(settings)?)
        }
        "thermal_zone" => Component::ThermalZone(read::<Moved>(settings)?),
        other => {
            return Err(format!("{other} is not a type of physical component"))
        }
    })
}
