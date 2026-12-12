//! A selector switch: a control a person turns by hand in tcs-sim's window.
//!
//! It takes `moc-in`, of the type its `value_type` states, and has from two
//! to twelve positions, each an output of that type on the world side,
//! named as the file names the position: the chosen one gives `moc-in`,
//! every other its own off value.
//! It has no Off position: one of its positions is always chosen, and a
//! position whose output is wanted at its off value is a position of its
//! own. Only a person turns it, in tcs-sim's Controls and displays pane;
//! nothing in the model or the vehicle does. See "Controls and displays"
//! in `docs/tcs-sim-design.rst`. The arithmetic is tcs-sim's
//! `physical::selector_switch`.
//!
//! Its positions are written as a mapping, each position's name to its off
//! value, in the order they run clockwise:
//!
//! ```yaml
//! - type selector_switch:
//!     - component: heater_select
//!       value_type: boolean
//!       positions: { heater_a: false, heater_b: false, heater_c: false }
//! ```

use serde::{Deserialize, Serialize};

use super::terminal::{intern, Kind, Side, Terminal};
use super::typed;
use crate::link_type::Basic;
use crate::sim_config::blank_is_unstated;

/// Where `moc-in` is among a component's terminals, its positions' outputs
/// following in the order the file lists them.
pub const IN: usize = 0;

/// The fewest positions: one is a wire, not a switch.
pub const FEWEST_POSITIONS: usize = 2;

/// The most positions: what a rotary selector switch commonly
/// has, and a size the world knows before it runs.
pub const MOST_POSITIONS: usize = 12;

/// Its terminals, for its type alone: `moc-in`, whose kind is the one its
/// components state, [`Kind::Stated`]. Its outputs are named by each
/// component's positions, so only a component has them: see
/// [`Resolved::terminals`].
pub const TERMINALS: &[Terminal] = &[Terminal::input("moc-in", Kind::Stated)
    .on(Side::Moc)
    .must_be_joined()];

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] = &["value_type", "positions", "start"];

/// A selector switch, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct SelectorSwitch {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Controls and displays pane names it.
    #[serde(rename = "component")]
    pub name: String,
    /// The type `moc-in` and every output carry: `boolean`, `u8` to `u64`,
    /// `i8` to `i64`, `f32` or `f64`.
    pub value_type: String,
    /// Its positions, clockwise, as [`positions_text`] writes the file's
    /// mapping of each name to its off value.
    pub positions: String,
    /// Where it starts: a position's name. Its first position where it is
    /// not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub start: Option<String>,
}

/// One position of a selector switch.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Position {
    /// Its name, which is its output's, kept: see [`intern`].
    pub name: &'static str,
    /// What its output gives while it is not chosen, as a slot: see
    /// [`typed`].
    pub off_value: f64,
}

/// A selector switch with its figures read.
#[derive(Debug, Clone, PartialEq)]
pub struct Resolved {
    /// The type it carries.
    pub value_type: Basic,
    /// Its positions, clockwise.
    pub positions: Vec<Position>,
    /// Where it starts: its position's index in `positions`.
    pub start: usize,
    /// Its terminals: `moc-in`, then each position's output, in order.
    pub terminals: Vec<Terminal>,
}

/// Writes a selector's positions, as a file's mapping gives them, as the
/// one line [`SelectorSwitch::positions`] holds: `name=value`, separated by
/// commas, in order.
///
/// # Arguments
///
/// * `pairs` - Each position's name and its off value, as written.
///
/// # Returns
///
/// The line.
///
/// # Errors
///
/// A message for an empty mapping, or a name or a value that is empty or
/// holds a comma or an `=`, which the line could not hold.
pub fn positions_text(pairs: &[(String, String)]) -> Result<String, String> {
    if pairs.is_empty() {
        return Err("positions is an empty mapping: name each position \
                    and give its off value, such as { heater_a: false, \
                    heater_b: false }"
            .to_string());
    }
    let mut said = Vec::new();
    for (name, value) in pairs {
        let (name, value) = (name.trim(), value.trim());
        for word in [name, value] {
            if word.is_empty() || word.contains([',', '=']) {
                return Err(format!(
                    "positions: {name:?} with the off value {value:?} is \
                     not a position: write each as its name and its off \
                     value, such as heater_a: false"
                ));
            }
        }
        said.push(format!("{name}={value}"));
    }
    Ok(said.join(", "))
}

/// A selector's positions, as [`positions_text`] wrote them, taken apart.
///
/// # Arguments
///
/// * `said` - What [`SelectorSwitch::positions`] holds.
///
/// # Returns
///
/// Each position's name and off value, in order; a pair with no `=` has an
/// empty value, which reading it refuses.
pub fn positions_of(said: &str) -> Vec<(&str, &str)> {
    said.split(',')
        .map(|pair| pair.split_once('=').unwrap_or((pair, "")))
        .map(|(name, value)| (name.trim(), value.trim()))
        .collect()
}

/// Says why a position's name cannot name an output, if it cannot.
///
/// # Arguments
///
/// * `name` - The name.
///
/// # Returns
///
/// Why not, or `None` where it can.
fn bad_name(name: &str) -> Option<String> {
    if name.is_empty() {
        return Some("a position has no name".to_string());
    }
    if name == "moc-in" {
        return Some(
            "a position is named \"moc-in\", which the switch's input is \
             called: name it something else"
                .to_string(),
        );
    }
    if !name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || "_-".contains(c))
    {
        return Some(format!(
            "the position \"{name}\" names an output, which a connection \
             writes after the switch's name and a dot: use letters, \
             digits, `_` and `-` only"
        ));
    }
    None
}

