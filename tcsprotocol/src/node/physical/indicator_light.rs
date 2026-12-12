//! An indicator light: a display a person reads in tcs-sim's window, lit
//! while what is at its `moc-in`, a `boolean`, is true, as a panel's pilot
//! light is. What drives it comes from the moc side: the vehicle, through
//! a simulated device, or a constant. See "Controls and displays" in
//! `docs/tcs-sim-design.rst`. It does no arithmetic; tcs-sim's Controls
//! and displays pane reads its input.

use serde::{Deserialize, Serialize};

use super::terminal::{Kind, Side, Terminal};
use crate::link_type::Basic;
use crate::sim_config::blank_is_unstated;

/// Where `moc-in` is among its terminals.
pub const IN: usize = 0;

/// Its terminals: `moc-in`, a `boolean`, which must be joined, since a
/// light with nothing to say is never lit.
pub const TERMINALS: &[Terminal] =
    &[Terminal::input("moc-in", Kind::Typed(Basic::Boolean))
        .on(Side::Moc)
        .must_be_joined()];

/// Everything it states, by the name a file writes, the `component` naming
/// it apart: the one list, from which an editor builds its form.
pub const SETTINGS: &[&str] =
    &["on_colour", "on_label", "off_label", "show_labels"];

/// The colours its lens may be lit, by the name a file writes: the
/// Okabe-Ito palette's, which a colour-blind reader can tell apart, with
/// grey. Not white: unlit, its lens is white. `red` is drawn in its
/// vermillion, and kept, as IEC 60073 keeps red, for what is
/// safety-critical; IEC 60073's other meanings for an indicator light are
/// yellow for something abnormal, green for normal and blue for something
/// a person must do.
pub const COLOURS: &[&str] = &[
    "red", "orange", "yellow", "green", "blue", "sky_blue", "purple", "grey",
];

/// The longest a label may be, in characters: as many as the pane has room
/// for beside the lens, on one line.
pub const MOST_LABEL: usize = 16;

/// An indicator light, as a physical model states it.
#[derive(Debug, Clone, Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct IndicatorLight {
    /// What it is called, which is how a connection, a simulated device or
    /// tcs-sim's Controls and displays pane names it.
    #[serde(rename = "component")]
    pub name: String,
    /// Its lens's colour lit, one of [`COLOURS`]; `green` where it is not
    /// stated. Unlit, its lens is white.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub on_colour: Option<String>,
    /// The words beside it lit, on one line of at most [`MOST_LABEL`]
    /// characters; `ON` where it is not stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub on_label: Option<String>,
    /// The words beside it unlit, as `on_label`; `OFF` where it is not
    /// stated.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub off_label: Option<String>,
    /// Whether its words are written beside it, `true` or `false`; `true`
    /// where it is not stated. Unwritten, whether it is lit is still read
    /// from its lens, filled or white, and a screen reader is still told
    /// its words.
    #[serde(default, deserialize_with = "blank_is_unstated")]
    pub show_labels: Option<bool>,
}

/// An indicator light with its figures read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Resolved {
    /// Its lens's colour lit, as one of [`COLOURS`].
    pub on_colour: &'static str,
    /// The words beside it lit.
    pub on_label: String,
    /// The words beside it unlit.
    pub off_label: String,
    /// Whether its words are written beside it.
    pub show_labels: bool,
}

impl IndicatorLight {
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
        Ok(Resolved {
            on_colour: colour("on_colour", self.on_colour.as_deref(), "green")?,
            on_label: label("on_label", self.on_label.as_deref(), "ON")?,
            off_label: label("off_label", self.off_label.as_deref(), "OFF")?,
            show_labels: self.show_labels.unwrap_or(true),
        })
    }
}

/// Reads a colour.
///
/// # Arguments
///
/// * `setting` - Which, for a message.
/// * `said`    - What the file wrote, if anything.
/// * `unsaid`  - The colour where it wrote nothing.
///
/// # Returns
///
/// The colour, as one of [`COLOURS`].
///
/// # Errors
///
/// A message naming the colours, for one that is not among them.
fn colour(
    setting: &str,
    said: Option<&str>,
    unsaid: &'static str,
) -> Result<&'static str, String> {
    let said = said.map(str::trim).unwrap_or(unsaid);
    if said == "white" {
        return Err(format!(
            "{setting} is white, which is how an indicator light looks \
             unlit, so lit it would look the same: write one of {}",
            COLOURS.join(", ")
        ));
    }
    COLOURS.iter().copied().find(|c| *c == said).ok_or_else(|| {
        format!(
            "{setting} is \"{said}\", which is not a colour an indicator \
             light may be: write one of {}",
            COLOURS.join(", ")
        )
    })
}

