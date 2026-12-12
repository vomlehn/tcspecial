//! A toggle switch: a control a person throws by hand in tcs-sim's window.
//!
//! It takes `moc-in` and gives `world-out`, both of the type its
//! `value_type` states: on, `world-out` is `moc-in`; off, it is its
//! `off_value`. What the vehicle or a constant sends it comes in on the moc
//! side, and what a simulated sensor reads of it goes out on the world
//! side. Only a person moves it, by clicking it in tcs-sim's Controls and
//! displays pane; nothing in the model or the vehicle does. See "Controls and displays" in `docs/tcs-sim-design.rst`.
//! The arithmetic is tcs-sim's `physical::toggle_switch`.

use serde::{Deserialize, Serialize};

use super::terminal::{self, Kind, Side, Terminal};
use super::typed;
use crate::link_type::Basic;
use crate::sim_config::blank_is_unstated;

/// Where `moc-in` is among its terminals, in [`TERMINALS`]'s order.
pub const IN: usize = 0;
/// Where `world-out` is among its terminals.
pub const OUT: usize = 1;

/// Its terminals, for its type alone: their kind is the one its
/// components state, [`Kind::Stated`]; a component's are [`terminals`].
pub const TERMINALS: &[Terminal] = &pair(Kind::Stated);

/// Makes its terminals, carrying one kind.
///
/// # Arguments
///
/// * `kind` - What both carry.
///
/// # Returns
///
/// `moc-in`, which must be joined, and `world-out`.
const fn pair(kind: Kind) -> [Terminal; 2] {
    [
        Terminal::input("moc-in", kind)
            .on(Side::Moc)
            .must_be_joined(),
        Terminal::output("world-out", kind).on(Side::World),
    ]
}

terminal::typed_terminals!(pair, 2);

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] = &["value_type", "off_value", "start"];

/// A toggle switch, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct ToggleSwitch {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Panel names it.
    #[serde(rename = "component")]
    pub name: String,
    /// The type `moc-in` and `world-out` carry: `boolean`, `u8` to `u64`, `i8` to
    /// `i64`, `f32` or `f64`.
    pub value_type: String,
    /// What `world-out` is while it is off, a value of its type. Required: no one
    /// value is right for every switch.
    pub off_value: String,
    /// Where it starts, `on` or `off`. Off where it is not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub start: Option<String>,
}

/// A toggle switch with its figures read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolved {
    /// The type it carries.
    pub value_type: Basic,
    /// What `world-out` is while off, as a slot: see [`typed`].
    pub off_value: f64,
    /// Whether it starts on.
    pub on: bool,
}

impl ToggleSwitch {
    /// Reads its figures.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with the first that does not read, naming it.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let value_type = typed::value_type(&self.value_type)?;
        let off_value = typed::slot_of_text(value_type, &self.off_value)
            .map_err(|why| format!("off_value: {why}"))?;
        let on = match self.start.as_deref().map(str::trim) {
            None | Some("off") => false,
            Some("on") => true,
            Some(other) => {
                return Err(format!(
                    "start is \"{other}\": a toggle switch starts on or off"
                ))
            }
        };
        Ok(Resolved {
            value_type,
            off_value,
            on,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a switch as a file states it.
    ///
    /// # Arguments
    ///
    /// * `value_type` - Its type.
    /// * `off_value`  - Its off value.
    /// * `start`      - Where it starts, if stated.
    ///
    /// # Returns
    ///
    /// The switch.
    fn switch(
        value_type: &str,
        off_value: &str,
        start: Option<&str>,
    ) -> ToggleSwitch {
        ToggleSwitch {
            name: "s".to_string(),
            value_type: value_type.to_string(),
            off_value: off_value.to_string(),
            start: start.map(str::to_string),
        }
    }

    /// Its figures read, and each wrong one is refused, naming it.
    #[test]
    fn its_figures_are_read_and_held_to_its_type() {
        let read = switch("u16", "7", Some("on")).resolve().expect("a switch");
        assert_eq!(read.value_type, Basic::U16);
        assert!(read.on);
        assert!(!switch("f64", "0.5", None).resolve().expect("off").on);
        let why = switch("u8", "300", None).resolve().expect_err("too big");
        assert!(why.starts_with("off_value:") && why.contains("0 to 255"));
        let why = switch("kelvin", "1", None).resolve().expect_err("a unit");
        assert!(why.contains("value_type"));
        let why = switch("boolean", "false", Some("up"))
            .resolve()
            .expect_err("up");
        assert!(why.contains("start"));
    }

    /// A component's terminals carry its type, and every type has its own.
    #[test]
    fn a_components_terminals_carry_its_type() {
        for basic in typed::VALUE_TYPES {
            let found = terminals(basic);
            assert_eq!(found[IN].name, "moc-in");
            assert_eq!(found[OUT].name, "world-out");
            assert_eq!(found[IN].side, Some(Side::Moc));
            assert_eq!(found[OUT].side, Some(Side::World));
            assert_eq!(found[IN].kind, Kind::Typed(basic));
            assert!(found[IN].required);
        }
    }
}