impl SelectorSwitch {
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
        let listed = positions_of(&self.positions);
        if !(FEWEST_POSITIONS..=MOST_POSITIONS).contains(&listed.len()) {
            return Err(format!(
                "positions: a selector switch has from {FEWEST_POSITIONS} \
                 to {MOST_POSITIONS} positions, and this one has {}",
                listed.len()
            ));
        }
        let mut positions = Vec::with_capacity(listed.len());
        for (at, (name, value)) in listed.iter().enumerate() {
            if let Some(why) = bad_name(name) {
                return Err(format!("positions: {why}"));
            }
            if listed[..at].iter().any(|(earlier, _)| earlier == name) {
                return Err(format!(
                    "positions: \"{name}\" is named twice: give each \
                     position a name of its own"
                ));
            }
            let off_value =
                typed::slot_of_text(value_type, value).map_err(|why| {
                    format!("positions: {name}'s off value: {why}")
                })?;
            positions.push(Position {
                name: intern(name),
                off_value,
            });
        }
        let start = match self.start.as_deref().map(str::trim) {
            None => 0,
            Some(named) => positions
                .iter()
                .position(|p| p.name == named)
                .ok_or_else(|| {
                    let every: Vec<&str> =
                        positions.iter().map(|p| p.name).collect();
                    format!(
                        "start is \"{named}\", which is not one of its \
                             positions, {}",
                        every.join(", ")
                    )
                })?,
        };
        let kind = Kind::Typed(value_type);
        let terminals = std::iter::once(
            Terminal::input("moc-in", kind)
                .on(Side::Moc)
                .must_be_joined(),
        )
        .chain(
            positions
                .iter()
                .map(|p| Terminal::output(p.name, kind).on(Side::World)),
        )
        .collect();
        Ok(Resolved {
            value_type,
            positions,
            start,
            terminals,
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
    /// * `value_type`   - Its type.
    /// * `positions`  - Its positions, as the line holds them.
    /// * `start`      - Where it starts, if stated.
    ///
    /// # Returns
    ///
    /// The switch.
    fn switch(
        value_type: &str,
        positions: &str,
        start: Option<&str>,
    ) -> SelectorSwitch {
        SelectorSwitch {
            name: "s".to_string(),
            value_type: value_type.to_string(),
            positions: positions.to_string(),
            start: start.map(str::to_string),
        }
    }

    /// Its positions become its outputs, of its type, after `in`.
    #[test]
    fn its_positions_are_its_outputs() {
        let read = switch("u8", "a=0, b=1, c=2", None)
            .resolve()
            .expect("a switch");
        let names: Vec<&str> = read.terminals.iter().map(|t| t.name).collect();
        assert_eq!(names, ["moc-in", "a", "b", "c"]);
        assert_eq!(read.terminals[IN].side, Some(Side::Moc));
        assert!(read.terminals[1..]
            .iter()
            .all(|t| t.side == Some(Side::World)));
        assert!(read.terminals[IN].required);
        assert!(read
            .terminals
            .iter()
            .all(|t| t.kind == Kind::Typed(Basic::U8)));
        assert_eq!(read.positions[2].off_value.to_bits(), 2);
        // It starts at its first position.
        assert_eq!(read.start, 0);
    }

    /// It starts where it is told, and a position it has not is refused,
    /// naming those it has.
    #[test]
    fn it_starts_where_it_is_told() {
        let at = |start| switch("boolean", "a=false, b=false", start).resolve();
        assert_eq!(at(Some("b")).expect("b").start, 1);
        let why = at(Some("off")).expect_err("no Off");
        assert!(why.contains("a, b"), "{why}");
    }

    /// Each thing wrong with its positions is refused, naming it.
    #[test]
    fn wrong_positions_are_refused() {
        let refused = |positions: &str| {
            switch("u8", positions, None)
                .resolve()
                .expect_err(positions)
        };
        assert!(refused("a=0").contains("from 2 to 12"));
        let thirteen: Vec<String> =
            (0..13).map(|n| format!("p{n}=0")).collect();
        assert!(refused(&thirteen.join(", ")).contains("has 13"));
        assert!(refused("a=0, a=1").contains("named twice"));
        assert!(refused("a=0, b=300").contains("b's off value"));
        assert!(refused("moc-in=0, b=1").contains("input"));
        assert!(refused("a.b=0, c=1").contains("letters, digits"));
        assert!(refused("a, b=1").contains("a's off value"));
    }

    /// A mapping is written as one line and taken apart again as it was.
    #[test]
    fn positions_go_to_a_line_and_back() {
        let pairs = [
            ("a".to_string(), "1".to_string()),
            ("b".to_string(), "-2".to_string()),
        ];
        let line = positions_text(&pairs).expect("a line");
        assert_eq!(line, "a=1, b=-2");
        assert_eq!(positions_of(&line), [("a", "1"), ("b", "-2")]);
        assert!(positions_text(&[]).is_err());
        assert!(positions_text(&[("a,b".into(), "1".into())]).is_err());
    }
}
