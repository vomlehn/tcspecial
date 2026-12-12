//! A constant: a source that gives one fixed value, of a number type, for
//! as long as the world runs, at two terminals of its own: `moc-out`, for a
//! switch's input or a display, and `world-out`, for a simulated sensor, as a Simulink Constant block or a LabVIEW
//! numeric constant does. Nobody moves it; tcs-sim's Controls and
//! displays pane shows its value. See "Controls and displays" in
//! `docs/tcs-sim-design.rst`. The arithmetic is tcs-sim's
//! `physical::constant`.

use serde::{Deserialize, Serialize};

use super::terminal::{self, Kind, Side, Terminal};
use super::typed;
use crate::link_type::Basic;

/// Where `moc-out` is among its terminals.
pub const MOC_OUT: usize = 0;
/// Where `world-out` is among its terminals.
pub const WORLD_OUT: usize = 1;

/// Its terminals, for its type alone: their kind is the one its
/// components state, [`Kind::Stated`]; a component's are [`terminals`].
pub const TERMINALS: &[Terminal] = &both(Kind::Stated);

/// Makes its terminals, carrying one kind.
///
/// # Arguments
///
/// * `kind` - What both carry.
///
/// # Returns
///
/// `moc-out` and `world-out`.
const fn both(kind: Kind) -> [Terminal; 2] {
    [
        Terminal::output("moc-out", kind).on(Side::Moc),
        Terminal::output("world-out", kind).on(Side::World),
    ]
}

terminal::typed_terminals!(both, 2);

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] = &["value_type", "value"];

/// A constant, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Constant {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Controls and displays pane names it.
    #[serde(rename = "component")]
    pub name: String,
    /// The type its outputs carry: `u8` to `u64`, `i8` to `i64`, `f32` or
    /// `f64`. Not `boolean`: a fixed on or off is a toggle switch left
    /// where it is.
    pub value_type: String,
    /// What it gives, a value of its type.
    pub value: String,
}

/// A constant with its figures read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolved {
    /// The type it carries.
    pub value_type: Basic,
    /// What it gives, as a slot: see [`typed`].
    pub value: f64,
}

impl Constant {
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
        if value_type == Basic::Boolean {
            return Err("value_type is boolean, and a constant gives a \
                        number: u8 to u64, i8 to i64, f32 or f64. For a \
                        fixed true or false, use a toggle_switch"
                .to_string());
        }
        let value = typed::slot_of_text(value_type, &self.value)
            .map_err(|why| format!("value: {why}"))?;
        Ok(Resolved { value_type, value })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a constant as a file states it.
    ///
    /// # Arguments
    ///
    /// * `value_type` - Its type.
    /// * `value`      - Its value.
    ///
    /// # Returns
    ///
    /// The constant.
    fn constant(value_type: &str, value: &str) -> Constant {
        Constant {
            name: "c".to_string(),
            value_type: value_type.to_string(),
            value: value.to_string(),
        }
    }

    /// Its value is read in its type, and a wrong one or a boolean is
    /// refused, naming it.
    #[test]
    fn its_value_is_read_in_its_type() {
        let read = constant("i16", "-300").resolve().expect("a constant");
        assert_eq!(read.value_type, Basic::I16);
        assert_eq!(read.value.to_bits() as i64, -300);
        let read = constant("f32", "2.5").resolve().expect("a float");
        assert_eq!(read.value, 2.5);
        let why = constant("u8", "256").resolve().expect_err("too big");
        assert!(why.starts_with("value:"), "{why}");
        let why = constant("boolean", "true").resolve().expect_err("boolean");
        assert!(why.contains("toggle_switch"), "{why}");
    }

    /// A component's terminal carries its type.
    #[test]
    fn its_terminal_carries_its_type() {
        for basic in typed::VALUE_TYPES {
            if basic != Basic::Boolean {
                let found = terminals(basic);
                assert_eq!(found[MOC_OUT].name, "moc-out");
                assert_eq!(found[MOC_OUT].side, Some(Side::Moc));
                assert_eq!(found[WORLD_OUT].name, "world-out");
                assert_eq!(found[WORLD_OUT].side, Some(Side::World));
                assert!(found.iter().all(|t| t.kind == Kind::Typed(basic)));
            }
        }
    }
}
