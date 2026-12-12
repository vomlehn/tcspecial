//! A bar graph: a display a person reads in tcs-sim's window, a bar filled
//! from its `min` towards its `max` as far as the number at its `moc-in`
//! goes, as a panel's bar-graph meter is. A value past either end fills or
//! empties the bar and is marked as out of range, by stripes and an arrow
//! pointing the way it went. What drives it comes from the moc side: the
//! vehicle, through a simulated device, or a constant. See "Controls and
//! displays" in `docs/tcs-sim-design.rst`. It does no arithmetic of its
//! own; tcs-sim's Controls and displays pane reads its input.

use serde::{Deserialize, Serialize};

use super::terminal::{self, Kind, Side, Terminal};
use super::typed;
use crate::link_type::Basic;
use crate::sim_config::blank_is_unstated;

/// Where `moc-in` is among its terminals.
pub const IN: usize = 0;

/// Its terminals, for its type alone: their kind is the one its
/// components state, [`Kind::Stated`]; a component's are [`terminals`].
pub const TERMINALS: &[Terminal] = &just(Kind::Stated);

/// Makes its terminals, carrying one kind.
///
/// # Arguments
///
/// * `kind` - What `moc-in` carries.
///
/// # Returns
///
/// `moc-in`, which must be joined, since a bar with nothing to show shows
/// nothing.
const fn just(kind: Kind) -> [Terminal; 1] {
    [Terminal::input("moc-in", kind)
        .on(Side::Moc)
        .must_be_joined()]
}

terminal::typed_terminals!(just, 1);

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] = &["value_type", "min", "max", "orientation"];

/// A bar graph, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct BarGraph {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Controls and displays pane names it.
    #[serde(rename = "component")]
    pub name: String,
    /// The type `moc-in` carries: `u8` to `u64`, `i8` to `i64`, `f32` or
    /// `f64`. Not `boolean`: a true or false is an indicator light's.
    pub value_type: String,
    /// The value at which the bar is empty, a value of its type.
    pub min: String,
    /// The value at which the bar is full, a value of its type, more than
    /// `min`.
    pub max: String,
    /// How it lies: `horizontal`, filling from the left, or `vertical`,
    /// filling from the bottom; `horizontal` where it is not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub orientation: Option<String>,
}

/// A bar graph with its figures read.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Resolved {
    /// The type it carries.
    pub value_type: Basic,
    /// The value at which it is empty, as a slot: see [`typed`].
    pub min: f64,
    /// The value at which it is full, as a slot.
    pub max: f64,
    /// Whether it lies vertically.
    pub vertical: bool,
}

impl Resolved {
    /// How full it is with a value: none at `min`, one at `max`, and less
    /// than none or more than one for a value out of range, which the bar
    /// shows as out of range.
    ///
    /// # Arguments
    ///
    /// * `value` - The value at its input, as a slot.
    ///
    /// # Returns
    ///
    /// The fraction filled.
    pub fn filled(&self, value: f64) -> f64 {
        let basic = self.value_type;
        let (low, high) = (
            typed::number(basic, self.min),
            typed::number(basic, self.max),
        );
        (typed::number(basic, value) - low) / (high - low)
    }
}

impl BarGraph {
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
            return Err("value_type is boolean, and a bar graph shows a \
                        number: u8 to u64, i8 to i64, f32 or f64. For a \
                        true or false, use an indicator_light"
                .to_string());
        }
        let min = typed::slot_of_text(value_type, &self.min)
            .map_err(|why| format!("min: {why}"))?;
        let max = typed::slot_of_text(value_type, &self.max)
            .map_err(|why| format!("max: {why}"))?;
        if typed::order(value_type, min, max).is_ge() {
            return Err(format!(
                "max is {}, which is not more than min, {}: a bar graph is \
                 empty at min and full at max, so give max the larger",
                self.max.trim(),
                self.min.trim()
            ));
        }
        Ok(Resolved {
            value_type,
            min,
            max,
            vertical: super::slider::read_orientation(
                self.orientation.as_deref(),
            )?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a bar graph as a file states it.
    ///
    /// # Arguments
    ///
    /// * `value_type` - Its type.
    /// * `min`        - Where it is empty.
    /// * `max`        - Where it is full.
    ///
    /// # Returns
    ///
    /// The bar graph.
    fn bar(value_type: &str, min: &str, max: &str) -> BarGraph {
        BarGraph {
            name: "b".to_string(),
            value_type: value_type.to_string(),
            min: min.to_string(),
            max: max.to_string(),
            orientation: None,
        }
    }

    /// It is filled in proportion, and past its ends for a value out of
    /// range.
    #[test]
    fn it_fills_in_proportion_and_past_its_ends() {
        let read = bar("i16", "-100", "100").resolve().expect("a bar");
        let slot = |t: &str| typed::slot_of_text(Basic::I16, t).unwrap();
        assert_eq!(read.filled(slot("-100")), 0.0);
        assert_eq!(read.filled(slot("0")), 0.5);
        assert_eq!(read.filled(slot("100")), 1.0);
        assert!(read.filled(slot("150")) > 1.0);
        assert!(read.filled(slot("-150")) < 0.0);
    }

    /// Each wrong figure is refused, naming it.
    #[test]
    fn wrong_figures_are_refused() {
        let why = bar("boolean", "false", "true").resolve().expect_err("b");
        assert!(why.contains("indicator_light"), "{why}");
        let why = bar("u8", "x", "9").resolve().expect_err("min");
        assert!(why.starts_with("min:"), "{why}");
        let why = bar("u8", "1", "999").resolve().expect_err("max");
        assert!(why.starts_with("max:"), "{why}");
        let why = bar("f32", "3", "3").resolve().expect_err("equal");
        assert!(why.contains("not more than min"), "{why}");
    }

    /// Its one terminal is `moc-in`, on the moc side, of its type, and must
    /// be joined.
    #[test]
    fn its_terminal_is_moc_in_of_its_type() {
        for basic in typed::VALUE_TYPES {
            let found = terminals(basic);
            assert_eq!(found.len(), 1);
            assert_eq!(found[IN].name, "moc-in");
            assert_eq!(found[IN].side, Some(Side::Moc));
            assert_eq!(found[IN].kind, Kind::Typed(basic));
            assert!(found[IN].required);
        }
    }
}