/// Reads a label.
///
/// # Arguments
///
/// * `setting` - Which, for a message.
/// * `said`    - What the file wrote, if anything.
/// * `unsaid`  - The label where it wrote nothing.
///
/// # Returns
///
/// The label.
///
/// # Errors
///
/// A message for one of more than one line or [`MOST_LABEL`] characters.
fn label(
    setting: &str,
    said: Option<&str>,
    unsaid: &str,
) -> Result<String, String> {
    let said = said.map(str::trim).unwrap_or(unsaid);
    if said.contains(['\n', '\r']) {
        return Err(format!(
            "{setting} is more than one line: an indicator light's label is \
             one line, beside it"
        ));
    }
    let count = said.chars().count();
    if count > MOST_LABEL {
        return Err(format!(
            "{setting} is \"{said}\", {count} characters, more than the \
             {MOST_LABEL} tcs-sim has room for beside an indicator light: \
             shorten it"
        ));
    }
    Ok(said.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Makes a light as a file states it, with nothing stated.
    ///
    /// # Returns
    ///
    /// The light.
    fn light() -> IndicatorLight {
        IndicatorLight {
            name: "l".to_string(),
            on_colour: None,
            on_label: None,
            off_label: None,
            show_labels: None,
        }
    }

    /// Unstated, it is green and ON lit, OFF unlit; what is stated is
    /// read.
    #[test]
    fn its_colours_and_labels_are_read() {
        let read = light().resolve().unwrap();
        assert_eq!(read.on_colour, "green");
        assert_eq!(
            (read.on_label.as_str(), read.off_label.as_str()),
            ("ON", "OFF")
        );
        assert!(read.show_labels, "its words are written unless stated");
        let read = IndicatorLight {
            on_colour: Some(" yellow ".to_string()),
            on_label: Some("LOW PRESSURE".to_string()),
            ..light()
        }
        .resolve()
        .unwrap();
        assert_eq!(read.on_colour, "yellow");
        assert_eq!(read.on_label, "LOW PRESSURE");
    }

    /// A colour not listed, white, which is unlit, and a label of two lines
    /// or too long, are refused, naming the setting.
    #[test]
    fn wrong_colours_and_labels_are_refused() {
        let why = IndicatorLight {
            on_colour: Some("#ff0000".to_string()),
            ..light()
        }
        .resolve()
        .unwrap_err();
        assert!(why.starts_with("on_colour is") && why.contains("sky_blue"));
        let why = IndicatorLight {
            on_colour: Some("white".to_string()),
            ..light()
        }
        .resolve()
        .unwrap_err();
        assert!(why.contains("look the same"), "{why}");
        let why = IndicatorLight {
            on_label: Some("PUMP\nRUNNING".to_string()),
            ..light()
        }
        .resolve()
        .unwrap_err();
        assert!(why.starts_with("on_label is more than one line"), "{why}");
        let why = IndicatorLight {
            off_label: Some("A".repeat(MOST_LABEL + 1)),
            ..light()
        }
        .resolve()
        .unwrap_err();
        assert!(why.contains("shorten it"), "{why}");
        assert!(IndicatorLight {
            off_label: Some("A".repeat(MOST_LABEL)),
            ..light()
        }
        .resolve()
        .is_ok());
    }

    /// Its one terminal is a boolean `moc-in` on the moc side, which must be
    /// joined.
    #[test]
    fn its_terminal_is_a_boolean_moc_in() {
        assert_eq!(TERMINALS.len(), 1);
        assert_eq!(TERMINALS[IN].name, "moc-in");
        assert_eq!(TERMINALS[IN].side, Some(Side::Moc));
        assert_eq!(TERMINALS[IN].kind, Kind::Typed(Basic::Boolean));
        assert!(TERMINALS[IN].required);
    }
}
