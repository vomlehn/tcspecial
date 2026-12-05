//! A load: something on the bus that draws a current while it is on, and
//! can be shed.
//!
//! It gives out the `current` it draws, in amperes, and takes `shed`, a
//! decision: while it is asserted the load is switched off and draws nothing.
//! Unjoined, a load is never shed, as an essential one is not; joined to a
//! simulated device, the vehicle sheds it by driving that, as a thermostat
//! node does when the battery runs low. The arithmetic is tcs-sim's
//! `physical::load`.

use serde::{Deserialize, Serialize};

use crate::sim_config::blank_is_unstated;

use super::setting::positive;
use super::terminal::{Kind, Terminal};
use crate::unit::Unit;

/// Its terminals.
pub const TERMINALS: &[Terminal] = &[
    Terminal::input("shed", Kind::Decision),
    Terminal::output("current", Kind::Value(Unit::Ampere)),
    // What it is supplied at, for its heat: the battery's voltage.
    Terminal::input("supply", Kind::Value(Unit::Volt)),
    Terminal::output("heat", Kind::Value(Unit::Watt)),
];

/// Everything it states, by the name a file writes, the
/// `component` naming it apart: the one list, from which an editor builds
/// its form.
pub const SETTINGS: &[&str] = &["current", "voltage", "law", "at"];

/// How a load's current follows the voltage at its supply: see
/// `docs/tcs-sim-design.rst`, "Devices the model can stop".
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Law {
    /// Its current is its own, whatever the voltage: what every load was
    /// before it had a supply.
    #[default]
    Steady,
    /// Its current goes as the voltage, as a resistor's does.
    Resistive,
    /// Its power is steady, its current going as the inverse of the
    /// voltage, as a regulated converter's does.
    Regulated,
}

/// A load, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Load {
    /// What it is called, which is how a connection or a simulated device
    /// names it.
    #[serde(rename = "component")]
    pub name: String,
    /// What it draws while it is on: `"2 A"`, at `voltage` where it
    /// states one.
    pub current: String,
    /// The voltage it draws `current` at, for a `law` but `steady`:
    /// `"28 V"`.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub voltage: Option<String>,
    /// How its current follows its supply: `steady`, the default,
    /// `resistive` or `regulated`. Experimental and provisional.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub law: Option<String>,
    /// The thermal mass its heat goes to, by name: `bus.interior`. See
    /// `docs/tcs-sim-design.rst`, "The spacecraft's structure".
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub at: Option<String>,
}

/// A load with its figures read.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Resolved {
    /// Amperes, while it is on, at `voltage`.
    pub current: f64,
    /// Volts: what it draws `current` at; nought for a steady load.
    pub voltage: f64,
    /// How its current follows its supply.
    pub law: Law,
}

impl Load {
    /// Reads its figures.
    ///
    /// # Returns
    ///
    /// Them.
    ///
    /// # Errors
    ///
    /// What is wrong with its current, naming it.
    pub fn resolve(&self) -> Result<Resolved, String> {
        let law = match self.law.as_deref().map(str::trim) {
            None | Some("steady") => Law::Steady,
            Some("resistive") => Law::Resistive,
            Some("regulated") => Law::Regulated,
            Some(other) => {
                return Err(format!(
                    "law: \"{other}\" is not a law: it is steady, resistive \
                     or regulated"
                ))
            }
        };
        let voltage = match (&self.voltage, law) {
            (Some(said), Law::Resistive | Law::Regulated) => {
                positive("voltage", said, Some("V"))?
            }
            (None, Law::Steady) => 0.0,
            (None, _) => {
                return Err("law: a load whose current follows its supply \
                            states the voltage it draws its current at, as \
                            voltage"
                    .to_string())
            }
            (Some(_), Law::Steady) => {
                return Err("voltage is what a load following its supply \
                            draws its current at, and this one's law is \
                            steady: state law, resistive or regulated, or \
                            leave voltage out"
                    .to_string())
            }
        };
        Ok(Resolved {
            current: positive("current", &self.current, Some("A"))?,
            voltage,
            law,
        })
    }

    /// Whether it states a law that needs its supply joined.
    ///
    /// # Returns
    ///
    /// True for one stating `law` other than `steady`.
    pub fn follows_supply(&self) -> bool {
        self.law
            .as_deref()
            .is_some_and(|law| law.trim() != "steady")
    }
}
